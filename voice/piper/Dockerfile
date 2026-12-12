# Piper speech sidecar: third-party Piper voices on the Pocket speech contract.
# CUDA and cuDNN come from the NVIDIA pip wheels (onnxruntime-gpu extras); the
# host supplies only the driver through the NVIDIA container runtime.
FROM ghcr.io/astral-sh/uv:0.12.12-trixie
WORKDIR /app
RUN uv venv /app/.venv --python 3.12
# piper-tts depends on the CPU `onnxruntime`, which shadows the GPU build when
# both are installed, so install it without dependencies and name them here.
RUN uv pip install --python /app/.venv/bin/python --no-deps piper-tts==1.9.0 \
 && uv pip install --python /app/.venv/bin/python \
      'onnxruntime-gpu[cuda,cudnn]==1.32.0' pathvalidate==3.3.1 \
      numpy==2.5.5 soxr==1.2.0 fastapi==0.165.2 uvicorn==0.56.0 \
      msgpack==1.2.4 websockets==17.4 python-multipart==0.0.34

# The trial voice, pinned to one upstream revision and checked by digest.
# More voices: drop <name>.onnx + <name>.onnx.json into the /voices volume.
ARG JARVIS_REV=37f8763122312665f091d1fc760abaf1f79b02cc
ADD --checksum=sha256:9791877d9c099fabbf30be2825e011451c39b3431e21e81e866f5b6507e72993 \
    https://huggingface.co/jgkawell/jarvis/resolve/${JARVIS_REV}/en/en_GB/jarvis/high/jarvis-high.onnx \
    /opt/voices/jarvis-high.onnx
ADD --checksum=sha256:d0b8772d81c1da2fcdfd79e90bff027f46f040450e1deb89b43a9f6b1946c5a7 \
    https://huggingface.co/jgkawell/jarvis/resolve/${JARVIS_REV}/en/en_GB/jarvis/high/jarvis-high.onnx.json \
    /opt/voices/jarvis-high.onnx.json

COPY server.py /app/server.py
ENTRYPOINT ["/app/.venv/bin/python", "/app/server.py"]
