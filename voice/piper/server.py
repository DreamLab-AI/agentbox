"""Piper speech sidecar: third-party Piper voices behind the Pocket speech contract.

Same HTTP and WebSocket surface as voice/pocket/server.py, so a consumer moves
by changing its base URL and voice name. Voices are standard Piper pairs
(<name>.onnx + <name>.onnx.json) found under PIPER_VOICE_DIRS and loaded once
at start. Audio is resampled to 24 kHz s16le mono, the rate every consumer of
the speech plane plays at, whatever the voice was trained at.

One synthesis runs at a time on each device. Requests interleave at sentence
boundaries and background requests wait while an interactive request is live.
Sentences longer than PIPER_MAX_SEGMENT_CHARS are cut at a word boundary before
synthesis.

PIPER_DEVICE=race loads every voice on both the GPU and the CPU. The opening
segment of an interactive request is synthesised on both and the first result
is used. Only segments up to PIPER_RACE_MAX_CHARS are raced: the CPU usually
wins those, while a long one is faster on the GPU alone. Other segments go to
whichever device is free, the GPU by preference.
"""
import asyncio
import concurrent.futures
import contextlib
import io
import logging
import os
import queue
import re
import threading
import time
import wave
from pathlib import Path

import msgpack
import numpy as np
import soxr
from fastapi import FastAPI, Form, HTTPException, WebSocket, WebSocketDisconnect
from fastapi.responses import Response, StreamingResponse
from piper_tts import PiperVoice, SynthesisConfig
from pydantic import BaseModel, Field
import uvicorn

LOG = logging.getLogger('piper-sidecar')
OUTPUT_RATE = 24000
BLOCK_BYTES = OUTPUT_RATE // 5 * 2  # 200 ms of s16le mono per streamed block
WS_FRAME = 1920  # samples per WebSocket audio message: 80 ms, as Pocket sends
VOICE_DIRS = [Path(p) for p in os.environ.get('PIPER_VOICE_DIRS', '/opt/voices:/voices').split(':') if p]
REQUESTED_DEVICE = os.environ.get('PIPER_DEVICE', 'cuda').lower()
REQUESTED_DEFAULT = os.environ.get('PIPER_DEFAULT_VOICE', '')
UNKNOWN_VOICE = os.environ.get('PIPER_UNKNOWN_VOICE', 'fallback').lower()
MAX_SEGMENT = int(os.environ.get('PIPER_MAX_SEGMENT_CHARS', '300'))
SENTENCE_SILENCE = float(os.environ.get('PIPER_SENTENCE_SILENCE', '0.2'))
# Longer segments are not raced: the GPU wins them, and the CPU run slows it.
# The WebSocket sends audio this far ahead of real time and no further. This
# is the listener's playback buffer: the browser player has no concealment, so
# every late frame is an audible dropout. Keep it below the web backend's own
# lead (UNMUTE_AUDIO_LEAD_FRAMES x 80 ms): the backend releases a held frame
# only when another message arrives, so a larger lead here strands audio.
WS_LEAD_SECONDS = float(os.environ.get('PIPER_WS_LEAD_SECONDS', '0.8'))
RACE_MAX_CHARS = int(os.environ.get('PIPER_RACE_MAX_CHARS', '120'))
WARMUP = (
    'Ready.',
    'All systems are online and running normally.',
    'Good evening. I have finished the checks you asked for, and everything in the house is exactly as you left it.',
)

voices = {}
# Voice name to its loaded copies as (device, model), preferred device first.
engines = {}
# One synthesis at a time per device, whichever voice it is for.
gates = {'cuda': threading.Lock(), 'cpu': threading.Lock()}
state = dict(default=None, device='unloaded', warmup_ms=None, wins={'cuda': 0, 'cpu': 0})
waiters_lock = threading.Lock()
interactive_waiters = 0


def discover():
    """Map voice name to model path for every complete Piper pair in VOICE_DIRS."""
    found = {}
    for directory in VOICE_DIRS:
        if not directory.is_dir():
            continue
        for model in sorted(directory.rglob('*.onnx')):
            # Split streaming models sit beside the full model and are not voices.
            if model.name.endswith(('.encoder.onnx', '.decoder.onnx')):
                continue
            if model.with_name(model.name + '.json').is_file():
                found.setdefault(model.stem, model)
    return found


def load_voices():
    use_cuda = REQUESTED_DEVICE in ('cuda', 'race')
    devices = set()
    for name, path in discover().items():
        voice = PiperVoice.load(path, use_cuda=use_cuda)
        # onnxruntime falls back to CPU without raising when CUDA cannot start,
        # so report the provider the session really got.
        device = 'cuda' if voice.session.get_providers()[0] == 'CUDAExecutionProvider' else 'cpu'
        devices.add(device)
        voices[name] = voice
        engines[name] = [(device, voice)]
        # A race needs a second copy on the CPU; without a working GPU the
        # first copy is already there and there is nothing to race.
        if REQUESTED_DEVICE == 'race' and device == 'cuda':
            engines[name].append(('cpu', PiperVoice.load(path, use_cuda=False)))
    if not voices:
        raise RuntimeError(f'No Piper voices (<name>.onnx + <name>.onnx.json) under {VOICE_DIRS}')
    state['default'] = REQUESTED_DEFAULT if REQUESTED_DEFAULT in voices else sorted(voices)[0]
    state['device'] = 'cpu' if 'cpu' in devices else 'cuda'
    if state['device'] == 'cuda' and REQUESTED_DEVICE == 'race':
        state['device'] = 'race'
    if use_cuda and state['device'] == 'cpu':
        LOG.warning('PIPER_DEVICE=%s but the CUDA provider did not load; synthesising on CPU', REQUESTED_DEVICE)
    # The first run on CUDA, and the first run at each new length, is slow.
    started = time.monotonic()
    for copies in engines.values():
        for _, voice in copies:
            for sentence in WARMUP:
                for _ in voice.synthesize(sentence):
                    pass
    state['warmup_ms'] = round((time.monotonic() - started) * 1000)


@contextlib.asynccontextmanager
async def lifespan(app):
    await asyncio.to_thread(load_voices)
    yield
    voices.clear()
    engines.clear()


app = FastAPI(lifespan=lifespan)


@app.get('/health')
@app.get('/api/build_info')
def health():
    return dict(
        status='ok', engine='piper', device=state['device'], requested_device=REQUESTED_DEVICE,
        sample_rate=OUTPUT_RATE, voices=sorted(voices), default=state['default'],
        warmup_ms=state['warmup_ms'], workers={'shared': 1},
        # Segments won by each device when both were raced.
        race_wins=dict(state['wins']),
    )


@app.get('/v1/voices')
def list_voices():
    return dict(
        voices=sorted(voices), default=state['default'],
        native_sample_rates={name: voice.config.sample_rate for name, voice in voices.items()},
        unknown_voice=UNKNOWN_VOICE,
    )


def resolve_voice(name):
    """Return a loaded voice name; unknown names fall back or are refused."""
    if name in voices:
        return name
    if UNKNOWN_VOICE == 'reject':
        raise HTTPException(400, 'Unknown Piper voice; see /v1/voices')
    return state['default']


def to_output(chunk):
    """One Piper sentence as 24 kHz s16le bytes."""
    audio = chunk.audio_float_array
    if chunk.sample_rate != OUTPUT_RATE:
        audio = soxr.resample(audio, chunk.sample_rate, OUTPUT_RATE)
    return (np.clip(audio, -1, 1) * 32767).astype('<i2').tobytes()


def split_text(text, limit=MAX_SEGMENT):
    """Sentences, with any longer than the limit cut at a word boundary.

    Piper synthesises a sentence in one inference whose memory grows with the
    square of its length, so unpunctuated input must not reach it whole. Each
    item is (segment, ends_sentence).
    """
    segments = []
    for sentence in re.split(r'(?<=[.!?])\s+', text.strip()):
        pieces = []
        current = ''
        for word in sentence.split():
            while len(word) > limit:
                if current:
                    pieces.append(current)
                    current = ''
                pieces.append(word[:limit])
                word = word[limit:]
            if current and len(current) + 1 + len(word) > limit:
                pieces.append(current)
                current = word
            else:
                current = f'{current} {word}' if current else word
        if current:
            pieces.append(current)
        segments.extend((piece, index == len(pieces) - 1) for index, piece in enumerate(pieces))
    return segments


def acquire(foreground, stop, devices=('cuda', 'cpu')):
    """Take the gate of the first free device and return its name, or None once stopped.

    Background callers wait while any interactive request is live.
    """
    while not stop.is_set():
        if foreground or interactive_waiters == 0:
            for device in devices:
                if gates[device].acquire(blocking=False):
                    return device
        stop.wait(.01)
    return None


def synthesise(copies, segment, config, foreground, stop, race):
    """One segment as a list of 24 kHz s16le sentences, or None once stopped.

    Normally the segment runs on the first free device. In a race it runs on
    every device and the first result is used; an inference cannot be
    cancelled, so the slower device finishes its run and the result is dropped.
    """
    models = dict(copies)

    def run(device):
        return [to_output(chunk) for chunk in models[device].synthesize(segment, syn_config=config)]

    if not race or len(models) < 2 or len(segment) > RACE_MAX_CHARS:
        device = acquire(foreground, stop, tuple(models))
        if device is None:
            return None
        try:
            return run(device)
        finally:
            gates[device].release()

    results = queue.Queue()
    decided = threading.Event()

    def contend(device):
        try:
            # A device still busy when the other has finished never starts.
            while not gates[device].acquire(timeout=.01):
                if decided.is_set() or stop.is_set():
                    results.put((device, None))
                    return
            try:
                results.put((device, None if decided.is_set() else run(device)))
            finally:
                gates[device].release()
        except Exception as exc:
            results.put((device, exc))

    for device in models:
        threading.Thread(target=contend, args=(device,), daemon=True).start()
    failure = None
    for _ in models:
        while True:
            if stop.is_set():
                decided.set()
                return None
            try:
                device, result = results.get(timeout=.05)
                break
            except queue.Empty:
                pass
        if isinstance(result, list):
            decided.set()
            state['wins'][device] += 1
            return result
        failure = result if isinstance(result, Exception) else failure
    if failure is not None:
        raise failure
    return None


async def pcm_audio(text, voice, priority='interactive', speed=1.0, race=True):
    """Stream a text as 200 ms blocks. `race` allows the opening segment of an
    interactive request to run on every device; a caller continuing earlier
    speech passes False, because only the first audio is latency-critical."""
    loop = asyncio.get_running_loop()
    output = asyncio.Queue(maxsize=4)
    stop = threading.Event()
    model = voices[voice]
    copies = engines[voice]
    # Piper's length_scale is a duration multiplier, so a faster voice divides it.
    config = SynthesisConfig(length_scale=model.config.length_scale / speed)
    silence = b'\0\0' * int(OUTPUT_RATE * SENTENCE_SILENCE)

    def put(value):
        future = asyncio.run_coroutine_threadsafe(output.put(value), loop)
        while not stop.is_set():
            try:
                future.result(timeout=.05)
                return True
            except concurrent.futures.TimeoutError:
                pass
        future.cancel()
        return False

    def produce():
        global interactive_waiters
        foreground = priority == 'interactive'
        # Counted for the whole request, not only while queued, so a background
        # request cannot take the gate between an interactive request's sentences.
        if foreground:
            with waiters_lock:
                interactive_waiters += 1
        try:
            pause = False
            for index, (segment, ends_sentence) in enumerate(split_text(text)):
                # Each segment runs under a device gate, so another request can
                # take its turn between them.
                sentences = synthesise(copies, segment, config, foreground, stop, race and foreground and index == 0)
                if sentences is None:
                    return
                for pcm in sentences:
                    if pause:
                        pcm = silence + pcm
                    pause = True
                    for offset in range(0, len(pcm), BLOCK_BYTES):
                        if not put(pcm[offset:offset + BLOCK_BYTES]):
                            return
                # No pause inside a sentence that was cut only for its length.
                pause = ends_sentence
            put(None)
        except Exception as exc:
            put(exc)
        finally:
            if foreground:
                with waiters_lock:
                    interactive_waiters -= 1

    thread = threading.Thread(target=produce, daemon=True)
    thread.start()
    try:
        while True:
            value = await output.get()
            if value is None:
                break
            if isinstance(value, Exception):
                raise value
            yield value
    finally:
        stop.set()
        await asyncio.to_thread(thread.join)


class SpeechRequest(BaseModel):
    input: str = Field(min_length=1, max_length=30000)
    voice: str = ''
    model: str = 'piper'
    stream: bool = False
    response_format: str = 'wav'
    speed: float = Field(default=1, ge=.5, le=2)
    priority: str = 'interactive'


@app.post('/v1/audio/speech')
async def speech(request: SpeechRequest):
    voice = resolve_voice(request.voice)
    if request.response_format not in ('pcm', 'wav'):
        raise HTTPException(400, 'Supported formats: pcm (streaming), wav (complete file)')
    if request.priority not in ('interactive', 'background'):
        raise HTTPException(400, 'Invalid priority')
    headers = {'X-Sample-Rate': str(OUTPUT_RATE), 'X-Audio-Format': 's16le', 'X-Voice': voice}
    audio = pcm_audio(request.input, voice, request.priority, request.speed)
    if request.stream and request.response_format == 'pcm':
        return StreamingResponse(audio, media_type='audio/pcm', headers=headers)
    pcm = b''.join([chunk async for chunk in audio])
    if request.response_format == 'pcm':
        return Response(pcm, media_type='audio/pcm', headers=headers)
    data = io.BytesIO()
    with wave.open(data, 'wb') as wav:
        wav.setnchannels(1)
        wav.setsampwidth(2)
        wav.setframerate(OUTPUT_RATE)
        wav.writeframes(pcm)
    return Response(data.getvalue(), media_type='audio/wav', headers=headers)


@app.post('/tts')
async def tts(text: str = Form(...), voice: str = Form('')):
    return await speech(SpeechRequest(input=text, voice=voice))


@app.websocket('/api/tts_streaming')
async def streaming(ws: WebSocket):
    """Incremental text / PCM MessagePack contract used by the web voice client.

    Text accumulates to a sentence, 160 characters or 250ms idle; Eos flushes.
    Text timestamps are sentence-level approximations, not forced alignment.
    """
    await ws.accept()
    try:
        voice = resolve_voice(ws.query_params.get('voice') or '')
    except HTTPException:
        await ws.send_bytes(msgpack.packb(dict(type='Error', message='Unknown Piper voice')))
        await ws.close()
        return
    queue = asyncio.Queue(maxsize=64)

    async def receive():
        buffer = ''
        while True:
            try:
                raw = await asyncio.wait_for(ws.receive_bytes(), timeout=.25)
            except asyncio.TimeoutError:
                if buffer.strip():
                    await queue.put(buffer)
                    buffer = ''
                continue
            message = msgpack.unpackb(raw)
            if message['type'] == 'Eos':
                if buffer.strip():
                    await queue.put(buffer)
                await queue.put(None)
                return
            if message['type'] != 'Text':
                raise ValueError('Only Text and Eos messages supported')
            # The web backend sends one stripped word per message, so the
            # space between words has to be put back here.
            word = message['text']
            if buffer and word and not buffer[-1].isspace() and not word[0].isspace():
                buffer += ' '
            buffer += word
            if len(buffer) > 160 or re.search(r'[.!?]\s*$', buffer):
                await queue.put(buffer)
                buffer = ''

    # Synthesis runs ahead of sending. The web backend forwards queued audio to
    # the browser only when another message reaches it, so frames must keep
    # arriving at playback pace while the next sentence is being synthesised.
    outbox = asyncio.Queue(maxsize=125)  # ten seconds of frames

    async def generate():
        first = True
        while True:
            text = await queue.get()
            if text is None:
                await outbox.put(None)
                return
            # The client joins these as they arrive, so later segments carry
            # the space that separates them from the one before.
            await outbox.put(text.strip() if first else ' ' + text.strip())
            # Fixed 80 ms frames, as Pocket sends; the last frame of each text
            # is padded with silence to the full length.
            pending = np.empty(0, dtype=np.float32)
            async with contextlib.aclosing(pcm_audio(text, voice, race=first)) as stream:
                async for pcm in stream:
                    pending = np.concatenate([pending, np.frombuffer(pcm, dtype='<i2').astype(np.float32)/32768])
                    while len(pending) >= WS_FRAME:
                        frame, pending = pending[:WS_FRAME], pending[WS_FRAME:]
                        await outbox.put(frame)
            if len(pending):
                await outbox.put(np.pad(pending, (0, WS_FRAME - len(pending))))
            first = False

    async def send():
        samples = 0
        started = None
        while True:
            item = await outbox.get()
            if item is None:
                return
            if isinstance(item, str):
                at = samples / OUTPUT_RATE
                await ws.send_bytes(msgpack.packb(dict(type='Text', text=item, start_s=at, stop_s=at)))
                continue
            now = time.monotonic()
            # After a wait for text the clock restarts, so the pause is not
            # made up by a burst.
            if started is None or samples / OUTPUT_RATE - (now - started) < -WS_LEAD_SECONDS:
                started = now - samples / OUTPUT_RATE
            ahead = samples / OUTPUT_RATE - (now - started) - WS_LEAD_SECONDS
            if ahead > 0:
                await asyncio.sleep(ahead)
            samples += WS_FRAME
            await ws.send_bytes(msgpack.packb(dict(type='Audio', pcm=item.tolist()), use_single_float=True))

    await ws.send_bytes(msgpack.packb(dict(type='Ready')))
    receiver = asyncio.create_task(receive())
    generator = asyncio.create_task(generate())
    sender = asyncio.create_task(send())
    try:
        # The sender ends after the last frame; an earlier end is a failure.
        done, _ = await asyncio.wait([receiver, generator, sender], return_when=asyncio.FIRST_EXCEPTION)
        for task in done:
            task.result()
    except (WebSocketDisconnect, RuntimeError):
        pass
    except Exception as exc:
        with contextlib.suppress(Exception):
            await ws.send_bytes(msgpack.packb(dict(type='Error', message=str(exc))))
    finally:
        for task in (receiver, generator, sender):
            task.cancel()
        await asyncio.gather(receiver, generator, sender, return_exceptions=True)
        # The peer has usually gone already; closing then raises.
        with contextlib.suppress(Exception):
            await ws.close()


if __name__ == '__main__':
    logging.basicConfig(level=logging.INFO)
    uvicorn.run(app, host='0.0.0.0', port=int(os.environ.get('PIPER_PORT', '8000')))
