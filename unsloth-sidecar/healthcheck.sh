#!/usr/bin/env bash
# Container-level health only: the control endpoint answers. Whether a GPU job works is shown by
# an executed job, never inferred from this.
exec /opt/unsloth-venv/bin/python -c \
  'import urllib.request,sys;urllib.request.urlopen("http://127.0.0.1:9891/healthz",timeout=4);sys.exit(0)'
