import re, sys
hdr = open(sys.argv[1] if len(sys.argv) > 1 else '/usr/include/vulkan/vulkan_core.h').read()
csrc = open('host_vk.blood').read() + open('host.blood').read()

# --- struct/union defs
defs = {}
for m in re.finditer(r'typedef (struct|union) (Vk[A-Za-z0-9_]+) \{(.*?)\} \2;', hdr, re.S):
    defs[m.group(2)] = (m.group(1), m.group(3))

handles = set(re.findall(r'VK_DEFINE_(?:NON_DISPATCHABLE_)?HANDLE\((\w+)\)', hdr))
# --- numeric macros used for array sizes
macros = {}
for m in re.finditer(r'#define (VK_[A-Z0-9_]+)\s+(\d+)(?:[uU])?\b', hdr):
    macros[m.group(1)] = int(m.group(2))

builtin = {
    'void': 'u64', 'char': 'u8', 'float': 'f32', 'double': 'f64',
    'uint8_t': 'u8', 'int8_t': 'i8', 'uint16_t': 'u16', 'int16_t': 'i16',
    'uint32_t': 'u32', 'int32_t': 'i32', 'uint64_t': 'u64', 'int64_t': 'i64',
    'size_t': 'u64',
}
# enum typedefs (name starts Vk, not struct/union/handle)
enum_names = set(re.findall(r'typedef enum (Vk[A-Za-z0-9_]+) \{', hdr))
alias_names = set(re.findall(r'typedef [A-Za-z_][A-Za-z0-9_ ]*?\b(Vk[A-Za-z0-9_]+);', hdr))
# Some aliases like VkFlags are typedef uint32_t; treat all non-handle, non-struct/union Vk names as u32 unless known 64-bit
u64_aliases = {'VkDeviceSize', 'VkDeviceAddress', 'VkSampleMask' if False else 'VkDeviceSize'}
special_scalar = {'VkBool32': 'u32', 'VkDeviceSize': 'u64', 'VkDeviceAddress': 'u64', 'VkSampleMask': 'u32',
                  'VkFlags': 'u32', 'VkFlags64': 'u64'}

def btype(t, ptr):
    t = t.strip()
    if ptr or '*' in t:
        return 'u64'
    t = t.replace('const ', '').replace('struct ', '').replace('union ', '').strip()
    if t in builtin: return builtin[t]
    if t in handles: return 'u64'
    if t in special_scalar: return special_scalar[t]
    if t in defs:
        return t
    if t in enum_names or t in alias_names or t.startswith('Vk'):
        return 'u32'
    raise Exception("unknown type: " + t)

skip_unions = {'VkClearValue', 'VkClearColorValue', 'VkClearDepthStencilValue'}

def parse_struct(name):
    kind, body = defs[name]
    body = re.sub(r'//.*', '', body)
    body = re.sub(r'/\*.*?\*/', '', body, flags=re.S)
    fields = []
    # split on ;
    for stmt in body.split(';'):
        stmt = ' '.join(stmt.split())
        if not stmt: continue
        # remove array suffix
        m = re.match(r'^(.*?)\b([A-Za-z_][A-Za-z0-9_]*)\s*\[([A-Za-z0-9_]+)\]\s*$', stmt)
        if m:
            typ, nm, n = m.group(1), m.group(2), m.group(3)
            dim = macros.get(n) or (int(n) if n.isdigit() else None)
            if dim is None: raise Exception("unknown array dim "+n+" in "+name)
            bt = btype(typ, False)
            fields.append((nm, f'[{bt}; {dim}]', bt))
        else:
            # find last identifier
            m = re.match(r'^(.*?)\b([A-Za-z_][A-Za-z0-9_]*)\s*$', stmt)
            if not m: raise Exception("bad stmt "+stmt)
            typ, nm = m.group(1), m.group(2)
            ptr = '*' in typ
            bt = btype(typ, ptr)
            fields.append((nm, bt, bt if not ptr else None))
    return kind, fields

wanted_roots = sorted(set(re.findall(r'\bVk[A-Z][A-Za-z0-9_]*', csrc)))
# recursively collect structs needed
order = []
seen = set()
def visit(n):
    if n in seen or n not in defs or n in skip_unions: return
    seen.add(n)
    kind, fields = parse_struct(n)
    for (_, ty, dep) in fields:
        # ty may be [T; N] or T
        base = ty.strip('[]').split(';')[0].strip()
        for tok in re.findall(r'\bVk[A-Za-z0-9_]+\b', ty):
            if tok in defs: visit(tok)
    order.append(n)
for n in wanted_roots:
    if n in defs and n not in skip_unions:
        visit(n)

out = []
out.append('// Generated from the Vulkan 1.1 core header by tools/gen-vk-types.py (selected structs).')
out.append('// Mirrors the C ABI layout for the Vulkan structs used by the Blood host.')
out.append('namespace crimson')
out.append('')
out.append('@repr(C) @derive(Copy) pub struct VkClearValue { pub color: [f32; 4] = [0.0; 4], }')
def default_for(ty):
    if ty.startswith('['):
        inner = ty[1:].split(';')[0].strip()
        n = ty.split(';')[1].strip().rstrip(']').strip()
        if inner == 'f32': return f'[0.0; {n}]'
        if inner in builtin.values(): return f'[0; {n}]'
        if inner in defs: return f'[{inner} {{}}; {n}]'
        return f'[0; {n}]'
    if ty == 'f32': return '0.0'
    if ty in builtin.values() or ty in ('u8','u16','u32','u64','i8','i16','i32','i64','f64'): return '0'
    if ty in defs: return f'{ty} {{}}'
    return '0'
for n in sorted(order):
    kind, fields = parse_struct(n)
    out.append('')
    out.append(f'@repr(C) @derive(Copy) pub struct {n} {{')
    for (nm, ty, _) in fields:
        out.append(f'    pub {nm}: {ty} = {default_for(ty)},')
    out.append('}')

# --- constants: all VK_ tokens in csrc
consts = {}
for m in re.finditer(r'\b(VK_[A-Z0-9_]+)\b', csrc):
    consts.setdefault(m.group(1), None)
# enum values
reserved = {'VK_SUCCESS'}
# parse enums in header: typedef enum X { ... } X; and also plain enum? Vulkan uses typedef enum.
for m in re.finditer(r'typedef enum (Vk[A-Za-z0-9_]+) \{(.*?)\} \1;', hdr, re.S):
    ename, body = m.group(1), m.group(2)
    body = re.sub(r'//.*', '', body)
    # each entry NAME = VALUE, or NAME = ALIAS, or NAME (auto)
    items = []
    for ent in body.split(','):
        ent = ' '.join(ent.split())
        if not ent: continue
        mm = re.match(r'^(VK_[A-Z0-9_]+)\s*(?:=\s*(.*))?$', ent)
        if not mm: continue
        nm, val = mm.group(1), mm.group(2)
        items.append((nm, val))
    # resolve values sequentially
    valmap = {}
    cur = -1
    for nm, val in items:
        if val is None:
            cur += 1
        elif re.match(r'^-?\d+$', val):
            cur = int(val)
        elif val in valmap:
            cur = valmap[val]
        elif re.match(r'^0x[0-9A-Fa-f]+$', val):
            cur = int(val, 16)
        else:
            # expressions like VK_MAKE_API_VERSION(...) or (1 << 0) or negative alias: skip complex
            if val.startswith('-') and val[1:] in valmap:
                cur = -valmap[val[1:]]
            else:
                cur = None
        valmap[nm] = cur
    for nm, _ in items:
        if nm in consts and valmap[nm] is not None:
            v = valmap[nm]
            if ename == 'VkResult':
                consts[nm] = ('i32', v)
            else:
                consts[nm] = ('u32', v)
# #define numeric constants
for m in re.finditer(r'#define (VK_[A-Z0-9_]+) (\(?\s*-?\d+[uUlL]*\s*\)?)', hdr):
    nm = m.group(1)
    if nm in consts and consts[nm] is None:
        raw = m.group(2).replace('(', '').replace(')', '').strip().rstrip('uUlL')
        try:
            v = int(raw, 0)
            consts[nm] = ('u32' if v >= 0 else 'i32', v)
        except Exception:
            pass
# enum aliases like VK_STRUCTURE_TYPE_..._KHR defined as = VK_STRUCTURE_TYPE_...
missing = []
for m in re.finditer(r'typedef enum (Vk[A-Za-z0-9_]+) \{(.*?)\} \1;', hdr, re.S):
    ename, body = m.group(1), m.group(2)
    for ent in body.split(','):
        ent = ' '.join(ent.split())
        mm = re.match(r'^(VK_[A-Z0-9_]+)\s*=\s*(VK_[A-Z0-9_]+)$', ent)
        if mm and mm.group(1) in consts and consts[mm.group(1)] is None:
            target = mm.group(2)
            if target in consts and consts[target] is not None:
                consts[mm.group(1)] = consts[target]
# manual missing constants
consts['VK_SUCCESS'] = ('i32', 0)
consts['VK_ERROR_OUT_OF_DATE_KHR'] = ('i32', -1000001004)
consts['VK_SUBOPTIMAL_KHR'] = ('i32', 1000001003)
consts['VK_API_VERSION_1_1'] = ('u32', (1 << 22) | (1 << 12))
consts['VK_QUEUE_FAMILY_IGNORED'] = ('u32', 0xFFFFFFFF)
consts['VK_SUBPASS_EXTERNAL'] = ('u32', 0xFFFFFFFF)
consts['VK_WHOLE_SIZE'] = ('u64', 0xFFFFFFFFFFFFFFFF)
out.append('')
for nm in sorted(consts):
    cv = consts[nm]
    if cv is None:
        missing.append(nm)
        continue
    ty, v = cv
    if ty == 'u32' and v < 0:
        v = v + (1 << 32)
    out.append(f'pub const {nm}: {ty} = {v}{ty};')
print("// missing constants:", missing, file=sys.stderr)
open('host_vk_types.blood','w').write('\n'.join(out) + '\n')
print("structs:", len(order), "consts:", len([c for c in consts.values() if c]), file=sys.stderr)
