const std = @import("std");
const theme = @import("theme.zig");
const app = @import("app.zig");
const config = @import("config.zig");
const util = @import("util.zig");

fn basename(path: []const u8) []const u8 {
    var i = path.len;
    while (i > 0) : (i -= 1) {
        if (path[i - 1] == '/' or path[i - 1] == '\\') return path[i..];
    }
    return path;
}

pub fn main(init: std.process.Init) u8 {
    const gpa = init.gpa;
    const vec = init.minimal.args.vector;
    const argc = vec.len;
    const argv0: []const u8 = if (argc > 0) std.mem.span(vec[0]) else "crimson";
    const rest_count = if (argc > 1) argc - 1 else 0;
    const args = gpa.alloc([]const u8, rest_count) catch return 1;
    defer gpa.free(args);
    for (0..rest_count) |i| args[i] = std.mem.span(vec[i + 1]);

    const base = basename(argv0);
    if (std.mem.endsWith(u8, base, "crimson-config") or std.mem.endsWith(u8, base, "crimson-config.exe")) {
        return config.runConfigCli(gpa, args);
    }
    if (args.len > 0 and std.mem.eql(u8, args[0], "config")) {
        return config.runConfigCli(gpa, args[1..]);
    }
    const a = app.parseArgs(args);
    if (a.error_msg) |msg| {
        util.err("crimson: ");
        util.err(msg);
        util.err("\n");
        util.err(app.usage());
        return 2;
    }
    if (a.help) {
        util.out(app.usage());
        return 0;
    }
    if (a.version) {
        util.out(theme.tagline());
        util.out("\n");
        return 0;
    }
    if (a.screenshot != null) return app.runScreenshot(gpa, a);
    return app.runInteractive(gpa, a);
}
