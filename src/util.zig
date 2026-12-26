const std = @import("std");
const c = @import("c");

pub fn getenv(name: []const u8) ?[]const u8 {
    var buf: [128:0]u8 = undefined;
    if (name.len >= buf.len) return null;
    @memcpy(buf[0..name.len], name);
    buf[name.len] = 0;
    const p = c.getenv(&buf);
    if (p == null) return null;
    return std.mem.span(@as([*:0]const u8, @ptrCast(p)));
}

pub fn writeAllFd(fd: c_int, data: []const u8) void {
    var off: usize = 0;
    while (off < data.len) {
        const n = c.write(fd, data.ptr + off, data.len - off);
        if (n <= 0) return;
        off += @intCast(n);
    }
}

pub fn out(data: []const u8) void {
    writeAllFd(1, data);
}
pub fn err(data: []const u8) void {
    writeAllFd(2, data);
}
pub fn trace(msg: []const u8) void {
    out("[crimson] ");
    out(msg);
    out("\n");
}
pub fn traceFmt(comptime fmt: []const u8, args: anytype) void {
    var buf: [512]u8 = undefined;
    const s = std.fmt.bufPrint(&buf, fmt, args) catch return;
    trace(s);
}
pub fn errFmt(comptime fmt: []const u8, args: anytype) void {
    var buf: [512]u8 = undefined;
    const s = std.fmt.bufPrint(&buf, fmt, args) catch return;
    err(s);
}

pub fn dupeZ(gpa: std.mem.Allocator, s: []const u8) ![:0]u8 {
    const b = try gpa.allocSentinel(u8, s.len, 0);
    @memcpy(b[0..s.len], s);
    return b;
}

pub fn readFileAlloc(gpa: std.mem.Allocator, path: []const u8) ?[]u8 {
    const pz = dupeZ(gpa, path) catch return null;
    defer gpa.free(pz);
    const f = c.fopen(pz.ptr, "rb");
    if (f == null) return null;
    defer _ = c.fclose(f);
    _ = c.fseek(f, 0, c.SEEK_END);
    const size = c.ftell(f);
    if (size < 0) return null;
    _ = c.fseek(f, 0, c.SEEK_SET);
    const buf = gpa.alloc(u8, @intCast(size)) catch return null;
    if (size > 0) {
        const got = c.fread(buf.ptr, 1, @intCast(size), f);
        if (got != @as(usize, @intCast(size))) {
            gpa.free(buf);
            return null;
        }
    }
    return buf;
}

pub fn pathDirname(path: []const u8) []const u8 {
    var i = path.len;
    while (i > 0) : (i -= 1) {
        const b = path[i - 1];
        if (b == '/' or b == '\\') {
            if (i == 1) return path[0..1];
            return path[0 .. i - 1];
        }
    }
    return ".";
}

pub fn makeDirs(gpa: std.mem.Allocator, path: []const u8) void {
    if (path.len == 0) return;
    var i: usize = 0;
    var buf: [1024]u8 = undefined;
    while (i <= path.len) : (i += 1) {
        if (i == path.len or path[i] == '/') {
            if (i == 0) continue;
            const n = @min(i, buf.len - 1);
            @memcpy(buf[0..n], path[0..n]);
            buf[n] = 0;
            _ = c.mkdir(&buf, 0o755);
        }
    }
    _ = gpa;
}

pub fn writeFile(gpa: std.mem.Allocator, path: []const u8, data: []const u8) bool {
    const dir = pathDirname(path);
    makeDirs(gpa, dir);
    const pz = dupeZ(gpa, path) catch return false;
    defer gpa.free(pz);
    const f = c.fopen(pz.ptr, "wb");
    if (f == null) return false;
    defer _ = c.fclose(f);
    if (data.len == 0) return true;
    const wrote = c.fwrite(data.ptr, 1, data.len, f);
    return wrote == data.len;
}

pub fn pathExists(path: []const u8) bool {
    var buf: [1024]u8 = undefined;
    if (path.len >= buf.len) return false;
    @memcpy(buf[0..path.len], path);
    buf[path.len] = 0;
    return c.access(&buf, c.F_OK) == 0;
}

pub fn joinAlloc(gpa: std.mem.Allocator, a: []const u8, b: []const u8) ![]u8 {
    if (a.len == 0) return gpa.dupe(u8, b);
    if (a[a.len - 1] == '/') return std.fmt.allocPrint(gpa, "{s}{s}", .{ a, b });
    return std.fmt.allocPrint(gpa, "{s}/{s}", .{ a, b });
}

pub fn nowNs() u64 {
    var ts: c.struct_timespec = undefined;
    _ = c.clock_gettime(c.CLOCK_MONOTONIC, &ts);
    return @as(u64, @intCast(ts.tv_sec)) * 1_000_000_000 + @as(u64, @intCast(ts.tv_nsec));
}

pub fn sleepMs(ms: u64) void {
    _ = c.usleep(@intCast(ms * 1000));
}

pub fn pid() c.pid_t {
    return c.getpid();
}

pub fn removeFile(path: []const u8) void {
    var buf: [1024]u8 = undefined;
    if (path.len >= buf.len) return;
    @memcpy(buf[0..path.len], path);
    buf[path.len] = 0;
    _ = c.unlink(&buf);
}

pub fn openUri(gpa: std.mem.Allocator, uri: []const u8) bool {
    if (uri.len == 0) return false;
    const uz = dupeZ(gpa, uri) catch return false;
    defer gpa.free(uz);
    const child_pid = c.fork();
    if (child_pid < 0) return false;
    if (child_pid == 0) {
        const devnull = c.open("/dev/null", c.O_RDWR);
        if (devnull >= 0) {
            _ = c.dup2(devnull, 0);
            _ = c.dup2(devnull, 1);
            _ = c.dup2(devnull, 2);
        }
        var argv = [_:null]?[*:0]const u8{ "xdg-open", uz.ptr, null };
        _ = c.execvp("xdg-open", @ptrCast(&argv));
        c._exit(127);
    }
    var status: c_int = 0;
    _ = c.waitpid(child_pid, &status, 0);
    return true;
}
