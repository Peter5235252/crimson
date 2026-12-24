# Regenerates host_d12_types.blood from the Wine d3d12/dxgi/d3dcompiler C headers.
# Usage: python3 tools/gen-d12-types.py host_d3d12.blood [more .blood source files]
import re, sys, os

HEADER_DIR = '/usr/include/wine/windows'
HEADERS = ['d3d12.h','dxgi1_4.h','dxgi1_3.h','dxgi1_2.h','dxgi.h','dxgitype.h','dxgicommon.h','dxgiformat.h','d3dcommon.h','d3dcompiler.h']

def strip_comments(s):
    s = re.sub(r'/\*.*?\*/', '', s, flags=re.S)
    s = re.sub(r'//[^\n]*', '', s)
    return s

text = ''
for h in HEADERS:
    p = os.path.join(HEADER_DIR, h)
    if not os.path.exists(p): continue
    raw = open(p, errors='ignore').read()
    raw = strip_comments(raw)
    # drop preprocessor lines
    raw = re.sub(r'^\s*#.*$', '', raw, flags=re.M)
    text += raw + '\n'

# macros numeric from every header
macros = {}
for h in HEADERS:
    p = os.path.join(HEADER_DIR, h)
    if not os.path.exists(p): continue
    hm = open(p, errors='ignore').read()
    hm = strip_comments(hm)
    for m in re.finditer(r'#\s*define\s+(\w+)\s+\(?\s*(0x[0-9A-Fa-f]+|\d+)[uUlL]*\s*\)?', hm):
        if m.group(1) == 'D3D12_FLOAT32_MAX': continue
        macros[m.group(1)] = int(m.group(2), 0)
# parse structs/unions/enums with balanced braces
structs = {}
unions = {}
enums = {}
enum_order = []
aliases = {}

def find_matching(s, i, open_c='{', close_c='}'):
    depth = 0
    while i < len(s):
        if s[i] == open_c: depth += 1
        elif s[i] == close_c:
            depth -= 1
            if depth == 0: return i
        i += 1
    return -1

i = 0
for m in re.finditer(r'typedef\s+(struct|union|enum)\s+(\w+)?\s*\{', text):
    kind = m.group(1)
    name = m.group(2)
    open_idx = m.end() - 1
    close_idx = find_matching(text, open_idx)
    if close_idx < 0: continue
    body = text[open_idx+1:close_idx]
    tail = text[close_idx+1:]
    mm = re.match(r'\s*(\w+)?\s*;', tail)
    tname = mm.group(1) if mm and mm.group(1) else name
    if not tname: continue
    if kind == 'enum':
        enums[tname] = body
        enum_order.append((tname, body))
    elif kind == 'struct':
        structs[tname] = body
    else:
        unions[tname] = body

# typedef aliases (simple)
for m in re.finditer(r'typedef\s+([A-Za-z_][\w\s\*]*?)\s+(\w+)\s*;', text):
    base = ' '.join(m.group(1).split())
    name = m.group(2)
    if name in enum_skip if False else False: pass
    if base.startswith(('struct ','union ','enum ')) and len(base.split())==2:
        # e.g. typedef struct ID3D12Resource ID3D12Resource; skip
        if base.split()[1] == name: continue
    aliases.setdefault(name, base)

# remove enum/struct names from aliases? regex may catch false positives; only use known.
print('structs', len(structs), 'unions', len(unions), 'enums', len(enums), 'aliases', len(aliases), file=sys.stderr)

builtin = {
    'UINT':'u32', 'DWORD':'u32', 'ULONG':'u32', 'UINT32':'u32', 'unsigned int':'u32', 'unsigned':'u32',
    'INT':'i32', 'LONG':'i32', 'BOOL':'i32', 'int':'i32',
    'UINT8':'u8', 'BYTE':'u8', 'CHAR':'u8', 'char':'u8',
    'UINT16':'u16', 'WORD':'u16', 'WCHAR':'u16', 'SHORT':'i16', 'USHORT':'u16',
    'UINT64':'u64', 'SIZE_T':'u64', 'ULONGLONG':'u64', 'D3D12_GPU_VIRTUAL_ADDRESS':'u64',
    'FLOAT':'f32', 'float':'f32', 'DOUBLE':'f64', 'double':'f64',
    'HANDLE':'u64','HWND':'u64','HINSTANCE':'u64','HDC':'u64','LPVOID':'u64','void':'u64',
    'D3D12_CPU_DESCRIPTOR_HANDLE':'u64',
}
pointer_names = set()

def normalize_type(t):
    t = re.sub(r'\b(const|volatile|__C89_NAMELESS|WINAPI|__stdcall)\b', '', t)
    t = ' '.join(t.split())
    return t.strip()

def blood_type(t, ptr, ctx=''):
    t = normalize_type(t)
    if ptr or '*' in t:
        return 'u64', True
    if t in builtin:
        return builtin[t], False
    if t in structs or t in unions:
        return t, False
    if t in enums:
        return 'u32', False
    if t in aliases:
        base = aliases[t]
        if '*' in base: return 'u64', True
        b = normalize_type(base)
        if b in builtin or b in structs or b in unions or b in enums or b in aliases:
            return blood_type(b, False, ctx)
    if t.startswith(('ID3D','IDXGI','IUnknown','ID3D10Blob','ID3DBlob')):
        return 'u64', False
    # heuristic: uppercase unknown enum-like names
    if t and t[0].isupper() and t.isidentifier():
        return 'u32', False
    raise Exception('unknown type %r in %s' % (t, ctx))

emitted = []
done = set()
anon_count = 0
anon_defs = []
anon_bodies = {}

def parse_body(body, owner):
    global anon_count
    stmts = []
    cur = ''
    depth_brace = 0
    depth_bracket = 0
    depth_paren = 0
    for ch in body:
        if ch == '{': depth_brace += 1
        elif ch == '}': depth_brace -= 1
        elif ch == '[': depth_bracket += 1
        elif ch == ']': depth_bracket -= 1
        elif ch == '(': depth_paren += 1
        elif ch == ')': depth_paren -= 1
        if ch == ';' and depth_brace == 0 and depth_bracket == 0 and depth_paren == 0:
            stmts.append(cur)
            cur = ''
        else:
            cur += ch
    if cur.strip(): stmts.append(cur)
    fields = []
    for stmt in stmts:
        stmt = ' '.join(stmt.split())
        if not stmt: continue
        stmt = stmt.replace('__C89_NAMELESSUNIONNAME', '__anon_union').replace('__C89_NAMELESSSTRUCTNAME', '__anon_struct')
        stmt = re.sub(r'\b__C89_NAMELESS\b', '', stmt)
        stmt = ' '.join(stmt.split())
        if '{' in stmt:
            m = re.match(r'^(struct|union)\s*\{(.*)\}\s*(\w+)?$', stmt)
            if not m:
                raise Exception('cant parse nested agg: ' + stmt[:200])
            kind, inner, nm = m.group(1), m.group(2), m.group(3)
            anon_count += 1
            tname = f'{owner}__{kind}_{anon_count}'
            fields2 = parse_body(inner, tname)
            is_union = (kind == 'union')
            anon_bodies[tname] = (is_union, fields2)
            anon_defs.append(tname)
            if not nm or nm.startswith('__anon_'): nm = 'u' if is_union else 's'
            fields.append((nm, tname, False, None))
            continue
        parts = []
        c = ''
        db = dp = 0
        conn = False
        for ch in stmt:
            if ch == '[': db += 1
            elif ch == ']': db -= 1
            elif ch == '(': dp += 1
            elif ch == ')': dp -= 1
            if ch == ',' and db == 0 and dp == 0:
                parts.append(c); c = ''
            else: c += ch
        parts.append(c)
        first = parts[0].strip()
        m = re.match(r'^(.*?)([A-Za-z_]\w*)\s*(\[([^\]]*)\])?$', first)
        if not m:
            raise Exception('cannot parse decl in %s: %r' % (owner, first))
        typepart = m.group(1).strip()
        name = m.group(2)
        arrdim = m.group(4)
        ptr = '*' in typepart
        bt, is_ptr = blood_type(typepart, ptr, owner)
        if arrdim is not None:
            dim_s = arrdim.strip()
            if dim_s.isdigit(): dim = int(dim_s)
            elif dim_s in macros: dim = macros[dim_s]
            else: raise Exception('unknown array dim '+dim_s+' in '+owner)
            fields.append((name, bt, False, dim))
        else:
            fields.append((name, bt, False, None))
        for extra in parts[1:]:
            e = extra.strip()
            m2 = re.match(r'^(.*?)([A-Za-z_]\w*)\s*(\[([^\]]*)\])?$', e)
            if not m2: raise Exception('bad extra decl: '+e)
            nm2 = m2.group(2)
            arr2 = m2.group(4)
            if arr2 is not None:
                dim_s = arr2.strip()
                dim = int(dim_s) if dim_s.isdigit() else macros[dim_s]
                fields.append((nm2, bt, False, dim))
            else:
                fields.append((nm2, bt, False, None))
    return fields

emit_order = []

def get_body(name, is_union):
    if name in anon_bodies: return anon_bodies[name]
    return (is_union, parse_body(unions[name] if is_union else structs[name], name))

def emit(name, is_union):
    if name in done: return
    done.add(name)
    isu, fields = get_body(name, is_union)
    for (fn, ft, _, _) in fields:
        if ft in structs:
            emit(ft, False)
        elif ft in unions:
            emit(ft, True)
        elif ft in anon_bodies:
            emit(ft, anon_bodies[ft][0])
    emit_order.append((name, isu, fields))

ROOTS = [
 'D3D12_HEAP_PROPERTIES','D3D12_RESOURCE_DESC','D3D12_COMMAND_QUEUE_DESC','D3D12_DESCRIPTOR_HEAP_DESC',
 'D3D12_SHADER_RESOURCE_VIEW_DESC','D3D12_ROOT_SIGNATURE_DESC','D3D12_ROOT_PARAMETER','D3D12_DESCRIPTOR_RANGE',
 'D3D12_STATIC_SAMPLER_DESC','D3D12_INPUT_ELEMENT_DESC','D3D12_GRAPHICS_PIPELINE_STATE_DESC',
 'D3D12_RESOURCE_BARRIER','D3D12_RANGE','D3D12_TEXTURE_COPY_LOCATION','D3D12_VIEWPORT','D3D12_VERTEX_BUFFER_VIEW',
 'DXGI_SWAP_CHAIN_DESC1','D3D12_BOX','D3D12_PLACED_SUBRESOURCE_FOOTPRINT','D3D12_SUBRESOURCE_FOOTPRINT',
]
for r in ROOTS:
    if r in structs: emit(r, False)
    elif r in unions: emit(r, True)
    else: print('missing root', r, file=sys.stderr)

type_fields = {name: (isu, fields) for (name, isu, fields) in emit_order}

def scalar_default(ty):
    if ty == 'f32': return '0.0f32'
    if ty == 'f64': return '0.0f64'
    if ty in ('u8','u16','u32','u64','i8','i16','i32','i64'): return '0'
    return ty + ' {}'

def default_for(ty):
    if ty in type_fields:
        isu, fields = type_fields[ty]
        if isu and fields:
            fn, ft, _, dim = fields[0]
            if dim is not None:
                return ty + ' {}'
            return ty + ' { ' + fn + ': ' + scalar_default(ft) + ' }'
    return scalar_default(ty)

out = []
out.append('// Generated from the Wine d3d12/dxgi headers by tools/gen-d12-types.py.')
out.append('// Mirrors the Windows x64 C ABI layouts for the Direct3D 12 structs used by the Blood host.')
out.append('namespace crimson')
out.append('')
for name, isu, fields in emit_order:
    if isu:
        out.append('@repr(C, union) @derive(Copy) pub struct ' + name + ' {')
    else:
        out.append('@repr(C) @derive(Copy) pub struct ' + name + ' {')
    for (fn, ft, _, dim) in fields:
        if dim is not None:
            ty = f'[{ft}; {dim}]'
            d = f'[0.0f32; {dim}]' if ft == 'f32' else (f'[0.0f64; {dim}]' if ft == 'f64' else (f'[{ft} {{}}; {dim}]' if ft.startswith(('D3D','DXGI')) else f'[0; {dim}]'))
        else:
            ty = ft
            d = default_for(ft)
        out.append(f'    pub {fn}: {ty} = {d},')
    out.append('}')
    out.append('')

# enum constants
consts = {}

def eval_c_expr(expr, known):
    e = expr.strip()
    e = re.sub(r'\b(0x[0-9A-Fa-f]+|\d+)[uUlL]+\b', r'\1', e)
    def repl(m):
        nm = m.group(0)
        if nm in known and known[nm] is not None:
            return str(known[nm])
        if nm in macros:
            return str(macros[nm])
        return nm
    e = re.sub(r'\b[A-Za-z_]\w*\b', repl, e)
    leftover = re.sub(r'0[xX][0-9A-Fa-f]+|\d+', '', e)
    if re.search(r'[A-Za-z_]', leftover):
        return None
    if not re.fullmatch(r'[0-9a-fA-FxX\s+\-*/%()|&^~<>]+', e):
        return None
    py = e.replace('/', '//')
    try:
        v = eval(py, {"__builtins__": {}}, {})
    except Exception:
        return None
    return int(v) & 0xFFFFFFFF

for ename, body in enum_order:
    items = []
    for ent in body.split(','):
        ent = ' '.join(ent.split())
        if not ent: continue
        mm = re.match(r'^([A-Za-z_]\w*)\s*(?:=\s*(.*))?$', ent)
        if not mm: continue
        items.append((mm.group(1), mm.group(2)))
    valmap = {}
    cur = -1
    for nm, val in items:
        if val is None:
            if cur is not None:
                cur += 1
        else:
            cur = eval_c_expr(val, valmap)
        if cur is not None and cur >= 0x80000000:
            # negative signed enum values are rare; keep unsigned 32-bit
            pass
        valmap[nm] = cur
        if cur is not None:
            consts[nm] = cur
            macros.setdefault(nm, cur)

PREFIXES = ('D3D12_','DXGI_','D3D_','D3DCOMPILE_','D3D_FEATURE_LEVEL_')
# emit all matching prefix constants? filter to used tokens later passed via file
used = set()
for f in sys.argv[1:]:
    if os.path.exists(f):
        used |= set(re.findall(r'\b(?:D3D12|DXGI|D3D|D3DCOMPILE|IID)_[A-Za-z0-9_]+', open(f).read()))
# manual extra constants needed by typical code
extra = set(sys.argv[1:]) # not used
# always include selected important constants if token in used; also include D3D12_FLOAT32_MAX etc if used
# GUIDs
guids = {}
for h in ['d3d12.h','dxgi1_4.h','dxgi1_2.h','dxgi.h','dxgi1_3.h']:
    p = os.path.join(HEADER_DIR,h)
    if not os.path.exists(p): continue
    raw = open(p, errors='ignore').read()
    for m in re.finditer(r'DEFINE_GUID\(\s*(IID_\w+)\s*,\s*(0x[0-9A-Fa-f]+)\s*,\s*(0x[0-9A-Fa-f]+)\s*,\s*(0x[0-9A-Fa-f]+)\s*,([^)]*)\)', raw):
        nm, d1, d2, d3, rest = m.groups()
        bytes4 = [x.strip() for x in rest.split(',') if x.strip()]
        if len(bytes4) != 8: continue
        guids[nm] = (int(d1,16), int(d2,16), int(d3,16), [int(x,16) for x in bytes4])

type_names = set(structs) | set(unions) | set(enums) | set(anon_bodies)
if 'D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING' in used:
    consts['D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING'] = 5768
if any(n in used for n in guids):
    out.append('')
    out.append('@repr(C) @derive(Copy) pub struct D12Guid {')
    out.append('    pub data1: u32 = 0u32,')
    out.append('    pub data2: u16 = 0u16,')
    out.append('    pub data3: u16 = 0u16,')
    out.append('    pub data4: [u8; 8] = [0; 8],')
    out.append('}')
    for nm in sorted(guids):
        if nm in used:
            d1,d2,d3,bs = guids[nm]
            out.append(f'pub const {nm}: D12Guid = D12Guid {{ data1: 0x{d1:08X}u32, data2: 0x{d2:04X}u16, data3: 0x{d3:04X}u16, data4: [{", ".join(f"0x{b:02X}u8" for b in bs)}] }}')
    out.append('')
for nm in sorted(used):
    if nm in consts:
        v = consts[nm]
        if v < 0: v = v + (1 << 32)
        out.append(f'pub const {nm}: u32 = {v}u32;')
    elif nm in macros:
        v = macros[nm]
        if v < 0: v += (1 << 32)
        out.append(f'pub const {nm}: u32 = {v}u32;')
    elif nm in type_names or nm in guids or nm == 'D3D12_FLOAT32_MAX':
        pass
    else:
        print('missing const', nm, file=sys.stderr)

# special float constant if used
if 'D3D12_FLOAT32_MAX' in used:
    out.append('pub const D3D12_FLOAT32_MAX: f32 = 3.402823466e+38f32;')
open('host_d12_types.blood','w').write('\n'.join(out)+'\n')
print('emitted types', len(emit_order), 'consts', len([1 for l in out if l.startswith('pub const')]), file=sys.stderr)
