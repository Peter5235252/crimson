#!/bin/sh
# Regenerates src/shaders.zig from shaders/terminal.{vert,frag} using glslc.
set -eu
cd "$(dirname "$0")/.."
glslc --target-env=vulkan1.1 -O shaders/terminal.vert -o /tmp/cr_terminal.vert.spv
glslc --target-env=vulkan1.1 -O shaders/terminal.frag -o /tmp/cr_terminal.frag.spv
python3 - <<'PY'
import struct
def arr(name, path):
    data = open(path,'rb').read()
    words = struct.unpack('<%dI' % (len(data)//4), data)
    lines = [f"pub const {name} = [_]u32{{"]
    for i in range(0, len(words), 4):
        lines.append("    " + " ".join(f"0x{w:08x}," for w in words[i:i+4]))
    lines.append("};")
    return "\n".join(lines)
out = "// Generated from shaders/terminal.{vert,frag} with glslc (SPIR-V words for the Zig Vulkan host).\n"
out += arr("vert_spv", "/tmp/cr_terminal.vert.spv") + "\n\n" + arr("frag_spv", "/tmp/cr_terminal.frag.spv") + "\n"
open("src/shaders.zig","w").write(out)
PY
