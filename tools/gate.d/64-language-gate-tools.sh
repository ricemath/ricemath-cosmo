repo="$PWD"
bin="$repo/target/language-gate-tools/bin"
out="$repo/target/language-gate-tools/output"
mkdir -p "$bin" "$out"
for name in bash dirname readlink; do
  ln -sf "$(command -v "$name")" "$bin/$name"
done

for entry in "kotlin kotlinc" "php php" "swift swift" "vb dotnet"; do
  set -- $entry
  language="$1"
  tool="$2"
  output="$out/$language.txt"
  if PATH="$bin" bash "$repo/$language/gate.sh" >"$output" 2>&1; then
    status=0
  else
    status=$?
  fi
  if [ "$status" -ne 1 ] || ! grep -Fxq "MISSING TOOL: $tool" "$output"; then
    cat "$output" >&2
    echo "language gate check failed: $language (status $status)" >&2
    exit 1
  fi
  if grep -n 'S[K]IPPED' "$repo/$language/gate.sh"; then
    echo "language gate check failed: skipped check remains in $language/gate.sh" >&2
    exit 1
  fi
done

echo "Language gates fail with the named missing tool"
