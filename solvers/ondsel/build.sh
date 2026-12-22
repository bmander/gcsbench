#!/bin/sh
# A virtual environment of the runner's own, with the solver in it.
set -e
cd "$(dirname "$0")"
python3 -m venv .venv
.venv/bin/pip install -q --disable-pip-version-check -r requirements.txt
