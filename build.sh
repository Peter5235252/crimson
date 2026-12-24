#!/bin/sh
# Build Crimson with the pinned Blood toolchain and the wgpu-native C wrapper.
set -eu
cd "$(dirname "$0")"
: "${BLOOD_HOME:=$HOME/.blood}"
export PATH="$BLOOD_HOME/bin:$PATH"
: "${BLOOD_CC:=$PWD/tools/wgpu-cc}"
export BLOOD_CC
mkdir -p bin
exec blood build "${1:-crimson.main}" -o bin/crimson
