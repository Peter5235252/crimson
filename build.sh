#!/bin/sh
# Build Crimson (Blood app + native Vulkan/Metal/D3D12 host).
set -eu
cd "$(dirname "$0")"
: "${BLOOD_HOME:=$HOME/.blood}"
export PATH="$BLOOD_HOME/bin:$PATH"
mkdir -p bin
exec blood build "${1:-crimson.main}" -o bin/crimson
