#!/bin/sh
# Regenerates src/shaders.rs from shaders/terminal.{vert,frag} using glslc.
set -eu
cd "$(dirname "$0")/.."
glslc --target-env=vulkan1.1 -O shaders/terminal.vert -o /tmp/cr_terminal.vert.spv
glslc --target-env=vulkan1.1 -O shaders/terminal.frag -o /tmp/cr_terminal.frag.spv
python3 - <<'PY'
import struct
def arr(name, path):
    data = open(path,'rb').read()
    words = struct.unpack('<%dI' % (len(data)//4), data)
    lines = [f"pub const {name}: [u32; {len(words)}] = ["]
    for i in range(0, len(words), 12):
        lines.append("    " + ", ".join(f"0x{w:08x}" for w in words[i:i+12]) + ",")
    lines.append("];")
    return "\n".join(lines)
out = "#![allow(non_upper_case_globals)]\n"
out += "// Generated from shaders/terminal.{vert,frag} with glslc (SPIR-V words for the Rust Vulkan host).\n"
out += arr("vert_spv", "/tmp/cr_terminal.vert.spv") + "\n\n" + arr("frag_spv", "/tmp/cr_terminal.frag.spv") + "\n"
open("src/shaders.rs","w").write(out)
PY
