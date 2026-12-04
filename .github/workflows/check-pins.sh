#!/usr/bin/env bash
# Usage: check-pins.sh WORKFLOW_DIR
# Each "uses:" line of WORKFLOW_DIR/*.yml must be: uses: OWNER/REPO[/PATH]@<40 hex characters> # TAG
set -euo pipefail
dir="${1:?usage: check-pins.sh WORKFLOW_DIR}"
pattern='^[[:space:]]*(-[[:space:]]+)?uses:[[:space:]]+[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(/[A-Za-z0-9_./-]+)?@[0-9a-f]{40}[[:space:]]+#[[:space:]]*[^[:space:]].*$'
status=0
for f in "$dir"/*.yml; do
  [ -e "$f" ] || continue
  while IFS= read -r line; do
    printf '%s\n' "$line" | grep -Eq "$pattern" || { echo "gate: ERROR: action not pinned by full commit hash in $f: $line" >&2; status=1; }
  done < <(grep -E '^[[:space:]]*(-[[:space:]]+)?uses:' "$f" || true)
done
exit "$status"
