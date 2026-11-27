#!/usr/bin/env sh
# Regenerate the committed JSON Schemas (CI fails if they drift). Stored patches
# (panel, a1 … b4) share the `edit` schema.
set -e
cd "$(dirname "$0")/.."
for a in setup system edit; do
  cargo run -q -p katana -- schema "$a" > "schemas/katana-$a.schema.json"
done
