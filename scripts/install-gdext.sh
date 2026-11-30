#!/usr/bin/env bash
# Copy built arkham_gdext cdylib into the Godot addon bin folder.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
BIN="$ROOT/addons/arkham_rules/bin"
mkdir -p "$BIN"

PROFILE="${1:-debug}"
SRC_DIR="$ROOT/target/$PROFILE"

copy_one() {
  local src="$1" dest="$2"
  if [[ -f "$src" ]]; then
    cp -f "$src" "$dest"
    echo "installed $dest"
  fi
}

copy_one "$SRC_DIR/libarkham_gdext.so" "$BIN/libarkham_gdext.so"
copy_one "$SRC_DIR/arkham_gdext.dll" "$BIN/arkham_gdext.dll"
copy_one "$SRC_DIR/libarkham_gdext.dylib" "$BIN/libarkham_gdext.dylib"

if [[ ! -f "$BIN/libarkham_gdext.so" && ! -f "$BIN/arkham_gdext.dll" && ! -f "$BIN/libarkham_gdext.dylib" ]]; then
  echo "error: no cdylib found under $SRC_DIR — run: cargo build -p arkham_gdext${PROFILE:+ --$PROFILE}" >&2
  exit 1
fi
