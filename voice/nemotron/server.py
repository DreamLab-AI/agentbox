"""Nemotron 3.5 streaming ASR adapter for the Unmute MessagePack contract."""

import asyncio
import contextlib
import os
import queue
import threading
from collections.abc import Iterator
from pathlib import Path

# Once the model is in the cache, start without the model hub: a restart must
# not depend on the hub being reachable or on its rate limit. This has to be
# set before the hub client is imported. ASR_HUB_OFFLINE=0 forces a hub check
# (to fetch a changed model); a first start with an empty cache goes online.
_cache = Path(os.getenv("HF_HOME", Path.home() / ".cache" / "huggingface")) / "hub"
_model = os.getenv("ASR_MODEL", "nvidia/nemotron-3.5-asr-streaming-0.6b")
if os.getenv("ASR_HUB_OFFLINE", "auto") != "0" and any(
    (_cache / ("models--" + _model.replace("/", "--")) / "snapshots").glob("*/config.json")
):
    os.environ.setdefault("HF_HUB_OFFLINE", "1")

import msgpack
import numpy as np
import torch
import uvicorn
from fastapi import FastAPI, WebSocket, WebSocketDisconnect
from scipy.signal import resample_poly
from transformers import AutoModelForRNNT, AutoProcessor, TextIteratorStreamer

MODEL_ID = os.getenv("ASR_MODEL", "nvidia/nemotron-3.5-asr-streaming-0.6b")
LANGUAGE = os.getenv("ASR_LANGUAGE", "en-GB")
LOOKAHEAD = int(os.getenv("ASR_LOOKAHEAD_TOKENS", "3"))
INPUT_RATE = 24_000
MODEL_RATE = 16_000
FRAME_SECONDS = 0.08
SILENCE_RMS = float(os.getenv("ASR_SILENCE_RMS", "0.012"))
ENDPOINT_SECONDS = float(os.getenv("ASR_ENDPOINT_SECONDS", "0.48"))
# Consecutive loud 80 ms frames needed before the pause signal reports speech.
# 1 reacts at once. A higher value ignores clicks and speaker echo on an open
# microphone, but the pause signal then lags the start of each phrase and the
# word being spoken is flushed in two pieces ("sa", "fe"); measured at 3.
ONSET_FRAMES = int(os.getenv("ASR_ONSET_FRAMES", "1"))
# The model mis-hears speech that follows several seconds of exact digital
# silence (a muted microphone, or the client's own zero padding). Noise at
# -80 dBFS, far below any microphone's floor, keeps its streaming state sane.
DITHER = float(os.getenv("ASR_DITHER", "0.0001"))
_dither_rng = np.random.default_rng()

processor = None
model = None
model_gate = threading.Lock()


def _pack(message: dict) -> bytes:
    return msgpack.packb(message, use_bin_type=True, use_single_float=True)


def _resample(samples: np.ndarray) -> np.ndarray:
    """Convert one exact 80 ms input frame from 24 kHz to 16 kHz."""
    if samples.size == 0:
        return np.zeros(0, dtype=np.float32)
    return resample_poly(samples.astype(np.float32, copy=False), 2, 3).astype(
        np.float32, copy=False
    )


class MarkerAwareStreamer(TextIteratorStreamer):
    """A text streamer that can release its held word at an utterance boundary.

    ``TextStreamer.put`` releases text only up to the last space, because the
    next subword may still extend the final word. The tail is released only by
    ``end()``, which runs when generation stops, and that happens only when the
    client disconnects. A Marker is the client's "utterance over" signal, so at a
    Marker the held tail is final: ``flush()`` releases it without ending the
    stream, and ``put_event()`` queues the Marker behind it on the SAME queue
    the Word loop drains, so the Marker echo can never overtake the last word.

    Both methods run on the generate thread (``FeatureStream.__next__`` is pulled
    by ``model.generate``), which is also the only caller of ``put()``, so the
    token cache needs no lock.
    """

    def flush(self) -> None:
        if not self.token_cache:
            return
        text = self.tokenizer.decode(self.token_cache, **self.decode_kwargs)
        printable = text[self.print_len :]
        self.token_cache = []
        self.print_len = 0
        if printable:
            self.on_finalized_text(printable)  # stream_end=False: no stop signal

    def put_event(self, message: dict) -> None:
        self.text_queue.put(message, timeout=self.timeout)


def _is_pause(message: dict) -> bool:
    """True for a Step whose pause probability says the speaker has stopped."""
    return message.get("type") == "Step" and message.get("prs", [0, 0, 0])[2] >= 0.5


class FeatureStream(Iterator):
    """Blocking audio queue consumed by Transformers' cache-aware generator."""

    def __init__(self, chunks: queue.Queue, emit):
        self.chunks = chunks
        self.emit = emit
        self.first = True
        # Attached once generation starts; before that no text can be held.
        self.streamer: MarkerAwareStreamer | None = None
        # Step messages for the chunk the model is working on. The client reads
        # Steps as "the recogniser has processed this much audio" and ends its
        # end-of-utterance flush on them, so they are released only when the
        # model asks for the next chunk, behind that chunk's words.
        self.steps: list[dict] = []

    def _release_steps(self) -> None:
        steps, self.steps = self.steps, []
        # The streamer holds the last word until a later piece shows it is
        # complete. Once the model has worked through enough silence to report
        # a pause, nothing will extend it, so release it ahead of that report:
        # the client starts its reply on the pause and must have the word first.
        if self.streamer is not None and any(_is_pause(step) for step in steps):
            self.streamer.flush()
        for step in steps:
            if self.streamer is None:
                self.emit(step)
            else:
                self.streamer.put_event(step)

    def __iter__(self):
        return self

    def __next__(self):
        self._release_steps()
        while True:
            audio = self.chunks.get()
            if audio is None:
                raise StopIteration
            if isinstance(audio, tuple):
                audio, self.steps = audio
            if isinstance(audio, dict):
                if self.streamer is None:
                    self.emit(audio)
                else:
                    self.streamer.flush()
                    self.streamer.put_event(audio)
                continue
            break
        inputs = processor(
            audio,
            sampling_rate=MODEL_RATE,
            is_streaming=True,
            is_first_audio_chunk=self.first,
            language=LANGUAGE,
            return_tensors="pt",
        )
        self.first = False
        return inputs.to(model.device, dtype=model.dtype)


def _run_recognizer(chunks: queue.Queue, emit, stop: threading.Event) -> None:
    """Own one model stream and forward decoded text fragments to the event loop."""
    if not model_gate.acquire(blocking=False):
        emit({"type": "Error", "message": "ASR is serving another stream"})
        return
    try:
        stream = FeatureStream(chunks, emit)
        try:
            first_inputs = next(stream)
        except StopIteration:
            return
        streamer = MarkerAwareStreamer(
            processor.tokenizer, skip_prompt=True, skip_special_tokens=True
        )
        stream.streamer = streamer
        # Transformers detects a generator specifically for cache-aware input;
        # a generic Iterator is treated as a tensor by its model-input path.
        def input_features_generator():
            yield first_inputs.input_features[
                :, : processor.num_mel_frames_first_audio_chunk, :
            ]
            for inputs in stream:
                yield inputs.input_features

        kwargs = dict(first_inputs)
        kwargs["input_features"] = input_features_generator()
        kwargs["streamer"] = streamer
        kwargs["num_lookahead_tokens"] = LOOKAHEAD
        def generate():
            try:
                model.generate(**kwargs)
            except Exception as exc:
                emit({"type": "Error", "message": f"ASR inference failed: {exc}"})
                streamer.end()

        inference = threading.Thread(
            target=generate, daemon=True, name="nemotron-generate"
        )
        inference.start()
        # The streamer releases text in pieces that carry their own spacing and
        # can stop mid-word. The client expects one whole word per message and
        # puts the spaces in itself, so assemble words here.
        tail = ""
        for item in streamer:
            if stop.is_set():
                break
            if isinstance(item, dict):
                if (item.get("type") == "Marker" or _is_pause(item)) and tail.strip():
                    # Utterance over: the held text is final.
                    emit({"type": "Word", "text": tail.strip(), "start_time": 0.0})
                    tail = ""
                emit(item)  # a Marker or Step, ordered after the words before it
            elif item:
                tail += item
                words = tail.split()
                if words and not tail[-1].isspace():
                    tail = words.pop()  # may still be extended by the next piece
                else:
                    tail = ""
                for word in words:
                    emit({"type": "Word", "text": word, "start_time": 0.0})
        if tail.strip() and not stop.is_set():
            emit({"type": "Word", "text": tail.strip(), "start_time": 0.0})
        inference.join(timeout=10)
    except Exception as exc:
        emit({"type": "Error", "message": f"ASR inference failed: {exc}"})
    finally:
        model_gate.release()


@contextlib.asynccontextmanager
async def lifespan(_app):
    global processor, model
    processor = await asyncio.to_thread(AutoProcessor.from_pretrained, MODEL_ID)
    processor.set_num_lookahead_tokens(LOOKAHEAD)
    model = await asyncio.to_thread(
        AutoModelForRNNT.from_pretrained,
        MODEL_ID,
        dtype=torch.bfloat16,
        device_map="cuda:0",
    )
    model.eval()
    yield


app = FastAPI(lifespan=lifespan)


@app.get("/health")
@app.get("/api/build_info")
def health():
    return {
        "status": "ok",
        "engine": "nemotron-3.5-asr-streaming",
        "model": MODEL_ID,
        "language": LANGUAGE,
        "latency_ms": LOOKAHEAD * 80 + 80,
    }


@app.websocket("/api/asr-streaming")
async def streaming(ws: WebSocket):
    await ws.accept()
    loop = asyncio.get_running_loop()
    chunks: queue.Queue = queue.Queue(maxsize=64)
    stop = threading.Event()
    output: asyncio.Queue = asyncio.Queue(maxsize=128)
    pending = np.zeros(0, dtype=np.float32)
    frame_samples = int(INPUT_RATE * FRAME_SECONDS)
    # Transformers 5.17 advertises 4040 here, which librosa turns into 26 mel
    # frames although the model contract requires 25. Derive the exact window
    # from the declared mel-frame count and hop length (25 * 160 = 4000).
    first_samples = int(
        processor.num_mel_frames_first_audio_chunk
        * processor.feature_extractor.hop_length
    )
    chunk_samples = int(processor.num_samples_per_audio_chunk)
    needed = first_samples
    silent_frames = 0
    loud_frames = 0
    speaking = False
    elapsed = 0.0
    worker_started = False
    model_samples_received = 0
    pending_markers = []
    # Steps for audio not yet handed to the recogniser; they travel with the
    # next chunk so they are reported once that audio has been processed.
    step_backlog = []

    def emit(message):
        if not stop.is_set():
            asyncio.run_coroutine_threadsafe(output.put(message), loop)

    worker = threading.Thread(
        target=_run_recognizer,
        args=(chunks, emit, stop),
        daemon=True,
        name="nemotron-session",
    )

    async def send_output():
        while True:
            message = await output.get()
            if message is None:
                return
            if message.get("type") == "Word":
                message["start_time"] = max(0.0, elapsed - 0.32)
            await ws.send_bytes(_pack(message))

    sender = asyncio.create_task(send_output())
    await ws.send_bytes(_pack({"type": "Ready"}))
    try:
        while True:
            raw = await ws.receive_bytes()
            message = msgpack.unpackb(raw, raw=False)
            kind = message.get("type")
            if kind == "Marker":
                # Kyutai's original server delays markers by the ASR lookahead;
                # Unmute sends 0.5 s of silence after each marker specifically
                # to flush final tokens. Preserve that ordering contract.
                pending_markers.append(
                    (message["id"], model_samples_received + MODEL_RATE // 2)
                )
                continue
            if kind != "Audio":
                await output.put({"type": "Error", "message": "Expected Audio or Marker"})
                continue
            audio = np.asarray(message.get("pcm", []), dtype=np.float32)
            if audio.size == 0:
                continue
            elapsed += audio.size / INPUT_RATE
            # The client normally sends exact 80 ms frames. Endpointing is
            # deliberately conservative to avoid clipping mid-sentence pauses.
            rms = float(np.sqrt(np.mean(np.square(audio))))
            silent_frames = silent_frames + 1 if rms < SILENCE_RMS else 0
            loud_frames = 0 if rms < SILENCE_RMS else loud_frames + 1
            # Speech starts after a sustained loud run and ends after the
            # endpoint silence; between those the last state holds.
            if loud_frames >= ONSET_FRAMES:
                speaking = True
            elif silent_frames * FRAME_SECONDS >= ENDPOINT_SECONDS:
                speaking = False
            silence_probability = 0.02 if speaking else 0.95
            steps = max(1, round(audio.size / frame_samples))
            for _ in range(steps):
                step_backlog.append(
                    {"type": "Step", "step_idx": round(elapsed / FRAME_SECONDS), "prs": [0.0, 0.0, silence_probability]}
                )
            model_audio = _resample(audio)
            if DITHER:
                model_audio = model_audio + DITHER * _dither_rng.standard_normal(
                    model_audio.size, dtype=np.float32
                )
            model_samples_received += model_audio.size
            pending = np.concatenate((pending, model_audio))
            while pending.size >= needed:
                chunks.put_nowait((pending[:needed], step_backlog))
                step_backlog = []
                pending = pending[needed:]
                if not worker_started:
                    worker.start()
                    worker_started = True
                needed = chunk_samples
            while pending_markers and model_samples_received >= pending_markers[0][1]:
                marker_id, _ = pending_markers.pop(0)
                if pending.size:
                    chunks.put_nowait((np.pad(pending, (0, needed - pending.size)), step_backlog))
                    step_backlog = []
                    pending = np.zeros(0, dtype=np.float32)
                    needed = chunk_samples
                    if not worker_started:
                        worker.start()
                        worker_started = True
                chunks.put_nowait({"type": "Marker", "id": marker_id})
    except WebSocketDisconnect:
        pass
    finally:
        if pending.size:
            with contextlib.suppress(queue.Full):
                chunks.put_nowait((pending, step_backlog))
        with contextlib.suppress(queue.Full):
            chunks.put_nowait(None)
        if worker_started:
            await asyncio.to_thread(worker.join, 12)
        stop.set()
        await output.put(None)
        with contextlib.suppress(Exception):
            await sender


if __name__ == "__main__":
    uvicorn.run(app, host="0.0.0.0", port=8000, log_level="info")
