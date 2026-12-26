const std = @import("std");
const theme = @import("theme.zig");

pub const Attr = struct {
    pub const bold: u16 = 1 << 0;
    pub const italic: u16 = 1 << 1;
    pub const underline_single: u16 = 1 << 2;
    pub const underline_double: u16 = 1 << 3;
    pub const strike: u16 = 1 << 4;
    pub const overline: u16 = 1 << 5;
    pub const dim: u16 = 1 << 6;
    pub const hidden: u16 = 1 << 7;
    pub const reverse: u16 = 1 << 8;
};

pub const Cell = struct {
    cp: u32 = 32,
    fg: u32 = 0,
    bg: u32 = 0,
    attrs: u16 = 0,
    flags: u8 = 0,
    link: u32 = 0,
};

pub const CELL_WIDE: u8 = 1;
pub const CELL_WIDE_TAIL: u8 = 2;

pub fn colorIndexed(idx: u8) u32 {
    return 0x40000000 | @as(u32, idx);
}

pub fn colorRgb(r: u8, g: u8, b: u8) u32 {
    return 0x80000000 | (@as(u32, r) << 16) | (@as(u32, g) << 8) | @as(u32, b);
}

pub fn colorIsDefault(c: u32) bool {
    return (c & 0xC0000000) == 0;
}

pub fn colorToRgb(c: u32, t: theme.Theme, fallback: theme.Rgb) theme.Rgb {
    if ((c & 0x40000000) != 0) return t.indexed(@intCast(c & 0xFF));
    if ((c & 0x80000000) != 0) {
        return .{
            .r = @intCast((c >> 16) & 0xFF),
            .g = @intCast((c >> 8) & 0xFF),
            .b = @intCast(c & 0xFF),
        };
    }
    return fallback;
}

pub const CursorShape = enum { block, bar, underline };

pub const Modes = struct {
    app_cursor: bool = false,
    cursor_visible: bool = true,
    auto_wrap: bool = true,
    origin_mode: bool = false,
    insert_mode: bool = false,
    bracketed_paste: bool = false,
    focus_events: bool = false,
    mouse_tracking: u8 = 0, // 0 off, 1 normal, 2 button, 3 any
    mouse_sgr: bool = false,
    alt_screen: bool = false,
};

pub const Row = struct {
    cells: []Cell,
    wrapped: bool = false,
};

pub const Screen = struct {
    lines: std.ArrayList(Row) = .empty,
    head: usize = 0,
    vh: usize = 0,
    vw: usize = 0,
    cur_row: usize = 0,
    cur_col: usize = 0,
    saved_row: usize = 0,
    saved_col: usize = 0,
    scroll_top: usize = 0,
    scroll_bottom: usize = 0,
    view_offset: usize = 0,
    evicted: u64 = 0,
    scrollback_limit: usize = 2000,
    last_cp: u32 = 32,

    pub fn count(self: *const Screen) usize {
        return self.lines.items.len - self.head;
    }

    fn lineAt(self: *Screen, storage_idx: usize) *Row {
        return &self.lines.items[storage_idx];
    }

    fn viewTopStorage(self: *const Screen) usize {
        const n = self.count();
        return self.head + (if (n >= self.vh) n - self.vh else 0);
    }

    pub fn scrollbackLen(self: *const Screen) usize {
        const n = self.count();
        return if (n > self.vh) n - self.vh else 0;
    }

    fn allocRow(self: *Screen, gpa: std.mem.Allocator) !Row {
        const cells = try gpa.alloc(Cell, self.vw);
        for (cells) |*c| c.* = .{};
        return .{ .cells = cells };
    }

    fn blankRow(self: *Screen) void {
        const r = self.lineAt(self.cur_row);
        for (r.cells) |*c| c.* = .{};
        r.wrapped = false;
    }

    fn appendBlank(self: *Screen, gpa: std.mem.Allocator) !void {
        const row = try self.allocRow(gpa);
        try self.lines.append(gpa, row);
    }

    fn evictOldest(self: *Screen, gpa: std.mem.Allocator) void {
        if (self.head >= self.lines.items.len) return;
        gpa.free(self.lines.items[self.head].cells);
        self.head += 1;
        self.evicted += 1;
        if (self.cur_row < self.head) self.cur_row = self.head;
        if (self.saved_row < self.head) self.saved_row = self.head;
    }

    fn compact(self: *Screen, gpa: std.mem.Allocator) !void {
        if (self.head > 256 and self.head * 2 > self.lines.items.len) {
            const remaining = self.count();
            var nlist: std.ArrayList(Row) = .empty;
            try nlist.ensureTotalCapacity(gpa, remaining);
            for (self.lines.items[self.head..]) |row| nlist.appendAssumeCapacity(row);
            self.lines.deinit(gpa);
            self.lines = nlist;
            self.cur_row -|= self.head;
            self.saved_row -|= self.head;
            self.head = 0;
        }
    }

    fn trimScrollback(self: *Screen, gpa: std.mem.Allocator) void {
        const max_count = self.vh + self.scrollback_limit;
        while (self.count() > max_count) self.evictOldest(gpa);
        if (self.view_offset > self.scrollbackLen()) self.view_offset = self.scrollbackLen();
    }

    fn clearRowRange(row: *Row, start: usize, end: usize) void {
        const e = @min(end, row.cells.len);
        if (start >= e) return;
        for (row.cells[start..e]) |*c| c.* = .{};
    }
};

const ParserState = enum { ground, esc, csi, osc, osc_esc, dcs, dcs_esc, charset };

pub const Style = struct {
    fg: u32 = 0,
    bg: u32 = 0,
    attrs: u16 = 0,
};

pub const Match = struct {
    abs_row: u64,
    start_col: usize,
    end_col: usize,
};

pub const Terminal = struct {
    gpa: std.mem.Allocator,
    primary: Screen = .{},
    alt: Screen = .{},
    using_alt: bool = false,
    modes: Modes = .{},
    style: Style = .{},
    cursor_shape: CursorShape = .block,
    title_buf: [256]u8 = @splat(0),
    title_len: usize = 0,
    cwd_buf: [1024]u8 = @splat(0),
    cwd_len: usize = 0,
    state: ParserState = .ground,
    csi_buf: [160]u8 = @splat(0),
    csi_len: usize = 0,
    osc_buf: std.ArrayList(u8) = .empty,
    replies: std.ArrayList(u8) = .empty,
    utf8_cp: u32 = 0,
    utf8_need: u8 = 0,
    utf8_have: u8 = 0,
    wrap_pending: bool = false,
    current_link: u32 = 0,
    next_link_id: u32 = 1,
    links: std.AutoHashMap(u32, []u8),
    pixel_w: u32 = 0,
    pixel_h: u32 = 0,

    pub fn init(gpa: std.mem.Allocator, vh: usize, vw: usize, scrollback: usize) !Terminal {
        var t: Terminal = .{
            .gpa = gpa,
            .primary = .{ .vh = vh, .vw = vw, .scrollback_limit = scrollback },
            .alt = .{ .vh = vh, .vw = vw, .scrollback_limit = 0 },
            .links = std.AutoHashMap(u32, []u8).init(gpa),
        };
        try t.primary.lines.ensureTotalCapacity(gpa, vh);
        for (0..vh) |_| try t.primary.appendBlank(gpa);
        t.primary.cur_row = 0;
        t.primary.cur_col = 0;
        t.primary.scroll_bottom = vh - 1;
        t.primary.saved_row = 0;
        try t.alt.lines.ensureTotalCapacity(gpa, vh);
        for (0..vh) |_| try t.alt.appendBlank(gpa);
        t.alt.cur_row = 0;
        t.alt.cur_col = 0;
        t.alt.scroll_bottom = vh - 1;
        t.alt.saved_row = 0;
        return t;
    }

    pub fn deinit(self: *Terminal) void {
        for (self.primary.lines.items[self.primary.head..]) |row| self.gpa.free(row.cells);
        for (self.alt.lines.items[self.alt.head..]) |row| self.gpa.free(row.cells);
        self.primary.lines.deinit(self.gpa);
        self.alt.lines.deinit(self.gpa);
        var it = self.links.valueIterator();
        while (it.next()) |v| self.gpa.free(v.*);
        self.links.deinit();
        self.osc_buf.deinit(self.gpa);
        self.replies.deinit(self.gpa);
    }

    pub fn rows(self: *const Terminal) usize {
        return self.primary.vh;
    }
    pub fn cols(self: *const Terminal) usize {
        return self.primary.vw;
    }

    fn active(self: *Terminal) *Screen {
        return if (self.using_alt) &self.alt else &self.primary;
    }

    pub fn activeConst(self: *const Terminal) *const Screen {
        return if (self.using_alt) &self.alt else &self.primary;
    }

    pub fn scrollbackLen(self: *const Terminal) usize {
        return self.activeConst().scrollbackLen();
    }

    pub fn viewportOffset(self: *const Terminal) usize {
        return self.activeConst().view_offset;
    }

    pub fn setViewOffset(self: *Terminal, off: usize) void {
        const s = self.active();
        s.view_offset = @min(off, s.scrollbackLen());
    }

    pub fn scrollDelta(self: *Terminal, delta: i64) void {
        const s = self.active();
        const cur: i64 = @intCast(s.view_offset);
        const max: i64 = @intCast(s.scrollbackLen());
        s.view_offset = @intCast(std.math.clamp(cur + delta, 0, max));
    }

    pub fn scrollToBottom(self: *Terminal) void {
        self.active().view_offset = 0;
    }

    pub fn setScrollbackLimit(self: *Terminal, limit_in: usize) void {
        const limit = std.math.clamp(limit_in, 100, 20000);
        self.primary.scrollback_limit = limit;
        self.primary.trimScrollback(self.gpa);
        self.alt.scrollback_limit = 0;
    }

    pub fn scrollToAbsRow(self: *Terminal, abs_row: u64) void {
        const s = self.active();
        const max_off = s.scrollbackLen();
        if (abs_row < s.evicted) {
            s.view_offset = max_off;
            return;
        }
        const storage = abs_row - s.evicted + s.head;
        const view_top = s.viewTopStorage();
        if (storage >= view_top and storage < view_top + s.vh) return;
        if (s.count() < s.vh) return;
        const offset_i: i64 = @as(i64, @intCast(s.count() - s.vh)) - (@as(i64, @intCast(storage)) - @as(i64, @intCast(s.head)));
        s.view_offset = @intCast(std.math.clamp(offset_i, 0, @as(i64, @intCast(max_off))));
    }

    pub fn viewStorageIndex(self: *const Terminal, view_row: usize) ?usize {
        const s = self.activeConst();
        const n = s.count();
        if (view_row >= s.vh or n < s.vh) return null;
        const top_logical = n - s.vh - s.view_offset;
        return s.head + top_logical + view_row;
    }

    pub fn absTop(self: *const Terminal) u64 {
        const s = self.activeConst();
        const n = s.count();
        const top_logical = if (n >= s.vh) n - s.vh - s.view_offset else 0;
        return s.evicted + @as(u64, @intCast(top_logical));
    }

    pub fn cellAtView(self: *const Terminal, view_row: usize, col: usize) Cell {
        const idx = self.viewStorageIndex(view_row) orelse return .{};
        const s = self.activeConst();
        if (col >= s.vw) return .{};
        return s.lines.items[idx].cells[col];
    }

    pub fn cellAtAbs(self: *const Terminal, abs_row: u64, col: usize) ?Cell {
        const s = self.activeConst();
        if (abs_row < s.evicted) return null;
        const storage = abs_row - s.evicted + s.head;
        if (storage >= s.lines.items.len) return null;
        if (col >= s.vw) return null;
        return s.lines.items[storage].cells[col];
    }

    pub fn cursorView(self: *const Terminal) struct { row: usize, col: usize, visible: bool, shape: CursorShape } {
        const s = self.activeConst();
        const top = s.viewTopStorage();
        const in_view = s.cur_row >= top and s.cur_row < top + s.vh;
        const row = if (in_view) s.cur_row - top else s.vh;
        return .{
            .row = row,
            .col = s.cur_col,
            .visible = self.modes.cursor_visible and s.view_offset == 0 and in_view,
            .shape = self.cursor_shape,
        };
    }

    pub fn title(self: *const Terminal) []const u8 {
        return self.title_buf[0..self.title_len];
    }

    pub fn cwd(self: *const Terminal) []const u8 {
        return self.cwd_buf[0..self.cwd_len];
    }

    pub fn takeReplies(self: *Terminal) []u8 {
        const out = self.replies.toOwnedSlice(self.gpa) catch return @constCast(&[_]u8{});
        return out;
    }

    fn reply(self: *Terminal, bytes: []const u8) !void {
        try self.replies.appendSlice(self.gpa, bytes);
    }

    fn replyFmt(self: *Terminal, comptime fmt: []const u8, args: anytype) !void {
        var buf: [128]u8 = undefined;
        const s = std.fmt.bufPrint(&buf, fmt, args) catch return;
        try self.reply(s);
    }

    // ---- parser ---------------------------------------------------------

    pub fn feed(self: *Terminal, bytes: []const u8) !void {
        for (bytes) |b| try self.feedByte(b);
    }

    fn feedByte(self: *Terminal, b: u8) !void {
        if (self.utf8_need > 0) {
            if ((b & 0xC0) == 0x80) {
                self.utf8_cp = (self.utf8_cp << 6) | @as(u32, b & 0x3F);
                self.utf8_have += 1;
                if (self.utf8_have >= self.utf8_need) {
                    const cp = self.utf8_cp;
                    self.utf8_need = 0;
                    self.utf8_have = 0;
                    if (self.state == .ground) try self.putChar(cp);
                }
                return;
            }
            self.utf8_need = 0;
            self.utf8_have = 0;
        }
        switch (self.state) {
            .ground => try self.groundByte(b),
            .esc => try self.escByte(b),
            .csi => try self.csiByte(b),
            .osc => try self.oscByte(b),
            .osc_esc => {
                if (b == '\\') {
                    try self.finishOsc();
                    self.state = .ground;
                } else {
                    if (self.osc_buf.items.len < 4096) try self.osc_buf.append(self.gpa, 0x1b);
                    try self.oscByte(b);
                }
            },
            .dcs => {
                if (b == 0x1b) self.state = .dcs_esc;
            },
            .dcs_esc => {
                if (b == '\\') self.state = .ground else self.state = .dcs;
            },
            .charset => self.state = .ground,
        }
    }

    fn groundByte(self: *Terminal, b: u8) !void {
        switch (b) {
            0x00, 0x7f => {},
            0x07 => {},
            0x08 => { // backspace
                if (self.active().cur_col > 0) self.active().cur_col -= 1;
                self.wrap_pending = false;
            },
            0x09 => { // tab
                const s = self.active();
                const next = ((s.cur_col / 8) + 1) * 8;
                s.cur_col = @min(next, s.vw - 1);
                self.wrap_pending = false;
            },
            0x0a, 0x0b, 0x0c => try self.lineFeed(),
            0x0d => {
                self.active().cur_col = 0;
                self.wrap_pending = false;
            },
            0x0e, 0x0f => {},
            0x1b => {
                self.state = .esc;
                self.csi_len = 0;
                self.osc_buf.clearRetainingCapacity();
            },
            else => {
                if (b >= 0x20 and b < 0x7f) {
                    try self.putChar(b);
                } else if (b >= 0x80) {
                    if ((b & 0xE0) == 0xC0) {
                        self.utf8_cp = b & 0x1F;
                        self.utf8_need = 1;
                        self.utf8_have = 0;
                    } else if ((b & 0xF0) == 0xE0) {
                        self.utf8_cp = b & 0x0F;
                        self.utf8_need = 2;
                        self.utf8_have = 0;
                    } else if ((b & 0xF8) == 0xF0) {
                        self.utf8_cp = b & 0x07;
                        self.utf8_need = 3;
                        self.utf8_have = 0;
                    } else try self.putChar(0xFFFD);
                }
            },
        }
    }

    fn escByte(self: *Terminal, b: u8) !void {
        switch (b) {
            '[' => {
                self.state = .csi;
                self.csi_len = 0;
            },
            ']' => {
                self.state = .osc;
                self.osc_buf.clearRetainingCapacity();
            },
            'P' => {
                self.state = .dcs;
            },
            '\\' => {
                self.state = .ground;
            },
            '7' => {
                self.saveCursor();
                self.state = .ground;
            },
            '8' => {
                self.restoreCursor();
                self.state = .ground;
            },
            'M' => {
                try self.reverseIndex();
                self.state = .ground;
            },
            'D' => {
                try self.lineFeed();
                self.state = .ground;
            },
            'E' => {
                self.active().cur_col = 0;
                try self.lineFeed();
                self.state = .ground;
            },
            'c' => {
                try self.reset();
                self.state = .ground;
            },
            '(', ')', '*', '+' => {
                self.state = .charset;
            },
            '#', '%' => {
                self.state = .charset;
            },
            else => {
                self.state = .ground;
            },
        }
    }

    fn csiByte(self: *Terminal, b: u8) !void {
        if (b == 0x1b) {
            self.state = .esc;
            return;
        }
        if (b == 0x18 or b == 0x1a) {
            self.state = .ground;
            return;
        }
        if (b >= 0x40 and b <= 0x7e) {
            try self.handleCsi(self.csi_buf[0..self.csi_len], b);
            self.state = .ground;
            return;
        }
        if (self.csi_len < self.csi_buf.len) {
            self.csi_buf[self.csi_len] = b;
            self.csi_len += 1;
        }
    }

    fn oscByte(self: *Terminal, b: u8) !void {
        if (b == 0x07) {
            try self.finishOsc();
            self.state = .ground;
            return;
        }
        if (b == 0x1b) {
            self.state = .osc_esc;
            return;
        }
        if (b == 0x18 or b == 0x1a) {
            self.state = .ground;
            return;
        }
        if (self.osc_buf.items.len < 4096) try self.osc_buf.append(self.gpa, b);
    }

    fn finishOsc(self: *Terminal) !void {
        try self.handleOsc(self.osc_buf.items);
    }

    fn handleOsc(self: *Terminal, data: []const u8) !void {
        const semi = std.mem.indexOfScalar(u8, data, ';') orelse return;
        const code = std.mem.trim(u8, data[0..semi], " \t");
        const body = data[semi + 1 ..];
        if (std.mem.eql(u8, code, "0") or std.mem.eql(u8, code, "2")) {
            const n = @min(body.len, self.title_buf.len);
            @memcpy(self.title_buf[0..n], body[0..n]);
            self.title_len = n;
        } else if (std.mem.eql(u8, code, "7")) {
            const n = @min(body.len, self.cwd_buf.len);
            @memcpy(self.cwd_buf[0..n], body[0..n]);
            self.cwd_len = n;
        } else if (std.mem.eql(u8, code, "8")) {
            const uri_sep = std.mem.indexOfScalar(u8, body, ';') orelse return;
            const uri = body[uri_sep + 1 ..];
            if (uri.len == 0) {
                self.current_link = 0;
            } else {
                const id = self.next_link_id;
                self.next_link_id +%= 1;
                if (id == 0) self.next_link_id = 1;
                const dup = try self.gpa.dupe(u8, uri);
                try self.links.put(id, dup);
                self.current_link = id;
            }
        } else if (std.mem.eql(u8, code, "10") or std.mem.eql(u8, code, "11") or std.mem.eql(u8, code, "12")) {
            if (std.mem.eql(u8, std.mem.trim(u8, body, " "), "?")) {
                const t = theme.crimsonTheme();
                const c = if (std.mem.eql(u8, code, "10")) t.fg else if (std.mem.eql(u8, code, "11")) t.bg else t.cursor;
                try self.replyFmt("\x1b]{s};rgb:{x:0>4}/{x:0>4}/{x:0>4}\x1b\\", .{
                    code,
                    @as(u16, c.r) * 257,
                    @as(u16, c.g) * 257,
                    @as(u16, c.b) * 257,
                });
            }
        }
    }

    fn parseParams(raw: []const u8, out: *[32]i64) usize {
        var n: usize = 0;
        if (raw.len == 0) return 0;
        var i: usize = 0;
        while (i <= raw.len and n < out.len) {
            var val: i64 = 0;
            var any = false;
            while (i < raw.len and raw[i] >= '0' and raw[i] <= '9') : (i += 1) {
                val = val * 10 + @as(i64, raw[i] - '0');
                any = true;
            }
            if (any) out[n] = val else out[n] = 0;
            n += 1;
            if (i < raw.len and (raw[i] == ';' or raw[i] == ':')) {
                i += 1;
                if (i == raw.len) {
                    out[n] = 0;
                    n += 1;
                    break;
                }
            } else break;
        }
        return n;
    }

    fn pget(params: []const i64, idx: usize, default: i64) i64 {
        if (idx >= params.len) return default;
        const v = params[idx];
        return if (v == 0) default else v;
    }
    fn pval(params: []const i64, idx: usize) i64 {
        if (idx >= params.len) return 0;
        return params[idx];
    }

    fn setCursorView(self: *Terminal, row: usize, col: usize) void {
        const s = self.active();
        const top = s.viewTopStorage();
        s.cur_row = top + @min(row, s.vh - 1);
        s.cur_col = @min(col, s.vw - 1);
        self.wrap_pending = false;
    }

    fn cursorViewRow(self: *const Terminal) usize {
        const s = self.activeConst();
        const top = s.viewTopStorage();
        return if (s.cur_row >= top) s.cur_row - top else 0;
    }

    fn handleCsi(self: *Terminal, raw: []const u8, final: u8) !void {
        var body = raw;
        var priv: u8 = 0;
        if (body.len > 0 and (body[0] == '?' or body[0] == '>' or body[0] == '<' or body[0] == '=')) {
            priv = body[0];
            body = body[1..];
        }
        var inter: u8 = 0;
        if (body.len > 0 and body[body.len - 1] == ' ') {
            inter = ' ';
            body = body[0 .. body.len - 1];
        }
        var params: [32]i64 = @splat(0);
        const n = parseParams(body, &params);
        const p = params[0..n];
        if (final == 'm' and priv == 0) {
            try self.handleSgrRaw(body);
            return;
        }
        switch (final) {
            'A' => {
                const s = self.active();
                const v = @as(usize, @intCast(pget(p, 0, 1)));
                setCursorView(self, cursorViewRow(self) -| v, s.cur_col);
            },
            'B' => {
                const s = self.active();
                const v = @as(usize, @intCast(pget(p, 0, 1)));
                setCursorView(self, cursorViewRow(self) + v, s.cur_col);
            },
            'C' => {
                const s = self.active();
                const v = @as(usize, @intCast(pget(p, 0, 1)));
                setCursorView(self, cursorViewRow(self), s.cur_col + v);
            },
            'D' => {
                const s = self.active();
                const v = @as(usize, @intCast(pget(p, 0, 1)));
                setCursorView(self, cursorViewRow(self), s.cur_col -| v);
            },
            'E' => {
                const v = @as(usize, @intCast(pget(p, 0, 1)));
                setCursorView(self, cursorViewRow(self) + v, 0);
            },
            'F' => {
                const v = @as(usize, @intCast(pget(p, 0, 1)));
                setCursorView(self, cursorViewRow(self) -| v, 0);
            },
            'G', '`' => {
                setCursorView(self, cursorViewRow(self), @as(usize, @intCast(pget(p, 0, 1) - 1)));
            },
            'd' => {
                const s = self.active();
                setCursorView(self, @as(usize, @intCast(pget(p, 0, 1) - 1)), s.cur_col);
            },
            'H', 'f' => {
                const row: usize = @intCast(pget(p, 0, 1) - 1);
                const col: usize = @intCast(if (p.len > 1 and p[1] > 0) p[1] - 1 else 0);
                setCursorView(self, row, col);
            },
            'J' => try self.eraseDisplay(@intCast(pval(p, 0))),
            'K' => try self.eraseLine(@intCast(pval(p, 0))),
            'L' => try self.insertLines(@intCast(pget(p, 0, 1))),
            'M' => try self.deleteLines(@intCast(pget(p, 0, 1))),
            '@' => try self.insertChars(@intCast(pget(p, 0, 1))),
            'P' => try self.deleteChars(@intCast(pget(p, 0, 1))),
            'X' => try self.eraseChars(@intCast(pget(p, 0, 1))),
            'S' => try self.scrollUpRegion(@intCast(pget(p, 0, 1))),
            'T' => try self.scrollDownRegion(@intCast(pget(p, 0, 1))),
            'r' => {
                const s = self.active();
                const top: usize = @intCast(@max(1, pget(p, 0, 1)) - 1);
                const bot: usize = @intCast(if (p.len > 1 and p[1] > 0) p[1] - 1 else @as(i64, @intCast(s.vh - 1)));
                if (top < bot and bot < s.vh) {
                    s.scroll_top = top;
                    s.scroll_bottom = bot;
                } else {
                    s.scroll_top = 0;
                    s.scroll_bottom = s.vh - 1;
                }
                setCursorView(self, 0, 0);
            },
            's' => self.saveCursor(),
            'u' => self.restoreCursor(),
            'h', 'l' => {
                const on = final == 'h';
                if (priv == '?') {
                    for (p) |v| {
                        switch (v) {
                            1 => self.modes.app_cursor = on,
                            7 => self.modes.auto_wrap = on,
                            25 => self.modes.cursor_visible = on,
                            1004 => self.modes.focus_events = on,
                            2004 => self.modes.bracketed_paste = on,
                            1000 => self.modes.mouse_tracking = if (on) 1 else 0,
                            1002 => self.modes.mouse_tracking = if (on) 2 else 0,
                            1003 => self.modes.mouse_tracking = if (on) 3 else 0,
                            1006 => self.modes.mouse_sgr = on,
                            47, 1047, 1049 => {
                                if (on != self.modes.alt_screen) {
                                    if (on) self.enterAlt(v == 1049) else self.leaveAlt();
                                }
                            },
                            else => {},
                        }
                    }
                } else {
                    for (p) |v| {
                        switch (v) {
                            4 => self.modes.insert_mode = on,
                            20 => {},
                            else => {},
                        }
                    }
                }
            },
            'm' => {},
            'q' => {
                if (inter == ' ') {
                    const v: i64 = pval(p, 0);
                    self.cursor_shape = switch (v) {
                        3, 4 => .underline,
                        5, 6 => .bar,
                        else => .block,
                    };
                }
            },
            'c' => {
                if (priv == '>') try self.reply("\x1b[>0;0;0c") else try self.reply("\x1b[?62;22c");
            },
            'n' => {
                const v = pval(p, 0);
                if (v == 5) try self.reply("\x1b[0n") else if (v == 6) {
                    const s = self.active();
                    const top = s.viewTopStorage();
                    const row = if (s.cur_row >= top) s.cur_row - top else 0;
                    try self.replyFmt("\x1b[{d};{d}R", .{ row + 1, s.cur_col + 1 });
                }
            },
            't' => {
                const v = pval(p, 0);
                if (v == 18) try self.replyFmt("\x1b[8;{d};{d}t", .{ self.rows(), self.cols() }) else if (v == 14) {
                    const h = if (self.pixel_h > 0) self.pixel_h else @as(u32, @intCast(self.rows() * 23));
                    const w = if (self.pixel_w > 0) self.pixel_w else @as(u32, @intCast(self.cols() * 10));
                    try self.replyFmt("\x1b[4;{d};{d}t", .{ h, w });
                } else if (v == 21) {
                    try self.reply("\x1b]l");
                    try self.reply(self.title());
                    try self.reply("\x1b\\");
                }
            },
            'p' => {
                if (priv == '>' and inter == 0) {
                    // XTVERSION query
                    try self.reply("\x1bP>|Crimson 0.3.0\x1b\\");
                }
            },
            'b' => {
                if (self.active().cur_col > 0) {
                    const s = self.active();
                    const row = s.cur_row;
                    const col = s.cur_col - 1;
                    const cp = s.lineAt(row).cells[col].cp;
                    const times = @min(@as(usize, @intCast(pval(p, 0))), 16);
                    for (0..times) |_| try self.putChar(cp);
                }
            },
            'I' => {
                const s = self.active();
                const times = @min(@as(usize, @intCast(pget(p, 0, 1))), 16);
                for (0..times) |_| s.cur_col = @min(((s.cur_col / 8) + 1) * 8, s.vw - 1);
            },
            'Z' => {
                const s = self.active();
                const times = @min(@as(usize, @intCast(pget(p, 0, 1))), 16);
                for (0..times) |_| s.cur_col = if (s.cur_col == 0) 0 else @min(((s.cur_col - 1) / 8) * 8, s.vw - 1);
            },
            'g' => {},
            else => {},
        }
    }

    fn handleSgrRaw(self: *Terminal, body: []const u8) !void {
        // Split on ';' preserving colon groups by flattening them.
        var params: [64]i64 = @splat(0);
        var n: usize = 0;
        var it = std.mem.splitScalar(u8, body, ';');
        while (it.next()) |group| {
            if (group.len == 0) {
                if (n < params.len) {
                    params[n] = 0;
                    n += 1;
                }
                continue;
            }
            var git = std.mem.splitScalar(u8, group, ':');
            while (git.next()) |tok| {
                if (n >= params.len) break;
                params[n] = std.fmt.parseInt(i64, tok, 10) catch 0;
                n += 1;
            }
        }
        if (n == 0) {
            self.style = .{};
            return;
        }
        var i: usize = 0;
        while (i < n) : (i += 1) {
            const v = params[i];
            switch (v) {
                0 => self.style = .{},
                1 => self.style.attrs |= Attr.bold,
                2 => self.style.attrs |= Attr.dim,
                3 => self.style.attrs |= Attr.italic,
                4 => {
                    if (i + 1 < n and (params[i + 1] == 0 or params[i + 1] == 1 or params[i + 1] == 2 or params[i + 1] == 3 or params[i + 1] == 4 or params[i + 1] == 5)) {
                        i += 1;
                        self.style.attrs &= ~(Attr.underline_single | Attr.underline_double);
                        switch (params[i]) {
                            1 => self.style.attrs |= Attr.underline_single,
                            2 => self.style.attrs |= Attr.underline_double,
                            3, 4, 5 => self.style.attrs |= Attr.underline_single,
                            else => {},
                        }
                    } else {
                        self.style.attrs |= Attr.underline_single;
                    }
                },
                7 => self.style.attrs |= Attr.reverse,
                8 => self.style.attrs |= Attr.hidden,
                9 => self.style.attrs |= Attr.strike,
                21 => self.style.attrs |= Attr.underline_double,
                22 => self.style.attrs &= ~(Attr.bold | Attr.dim),
                23 => self.style.attrs &= ~Attr.italic,
                24 => self.style.attrs &= ~(Attr.underline_single | Attr.underline_double),
                27 => self.style.attrs &= ~Attr.reverse,
                28 => self.style.attrs &= ~Attr.hidden,
                29 => self.style.attrs &= ~Attr.strike,
                30...37 => self.style.fg = colorIndexed(@intCast(v - 30)),
                38 => {
                    if (i + 1 < n) {
                        if (params[i + 1] == 5 and i + 2 < n) {
                            self.style.fg = colorIndexed(@intCast(@max(0, @min(255, params[i + 2]))));
                            i += 2;
                        } else if (params[i + 1] == 2 and i + 4 < n) {
                            // support 38:2::r:g:b (empty colorspace slot) or 38;2;r;g;b
                            var r: i64 = 0;
                            var g: i64 = 0;
                            var b: i64 = 0;
                            if (i + 5 < n and params[i + 3] != 0 and params[i + 4] != 0) {
                                r = params[i + 3];
                                g = params[i + 4];
                                b = params[i + 5];
                                i += 5;
                            } else {
                                r = params[i + 2];
                                g = params[i + 3];
                                b = params[i + 4];
                                i += 4;
                            }
                            self.style.fg = colorRgb(@intCast(@max(0, @min(255, r))), @intCast(@max(0, @min(255, g))), @intCast(@max(0, @min(255, b))));
                        }
                    }
                },
                39 => self.style.fg = 0,
                40...47 => self.style.bg = colorIndexed(@intCast(v - 40)),
                48 => {
                    if (i + 1 < n) {
                        if (params[i + 1] == 5 and i + 2 < n) {
                            self.style.bg = colorIndexed(@intCast(@max(0, @min(255, params[i + 2]))));
                            i += 2;
                        } else if (params[i + 1] == 2 and i + 4 < n) {
                            var r: i64 = 0;
                            var g: i64 = 0;
                            var b: i64 = 0;
                            if (i + 5 < n and params[i + 3] != 0 and params[i + 4] != 0) {
                                r = params[i + 3];
                                g = params[i + 4];
                                b = params[i + 5];
                                i += 5;
                            } else {
                                r = params[i + 2];
                                g = params[i + 3];
                                b = params[i + 4];
                                i += 4;
                            }
                            self.style.bg = colorRgb(@intCast(@max(0, @min(255, r))), @intCast(@max(0, @min(255, g))), @intCast(@max(0, @min(255, b))));
                        }
                    }
                },
                49 => self.style.bg = 0,
                53 => self.style.attrs |= Attr.overline,
                55 => self.style.attrs &= ~Attr.overline,
                90...97 => self.style.fg = colorIndexed(@intCast(v - 90 + 8)),
                100...107 => self.style.bg = colorIndexed(@intCast(v - 100 + 8)),
                else => {},
            }
        }
    }

    // ---- screen ops -----------------------------------------------------

    fn saveCursor(self: *Terminal) void {
        const s = self.active();
        s.saved_row = s.cur_row;
        s.saved_col = s.cur_col;
    }

    fn restoreCursor(self: *Terminal) void {
        const s = self.active();
        const top = s.viewTopStorage();
        s.cur_row = std.math.clamp(s.saved_row, top, top + s.vh - 1);
        s.cur_col = @min(s.saved_col, s.vw - 1);
        self.wrap_pending = false;
    }

    fn enterAlt(self: *Terminal, save: bool) void {
        if (save) self.saveCursor();
        self.modes.alt_screen = true;
        self.using_alt = true;
        self.alt.view_offset = 0;
        // Clear alt screen.
        for (self.alt.lines.items[self.alt.head..]) |*row| {
            for (row.cells) |*c| c.* = .{};
            row.wrapped = false;
        }
        self.alt.cur_row = self.alt.viewTopStorage();
        self.alt.cur_col = 0;
        self.wrap_pending = false;
    }

    fn leaveAlt(self: *Terminal) void {
        self.modes.alt_screen = false;
        self.using_alt = false;
        self.wrap_pending = false;
        self.restoreCursor();
    }

    fn putChar(self: *Terminal, cp_in: u32) !void {
        const w = charWidth(cp_in);
        if (w == 0) return;
        const s = self.active();
        if (self.wrap_pending) {
            if (self.modes.auto_wrap) {
                s.cur_col = 0;
                try self.lineFeed();
            }
            self.wrap_pending = false;
        }
        if (w == 2 and s.cur_col + 1 >= s.vw) {
            if (self.modes.auto_wrap) {
                s.cur_col = 0;
                try self.lineFeed();
            } else {
                s.cur_col = s.vw - 2;
            }
        }
        const row = s.lineAt(s.cur_row);
        if (self.modes.insert_mode) {
            var k = s.vw - 1;
            while (k > s.cur_col + w - 1) : (k -= 1) row.cells[k] = row.cells[k - w];
        }
        // clear wide neighbor if overwriting part of a wide char
        if (row.cells[s.cur_col].flags & CELL_WIDE_TAIL != 0 and s.cur_col > 0) {
            row.cells[s.cur_col - 1] = .{};
        }
        if (row.cells[s.cur_col].flags & CELL_WIDE != 0 and s.cur_col + 1 < s.vw) {
            row.cells[s.cur_col + 1] = .{};
        }
        var c: Cell = .{
            .cp = cp_in,
            .fg = self.style.fg,
            .bg = self.style.bg,
            .attrs = self.style.attrs,
            .link = self.current_link,
        };
        if (w == 2) {
            c.flags = CELL_WIDE;
            row.cells[s.cur_col] = c;
            if (s.cur_col + 1 < s.vw) {
                row.cells[s.cur_col + 1] = .{ .cp = 0, .flags = CELL_WIDE_TAIL, .fg = c.fg, .bg = c.bg, .attrs = c.attrs, .link = c.link };
            }
        } else {
            row.cells[s.cur_col] = c;
        }
        s.last_cp = cp_in;
        if (s.cur_col + w >= s.vw) {
            s.cur_col = s.vw - 1;
            self.wrap_pending = self.modes.auto_wrap;
        } else {
            s.cur_col += w;
        }
    }

    fn lineFeed(self: *Terminal) !void {
        const s = self.active();
        const top = s.viewTopStorage();
        const region_top = top + s.scroll_top;
        const region_bot = top + s.scroll_bottom;
        if (s.cur_row == region_bot) {
            try self.scrollUpRegion(1);
        } else if (s.cur_row + 1 < s.lines.items.len) {
            s.cur_row += 1;
        } else {
            try s.appendBlank(self.gpa);
            s.cur_row += 1;
        }
        self.wrap_pending = false;
        _ = region_top;
    }

    fn reverseIndex(self: *Terminal) !void {
        const s = self.active();
        const top = s.viewTopStorage();
        const region_top = top + s.scroll_top;
        if (s.cur_row == region_top) {
            try self.scrollDownRegion(1);
        } else if (s.cur_row > 0) {
            s.cur_row -= 1;
        }
        self.wrap_pending = false;
    }

    fn scrollUpFull(self: *Terminal, n: usize) !void {
        const s = self.active();
        for (0..n) |_| {
            const top = s.viewTopStorage();
            _ = top;
            // Shift viewport rows up by copying content, then blank bottom.
            const first = s.viewTopStorage();
            for (first..first + s.vh - 1) |ri| {
                const dst = s.lineAt(ri);
                const src = s.lineAt(ri + 1);
                @memcpy(dst.cells, src.cells);
                dst.wrapped = src.wrapped;
            }
            const last = s.lineAt(first + s.vh - 1);
            for (last.cells) |*c| c.* = .{};
            last.wrapped = false;
        }
    }

    fn scrollUpRegion(self: *Terminal, n_in: usize) !void {
        const s = self.active();
        const top = s.viewTopStorage();
        const rt = top + s.scroll_top;
        const rb = top + s.scroll_bottom;
        const full = s.scroll_top == 0 and s.scroll_bottom == s.vh - 1;
        if (full) {
            if (s.view_offset > 0) s.view_offset +|= 1;
            // If there is older scrollback, moving full region up promotes the top row to scrollback
            // and keeps the active viewport at the bottom. Model it by appending a fresh row and
            // evicting the oldest row when the cap is reached.
            const n = @min(n_in, s.vh);
            for (0..n) |_| {
                try s.appendBlank(self.gpa);
            }
            // The old top rows are now above the bottom viewport; trim to capacity.
            s.trimScrollback(self.gpa);
            // Cursor logically remains on the bottom row of the scroll region.
            const new_top = s.viewTopStorage();
            s.cur_row = new_top + s.scroll_bottom;
        } else {
            const n = @min(n_in, rb - rt + 1);
            var k: usize = 0;
            while (k < rb - rt + 1 - n) : (k += 1) {
                const dst = s.lineAt(rt + k);
                const src = s.lineAt(rt + k + n);
                @memcpy(dst.cells, src.cells);
                dst.wrapped = src.wrapped;
            }
            k = 0;
            while (k < n) : (k += 1) {
                const row = s.lineAt(rb - n + 1 + k);
                for (row.cells) |*c| c.* = .{};
                row.wrapped = false;
            }
        }
    }

    fn scrollDownRegion(self: *Terminal, n_in: usize) !void {
        const s = self.active();
        const top = s.viewTopStorage();
        const rt = top + s.scroll_top;
        const rb = top + s.scroll_bottom;
        const n = @min(n_in, rb - rt + 1);
        var k: usize = rb - rt + 1;
        while (k > n) {
            k -= 1;
            const dst = s.lineAt(rt + k);
            const src = s.lineAt(rt + k - n);
            @memcpy(dst.cells, src.cells);
            dst.wrapped = src.wrapped;
        }
        for (0..n) |j| {
            const row = s.lineAt(rt + j);
            for (row.cells) |*c| c.* = .{};
            row.wrapped = false;
        }
    }

    fn eraseDisplay(self: *Terminal, mode: u32) !void {
        const s = self.active();
        const top = s.viewTopStorage();
        if (mode == 3) {
            // Clear scrollback and viewport.
            while (s.count() > s.vh) s.evictOldest(self.gpa);
            for (s.lines.items[s.head..]) |*row| {
                for (row.cells) |*c| c.* = .{};
                row.wrapped = false;
            }
            s.view_offset = 0;
            return;
        }
        if (mode == 2) {
            for (top..top + s.vh) |ri| {
                const row = s.lineAt(ri);
                for (row.cells) |*c| c.* = .{};
                row.wrapped = false;
            }
            return;
        }
        if (mode == 0) {
            const row = s.lineAt(s.cur_row);
            Screen.clearRowRange(row, s.cur_col, s.vw);
            var ri = s.cur_row + 1;
            while (ri < top + s.vh) : (ri += 1) {
                const rr = s.lineAt(ri);
                for (rr.cells) |*c| c.* = .{};
                rr.wrapped = false;
            }
        } else if (mode == 1) {
            var ri = top;
            while (ri < s.cur_row) : (ri += 1) {
                const rr = s.lineAt(ri);
                for (rr.cells) |*c| c.* = .{};
                rr.wrapped = false;
            }
            Screen.clearRowRange(s.lineAt(s.cur_row), 0, s.cur_col + 1);
        }
    }

    fn eraseLine(self: *Terminal, mode: u32) !void {
        const s = self.active();
        const row = s.lineAt(s.cur_row);
        if (mode == 0) Screen.clearRowRange(row, s.cur_col, s.vw) else if (mode == 1) Screen.clearRowRange(row, 0, s.cur_col + 1) else if (mode == 2) Screen.clearRowRange(row, 0, s.vw);
    }

    fn insertLines(self: *Terminal, n_in: usize) !void {
        const s = self.active();
        const top = s.viewTopStorage();
        const rv = cursorViewRow(self);
        const rt = s.scroll_top;
        const rb = s.scroll_bottom;
        if (rv < rt or rv > rb) return;
        const n = @min(n_in, rb - rv + 1);
        var k: usize = rb;
        while (k > rv) : (k -= 1) {
            if (k - n >= rv) {
                const dst = s.lineAt(top + k);
                const src = s.lineAt(top + k - n);
                @memcpy(dst.cells, src.cells);
                dst.wrapped = src.wrapped;
            } else {
                const dst = s.lineAt(top + k);
                for (dst.cells) |*c| c.* = .{};
                dst.wrapped = false;
            }
        }
        for (0..n) |j| {
            const row = s.lineAt(top + rv + j);
            for (row.cells) |*c| c.* = .{};
            row.wrapped = false;
        }
    }

    fn deleteLines(self: *Terminal, n_in: usize) !void {
        const s = self.active();
        const top = s.viewTopStorage();
        const rv = cursorViewRow(self);
        const rt = s.scroll_top;
        const rb = s.scroll_bottom;
        if (rv < rt or rv > rb) return;
        const n = @min(n_in, rb - rv + 1);
        var k: usize = rv;
        while (k <= rb) : (k += 1) {
            if (k + n <= rb) {
                const dst = s.lineAt(top + k);
                const src = s.lineAt(top + k + n);
                @memcpy(dst.cells, src.cells);
                dst.wrapped = src.wrapped;
            } else {
                const dst = s.lineAt(top + k);
                for (dst.cells) |*c| c.* = .{};
                dst.wrapped = false;
            }
        }
    }

    fn insertChars(self: *Terminal, n: usize) !void {
        const s = self.active();
        const row = s.lineAt(s.cur_row);
        if (s.cur_col >= s.vw) return;
        var k = s.vw;
        while (k > s.cur_col) {
            k -= 1;
            if (k >= s.cur_col + n) row.cells[k] = row.cells[k - n] else row.cells[k] = .{};
        }
    }

    fn deleteChars(self: *Terminal, n: usize) !void {
        const s = self.active();
        const row = s.lineAt(s.cur_row);
        if (s.cur_col >= s.vw) return;
        var k = s.cur_col;
        while (k < s.vw) : (k += 1) {
            row.cells[k] = if (k + n < s.vw) row.cells[k + n] else .{};
        }
    }

    fn eraseChars(self: *Terminal, n: usize) !void {
        const s = self.active();
        Screen.clearRowRange(s.lineAt(s.cur_row), s.cur_col, @min(s.cur_col + n, s.vw));
    }

    pub fn resize(self: *Terminal, new_rows: usize, new_cols: usize) !void {
        const nr = @max(new_rows, 1);
        const nc = @max(new_cols, 1);
        try resizeScreen(self.gpa, &self.primary, nr, nc);
        try resizeScreen(self.gpa, &self.alt, nr, nc);
        self.wrap_pending = false;
    }

    fn resizeScreen(gpa: std.mem.Allocator, s: *Screen, new_rows: usize, new_cols: usize) !void {
        // Resize cell widths first.
        if (new_cols != s.vw) {
            for (s.lines.items[s.head..]) |*row| {
                const ncells = try gpa.alloc(Cell, new_cols);
                const old_n = row.cells.len;
                const copy_n = @min(old_n, new_cols);
                @memcpy(ncells[0..copy_n], row.cells[0..copy_n]);
                for (ncells[copy_n..]) |*c| c.* = .{};
                gpa.free(row.cells);
                row.cells = ncells;
            }
            s.vw = new_cols;
            s.cur_col = @min(s.cur_col, new_cols - 1);
            s.saved_col = @min(s.saved_col, new_cols - 1);
        }
        // Adjust viewport height.
        const old_vh = s.vh;
        s.vh = new_rows;
        if (s.scrollback_limit == 0) {
            // Alt screen has exactly vh rows.
            while (s.count() > new_rows) {
                const top = s.viewTopStorage();
                if (top == s.cur_row) break;
                // Drop bottom row to keep cursor; rare in alt screen.
                const last = s.lines.items.len - 1;
                gpa.free(s.lines.items[last].cells);
                _ = s.lines.pop();
                if (s.cur_row >= s.lines.items.len) s.cur_row = s.lines.items.len - 1;
            }
            while (s.count() < new_rows) try s.appendBlank(gpa);
        } else {
            while (s.count() < new_rows) try s.appendBlank(gpa);
            while (s.count() > new_rows + s.scrollback_limit) s.evictOldest(gpa);
            // Keep active viewport at bottom; cursor stays in view.
        }
        s.scroll_top = 0;
        s.scroll_bottom = s.vh - 1;
        const top = s.viewTopStorage();
        s.cur_row = std.math.clamp(s.cur_row, top, top + s.vh - 1);
        s.saved_row = std.math.clamp(s.saved_row, top, top + s.vh - 1);
        if (s.view_offset > s.scrollbackLen()) s.view_offset = s.scrollbackLen();
        _ = old_vh;
        try s.compact(gpa);
    }

    pub fn reset(self: *Terminal) !void {
        // Clear everything back to a blank default state.
        const gpa = self.gpa;
        while (self.primary.count() > self.primary.vh) self.primary.evictOldest(gpa);
        for (self.primary.lines.items[self.primary.head..]) |*row| {
            for (row.cells) |*c| c.* = .{};
            row.wrapped = false;
        }
        self.primary.cur_row = self.primary.viewTopStorage();
        self.primary.cur_col = 0;
        self.primary.scroll_top = 0;
        self.primary.scroll_bottom = self.primary.vh - 1;
        self.primary.view_offset = 0;
        self.style = .{};
        self.modes = .{};
        self.using_alt = false;
        self.wrap_pending = false;
        self.title_len = 0;
        self.cwd_len = 0;
        self.cursor_shape = .block;
    }

    pub fn rowTextAlloc(self: *const Terminal, gpa: std.mem.Allocator, abs_row: u64) ![]u8 {
        const s = self.activeConst();
        if (abs_row < s.evicted) return gpa.dupe(u8, "");
        const storage = abs_row - s.evicted + s.head;
        if (storage >= s.lines.items.len) return gpa.dupe(u8, "");
        var out: std.ArrayList(u8) = .empty;
        errdefer out.deinit(gpa);
        const row = s.lines.items[storage];
        var col: usize = 0;
        while (col < s.vw) : (col += 1) {
            const c = row.cells[col];
            if (c.flags & CELL_WIDE_TAIL != 0) continue;
            const cp = if (c.cp == 0) 32 else c.cp;
            var buf: [4]u8 = undefined;
            const n = std.unicode.utf8Encode(@intCast(cp), &buf) catch 0;
            if (n > 0) try out.appendSlice(gpa, buf[0..n]) else try out.append(gpa, ' ');
            if (c.flags & CELL_WIDE != 0 and col + 1 < s.vw) col += 1;
        }
        // Trim trailing spaces to match terminal copy behavior while keeping columns for URL search.
        return out.toOwnedSlice(gpa);
    }

    pub fn hyperlinkAt(self: *const Terminal, abs_row: u64, col: usize) ?[]const u8 {
        const cell = self.cellAtAbs(abs_row, col) orelse return null;
        if (cell.link == 0) return null;
        return self.links.get(cell.link);
    }

    pub fn searchAll(self: *const Terminal, gpa: std.mem.Allocator, query: []const u8, max_matches: usize) ![]Match {
        var matches: std.ArrayList(Match) = .empty;
        errdefer matches.deinit(gpa);
        if (query.len == 0) return matches.toOwnedSlice(gpa);
        const s = self.activeConst();
        var abs: u64 = s.evicted;
        var storage = s.head;
        while (storage < s.lines.items.len and matches.items.len < max_matches) : (storage += 1) {
            const row = s.lines.items[storage];
            var text: std.ArrayList(u8) = .empty;
            defer text.deinit(gpa);
            var col_map: std.ArrayList(usize) = .empty;
            defer col_map.deinit(gpa);
            var col: usize = 0;
            while (col < s.vw) : (col += 1) {
                const c = row.cells[col];
                if (c.flags & CELL_WIDE_TAIL != 0) continue;
                const cp = if (c.cp == 0) 32 else c.cp;
                var buf: [4]u8 = undefined;
                const bn = std.unicode.utf8Encode(@intCast(cp), &buf) catch 0;
                const start_len = text.items.len;
                if (bn > 0) try text.appendSlice(gpa, buf[0..bn]) else try text.append(gpa, ' ');
                for (start_len..text.items.len) |_| try col_map.append(gpa, col);
                if (c.flags & CELL_WIDE != 0 and col + 1 < s.vw) col += 1;
            }
            var pos: usize = 0;
            while (pos <= text.items.len) {
                const found = std.mem.indexOfPos(u8, text.items, pos, query) orelse break;
                const end = found + query.len;
                const sc = col_map.items[found];
                const ec = col_map.items[end - 1] + 1;
                try matches.append(gpa, .{ .abs_row = abs, .start_col = sc, .end_col = ec });
                if (matches.items.len >= max_matches) break;
                pos = found + 1;
            }
            abs += 1;
        }
        return matches.toOwnedSlice(gpa);
    }

    // ---- input encoding -------------------------------------------------

    pub fn encodePaste(self: *const Terminal, text: []const u8) ![]u8 {
        var out: std.ArrayList(u8) = .empty;
        errdefer out.deinit(self.gpa);
        if (self.modes.bracketed_paste) try out.appendSlice(self.gpa, "\x1b[200~");
        for (text) |b| {
            if (b == '\n') try out.append(self.gpa, '\r') else try out.append(self.gpa, b);
        }
        if (self.modes.bracketed_paste) try out.appendSlice(self.gpa, "\x1b[201~");
        return out.toOwnedSlice(self.gpa);
    }

    pub fn encodeKey(self: *const Terminal, gpa: std.mem.Allocator, key: Key, ctrl: bool, alt: bool, shift: bool) ![]u8 {
        var out: std.ArrayList(u8) = .empty;
        errdefer out.deinit(gpa);
        const app = self.modes.app_cursor;
        const mod_num: u8 = 1 + (if (shift) @as(u8, 1) else 0) + (if (alt) @as(u8, 2) else 0) + (if (ctrl) @as(u8, 4) else 0);
        switch (key) {
            .char => |cp| {
                if (ctrl) {
                    var c: u8 = 0;
                    if (cp >= 'a' and cp <= 'z') c = @intCast(cp - 'a' + 1) else if (cp >= 'A' and cp <= 'Z') c = @intCast(cp - 'A' + 1) else if (cp == ' ') c = 0 else if (cp == '[' or cp == '3') c = 27 else if (cp == '\\' or cp == '4') c = 28 else if (cp == ']' or cp == '5') c = 29 else if (cp == '^' or cp == '6') c = 30 else if (cp == '_' or cp == '7') c = 31 else if (cp == '?') c = 127 else c = 0;
                    if (alt and c != 0) try out.append(gpa, 27);
                    if (c != 0) try out.append(gpa, c);
                    return out.toOwnedSlice(gpa);
                }
                if (alt) try out.append(gpa, 27);
                if (cp < 0x80) {
                    try out.append(gpa, @intCast(cp));
                } else {
                    var buf: [4]u8 = undefined;
                    const n = std.unicode.utf8Encode(@intCast(cp), &buf) catch 0;
                    if (n > 0) try out.appendSlice(gpa, buf[0..n]);
                }
            },
            .enter => {
                if (alt) try out.append(gpa, 27);
                try out.appendSlice(gpa, "\r");
            },
            .tab => {
                if (alt) try out.append(gpa, 27);
                try out.appendSlice(gpa, if (shift) "\x1b[Z" else "\t");
            },
            .backspace => {
                if (alt) try out.append(gpa, 27);
                try out.append(gpa, if (ctrl) 8 else 127);
            },
            .escape => {
                if (alt) try out.append(gpa, 27);
                try out.append(gpa, 27);
            },
            .insert => try self.csiTilde(gpa, &out, 2, mod_num),
            .delete => try self.csiTilde(gpa, &out, 3, mod_num),
            .page_up => try self.csiTilde(gpa, &out, 5, mod_num),
            .page_down => try self.csiTilde(gpa, &out, 6, mod_num),
            .up => try self.cursorKey(gpa, &out, 'A', app, mod_num),
            .down => try self.cursorKey(gpa, &out, 'B', app, mod_num),
            .right => try self.cursorKey(gpa, &out, 'C', app, mod_num),
            .left => try self.cursorKey(gpa, &out, 'D', app, mod_num),
            .home => try self.cursorKey(gpa, &out, 'H', app, mod_num),
            .end => try self.cursorKey(gpa, &out, 'F', app, mod_num),
            .f => |n| {
                if (n <= 4) {
                    const letters = "PQRS";
                    try self.cursorKey(gpa, &out, letters[n - 1], false, mod_num);
                } else {
                    const tilde: u8 = switch (n) {
                        5 => 15,
                        6 => 17,
                        7 => 18,
                        8 => 19,
                        9 => 20,
                        10 => 21,
                        11 => 23,
                        12 => 24,
                        else => 24,
                    };
                    try self.csiTilde(gpa, &out, tilde, mod_num);
                }
            },
        }
        return out.toOwnedSlice(gpa);
    }

    fn cursorKey(self: *const Terminal, gpa: std.mem.Allocator, out: *std.ArrayList(u8), ch: u8, app: bool, mod: u8) !void {
        _ = self;
        if (mod > 1) {
            var buf: [16]u8 = undefined;
            const s = std.fmt.bufPrint(&buf, "\x1b[1;{d}{c}", .{ mod, ch }) catch return;
            try out.appendSlice(gpa, s);
        } else if (app) {
            try out.appendSlice(gpa, &.{ 27, 'O', ch });
        } else {
            try out.appendSlice(gpa, &.{ 27, '[', ch });
        }
    }

    fn csiTilde(self: *const Terminal, gpa: std.mem.Allocator, out: *std.ArrayList(u8), code: u8, mod: u8) !void {
        _ = self;
        var buf: [24]u8 = undefined;
        const s = if (mod > 1)
            std.fmt.bufPrint(&buf, "\x1b[{d};{d}~", .{ code, mod }) catch return
        else
            std.fmt.bufPrint(&buf, "\x1b[{d}~", .{code}) catch return;
        try out.appendSlice(gpa, s);
    }

    pub fn encodeMouse(self: *const Terminal, gpa: std.mem.Allocator, button: u8, press: bool, col: usize, row: usize, ctrl: bool, alt: bool, shift: bool) ![]u8 {
        var out: std.ArrayList(u8) = .empty;
        errdefer out.deinit(gpa);
        if (self.modes.mouse_tracking == 0) return out.toOwnedSlice(gpa);
        var mods: u8 = 0;
        if (shift) mods |= 4;
        if (alt) mods |= 8;
        if (ctrl) mods |= 16;
        if (self.modes.mouse_sgr) {
            var buf: [32]u8 = undefined;
            const s = std.fmt.bufPrint(&buf, "\x1b[<{d};{d};{d}{c}", .{ @as(u32, button) + mods, col + 1, row + 1, if (press) @as(u8, 'M') else 'm' }) catch return out.toOwnedSlice(gpa);
            try out.appendSlice(gpa, s);
        } else {
            try out.append(gpa, 27);
            try out.append(gpa, '[');
            try out.append(gpa, 'M');
            try out.append(gpa, @intCast(@min(32 + button + mods, 255)));
            try out.append(gpa, @intCast(@min(32 + col + 1, 255)));
            try out.append(gpa, @intCast(@min(32 + row + 1, 255)));
        }
        return out.toOwnedSlice(gpa);
    }

    pub fn encodeFocus(self: *const Terminal, gpa: std.mem.Allocator, focused: bool) ![]u8 {
        if (!self.modes.focus_events) return gpa.dupe(u8, "");
        return gpa.dupe(u8, if (focused) "\x1b[I" else "\x1b[O");
    }
};

pub const Key = union(enum) {
    char: u32,
    enter,
    tab,
    backspace,
    escape,
    insert,
    delete,
    up,
    down,
    left,
    right,
    home,
    end,
    page_up,
    page_down,
    f: u8,
};

fn charWidth(cp: u32) usize {
    // Combining marks.
    if ((cp >= 0x0300 and cp <= 0x036F) or (cp >= 0x1AB0 and cp <= 0x1AFF) or
        (cp >= 0x1DC0 and cp <= 0x1DFF) or (cp >= 0x20D0 and cp <= 0x20FF) or
        (cp >= 0xFE20 and cp <= 0xFE2F) or cp == 0x200B or cp == 0xFE0F) return 0;
    // East Asian wide/fullwidth and emoji ranges (pragmatic subset).
    if ((cp >= 0x1100 and cp <= 0x115F) or (cp >= 0x2E80 and cp <= 0xA4CF and cp != 0x303F) or
        (cp >= 0xAC00 and cp <= 0xD7A3) or (cp >= 0xF900 and cp <= 0xFAFF) or
        (cp >= 0xFE10 and cp <= 0xFE19) or (cp >= 0xFE30 and cp <= 0xFE6F) or
        (cp >= 0xFF00 and cp <= 0xFF60) or (cp >= 0xFFE0 and cp <= 0xFFE6) or
        (cp >= 0x1F300 and cp <= 0x1FAFF) or (cp >= 0x20000 and cp <= 0x3FFFD)) return 2;
    return 1;
}
