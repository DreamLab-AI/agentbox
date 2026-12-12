"""Time to first audio and real-time factor for a speech sidecar.

    python3 -I bench.py http://127.0.0.1:8899 [voice] [rounds]

Sends the streaming PCM request the estate's consumers send and reports, per
sentence length, the median time until the first audio bytes arrive and the
ratio of synthesis time to audio duration (below 1 is faster than real time).
Run it against PIPER_DEVICE=cuda and PIPER_DEVICE=cpu to compare.
"""
import json
import statistics
import sys
import time
import urllib.request

SENTENCES = {
    'short': 'Certainly.',
    'medium': 'Good evening. All systems are online and running normally.',
    'long': 'I have finished the checks you asked for, and everything in the house is exactly as you left it, '
            'although the kitchen light has been on since this morning. Shall I turn it off and put the kettle on?',
}


def once(base, voice, text):
    body = json.dumps(dict(input=text, voice=voice, response_format='pcm', stream=True)).encode()
    request = urllib.request.Request(base.rstrip('/') + '/v1/audio/speech', body, {'Content-Type': 'application/json'})
    started = time.monotonic()
    first = None
    size = 0
    with urllib.request.urlopen(request, timeout=120) as response:
        rate = int(response.headers.get('X-Sample-Rate', 24000))
        while True:
            block = response.read(4096)
            if not block:
                break
            if first is None:
                first = time.monotonic() - started
            size += len(block)
    total = time.monotonic() - started
    return first, total, size / 2 / rate


def main():
    base = sys.argv[1] if len(sys.argv) > 1 else 'http://127.0.0.1:8899'
    voice = sys.argv[2] if len(sys.argv) > 2 else ''
    rounds = int(sys.argv[3]) if len(sys.argv) > 3 else 10
    with urllib.request.urlopen(base.rstrip('/') + '/health', timeout=10) as response:
        health = json.load(response)
    print(f"engine={health.get('engine')} device={health.get('device')} rounds={rounds}")
    for name, text in SENTENCES.items():
        runs = [once(base, voice, text) for _ in range(rounds)]
        first = [run[0] * 1000 for run in runs]
        factor = [run[1] / run[2] for run in runs]
        print(f'{name:6} first audio median {statistics.median(first):6.0f} ms  worst {max(first):6.0f} ms  '
              f'real-time factor {statistics.median(factor):.3f}  audio {runs[0][2]:.1f} s')


if __name__ == '__main__':
    main()
