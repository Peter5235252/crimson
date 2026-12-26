const std = @import("std");
const c = @import("c");
const theme = @import("theme.zig");
const vk = @import("vulkan.zig");
const util = @import("util.zig");

pub const F_BOLD: u32 = 1;
pub const F_ITALIC: u32 = 2;
pub const F_UNDERLINE: u32 = 4;
pub const F_STRIKE: u32 = 8;
pub const F_OVERLINE: u32 = 16;
pub const F_HIDE: u32 = 32;
pub const F_WIDE: u32 = 64;
pub const F_CURSOR_BAR: u32 = 128;
pub const F_CURSOR_UNDERLINE: u32 = 256;
pub const F_UNDERLINE2: u32 = 512;

pub const EV_QUIT: u32 = 1;
pub const EV_RESIZE: u32 = 2;
pub const EV_KEYDOWN: u32 = 3;
pub const EV_KEYUP: u32 = 4;
pub const EV_TEXT: u32 = 5;
pub const EV_MOUSEMOVE: u32 = 6;
pub const EV_MOUSEDOWN: u32 = 7;
pub const EV_MOUSEUP: u32 = 8;
pub const EV_WHEEL: u32 = 9;
pub const EV_FOCUS: u32 = 10;

const ATLAS_W: u32 = 2048;
const ATLAS_H: u32 = 512;
const CACHE_CAP: u32 = 4096;
const CACHE_MASK: u64 = 4095;

pub const Event = struct {
    kind: u32 = 0,
    a: u32 = 0,
    b: u32 = 0,
    c: u32 = 0,
    d: u32 = 0,
    mods: u32 = 0,
    text: [16]u8 = @splat(0),
    text_len: u8 = 0,
};

const Glyph = struct {
    key: u32 = 0,
    ax: i32 = 0,
    ay: i32 = 0,
    left: i32 = 0,
    top: i32 = 0,
    adv: i32 = 0,
    w: u32 = 0,
    h: u32 = 0,
};

const Vertex = extern struct {
    x: f32,
    y: f32,
    u: f32,
    v: f32,
    color: u32,
};

pub const Host = struct {
    gpa: std.mem.Allocator,
    win: ?*c.SDL_Window = null,
    capture: bool = false,
    cap_w: u32 = 0,
    cap_h: u32 = 0,
    ft_lib: c.FT_Library = null,
    faces: [4]c.FT_Face = .{ null, null, null, null },
    face_ok: [4]bool = .{ false, false, false, false },
    font_px: u32 = 17,
    cell_w: u32 = 10,
    cell_h: u32 = 23,
    baseline: u32 = 17,
    atlas: []u8 = &.{},
    atlas_dirty: bool = true,
    atlas_x: i32 = 2,
    atlas_y: i32 = 0,
    atlas_shelf: i32 = 2,
    cache: []Glyph = &.{},
    vk: vk.HostVk = undefined,
    vk_ready: bool = false,
    vcount: u32 = 0,
    uv: f32 = 0,
    vv: f32 = 0,

    pub fn init(s: *Host, gpa: std.mem.Allocator, font_px: u32, metrics: *[3]u32) bool {
        s.* = .{
            .gpa = gpa,
            .font_px = font_px,
        };
        s.atlas = gpa.alloc(u8, ATLAS_W * ATLAS_H) catch return false;
        s.cache = gpa.alloc(Glyph, CACHE_CAP) catch return false;
        s.atlasReset();
        if (c.FT_Init_FreeType(&s.ft_lib) != 0) return false;
        s.loadFonts();
        if (!s.face_ok[0]) return false;
        const face = s.faces[0];
        const m = face.*.size.*.metrics;
        const asc: i32 = @intCast(m.ascender >> 6);
        const desc: i32 = @intCast(-(m.descender >> 6));
        const height: i32 = @intCast(m.height >> 6);
        var gap0 = height - asc - desc;
        if (gap0 < 0) gap0 = 0;
        if (gap0 > 6) gap0 = 6;
        var adv: i32 = @intCast(@divTrunc(s.font_px * 3, 5));
        if (c.FT_Load_Char(face, 'M', 0) == 0) {
            adv = @intCast(face.*.glyph.*.advance.x >> 6);
        }
        s.cell_w = if (adv < 4) @intCast(@divTrunc(s.font_px * 3, 5)) else @intCast(adv);
        s.baseline = @intCast(asc + 1);
        s.cell_h = @intCast(asc + desc + gap0 + 2);
        s.uv = 0.5 / @as(f32, @floatFromInt(ATLAS_W));
        s.vv = 0.5 / @as(f32, @floatFromInt(ATLAS_H));
        metrics[0] = s.cell_w;
        metrics[1] = s.cell_h;
        metrics[2] = s.baseline;
        return true;
    }

    fn tryFace(self: *Host, style: usize, path: [:0]const u8, index: c_long) bool {
        var face: c.FT_Face = null;
        if (c.FT_New_Face(self.ft_lib, path.ptr, index, &face) != 0) return false;
        _ = c.FT_Set_Pixel_Sizes(face, 0, self.font_px);
        self.faces[style] = face;
        self.face_ok[style] = true;
        return true;
    }

    fn loadFonts(self: *Host) void {
        if (!self.tryFace(0, "/usr/share/fonts/TTF/DejaVuSansMono.ttf", 0)) {
            if (!self.tryFace(0, "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf", 0)) {
                if (!self.tryFace(0, "/usr/share/fonts/noto/NotoSansMono-Regular.ttf", 0)) {
                    _ = self.tryFace(0, "/usr/share/fonts/truetype/noto/NotoSansMono-Regular.ttf", 0);
                }
            }
        }
        if (!self.tryFace(1, "/usr/share/fonts/TTF/DejaVuSansMono-Bold.ttf", 0)) {
            if (!self.tryFace(1, "/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Bold.ttf", 0)) {}
        }
        if (!self.tryFace(2, "/usr/share/fonts/TTF/DejaVuSansMono-Oblique.ttf", 0)) {
            if (!self.tryFace(2, "/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Oblique.ttf", 0)) {}
        }
        if (!self.tryFace(3, "/usr/share/fonts/TTF/DejaVuSansMono-BoldOblique.ttf", 0)) {
            if (!self.tryFace(3, "/usr/share/fonts/truetype/dejavu/DejaVuSansMono-BoldOblique.ttf", 0)) {}
        }
        if (self.face_ok[0]) {
            for (1..4) |i| {
                if (!self.face_ok[i]) {
                    self.faces[i] = self.faces[0];
                    self.face_ok[i] = true;
                }
            }
        }
    }

    fn atlasReset(self: *Host) void {
        @memset(self.atlas, 0);
        self.atlas[0] = 255;
        self.atlas[1] = 255;
        self.atlas[ATLAS_W] = 255;
        self.atlas[ATLAS_W + 1] = 255;
        self.atlas_x = 2;
        self.atlas_y = 0;
        self.atlas_shelf = 2;
        @memset(self.cache, .{});
        self.atlas_dirty = true;
    }

    fn cacheFind(self: *Host, key: u32) ?usize {
        var i: u64 = (@as(u64, key) *% 2654435761) & CACHE_MASK;
        var probe: u64 = 0;
        while (probe < CACHE_CAP) : (probe += 1) {
            const g = &self.cache[@intCast(i)];
            if (g.key == key or g.key == 0) return @intCast(i);
            i = (i + 1) & CACHE_MASK;
        }
        return null;
    }

    fn glyphGet(self: *Host, cp: u32, style: u32) ?*Glyph {
        var raw_key: u32 = (style << 24) | (cp & 0xFFFFFF);
        if (raw_key == 0) raw_key = 1;
        var attempt: u32 = 0;
        while (attempt < 2) : (attempt += 1) {
            const idx = self.cacheFind(raw_key) orelse {
                self.atlasReset();
                continue;
            };
            const g = &self.cache[idx];
            if (g.key == raw_key) return g;
            g.* = .{ .key = raw_key };
            const face_idx: usize = if (style < 4 and self.face_ok[style]) style else 0;
            const face = self.faces[face_idx];
            var reset = false;
            if (face != null and c.FT_Load_Char(face, cp, c.FT_LOAD_RENDER) == 0) {
                const slot = face.*.glyph;
                g.adv = @intCast(slot.*.advance.x >> 6);
                g.left = @intCast(slot.*.bitmap_left);
                g.top = @intCast(slot.*.bitmap_top);
                const bm = slot.*.bitmap;
                if (bm.pixel_mode == c.FT_PIXEL_MODE_GRAY and bm.width > 0 and bm.rows > 0) {
                    const w: u32 = @min(bm.width, 255);
                    const h: u32 = @min(bm.rows, 255);
                    if (self.atlas_x + @as(i32, @intCast(w)) + 2 > ATLAS_W) {
                        self.atlas_x = 1;
                        self.atlas_y += self.atlas_shelf + 1;
                        self.atlas_shelf = 1;
                    }
                    if (self.atlas_y + @as(i32, @intCast(h)) + 2 > ATLAS_H) {
                        self.atlasReset();
                        reset = true;
                    }
                    if (!reset) {
                        var row: u32 = 0;
                        while (row < h) : (row += 1) {
                            const dst_off: usize = @intCast((self.atlas_y + @as(i32, @intCast(row))) * @as(i32, ATLAS_W) + self.atlas_x);
                            const src_off: usize = @intCast(@as(isize, @intCast(row)) * @as(isize, bm.pitch));
                            const src_ptr: [*]const u8 = @ptrCast(bm.buffer + src_off);
                            @memcpy(self.atlas[dst_off .. dst_off + w], src_ptr[0..w]);
                        }
                        g.ax = self.atlas_x;
                        g.ay = self.atlas_y;
                        g.w = w;
                        g.h = h;
                        self.atlas_x += @intCast(w + 1);
                        if (@as(i32, @intCast(h)) > self.atlas_shelf) self.atlas_shelf = @intCast(h);
                        self.atlas_dirty = true;
                    }
                }
            } else {
                g.adv = @intCast(self.cell_w);
            }
            if (reset) continue;
            return g;
        }
        return null;
    }

    pub fn open(self: *Host, title: [:0]const u8, w: u32, h: u32, hidden: bool) bool {
        if (c.SDL_WasInit(c.SDL_INIT_VIDEO) == 0) {
            if (c.SDL_Init(c.SDL_INIT_VIDEO) != 0) return false;
        }
        const flags: u32 = @as(u32, @intCast(c.SDL_WINDOW_VULKAN)) | @as(u32, @intCast(c.SDL_WINDOW_RESIZABLE)) | @as(u32, @intCast(if (hidden) c.SDL_WINDOW_HIDDEN else c.SDL_WINDOW_SHOWN));
        self.win = c.SDL_CreateWindow(title.ptr, c.SDL_WINDOWPOS_CENTERED, c.SDL_WINDOWPOS_CENTERED, @intCast(w), @intCast(h), flags);
        if (self.win == null) return false;
        c.SDL_StartTextInput();
        self.capture = false;
        self.vk = .{ .gpa = self.gpa };
        if (!self.vk.init(self.gpa, self.win, w, h)) return false;
        self.vk_ready = true;
        self.atlas_dirty = true;
        _ = self.vk.uploadAtlas(self.atlas.ptr, ATLAS_W, ATLAS_H);
        self.atlas_dirty = false;
        return true;
    }

    pub fn openCapture(self: *Host, w: u32, h: u32) bool {
        if (w == 0 or h == 0) return false;
        self.capture = true;
        self.cap_w = w;
        self.cap_h = h;
        self.vk = .{ .gpa = self.gpa };
        if (!self.vk.init(self.gpa, null, w, h)) return false;
        self.vk_ready = true;
        self.atlas_dirty = true;
        _ = self.vk.uploadAtlas(self.atlas.ptr, ATLAS_W, ATLAS_H);
        self.atlas_dirty = false;
        return true;
    }

    pub fn close(self: *Host) void {
        if (self.vk_ready) {
            self.vk.shutdown();
            self.vk_ready = false;
        }
        if (c.SDL_WasInit(c.SDL_INIT_VIDEO) != 0) {
            if (self.win != null) {
                c.SDL_StopTextInput();
                c.SDL_DestroyWindow(self.win);
                self.win = null;
            }
            c.SDL_QuitSubSystem(c.SDL_INIT_VIDEO);
        }
        if (self.ft_lib != null) {
            const a = self.faces[0];
            for (self.faces) |f| if (f != null and f != a) {
                _ = c.FT_Done_Face(f);
            };
            if (a != null) _ = c.FT_Done_Face(a);
            _ = c.FT_Done_FreeType(self.ft_lib);
            self.ft_lib = null;
        }
        if (self.atlas.len > 0) self.gpa.free(self.atlas);
        if (self.cache.len > 0) self.gpa.free(self.cache);
        self.atlas = &.{};
        self.cache = &.{};
    }

    fn colRgba(rgb: u32, a: u32) u32 {
        return ((rgb >> 16) & 0xFF) | (((rgb >> 8) & 0xFF) << 8) | ((rgb & 0xFF) << 16) | (a << 24);
    }

    fn emitV(self: *Host, x: f32, y: f32, u: f32, v: f32, color: u32) void {
        const p = self.vk.vbPtr() orelse return;
        const vp: [*]Vertex = @ptrCast(@alignCast(p));
        vp[self.vcount] = .{ .x = x, .y = y, .u = u, .v = v, .color = color };
        self.vcount += 1;
    }

    fn emitQuad(self: *Host, x0: f32, y0: f32, x1: f32, y1: f32, ua: f32, va: f32, ub: f32, vb: f32, col: u32) void {
        if (self.vcount + 6 > self.vk.vb_cap) return;
        self.emitV(x0, y0, ua, va, col);
        self.emitV(x1, y0, ub, va, col);
        self.emitV(x1, y1, ub, vb, col);
        self.emitV(x0, y0, ua, va, col);
        self.emitV(x1, y1, ub, vb, col);
        self.emitV(x0, y1, ua, vb, col);
    }

    fn emitRect(self: *Host, x: f32, y: f32, w: f32, h: f32, rgb: u32, a: u32) void {
        if (w <= 0 or h <= 0) return;
        self.emitQuad(x, y, x + w, y + h, self.uv, self.vv, self.uv, self.vv, colRgba(rgb, a));
    }

    pub fn render(self: *Host, cells: []const u32, cols: u64, rows: u64, cw: u32, ch: u32, pad_x: u32, pad_y: u32, bg_rgb: u32, cursor_rgb: u32) bool {
        if (cols == 0 or rows == 0) return false;
        const need: u32 = @intCast(cols * rows * 18 + 4096);
        if (!self.vk.ensureVb(need)) return false;
        self.vcount = 0;
        const fcw: f32 = @floatFromInt(cw);
        const fch: f32 = @floatFromInt(ch);
        const fpx: f32 = @floatFromInt(pad_x);
        const fpy: f32 = @floatFromInt(pad_y);
        var r: u64 = 0;
        while (r < rows) : (r += 1) {
            var run_rgb: u32 = bg_rgb;
            var run_start: u64 = 0;
            const ry: f32 = fpy + @as(f32, @floatFromInt(r)) * fch;
            var col: u64 = 0;
            while (col <= cols) : (col += 1) {
                const b: u32 = if (col < cols) cells[(r * cols + col) * 4 + 2] else bg_rgb;
                if (b != run_rgb) {
                    if (run_rgb != bg_rgb and col > run_start) {
                        self.emitRect(fpx + @as(f32, @floatFromInt(run_start)) * fcw, ry, @as(f32, @floatFromInt(col - run_start)) * fcw, fch, run_rgb, 255);
                    }
                    run_rgb = b;
                    run_start = col;
                }
            }
        }
        const lw: f32 = if (ch >= 26) 2.0 else 1.0;
        r = 0;
        while (r < rows) : (r += 1) {
            const ry: f32 = fpy + @as(f32, @floatFromInt(r)) * fch;
            var col: u64 = 0;
            while (col < cols) : (col += 1) {
                const base: usize = @intCast((r * cols + col) * 4);
                const cp: u32 = cells[base];
                const fg: u32 = cells[base + 1];
                const flags: u32 = cells[base + 3];
                const cx: f32 = fpx + @as(f32, @floatFromInt(col)) * fcw;
                if (cp != 0 and cp != 32 and (flags & F_HIDE) == 0) {
                    const style: u32 = (if ((flags & F_BOLD) != 0) @as(u32, 1) else 0) | (if ((flags & F_ITALIC) != 0) @as(u32, 2) else 0);
                    if (self.glyphGet(cp, style)) |g| {
                        if (g.w > 0 and g.h > 0) {
                            const gx: f32 = cx + @as(f32, @floatFromInt(g.left)) + (if ((flags & F_WIDE) != 0) (@as(f32, @floatFromInt(@as(i32, @intCast(2 * cw)) - g.adv)) * 0.5) else 0.0);
                            const gy: f32 = ry + @as(f32, @floatFromInt(self.baseline)) - @as(f32, @floatFromInt(g.top));
                            const uu0: f32 = @as(f32, @floatFromInt(g.ax)) / @as(f32, @floatFromInt(ATLAS_W));
                            const vv0: f32 = @as(f32, @floatFromInt(g.ay)) / @as(f32, @floatFromInt(ATLAS_H));
                            const uu1: f32 = @as(f32, @floatFromInt(g.ax + @as(i32, @intCast(g.w)))) / @as(f32, @floatFromInt(ATLAS_W));
                            const vv1: f32 = @as(f32, @floatFromInt(g.ay + @as(i32, @intCast(g.h)))) / @as(f32, @floatFromInt(ATLAS_H));
                            self.emitQuad(gx, gy, gx + @as(f32, @floatFromInt(g.w)), gy + @as(f32, @floatFromInt(g.h)), uu0, vv0, uu1, vv1, colRgba(fg, 255));
                        }
                    }
                }
                const span: f32 = if ((flags & F_WIDE) != 0) 2.0 * fcw else fcw;
                if ((flags & (F_UNDERLINE | F_UNDERLINE2)) != 0) {
                    const uy: f32 = ry + @as(f32, @floatFromInt(self.baseline)) + 2.0;
                    self.emitRect(cx, uy, span, lw, fg, 255);
                    if ((flags & F_UNDERLINE2) != 0) self.emitRect(cx, uy + lw + 1.0, span, lw, fg, 255);
                }
                if ((flags & F_STRIKE) != 0) self.emitRect(cx, ry + fch * 0.5, span, lw, fg, 255);
                if ((flags & F_OVERLINE) != 0) self.emitRect(cx, ry + 1.0, span, lw, fg, 255);
                if ((flags & F_CURSOR_BAR) != 0) self.emitRect(cx, ry, if (cw >= 10) 2.0 else 1.0, fch, cursor_rgb, 255);
                if ((flags & F_CURSOR_UNDERLINE) != 0) self.emitRect(cx, ry + fch - 2.0, fcw, 2.0, cursor_rgb, 255);
            }
        }
        if (self.atlas_dirty) {
            _ = self.vk.uploadAtlas(self.atlas.ptr, ATLAS_W, ATLAS_H);
            self.atlas_dirty = false;
        }
        if (self.capture) {
            if (!self.vk.present(self.vcount, 0, 0, bg_rgb)) return false;
            return true;
        }
        var dw: c_int = 0;
        var dh: c_int = 0;
        if (self.win != null) c.SDL_Vulkan_GetDrawableSize(self.win, &dw, &dh);
        if (dw <= 0 or dh <= 0) return true;
        return self.vk.present(self.vcount, dw, dh, bg_rgb);
    }

    fn crcUpdate(crc_in: u32, data: []const u8) u32 {
        var crc = crc_in ^ 0xFFFFFFFF;
        for (data) |b| {
            crc ^= b;
            var k: u32 = 0;
            while (k < 8) : (k += 1) {
                crc = if ((crc & 1) != 0) (crc >> 1) ^ 0xEDB88320 else crc >> 1;
            }
        }
        return crc ^ 0xFFFFFFFF;
    }

    fn appendU32Be(out: *std.ArrayList(u8), gpa: std.mem.Allocator, v: u32) !void {
        try out.append(gpa, @intCast((v >> 24) & 0xFF));
        try out.append(gpa, @intCast((v >> 16) & 0xFF));
        try out.append(gpa, @intCast((v >> 8) & 0xFF));
        try out.append(gpa, @intCast(v & 0xFF));
    }

    fn pngChunk(out: *std.ArrayList(u8), gpa: std.mem.Allocator, kind: []const u8, data: []const u8) !void {
        try appendU32Be(out, gpa, @intCast(data.len));
        try out.appendSlice(gpa, kind);
        try out.appendSlice(gpa, data);
        var crc: u32 = crcUpdate(0, kind);
        crc = crcUpdate(crc, data);
        try appendU32Be(out, gpa, crc);
    }

    pub fn savePng(self: *Host, path: []const u8) bool {
        const bytes = self.vk.capBytes() orelse return false;
        const w = self.cap_w;
        const h = self.cap_h;
        const stride: usize = @as(usize, w) * 4;
        var raw = std.ArrayList(u8).empty;
        defer raw.deinit(self.gpa);
        raw.ensureTotalCapacity(self.gpa, (stride + 1) * h) catch return false;
        var y: u32 = 0;
        while (y < h) : (y += 1) {
            raw.appendAssumeCapacity(0);
            raw.appendSliceAssumeCapacity(bytes[@as(usize, y) * stride .. @as(usize, y + 1) * stride]);
        }
        const bound: usize = @intCast(c.compressBound(@intCast(raw.items.len)));
        const comp = self.gpa.alloc(u8, bound) catch return false;
        defer self.gpa.free(comp);
        var comp_len: c.uLong = @intCast(comp.len);
        if (c.compress2(comp.ptr, &comp_len, raw.items.ptr, @intCast(raw.items.len), 6) != c.Z_OK) return false;
        var out = std.ArrayList(u8).empty;
        defer out.deinit(self.gpa);
        out.appendSlice(self.gpa, &.{ 137, 80, 78, 71, 13, 10, 26, 10 }) catch return false;
        var ihdr: [13]u8 = undefined;
        ihdr[0] = @intCast((w >> 24) & 0xFF);
        ihdr[1] = @intCast((w >> 16) & 0xFF);
        ihdr[2] = @intCast((w >> 8) & 0xFF);
        ihdr[3] = @intCast(w & 0xFF);
        ihdr[4] = @intCast((h >> 24) & 0xFF);
        ihdr[5] = @intCast((h >> 16) & 0xFF);
        ihdr[6] = @intCast((h >> 8) & 0xFF);
        ihdr[7] = @intCast(h & 0xFF);
        ihdr[8] = 8;
        ihdr[9] = 6;
        ihdr[10] = 0;
        ihdr[11] = 0;
        ihdr[12] = 0;
        pngChunk(&out, self.gpa, "IHDR", &ihdr) catch return false;
        pngChunk(&out, self.gpa, "IDAT", comp[0..@intCast(comp_len)]) catch return false;
        pngChunk(&out, self.gpa, "IEND", &.{}) catch return false;
        return util.writeFile(self.gpa, path, out.items);
    }

    pub fn setTitle(self: *Host, title: [:0]const u8) void {
        if (self.win != null) c.SDL_SetWindowTitle(self.win, title.ptr);
    }

    pub fn setSize(self: *Host, w: u32, h: u32) void {
        if (self.win == null or self.capture) return;
        c.SDL_SetWindowSize(self.win, @intCast(w), @intCast(h));
    }

    pub fn setFullscreen(self: *Host, on: bool) void {
        if (self.win == null or self.capture) return;
        _ = c.SDL_SetWindowFullscreen(self.win, if (on) c.SDL_WINDOW_FULLSCREEN_DESKTOP else 0);
    }

    pub fn clipboardGet(self: *Host, out: []u8) usize {
        _ = self;
        if (out.len == 0) return 0;
        if (c.SDL_HasClipboardText() == 0) return 0;
        const p = c.SDL_GetClipboardText();
        if (p == null) return 0;
        const s = std.mem.span(@as([*:0]const u8, @ptrCast(p)));
        const n = @min(s.len, out.len);
        @memcpy(out[0..n], s[0..n]);
        c.SDL_free(p);
        return n;
    }

    pub fn clipboardSet(self: *Host, data: []const u8) void {
        const z = util.dupeZ(self.gpa, data) catch return;
        defer self.gpa.free(z);
        _ = c.SDL_SetClipboardText(z.ptr);
    }

    pub fn wake() void {
        var ev: c.SDL_Event = std.mem.zeroes(c.SDL_Event);
        ev.type = c.SDL_USEREVENT;
        _ = c.SDL_PushEvent(&ev);
    }

    fn modBits(m: u32) u32 {
        var b: u32 = 0;
        if ((m & @as(u32, @intCast(c.KMOD_SHIFT))) != 0) b |= 1;
        if ((m & @as(u32, @intCast(c.KMOD_CTRL))) != 0) b |= 2;
        if ((m & @as(u32, @intCast(c.KMOD_ALT))) != 0) b |= 4;
        if ((m & @as(u32, @intCast(c.KMOD_GUI))) != 0) b |= 8;
        return b;
    }

    fn keyCodeOf(sym: i32, cp: *u32) u32 {
        if (sym == c.SDLK_RETURN or sym == c.SDLK_KP_ENTER) return 1;
        if (sym == c.SDLK_TAB) return 2;
        if (sym == c.SDLK_BACKSPACE) return 3;
        if (sym == c.SDLK_ESCAPE) return 4;
        if (sym == c.SDLK_INSERT) return 5;
        if (sym == c.SDLK_DELETE) return 6;
        if (sym == c.SDLK_LEFT) return 7;
        if (sym == c.SDLK_RIGHT) return 8;
        if (sym == c.SDLK_UP) return 9;
        if (sym == c.SDLK_DOWN) return 10;
        if (sym == c.SDLK_HOME) return 11;
        if (sym == c.SDLK_END) return 12;
        if (sym == c.SDLK_PAGEUP) return 13;
        if (sym == c.SDLK_PAGEDOWN) return 14;
        if (sym >= c.SDLK_F1 and sym <= c.SDLK_F12) return 15 + @as(u32, @intCast(sym - c.SDLK_F1));
        if (sym >= 0x20 and sym <= 0x10FFFF) {
            cp.* = @intCast(sym);
            return 0;
        }
        return 0xFFFFFFFF;
    }

    fn convertEvent(self: *Host, ev: *const c.SDL_Event, out: *Event) bool {
        _ = self;
        const kind = ev.type;
        if (kind == c.SDL_QUIT) {
            out.* = .{ .kind = EV_QUIT };
            return true;
        }
        if (kind == c.SDL_WINDOWEVENT) {
            const we = ev.window.event;
            if (we == c.SDL_WINDOWEVENT_CLOSE) {
                out.* = .{ .kind = EV_QUIT };
                return true;
            }
            if (we == c.SDL_WINDOWEVENT_SIZE_CHANGED or we == c.SDL_WINDOWEVENT_RESIZED) {
                out.* = .{ .kind = EV_RESIZE, .a = @intCast(@max(0, ev.window.data1)), .b = @intCast(@max(0, ev.window.data2)) };
                return true;
            }
            if (we == c.SDL_WINDOWEVENT_FOCUS_GAINED) {
                out.* = .{ .kind = EV_FOCUS, .a = 1 };
                return true;
            }
            if (we == c.SDL_WINDOWEVENT_FOCUS_LOST) {
                out.* = .{ .kind = EV_FOCUS, .a = 0 };
                return true;
            }
            return false;
        }
        if (kind == c.SDL_KEYDOWN) {
            const sym: i32 = @intCast(ev.key.keysym.sym);
            const mods = modBits(ev.key.keysym.mod);
            var cp: u32 = 0;
            const kc = keyCodeOf(sym, &cp);
            if (kc == 0xFFFFFFFF) return false;
            out.* = .{ .kind = EV_KEYDOWN, .a = kc, .b = cp, .c = mods, .d = if (ev.key.repeat != 0) 1 else 0 };
            return true;
        }
        if (kind == c.SDL_KEYUP) return false;
        if (kind == c.SDL_TEXTINPUT) {
            var txt: [16]u8 = @splat(0);
            var n: usize = 0;
            while (n < 15 and ev.text.text[n] != 0) : (n += 1) txt[n] = @intCast(ev.text.text[n]);
            out.* = .{ .kind = EV_TEXT, .c = modBits(c.SDL_GetModState()), .text = txt, .text_len = @intCast(n) };
            return n > 0;
        }
        if (kind == c.SDL_MOUSEMOTION) {
            out.* = .{ .kind = EV_MOUSEMOVE, .a = @intCast(@max(0, ev.motion.x)), .b = @intCast(@max(0, ev.motion.y)), .c = @intCast(ev.motion.state & 1) };
            return true;
        }
        if (kind == c.SDL_MOUSEBUTTONDOWN) {
            out.* = .{ .kind = EV_MOUSEDOWN, .a = @intCast(@max(0, ev.button.x)), .b = @intCast(@max(0, ev.button.y)), .c = @intCast(ev.button.button), .d = @intCast(ev.button.clicks), .mods = modBits(c.SDL_GetModState()) };
            return true;
        }
        if (kind == c.SDL_MOUSEBUTTONUP) {
            out.* = .{ .kind = EV_MOUSEUP, .a = @intCast(@max(0, ev.button.x)), .b = @intCast(@max(0, ev.button.y)), .c = @intCast(ev.button.button) };
            return true;
        }
        if (kind == c.SDL_MOUSEWHEEL) {
            out.* = .{ .kind = EV_WHEEL, .a = @bitCast(ev.wheel.x), .b = @bitCast(ev.wheel.y) };
            return true;
        }
        return false;
    }

    pub fn waitEvents(self: *Host, out: []Event, timeout_ms: u32) usize {
        var n: usize = 0;
        var ev: c.SDL_Event = undefined;
        if (timeout_ms > 0) {
            if (c.SDL_WaitEventTimeout(&ev, @intCast(timeout_ms)) == 0) return 0;
            if (self.convertEvent(&ev, &out[n])) n += 1;
        }
        while (n < out.len and c.SDL_PollEvent(&ev) != 0) {
            if (self.convertEvent(&ev, &out[n])) n += 1;
        }
        return n;
    }

    pub fn gpuName(self: *Host) []const u8 {
        _ = self;
        return "Vulkan";
    }
};
