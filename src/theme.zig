const std = @import("std");

pub const version = "0.3.0";

pub const Rgb = struct {
    r: u8,
    g: u8,
    b: u8,

    pub fn mix(a: Rgb, b: Rgb, t_in: f32) Rgb {
        const t = if (t_in < 0.0) 0.0 else if (t_in > 1.0) 1.0 else t_in;
        const fw: u32 = @intFromFloat(t * 1000.0);
        const inv: u32 = 1000 - fw;
        return .{
            .r = @intCast((@as(u32, a.r) * inv + @as(u32, b.r) * fw) / 1000),
            .g = @intCast((@as(u32, a.g) * inv + @as(u32, b.g) * fw) / 1000),
            .b = @intCast((@as(u32, a.b) * inv + @as(u32, b.b) * fw) / 1000),
        };
    }

    fn linear(c: u8) f32 {
        const x: f32 = @as(f32, @floatFromInt(c)) / 255.0;
        return if (x <= 0.04045) x / 12.92 else std.math.pow(f32, (x + 0.055) / 1.055, 2.4);
    }

    pub fn luminance(c: Rgb) f32 {
        return 0.2126 * linear(c.r) + 0.7152 * linear(c.g) + 0.0722 * linear(c.b);
    }

    pub fn contrast(a: Rgb, b: Rgb) f32 {
        const la = a.luminance();
        const lb = b.luminance();
        const hi = @max(la, lb);
        const lo = @min(la, lb);
        return (hi + 0.05) / (lo + 0.05);
    }

    pub fn pack(c: Rgb) u32 {
        return (@as(u32, c.r) << 16) | (@as(u32, c.g) << 8) | @as(u32, c.b);
    }

    pub fn eql(a: Rgb, b: Rgb) bool {
        return a.r == b.r and a.g == b.g and a.b == b.b;
    }
};

pub const Theme = struct {
    fg: Rgb,
    bg: Rgb,
    cursor: Rgb,
    cursor_text: Rgb,
    selection_bg: Rgb,
    selection_alpha: f32,
    match_bg: Rgb,
    active_match_bg: Rgb,
    link_color: Rgb,
    ansi: [16]Rgb,

    fn cubeLevel(n: u32) u8 {
        return if (n == 0) 0 else @intCast(55 + 40 * n);
    }

    pub fn indexed(t: Theme, idx: u8) Rgb {
        if (idx < 16) return t.ansi[idx];
        if (idx < 232) {
            const n: u32 = @as(u32, idx) - 16;
            return .{
                .r = cubeLevel(n / 36),
                .g = cubeLevel((n / 6) % 6),
                .b = cubeLevel(n % 6),
            };
        }
        const v: u8 = @intCast(8 + (@as(u32, idx) - 232) * 10);
        return .{ .r = v, .g = v, .b = v };
    }

    pub fn resolve(t: Theme, color: Color, fallback: Rgb) Rgb {
        return switch (color) {
            .default => fallback,
            .indexed => |idx| t.indexed(idx),
            .rgb => |c| c,
        };
    }
};

/// Encoded terminal color: 0 = default, tag 1 = indexed, tag 2 = RGB.
pub const Color = union(enum) {
    default,
    indexed: u8,
    rgb: Rgb,
};

pub const CRIMSON = Rgb{ .r = 244, .g = 63, .b = 94 };
pub const GROUND = Rgb{ .r = 14, .g = 10, .b = 11 };
pub const INK = Rgb{ .r = 243, .g = 229, .b = 233 };

pub const Mode = enum { dark, light };
pub const Scheme = enum { crimson, rosewood, ember, ocean, evergreen, amethyst, cobalt, graphite };
pub const Shell = enum { auto, bash, zsh, fish, sh };

pub const Config = struct {
    mode: Mode = .dark,
    scheme: Scheme = .crimson,
    shell: Shell = .auto,
    blink: bool = true,
    scrollback: u64 = 2000,
    cols: u64 = 100,
    rows: u64 = 30,

    pub fn clamp(self: Config) Config {
        var out = self;
        out.cols = std.math.clamp(out.cols, 40, 300);
        if (out.rows < 12) out.rows = 30 else if (out.rows > 100) out.rows = 100;
        out.scrollback = std.math.clamp(out.scrollback, 100, 20000);
        return out;
    }

    pub fn eql(a: Config, b: Config) bool {
        return a.mode == b.mode and a.scheme == b.scheme and a.shell == b.shell and
            a.blink == b.blink and a.scrollback == b.scrollback and a.cols == b.cols and a.rows == b.rows;
    }
};

pub fn modeCount() usize {
    return 2;
}
pub fn schemeCount() usize {
    return 8;
}
pub fn modeAt(i: usize) Mode {
    return if (i == 1) .light else .dark;
}
pub fn schemeAt(i: usize) Scheme {
    return switch (i) {
        1 => .rosewood,
        2 => .ember,
        3 => .ocean,
        4 => .evergreen,
        5 => .amethyst,
        6 => .cobalt,
        7 => .graphite,
        else => .crimson,
    };
}

pub fn modeName(m: Mode) []const u8 {
    return if (m == .dark) "Dark" else "Light";
}
pub fn schemeName(s: Scheme) []const u8 {
    return switch (s) {
        .crimson => "Crimson",
        .rosewood => "Rosewood",
        .ember => "Ember",
        .ocean => "Ocean",
        .evergreen => "Evergreen",
        .amethyst => "Amethyst",
        .cobalt => "Cobalt",
        .graphite => "Graphite",
    };
}
pub fn modeDesc(m: Mode) []const u8 {
    return if (m == .dark) "Near-black ground, soft blush ink" else "Warm ivory ground, burgundy ink";
}
pub fn schemeDesc(s: Scheme) []const u8 {
    return switch (s) {
        .crimson => "Classic crimson",
        .rosewood => "Dusty rose, plum",
        .ember => "Amber and copper",
        .ocean => "Teal and blue",
        .evergreen => "Forest green",
        .amethyst => "Violet, orchid",
        .cobalt => "Royal blue",
        .graphite => "Neutral graphite",
    };
}

pub fn shellCount() usize {
    return 5;
}
pub fn shellAt(i: usize) Shell {
    return switch (i) {
        1 => .bash,
        2 => .zsh,
        3 => .fish,
        4 => .sh,
        else => .auto,
    };
}
pub fn shellName(s: Shell) []const u8 {
    return switch (s) {
        .auto => "Auto",
        .bash => "Bash",
        .zsh => "Zsh",
        .fish => "Fish",
        .sh => "Sh",
    };
}
pub fn shellDesc(s: Shell) []const u8 {
    return switch (s) {
        .auto => "Use parent SHELL or /bin/sh",
        .bash => "GNU Bash",
        .zsh => "Z shell",
        .fish => "Friendly interactive shell",
        .sh => "POSIX shell",
    };
}
pub fn shellKey(s: Shell) []const u8 {
    return switch (s) {
        .auto => "auto",
        .bash => "bash",
        .zsh => "zsh",
        .fish => "fish",
        .sh => "sh",
    };
}
pub fn parseShell(text: []const u8) ?Shell {
    const s = std.mem.trim(u8, text, " \t\r\n");
    if (eqCI(s, "auto")) return .auto;
    if (eqCI(s, "bash")) return .bash;
    if (eqCI(s, "zsh")) return .zsh;
    if (eqCI(s, "fish")) return .fish;
    if (eqCI(s, "sh") or eqCI(s, "posix")) return .sh;
    return null;
}

pub fn scrollbackCount() usize {
    return 4;
}
pub fn scrollbackAt(i: usize) u64 {
    return switch (i) {
        0 => 500,
        1 => 1000,
        3 => 5000,
        else => 2000,
    };
}
pub fn scrollbackIndex(lines: u64) usize {
    return if (lines == 500) 0 else if (lines == 1000) 1 else if (lines == 5000) 3 else 2;
}

pub fn windowCount() usize {
    return 3;
}
pub fn windowCols(i: usize) u64 {
    return switch (i) {
        0 => 84,
        2 => 120,
        else => 100,
    };
}
pub fn windowRows(i: usize) u64 {
    return switch (i) {
        0 => 29,
        2 => 34,
        else => 30,
    };
}
pub fn windowName(i: usize) []const u8 {
    return switch (i) {
        0 => "Compact 84x29",
        2 => "Wide 120x34",
        else => "Standard 100x30",
    };
}
pub fn windowIndex(cols: u64, rows: u64) usize {
    if (cols == 84 and rows == 29) return 0;
    if (cols == 120 and rows == 34) return 2;
    return 1;
}

pub fn eqCI(a: []const u8, b: []const u8) bool {
    if (a.len != b.len) return false;
    for (a, b) |x, y| {
        const lx = if (x >= 'A' and x <= 'Z') x + 32 else x;
        const ly = if (y >= 'A' and y <= 'Z') y + 32 else y;
        if (lx != ly) return false;
    }
    return true;
}

pub fn parseMode(text: []const u8) ?Mode {
    const s = std.mem.trim(u8, text, " \t\r\n");
    if (eqCI(s, "dark")) return .dark;
    if (eqCI(s, "light")) return .light;
    return null;
}

pub fn parseScheme(text: []const u8) ?Scheme {
    const s = std.mem.trim(u8, text, " \t\r\n");
    inline for (@typeInfo(Scheme).@"enum".field_names, 0..) |name, idx| {
        if (eqCI(s, name)) return @fromBackingInt(@intCast(idx));
    }
    return null;
}

pub fn configTextAlloc(gpa: std.mem.Allocator, cfg: Config) ![]u8 {
    return std.fmt.allocPrint(gpa, "mode={s}\nscheme={s}\nshell={s}\nblink={s}\nscrollback={d}\ncols={d}\nrows={d}\n", .{
        if (cfg.mode == .dark) "dark" else "light",
        @tagName(cfg.scheme),
        shellKey(cfg.shell),
        if (cfg.blink) "on" else "off",
        cfg.scrollback,
        cfg.cols,
        cfg.rows,
    });
}

pub fn configParse(text: []const u8) Config {
    var cfg: Config = .{};
    var lines = std.mem.splitScalar(u8, text, '\n');
    while (lines.next()) |raw_line| {
        const line = std.mem.trim(u8, raw_line, " \t\r");
        if (line.len == 0 or line[0] == '#') continue;
        const eq = std.mem.indexOfScalar(u8, line, '=') orelse continue;
        const key = std.mem.trim(u8, line[0..eq], " \t");
        const val = std.mem.trim(u8, line[eq + 1 ..], " \t");
        if (eqCI(key, "mode")) {
            if (parseMode(val)) |m| cfg.mode = m;
        } else if (eqCI(key, "scheme")) {
            if (parseScheme(val)) |s| cfg.scheme = s;
        } else if (eqCI(key, "shell")) {
            if (parseShell(val)) |s| cfg.shell = s;
        } else if (eqCI(key, "blink")) {
            if (eqCI(val, "on") or eqCI(val, "true") or std.mem.eql(u8, val, "1")) cfg.blink = true else if (eqCI(val, "off") or eqCI(val, "false") or std.mem.eql(u8, val, "0")) cfg.blink = false;
        } else if (eqCI(key, "scrollback")) {
            if (std.fmt.parseInt(u64, val, 10)) |n| {
                if (n >= 100 and n <= 20000) cfg.scrollback = n;
            } else |_| {}
        } else if (eqCI(key, "cols")) {
            if (std.fmt.parseInt(u64, val, 10)) |n| {
                if (n >= 40 and n <= 300) cfg.cols = n;
            } else |_| {}
        } else if (eqCI(key, "rows")) {
            if (std.fmt.parseInt(u64, val, 10)) |n| {
                if (n >= 12 and n <= 100) cfg.rows = n;
            } else |_| {}
        }
    }
    return cfg;
}

pub fn crimsonTheme() Theme {
    return .{
        .fg = INK,
        .bg = GROUND,
        .cursor = CRIMSON,
        .cursor_text = GROUND,
        .selection_bg = .{ .r = 92, .g = 22, .b = 48 },
        .selection_alpha = 0.55,
        .match_bg = .{ .r = 58, .g = 22, .b = 32 },
        .active_match_bg = .{ .r = 185, .g = 28, .b = 60 },
        .link_color = .{ .r = 253, .g = 164, .b = 175 },
        .ansi = .{
            .{ .r = 26, .g = 18, .b = 21 },
            .{ .r = 244, .g = 63, .b = 94 },
            .{ .r = 95, .g = 208, .b = 138 },
            .{ .r = 242, .g = 200, .b = 121 },
            .{ .r = 138, .g = 180, .b = 248 },
            .{ .r = 240, .g = 163, .b = 192 },
            .{ .r = 110, .g = 231, .b = 216 },
            .{ .r = 233, .g = 221, .b = 224 },
            .{ .r = 150, .g = 133, .b = 138 },
            .{ .r = 255, .g = 122, .b = 144 },
            .{ .r = 139, .g = 232, .b = 173 },
            .{ .r = 255, .g = 224, .b = 138 },
            .{ .r = 179, .g = 209, .b = 255 },
            .{ .r = 255, .g = 194, .b = 218 },
            .{ .r = 155, .g = 242, .b = 228 },
            .{ .r = 255, .g = 241, .b = 244 },
        },
    };
}

pub fn themeFor(mode: Mode, scheme: Scheme) Theme {
    return switch (mode) {
        .dark => switch (scheme) {
            .crimson => crimsonTheme(),
            .rosewood => Theme{
                .fg = .{ .r = 242, .g = 227, .b = 240 },
                .bg = .{ .r = 14, .g = 10, .b = 14 },
                .cursor = .{ .r = 232, .g = 121, .b = 185 },
                .cursor_text = .{ .r = 14, .g = 10, .b = 14 },
                .selection_bg = .{ .r = 85, .g = 26, .b = 64 },
                .selection_alpha = 0.55,
                .match_bg = .{ .r = 53, .g = 20, .b = 40 },
                .active_match_bg = .{ .r = 190, .g = 45, .b = 133 },
                .link_color = .{ .r = 240, .g = 171, .b = 252 },
                .ansi = .{ .{ .r = 27, .g = 19, .b = 25 }, .{ .r = 244, .g = 114, .b = 182 }, .{ .r = 125, .g = 219, .b = 163 }, .{ .r = 242, .g = 204, .b = 143 }, .{ .r = 165, .g = 180, .b = 252 }, .{ .r = 240, .g = 171, .b = 252 }, .{ .r = 125, .g = 211, .b = 252 }, .{ .r = 237, .g = 224, .b = 236 }, .{ .r = 151, .g = 134, .b = 154 }, .{ .r = 249, .g = 168, .b = 212 }, .{ .r = 167, .g = 243, .b = 208 }, .{ .r = 253, .g = 230, .b = 138 }, .{ .r = 199, .g = 210, .b = 254 }, .{ .r = 245, .g = 208, .b = 254 }, .{ .r = 186, .g = 230, .b = 253 }, .{ .r = 253, .g = 242, .b = 248 } },
            },
            .ember => Theme{
                .fg = .{ .r = 246, .g = 235, .b = 222 },
                .bg = .{ .r = 15, .g = 11, .b = 8 },
                .cursor = .{ .r = 245, .g = 158, .b = 11 },
                .cursor_text = .{ .r = 15, .g = 11, .b = 8 },
                .selection_bg = .{ .r = 90, .g = 46, .b = 16 },
                .selection_alpha = 0.55,
                .match_bg = .{ .r = 58, .g = 36, .b = 18 },
                .active_match_bg = .{ .r = 217, .g = 119, .b = 6 },
                .link_color = .{ .r = 252, .g = 211, .b = 77 },
                .ansi = .{ .{ .r = 27, .g = 21, .b = 16 }, .{ .r = 248, .g = 113, .b = 113 }, .{ .r = 134, .g = 201, .b = 138 }, .{ .r = 251, .g = 191, .b = 36 }, .{ .r = 122, .g = 162, .b = 227 }, .{ .r = 216, .g = 160, .b = 184 }, .{ .r = 108, .g = 199, .b = 192 }, .{ .r = 240, .g = 228, .b = 210 }, .{ .r = 154, .g = 139, .b = 124 }, .{ .r = 252, .g = 165, .b = 165 }, .{ .r = 169, .g = 223, .b = 174 }, .{ .r = 253, .g = 230, .b = 138 }, .{ .r = 168, .g = 196, .b = 245 }, .{ .r = 242, .g = 187, .b = 209 }, .{ .r = 143, .g = 227, .b = 220 }, .{ .r = 255, .g = 247, .b = 237 } },
            },
            .ocean => Theme{
                .fg = .{ .r = 226, .g = 238, .b = 241 },
                .bg = .{ .r = 8, .g = 14, .b = 16 },
                .cursor = .{ .r = 34, .g = 211, .b = 238 },
                .cursor_text = .{ .r = 8, .g = 14, .b = 16 },
                .selection_bg = .{ .r = 14, .g = 61, .b = 71 },
                .selection_alpha = 0.55,
                .match_bg = .{ .r = 12, .g = 42, .b = 49 },
                .active_match_bg = .{ .r = 8, .g = 145, .b = 178 },
                .link_color = .{ .r = 125, .g = 211, .b = 252 },
                .ansi = .{ .{ .r = 16, .g = 25, .b = 28 }, .{ .r = 248, .g = 113, .b = 113 }, .{ .r = 110, .g = 231, .b = 160 }, .{ .r = 253, .g = 230, .b = 138 }, .{ .r = 96, .g = 165, .b = 250 }, .{ .r = 196, .g = 181, .b = 253 }, .{ .r = 34, .g = 211, .b = 238 }, .{ .r = 217, .g = 232, .b = 236 }, .{ .r = 130, .g = 151, .b = 160 }, .{ .r = 252, .g = 165, .b = 165 }, .{ .r = 167, .g = 243, .b = 208 }, .{ .r = 254, .g = 243, .b = 199 }, .{ .r = 147, .g = 197, .b = 253 }, .{ .r = 221, .g = 214, .b = 254 }, .{ .r = 103, .g = 232, .b = 249 }, .{ .r = 240, .g = 249, .b = 255 } },
            },
            .evergreen => Theme{
                .fg = .{ .r = 228, .g = 240, .b = 230 },
                .bg = .{ .r = 10, .g = 16, .b = 12 },
                .cursor = .{ .r = 52, .g = 211, .b = 153 },
                .cursor_text = .{ .r = 10, .g = 16, .b = 12 },
                .selection_bg = .{ .r = 20, .g = 83, .b = 45 },
                .selection_alpha = 0.55,
                .match_bg = .{ .r = 20, .g = 40, .b = 32 },
                .active_match_bg = .{ .r = 22, .g = 163, .b = 74 },
                .link_color = .{ .r = 134, .g = 239, .b = 172 },
                .ansi = .{ .{ .r = 16, .g = 26, .b = 20 }, .{ .r = 248, .g = 113, .b = 113 }, .{ .r = 74, .g = 222, .b = 128 }, .{ .r = 250, .g = 204, .b = 21 }, .{ .r = 96, .g = 165, .b = 250 }, .{ .r = 196, .g = 181, .b = 253 }, .{ .r = 45, .g = 212, .b = 191 }, .{ .r = 220, .g = 238, .b = 222 }, .{ .r = 112, .g = 135, .b = 120 }, .{ .r = 252, .g = 165, .b = 165 }, .{ .r = 134, .g = 239, .b = 172 }, .{ .r = 253, .g = 230, .b = 138 }, .{ .r = 147, .g = 197, .b = 253 }, .{ .r = 221, .g = 214, .b = 254 }, .{ .r = 103, .g = 232, .b = 249 }, .{ .r = 244, .g = 255, .b = 246 } },
            },
            .amethyst => Theme{
                .fg = .{ .r = 237, .g = 231, .b = 246 },
                .bg = .{ .r = 14, .g = 11, .b = 20 },
                .cursor = .{ .r = 192, .g = 132, .b = 252 },
                .cursor_text = .{ .r = 14, .g = 11, .b = 20 },
                .selection_bg = .{ .r = 76, .g = 29, .b = 149 },
                .selection_alpha = 0.55,
                .match_bg = .{ .r = 52, .g = 28, .b = 78 },
                .active_match_bg = .{ .r = 147, .g = 51, .b = 234 },
                .link_color = .{ .r = 216, .g = 180, .b = 254 },
                .ansi = .{ .{ .r = 24, .g = 20, .b = 32 }, .{ .r = 248, .g = 113, .b = 113 }, .{ .r = 110, .g = 231, .b = 160 }, .{ .r = 253, .g = 230, .b = 138 }, .{ .r = 147, .g = 197, .b = 253 }, .{ .r = 216, .g = 180, .b = 254 }, .{ .r = 103, .g = 232, .b = 249 }, .{ .r = 235, .g = 228, .b = 244 }, .{ .r = 140, .g = 128, .b = 155 }, .{ .r = 252, .g = 165, .b = 165 }, .{ .r = 167, .g = 243, .b = 208 }, .{ .r = 254, .g = 240, .b = 138 }, .{ .r = 191, .g = 219, .b = 254 }, .{ .r = 245, .g = 208, .b = 254 }, .{ .r = 165, .g = 243, .b = 252 }, .{ .r = 250, .g = 245, .b = 255 } },
            },
            .cobalt => Theme{
                .fg = .{ .r = 227, .g = 236, .b = 248 },
                .bg = .{ .r = 8, .g = 13, .b = 24 },
                .cursor = .{ .r = 96, .g = 165, .b = 250 },
                .cursor_text = .{ .r = 8, .g = 13, .b = 24 },
                .selection_bg = .{ .r = 30, .g = 58, .b = 138 },
                .selection_alpha = 0.55,
                .match_bg = .{ .r = 20, .g = 37, .b = 74 },
                .active_match_bg = .{ .r = 37, .g = 99, .b = 235 },
                .link_color = .{ .r = 147, .g = 197, .b = 253 },
                .ansi = .{ .{ .r = 17, .g = 24, .b = 38 }, .{ .r = 248, .g = 113, .b = 113 }, .{ .r = 110, .g = 231, .b = 160 }, .{ .r = 253, .g = 230, .b = 138 }, .{ .r = 96, .g = 165, .b = 250 }, .{ .r = 196, .g = 181, .b = 253 }, .{ .r = 103, .g = 232, .b = 249 }, .{ .r = 219, .g = 231, .b = 245 }, .{ .r = 125, .g = 142, .b = 168 }, .{ .r = 252, .g = 165, .b = 165 }, .{ .r = 167, .g = 243, .b = 208 }, .{ .r = 254, .g = 240, .b = 138 }, .{ .r = 147, .g = 197, .b = 253 }, .{ .r = 221, .g = 214, .b = 254 }, .{ .r = 165, .g = 243, .b = 252 }, .{ .r = 240, .g = 247, .b = 255 } },
            },
            .graphite => Theme{
                .fg = .{ .r = 233, .g = 234, .b = 236 },
                .bg = .{ .r = 17, .g = 18, .b = 20 },
                .cursor = .{ .r = 199, .g = 204, .b = 212 },
                .cursor_text = .{ .r = 17, .g = 18, .b = 20 },
                .selection_bg = .{ .r = 63, .g = 68, .b = 77 },
                .selection_alpha = 0.55,
                .match_bg = .{ .r = 42, .g = 46, .b = 52 },
                .active_match_bg = .{ .r = 148, .g = 163, .b = 184 },
                .link_color = .{ .r = 184, .g = 196, .b = 214 },
                .ansi = .{ .{ .r = 28, .g = 30, .b = 34 }, .{ .r = 248, .g = 113, .b = 113 }, .{ .r = 134, .g = 239, .b = 172 }, .{ .r = 253, .g = 230, .b = 138 }, .{ .r = 147, .g = 197, .b = 253 }, .{ .r = 216, .g = 180, .b = 254 }, .{ .r = 103, .g = 232, .b = 249 }, .{ .r = 225, .g = 228, .b = 233 }, .{ .r = 138, .g = 143, .b = 152 }, .{ .r = 252, .g = 165, .b = 165 }, .{ .r = 187, .g = 247, .b = 208 }, .{ .r = 254, .g = 240, .b = 138 }, .{ .r = 191, .g = 219, .b = 254 }, .{ .r = 245, .g = 208, .b = 254 }, .{ .r = 165, .g = 243, .b = 252 }, .{ .r = 250, .g = 250, .b = 252 } },
            },
        },
        .light => switch (scheme) {
            .crimson => Theme{
                .fg = .{ .r = 46, .g = 26, .b = 33 },
                .bg = .{ .r = 251, .g = 244, .b = 246 },
                .cursor = .{ .r = 190, .g = 18, .b = 60 },
                .cursor_text = .{ .r = 251, .g = 244, .b = 246 },
                .selection_bg = .{ .r = 242, .g = 184, .b = 198 },
                .selection_alpha = 0.55,
                .match_bg = .{ .r = 247, .g = 220, .b = 226 },
                .active_match_bg = .{ .r = 225, .g = 29, .b = 72 },
                .link_color = .{ .r = 190, .g = 18, .b = 60 },
                .ansi = .{ .{ .r = 46, .g = 26, .b = 33 }, .{ .r = 190, .g = 18, .b = 60 }, .{ .r = 21, .g = 128, .b = 61 }, .{ .r = 161, .g = 98, .b = 7 }, .{ .r = 29, .g = 78, .b = 216 }, .{ .r = 162, .g = 28, .b = 175 }, .{ .r = 14, .g = 116, .b = 144 }, .{ .r = 229, .g = 216, .b = 220 }, .{ .r = 107, .g = 90, .b = 96 }, .{ .r = 200, .g = 30, .b = 30 }, .{ .r = 22, .g = 101, .b = 52 }, .{ .r = 133, .g = 77, .b = 14 }, .{ .r = 30, .g = 64, .b = 175 }, .{ .r = 134, .g = 25, .b = 143 }, .{ .r = 21, .g = 94, .b = 117 }, .{ .r = 255, .g = 255, .b = 255 } },
            },
            .rosewood => Theme{
                .fg = .{ .r = 43, .g = 25, .b = 45 },
                .bg = .{ .r = 250, .g = 244, .b = 250 },
                .cursor = .{ .r = 162, .g = 28, .b = 107 },
                .cursor_text = .{ .r = 250, .g = 244, .b = 250 },
                .selection_bg = .{ .r = 239, .g = 194, .b = 226 },
                .selection_alpha = 0.55,
                .match_bg = .{ .r = 243, .g = 223, .b = 238 },
                .active_match_bg = .{ .r = 190, .g = 24, .b = 93 },
                .link_color = .{ .r = 162, .g = 28, .b = 175 },
                .ansi = .{ .{ .r = 43, .g = 25, .b = 45 }, .{ .r = 190, .g = 24, .b = 93 }, .{ .r = 21, .g = 128, .b = 61 }, .{ .r = 161, .g = 98, .b = 7 }, .{ .r = 67, .g = 56, .b = 202 }, .{ .r = 162, .g = 28, .b = 175 }, .{ .r = 14, .g = 116, .b = 144 }, .{ .r = 231, .g = 217, .b = 230 }, .{ .r = 109, .g = 90, .b = 109 }, .{ .r = 190, .g = 24, .b = 93 }, .{ .r = 22, .g = 101, .b = 52 }, .{ .r = 133, .g = 77, .b = 14 }, .{ .r = 55, .g = 48, .b = 163 }, .{ .r = 134, .g = 25, .b = 143 }, .{ .r = 21, .g = 94, .b = 117 }, .{ .r = 255, .g = 255, .b = 255 } },
            },
            .ember => Theme{
                .fg = .{ .r = 47, .g = 34, .b = 24 },
                .bg = .{ .r = 251, .g = 246, .b = 238 },
                .cursor = .{ .r = 180, .g = 83, .b = 9 },
                .cursor_text = .{ .r = 251, .g = 246, .b = 238 },
                .selection_bg = .{ .r = 242, .g = 210, .b = 174 },
                .selection_alpha = 0.55,
                .match_bg = .{ .r = 245, .g = 228, .b = 206 },
                .active_match_bg = .{ .r = 194, .g = 65, .b = 12 },
                .link_color = .{ .r = 180, .g = 83, .b = 9 },
                .ansi = .{ .{ .r = 47, .g = 34, .b = 24 }, .{ .r = 185, .g = 28, .b = 28 }, .{ .r = 21, .g = 128, .b = 61 }, .{ .r = 161, .g = 98, .b = 7 }, .{ .r = 29, .g = 78, .b = 216 }, .{ .r = 162, .g = 28, .b = 175 }, .{ .r = 14, .g = 116, .b = 144 }, .{ .r = 232, .g = 220, .b = 203 }, .{ .r = 117, .g = 96, .b = 74 }, .{ .r = 200, .g = 30, .b = 30 }, .{ .r = 22, .g = 101, .b = 52 }, .{ .r = 133, .g = 77, .b = 14 }, .{ .r = 30, .g = 64, .b = 175 }, .{ .r = 134, .g = 25, .b = 143 }, .{ .r = 21, .g = 94, .b = 117 }, .{ .r = 255, .g = 255, .b = 255 } },
            },
            .ocean => Theme{
                .fg = .{ .r = 20, .g = 40, .b = 44 },
                .bg = .{ .r = 242, .g = 249, .b = 250 },
                .cursor = .{ .r = 14, .g = 116, .b = 144 },
                .cursor_text = .{ .r = 242, .g = 249, .b = 250 },
                .selection_bg = .{ .r = 184, .g = 225, .b = 231 },
                .selection_alpha = 0.55,
                .match_bg = .{ .r = 216, .g = 238, .b = 241 },
                .active_match_bg = .{ .r = 8, .g = 145, .b = 178 },
                .link_color = .{ .r = 14, .g = 116, .b = 144 },
                .ansi = .{ .{ .r = 20, .g = 40, .b = 44 }, .{ .r = 190, .g = 18, .b = 60 }, .{ .r = 21, .g = 128, .b = 61 }, .{ .r = 161, .g = 98, .b = 7 }, .{ .r = 29, .g = 78, .b = 216 }, .{ .r = 162, .g = 28, .b = 175 }, .{ .r = 14, .g = 116, .b = 144 }, .{ .r = 211, .g = 227, .b = 230 }, .{ .r = 90, .g = 112, .b = 118 }, .{ .r = 200, .g = 30, .b = 30 }, .{ .r = 22, .g = 101, .b = 52 }, .{ .r = 133, .g = 77, .b = 14 }, .{ .r = 30, .g = 64, .b = 175 }, .{ .r = 134, .g = 25, .b = 143 }, .{ .r = 21, .g = 94, .b = 117 }, .{ .r = 255, .g = 255, .b = 255 } },
            },
            .evergreen => Theme{
                .fg = .{ .r = 22, .g = 40, .b = 28 },
                .bg = .{ .r = 244, .g = 250, .b = 245 },
                .cursor = .{ .r = 22, .g = 101, .b = 52 },
                .cursor_text = .{ .r = 244, .g = 250, .b = 245 },
                .selection_bg = .{ .r = 190, .g = 230, .b = 200 },
                .selection_alpha = 0.55,
                .match_bg = .{ .r = 220, .g = 242, .b = 226 },
                .active_match_bg = .{ .r = 22, .g = 163, .b = 74 },
                .link_color = .{ .r = 22, .g = 101, .b = 52 },
                .ansi = .{ .{ .r = 22, .g = 40, .b = 28 }, .{ .r = 185, .g = 28, .b = 28 }, .{ .r = 21, .g = 128, .b = 61 }, .{ .r = 133, .g = 77, .b = 14 }, .{ .r = 29, .g = 78, .b = 216 }, .{ .r = 162, .g = 28, .b = 175 }, .{ .r = 14, .g = 116, .b = 144 }, .{ .r = 216, .g = 233, .b = 220 }, .{ .r = 94, .g = 114, .b = 100 }, .{ .r = 200, .g = 30, .b = 30 }, .{ .r = 22, .g = 101, .b = 52 }, .{ .r = 133, .g = 77, .b = 14 }, .{ .r = 30, .g = 64, .b = 175 }, .{ .r = 134, .g = 25, .b = 143 }, .{ .r = 21, .g = 94, .b = 117 }, .{ .r = 255, .g = 255, .b = 255 } },
            },
            .amethyst => Theme{
                .fg = .{ .r = 36, .g = 27, .b = 51 },
                .bg = .{ .r = 250, .g = 247, .b = 254 },
                .cursor = .{ .r = 124, .g = 58, .b = 237 },
                .cursor_text = .{ .r = 250, .g = 247, .b = 254 },
                .selection_bg = .{ .r = 221, .g = 204, .b = 247 },
                .selection_alpha = 0.55,
                .match_bg = .{ .r = 240, .g = 232, .b = 252 },
                .active_match_bg = .{ .r = 147, .g = 51, .b = 234 },
                .link_color = .{ .r = 124, .g = 58, .b = 237 },
                .ansi = .{ .{ .r = 36, .g = 27, .b = 51 }, .{ .r = 190, .g = 18, .b = 60 }, .{ .r = 21, .g = 128, .b = 61 }, .{ .r = 161, .g = 98, .b = 7 }, .{ .r = 29, .g = 78, .b = 216 }, .{ .r = 162, .g = 28, .b = 175 }, .{ .r = 14, .g = 116, .b = 144 }, .{ .r = 226, .g = 217, .b = 240 }, .{ .r = 111, .g = 99, .b = 131 }, .{ .r = 200, .g = 30, .b = 30 }, .{ .r = 22, .g = 101, .b = 52 }, .{ .r = 133, .g = 77, .b = 14 }, .{ .r = 30, .g = 64, .b = 175 }, .{ .r = 134, .g = 25, .b = 143 }, .{ .r = 21, .g = 94, .b = 117 }, .{ .r = 255, .g = 255, .b = 255 } },
            },
            .cobalt => Theme{
                .fg = .{ .r = 21, .g = 33, .b = 54 },
                .bg = .{ .r = 243, .g = 247, .b = 253 },
                .cursor = .{ .r = 29, .g = 78, .b = 216 },
                .cursor_text = .{ .r = 243, .g = 247, .b = 253 },
                .selection_bg = .{ .r = 191, .g = 219, .b = 254 },
                .selection_alpha = 0.55,
                .match_bg = .{ .r = 225, .g = 237, .b = 252 },
                .active_match_bg = .{ .r = 37, .g = 99, .b = 235 },
                .link_color = .{ .r = 29, .g = 78, .b = 216 },
                .ansi = .{ .{ .r = 21, .g = 33, .b = 54 }, .{ .r = 190, .g = 18, .b = 60 }, .{ .r = 21, .g = 128, .b = 61 }, .{ .r = 161, .g = 98, .b = 7 }, .{ .r = 29, .g = 78, .b = 216 }, .{ .r = 162, .g = 28, .b = 175 }, .{ .r = 14, .g = 116, .b = 144 }, .{ .r = 217, .g = 226, .b = 240 }, .{ .r = 102, .g = 117, .b = 140 }, .{ .r = 200, .g = 30, .b = 30 }, .{ .r = 22, .g = 101, .b = 52 }, .{ .r = 133, .g = 77, .b = 14 }, .{ .r = 30, .g = 64, .b = 175 }, .{ .r = 134, .g = 25, .b = 143 }, .{ .r = 21, .g = 94, .b = 117 }, .{ .r = 255, .g = 255, .b = 255 } },
            },
            .graphite => Theme{
                .fg = .{ .r = 28, .g = 29, .b = 32 },
                .bg = .{ .r = 247, .g = 247, .b = 248 },
                .cursor = .{ .r = 63, .g = 70, .b = 80 },
                .cursor_text = .{ .r = 247, .g = 247, .b = 248 },
                .selection_bg = .{ .r = 199, .g = 204, .b = 211 },
                .selection_alpha = 0.55,
                .match_bg = .{ .r = 230, .g = 232, .b = 235 },
                .active_match_bg = .{ .r = 71, .g = 85, .b = 105 },
                .link_color = .{ .r = 51, .g = 65, .b = 85 },
                .ansi = .{ .{ .r = 28, .g = 29, .b = 32 }, .{ .r = 185, .g = 28, .b = 28 }, .{ .r = 21, .g = 128, .b = 61 }, .{ .r = 133, .g = 77, .b = 14 }, .{ .r = 29, .g = 78, .b = 216 }, .{ .r = 134, .g = 25, .b = 143 }, .{ .r = 14, .g = 116, .b = 144 }, .{ .r = 226, .g = 228, .b = 232 }, .{ .r = 107, .g = 114, .b = 128 }, .{ .r = 200, .g = 30, .b = 30 }, .{ .r = 22, .g = 101, .b = 52 }, .{ .r = 133, .g = 77, .b = 14 }, .{ .r = 30, .g = 64, .b = 175 }, .{ .r = 134, .g = 25, .b = 143 }, .{ .r = 21, .g = 94, .b = 117 }, .{ .r = 255, .g = 255, .b = 255 } },
            },
        },
    };
}

pub fn tagline() []const u8 {
    return "crimson 0.3.0 — the terminal rewritten in Zig · zero GC · native Vulkan on Linux";
}
