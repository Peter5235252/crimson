const std = @import("std");
const util = @import("util.zig");

pub const Session = struct {
    tabs: std.ArrayList([]u8) = .empty,
    active: u64 = 0,

    pub fn deinit(self: *Session, gpa: std.mem.Allocator) void {
        for (self.tabs.items) |p| gpa.free(p);
        self.tabs.deinit(gpa);
    }
};

pub fn pathAlloc(gpa: std.mem.Allocator) ?[]u8 {
    if (util.getenv("CRIMSON_SESSION")) |v| {
        const t = std.mem.trim(u8, v, " \t\r\n");
        if (t.len > 0) return gpa.dupe(u8, t) catch null;
    }
    if (util.getenv("XDG_STATE_HOME")) |x| {
        const t = std.mem.trim(u8, x, " \t\r\n");
        if (t.len > 0) return util.joinAlloc(gpa, t, "crimson/session") catch null;
    }
    if (util.getenv("HOME")) |h| {
        const t = std.mem.trim(u8, h, " \t\r\n");
        if (t.len > 0) return util.joinAlloc(gpa, t, ".local/state/crimson/session") catch null;
    }
    return null;
}

pub fn parse(gpa: std.mem.Allocator, text: []const u8) !Session {
    var s: Session = .{};
    var lines = std.mem.splitScalar(u8, text, '\n');
    while (lines.next()) |raw| {
        const line = std.mem.trim(u8, raw, " \t\r");
        if (line.len == 0 or line[0] == '#') continue;
        if (std.mem.startsWith(u8, line, "active=")) {
            const v = std.mem.trim(u8, line[7..], " \t");
            if (std.fmt.parseInt(u64, v, 10)) |n| s.active = n else |_| {}
        } else if (std.mem.startsWith(u8, line, "tab=")) {
            const p = std.mem.trim(u8, line[4..], " \t");
            if (p.len > 0 and s.tabs.items.len < 8) try s.tabs.append(gpa, try gpa.dupe(u8, p));
        }
    }
    if (s.tabs.items.len > 0 and s.active >= s.tabs.items.len) s.active = s.tabs.items.len - 1;
    return s;
}

pub fn load(gpa: std.mem.Allocator) Session {
    const path = pathAlloc(gpa) orelse return .{};
    defer gpa.free(path);
    const txt = util.readFileAlloc(gpa, path) orelse return .{};
    defer gpa.free(txt);
    return parse(gpa, txt) catch .{};
}

pub fn serializeAlloc(gpa: std.mem.Allocator, s: Session) ![]u8 {
    var out = std.ArrayList(u8).empty;
    errdefer out.deinit(gpa);
    const active_line = try std.fmt.allocPrint(gpa, "active={d}\n", .{s.active});
    defer gpa.free(active_line);
    try out.appendSlice(gpa, active_line);
    for (s.tabs.items) |t| {
        const line = try std.fmt.allocPrint(gpa, "tab={s}\n", .{std.mem.trim(u8, t, " \t\r\n")});
        defer gpa.free(line);
        try out.appendSlice(gpa, line);
    }
    return out.toOwnedSlice(gpa);
}

pub fn save(gpa: std.mem.Allocator, s: Session) bool {
    const path = pathAlloc(gpa) orelse return false;
    defer gpa.free(path);
    const txt = serializeAlloc(gpa, s) catch return false;
    defer gpa.free(txt);
    return util.writeFile(gpa, path, txt);
}
