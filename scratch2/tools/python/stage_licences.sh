#!/usr/bin/env bash
# Copies the licence files of the repository root into python/, so that maturin puts them in every wheel.
# Run it from anywhere; it works on the repository root next to this folder. It stops when a root file is missing,
# because maturin gives no error for a `license-files` entry that is not there.
set -euo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"
for source in LICENSE-MIT LICENSE-APACHE NOTICE; do
  if [ ! -f "$root/$source" ]; then
    echo "stage_licences: $root/$source is missing" >&2
    exit 1
  fi
  cp "$root/$source" "$root/python/$source"
done
