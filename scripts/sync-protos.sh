#!/usr/bin/env bash
# Mirrors .proto files from the gameap-api repository into proto/.
# The mirror must stay byte-identical to upstream — never edit proto/ by hand.
#
# Usage:
#   scripts/sync-protos.sh                 # sync from ../gameap-api
#   GAMEAP_API_DIR=/path scripts/sync-protos.sh
set -euo pipefail

SRC="${GAMEAP_API_DIR:-"$(cd "$(dirname "$0")/../../gameap-api" && pwd)"}"
DST="$(cd "$(dirname "$0")/.." && pwd)/proto"

if [ ! -d "$SRC/pkg/proto" ]; then
    echo "error: '$SRC/pkg/proto' not found; set GAMEAP_API_DIR to a gameap-api checkout" >&2
    exit 1
fi

sync_tree() {
    mkdir -p "$2"
    rsync -a --delete -m --include='*/' --include='*.proto' --exclude='*' "$1/" "$2/"
}

sync_tree "$SRC/pkg/proto"        "$DST/pkg/proto"
sync_tree "$SRC/pkg/plugin/proto" "$DST/pkg/plugin/proto"
sync_tree "$SRC/pkg/plugin/sdk"   "$DST/pkg/plugin/sdk"

echo "Synced $(find "$DST" -name '*.proto' | wc -l | tr -d ' ') proto files from $SRC"
