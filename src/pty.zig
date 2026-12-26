const std = @import("std");
const c = @import("c");
const theme = @import("theme.zig");
const util = @import("util.zig");

pub const Pty = struct {
    master: c_int,
    pid: c.pid_t,
    closed: bool = false,

    pub fn write(self: *Pty, bytes: []const u8) void {
        if (self.closed) return;
        var off: usize = 0;
        var spins: u32 = 0;
        while (off < bytes.len and spins < 400) : (spins += 1) {
            const n = c.write(self.master, bytes.ptr + off, bytes.len - off);
            if (n > 0) {
                off += @intCast(n);
                spins = 0;
                continue;
            }
            const err = c.__errno_location().*;
            if (err == c.EINTR) continue;
            if (err == c.EAGAIN or err == c.EWOULDBLOCK) {
                var pfd: [1]c.struct_pollfd = .{.{ .fd = self.master, .events = c.POLLOUT, .revents = 0 }};
                _ = c.poll(&pfd, 1, 20);
                continue;
            }
            break;
        }
    }

    pub fn resize(self: *Pty, rows: u64, cols: u64) void {
        if (self.closed) return;
        var ws: c.struct_winsize = .{
            .ws_row = @intCast(@min(rows, 65535)),
            .ws_col = @intCast(@min(cols, 65535)),
            .ws_xpixel = 0,
            .ws_ypixel = 0,
        };
        _ = c.ioctl(self.master, c.TIOCSWINSZ, &ws);
    }

    pub fn close(self: *Pty) void {
        if (self.closed) return;
        self.closed = true;
        _ = c.kill(self.pid, c.SIGHUP);
        _ = c.close(self.master);
        var status: c_int = 0;
        _ = c.kill(self.pid, c.SIGTERM);
        var spins: u32 = 0;
        while (spins < 20) : (spins += 1) {
            const r = c.waitpid(self.pid, &status, c.WNOHANG);
            if (r == self.pid or r < 0) return;
            _ = c.usleep(5000);
        }
        _ = c.kill(self.pid, c.SIGKILL);
        _ = c.waitpid(self.pid, &status, 0);
    }
};

pub fn resolveShell(choice: theme.Shell) []const u8 {
    const parent_opt = util.getenv("SHELL");
    const parent: []const u8 = if (parent_opt) |p| (if (p.len > 0) p else "/bin/sh") else "/bin/sh";
    return switch (choice) {
        .auto => if (util.pathExists(parent)) parent else "/bin/sh",
        .bash => if (util.pathExists("/bin/bash")) "/bin/bash" else if (util.pathExists("/usr/bin/bash")) "/usr/bin/bash" else parent,
        .zsh => if (util.pathExists("/bin/zsh")) "/bin/zsh" else if (util.pathExists("/usr/bin/zsh")) "/usr/bin/zsh" else parent,
        .fish => if (util.pathExists("/usr/bin/fish")) "/usr/bin/fish" else if (util.pathExists("/bin/fish")) "/bin/fish" else parent,
        .sh => if (util.pathExists("/bin/sh")) "/bin/sh" else if (util.pathExists("/usr/bin/sh")) "/usr/bin/sh" else "/bin/sh",
    };
}

fn keyMatches(entry: []const u8, key: []const u8) bool {
    return entry.len >= key.len + 1 and std.mem.eql(u8, entry[0..key.len], key) and entry[key.len] == '=';
}

pub fn spawn(gpa: std.mem.Allocator, cwd: []const u8, command: ?[]const u8, rows: u64, cols: u64, choice: theme.Shell, control_path: []const u8) !Pty {
    const shell = resolveShell(choice);
    const shell_z = try util.dupeZ(gpa, shell);
    defer gpa.free(shell_z);
    const cmd_z: ?[:0]u8 = if (command) |cmd| try util.dupeZ(gpa, cmd) else null;
    defer if (cmd_z) |z| gpa.free(z);
    const cwd_z: ?[:0]u8 = if (cwd.len > 0) try util.dupeZ(gpa, cwd) else null;
    defer if (cwd_z) |z| gpa.free(z);

    var env_list: std.ArrayList([:0]u8) = .empty;
    defer {
        for (env_list.items) |e| gpa.free(e);
        env_list.deinit(gpa);
    }
    // Inherit parent environment, replacing Crimson-specific entries.
    var i: usize = 0;
    while (c.environ[i] != null) : (i += 1) {
        const entry = std.mem.span(@as([*:0]const u8, @ptrCast(c.environ[i])));
        if (keyMatches(entry, "TERM") or keyMatches(entry, "COLORTERM") or keyMatches(entry, "SHELL") or keyMatches(entry, "CRIMSON_CONTROL_FILE")) continue;
        try env_list.append(gpa, try util.dupeZ(gpa, entry));
    }
    try env_list.append(gpa, try std.fmt.allocPrintSentinel(gpa, "TERM=xterm-256color", .{}, 0));
    try env_list.append(gpa, try std.fmt.allocPrintSentinel(gpa, "COLORTERM=truecolor", .{}, 0));
    try env_list.append(gpa, try std.fmt.allocPrintSentinel(gpa, "SHELL={s}", .{shell}, 0));
    if (control_path.len > 0) {
        try env_list.append(gpa, try std.fmt.allocPrintSentinel(gpa, "CRIMSON_CONTROL_FILE={s}", .{control_path}, 0));
    }
    var envp = try gpa.alloc([*c]u8, env_list.items.len + 1);
    defer gpa.free(envp);
    for (env_list.items, 0..) |e, idx| envp[idx] = @ptrCast(e.ptr);
    envp[env_list.items.len] = @ptrFromInt(0);

    var argv: [4][*c]u8 = .{ @ptrCast(shell_z.ptr), @ptrFromInt(0), @ptrFromInt(0), @ptrFromInt(0) };
    if (cmd_z) |z| {
        argv[1] = @ptrCast(@constCast("-c"));
        argv[2] = @ptrCast(z.ptr);
    }

    var master: c_int = 0;
    var ws: c.struct_winsize = .{
        .ws_row = @intCast(@min(rows, 65535)),
        .ws_col = @intCast(@min(cols, 65535)),
        .ws_xpixel = 0,
        .ws_ypixel = 0,
    };
    const pid = c.forkpty(&master, null, null, &ws);
    if (pid < 0) return error.SpawnFailed;
    if (pid == 0) {
        if (cwd_z) |z| {
            if (c.chdir(z.ptr) != 0) {}
        }
        _ = c.execve(shell_z.ptr, @ptrCast(&argv), @ptrCast(envp.ptr));
        c._exit(127);
    }
    const flags = c.fcntl(master, c.F_GETFL, @as(c_int, 0));
    _ = c.fcntl(master, c.F_SETFL, @as(c_int, flags | c.O_NONBLOCK));
    return .{ .master = master, .pid = pid };
}
