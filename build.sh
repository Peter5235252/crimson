#!/bin/sh
# Build Crimson (pure-Blood app + host over SDL2/FreeType/Vulkan/Metal/D3D12).
set -eu
cd "$(dirname "$0")"
: "${BLOOD_HOME:=$HOME/.blood}"
export PATH="$BLOOD_HOME/bin:$PATH"
mkdir -p bin
exec blood build "${1:-crimson.main}" -o bin/crimson
