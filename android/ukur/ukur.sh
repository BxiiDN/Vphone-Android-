#!/bin/bash
set -euo pipefail
pip3 install -q --break-system-packages remotezip capstone pyimg4 2>&1 | tail -2
python3 "$(dirname "$0")/alamat.py" 0xfffffe00353e1324 0xfffffe0034d1a228 0xfffffe0034c059d8 0xfffffe0034c046b8 0xfffffe00353e13ec 0xfffffe00353efad4 0xfffffe00350cb0c8 0xfffffe00350fadfc 0xfffffe00352212b0 0xfffffe0034d51ce0 0xfffffe0034bdfce8
