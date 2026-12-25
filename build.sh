#!/bin/sh
# Build Crimson (pure-Blood app + host over SDL2/FreeType/Vulkan/Metal/D3D12).
set -eu
cd "$(dirname "$0")"
: "${BLOOD_HOME:=$HOME/.blood}"
export PATH="$BLOOD_HOME/bin:$PATH"
mkdir -p bin
blood build "${1:-crimson.main}" -o bin/crimson
# The same pure-Blood binary dispatches on argv[0]; this bundled command opens the
# graphical theme selector (`crimson config` works too). A regular copy, not a symlink:
# the Blood package loader rejects symlinks anywhere in the project tree.
cp -f bin/crimson bin/crimson-config
