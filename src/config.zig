const std = @import("std");
const theme = @import("theme.zig");
const util = @import("util.zig");
const host_mod = @import("host.zig");

pub const CFG_COLS: usize = 84;
pub const CFG_ROWS: usize = 29;
pub const CFG_FONT_PX: u32 = 17;
pub const CFG_PAD_X: u32 = 10;
pub const CFG_PAD_Y: u32 = 8;
const F_BOLD: u32 = 1;
const F_UNDERLINE: u32 = 4;
const STATUS_INITIAL: u32 = 0;
const STATUS_SAVED: u32 = 1;
const STATUS_FAILED: u32 = 2;
pub const ACT_CLOSE: u32 = 1;
pub const ACT_CHANGED: u32 = 2;

pub fn configPathAlloc(gpa: std.mem.Allocator) ?[]u8 {
    if (util.getenv("CRIMSON_CONFIG")) |v| {
        const t = std.mem.trim(u8, v, " \t\r\n");
        if (t.len > 0) return gpa.dupe(u8, t) catch null;
    }
    if (util.getenv("XDG_CONFIG_HOME")) |x| {
        const t = std.mem.trim(u8, x, " \t\r\n");
        if (t.len > 0) return util.joinAlloc(gpa, t, "crimson/config") catch null;
    }
    if (util.getenv("HOME")) |h| {
        const t = std.mem.trim(u8, h, " \t\r\n");
        if (t.len > 0) return util.joinAlloc(gpa, t, ".config/crimson/config") catch null;
    }
    if (util.getenv("USERPROFILE")) |h| {
        const t = std.mem.trim(u8, h, " \t\r\n");
        if (t.len > 0) return util.joinAlloc(gpa, t, ".config/crimson/config") catch null;
    }
    if (util.getenv("APPDATA")) |a| {
        const t = std.mem.trim(u8, a, " \t\r\n");
        if (t.len > 0) return util.joinAlloc(gpa, t, "crimson/config") catch null;
    }
    return null;
}

pub fn configLoadFrom(gpa: std.mem.Allocator, path: []const u8) theme.Config {
    const txt = util.readFileAlloc(gpa, path) orelse return .{};
    defer gpa.free(txt);
    return theme.configParse(txt);
}

pub fn configLoad(gpa: std.mem.Allocator) theme.Config {
    const path = configPathAlloc(gpa) orelse return .{};
    defer gpa.free(path);
    return configLoadFrom(gpa, path);
}

pub fn configSaveTo(gpa: std.mem.Allocator, path: []const u8, cfg: theme.Config) bool {
    if (path.len == 0) return false;
    const txt = theme.configTextAlloc(gpa, cfg) catch return false;
    defer gpa.free(txt);
    return util.writeFile(gpa, path, txt);
}

pub fn configSave(gpa: std.mem.Allocator, cfg: theme.Config) bool {
    const path = configPathAlloc(gpa) orelse return false;
    defer gpa.free(path);
    return configSaveTo(gpa, path, cfg);
}

pub const CONTROL_NONE: u32 = 0;
pub const CONTROL_OPEN: u32 = 1;
pub const CONTROL_RELOAD: u32 = 2;

pub fn controlPathAlloc(gpa: std.mem.Allocator) ![]u8 {
    const base = if (util.getenv("XDG_RUNTIME_DIR")) |v| (if (std.mem.trim(u8, v, " \t\r\n").len > 0) v else "/tmp") else "/tmp";
    return std.fmt.allocPrint(gpa, "{s}/crimson-config-{d}", .{ base, util.pid() });
}

/// 0 = none, 1 = open selector, 2 = reload config request.
pub fn controlTake(gpa: std.mem.Allocator, path: []const u8) u32 {
    const txt = util.readFileAlloc(gpa, path) orelse return CONTROL_NONE;
    defer gpa.free(txt);
    util.removeFile(path);
    if (std.mem.indexOf(u8, txt, "reload") != null) return CONTROL_RELOAD;
    return CONTROL_OPEN;
}

// ---------------------------------------------------------------------------
// Embedded UI
// ---------------------------------------------------------------------------

const Pal = struct {
    base_bg: theme.Rgb,
    base_fg: theme.Rgb,
    card_bg: theme.Rgb,
    focus_bg: theme.Rgb,
    border: theme.Rgb,
    dim: theme.Rgb,
};

fn pal(t: theme.Theme) Pal {
    return .{
        .base_bg = t.bg.mix(t.fg, 0.025),
        .base_fg = t.fg,
        .card_bg = t.bg.mix(t.fg, 0.075),
        .focus_bg = t.bg.mix(t.cursor, 0.28),
        .border = t.bg.mix(t.fg, 0.20),
        .dim = t.fg.mix(t.bg, 0.35),
    };
}

fn setCell(cells: []u32, cols: usize, rows: usize, col: usize, row: usize, cp: u32, fg: theme.Rgb, bg: theme.Rgb, flags: u32) void {
    if (col >= cols or row >= rows) return;
    const base = (row * cols + col) * 4;
    cells[base] = cp;
    cells[base + 1] = fg.pack();
    cells[base + 2] = bg.pack();
    cells[base + 3] = flags;
}

fn fill(cells: []u32, cols: usize, rows: usize, x: usize, y: usize, w: usize, h: usize, fg: theme.Rgb, bg: theme.Rgb) void {
    var yy: usize = 0;
    while (yy < h) : (yy += 1) {
        var xx: usize = 0;
        while (xx < w) : (xx += 1) setCell(cells, cols, rows, x + xx, y + yy, 0, fg, bg, 0);
    }
}

fn swatch(cells: []u32, cols: usize, rows: usize, x: usize, y: usize, w: usize, c: theme.Rgb) void {
    fill(cells, cols, rows, x, y, w, 1, c, c);
}

fn rule(cells: []u32, cols: usize, rows: usize, x: usize, y: usize, w: usize, color: theme.Rgb, bg: theme.Rgb) void {
    var i: usize = 0;
    while (i < w) : (i += 1) setCell(cells, cols, rows, x + i, y, 0x2500, color, bg, 0);
}

fn putText(cells: []u32, cols: usize, rows: usize, col0: usize, row: usize, text: []const u8, fg: theme.Rgb, bg: theme.Rgb, flags: u32) usize {
    if (row >= rows) return col0;
    var c = col0;
    var i: usize = 0;
    while (i < text.len and c < cols) {
        const b0 = text[i];
        const adv: usize = if (b0 < 0x80) 1 else if ((b0 & 0xE0) == 0xC0) 2 else if ((b0 & 0xF0) == 0xE0) 3 else if ((b0 & 0xF8) == 0xF0) 4 else 1;
        const avail = @min(adv, text.len - i);
        var cp: u32 = ' ';
        if (b0 < 0x80) cp = b0 else if (adv == 2 and avail == 2) cp = (@as(u32, b0 & 0x1F) << 6) | @as(u32, text[i + 1] & 0x3F) else if (adv == 3 and avail == 3) cp = (@as(u32, b0 & 0x0F) << 12) | (@as(u32, text[i + 1] & 0x3F) << 6) | @as(u32, text[i + 2] & 0x3F) else if (adv == 4 and avail == 4) cp = (@as(u32, b0 & 0x07) << 18) | (@as(u32, text[i + 1] & 0x3F) << 12) | (@as(u32, text[i + 2] & 0x3F) << 6) | @as(u32, text[i + 3] & 0x3F);
        setCell(cells, cols, rows, c, row, cp, fg, bg, flags);
        c += 1;
        i += if (avail == 0) 1 else avail;
    }
    return c;
}

fn hexStr(c: theme.Rgb, buf: *[8]u8) []const u8 {
    const digits = "0123456789ABCDEF";
    buf[0] = '#';
    buf[1] = digits[c.r >> 4];
    buf[2] = digits[c.r & 15];
    buf[3] = digits[c.g >> 4];
    buf[4] = digits[c.g & 15];
    buf[5] = digits[c.b >> 4];
    buf[6] = digits[c.b & 15];
    return buf[0..7];
}

fn ratioStr(a: theme.Rgb, b: theme.Rgb, buf: *[16]u8) []const u8 {
    const tenths: u32 = @intFromFloat(a.contrast(b) * 10.0 + 0.5);
    return std.fmt.bufPrint(buf, "{d}.{d}", .{ tenths / 10, tenths % 10 }) catch "0.0";
}

fn shortPath(path: []const u8, max_chars: usize, buf: *[128]u8) []const u8 {
    if (path.len == 0) return "";
    var i = path.len;
    var start = path.len;
    var count: usize = 0;
    while (i > 0 and count < max_chars) {
        i -= 1;
        while (i > 0 and (path[i] & 0xC0) == 0x80) i -= 1;
        start = i;
        count += 1;
    }
    if (start > 0) {
        const n = @min(path.len - start, buf.len - 4);
        @memcpy(buf[0..3], "...");
        @memcpy(buf[3 .. 3 + n], path[start .. start + n]);
        return buf[0 .. 3 + n];
    }
    const n = @min(path.len, buf.len);
    @memcpy(buf[0..n], path[0..n]);
    return buf[0..n];
}

fn drawCard(cells: []u32, cols: usize, rows: usize, x: usize, y: usize, w: usize, h: usize, title: []const u8, subtitle: []const u8, selected: bool, focused: bool, t: theme.Theme, p: Pal) void {
    const bg = if (selected) t.cursor else if (focused) p.focus_bg else p.card_bg;
    const fg = if (selected) t.cursor_text else p.base_fg;
    fill(cells, cols, rows, x, y, w, h, bg, bg);
    var line_buf: [80]u8 = undefined;
    const prefix: []const u8 = if (focused) "▶ " else "  ";
    const mark: []const u8 = if (selected) "● " else "○ ";
    const line = std.fmt.bufPrint(&line_buf, "{s}{s}{s}", .{ prefix, mark, title }) catch title;
    _ = putText(cells, cols, rows, x, y, line, fg, bg, F_BOLD);
    if (h > 1) {
        var line2: [96]u8 = undefined;
        const l2 = std.fmt.bufPrint(&line2, "  {s}", .{subtitle}) catch subtitle;
        _ = putText(cells, cols, rows, x, y + 1, l2, fg, bg, 0);
    }
}

const CfgApp = struct {
    gpa: std.mem.Allocator,
    mode: theme.Mode = .dark,
    scheme: theme.Scheme = .crimson,
    shell: theme.Shell = .auto,
    blink: bool = true,
    scrollback: u64 = 2000,
    cols: u64 = 100,
    rows: u64 = 30,
    page: usize = 0,
    focus_row: usize = 0,
    focus_col: usize = 0,
    status: u32 = STATUS_INITIAL,
    path: []const u8 = "",
};

pub const CfgSession = struct {
    app: CfgApp,

    pub fn new(gpa: std.mem.Allocator, cfg: theme.Config, path: []const u8) CfgSession {
        var s: CfgSession = .{ .app = .{ .gpa = gpa, .path = path } };
        s.reset(cfg);
        return s;
    }

    pub fn reset(self: *CfgSession, cfg: theme.Config) void {
        const path = self.app.path;
        const gpa = self.app.gpa;
        self.app = .{ .gpa = gpa, .path = path };
        self.app.mode = cfg.mode;
        self.app.scheme = cfg.scheme;
        self.app.shell = cfg.shell;
        self.app.blink = cfg.blink;
        self.app.scrollback = cfg.scrollback;
        self.app.cols = cfg.cols;
        self.app.rows = cfg.rows;
        self.app.focus_row = 0;
        self.app.focus_col = if (cfg.mode == .dark) 0 else 1;
        self.app.status = STATUS_INITIAL;
    }

    pub fn sync(self: *CfgSession, cfg: theme.Config) void {
        self.app.mode = cfg.mode;
        self.app.scheme = cfg.scheme;
        self.app.shell = cfg.shell;
        self.app.blink = cfg.blink;
        self.app.scrollback = cfg.scrollback;
        self.app.cols = cfg.cols;
        self.app.rows = cfg.rows;
        self.app.focus_col = selectedCol(self.app, self.app.focus_row);
    }

    pub fn config(self: *const CfgSession) theme.Config {
        return current(self.app);
    }

    pub fn key(self: *CfgSession, code: u32, cp: u32, mods: u32) u32 {
        _ = mods;
        if (code == 4) return ACT_CLOSE;
        if (code == 1) {
            saveCurrent(&self.app);
            return ACT_CLOSE;
        }
        var act: u32 = 0;
        if (code == 9) {
            if (self.app.focus_row > 0) focusToRow(&self.app, self.app.focus_row - 1);
        } else if (code == 10) {
            if (self.app.focus_row < rowMax(self.app)) focusToRow(&self.app, self.app.focus_row + 1);
        } else if (code == 2) {
            self.app.page = if (self.app.page == 0) 1 else 0;
            focusToRow(&self.app, 0);
        } else if (code == 7) {
            if (moveChoice(&self.app, -1)) act |= ACT_CHANGED;
        } else if (code == 8) {
            if (moveChoice(&self.app, 1)) act |= ACT_CHANGED;
        } else if (code == 0 and (cp == 114 or cp == 82)) {
            resetAll(&self.app);
            act |= ACT_CHANGED;
        }
        return act;
    }

    pub fn mouse(self: *CfgSession, col: usize, row: usize, view_cols: usize, view_rows: usize) u32 {
        const ox = if (view_cols > CFG_COLS) (view_cols - CFG_COLS) / 2 else 0;
        const oy = if (view_rows > CFG_ROWS) (view_rows - CFG_ROWS) / 2 else 0;
        if (col < ox or row < oy) return 0;
        const lx = col - ox;
        const ly = row - oy;
        if (lx >= CFG_COLS or ly >= CFG_ROWS) return 0;
        return if (handleMouse(&self.app, lx, ly)) ACT_CHANGED else 0;
    }

    pub fn render(self: *const CfgSession, scratch: []u32, dst: []u32, cols: usize, rows: usize) void {
        const needed = CFG_COLS * CFG_ROWS * 4;
        if (scratch.len < needed or dst.len < cols * rows * 4) return;
        buildCells(self.app, scratch[0..needed], CFG_COLS, CFG_ROWS);
        const ox = if (cols > CFG_COLS) (cols - CFG_COLS) / 2 else 0;
        const oy = if (rows > CFG_ROWS) (rows - CFG_ROWS) / 2 else 0;
        const bw = @min(CFG_COLS, cols);
        const bh = @min(CFG_ROWS, rows);
        var ly: usize = 0;
        while (ly < bh) : (ly += 1) {
            var lx: usize = 0;
            while (lx < bw) : (lx += 1) {
                const src = (ly * CFG_COLS + lx) * 4;
                const d = ((oy + ly) * cols + ox + lx) * 4;
                dst[d] = scratch[src];
                dst[d + 1] = scratch[src + 1];
                dst[d + 2] = scratch[src + 2];
                dst[d + 3] = scratch[src + 3];
            }
        }
    }
};

pub fn cellsNeeded() usize {
    return CFG_COLS * CFG_ROWS * 4;
}

pub fn backdrop(t: theme.Theme) u32 {
    return t.bg.mix(t.fg, 0.025).pack();
}

fn modeIndex(m: theme.Mode) usize {
    return if (m == .dark) 0 else 1;
}
fn schemeIndex(s: theme.Scheme) usize {
    return @backingInt(s);
}
fn shellIndex(s: theme.Shell) usize {
    return @backingInt(s);
}

fn selectedCol(app: CfgApp, row: usize) usize {
    if (app.page == 0) {
        if (row == 0) return modeIndex(app.mode);
        return schemeIndex(app.scheme);
    }
    return switch (row) {
        0 => shellIndex(app.shell),
        1 => if (app.blink) 0 else 1,
        2 => theme.scrollbackIndex(app.scrollback),
        else => theme.windowIndex(app.cols, app.rows),
    };
}

fn rowMax(app: CfgApp) usize {
    return if (app.page == 0) 1 else 3;
}

fn focusToRow(app: *CfgApp, row: usize) void {
    app.focus_row = row;
    app.focus_col = selectedCol(app.*, row);
}

fn current(app: CfgApp) theme.Config {
    return .{
        .mode = app.mode,
        .scheme = app.scheme,
        .shell = app.shell,
        .blink = app.blink,
        .scrollback = app.scrollback,
        .cols = app.cols,
        .rows = app.rows,
    };
}

fn saveCurrent(app: *CfgApp) void {
    const ok = configSaveTo(app.gpa, app.path, current(app.*));
    app.status = if (ok) STATUS_SAVED else STATUS_FAILED;
}

fn cycleIndex(idx: usize, count: usize, dir: i32) usize {
    if (count == 0) return 0;
    if (dir < 0) return if (idx == 0) count - 1 else idx - 1;
    return (idx + 1) % count;
}

fn moveChoice(app: *CfgApp, dir: i32) bool {
    if (app.page == 0) {
        if (app.focus_row == 0) {
            if (dir < 0) {
                if (app.mode == .light) {
                    app.mode = .dark;
                    app.focus_col = 0;
                    saveCurrent(app);
                    return true;
                }
            } else if (app.mode == .dark) {
                app.mode = .light;
                app.focus_col = 1;
                saveCurrent(app);
                return true;
            }
            return false;
        }
        const next = cycleIndex(schemeIndex(app.scheme), theme.schemeCount(), dir);
        app.scheme = theme.schemeAt(next);
        app.focus_col = next;
        saveCurrent(app);
        return true;
    }
    switch (app.focus_row) {
        0 => {
            const next = cycleIndex(shellIndex(app.shell), theme.shellCount(), dir);
            app.shell = theme.shellAt(next);
            app.focus_col = next;
        },
        1 => {
            app.blink = !app.blink;
            app.focus_col = if (app.blink) 0 else 1;
        },
        2 => {
            const next = cycleIndex(theme.scrollbackIndex(app.scrollback), theme.scrollbackCount(), dir);
            app.scrollback = theme.scrollbackAt(next);
            app.focus_col = next;
        },
        else => {
            const next = cycleIndex(theme.windowIndex(app.cols, app.rows), theme.windowCount(), dir);
            app.cols = theme.windowCols(next);
            app.rows = theme.windowRows(next);
            app.focus_col = next;
        },
    }
    saveCurrent(app);
    return true;
}

fn resetAll(app: *CfgApp) void {
    const def: theme.Config = .{};
    app.mode = def.mode;
    app.scheme = def.scheme;
    app.shell = def.shell;
    app.blink = def.blink;
    app.scrollback = def.scrollback;
    app.cols = def.cols;
    app.rows = def.rows;
    app.page = 0;
    app.focus_row = 0;
    app.focus_col = 0;
    saveCurrent(app);
}

fn hitCard(col: usize, row: usize, y: usize, x0: usize, w: usize, step: usize, count: usize) ?usize {
    if (row != y or col < x0) return null;
    const rel = col - x0;
    const k = rel / step;
    if (k >= count or rel % step >= w) return null;
    return k;
}

fn handleMouse(app: *CfgApp, col: usize, row: usize) bool {
    if (app.page == 0) {
        if (row == 5 or row == 6) {
            if (col >= 4 and col < 40) {
                app.focus_row = 0;
                app.focus_col = 0;
                if (app.mode == .light) {
                    app.mode = .dark;
                    saveCurrent(app);
                    return true;
                }
            } else if (col >= 44 and col < 80) {
                app.focus_row = 0;
                app.focus_col = 1;
                if (app.mode == .dark) {
                    app.mode = .light;
                    saveCurrent(app);
                    return true;
                }
            }
            return false;
        }
        if (row == 9 or row == 10) {
            if (col >= 4 and col < 79) {
                const base: usize = if (row == 9) 0 else 4;
                const col_i = (col - 4) / 19;
                const k = base + col_i;
                const x0 = 4 + col_i * 19;
                if (k < theme.schemeCount() and col >= x0 and col < x0 + 18) {
                    const sc = theme.schemeAt(k);
                    app.focus_row = 1;
                    app.focus_col = k;
                    if (app.scheme != sc) {
                        app.scheme = sc;
                        saveCurrent(app);
                        return true;
                    }
                }
            }
        }
        return false;
    }
    if (hitCard(col, row, 5, 4, 14, 15, theme.shellCount())) |k| {
        const sh = theme.shellAt(k);
        app.focus_row = 0;
        app.focus_col = k;
        if (app.shell != sh) {
            app.shell = sh;
            saveCurrent(app);
            return true;
        }
        return false;
    }
    if (hitCard(col, row, 9, 4, 18, 19, 2)) |k| {
        const b = k == 0;
        app.focus_row = 1;
        app.focus_col = k;
        if (app.blink != b) {
            app.blink = b;
            saveCurrent(app);
            return true;
        }
        return false;
    }
    if (hitCard(col, row, 12, 4, 18, 19, theme.scrollbackCount())) |k| {
        const n = theme.scrollbackAt(k);
        app.focus_row = 2;
        app.focus_col = k;
        if (app.scrollback != n) {
            app.scrollback = n;
            saveCurrent(app);
            return true;
        }
        return false;
    }
    if (hitCard(col, row, 16, 4, 23, 25, theme.windowCount())) |k| {
        const nc = theme.windowCols(k);
        const nr = theme.windowRows(k);
        app.focus_row = 3;
        app.focus_col = k;
        if (app.cols != nc or app.rows != nr) {
            app.cols = nc;
            app.rows = nr;
            saveCurrent(app);
            return true;
        }
        return false;
    }
    return false;
}

fn buildCells(app: CfgApp, cells: []u32, cols: usize, rows: usize) void {
    const t = theme.themeFor(app.mode, app.scheme);
    const p = pal(t);
    const total = cols * rows;
    var ci: usize = 0;
    while (ci < total) : (ci += 1) {
        const base = ci * 4;
        cells[base] = 0;
        cells[base + 1] = p.base_fg.pack();
        cells[base + 2] = p.base_bg.pack();
        cells[base + 3] = 0;
    }
    _ = putText(cells, cols, rows, 4, 1, "CRIMSON", t.cursor, p.base_bg, F_BOLD);
    _ = putText(cells, cols, rows, 13, 1, if (app.page == 0) "theme selector" else "terminal settings", p.dim, p.base_bg, 0);
    _ = putText(cells, cols, rows, 62, 1, if (app.page == 0) "1/2  Appearance" else "2/2  Terminal", p.dim, p.base_bg, 0);
    rule(cells, cols, rows, 4, 2, 76, p.border, p.base_bg);
    if (app.page == 0) {
        _ = putText(cells, cols, rows, 4, 4, "MODE", t.cursor, p.base_bg, F_BOLD);
        _ = putText(cells, cols, rows, 10, 4, "choose Dark or Light", p.dim, p.base_bg, 0);
        for (0..theme.modeCount()) |mi| {
            const m = theme.modeAt(mi);
            const mx = 4 + mi * 40;
            drawCard(cells, cols, rows, mx, 5, 36, 2, theme.modeName(m), theme.modeDesc(m), app.mode == m, app.focus_row == 0 and app.focus_col == mi, t, p);
        }
        _ = putText(cells, cols, rows, 4, 8, "COLOR SCHEME", t.cursor, p.base_bg, F_BOLD);
        _ = putText(cells, cols, rows, 18, 8, "pick an accent family", p.dim, p.base_bg, 0);
        for (0..theme.schemeCount()) |si| {
            const sc = theme.schemeAt(si);
            const sc_col = si % 4;
            const sc_row: usize = if (si < 4) 9 else 10;
            const sc_x = 4 + sc_col * 19;
            drawCard(cells, cols, rows, sc_x, sc_row, 18, 1, theme.schemeName(sc), "", app.scheme == sc, app.focus_row == 1 and app.focus_col == si, t, p);
        }
        const sx = putText(cells, cols, rows, 4, 11, "Selected: ", p.dim, p.base_bg, 0);
        const sx2 = putText(cells, cols, rows, sx, 11, theme.schemeName(app.scheme), t.cursor, p.base_bg, F_BOLD);
        const sx3 = putText(cells, cols, rows, sx2, 11, " — ", p.dim, p.base_bg, 0);
        _ = putText(cells, cols, rows, sx3, 11, theme.schemeDesc(app.scheme), p.dim, p.base_bg, 0);

        _ = putText(cells, cols, rows, 4, 12, "PREVIEW", t.cursor, p.base_bg, F_BOLD);
        _ = putText(cells, cols, rows, 13, 12, "live sample of the active palette", p.dim, p.base_bg, 0);
        fill(cells, cols, rows, 4, 13, 76, 8, t.bg, t.bg);
        var bar_r: usize = 13;
        while (bar_r < 21) : (bar_r += 1) {
            setCell(cells, cols, rows, 4, bar_r, 0x2502, p.border, t.bg, 0);
            setCell(cells, cols, rows, 79, bar_r, 0x2502, p.border, t.bg, 0);
        }
        const panel_dim = t.fg.mix(t.bg, 0.35);
        const px = putText(cells, cols, rows, 6, 13, "user@crimson", t.ansi[6], t.bg, 0);
        _ = putText(cells, cols, rows, px + 2, 13, "~/Projects/crimson", panel_dim, t.bg, 0);
        const px2 = putText(cells, cols, rows, 6, 14, "❯ ", t.cursor, t.bg, F_BOLD);
        _ = putText(cells, cols, rows, px2, 14, "ls --color", t.fg, t.bg, 0);
        const px3 = putText(cells, cols, rows, 6, 15, "src/  docs/  ", t.ansi[4], t.bg, 0);
        const px4 = putText(cells, cols, rows, px3, 15, "theme.zig", t.ansi[3], t.bg, 0);
        _ = putText(cells, cols, rows, px4, 15, "  README.md  build.sh", t.fg, t.bg, 0);
        const px5 = putText(cells, cols, rows, 6, 16, "❯ ", t.cursor, t.bg, F_BOLD);
        _ = putText(cells, cols, rows, px5, 16, "echo Readable by default", t.fg, t.bg, 0);
        _ = putText(cells, cols, rows, 6, 17, "Readable by default. Long sessions stay comfortable.", t.fg, t.bg, 0);
        const sw_x = 6;
        for (0..16) |si| swatch(cells, cols, rows, sw_x + si * 2, 18, 2, t.ansi[si]);
        _ = putText(cells, cols, rows, sw_x + 34, 18, "ANSI palette", panel_dim, t.bg, 0);
        const sel_bg = t.bg.mix(t.selection_bg, t.selection_alpha);
        fill(cells, cols, rows, 6, 19, 10, 1, t.fg, sel_bg);
        _ = putText(cells, cols, rows, 6, 19, " Selected ", t.fg, sel_bg, 0);
        swatch(cells, cols, rows, 16, 19, 1, t.cursor);
        const sx_1 = 18;
        const sx_2 = putText(cells, cols, rows, sx_1, 19, "link", t.link_color, t.bg, F_UNDERLINE);
        const sx_3 = putText(cells, cols, rows, sx_2 + 2, 19, "error", t.ansi[1], t.bg, 0);
        const sx_4 = putText(cells, cols, rows, sx_3 + 2, 19, "ok", t.ansi[2], t.bg, 0);
        const sx_5 = putText(cells, cols, rows, sx_4 + 2, 19, "warn", t.ansi[3], t.bg, 0);
        _ = putText(cells, cols, rows, sx_5 + 2, 19, "accent", t.cursor, t.bg, 0);
        var theme_line_buf: [64]u8 = undefined;
        const theme_line = std.fmt.bufPrint(&theme_line_buf, "theme: {s} · {s}", .{ theme.modeName(app.mode), theme.schemeName(app.scheme) }) catch "theme";
        _ = putText(cells, cols, rows, 6, 20, theme_line, panel_dim, t.bg, 0);

        _ = putText(cells, cols, rows, 4, 22, "PALETTE", t.cursor, p.base_bg, F_BOLD);
        const pal_x = 13;
        const px_a = putText(cells, cols, rows, pal_x, 22, "Ink ", p.dim, p.base_bg, 0);
        swatch(cells, cols, rows, px_a, 22, 2, t.fg);
        var hb1: [8]u8 = undefined;
        const hs1 = hexStr(t.fg, &hb1);
        const px_b0 = putText(cells, cols, rows, px_a + 2, 22, " ", p.dim, p.base_bg, 0);
        const px_b = putText(cells, cols, rows, px_b0, 22, hs1, p.dim, p.base_bg, 0);
        const px_b1 = putText(cells, cols, rows, px_b, 22, "   Ground ", p.dim, p.base_bg, 0);
        swatch(cells, cols, rows, px_b1, 22, 2, t.bg);
        var hb2: [8]u8 = undefined;
        const hs2 = hexStr(t.bg, &hb2);
        const px_c0 = putText(cells, cols, rows, px_b1 + 2, 22, " ", p.dim, p.base_bg, 0);
        const px_c = putText(cells, cols, rows, px_c0, 22, hs2, p.dim, p.base_bg, 0);
        const px_d = putText(cells, cols, rows, px_c, 22, "   Cursor ", p.dim, p.base_bg, 0);
        swatch(cells, cols, rows, px_d, 22, 2, t.cursor);
        var hb3: [8]u8 = undefined;
        const hs3 = hexStr(t.cursor, &hb3);
        const px_e0 = putText(cells, cols, rows, px_d + 2, 22, " ", p.dim, p.base_bg, 0);
        _ = putText(cells, cols, rows, px_e0, 22, hs3, p.dim, p.base_bg, 0);

        _ = putText(cells, cols, rows, 4, 23, "CONTRAST", t.cursor, p.base_bg, F_BOLD);
        var rb: [16]u8 = undefined;
        var rc: [16]u8 = undefined;
        var rl: [16]u8 = undefined;
        var rr: [16]u8 = undefined;
        const body_r = ratioStr(t.fg, t.bg, &rb);
        const cur_r = ratioStr(t.cursor, t.bg, &rc);
        const link_r = ratioStr(t.link_color, t.bg, &rl);
        const red_r = ratioStr(t.ansi[1], t.bg, &rr);
        const grade: []const u8 = if (t.fg.contrast(t.bg) >= 7.0) "AAA" else if (t.fg.contrast(t.bg) >= 4.5) "AA" else "low";
        var cb: [160]u8 = undefined;
        const cline = std.fmt.bufPrint(&cb, "body {s}:1 {s}   cursor {s}:1   link {s}:1   ANSI red {s}:1", .{ body_r, grade, cur_r, link_r, red_r }) catch "contrast";
        _ = putText(cells, cols, rows, 13, 23, cline, p.base_fg, p.base_bg, 0);
    } else {
        _ = putText(cells, cols, rows, 4, 4, "SHELL", t.cursor, p.base_bg, F_BOLD);
        _ = putText(cells, cols, rows, 10, 4, "default shell for new Crimson tabs only", p.dim, p.base_bg, 0);
        for (0..theme.shellCount()) |sh_i| {
            const sh = theme.shellAt(sh_i);
            drawCard(cells, cols, rows, 4 + sh_i * 15, 5, 14, 1, theme.shellName(sh), "", app.shell == sh, app.focus_row == 0 and app.focus_col == sh_i, t, p);
        }
        const shx0 = putText(cells, cols, rows, 4, 6, "Selected: ", p.dim, p.base_bg, 0);
        const shx1 = putText(cells, cols, rows, shx0, 6, theme.shellName(app.shell), t.cursor, p.base_bg, F_BOLD);
        const shx2 = putText(cells, cols, rows, shx1, 6, " — ", p.dim, p.base_bg, 0);
        _ = putText(cells, cols, rows, shx2, 6, theme.shellDesc(app.shell), p.dim, p.base_bg, 0);

        _ = putText(cells, cols, rows, 4, 8, "CURSOR BLINK", t.cursor, p.base_bg, F_BOLD);
        _ = putText(cells, cols, rows, 18, 8, "blink or keep the cursor solid", p.dim, p.base_bg, 0);
        drawCard(cells, cols, rows, 4, 9, 18, 1, "On", "", app.blink, app.focus_row == 1 and app.focus_col == 0, t, p);
        drawCard(cells, cols, rows, 23, 9, 18, 1, "Off", "", !app.blink, app.focus_row == 1 and app.focus_col == 1, t, p);

        _ = putText(cells, cols, rows, 4, 11, "SCROLLBACK", t.cursor, p.base_bg, F_BOLD);
        _ = putText(cells, cols, rows, 16, 11, "scrollback lines per tab (applies live)", p.dim, p.base_bg, 0);
        for (0..theme.scrollbackCount()) |sb_i| {
            const n = theme.scrollbackAt(sb_i);
            var nb: [16]u8 = undefined;
            const ntext = std.fmt.bufPrint(&nb, "{d}", .{n}) catch "2000";
            drawCard(cells, cols, rows, 4 + sb_i * 19, 12, 18, 1, ntext, "", app.scrollback == n, app.focus_row == 2 and app.focus_col == sb_i, t, p);
        }
        var sb_buf: [80]u8 = undefined;
        const sb_desc = std.fmt.bufPrint(&sb_buf, "Selected: {d} lines — cold pages compress on idle", .{app.scrollback}) catch "Selected";
        _ = putText(cells, cols, rows, 4, 13, sb_desc, p.dim, p.base_bg, 0);

        _ = putText(cells, cols, rows, 4, 15, "WINDOW SIZE", t.cursor, p.base_bg, F_BOLD);
        _ = putText(cells, cols, rows, 17, 15, "base size for new Crimson windows", p.dim, p.base_bg, 0);
        for (0..theme.windowCount()) |w_i| {
            const wc = theme.windowCols(w_i);
            const wr = theme.windowRows(w_i);
            drawCard(cells, cols, rows, 4 + w_i * 25, 16, 23, 1, theme.windowName(w_i), "", app.cols == wc and app.rows == wr, app.focus_row == 3 and app.focus_col == w_i, t, p);
        }
        var w_buf: [80]u8 = undefined;
        const w_desc = std.fmt.bufPrint(&w_buf, "Selected: {d}x{d} — applies live to this window", .{ app.cols, app.rows }) catch "Selected";
        _ = putText(cells, cols, rows, 4, 17, w_desc, p.dim, p.base_bg, 0);
        var active_buf: [128]u8 = undefined;
        const active_line = std.fmt.bufPrint(&active_buf, "Active: {s}  ·  blink {s}  ·  {d} lines  ·  {d}x{d}", .{
            theme.shellName(app.shell),
            if (app.blink) "on" else "off",
            app.scrollback,
            app.cols,
            app.rows,
        }) catch "Active";
        _ = putText(cells, cols, rows, 4, 19, active_line, p.base_fg, p.base_bg, 0);
        _ = putText(cells, cols, rows, 4, 20, "Crimson-only: never changes your login shell or other terminals.", p.dim, p.base_bg, 0);
    }
    rule(cells, cols, rows, 4, 25, 76, p.border, p.base_bg);
    const status_fg = if (app.status == STATUS_FAILED) t.ansi[1] else if (app.status == STATUS_SAVED) t.ansi[2] else p.dim;
    const status_prefix: []const u8 = if (app.status == STATUS_FAILED) "  Could not save config: " else if (app.status == STATUS_SAVED) "  Saved to " else "  Config file: ";
    var sp_buf: [128]u8 = undefined;
    const shown_path = if (app.path.len > 0) shortPath(app.path, 52, &sp_buf) else "(set XDG_CONFIG_HOME or HOME)";
    var status_buf: [256]u8 = undefined;
    const status_line = std.fmt.bufPrint(&status_buf, "{s}{s}", .{ status_prefix, shown_path }) catch status_prefix;
    _ = putText(cells, cols, rows, 4, 26, status_line, status_fg, p.base_bg, 0);
    _ = putText(cells, cols, rows, 4, 27, "  ←/→ choose  ↑/↓ row  Tab section  Enter save & close  R reset  Esc close", p.dim, p.base_bg, 0);
    _ = putText(cells, cols, rows, 4, 28, if (app.page == 0) "  Appearance changes apply live to Crimson windows." else "  Appearance, blink, scrollback and size apply live; shell to new tabs.", p.dim, p.base_bg, 0);
}

// ---------------------------------------------------------------------------
// CLI (`crimson config` / `crimson-config`)
// ---------------------------------------------------------------------------

pub const CfgArgs = struct {
    screenshot: ?[]const u8 = null,
    mode: ?theme.Mode = null,
    scheme: ?theme.Scheme = null,
    page: usize = 0,
    reload: bool = false,
    help: bool = false,
    version: bool = false,
    error_msg: ?[]const u8 = null,
};

pub fn usage() []const u8 {
    return "crimson-config is confined to Crimson: type `crimson-config` (or `crimson config`)\ninside a running Crimson terminal to open the embedded selector, or\n`crimson-config reload` to re-read the saved config and apply it to the current\nCrimson window. Running it from another terminal is refused.\n\nHeadless development/testing options:\n  --mode <dark|light>    start on this mode (with --screenshot)\n  --scheme <name>        crimson | rosewood | ember | ocean | evergreen | amethyst | cobalt | graphite\n  --screenshot <png>     render the selector headlessly and exit\n  --page <appearance|terminal>  selector page for --screenshot\n  -V, --version          print version and exit\n  -h, --help             print this help and exit\n";
}

pub fn parseArgs(args: []const []const u8) CfgArgs {
    var a: CfgArgs = .{};
    var i: usize = 0;
    while (i < args.len) : (i += 1) {
        const w = args[i];
        if (std.mem.eql(u8, w, "-h") or std.mem.eql(u8, w, "--help")) {
            a.help = true;
        } else if (std.mem.eql(u8, w, "-V") or std.mem.eql(u8, w, "--version")) {
            a.version = true;
        } else if (std.mem.eql(u8, w, "reload")) {
            a.reload = true;
        } else if (std.mem.eql(u8, w, "--screenshot")) {
            if (i + 1 < args.len) {
                i += 1;
                a.screenshot = args[i];
            } else if (a.error_msg == null) a.error_msg = "--screenshot needs a path";
        } else if (std.mem.eql(u8, w, "--page")) {
            if (i + 1 < args.len) {
                i += 1;
                if (theme.eqCI(args[i], "terminal")) a.page = 1 else if (theme.eqCI(args[i], "appearance")) a.page = 0 else if (a.error_msg == null) a.error_msg = "--page must be appearance or terminal";
            } else if (a.error_msg == null) a.error_msg = "--page needs a value";
        } else if (std.mem.eql(u8, w, "--mode")) {
            if (i + 1 < args.len) {
                i += 1;
                if (theme.parseMode(args[i])) |m| a.mode = m else if (a.error_msg == null) a.error_msg = "--mode must be dark or light";
            } else if (a.error_msg == null) a.error_msg = "--mode needs a value";
        } else if (std.mem.eql(u8, w, "--scheme")) {
            if (i + 1 < args.len) {
                i += 1;
                if (theme.parseScheme(args[i])) |sc| a.scheme = sc else if (a.error_msg == null) a.error_msg = "--scheme must be crimson, rosewood, ember, ocean, evergreen, amethyst, cobalt or graphite";
            } else if (a.error_msg == null) a.error_msg = "--scheme needs a value";
        } else if (a.error_msg == null) {
            a.error_msg = w;
        }
    }
    return a;
}

fn runScreenshot(gpa: std.mem.Allocator, initial: theme.Config, path: []const u8, shot: []const u8, page: usize) u8 {
    var h: host_mod.Host = undefined;
    var metrics: [3]u32 = .{ 0, 0, 0 };
    if (!host_mod.Host.init(&h, gpa, CFG_FONT_PX * 2, &metrics)) {
        util.err("crimson-config: failed to initialize native GPU capture\n");
        return 1;
    }
    defer h.close();
    const cw = metrics[0];
    const ch = metrics[1];
    const pad_x = CFG_PAD_X * 2;
    const pad_y = CFG_PAD_Y * 2;
    const w: u32 = @as(u32, @intCast(CFG_COLS)) * cw + pad_x * 2;
    const hgt: u32 = @as(u32, @intCast(CFG_ROWS)) * ch + pad_y * 2;
    if (!h.openCapture(w, hgt)) {
        util.err("crimson-config: failed to open native GPU capture target\n");
        return 1;
    }
    var sess = CfgSession.new(gpa, initial, path);
    sess.app.page = page;
    focusToRow(&sess.app, 0);
    const scratch = gpa.alloc(u32, CFG_COLS * CFG_ROWS * 4) catch return 1;
    defer gpa.free(scratch);
    @memset(scratch, 0);
    buildCells(sess.app, scratch, CFG_COLS, CFG_ROWS);
    const t = theme.themeFor(sess.app.mode, sess.app.scheme);
    const ok = h.render(scratch, CFG_COLS, CFG_ROWS, cw, ch, pad_x, pad_y, backdrop(t), t.cursor.pack());
    if (!ok) return 1;
    return if (h.savePng(shot)) 0 else 1;
}

pub fn runConfigCli(gpa: std.mem.Allocator, args: []const []const u8) u8 {
    const a = parseArgs(args);
    if (a.error_msg) |msg| {
        util.err("crimson-config: ");
        util.err(msg);
        util.err("\n");
        util.err(usage());
        return 2;
    }
    if (a.help) {
        util.out(usage());
        return 0;
    }
    if (a.version) {
        util.out("crimson-config 0.3.0 — graphical theme selector for Crimson\n");
        return 0;
    }
    if (a.screenshot == null) {
        if (util.getenv("CRIMSON_CONTROL_FILE")) |path| {
            const req: []const u8 = if (a.reload) "reload\n" else "open\n";
            if (util.writeFile(gpa, path, req)) return 0;
        }
        if (a.reload) {
            util.err("crimson-config reload: this command is confined to Crimson. Run it inside a Crimson terminal.\n");
        } else {
            util.err("crimson-config: this command is confined to Crimson. Type `crimson-config` inside a Crimson terminal.\n");
        }
        return 2;
    }
    if (a.reload) {
        util.err("crimson-config: reload cannot be combined with --screenshot\n");
        return 2;
    }
    const initial_cfg = configLoad(gpa);
    var initial = initial_cfg;
    if (a.mode) |m| initial.mode = m;
    if (a.scheme) |sc| initial.scheme = sc;
    const path_opt = configPathAlloc(gpa);
    const path: []const u8 = if (path_opt) |p| p else "";
    defer if (path_opt) |p| gpa.free(p);
    return runScreenshot(gpa, initial, path, a.screenshot.?, a.page);
}
