const std = @import("std");
const c = @import("c");
const theme = @import("theme.zig");
const vt = @import("vt.zig");
const host_mod = @import("host.zig");
const config = @import("config.zig");
const pty = @import("pty.zig");
const session = @import("session.zig");
const util = @import("util.zig");

const Host = host_mod.Host;

pub const VERSION = theme.version;
const FONT_PX: u32 = 17;
const DEFAULT_COLS: usize = 100;
const DEFAULT_ROWS: usize = 30;
const PAD_X: u32 = 8;
const PAD_Y: u32 = 8;
const MAX_TABS: usize = 8;
const CMD_MAX: usize = 32;
const FRAME_MIN_NS: u64 = 6_000_000;
const BLINK_NS: u64 = 530_000_000;
const MAX_WAIT_MS: u64 = 1000;
const CONFIG_POLL_NS: u64 = 500_000_000;
const SEARCH_MAX: usize = 2048;
const SEARCH_QUERY_MAX: usize = 64;

pub const Args = struct {
    cmd: ?[]const u8 = null,
    dir: ?[]const u8 = null,
    screenshot: ?[]const u8 = null,
    mode: ?theme.Mode = null,
    scheme: ?theme.Scheme = null,
    demo: bool = false,
    help: bool = false,
    version: bool = false,
    error_msg: ?[]const u8 = null,
};

pub fn usage() []const u8 {
    return "usage: crimson [options]\n       crimson config [options]\n\nA GPU-accelerated, zero-GC terminal rewritten in Zig.\nWarm blush ink on near-black by default; readable Dark/Light modes and eight color schemes.\n`crimson config` (alias: `crimson-config`) opens the embedded selector inside Crimson;\n`crimson-config reload` re-reads the saved config and applies it live.\n\nOptions:\n  --cmd <command>        run a command instead of the default shell\n  --dir <path>           start in this working directory\n  --demo                 print the Crimson showcase before the shell\n  --screenshot <png>     render the showcase headlessly to a 2x PNG and exit\n  --mode <dark|light>    override the saved appearance mode\n  --scheme <name>        crimson | rosewood | ember | ocean | evergreen | amethyst | cobalt | graphite\n  -V, --version          print version and exit\n  -h, --help             print this help and exit\n\nShortcuts:\n  Ctrl+Shift+T           new tab (max 8); Ctrl+Shift+W closes the active tab\n  Ctrl+Tab / Ctrl+Shift+Tab  cycle tabs; the top tab strip is clickable\n  Ctrl+Shift+F           search scrollback; Enter/Shift+Enter navigate, Esc closes\n  Ctrl+Click             open an OSC 8 or plain http(s)/file/mailto hyperlink\n  crimson-config         open the embedded selector (confined to Crimson)\n  crimson-config reload  re-read saved config and apply it to this Crimson window\n";
}

pub fn parseArgs(args: []const []const u8) Args {
    var a: Args = .{};
    var i: usize = 0;
    while (i < args.len) : (i += 1) {
        const w = args[i];
        if (std.mem.eql(u8, w, "-h") or std.mem.eql(u8, w, "--help")) {
            a.help = true;
        } else if (std.mem.eql(u8, w, "-V") or std.mem.eql(u8, w, "--version")) {
            a.version = true;
        } else if (std.mem.eql(u8, w, "--demo")) {
            a.demo = true;
        } else if (std.mem.eql(u8, w, "--cmd")) {
            if (i + 1 < args.len) {
                i += 1;
                a.cmd = args[i];
            } else if (a.error_msg == null) a.error_msg = "--cmd needs a command";
        } else if (std.mem.eql(u8, w, "--dir")) {
            if (i + 1 < args.len) {
                i += 1;
                a.dir = args[i];
            } else if (a.error_msg == null) a.error_msg = "--dir needs a path";
        } else if (std.mem.eql(u8, w, "--screenshot")) {
            if (i + 1 < args.len) {
                i += 1;
                a.screenshot = args[i];
            } else if (a.error_msg == null) a.error_msg = "--screenshot needs a path";
        } else if (std.mem.eql(u8, w, "--mode")) {
            if (i + 1 < args.len) {
                i += 1;
                if (theme.parseMode(args[i])) |m| a.mode = m else if (a.error_msg == null) a.error_msg = "--mode must be dark or light";
            } else if (a.error_msg == null) a.error_msg = "--mode needs a value";
        } else if (std.mem.eql(u8, w, "--scheme")) {
            if (i + 1 < args.len) {
                i += 1;
                if (theme.parseScheme(args[i])) |sc| a.scheme = sc else if (a.error_msg == null) a.error_msg = "--scheme must be crimson, rosewood, ember or ocean";
            } else if (a.error_msg == null) a.error_msg = "--scheme needs a value";
        } else if (a.error_msg == null) {
            a.error_msg = w;
        }
    }
    return a;
}

pub fn effectiveConfig(gpa: std.mem.Allocator, args: Args) theme.Config {
    var cfg = config.configLoad(gpa);
    if (args.mode) |m| cfg.mode = m;
    if (args.scheme) |sc| cfg.scheme = sc;
    return cfg;
}

pub fn demoText() []const u8 {
    return "\x1b]2;Crimson — Zig terminal\x07" ++
        "\x1b[0m" ++
        "  ██████╗██████╗ ██╗███╗   ███╗███████╗ ██████╗ ███╗   ██╗\r\n" ++
        "  ██╔════╝██╔══██╗██║████╗ ████║██╔════╝██╔═══██╗████╗  ██║\r\n" ++
        "  ██║     ██████╔╝██║██╔████╔██║███████╗██║   ██║██╔██╗ ██║\r\n" ++
        "  ██║     ██╔══██╗██║██║╚██╔╝██║╚════██║██║   ██║██║╚██╗██║\r\n" ++
        "  ╚██████╗██║  ██║██║██║ ╚═╝ ██║███████║╚██████╔╝██║ ╚████║\r\n" ++
        "   ╚═════╝╚═╝  ╚═╝╚═╝╚═╝     ╚═╝╚══════╝ ╚═════╝ ╚═╝  ╚═══╝\r\n" ++
        "  Crimson Terminal · GPU-rendered · zero GC · rewritten in Zig\r\n" ++
        "  native Vulkan host on Linux — no WebGPU, no wgpu-native\r\n\r\n" ++
        "\x1b[1mTheme\x1b[0m  Warm blush ink \x1b[38;2;243;229;233m#F3E5E9\x1b[0m on near-black \x1b[48;2;14;10;11;38;2;243;229;233m #0E0A0B \x1b[0m  crimson accent #F43F5E\r\n" ++
        "\x1b[2m─ ANSI palette ─\x1b[0m\r\n  " ++
        "\x1b[48;5;0m  \x1b[48;5;1m  \x1b[48;5;2m  \x1b[48;5;3m  \x1b[48;5;4m  \x1b[48;5;5m  \x1b[48;5;6m  \x1b[48;5;7m  \x1b[48;5;8m  \x1b[48;5;9m  \x1b[48;5;10m  \x1b[48;5;11m  \x1b[48;5;12m  \x1b[48;5;13m  \x1b[48;5;14m  \x1b[48;5;15m  \x1b[0m\r\n  " ++
        "\x1b[38;5;8m● \x1b[38;5;9m● \x1b[38;5;10m● \x1b[38;5;11m● \x1b[38;5;12m● \x1b[38;5;13m● \x1b[38;5;14m● \x1b[38;5;15m● \x1b[0m\r\n\r\n" ++
        "  \x1b[1mStyles\x1b[0m  \x1b[1mBold\x1b[0m  \x1b[3mItalic\x1b[0m  \x1b[2mDim\x1b[0m  \x1b[4mUnderline\x1b[0m  \x1b[4:2mDouble\x1b[0m  \x1b[9mStrike\x1b[0m  \x1b[7mReverse\x1b[0m\r\n" ++
        "  \x1b[38;2;110;140;180m●\x1b[0m \x1b[38;2;122;150;112m●\x1b[0m \x1b[38;2;218;165;75m●\x1b[0m \x1b[38;2;178;108;148m●\x1b[0m  Box drawing:  ╭──────────╮  ╭──────────╮\r\n" ++
        "  \x1b[38;2;95;160;165m●\x1b[0m \x1b[38;2;255;72;98m●\x1b[0m  Static:       │ ▁▂▃▄▅▆▇█ │  ╰──────────╯\r\n\r\n" ++
        "  \x1b[38;2;244;63;94mcrimson\x1b[0m \x1b[2m~/Projects/crimson\x1b[0m \x1b[38;2;244;63;94m❯\x1b[0m zig build test\r\n" ++
        "  \x1b[2mok · rewritten from the ground up in Zig · zero GC · native GPU\x1b[0m\r\n\r\n" ++
        "  \x1b[38;2;244;63;94mconst\x1b[0m \x1b[38;2;253;164;175mrender\x1b[0m = struct {\r\n" ++
        "      cells: []const u32,\r\n" ++
        "      host: *Host,\r\n" ++
        "  };\r\n";
}

// ---------------------------------------------------------------------------
// Thread-safe PTY chunk queue
// ---------------------------------------------------------------------------

const Chunk = struct {
    tab_id: u32,
    data: []u8,
    eof: bool,
};

const ChunkQueue = struct {
    gpa: std.mem.Allocator,
    locked: std.atomic.Value(bool) = .init(false),
    chunks: std.ArrayList(Chunk) = .empty,

    fn lock(self: *ChunkQueue) void {
        while (self.locked.cmpxchgStrong(false, true, .acquire, .monotonic) != null) {
            std.atomic.spinLoopHint();
        }
    }
    fn unlock(self: *ChunkQueue) void {
        self.locked.store(false, .release);
    }

    fn push(self: *ChunkQueue, tab_id: u32, data: []u8, eof: bool) void {
        self.lock();
        defer self.unlock();
        self.chunks.append(self.gpa, .{ .tab_id = tab_id, .data = data, .eof = eof }) catch {
            if (data.len > 0) self.gpa.free(data);
            return;
        };
        Host.wake();
    }

    fn pushOwned(self: *ChunkQueue, tab_id: u32, bytes: []const u8) void {
        const dup = self.gpa.dupe(u8, bytes) catch return;
        self.push(tab_id, dup, false);
    }

    fn pop(self: *ChunkQueue) ?Chunk {
        self.lock();
        defer self.unlock();
        if (self.chunks.items.len == 0) return null;
        return self.chunks.orderedRemove(0);
    }

    fn deinit(self: *ChunkQueue) void {
        while (self.pop()) |ch| {
            if (ch.data.len > 0) self.gpa.free(ch.data);
        }
        self.chunks.deinit(self.gpa);
    }
};

const ReaderCtx = struct {
    fd: c_int,
    tab_id: u32,
    queue: *ChunkQueue,
    stop: std.atomic.Value(bool) = .init(false),
};

fn readerMain(ctx: *ReaderCtx) void {
    var buf: [65_536]u8 = undefined;
    while (!ctx.stop.load(.acquire)) {
        var pfd: [1]c.struct_pollfd = .{.{ .fd = ctx.fd, .events = c.POLLIN, .revents = 0 }};
        const pr = c.poll(&pfd, 1, 150);
        if (pr < 0) {
            const e = c.__errno_location().*;
            if (e == c.EINTR) continue;
            break;
        }
        if (pr == 0) continue;
        if ((pfd[0].revents & c.POLLNVAL) != 0) break;
        if ((pfd[0].revents & (c.POLLIN | c.POLLHUP | c.POLLERR)) != 0) {
            const n = c.read(ctx.fd, &buf, buf.len);
            if (n > 0) {
                ctx.queue.pushOwned(ctx.tab_id, buf[0..@intCast(n)]);
            } else if (n == 0) {
                ctx.queue.push(ctx.tab_id, &.{}, true);
                break;
            } else {
                const e = c.__errno_location().*;
                if (e == c.EINTR or e == c.EAGAIN or e == c.EWOULDBLOCK) continue;
                ctx.queue.push(ctx.tab_id, &.{}, true);
                break;
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Tabs and app state
// ---------------------------------------------------------------------------

const Sel = struct {
    active: bool = false,
    anchor_row: u64 = 0,
    anchor_col: usize = 0,
    focus_row: u64 = 0,
    focus_col: usize = 0,
};

const Search = struct {
    active: bool = false,
    query: std.ArrayList(u8) = .empty,
    matches: []vt.Match = &.{},
    idx: i64 = -1,

    fn freeMatches(self: *Search, gpa: std.mem.Allocator) void {
        if (self.matches.len > 0) gpa.free(self.matches);
        self.matches = &.{};
    }
    fn deinit(self: *Search, gpa: std.mem.Allocator) void {
        self.query.deinit(gpa);
        self.freeMatches(gpa);
    }
    fn reset(self: *Search, gpa: std.mem.Allocator) void {
        self.active = false;
        self.query.clearRetainingCapacity();
        self.freeMatches(gpa);
        self.idx = -1;
    }
};

const Tab = struct {
    term: vt.Terminal,
    pty: pty.Pty,
    reader_ctx: ?*ReaderCtx = null,
    reader_thread: ?std.Thread = null,
    id: u32,
    title: []u8,
    cwd: []u8,
    sel: Sel = .{},
    dragging: bool = false,
    exited: bool = false,
    cmd: [CMD_MAX]u8 = @splat(0),
    cmd_len: usize = 0,
    cmd_overflow: bool = false,
    search: Search = .{},
};

const App = struct {
    gpa: std.mem.Allocator,
    host: *Host,
    control_path: []const u8,
    theme: theme.Theme,
    config: theme.Config,
    tabs: std.ArrayList(Tab) = .empty,
    active: usize = 0,
    next_tab_id: u32 = 0,
    cols: usize,
    rows: usize,
    tab_bar_rows: usize,
    view_rows: usize,
    cell_w: u32,
    cell_h: u32,
    baseline: u32,
    pad_x: u32 = PAD_X,
    pad_y: u32 = PAD_Y,
    dirty: bool = true,
    focused: bool = true,
    cursor_on: bool = true,
    fullscreen: bool = false,
    want_config: bool = false,
    want_reload: bool = false,
    queue: ChunkQueue,
};

fn allocTabTitle(gpa: std.mem.Allocator) ![]u8 {
    return gpa.dupe(u8, "shell");
}

fn createTab(app: *App, cwd: []const u8, command: ?[]const u8, rows: usize, cols: usize, activate: bool) !bool {
    if (app.tabs.items.len >= MAX_TABS) return false;
    const pt = pty.spawn(app.gpa, cwd, command, rows, cols, app.config.shell, app.control_path) catch return false;
    var term = vt.Terminal.init(app.gpa, rows, cols, @intCast(app.config.scrollback)) catch {
        var p = pt;
        p.close();
        return false;
    };
    const id = app.next_tab_id;
    app.next_tab_id +%= 1;
    const ctx = app.gpa.create(ReaderCtx) catch {
        term.deinit();
        var p = pt;
        p.close();
        return false;
    };
    ctx.* = .{ .fd = pt.master, .tab_id = id, .queue = &app.queue };
    const thread = std.Thread.spawn(.{}, readerMain, .{ctx}) catch {
        app.gpa.destroy(ctx);
        term.deinit();
        var p = pt;
        p.close();
        return false;
    };
    const title = try allocTabTitle(app.gpa);
    const cwd_dup = try app.gpa.dupe(u8, cwd);
    try app.tabs.append(app.gpa, .{
        .term = term,
        .pty = pt,
        .reader_ctx = ctx,
        .reader_thread = thread,
        .id = id,
        .title = title,
        .cwd = cwd_dup,
    });
    if (activate) app.active = app.tabs.items.len - 1;
    app.dirty = true;
    return true;
}

fn stopTab(app: *App, tab: *Tab) void {
    if (tab.reader_ctx) |ctx| {
        ctx.stop.store(true, .release);
    }
    if (tab.reader_thread) |th| {
        th.join();
        tab.reader_thread = null;
    }
    if (tab.reader_ctx) |ctx| {
        app.gpa.destroy(ctx);
        tab.reader_ctx = null;
    }
    tab.pty.close();
    tab.term.deinit();
    app.gpa.free(tab.title);
    app.gpa.free(tab.cwd);
    tab.search.deinit(app.gpa);
}

fn syncTabBar(app: *App) void {
    const want: usize = if (app.tabs.items.len > 1) 1 else 0;
    if (app.tab_bar_rows == want) return;
    if (want == 1) {
        if (app.rows > 1) app.rows -= 1;
    } else {
        app.rows += 1;
    }
    app.tab_bar_rows = want;
    for (app.tabs.items) |*tab| {
        tab.term.resize(app.rows, app.cols) catch {};
        drainTabReplies(app, tab);
        tab.pty.resize(app.rows, app.cols);
    }
    app.dirty = true;
}

fn dropTab(app: *App, idx: usize) bool {
    if (idx >= app.tabs.items.len) return app.tabs.items.len > 0;
    var tab = app.tabs.orderedRemove(idx);
    stopTab(app, &tab);
    if (app.tabs.items.len == 0) {
        app.active = 0;
        return false;
    }
    if (idx < app.active) app.active -= 1;
    if (app.active >= app.tabs.items.len) app.active = app.tabs.items.len - 1;
    syncTabBar(app);
    app.dirty = true;
    return true;
}

fn disposeApp(app: *App) void {
    for (app.tabs.items) |*tab| stopTab(app, tab);
    app.tabs.deinit(app.gpa);
    app.queue.deinit();
}

fn drainTabReplies(app: *App, tab: *Tab) void {
    const rep = tab.term.takeReplies();
    if (rep.len > 0) tab.pty.write(rep);
    app.gpa.free(rep);
}

fn findTab(app: *App, id: u32) ?usize {
    for (app.tabs.items, 0..) |*tab, i| if (tab.id == id) return i;
    return null;
}

fn applyTheme(app: *App, cfg: theme.Config) void {
    app.theme = theme.themeFor(cfg.mode, cfg.scheme);
    app.config = cfg;
    app.dirty = true;
}

fn applyConfigLive(app: *App, raw_cfg: theme.Config) void {
    const cfg = raw_cfg.clamp();
    const prev_cols = app.config.cols;
    const prev_rows = app.config.rows;
    app.theme = theme.themeFor(cfg.mode, cfg.scheme);
    app.config = cfg;
    for (app.tabs.items) |*tab| {
        tab.term.setScrollbackLimit(@intCast(cfg.scrollback));
    }
    const new_cols: usize = @intCast(cfg.cols);
    const new_view_rows: usize = @intCast(cfg.rows);
    const new_rows: usize = if (new_view_rows > app.tab_bar_rows) new_view_rows - app.tab_bar_rows else 1;
    const size_changed = cfg.cols != prev_cols or cfg.rows != prev_rows;
    if (size_changed and (new_cols != app.cols or new_rows != app.rows)) {
        app.cols = new_cols;
        app.rows = new_rows;
        app.view_rows = new_view_rows;
        for (app.tabs.items) |*tab| {
            tab.sel.active = false;
            tab.dragging = false;
            tab.term.resize(new_rows, new_cols) catch {};
            drainTabReplies(app, tab);
            tab.pty.resize(new_rows, new_cols);
        }
        const ww: u32 = @as(u32, @intCast(new_cols)) * app.cell_w + app.pad_x * 2;
        const wh: u32 = @as(u32, @intCast(new_view_rows)) * app.cell_h + app.pad_y * 2;
        app.host.setSize(ww, wh);
    } else {
        app.view_rows = app.rows + app.tab_bar_rows;
    }
    app.dirty = true;
}

// ---------------------------------------------------------------------------
// Cell-grid builder
// ---------------------------------------------------------------------------

fn setCell(cells: []u32, cols: usize, rows: usize, col: usize, row: usize, cp: u32, fg: u32, bg: u32, flags: u32) void {
    if (col >= cols or row >= rows) return;
    const base = (row * cols + col) * 4;
    cells[base] = cp;
    cells[base + 1] = fg;
    cells[base + 2] = bg;
    cells[base + 3] = flags;
}

fn fillCells(cells: []u32, cols: usize, rows: usize, x: usize, y: usize, w: usize, h: usize, fg: u32, bg: u32) void {
    var yy: usize = 0;
    while (yy < h) : (yy += 1) {
        var xx: usize = 0;
        while (xx < w) : (xx += 1) setCell(cells, cols, rows, x + xx, y + yy, 0, fg, bg, 0);
    }
}

fn putText(cells: []u32, cols: usize, rows: usize, col0: usize, row: usize, text: []const u8, fg: u32, bg: u32, flags: u32) usize {
    if (row >= rows) return col0;
    var cpos = col0;
    var i: usize = 0;
    while (i < text.len and cpos < cols) {
        const b0 = text[i];
        const adv: usize = if (b0 < 0x80) 1 else if ((b0 & 0xE0) == 0xC0) 2 else if ((b0 & 0xF0) == 0xE0) 3 else if ((b0 & 0xF8) == 0xF0) 4 else 1;
        const avail = @min(adv, text.len - i);
        var cp: u32 = ' ';
        if (b0 < 0x80) cp = b0 else if (adv == 2 and avail == 2) cp = (@as(u32, b0 & 0x1F) << 6) | @as(u32, text[i + 1] & 0x3F) else if (adv == 3 and avail == 3) cp = (@as(u32, b0 & 0x0F) << 12) | (@as(u32, text[i + 1] & 0x3F) << 6) | @as(u32, text[i + 2] & 0x3F) else if (adv == 4 and avail == 4) cp = (@as(u32, b0 & 0x07) << 18) | (@as(u32, text[i + 1] & 0x3F) << 12) | (@as(u32, text[i + 2] & 0x3F) << 6) | @as(u32, text[i + 3] & 0x3F);
        setCell(cells, cols, rows, cpos, row, cp, fg, bg, flags);
        cpos += 1;
        i += if (avail == 0) 1 else avail;
    }
    return cpos;
}

fn shortText(raw: []const u8, max_chars: usize, buf: []u8) []const u8 {
    if (raw.len == 0) return "shell";
    var out: usize = 0;
    var i: usize = 0;
    var count: usize = 0;
    while (i < raw.len and count < max_chars and out + 4 < buf.len) {
        const b = raw[i];
        if (b < 0x20 or b == 0x7F) {
            buf[out] = ' ';
            out += 1;
            i += 1;
            count += 1;
        } else if (b < 0x80) {
            buf[out] = b;
            out += 1;
            i += 1;
            count += 1;
        } else {
            const need: usize = if ((b & 0xE0) == 0xC0) 2 else if ((b & 0xF0) == 0xE0) 3 else if ((b & 0xF8) == 0xF0) 4 else 1;
            if (need == 1 or i + need > raw.len) {
                buf[out] = ' ';
                out += 1;
                i += 1;
            } else {
                @memcpy(buf[out .. out + need], raw[i .. i + need]);
                out += need;
                i += need;
            }
            count += 1;
        }
    }
    return buf[0..out];
}

fn selLE(r1: u64, c1: usize, r2: u64, c2: usize) bool {
    return r1 < r2 or (r1 == r2 and c1 <= c2);
}

fn buildCellsInto(term: *const vt.Terminal, t: theme.Theme, cols: usize, rows: usize, off_row: usize, view_rows: usize, sel: Sel, cursor_on: bool, search: *const Search, cells: []u32) void {
    const off = term.viewportOffset();
    const top_abs = term.absTop();
    const cursor = term.cursorView();
    const cursor_vis = cursor.visible and off == 0 and cursor_on and cursor.row < rows and cursor.col < cols;
    const sel_on = sel.active;
    const sel_a_start = selLE(sel.anchor_row, sel.anchor_col, sel.focus_row, sel.focus_col);
    const sr: u64 = if (sel_a_start) sel.anchor_row else sel.focus_row;
    const sc: usize = if (sel_a_start) sel.anchor_col else sel.focus_col;
    const er: u64 = if (sel_a_start) sel.focus_row else sel.anchor_row;
    const ec: usize = if (sel_a_start) sel.focus_col else sel.anchor_col;
    const search_on = search.active and search.query.items.len > 0;
    var i: usize = 0;
    while (i < rows) : (i += 1) {
        const row_abs = top_abs + i;
        var j: usize = 0;
        while (j < cols) : (j += 1) {
            const cell = term.cellAtView(i, j);
            if (off_row + i >= view_rows) continue;
            const idx = ((off_row + i) * cols + j) * 4;
            var cp = cell.cp;
            var skip = false;
            if ((cell.flags & vt.CELL_WIDE_TAIL) != 0) skip = true;
            const wide = (cell.flags & vt.CELL_WIDE) != 0;
            var fg = vt.colorToRgb(cell.fg, t, t.fg);
            var bg = vt.colorToRgb(cell.bg, t, t.bg);
            if ((cell.attrs & vt.Attr.reverse) != 0) {
                const tmp = fg;
                fg = bg;
                bg = tmp;
            }
            if ((cell.attrs & vt.Attr.dim) != 0) fg = fg.mix(bg, 0.55);
            if (sel_on and selLE(sr, sc, row_abs, j) and selLE(row_abs, j, er, ec)) {
                bg = bg.mix(t.selection_bg, t.selection_alpha);
            }
            if (search_on and search.matches.len > 0) {
                for (search.matches, 0..) |m, mi| {
                    if (m.abs_row == row_abs and j >= m.start_col and j < m.end_col) {
                        const cur = search.idx >= 0 and mi == @as(usize, @intCast(search.idx));
                        bg = if (cur) t.active_match_bg else t.match_bg;
                        break;
                    }
                }
            }
            var flags: u32 = 0;
            if ((cell.attrs & vt.Attr.bold) != 0) flags |= host_mod.F_BOLD;
            if ((cell.attrs & vt.Attr.italic) != 0) flags |= host_mod.F_ITALIC;
            if ((cell.attrs & vt.Attr.hidden) != 0) flags |= host_mod.F_HIDE;
            if ((cell.attrs & vt.Attr.strike) != 0) flags |= host_mod.F_STRIKE;
            if ((cell.attrs & vt.Attr.overline) != 0) flags |= host_mod.F_OVERLINE;
            if ((cell.attrs & vt.Attr.underline_double) != 0) flags |= host_mod.F_UNDERLINE | host_mod.F_UNDERLINE2 else if ((cell.attrs & vt.Attr.underline_single) != 0) flags |= host_mod.F_UNDERLINE;
            if (wide) flags |= host_mod.F_WIDE;
            if (cursor_vis and i == cursor.row and j == cursor.col) {
                switch (cursor.shape) {
                    .block => {
                        bg = t.cursor;
                        fg = t.cursor_text;
                    },
                    .bar => flags |= host_mod.F_CURSOR_BAR,
                    .underline => flags |= host_mod.F_CURSOR_UNDERLINE,
                }
            }
            cells[idx] = if (skip) 0 else cp;
            cells[idx + 1] = fg.pack();
            cells[idx + 2] = bg.pack();
            cells[idx + 3] = flags;
            if (skip) cp = 0;
        }
    }
}

fn drawTabBar(app: *App, cells: []u32, cols: usize, view_rows: usize) void {
    if (app.tab_bar_rows == 0 or cols < 8) return;
    const t = app.theme;
    const bar_bg = t.bg.mix(t.fg, 0.085);
    const idle_bg = t.bg.mix(t.fg, 0.035);
    fillCells(cells, cols, view_rows, 0, 0, cols, 1, bar_bg.pack(), bar_bg.pack());
    const slot_w: usize = 12;
    const max_slots: usize = if (cols >= 4) (cols - 2) / slot_w else 1;
    if (max_slots == 0) return;
    const start = if (app.active >= max_slots) app.active - max_slots + 1 else 0;
    var slot: usize = 0;
    var ti = start;
    while (ti < app.tabs.items.len and slot < max_slots) : ({
        slot += 1;
        ti += 1;
    }) {
        const x = 1 + slot * slot_w;
        const active_tab = ti == app.active;
        const bg = if (active_tab) t.cursor else idle_bg;
        const fg = if (active_tab) t.cursor_text else t.fg;
        fillCells(cells, cols, view_rows, x, 0, slot_w - 1, 1, bg.pack(), bg.pack());
        var short_buf: [32]u8 = undefined;
        const short_title = shortText(app.tabs.items[ti].title, 7, &short_buf);
        var label_buf: [64]u8 = undefined;
        const label = std.fmt.bufPrint(&label_buf, " {d} {s}", .{ ti + 1, short_title }) catch " tab";
        _ = putText(cells, cols, view_rows, x + 1, 0, label, fg.pack(), bg.pack(), if (active_tab) host_mod.F_BOLD else 0);
    }
}

fn drawSearchBar(app: *App, cells: []u32, cols: usize, view_rows: usize) void {
    const tab = &app.tabs.items[app.active];
    if (!tab.search.active or view_rows == 0) return;
    const row = view_rows - 1;
    const t = app.theme;
    const bg = t.bg.mix(t.fg, 0.13);
    fillCells(cells, cols, view_rows, 0, row, cols, 1, bg.pack(), bg.pack());
    const x0 = putText(cells, cols, view_rows, 1, row, " /", t.cursor.pack(), bg.pack(), host_mod.F_BOLD);
    const x1 = putText(cells, cols, view_rows, x0, row, tab.search.query.items, t.fg.pack(), bg.pack(), 0);
    var count_buf: [64]u8 = undefined;
    const count: []const u8 = if (tab.search.matches.len > 0) blk: {
        const idx: usize = if (tab.search.idx < 0) 0 else @intCast(tab.search.idx + 1);
        break :blk std.fmt.bufPrint(&count_buf, "  {d}/{d}", .{ idx, tab.search.matches.len }) catch "";
    } else if (tab.search.query.items.len > 0) "  0/0" else "";
    const x2 = putText(cells, cols, view_rows, x1, row, count, t.ansi[2].pack(), bg.pack(), 0);
    _ = putText(cells, cols, view_rows, x2 + 2, row, "  Enter next · Shift+Enter prev · Esc close", t.fg.mix(t.bg, 0.45).pack(), bg.pack(), 0);
}

fn buildCells(app: *App, cells: []u32) void {
    const cols = app.cols;
    const view_rows = app.rows + app.tab_bar_rows;
    const tab = &app.tabs.items[app.active];
    buildCellsInto(&tab.term, app.theme, cols, app.rows, app.tab_bar_rows, view_rows, tab.sel, app.cursor_on, &tab.search, cells);
    drawTabBar(app, cells, cols, view_rows);
    drawSearchBar(app, cells, cols, view_rows);
}

// ---------------------------------------------------------------------------
// Titles, cwd, session
// ---------------------------------------------------------------------------

fn sanitizeTitle(raw: []const u8) []const u8 {
    const static_buf = struct {
        var buf: [200]u8 = undefined;
    };
    var out: usize = 0;
    var i: usize = 0;
    while (i < raw.len and out < static_buf.buf.len) {
        const b = raw[i];
        if (b < 0x20 or b == 0x7F) {
            static_buf.buf[out] = ' ';
            out += 1;
            i += 1;
        } else if (b < 0x80) {
            static_buf.buf[out] = b;
            out += 1;
            i += 1;
        } else {
            const need: usize = if ((b & 0xE0) == 0xC0) 2 else if ((b & 0xF0) == 0xE0) 3 else if ((b & 0xF8) == 0xF0) 4 else 1;
            if (need == 1 or i + need > raw.len or out + need > static_buf.buf.len) {
                static_buf.buf[out] = ' ';
                out += 1;
                i += 1;
            } else {
                @memcpy(static_buf.buf[out .. out + need], raw[i .. i + need]);
                out += need;
                i += need;
            }
        }
    }
    return static_buf.buf[0..out];
}

fn refreshTabTitle(app: *App, idx: usize) void {
    const raw = app.tabs.items[idx].term.title();
    if (raw.len == 0) return;
    const clean = sanitizeTitle(raw);
    if (clean.len == 0) return;
    const gpa = app.gpa;
    const old = app.tabs.items[idx].title;
    if (!std.mem.eql(u8, old, clean)) {
        const dup = gpa.dupe(u8, clean) catch return;
        gpa.free(old);
        app.tabs.items[idx].title = dup;
    }
}

fn setWindowTitle(app: *App, title: []const u8) void {
    var buf: [256:0]u8 = @splat(0);
    const n = @min(title.len, buf.len - 1);
    @memcpy(buf[0..n], title[0..n]);
    app.host.setTitle(buf[0..n :0]);
}

fn updateWindowTitle(app: *App) void {
    const tab = &app.tabs.items[app.active];
    if (tab.term.title().len > 0) {
        const clean = sanitizeTitle(tab.term.title());
        if (clean.len > 0) {
            setWindowTitle(app, clean);
            return;
        }
    }
    if (tab.title.len > 0 and !std.mem.eql(u8, tab.title, "shell")) setWindowTitle(app, tab.title) else setWindowTitle(app, "Crimson");
}

fn hexVal(b: u8) i32 {
    if (b >= '0' and b <= '9') return b - '0';
    if (b >= 'A' and b <= 'F') return b - 'A' + 10;
    if (b >= 'a' and b <= 'f') return b - 'a' + 10;
    return -1;
}

fn cleanCwdAlloc(gpa: std.mem.Allocator, raw_in: []const u8) ![]u8 {
    var raw = raw_in;
    if (std.mem.startsWith(u8, raw, "file://")) {
        const rest = raw[7..];
        if (rest.len > 0 and rest[0] != '/') {
            if (std.mem.indexOfScalar(u8, rest, '/')) |slash| raw = rest[slash..] else raw = "/";
        } else raw = rest;
    }
    var out = std.ArrayList(u8).empty;
    errdefer out.deinit(gpa);
    var i: usize = 0;
    while (i < raw.len) {
        const b = raw[i];
        if (b == '%' and i + 2 < raw.len) {
            const hi = hexVal(raw[i + 1]);
            const lo = hexVal(raw[i + 2]);
            if (hi >= 0 and lo >= 0) {
                try out.append(gpa, @intCast(hi * 16 + lo));
                i += 3;
                continue;
            }
        }
        try out.append(gpa, if (b == '\n' or b == '\r') ' ' else b);
        i += 1;
    }
    return out.toOwnedSlice(gpa);
}

fn saveAppSession(app: *App) void {
    var sess: session.Session = .{ .active = app.active };
    defer sess.deinit(app.gpa);
    for (app.tabs.items) |*tab| {
        const raw = if (tab.term.cwd().len > 0) tab.term.cwd() else tab.cwd;
        const clean = cleanCwdAlloc(app.gpa, raw) catch continue;
        sess.tabs.append(app.gpa, clean) catch app.gpa.free(clean);
    }
    _ = session.save(app.gpa, sess);
}

// ---------------------------------------------------------------------------
// Command buffer
// ---------------------------------------------------------------------------

fn cmdClear(app: *App) void {
    const tab = &app.tabs.items[app.active];
    tab.cmd_len = 0;
    tab.cmd_overflow = false;
}

fn cmdAppend(app: *App, bytes: []const u8) void {
    const tab = &app.tabs.items[app.active];
    if (bytes.len == 0 or tab.cmd_overflow) return;
    if (tab.cmd_len + bytes.len > CMD_MAX) {
        tab.cmd_overflow = true;
        tab.cmd_len = 0;
        return;
    }
    @memcpy(tab.cmd[tab.cmd_len .. tab.cmd_len + bytes.len], bytes);
    tab.cmd_len += bytes.len;
}

fn cmdBackspace(app: *App) void {
    const tab = &app.tabs.items[app.active];
    if (tab.cmd_overflow) {
        tab.cmd_overflow = false;
        tab.cmd_len = 0;
        return;
    }
    if (tab.cmd_len == 0) return;
    tab.cmd_len -= 1;
    while (tab.cmd_len > 0 and (tab.cmd[tab.cmd_len] & 0xC0) == 0x80) tab.cmd_len -= 1;
}

pub fn cmdConfigAction(cmd: []const u8, overflow: bool) u32 {
    if (overflow or cmd.len == 0 or cmd.len > CMD_MAX) return 0;
    var start: usize = 0;
    while (start < cmd.len and cmd[start] == ' ') start += 1;
    var end: usize = cmd.len;
    while (end > start and cmd[end - 1] == ' ') end -= 1;
    const n = end - start;
    if (n < 14) return 0;
    const a = "crimson-config";
    const b = "crimson config";
    var ma = true;
    var mb = true;
    for (0..14) |i| {
        const v = cmd[start + i];
        if (v != a[i]) ma = false;
        if (v != b[i]) mb = false;
    }
    if (!ma and !mb) return 0;
    if (n == 14) return 1;
    const p = start + 14;
    if (cmd[p] != ' ') return 0;
    var w = p + 1;
    while (w < end and cmd[w] == ' ') w += 1;
    if (end - w != 6) return 0;
    const reload = "reload";
    for (0..6) |k| {
        var v = cmd[w + k];
        if (v >= 'A' and v <= 'Z') v += 32;
        if (v != reload[k]) return 0;
    }
    return 2;
}

fn cmdIsConfig(app: *App) bool {
    const tab = &app.tabs.items[app.active];
    return cmdConfigAction(tab.cmd[0..tab.cmd_len], tab.cmd_overflow) != 0;
}

fn cmdEraseShell(app: *App) void {
    const tab = &app.tabs.items[app.active];
    const del = [_]u8{127};
    var i: usize = 0;
    while (i < tab.cmd_len) : (i += 1) tab.pty.write(&del);
}

// ---------------------------------------------------------------------------
// Search, links, selection, clipboard
// ---------------------------------------------------------------------------

fn searchReset(tab: *Tab, gpa: std.mem.Allocator) void {
    tab.search.reset(gpa);
}

fn searchApply(app: *App) void {
    const tab = &app.tabs.items[app.active];
    tab.search.freeMatches(app.gpa);
    tab.search.idx = -1;
    if (tab.search.query.items.len == 0) {
        app.dirty = true;
        return;
    }
    tab.search.matches = tab.term.searchAll(app.gpa, tab.search.query.items, SEARCH_MAX) catch &.{};
    if (tab.search.matches.len > 0) {
        tab.search.idx = 0;
        tab.term.scrollToAbsRow(tab.search.matches[0].abs_row);
    }
    app.dirty = true;
}

fn searchToggle(app: *App) void {
    const tab = &app.tabs.items[app.active];
    if (tab.search.active) searchReset(tab, app.gpa) else {
        searchReset(tab, app.gpa);
        tab.search.active = true;
    }
    cmdClear(app);
    app.dirty = true;
}

fn searchKey(app: *App, code: u32, cp: u32, mods: u32) bool {
    const tab = &app.tabs.items[app.active];
    if (code == 4 or ((mods & 2) != 0 and cp == 'c')) {
        searchReset(tab, app.gpa);
        app.dirty = true;
        return false;
    }
    if (code == 3) {
        if (tab.search.query.items.len > 0) {
            var end = tab.search.query.items.len - 1;
            while (end > 0 and (tab.search.query.items[end] & 0xC0) == 0x80) end -= 1;
            tab.search.query.shrinkRetainingCapacity(end);
        }
        searchApply(app);
        return true;
    }
    if (code == 1) {
        const n = tab.search.matches.len;
        if (n > 0) {
            const shift = (mods & 1) != 0;
            const cur = tab.search.idx;
            var next: i64 = 0;
            if (shift) {
                next = if (cur <= 0) @as(i64, @intCast(n)) - 1 else cur - 1;
            } else {
                next = if (cur < 0 or cur + 1 >= @as(i64, @intCast(n))) 0 else cur + 1;
            }
            tab.search.idx = next;
            tab.term.scrollToAbsRow(tab.search.matches[@intCast(next)].abs_row);
        }
        app.dirty = true;
        return true;
    }
    if (code == 13) {
        tab.term.scrollDelta(@intCast(app.rows));
        app.dirty = true;
        return true;
    }
    if (code == 14) {
        tab.term.scrollDelta(-@as(i64, @intCast(app.rows)));
        app.dirty = true;
        return true;
    }
    return true;
}

fn searchText(app: *App, bytes: []const u8) void {
    const tab = &app.tabs.items[app.active];
    if (bytes.len == 0 or tab.search.query.items.len + bytes.len > SEARCH_QUERY_MAX) return;
    tab.search.query.appendSlice(app.gpa, bytes) catch return;
    searchApply(app);
}

fn urlCharOk(b: u8) bool {
    return !(b == ' ' or b == 9 or b < 32 or b == '"' or b == '\'' or b == '<' or b == '>' or b == '(' or b == ')' or b == '[' or b == ']' or b == '{' or b == '}');
}

fn urlTrimEnd(s: []const u8) []const u8 {
    var end = s.len;
    while (end > 0) {
        const b = s[end - 1];
        if (b == '.' or b == ',' or b == ';' or b == ':' or b == '!' or b == '?') end -= 1 else break;
    }
    return s[0..end];
}

fn urlAt(row_text: []const u8, col: usize) ?[]const u8 {
    if (row_text.len == 0) return null;
    var bpos: usize = 0;
    var cell: usize = 0;
    while (cell < col and bpos < row_text.len) : (cell += 1) {
        const b = row_text[bpos];
        const adv: usize = if (b < 0x80) 1 else if ((b & 0xE0) == 0xC0) 2 else if ((b & 0xF0) == 0xE0) 3 else if ((b & 0xF8) == 0xF0) 4 else 1;
        if (bpos + adv > row_text.len) break;
        bpos += adv;
    }
    if (bpos >= row_text.len) return null;
    var start = bpos;
    while (start > 0) {
        if (!urlCharOk(row_text[start - 1])) break;
        start -= 1;
    }
    var end = bpos;
    while (end < row_text.len and urlCharOk(row_text[end])) end += 1;
    if (end <= start) return null;
    const token = urlTrimEnd(row_text[start..end]);
    if ((std.mem.startsWith(u8, token, "https://") or std.mem.startsWith(u8, token, "http://") or std.mem.startsWith(u8, token, "file://") or std.mem.startsWith(u8, token, "mailto:")) and token.len > 8) return token;
    return null;
}

fn openLinkAt(app: *App, x: u32, y: u32) bool {
    const tab = &app.tabs.items[app.active];
    if (y < app.pad_y) return false;
    const view_row: usize = @intCast((y - app.pad_y) / app.cell_h);
    if (view_row < app.tab_bar_rows) return false;
    const row = @min(view_row - app.tab_bar_rows, app.rows - 1);
    const col: usize = if (x <= app.pad_x) 0 else @min(@as(usize, @intCast((x - app.pad_x) / app.cell_w)), app.cols - 1);
    const abs = tab.term.absTop() + row;
    if (tab.term.hyperlinkAt(abs, col)) |uri| {
        if (util.openUri(app.gpa, uri)) return true;
    }
    const text = tab.term.rowTextAlloc(app.gpa, abs) catch return false;
    defer app.gpa.free(text);
    if (urlAt(text, col)) |uri| {
        if (util.openUri(app.gpa, uri)) return true;
    }
    return false;
}

fn copySelection(app: *App) void {
    const tab = &app.tabs.items[app.active];
    if (!tab.sel.active) return;
    if (tab.sel.anchor_row == tab.sel.focus_row and tab.sel.anchor_col == tab.sel.focus_col) return;
    const a_start = selLE(tab.sel.anchor_row, tab.sel.anchor_col, tab.sel.focus_row, tab.sel.focus_col);
    const sr = if (a_start) tab.sel.anchor_row else tab.sel.focus_row;
    const sc = if (a_start) tab.sel.anchor_col else tab.sel.focus_col;
    const er = if (a_start) tab.sel.focus_row else tab.sel.anchor_row;
    const ec = if (a_start) tab.sel.focus_col else tab.sel.anchor_col;
    var out = std.ArrayList(u8).empty;
    defer out.deinit(app.gpa);
    var r = sr;
    while (r <= er and r - sr < 4096) : (r += 1) {
        if (r > sr) out.append(app.gpa, '\n') catch return;
        const c0 = if (r == sr) sc else 0;
        const c1 = if (r == er) ec else app.cols - 1;
        var col = c0;
        while (col <= c1 and col < app.cols) : (col += 1) {
            const cell = tab.term.cellAtAbs(r, col) orelse continue;
            if ((cell.flags & vt.CELL_WIDE_TAIL) != 0) continue;
            const cp = if (cell.cp == 0) @as(u32, ' ') else cell.cp;
            var buf: [4]u8 = undefined;
            const n = std.unicode.utf8Encode(@intCast(cp), &buf) catch 0;
            if (n > 0) out.appendSlice(app.gpa, buf[0..n]) catch return;
            if ((cell.flags & vt.CELL_WIDE) != 0 and col < c1 and col + 1 < app.cols) col += 1;
        }
    }
    if (out.items.len > 0) app.host.clipboardSet(out.items);
}

fn pasteClipboard(app: *App, now_ns: u64) void {
    _ = now_ns;
    const tab = &app.tabs.items[app.active];
    var buf: [65_536]u8 = undefined;
    const len = app.host.clipboardGet(&buf);
    if (len == 0) return;
    if (tab.term.viewportOffset() > 0) {
        tab.term.scrollToBottom();
        app.dirty = true;
    }
    const enc = tab.term.encodePaste(buf[0..len]) catch return;
    defer app.gpa.free(enc);
    tab.pty.write(enc);
    touch(app);
}

fn touch(app: *App) void {
    app.cursor_on = true;
    app.dirty = true;
}

fn drainAllReplies(app: *App) void {
    for (app.tabs.items) |*tab| drainTabReplies(app, tab);
}

// ---------------------------------------------------------------------------
// Input
// ---------------------------------------------------------------------------

fn handleKey(app: *App, code: u32, cp: u32, mods: u32, repeat_in: bool, now_ns: u64) void {
    _ = repeat_in;
    const tab = &app.tabs.items[app.active];
    const ctrl = (mods & 2) != 0;
    const alt = (mods & 4) != 0;
    const shift = (mods & 1) != 0;
    const superk = (mods & 8) != 0;
    const lower: u32 = if (cp >= 'A' and cp <= 'Z') cp + 32 else cp;
    if (ctrl and shift and code == 0) {
        if (lower == 'c') {
            copySelection(app);
            touch(app);
            return;
        }
        if (lower == 'v') {
            pasteClipboard(app, now_ns);
            cmdClear(app);
            return;
        }
    }
    if (shift and !ctrl and !alt and !superk) {
        if (code == 13) {
            tab.term.scrollDelta(@intCast(app.rows));
            app.dirty = true;
            return;
        }
        if (code == 14) {
            tab.term.scrollDelta(-@as(i64, @intCast(app.rows)));
            app.dirty = true;
            return;
        }
    }
    if (superk) return;
    if (code == 25 and !ctrl and !alt and !shift) {
        app.fullscreen = !app.fullscreen;
        app.host.setFullscreen(app.fullscreen);
        return;
    }
    if (code == 1 and !ctrl and !alt and !superk and cmdIsConfig(app) and !tab.term.modes.alt_screen) {
        const act = cmdConfigAction(tab.cmd[0..tab.cmd_len], tab.cmd_overflow);
        cmdEraseShell(app);
        cmdClear(app);
        if (act == 2) app.want_reload = true else app.want_config = true;
        return;
    }
    if (code == 3) {
        cmdBackspace(app);
    } else if (code != 0) {
        cmdClear(app);
    } else if (ctrl) {
        cmdClear(app);
    }
    const named = code != 0;
    const send = named or (ctrl and !alt);
    if (!send) return;
    if (tab.term.viewportOffset() > 0) tab.term.scrollToBottom();
    const key: ?vt.Key = switch (code) {
        0 => .{ .char = cp },
        1 => .enter,
        2 => .tab,
        3 => .backspace,
        4 => .escape,
        5 => .insert,
        6 => .delete,
        7 => .left,
        8 => .right,
        9 => .up,
        10 => .down,
        11 => .home,
        12 => .end,
        13 => .page_up,
        14 => .page_down,
        17...26 => .{ .f = @intCast(code - 14) },
        else => null,
    };
    if (key) |k| {
        const bytes = tab.term.encodeKey(app.gpa, k, ctrl, alt, shift) catch return;
        defer app.gpa.free(bytes);
        if (bytes.len > 0) tab.pty.write(bytes);
        touch(app);
    }
}

fn handleText(app: *App, text: []const u8, mods: u32) void {
    if (text.len == 0) return;
    if ((mods & 2) != 0 or (mods & 8) != 0) return;
    const tab = &app.tabs.items[app.active];
    if (tab.term.viewportOffset() > 0) tab.term.scrollToBottom();
    if ((mods & 4) != 0) {
        cmdClear(app);
        const esc = [_]u8{27};
        tab.pty.write(&esc);
    } else cmdAppend(app, text);
    tab.pty.write(text);
    touch(app);
}

fn cellAtView(app: *App, x: u32, y: u32) struct { col: usize, row: usize, view_row: usize } {
    const col: usize = if (x <= app.pad_x) 0 else @min(@as(usize, @intCast((x - app.pad_x) / app.cell_w)), app.cols - 1);
    const view_row: usize = if (y <= app.pad_y) 0 else @min(@as(usize, @intCast((y - app.pad_y) / app.cell_h)), app.rows + app.tab_bar_rows - 1);
    const row: usize = if (view_row < app.tab_bar_rows) 0 else @min(view_row - app.tab_bar_rows, app.rows - 1);
    return .{ .col = col, .row = row, .view_row = view_row };
}

fn mouseButton(sdl_button: u32) u8 {
    return if (sdl_button == 1) 0 else if (sdl_button == 3) 1 else if (sdl_button == 2) 2 else 3;
}

fn handleMouseDown(app: *App, x: u32, y: u32, button: u32, ctrl_click: bool, now_ns: u64) void {
    if (ctrl_click and button == 1) {
        if (openLinkAt(app, x, y)) return;
    }
    const tab = &app.tabs.items[app.active];
    const pos = cellAtView(app, x, y);
    if (tab.term.modes.mouse_tracking != 0) {
        const enc = tab.term.encodeMouse(app.gpa, mouseButton(button), true, pos.col, pos.row, false, false, false) catch return;
        defer app.gpa.free(enc);
        tab.pty.write(enc);
        return;
    }
    if (button != 1) return;
    const abs_row = tab.term.absTop() + pos.row;
    tab.sel = .{ .active = true, .anchor_row = abs_row, .anchor_col = pos.col, .focus_row = abs_row, .focus_col = pos.col };
    tab.dragging = true;
    app.dirty = true;
    touch(app);
    _ = now_ns;
}

fn handleMouseMove(app: *App, x: u32, y: u32, left_down: bool, now_ns: u64) void {
    _ = now_ns;
    const tab = &app.tabs.items[app.active];
    const pos = cellAtView(app, x, y);
    if (tab.term.modes.mouse_tracking != 0) {
        if (left_down and (tab.term.modes.mouse_tracking == 2 or tab.term.modes.mouse_tracking == 3)) {
            const enc = tab.term.encodeMouse(app.gpa, mouseButton(1), true, pos.col, pos.row, false, false, false) catch return;
            defer app.gpa.free(enc);
            tab.pty.write(enc);
        }
        return;
    }
    if (!tab.dragging) return;
    const abs_row = tab.term.absTop() + pos.row;
    if (abs_row != tab.sel.focus_row or pos.col != tab.sel.focus_col) {
        tab.sel.focus_row = abs_row;
        tab.sel.focus_col = pos.col;
        app.dirty = true;
    }
}

fn handleMouseUp(app: *App, x: u32, y: u32, button: u32) void {
    const tab = &app.tabs.items[app.active];
    if (tab.term.modes.mouse_tracking != 0) {
        const pos = cellAtView(app, x, y);
        const enc = tab.term.encodeMouse(app.gpa, mouseButton(button), false, pos.col, pos.row, false, false, false) catch return;
        defer app.gpa.free(enc);
        tab.pty.write(enc);
    }
    tab.dragging = false;
}

fn handleWheel(app: *App, dx: i32, dy: i32, now_ns: u64) void {
    _ = dx;
    _ = now_ns;
    const tab = &app.tabs.items[app.active];
    tab.term.scrollDelta(@as(i64, dy) * 3);
    app.dirty = true;
}

fn tabIndexAtCol(app: *App, col: usize) ?usize {
    if (app.tab_bar_rows == 0 or col < 1) return null;
    const slot_w: usize = 12;
    const max_slots: usize = if (app.cols >= 4) (app.cols - 2) / slot_w else 1;
    if (max_slots == 0) return null;
    const rel = col - 1;
    const slot = rel / slot_w;
    if (slot >= max_slots or rel % slot_w >= slot_w - 1) return null;
    const start = if (app.active >= max_slots) app.active - max_slots + 1 else 0;
    const ti = start + slot;
    if (ti < app.tabs.items.len) return ti;
    return null;
}

// ---------------------------------------------------------------------------
// Screenshot mode
// ---------------------------------------------------------------------------

pub fn runScreenshot(gpa: std.mem.Allocator, args: Args) u8 {
    const cfg = effectiveConfig(gpa, args);
    const t = theme.themeFor(cfg.mode, cfg.scheme);
    var h: Host = undefined;
    var metrics: [3]u32 = .{ 0, 0, 0 };
    if (!Host.init(&h, gpa, FONT_PX * 2, &metrics)) {
        util.err("crimson: failed to initialize native GPU capture\n");
        return 1;
    }
    defer h.close();
    const cw = metrics[0];
    const ch = metrics[1];
    const pad = PAD_X * 2;
    const cols: usize = 100;
    const rows: usize = 44;
    const w: u32 = @as(u32, @intCast(cols)) * cw + pad * 2;
    const hgt: u32 = @as(u32, @intCast(rows)) * ch + pad * 2;
    if (!h.openCapture(w, hgt)) {
        util.err("crimson: failed to open native GPU capture target\n");
        return 1;
    }
    var term = vt.Terminal.init(gpa, rows, cols, @intCast(cfg.scrollback)) catch return 1;
    defer term.deinit();
    if (args.cmd) |command| {
        var pt = pty.spawn(gpa, if (args.dir) |d| d else "", command, rows, cols, cfg.shell, "") catch {
            util.err("crimson: failed to start command\n");
            return 1;
        };
        defer pt.close();
        const start_ns = util.nowNs();
        var last_rx_ns = start_ns;
        var saw = false;
        var eof = false;
        while (true) {
            const tnow = util.nowNs();
            if (tnow - start_ns >= 3_000_000_000) break;
            if (!eof) {
                var buf: [65_536]u8 = undefined;
                var spins: u32 = 0;
                while (spins < 8) : (spins += 1) {
                    const n = c.read(pt.master, &buf, buf.len);
                    if (n > 0) {
                        term.feed(buf[0..@intCast(n)]) catch break;
                        const rep = term.takeReplies();
                        if (rep.len > 0) pt.write(rep);
                        gpa.free(rep);
                        saw = true;
                        last_rx_ns = tnow;
                    } else if (n == 0) {
                        eof = true;
                        break;
                    } else {
                        const e = c.__errno_location().*;
                        if (e == c.EINTR) continue;
                        if (e == c.EAGAIN or e == c.EWOULDBLOCK) break;
                        eof = true;
                        break;
                    }
                }
            }
            if (eof) break;
            if (saw and tnow - last_rx_ns >= 180_000_000) break;
            util.sleepMs(3);
        }
    } else {
        term.feed(demoText()) catch return 1;
    }
    if (util.getenv("CRIMSON_TRACE") != null) {
        var dr: usize = 0;
        while (dr < rows) : (dr += 1) {
            const text = term.rowTextAlloc(gpa, term.absTop() + dr) catch continue;
            defer gpa.free(text);
            util.traceFmt("row {d}=[{s}]", .{ dr, std.mem.trim(u8, text, " \t\r\n") });
        }
    }
    const cells = gpa.alloc(u32, cols * rows * 4) catch return 1;
    defer gpa.free(cells);
    @memset(cells, 0);
    buildCellsInto(&term, t, cols, rows, 0, rows, .{}, true, &Search{}, cells);
    const ok = h.render(cells, cols, rows, cw, ch, pad, pad, t.bg.pack(), t.cursor.pack());
    if (!ok) return 1;
    return if (h.savePng(args.screenshot.?)) 0 else 1;
}

// ---------------------------------------------------------------------------
// Interactive mode
// ---------------------------------------------------------------------------

pub fn runInteractive(gpa: std.mem.Allocator, args: Args) u8 {
    var h: Host = undefined;
    const t_boot = util.nowNs();
    const trace_on = util.getenv("CRIMSON_TRACE") != null;
    const fs_test_ms: u64 = if (util.getenv("CRIMSON_TEST_FULLSCREEN_MS")) |v| (std.fmt.parseInt(u64, v, 10) catch 0) else 0;
    const exit_test_ms: u64 = if (util.getenv("CRIMSON_TEST_EXIT_MS")) |v| (std.fmt.parseInt(u64, v, 10) catch 0) else 0;
    var cfg = effectiveConfig(gpa, args);
    const t = theme.themeFor(cfg.mode, cfg.scheme);
    var metrics: [3]u32 = .{ 0, 0, 0 };
    if (!Host.init(&h, gpa, FONT_PX, &metrics)) {
        util.err("crimson: failed to initialize fonts\n");
        return 1;
    }
    defer h.close();
    const cw = metrics[0];
    const ch = metrics[1];
    const baseline = metrics[2];
    cfg = cfg.clamp();
    const cols: usize = @intCast(cfg.cols);
    const view_rows: usize = @intCast(cfg.rows);
    const win_w: u32 = @as(u32, @intCast(cols)) * cw + PAD_X * 2;
    const win_h: u32 = @as(u32, @intCast(view_rows)) * ch + PAD_Y * 2;
    const hidden = util.getenv("CRIMSON_TEST_HIDDEN") != null;
    if (!h.open("Crimson", win_w, win_h, hidden)) {
        util.err("crimson: failed to open native GPU window\n");
        return 1;
    }
    if (trace_on) {
        const open_ms = (util.nowNs() - t_boot) / 1_000_000;
        util.traceFmt("gpu=Vulkan cell={d}x{d} baseline={d} open_ms={d}", .{ cw, ch, baseline, open_ms });
    }

    const control_path_opt = config.controlPathAlloc(gpa) catch null;
    const control_path: []const u8 = if (control_path_opt) |p| p else "";
    defer if (control_path_opt) |p| gpa.free(p);
    _ = config.controlTake(gpa, control_path);

    const cmd_mode = args.cmd != null;
    const no_session = cmd_mode or args.dir != null or util.getenv("CRIMSON_NO_SESSION") != null;
    const session_enabled = !no_session;
    var restored: session.Session = if (session_enabled) session.load(gpa) else .{};
    defer restored.deinit(gpa);
    const initial_bar: usize = if (session_enabled and restored.tabs.items.len > 1) 1 else 0;
    const rows: usize = if (initial_bar == 1 and view_rows > 1) view_rows - 1 else view_rows;

    var app: App = .{
        .gpa = gpa,
        .host = &h,
        .control_path = control_path,
        .theme = t,
        .config = cfg,
        .cols = cols,
        .rows = rows,
        .tab_bar_rows = initial_bar,
        .view_rows = view_rows,
        .cell_w = cw,
        .cell_h = ch,
        .baseline = baseline,
        .queue = .{ .gpa = gpa },
    };
    var active_cfg = cfg;
    if (session_enabled and restored.tabs.items.len > 0) {
        const want = @min(restored.tabs.items.len, MAX_TABS);
        for (restored.tabs.items[0..want]) |cwd| {
            _ = createTab(&app, cwd, null, rows, cols, false) catch false;
        }
        if (restored.active < app.tabs.items.len) app.active = @intCast(restored.active);
    }
    if (app.tabs.items.len == 0) {
        const cwd: []const u8 = if (args.dir) |d| d else "";
        const spawned = createTab(&app, cwd, args.cmd, rows, cols, true) catch false;
        if (!spawned) {
            util.err("crimson: failed to start shell\n");
            disposeApp(&app);
            return 1;
        }
    }
    syncTabBar(&app);
    if (args.demo) {
        app.tabs.items[app.active].term.feed(demoText()) catch {};
        app.dirty = true;
    }
    updateWindowTitle(&app);
    if (trace_on) {
        util.traceFmt("tabs={d} active={d} term_rows={d} view_rows={d}", .{ app.tabs.items.len, app.active, app.rows, view_rows });
    }

    const config_path_opt = config.configPathAlloc(gpa);
    const config_path: []const u8 = if (config_path_opt) |p| p else "";
    defer if (config_path_opt) |p| gpa.free(p);
    var config_ui = config.CfgSession.new(gpa, active_cfg, config_path);
    const cfg_override = args.mode != null or args.scheme != null;
    var config_open = false;
    var cells: ?[]u32 = null;
    defer if (cells) |cs| gpa.free(cs);
    var cfg_cells: ?[]u32 = null;
    defer if (cfg_cells) |cs| gpa.free(cs);
    var events: [64]host_mod.Event = undefined;

    var open = true;
    var first_frame = true;
    var input_dirty = false;
    var has_presented = false;
    var last_present_ns: u64 = 0;
    var cursor_on = true;
    var next_blink_ns: u64 = t_boot + BLINK_NS;
    var close_after_render = false;
    var next_cfg_poll_ns: u64 = t_boot + CONFIG_POLL_NS;
    var fs_stage: u32 = 0;

    while (open) {
        const now = util.nowNs();
        const ctl = config.controlTake(gpa, control_path);
        if (ctl == config.CONTROL_RELOAD) {
            active_cfg = config.configLoad(gpa);
            applyConfigLive(&app, active_cfg);
            if (config_open) config_ui.sync(active_cfg);
            app.dirty = true;
            input_dirty = true;
            if (trace_on) util.traceFmt("config reloaded by command mode={s} scheme={s}", .{ theme.modeName(active_cfg.mode), theme.schemeName(active_cfg.scheme) });
        } else if (ctl == config.CONTROL_OPEN and !config_open) {
            config_open = true;
            config_ui.reset(active_cfg);
            setWindowTitle(&app, "Crimson Config");
            app.tabs.items[app.active].sel.active = false;
            app.tabs.items[app.active].dragging = false;
            app.dirty = true;
            input_dirty = true;
            if (trace_on) util.trace("config overlay opened by CRIMSON_CONTROL_FILE");
        }
        if (exit_test_ms > 0 and now >= t_boot + exit_test_ms * 1_000_000) {
            if (session_enabled) saveAppSession(&app);
            open = false;
            break;
        }
        if (!cfg_override and now >= next_cfg_poll_ns) {
            next_cfg_poll_ns = now + CONFIG_POLL_NS;
            const disk_cfg = config.configLoad(gpa);
            if (!theme.Config.eql(disk_cfg, active_cfg)) {
                active_cfg = disk_cfg;
                applyConfigLive(&app, active_cfg);
                if (config_open) config_ui.sync(active_cfg);
                if (trace_on) util.traceFmt("config hot-reload mode={s} scheme={s}", .{ theme.modeName(active_cfg.mode), theme.schemeName(active_cfg.scheme) });
            }
        }
        if (fs_test_ms > 0) {
            const el = if (now >= t_boot) now - t_boot else 0;
            if (fs_stage == 0 and el >= fs_test_ms * 1_000_000) {
                fs_stage = 1;
                if (trace_on) util.trace("test: fullscreen on");
                h.setFullscreen(true);
            } else if (fs_stage == 1 and el >= fs_test_ms * 2_000_000) {
                fs_stage = 2;
                if (trace_on) util.trace("test: fullscreen off");
                h.setFullscreen(false);
            } else if (fs_stage == 2 and el >= fs_test_ms * 3_000_000) {
                fs_stage = 3;
                if (trace_on) util.trace("test: fullscreen on (2)");
                h.setFullscreen(true);
            }
        }

        // Drain PTY output.
        var got_active = false;
        var batch_chunks: u64 = 0;
        var batch_bytes: u64 = 0;
        while (app.queue.pop()) |chunk| {
            defer if (chunk.data.len > 0) gpa.free(chunk.data);
            const ti_opt = findTab(&app, chunk.tab_id);
            const ti = ti_opt orelse continue;
            if (chunk.eof) {
                if (app.tabs.items.len == 1) {
                    app.tabs.items[ti].exited = true;
                    close_after_render = true;
                    if (session_enabled) {
                        var empty: session.Session = .{};
                        _ = session.save(gpa, empty);
                        empty.deinit(gpa);
                    }
                    app.dirty = true;
                } else {
                    const was_active = ti == app.active;
                    _ = dropTab(&app, ti);
                    if (session_enabled) saveAppSession(&app);
                    if (was_active) {
                        updateWindowTitle(&app);
                        cursor_on = true;
                        next_blink_ns = now + BLINK_NS;
                    }
                    app.dirty = true;
                }
            } else if (chunk.data.len > 0) {
                app.tabs.items[ti].term.feed(chunk.data) catch {};
                drainTabReplies(&app, &app.tabs.items[ti]);
                const old_len = app.tabs.items[ti].title.len;
                var old_title_buf: [128]u8 = undefined;
                const old_title_len = @min(old_len, old_title_buf.len);
                @memcpy(old_title_buf[0..old_title_len], app.tabs.items[ti].title[0..old_title_len]);
                const old_title = old_title_buf[0..old_title_len];
                refreshTabTitle(&app, ti);
                batch_chunks += 1;
                batch_bytes += chunk.data.len;
                if (ti == app.active) {
                    got_active = true;
                } else if (!std.mem.eql(u8, old_title, app.tabs.items[ti].title)) {
                    app.dirty = true;
                }
            }
        }
        if (got_active) {
            if (!config_open) {
                updateWindowTitle(&app);
                cursor_on = true;
                next_blink_ns = now + BLINK_NS;
                app.dirty = true;
            }
            if (trace_on) util.traceFmt("pty batch chunks={d} bytes={d}", .{ batch_chunks, batch_bytes });
        }

        // Cursor blink.
        if (!config_open and now >= next_blink_ns) {
            if (active_cfg.blink) {
                if (app.focused) cursor_on = !cursor_on else cursor_on = true;
                next_blink_ns = now + BLINK_NS;
                app.dirty = true;
            } else {
                if (!cursor_on) {
                    cursor_on = true;
                    app.dirty = true;
                }
                next_blink_ns = now + 1_000_000_000;
            }
        }
        app.cursor_on = cursor_on;

        // Render.
        const need_draw = app.dirty or first_frame or input_dirty or close_after_render;
        const now_frame = util.nowNs();
        const frame_due = first_frame or !has_presented or input_dirty or close_after_render or now_frame >= last_present_ns + FRAME_MIN_NS;
        if (need_draw and frame_due) {
            app.dirty = false;
            first_frame = false;
            input_dirty = false;
            const total_rows = app.rows + app.tab_bar_rows;
            const n4 = app.cols * total_rows * 4;
            if (cells == null or cells.?.len < n4) {
                if (cells) |old| gpa.free(old);
                cells = gpa.alloc(u32, n4) catch null;
            }
            if (cells) |cv| {
                @memset(cv[0..n4], 0);
                const tb0 = util.nowNs();
                if (config_open) {
                    const need_cfg = config.cellsNeeded();
                    if (cfg_cells == null or cfg_cells.?.len < need_cfg) {
                        if (cfg_cells) |old| gpa.free(old);
                        cfg_cells = gpa.alloc(u32, need_cfg) catch null;
                    }
                    if (cfg_cells) |scratch| {
                        @memset(scratch, 0);
                        config_ui.render(scratch, cv, app.cols, total_rows);
                    }
                } else buildCells(&app, cv);
                const render_bg = if (config_open) config.backdrop(app.theme) else app.theme.bg.pack();
                const t0 = util.nowNs();
                const ok = h.render(cv[0..n4], app.cols, total_rows, app.cell_w, app.cell_h, app.pad_x, app.pad_y, render_bg, app.theme.cursor.pack());
                const t1 = util.nowNs();
                if (!ok) app.dirty = true;
                has_presented = true;
                last_present_ns = t1;
                if (trace_on) {
                    const build_us = if (t0 >= tb0) (t0 - tb0) / 1000 else 0;
                    const pres_us = if (t1 >= t0) (t1 - t0) / 1000 else 0;
                    const first_ms = if (t1 >= t_boot) (t1 - t_boot) / 1_000_000 else 0;
                    util.traceFmt("frame build_us={d} render_us={d} ok={d} since_boot_ms={d} cols={d} rows={d} tabs={d}", .{ build_us, pres_us, if (ok) @as(u32, 1) else 0, first_ms, app.cols, app.rows, app.tabs.items.len });
                }
                if (close_after_render) {
                    open = false;
                    break;
                }
            }
        }

        // Wait for input / PTY wake / deadline.
        const now_wait = util.nowNs();
        const still_dirty = app.dirty or first_frame or input_dirty;
        const draw_now = first_frame or !has_presented or input_dirty or now_wait >= last_present_ns + FRAME_MIN_NS;
        var wait_ms0: u64 = 0;
        if (still_dirty and !draw_now) {
            const due_ns = last_present_ns + FRAME_MIN_NS;
            const rem_ns = if (due_ns > now_wait) due_ns - now_wait else 0;
            const ms = (rem_ns + 999_999) / 1_000_000;
            wait_ms0 = if (ms < 1) 1 else ms;
        } else {
            const blink_rem = if (next_blink_ns > now_wait) (next_blink_ns - now_wait + 999_999) / 1_000_000 else 0;
            wait_ms0 = if (blink_rem == 0) 0 else if (blink_rem > MAX_WAIT_MS) MAX_WAIT_MS else blink_rem;
        }
        var poll_ms: u64 = MAX_WAIT_MS;
        if (!cfg_override) {
            const rem = if (next_cfg_poll_ns > now_wait) next_cfg_poll_ns - now_wait else 0;
            poll_ms = (rem + 999_999) / 1_000_000;
        }
        const wait_ms = if (poll_ms < wait_ms0) poll_ms else wait_ms0;
        const count = h.waitEvents(&events, @intCast(wait_ms));

        var ei: usize = 0;
        while (ei < count and open) : (ei += 1) {
            const ev = events[ei];
            if (trace_on) util.traceFmt("ev kind={d} a={d} b={d} c={d} d={d}", .{ ev.kind, ev.a, ev.b, ev.c, ev.d });
            if (ev.kind == host_mod.EV_QUIT) {
                if (session_enabled) saveAppSession(&app);
                open = false;
                break;
            }
            const ev_now = util.nowNs();
            if (ev.kind == host_mod.EV_RESIZE) {
                const w = ev.a;
                const hgt = ev.b;
                const new_cols: usize = if (w > PAD_X * 2) (w - PAD_X * 2) / app.cell_w else 1;
                const new_view: usize = if (hgt > PAD_Y * 2) (hgt - PAD_Y * 2) / app.cell_h else 2;
                const new_rows: usize = if (new_view > app.tab_bar_rows) new_view - app.tab_bar_rows else 1;
                if (new_cols != app.cols or new_rows != app.rows) {
                    app.cols = new_cols;
                    app.rows = new_rows;
                    app.view_rows = new_rows + app.tab_bar_rows;
                    for (app.tabs.items) |*tab| {
                        tab.sel.active = false;
                        tab.dragging = false;
                        tab.term.resize(new_rows, new_cols) catch {};
                        drainTabReplies(&app, tab);
                        tab.pty.resize(new_rows, new_cols);
                    }
                    app.dirty = true;
                    input_dirty = true;
                }
            } else if (ev.kind == host_mod.EV_KEYDOWN) {
                if (config_open) {
                    const act = config_ui.key(ev.a, ev.b, ev.c);
                    if ((act & config.ACT_CHANGED) != 0) {
                        active_cfg = config_ui.config();
                        applyConfigLive(&app, active_cfg);
                        if (trace_on) util.traceFmt("config hot-reload mode={s} scheme={s}", .{ theme.modeName(active_cfg.mode), theme.schemeName(active_cfg.scheme) });
                    }
                    if ((act & config.ACT_CLOSE) != 0) {
                        config_open = false;
                        app.tabs.items[app.active].sel.active = false;
                        app.tabs.items[app.active].dragging = false;
                        app.cursor_on = true;
                        cursor_on = true;
                        next_blink_ns = ev_now + BLINK_NS;
                        updateWindowTitle(&app);
                        app.dirty = true;
                    } else app.dirty = true;
                    input_dirty = true;
                } else {
                    const ctrl = (ev.c & 2) != 0;
                    const shift = (ev.c & 1) != 0;
                    const lower: u32 = if (ev.b >= 'A' and ev.b <= 'Z') ev.b + 32 else ev.b;
                    var handled = false;
                    if (ctrl and shift and ev.a == 0 and lower == 't') {
                        handled = true;
                        if (app.tabs.items.len < MAX_TABS) {
                            const cur_tab = &app.tabs.items[app.active];
                            const raw_cwd = if (cur_tab.term.cwd().len > 0) cur_tab.term.cwd() else cur_tab.cwd;
                            const cwd = cleanCwdAlloc(gpa, raw_cwd) catch null;
                            defer if (cwd) |cw2| gpa.free(cw2);
                            if (createTab(&app, cwd orelse "", null, app.rows, app.cols, true) catch false) {
                                syncTabBar(&app);
                                cmdClear(&app);
                                updateWindowTitle(&app);
                                if (session_enabled) saveAppSession(&app);
                                cursor_on = true;
                                next_blink_ns = ev_now + BLINK_NS;
                                app.dirty = true;
                                input_dirty = true;
                            }
                        }
                    } else if (ctrl and shift and ev.a == 0 and lower == 'w') {
                        handled = true;
                        if (app.tabs.items.len > 1) {
                            _ = dropTab(&app, app.active);
                            updateWindowTitle(&app);
                            if (session_enabled) saveAppSession(&app);
                            cmdClear(&app);
                            cursor_on = true;
                            next_blink_ns = ev_now + BLINK_NS;
                            app.dirty = true;
                            input_dirty = true;
                        } else {
                            if (session_enabled) {
                                var empty: session.Session = .{};
                                _ = session.save(gpa, empty);
                                empty.deinit(gpa);
                            }
                            close_after_render = true;
                            app.dirty = true;
                            input_dirty = true;
                        }
                    } else if (ctrl and ev.a == 2) {
                        handled = true;
                        if (app.tabs.items.len > 1) {
                            const n = app.tabs.items.len;
                            const cur = app.active;
                            app.active = if (shift) (if (cur == 0) n - 1 else cur - 1) else (cur + 1) % n;
                            cmdClear(&app);
                            updateWindowTitle(&app);
                            if (session_enabled) saveAppSession(&app);
                            cursor_on = true;
                            next_blink_ns = ev_now + BLINK_NS;
                            app.dirty = true;
                            input_dirty = true;
                        }
                    } else if (ctrl and shift and ev.a == 0 and lower == 'f') {
                        handled = true;
                        searchToggle(&app);
                        input_dirty = true;
                    }
                    if (!handled) {
                        if (app.tabs.items[app.active].search.active) {
                            _ = searchKey(&app, ev.a, ev.b, ev.c);
                            input_dirty = true;
                        } else {
                            handleKey(&app, ev.a, ev.b, ev.c, ev.d != 0, ev_now);
                            input_dirty = true;
                            if (app.want_config) {
                                app.want_config = false;
                                config_open = true;
                                config_ui.reset(active_cfg);
                                setWindowTitle(&app, "Crimson Config");
                                app.tabs.items[app.active].sel.active = false;
                                app.tabs.items[app.active].dragging = false;
                                app.dirty = true;
                                input_dirty = true;
                                if (trace_on) util.trace("config overlay opened by command");
                            }
                            if (app.want_reload) {
                                app.want_reload = false;
                                active_cfg = config.configLoad(gpa);
                                applyConfigLive(&app, active_cfg);
                                if (config_open) config_ui.sync(active_cfg);
                                app.dirty = true;
                                input_dirty = true;
                                if (trace_on) util.traceFmt("config reloaded by command mode={s} scheme={s}", .{ theme.modeName(active_cfg.mode), theme.schemeName(active_cfg.scheme) });
                            }
                        }
                    }
                }
            } else if (ev.kind == host_mod.EV_TEXT) {
                if (!config_open and ev.text_len > 0) {
                    const txt = ev.text[0..ev.text_len];
                    if (app.tabs.items[app.active].search.active) searchText(&app, txt) else handleText(&app, txt, ev.c);
                    input_dirty = true;
                }
            } else if (ev.kind == host_mod.EV_MOUSEDOWN) {
                const pos = cellAtView(&app, ev.a, ev.b);
                if (config_open) {
                    if (ev.c == 1) {
                        const act = config_ui.mouse(pos.col, pos.view_row, app.cols, app.rows + app.tab_bar_rows);
                        if ((act & config.ACT_CHANGED) != 0) {
                            active_cfg = config_ui.config();
                            applyConfigLive(&app, active_cfg);
                        }
                        app.dirty = true;
                        input_dirty = true;
                    }
                } else if (pos.view_row < app.tab_bar_rows) {
                    if (ev.c == 1) {
                        if (tabIndexAtCol(&app, pos.col)) |ti| {
                            if (ti != app.active) {
                                app.active = ti;
                                cmdClear(&app);
                                updateWindowTitle(&app);
                                if (session_enabled) saveAppSession(&app);
                                cursor_on = true;
                                next_blink_ns = ev_now + BLINK_NS;
                                app.dirty = true;
                                input_dirty = true;
                            }
                        }
                    }
                } else {
                    handleMouseDown(&app, ev.a, ev.b, ev.c, (ev.mods & 2) != 0, ev_now);
                    input_dirty = true;
                }
            } else if (ev.kind == host_mod.EV_MOUSEMOVE) {
                if (!config_open) {
                    handleMouseMove(&app, ev.a, ev.b, ev.c != 0, ev_now);
                    input_dirty = true;
                }
            } else if (ev.kind == host_mod.EV_MOUSEUP) {
                if (!config_open) {
                    handleMouseUp(&app, ev.a, ev.b, ev.c);
                    input_dirty = true;
                }
            } else if (ev.kind == host_mod.EV_WHEEL) {
                if (!config_open) {
                    handleWheel(&app, @bitCast(ev.a), @bitCast(ev.b), ev_now);
                    input_dirty = true;
                }
            } else if (ev.kind == host_mod.EV_FOCUS) {
                app.focused = ev.a != 0;
                if (app.focused) {
                    cursor_on = true;
                    next_blink_ns = ev_now + BLINK_NS;
                } else cursor_on = true;
                app.dirty = true;
            }
        }
    }

    disposeApp(&app);
    util.removeFile(control_path);
    return 0;
}
