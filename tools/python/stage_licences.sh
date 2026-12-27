#!/usr/bin/env bash
set -euo pipefail

root=$(pwd)
for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
  if [[ ! -f "$root/$name" ]]; then
    echo "missing repository licence file: $name" >&2
    exit 1
  fi
done
cp "$root/LICENSE-MIT" "$root/LICENSE-APACHE" "$root/NOTICE" "$root/python/"
