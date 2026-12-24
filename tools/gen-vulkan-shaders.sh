#!/bin/sh
# Regenerates host_shaders.blood from shaders/terminal.{vert,frag} using glslc.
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
    for i in range(0, len(words), 6):
        lines.append("    " + ", ".join(f"0x{w:08x}u32" for w in words[i:i+6]) + ",")
    lines.append("]")
    return "\n".join(lines)
out = "// Generated from shaders/terminal.{vert,frag} with glslc (SPIR-V words for the Blood Vulkan host).\n"
out += "// Shader programs are GPU shaders; this file embeds them as Blood data so the Vulkan host needs no C header.\n"
out += "namespace crimson\n\n"
out += arr("CR_VERT_SPV", "/tmp/cr_terminal.vert.spv") + "\n\n" + arr("CR_FRAG_SPV", "/tmp/cr_terminal.frag.spv") + "\n"
open("host_shaders.blood","w").write(out)
PY
