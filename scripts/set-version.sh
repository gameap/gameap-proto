#!/usr/bin/env bash
# Keeps the single release version in sync across the repository:
#   rust/Cargo.toml   [workspace.package] version + the gameap-proto pinned dep version
#   js/package.json   version
#   assemblyscript/package.json  version
#
# Usage:
#   scripts/set-version.sh 0.2.0          # set everywhere
#   scripts/set-version.sh --check v0.2.0 # verify everything matches (used by release CI)
set -euo pipefail
cd "$(dirname "$0")/.."

MODE=set
if [ "${1:-}" = "--check" ]; then
    MODE=check
    shift
fi
VERSION="${1:?usage: set-version.sh [--check] X.Y.Z}"
VERSION="${VERSION#v}"

cargo_version=$(sed -n '/^\[workspace\.package\]/,/^\[/s/^version = "\([^"]*\)"/\1/p' rust/Cargo.toml)
js_version=$(node -p "require('./js/package.json').version")
as_version=$(node -p "require('./assemblyscript/package.json').version")

if [ "$MODE" = "check" ]; then
    status=0
    for entry in "rust/Cargo.toml=$cargo_version" "js/package.json=$js_version" "assemblyscript/package.json=$as_version"; do
        file="${entry%%=*}"
        found="${entry#*=}"
        if [ "$found" != "$VERSION" ]; then
            echo "MISMATCH: $file has version $found, expected $VERSION" >&2
            status=1
        fi
    done
    [ "$status" -eq 0 ] && echo "All versions match $VERSION"
    exit "$status"
fi

perl -0pi -e "s/(\[workspace\.package\]\nversion = \")[^\"]+/\${1}$VERSION/" rust/Cargo.toml
perl -0pi -e "s/(gameap-proto = \{ path = \"gameap-proto\", version = \")=[^\"]+/\${1}=$VERSION/" rust/Cargo.toml
for pkg in js/package.json assemblyscript/package.json; do
    node -e "
        const fs = require('fs');
        const path = '$pkg';
        const data = JSON.parse(fs.readFileSync(path, 'utf8'));
        data.version = '$VERSION';
        fs.writeFileSync(path, JSON.stringify(data, null, 2) + '\n');
    "
done
(cd rust && cargo update --workspace --quiet 2>/dev/null || true)
echo "Version set to $VERSION"
