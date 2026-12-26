const std = @import("std");
const theme = @import("theme.zig");
const vt = @import("vt.zig");
const config = @import("config.zig");
const session = @import("session.zig");
const util = @import("util.zig");
const app = @import("app.zig");

test "theme palettes keep readable contrast and config round-trips" {
    const cfg = theme.Config{ .mode = .light, .scheme = .amethyst, .shell = .fish, .blink = false, .scrollback = 5000, .cols = 120, .rows = 34 };
    const text = try theme.configTextAlloc(std.testing.allocator, cfg);
    defer std.testing.allocator.free(text);
    try std.testing.expectEqualStrings("mode=light\nscheme=amethyst\nshell=fish\nblink=off\nscrollback=5000\ncols=120\nrows=34\n", text);
    const back = theme.configParse(text);
    try std.testing.expect(theme.Config.eql(cfg, back));
    const def = theme.configParse("mode=blue\nscheme=nope\nshell=invalid\nblink=maybe\nscrollback=5\ncols=999\nrows=1\n");
    try std.testing.expect(theme.Config.eql(def, theme.Config{}));
    inline for (.{ theme.Mode.dark, theme.Mode.light }) |mode| {
        inline for (@typeInfo(theme.Scheme).@"enum".field_names, 0..) |_, idx| {
            const t = theme.themeFor(mode, @fromBackingInt(@intCast(idx)));
            try std.testing.expect(t.fg.contrast(t.bg) >= 7.0);
            try std.testing.expect(t.cursor.contrast(t.bg) >= 4.5);
            try std.testing.expect(t.link_color.contrast(t.bg) >= 4.5);
            try std.testing.expect(t.ansi[1].contrast(t.bg) >= 4.5);
        }
    }
}

test "theme option tables match config presets" {
    try std.testing.expectEqual(@as(u64, 500), theme.scrollbackAt(theme.scrollbackIndex(500)));
    try std.testing.expectEqual(@as(u64, 5000), theme.scrollbackAt(theme.scrollbackIndex(5000)));
    try std.testing.expectEqual(@as(usize, 0), theme.windowIndex(theme.windowCols(0), theme.windowRows(0)));
    try std.testing.expectEqual(@as(usize, 2), theme.windowIndex(120, 34));
    try std.testing.expectEqual(theme.Shell.fish, theme.parseShell(" Fish ").?);
    try std.testing.expectEqual(theme.Scheme.cobalt, theme.parseScheme("COBALT").?);
    try std.testing.expectEqualStrings("84x29", theme.windowName(0)[8..13]);
}

test "vt parses text, sgr, alt screen, queries and scrollback search" {
    const gpa = std.testing.allocator;
    var term = try vt.Terminal.init(gpa, 5, 20, 20);
    defer term.deinit();
    try term.feed("hello \x1b[1;31mred\x1b[0m\r\nline2\r\n\x1b[38;5;46mgreen\x1b[0m");
    const row0 = try term.rowTextAlloc(gpa, term.absTop());
    defer gpa.free(row0);
    try std.testing.expect(std.mem.startsWith(u8, row0, "hello red"));
    try term.feed("\x1b[6n\x1b[c\x1b[18t");
    const replies = term.takeReplies();
    defer gpa.free(replies);
    try std.testing.expect(std.mem.indexOf(u8, replies, "\x1b[") != null);
    try term.feed("\x1b[?1049hALT\x1b[?1049l");
    const row_back = try term.rowTextAlloc(gpa, term.absTop());
    defer gpa.free(row_back);
    try std.testing.expect(std.mem.startsWith(u8, row_back, "hello red"));

    for (0..8) |i| {
        var line: [32]u8 = undefined;
        const s = try std.fmt.bufPrint(&line, "row {d} needle\r\n", .{i});
        try term.feed(s);
    }
    try std.testing.expect(term.scrollbackLen() > 0);
    const matches = try term.searchAll(gpa, "needle", 10);
    defer gpa.free(matches);
    try std.testing.expect(matches.len > 0);
    term.scrollToAbsRow(matches[0].abs_row);
    try term.resize(6, 16);
    try std.testing.expectEqual(@as(usize, 6), term.rows());
    try std.testing.expectEqual(@as(usize, 16), term.cols());
    term.setScrollbackLimit(500);
}

test "vt key encoding uses application cursor mode" {
    const gpa = std.testing.allocator;
    var term = try vt.Terminal.init(gpa, 3, 10, 10);
    defer term.deinit();
    const normal = try term.encodeKey(gpa, .up, false, false, false);
    defer gpa.free(normal);
    try std.testing.expectEqualStrings("\x1b[A", normal);
    try term.feed("\x1b[?1h");
    const app_key = try term.encodeKey(gpa, .up, false, false, false);
    defer gpa.free(app_key);
    try std.testing.expectEqualStrings("\x1bOA", app_key);
}

test "command buffer recognizes open and reload commands" {
    try std.testing.expectEqual(@as(u32, 1), app.cmdConfigAction("crimson-config", false));
    try std.testing.expectEqual(@as(u32, 1), app.cmdConfigAction("  crimson config  ", false));
    try std.testing.expectEqual(@as(u32, 2), app.cmdConfigAction("  crimson-config  RELOAD  ", false));
    try std.testing.expectEqual(@as(u32, 2), app.cmdConfigAction("crimson config reload", false));
    try std.testing.expectEqual(@as(u32, 0), app.cmdConfigAction("crimson-config reload extra", false));
    try std.testing.expectEqual(@as(u32, 0), app.cmdConfigAction("crimson-config", true));
}

test "config ui session saves and navigates pages" {
    const gpa = std.testing.allocator;
    const path = "/tmp/crimson-zig-test-config";
    const path2 = "/tmp/crimson-zig-test-config2";
    util.removeFile(path);
    util.removeFile(path2);
    var sess = config.CfgSession.new(gpa, theme.Config{}, path);
    const a1 = sess.key(8, 0, 0);
    try std.testing.expect((a1 & config.ACT_CHANGED) != 0);
    try std.testing.expect(sess.config().mode == .light);
    const txt = util.readFileAlloc(gpa, path) orelse return error.TestUnexpectedResult;
    defer gpa.free(txt);
    try std.testing.expectEqualStrings("mode=light\nscheme=crimson\nshell=auto\nblink=on\nscrollback=2000\ncols=100\nrows=30\n", txt);

    var sess2 = config.CfgSession.new(gpa, theme.Config{}, path2);
    try std.testing.expectEqual(@as(u32, 0), sess2.key(2, 0, 0));
    const s1 = sess2.key(8, 0, 0);
    try std.testing.expect((s1 & config.ACT_CHANGED) != 0);
    try std.testing.expect(sess2.config().shell == .bash);
    try std.testing.expectEqual(@as(u32, 0), sess2.key(10, 0, 0));
    const s2 = sess2.key(8, 0, 0);
    try std.testing.expect((s2 & config.ACT_CHANGED) != 0 and !sess2.config().blink);
    try std.testing.expectEqual(@as(u32, 0), sess2.key(10, 0, 0));
    const s3 = sess2.key(8, 0, 0);
    try std.testing.expect((s3 & config.ACT_CHANGED) != 0 and sess2.config().scrollback == 5000);
    try std.testing.expectEqual(@as(u32, 0), sess2.key(10, 0, 0));
    const s4 = sess2.key(7, 0, 0);
    try std.testing.expect((s4 & config.ACT_CHANGED) != 0);
    try std.testing.expect(sess2.config().cols == 84 and sess2.config().rows == 29);
    try std.testing.expectEqual(@as(u32, 0), sess2.key(2, 0, 0));
    const s5 = sess2.key(8, 0, 0);
    try std.testing.expect((s5 & config.ACT_CHANGED) != 0 and sess2.config().mode == .light);
    const t2 = util.readFileAlloc(gpa, path2) orelse return error.TestUnexpectedResult;
    defer gpa.free(t2);
    try std.testing.expectEqualStrings("mode=light\nscheme=crimson\nshell=bash\nblink=off\nscrollback=5000\ncols=84\nrows=29\n", t2);

    const closeact = sess2.key(1, 0, 0);
    try std.testing.expect((closeact & config.ACT_CLOSE) != 0);
}

test "config ui mouse selects cards and reset restores defaults" {
    const gpa = std.testing.allocator;
    const path = "/tmp/crimson-zig-test-config3";
    util.removeFile(path);
    var sess = config.CfgSession.new(gpa, theme.Config{}, path);
    // 100 cols -> 84-col overlay at x=8; Ocean card starts at local x=61, y=9.
    const act = sess.mouse(8 + 61 + 2, 9, 100, 30);
    try std.testing.expect((act & config.ACT_CHANGED) != 0);
    try std.testing.expect(sess.config().scheme == .ocean);
    const reset = sess.key(0, 'r', 0);
    try std.testing.expect((reset & config.ACT_CHANGED) != 0);
    try std.testing.expect(theme.Config.eql(sess.config(), theme.Config{}));
}

test "session text round-trips active tab and paths" {
    const gpa = std.testing.allocator;
    var s = try session.parse(gpa, "active=1\ntab=/tmp\ntab=/\n");
    defer s.deinit(gpa);
    try std.testing.expectEqual(@as(u64, 1), s.active);
    try std.testing.expectEqual(@as(usize, 2), s.tabs.items.len);
    const txt = try session.serializeAlloc(gpa, s);
    defer gpa.free(txt);
    try std.testing.expectEqualStrings("active=1\ntab=/tmp\ntab=/\n", txt);
}

test "host offscreen Vulkan render and PNG smoke" {
    const host = @import("host.zig");
    const gpa = std.testing.allocator;
    var h: host.Host = undefined;
    var metrics: [3]u32 = .{ 0, 0, 0 };
    if (!host.Host.init(&h, gpa, 17, &metrics)) return error.SkipZigTest;
    defer h.close();
    if (!h.openCapture(200, 100)) return error.SkipZigTest;
    const cells = try gpa.alloc(u32, 10 * 4 * 4);
    defer gpa.free(cells);
    @memset(cells, 0);
    for (0..10 * 4) |i| {
        cells[i * 4] = 'A';
        cells[i * 4 + 1] = 0xFFFFFF;
    }
    try std.testing.expect(h.render(cells, 10, 4, metrics[0], metrics[1], 4, 4, 0, 0xFF0000));
    try std.testing.expect(h.savePng("/tmp/crimson-zig-smoke.png"));
}
