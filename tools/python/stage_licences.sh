#!/usr/bin/env bash
# Copies the root licence files into python/ so that maturin puts them in the wheel.
# Run from the repository root before each `maturin build`; stops when a root file is missing.
set -euo pipefail
for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
  if [ ! -f "$name" ]; then
    echo "stage_licences.sh: root file $name is missing" >&2
    exit 1
  fi
  cp "$name" "python/$name"
done
