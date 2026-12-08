#!/usr/bin/env bash
# Fails when a workflow file under the given folder names a retired macOS runner (macos-13 or macos-14).
# Run: bash tools/check_runners.sh .github/workflows
set -euo pipefail
dir=${1:?usage: check_runners.sh FOLDER}
if grep -rn -E 'macos-1(3|4)([^0-9]|$)' "$dir" --include='*.yml' --include='*.yaml'; then
  echo "gate: ERROR: a workflow names a retired macOS runner (macos-13 or macos-14); use macos-15-intel or macos-15" >&2
  exit 1
fi
