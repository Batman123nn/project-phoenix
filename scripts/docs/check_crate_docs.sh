#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
arch=docs/ARCHITECTURE.md
missing=0
for dir in crates/*/; do
    [ -f "$dir/Cargo.toml" ] || continue
    name=$(basename "$dir")
    if [ ! -f "$dir/README.md" ]; then
        echo "no README:            $name"
        missing=1
    fi
    if [ ! -f "$arch" ] || ! grep -qF "### \`$name\`" "$arch"; then
        echo "no ARCHITECTURE entry: $name"
        missing=1
    fi
done
[ "$missing" -eq 0 ] && echo "all crates documented"
exit "$missing"
