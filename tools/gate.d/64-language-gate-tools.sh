#!/usr/bin/env bash
set -euo pipefail

BIN="$PWD/target/language-gate-tools/bin"
mkdir -p "$BIN"
for name in bash dirname readlink; do
  ln -sf "$(command -v "$name")" "$BIN/$name"
done

scripts=(kotlin/gate.sh php/gate.sh swift/gate.sh vb/gate.sh)
tools=(kotlinc php swift dotnet)
for index in "${!scripts[@]}"; do
  script="${scripts[$index]}"
  tool="${tools[$index]}"
  if grep -nE 'S[K]IPPED' "$script"; then
    echo "language gate still contains a skipped-tool check: $script" >&2
    exit 1
  fi
  if output=$(PATH="$BIN" "$BIN/bash" "$PWD/$script" 2>&1); then
    status=0
  else
    status=$?
  fi
  if [ "$status" -ne 1 ] || ! grep -Fxq "MISSING TOOL: $tool" <<<"$output"; then
    printf '%s\n' "$output" >&2
    echo "language gate did not fail for missing $tool: $script (status $status)" >&2
    exit 1
  fi
done

echo "Language gate scripts fail when their required tool is missing"
