"""Contract tests without loading real model weights."""
import io
import wave
from types import SimpleNamespace
from unittest.mock import patch

import msgpack
import numpy as np
from fastapi.testclient import TestClient
import server

NATIVE_RATE = 22050


class FakeVoice:
    """Two sentences of one second each at the voice's native 22.05 kHz."""

    config = SimpleNamespace(sample_rate=NATIVE_RATE, length_scale=1.15)
    session = SimpleNamespace(get_providers=lambda: ['CPUExecutionProvider'])

    def __init__(self):
        self.length_scales = []

    def synthesize(self, text, syn_config=None):
        if syn_config is not None:
            self.length_scales.append(syn_config.length_scale)
        for _ in range(2):
            yield SimpleNamespace(audio_float_array=np.full(NATIVE_RATE, .1, dtype=np.float32), sample_rate=NATIVE_RATE)


def client_with(fake, tmp_path, **settings):
    (tmp_path / 'jarvis-high.onnx').write_bytes(b'')
    (tmp_path / 'jarvis-high.onnx.json').write_text('{}')
    # A model without its config, and split streaming files, are not voices.
    (tmp_path / 'orphan.onnx').write_bytes(b'')
    (tmp_path / 'jarvis-high.encoder.onnx').write_bytes(b'')
    values = dict(VOICE_DIRS=[tmp_path], SENTENCE_SILENCE=0.2, UNKNOWN_VOICE='fallback', REQUESTED_DEFAULT='')
    values.update(settings)
    patches = [patch.object(server, key, value) for key, value in values.items()]
    patches.append(patch.object(server.PiperVoice, 'load', return_value=fake))
    return patches


def run(patches):
    stack = __import__('contextlib').ExitStack()
    for item in patches:
        stack.enter_context(item)
    return stack


def test_http_contract(tmp_path):
    fake = FakeVoice()
    with run(client_with(fake, tmp_path)), TestClient(server.app) as client:
        health = client.get('/health').json()
        assert health['device'] == 'cpu' and health['requested_device'] in ('cuda', 'cpu')
        assert health['voices'] == ['jarvis-high'] and health['default'] == 'jarvis-high'
        assert client.get('/api/build_info').status_code == 200
        assert client.get('/v1/voices').json()['native_sample_rates'] == {'jarvis-high': NATIVE_RATE}

        # Two one-second chunks resampled to 24 kHz, plus 0.2 s between them.
        response = client.post('/v1/audio/speech', json={'input': 'Hello there.'})
        with wave.open(io.BytesIO(response.content)) as wav:
            assert wav.getframerate() == 24000 and wav.getnchannels() == 1 and wav.getsampwidth() == 2
            assert wav.getnframes() == 2 * 24000 + 4800

        assert client.post('/v1/audio/speech', json={'input': 'Hello.', 'response_format': 'mp3'}).status_code == 400
        assert client.post('/v1/audio/speech', json={'input': 'Hello.', 'priority': 'urgent'}).status_code == 400

        # The exact request VisionFlow sends, with a Pocket voice name it may still hold.
        response = client.post('/v1/audio/speech', json={
            'model': 'pocket-tts', 'input': 'Hello.', 'voice': 'alba', 'response_format': 'pcm', 'speed': 1.0, 'stream': True,
        })
        assert response.status_code == 200 and response.headers['x-voice'] == 'jarvis-high'
        assert response.headers['x-sample-rate'] == '24000'
        samples = np.frombuffer(response.content, dtype='<i2')
        assert len(samples) == 2 * 24000 + 4800
        assert 3000 < samples[12000] < 3600 and samples[24000 + 2400] == 0


def test_speed_scales_the_voice_length(tmp_path):
    fake = FakeVoice()
    with run(client_with(fake, tmp_path)), TestClient(server.app) as client:
        fake.length_scales.clear()
        client.post('/v1/audio/speech', json={'input': 'Hello.'})
        client.post('/v1/audio/speech', json={'input': 'Hello.', 'speed': 2})
        assert fake.length_scales == [1.15, 0.575]


def test_unknown_voice_can_be_refused(tmp_path):
    with run(client_with(FakeVoice(), tmp_path, UNKNOWN_VOICE='reject')), TestClient(server.app) as client:
        assert client.post('/v1/audio/speech', json={'input': 'Hello.', 'voice': '../../bad'}).status_code == 400
        assert client.post('/v1/audio/speech', json={'input': 'Hello.', 'voice': 'jarvis-high'}).status_code == 200


def test_incremental_web_contract(tmp_path):
    with run(client_with(FakeVoice(), tmp_path)), TestClient(server.app) as client:
        with client.websocket_connect('/api/tts_streaming?voice=jarvis-high') as ws:
            assert msgpack.unpackb(ws.receive_bytes())['type'] == 'Ready'
            # One stripped word per message, as the web backend sends them.
            ws.send_bytes(msgpack.packb({'type': 'Text', 'text': 'Hello'}))
            ws.send_bytes(msgpack.packb({'type': 'Text', 'text': 'there.'}))
            ws.send_bytes(msgpack.packb({'type': 'Eos'}))
            text = msgpack.unpackb(ws.receive_bytes())
            assert text['type'] == 'Text' and text['text'] == 'Hello there.'
            audio = msgpack.unpackb(ws.receive_bytes())
            assert audio['type'] == 'Audio' and len(audio['pcm']) == 1920


def test_long_input_is_cut_before_synthesis():
    assert server.split_text('One. Two three!  Four?') == [('One.', True), ('Two three!', True), ('Four?', True)]
    # An unpunctuated run is cut at word boundaries, with no pause inside it.
    pieces = server.split_text('word ' * 200, limit=50)
    assert all(len(piece) <= 50 for piece, _ in pieces)
    assert [end for _, end in pieces] == [False] * (len(pieces) - 1) + [True]
    assert ' '.join(piece for piece, _ in pieces) == ('word ' * 200).strip()
    # A single token longer than the limit is cut hard.
    assert [len(piece) for piece, _ in server.split_text('x' * 120, limit=50)] == [50, 50, 20]
    assert server.split_text('   ') == []


def test_background_waits_for_a_live_interactive_request():
    import threading
    stop = threading.Event()
    with patch.object(server, 'interactive_waiters', 1):
        stop_soon = threading.Timer(.1, stop.set)
        stop_soon.start()
        assert server.acquire(False, stop) is None
        assert server.acquire(True, threading.Event()) == 'cuda'
        # With the first device busy the next one is taken.
        assert server.acquire(True, threading.Event()) == 'cpu'
        server.gates['cuda'].release()
        server.gates['cpu'].release()
    assert server.acquire(False, threading.Event(), ('cpu',)) == 'cpu'
    server.gates['cpu'].release()


class TimedVoice(FakeVoice):
    """A voice whose inference takes a fixed time and records what it was asked."""

    def __init__(self, delay, level, provider):
        super().__init__()
        self.delay, self.level, self.asked = delay, level, []
        self.session = SimpleNamespace(get_providers=lambda: [provider])

    def synthesize(self, text, syn_config=None):
        import time
        self.asked.append(text)
        time.sleep(self.delay)
        yield SimpleNamespace(audio_float_array=np.full(NATIVE_RATE, self.level, dtype=np.float32), sample_rate=NATIVE_RATE)


def test_race_serves_the_faster_device_for_the_opening_segment_only(tmp_path):
    gpu = TimedVoice(.3, .1, 'CUDAExecutionProvider')
    cpu = TimedVoice(.02, .2, 'CPUExecutionProvider')
    patches = client_with(None, tmp_path, REQUESTED_DEVICE='race', WARMUP=())
    patches[-1] = patch.object(server.PiperVoice, 'load', side_effect=lambda path, use_cuda: gpu if use_cuda else cpu)
    with run(patches), patch.dict(server.state['wins'], {'cuda': 0, 'cpu': 0}), TestClient(server.app) as client:
        assert client.get('/health').json()['device'] == 'race'
        response = client.post('/v1/audio/speech', json={'input': 'One. Two.', 'response_format': 'pcm'})
        samples = np.frombuffer(response.content, dtype='<i2')
        # The opening segment comes from the faster CPU copy (level 0.2) ...
        assert 6000 < samples[12000] < 7000
        # ... and so does the second: the GPU is still finishing the run it
        # lost, so the free device takes it, and it is not raced.
        assert 6000 < samples[24000 + 4800 + 12000] < 7000
        assert gpu.asked == ['One.'] and cpu.asked == ['One.', 'Two.']
        assert client.get('/health').json()['race_wins'] == {'cuda': 0, 'cpu': 1}
        # A long opening segment is not raced either.
        client.post('/v1/audio/speech', json={'input': 'long ' * 30})
        assert (gpu.asked + cpu.asked).count(('long ' * 30).strip()) == 1
        # A background request runs once, on one device.
        client.post('/v1/audio/speech', json={'input': 'Three.', 'priority': 'background'})
        assert (gpu.asked + cpu.asked).count('Three.') == 1
