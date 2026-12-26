use std::fmt;

#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug, Default)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }
    pub fn mix(self, other: Rgb, t: f32) -> Rgb {
        let t = t.clamp(0.0, 1.0);
        let fw = (t * 1000.0) as u32;
        let inv = 1000 - fw;
        Rgb {
            r: ((self.r as u32 * inv + other.r as u32 * fw) / 1000) as u8,
            g: ((self.g as u32 * inv + other.g as u32 * fw) / 1000) as u8,
            b: ((self.b as u32 * inv + other.b as u32 * fw) / 1000) as u8,
        }
    }
    fn linear(c: u8) -> f32 {
        let x = c as f32 / 255.0;
        if x <= 0.04045 {
            x / 12.92
        } else {
            ((x + 0.055) / 1.055).powf(2.4)
        }
    }
    pub fn luminance(self) -> f32 {
        0.2126 * Self::linear(self.r)
            + 0.7152 * Self::linear(self.g)
            + 0.0722 * Self::linear(self.b)
    }
    pub fn contrast(self, other: Rgb) -> f32 {
        let la = self.luminance();
        let lb = other.luminance();
        let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
        (hi + 0.05) / (lo + 0.05)
    }
    pub fn pack(self) -> u32 {
        ((self.r as u32) << 16) | ((self.g as u32) << 8) | self.b as u32
    }
}

#[derive(Copy, Clone, Debug)]
pub struct Theme {
    pub fg: Rgb,
    pub bg: Rgb,
    pub cursor: Rgb,
    pub cursor_text: Rgb,
    pub selection_bg: Rgb,
    pub selection_alpha: f32,
    pub match_bg: Rgb,
    pub active_match_bg: Rgb,
    pub link_color: Rgb,
    pub ansi: [Rgb; 16],
}

impl Theme {
    fn cube_level(n: u32) -> u8 {
        if n == 0 { 0 } else { (55 + 40 * n) as u8 }
    }
    pub fn indexed(&self, idx: u8) -> Rgb {
        if idx < 16 {
            self.ansi[idx as usize]
        } else if idx < 232 {
            let n = idx as u32 - 16;
            Rgb {
                r: Self::cube_level(n / 36),
                g: Self::cube_level((n / 6) % 6),
                b: Self::cube_level(n % 6),
            }
        } else {
            let v = (8 + (idx as u32 - 232) * 10) as u8;
            Rgb::new(v, v, v)
        }
    }
}

pub const CRIMSON: Rgb = Rgb::new(244, 63, 94);
pub const GROUND: Rgb = Rgb::new(14, 10, 11);
pub const INK: Rgb = Rgb::new(243, 229, 233);

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Mode {
    Dark,
    Light,
}
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Scheme {
    Crimson,
    Rosewood,
    Ember,
    Ocean,
    Evergreen,
    Amethyst,
    Cobalt,
    Graphite,
}
impl Scheme {
    pub const ALL: [Scheme; 8] = [
        Scheme::Crimson,
        Scheme::Rosewood,
        Scheme::Ember,
        Scheme::Ocean,
        Scheme::Evergreen,
        Scheme::Amethyst,
        Scheme::Cobalt,
        Scheme::Graphite,
    ];
}
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Shell {
    Auto,
    Bash,
    Zsh,
    Fish,
    Sh,
}
impl Shell {
    pub const ALL: [Shell; 5] = [Shell::Auto, Shell::Bash, Shell::Zsh, Shell::Fish, Shell::Sh];
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct Config {
    pub mode: Mode,
    pub scheme: Scheme,
    pub shell: Shell,
    pub blink: bool,
    pub scrollback: u64,
    pub cols: u64,
    pub rows: u64,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            mode: Mode::Dark,
            scheme: Scheme::Crimson,
            shell: Shell::Auto,
            blink: true,
            scrollback: 2000,
            cols: 100,
            rows: 30,
        }
    }
}

impl Config {
    pub fn clamp(self) -> Config {
        let mut out = self;
        out.cols = out.cols.clamp(40, 300);
        if out.rows < 12 {
            out.rows = 30;
        } else if out.rows > 100 {
            out.rows = 100;
        }
        out.scrollback = out.scrollback.clamp(100, 20000);
        out
    }
}

pub fn mode_count() -> usize {
    2
}
pub fn scheme_count() -> usize {
    8
}
pub fn mode_at(i: usize) -> Mode {
    if i == 1 { Mode::Light } else { Mode::Dark }
}
pub fn scheme_at(i: usize) -> Scheme {
    Scheme::ALL.get(i).copied().unwrap_or(Scheme::Crimson)
}
pub fn mode_name(mode: Mode) -> &'static str {
    match mode {
        Mode::Dark => "Dark",
        Mode::Light => "Light",
    }
}
pub fn scheme_name(scheme: Scheme) -> &'static str {
    match scheme {
        Scheme::Crimson => "Crimson",
        Scheme::Rosewood => "Rosewood",
        Scheme::Ember => "Ember",
        Scheme::Ocean => "Ocean",
        Scheme::Evergreen => "Evergreen",
        Scheme::Amethyst => "Amethyst",
        Scheme::Cobalt => "Cobalt",
        Scheme::Graphite => "Graphite",
    }
}
pub fn mode_desc(mode: Mode) -> &'static str {
    match mode {
        Mode::Dark => "Near-black ground, soft blush ink",
        Mode::Light => "Warm ivory ground, burgundy ink",
    }
}
pub fn scheme_desc(scheme: Scheme) -> &'static str {
    match scheme {
        Scheme::Crimson => "Classic crimson",
        Scheme::Rosewood => "Dusty rose, plum",
        Scheme::Ember => "Amber and copper",
        Scheme::Ocean => "Teal and blue",
        Scheme::Evergreen => "Forest green",
        Scheme::Amethyst => "Violet, orchid",
        Scheme::Cobalt => "Royal blue",
        Scheme::Graphite => "Neutral graphite",
    }
}
pub fn shell_count() -> usize {
    5
}
pub fn shell_at(i: usize) -> Shell {
    Shell::ALL.get(i).copied().unwrap_or(Shell::Auto)
}
pub fn shell_name(shell: Shell) -> &'static str {
    match shell {
        Shell::Auto => "Auto",
        Shell::Bash => "Bash",
        Shell::Zsh => "Zsh",
        Shell::Fish => "Fish",
        Shell::Sh => "Sh",
    }
}
pub fn shell_desc(shell: Shell) -> &'static str {
    match shell {
        Shell::Auto => "Use parent SHELL or /bin/sh",
        Shell::Bash => "GNU Bash",
        Shell::Zsh => "Z shell",
        Shell::Fish => "Friendly interactive shell",
        Shell::Sh => "POSIX shell",
    }
}
pub fn shell_key(shell: Shell) -> &'static str {
    match shell {
        Shell::Auto => "auto",
        Shell::Bash => "bash",
        Shell::Zsh => "zsh",
        Shell::Fish => "fish",
        Shell::Sh => "sh",
    }
}
pub fn parse_shell(text: &str) -> Option<Shell> {
    let s = text.trim();
    if s.eq_ignore_ascii_case("auto") {
        Some(Shell::Auto)
    } else if s.eq_ignore_ascii_case("bash") {
        Some(Shell::Bash)
    } else if s.eq_ignore_ascii_case("zsh") {
        Some(Shell::Zsh)
    } else if s.eq_ignore_ascii_case("fish") {
        Some(Shell::Fish)
    } else if s.eq_ignore_ascii_case("sh") || s.eq_ignore_ascii_case("posix") {
        Some(Shell::Sh)
    } else {
        None
    }
}
pub fn scrollback_count() -> usize {
    4
}
pub fn scrollback_at(i: usize) -> u64 {
    match i {
        0 => 500,
        1 => 1000,
        3 => 5000,
        _ => 2000,
    }
}
pub fn scrollback_index(lines: u64) -> usize {
    match lines {
        500 => 0,
        1000 => 1,
        5000 => 3,
        _ => 2,
    }
}
pub fn window_count() -> usize {
    3
}
pub fn window_cols(i: usize) -> u64 {
    match i {
        0 => 84,
        2 => 120,
        _ => 100,
    }
}
pub fn window_rows(i: usize) -> u64 {
    match i {
        0 => 29,
        2 => 34,
        _ => 30,
    }
}
pub fn window_name(i: usize) -> &'static str {
    match i {
        0 => "Compact 84x29",
        2 => "Wide 120x34",
        _ => "Standard 100x30",
    }
}
pub fn window_index(cols: u64, rows: u64) -> usize {
    if cols == 84 && rows == 29 {
        0
    } else if cols == 120 && rows == 34 {
        2
    } else {
        1
    }
}
pub fn parse_mode(text: &str) -> Option<Mode> {
    let s = text.trim();
    if s.eq_ignore_ascii_case("dark") {
        Some(Mode::Dark)
    } else if s.eq_ignore_ascii_case("light") {
        Some(Mode::Light)
    } else {
        None
    }
}
pub fn parse_scheme(text: &str) -> Option<Scheme> {
    let s = text.trim();
    Scheme::ALL
        .into_iter()
        .find(|&sc| s.eq_ignore_ascii_case(scheme_name(sc)))
}
pub fn config_text(cfg: Config) -> String {
    format!(
        "mode={}\nscheme={}\nshell={}\nblink={}\nscrollback={}\ncols={}\nrows={}\n",
        if cfg.mode == Mode::Dark {
            "dark"
        } else {
            "light"
        },
        scheme_name(cfg.scheme).to_ascii_lowercase(),
        shell_key(cfg.shell),
        if cfg.blink { "on" } else { "off" },
        cfg.scrollback,
        cfg.cols,
        cfg.rows
    )
}
pub fn config_parse(text: &str) -> Config {
    let mut cfg = Config::default();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, val)) = line.split_once('=') else {
            continue;
        };
        let (key, val) = (key.trim(), val.trim());
        if key.eq_ignore_ascii_case("mode") {
            if let Some(m) = parse_mode(val) {
                cfg.mode = m;
            }
        } else if key.eq_ignore_ascii_case("scheme") {
            if let Some(s) = parse_scheme(val) {
                cfg.scheme = s;
            }
        } else if key.eq_ignore_ascii_case("shell") {
            if let Some(s) = parse_shell(val) {
                cfg.shell = s;
            }
        } else if key.eq_ignore_ascii_case("blink") {
            if val.eq_ignore_ascii_case("on") || val.eq_ignore_ascii_case("true") || val == "1" {
                cfg.blink = true;
            } else if val.eq_ignore_ascii_case("off")
                || val.eq_ignore_ascii_case("false")
                || val == "0"
            {
                cfg.blink = false;
            }
        } else if key.eq_ignore_ascii_case("scrollback") {
            if let Ok(n) = val.parse::<u64>()
                && (100..=20000).contains(&n)
            {
                cfg.scrollback = n;
            }
        } else if key.eq_ignore_ascii_case("cols") {
            if let Ok(n) = val.parse::<u64>()
                && (40..=300).contains(&n)
            {
                cfg.cols = n;
            }
        } else if key.eq_ignore_ascii_case("rows")
            && let Ok(n) = val.parse::<u64>()
            && (12..=100).contains(&n)
        {
            cfg.rows = n;
        }
    }
    cfg
}
pub fn crimson_theme() -> Theme {
    Theme {
        fg: INK,
        bg: GROUND,
        cursor: CRIMSON,
        cursor_text: GROUND,
        selection_bg: Rgb::new(92, 22, 48),
        selection_alpha: 0.55,
        match_bg: Rgb::new(58, 22, 32),
        active_match_bg: Rgb::new(185, 28, 60),
        link_color: Rgb::new(253, 164, 175),
        ansi: [
            Rgb::new(26, 18, 21),
            Rgb::new(244, 63, 94),
            Rgb::new(95, 208, 138),
            Rgb::new(242, 200, 121),
            Rgb::new(138, 180, 248),
            Rgb::new(240, 163, 192),
            Rgb::new(110, 231, 216),
            Rgb::new(233, 221, 224),
            Rgb::new(150, 133, 138),
            Rgb::new(255, 122, 144),
            Rgb::new(139, 232, 173),
            Rgb::new(255, 224, 138),
            Rgb::new(179, 209, 255),
            Rgb::new(255, 194, 218),
            Rgb::new(155, 242, 228),
            Rgb::new(255, 241, 244),
        ],
    }
}
pub fn theme_for(mode: Mode, scheme: Scheme) -> Theme {
    match mode {
        Mode::Dark => match scheme {
            Scheme::Crimson => crimson_theme(),
            Scheme::Rosewood => Theme {
                fg: Rgb {
                    r: 242,
                    g: 227,
                    b: 240,
                },
                bg: Rgb {
                    r: 14,
                    g: 10,
                    b: 14,
                },
                cursor: Rgb {
                    r: 232,
                    g: 121,
                    b: 185,
                },
                cursor_text: Rgb {
                    r: 14,
                    g: 10,
                    b: 14,
                },
                selection_bg: Rgb {
                    r: 85,
                    g: 26,
                    b: 64,
                },
                selection_alpha: 0.55,
                match_bg: Rgb {
                    r: 53,
                    g: 20,
                    b: 40,
                },
                active_match_bg: Rgb {
                    r: 190,
                    g: 45,
                    b: 133,
                },
                link_color: Rgb {
                    r: 240,
                    g: 171,
                    b: 252,
                },
                ansi: [
                    Rgb {
                        r: 27,
                        g: 19,
                        b: 25,
                    },
                    Rgb {
                        r: 244,
                        g: 114,
                        b: 182,
                    },
                    Rgb {
                        r: 125,
                        g: 219,
                        b: 163,
                    },
                    Rgb {
                        r: 242,
                        g: 204,
                        b: 143,
                    },
                    Rgb {
                        r: 165,
                        g: 180,
                        b: 252,
                    },
                    Rgb {
                        r: 240,
                        g: 171,
                        b: 252,
                    },
                    Rgb {
                        r: 125,
                        g: 211,
                        b: 252,
                    },
                    Rgb {
                        r: 237,
                        g: 224,
                        b: 236,
                    },
                    Rgb {
                        r: 151,
                        g: 134,
                        b: 154,
                    },
                    Rgb {
                        r: 249,
                        g: 168,
                        b: 212,
                    },
                    Rgb {
                        r: 167,
                        g: 243,
                        b: 208,
                    },
                    Rgb {
                        r: 253,
                        g: 230,
                        b: 138,
                    },
                    Rgb {
                        r: 199,
                        g: 210,
                        b: 254,
                    },
                    Rgb {
                        r: 245,
                        g: 208,
                        b: 254,
                    },
                    Rgb {
                        r: 186,
                        g: 230,
                        b: 253,
                    },
                    Rgb {
                        r: 253,
                        g: 242,
                        b: 248,
                    },
                ],
            },
            Scheme::Ember => Theme {
                fg: Rgb {
                    r: 246,
                    g: 235,
                    b: 222,
                },
                bg: Rgb { r: 15, g: 11, b: 8 },
                cursor: Rgb {
                    r: 245,
                    g: 158,
                    b: 11,
                },
                cursor_text: Rgb { r: 15, g: 11, b: 8 },
                selection_bg: Rgb {
                    r: 90,
                    g: 46,
                    b: 16,
                },
                selection_alpha: 0.55,
                match_bg: Rgb {
                    r: 58,
                    g: 36,
                    b: 18,
                },
                active_match_bg: Rgb {
                    r: 217,
                    g: 119,
                    b: 6,
                },
                link_color: Rgb {
                    r: 252,
                    g: 211,
                    b: 77,
                },
                ansi: [
                    Rgb {
                        r: 27,
                        g: 21,
                        b: 16,
                    },
                    Rgb {
                        r: 248,
                        g: 113,
                        b: 113,
                    },
                    Rgb {
                        r: 134,
                        g: 201,
                        b: 138,
                    },
                    Rgb {
                        r: 251,
                        g: 191,
                        b: 36,
                    },
                    Rgb {
                        r: 122,
                        g: 162,
                        b: 227,
                    },
                    Rgb {
                        r: 216,
                        g: 160,
                        b: 184,
                    },
                    Rgb {
                        r: 108,
                        g: 199,
                        b: 192,
                    },
                    Rgb {
                        r: 240,
                        g: 228,
                        b: 210,
                    },
                    Rgb {
                        r: 154,
                        g: 139,
                        b: 124,
                    },
                    Rgb {
                        r: 252,
                        g: 165,
                        b: 165,
                    },
                    Rgb {
                        r: 169,
                        g: 223,
                        b: 174,
                    },
                    Rgb {
                        r: 253,
                        g: 230,
                        b: 138,
                    },
                    Rgb {
                        r: 168,
                        g: 196,
                        b: 245,
                    },
                    Rgb {
                        r: 242,
                        g: 187,
                        b: 209,
                    },
                    Rgb {
                        r: 143,
                        g: 227,
                        b: 220,
                    },
                    Rgb {
                        r: 255,
                        g: 247,
                        b: 237,
                    },
                ],
            },
            Scheme::Ocean => Theme {
                fg: Rgb {
                    r: 226,
                    g: 238,
                    b: 241,
                },
                bg: Rgb { r: 8, g: 14, b: 16 },
                cursor: Rgb {
                    r: 34,
                    g: 211,
                    b: 238,
                },
                cursor_text: Rgb { r: 8, g: 14, b: 16 },
                selection_bg: Rgb {
                    r: 14,
                    g: 61,
                    b: 71,
                },
                selection_alpha: 0.55,
                match_bg: Rgb {
                    r: 12,
                    g: 42,
                    b: 49,
                },
                active_match_bg: Rgb {
                    r: 8,
                    g: 145,
                    b: 178,
                },
                link_color: Rgb {
                    r: 125,
                    g: 211,
                    b: 252,
                },
                ansi: [
                    Rgb {
                        r: 16,
                        g: 25,
                        b: 28,
                    },
                    Rgb {
                        r: 248,
                        g: 113,
                        b: 113,
                    },
                    Rgb {
                        r: 110,
                        g: 231,
                        b: 160,
                    },
                    Rgb {
                        r: 253,
                        g: 230,
                        b: 138,
                    },
                    Rgb {
                        r: 96,
                        g: 165,
                        b: 250,
                    },
                    Rgb {
                        r: 196,
                        g: 181,
                        b: 253,
                    },
                    Rgb {
                        r: 34,
                        g: 211,
                        b: 238,
                    },
                    Rgb {
                        r: 217,
                        g: 232,
                        b: 236,
                    },
                    Rgb {
                        r: 130,
                        g: 151,
                        b: 160,
                    },
                    Rgb {
                        r: 252,
                        g: 165,
                        b: 165,
                    },
                    Rgb {
                        r: 167,
                        g: 243,
                        b: 208,
                    },
                    Rgb {
                        r: 254,
                        g: 243,
                        b: 199,
                    },
                    Rgb {
                        r: 147,
                        g: 197,
                        b: 253,
                    },
                    Rgb {
                        r: 221,
                        g: 214,
                        b: 254,
                    },
                    Rgb {
                        r: 103,
                        g: 232,
                        b: 249,
                    },
                    Rgb {
                        r: 240,
                        g: 249,
                        b: 255,
                    },
                ],
            },
            Scheme::Evergreen => Theme {
                fg: Rgb {
                    r: 228,
                    g: 240,
                    b: 230,
                },
                bg: Rgb {
                    r: 10,
                    g: 16,
                    b: 12,
                },
                cursor: Rgb {
                    r: 52,
                    g: 211,
                    b: 153,
                },
                cursor_text: Rgb {
                    r: 10,
                    g: 16,
                    b: 12,
                },
                selection_bg: Rgb {
                    r: 20,
                    g: 83,
                    b: 45,
                },
                selection_alpha: 0.55,
                match_bg: Rgb {
                    r: 20,
                    g: 40,
                    b: 32,
                },
                active_match_bg: Rgb {
                    r: 22,
                    g: 163,
                    b: 74,
                },
                link_color: Rgb {
                    r: 134,
                    g: 239,
                    b: 172,
                },
                ansi: [
                    Rgb {
                        r: 16,
                        g: 26,
                        b: 20,
                    },
                    Rgb {
                        r: 248,
                        g: 113,
                        b: 113,
                    },
                    Rgb {
                        r: 74,
                        g: 222,
                        b: 128,
                    },
                    Rgb {
                        r: 250,
                        g: 204,
                        b: 21,
                    },
                    Rgb {
                        r: 96,
                        g: 165,
                        b: 250,
                    },
                    Rgb {
                        r: 196,
                        g: 181,
                        b: 253,
                    },
                    Rgb {
                        r: 45,
                        g: 212,
                        b: 191,
                    },
                    Rgb {
                        r: 220,
                        g: 238,
                        b: 222,
                    },
                    Rgb {
                        r: 112,
                        g: 135,
                        b: 120,
                    },
                    Rgb {
                        r: 252,
                        g: 165,
                        b: 165,
                    },
                    Rgb {
                        r: 134,
                        g: 239,
                        b: 172,
                    },
                    Rgb {
                        r: 253,
                        g: 230,
                        b: 138,
                    },
                    Rgb {
                        r: 147,
                        g: 197,
                        b: 253,
                    },
                    Rgb {
                        r: 221,
                        g: 214,
                        b: 254,
                    },
                    Rgb {
                        r: 103,
                        g: 232,
                        b: 249,
                    },
                    Rgb {
                        r: 244,
                        g: 255,
                        b: 246,
                    },
                ],
            },
            Scheme::Amethyst => Theme {
                fg: Rgb {
                    r: 237,
                    g: 231,
                    b: 246,
                },
                bg: Rgb {
                    r: 14,
                    g: 11,
                    b: 20,
                },
                cursor: Rgb {
                    r: 192,
                    g: 132,
                    b: 252,
                },
                cursor_text: Rgb {
                    r: 14,
                    g: 11,
                    b: 20,
                },
                selection_bg: Rgb {
                    r: 76,
                    g: 29,
                    b: 149,
                },
                selection_alpha: 0.55,
                match_bg: Rgb {
                    r: 52,
                    g: 28,
                    b: 78,
                },
                active_match_bg: Rgb {
                    r: 147,
                    g: 51,
                    b: 234,
                },
                link_color: Rgb {
                    r: 216,
                    g: 180,
                    b: 254,
                },
                ansi: [
                    Rgb {
                        r: 24,
                        g: 20,
                        b: 32,
                    },
                    Rgb {
                        r: 248,
                        g: 113,
                        b: 113,
                    },
                    Rgb {
                        r: 110,
                        g: 231,
                        b: 160,
                    },
                    Rgb {
                        r: 253,
                        g: 230,
                        b: 138,
                    },
                    Rgb {
                        r: 147,
                        g: 197,
                        b: 253,
                    },
                    Rgb {
                        r: 216,
                        g: 180,
                        b: 254,
                    },
                    Rgb {
                        r: 103,
                        g: 232,
                        b: 249,
                    },
                    Rgb {
                        r: 235,
                        g: 228,
                        b: 244,
                    },
                    Rgb {
                        r: 140,
                        g: 128,
                        b: 155,
                    },
                    Rgb {
                        r: 252,
                        g: 165,
                        b: 165,
                    },
                    Rgb {
                        r: 167,
                        g: 243,
                        b: 208,
                    },
                    Rgb {
                        r: 254,
                        g: 240,
                        b: 138,
                    },
                    Rgb {
                        r: 191,
                        g: 219,
                        b: 254,
                    },
                    Rgb {
                        r: 245,
                        g: 208,
                        b: 254,
                    },
                    Rgb {
                        r: 165,
                        g: 243,
                        b: 252,
                    },
                    Rgb {
                        r: 250,
                        g: 245,
                        b: 255,
                    },
                ],
            },
            Scheme::Cobalt => Theme {
                fg: Rgb {
                    r: 227,
                    g: 236,
                    b: 248,
                },
                bg: Rgb { r: 8, g: 13, b: 24 },
                cursor: Rgb {
                    r: 96,
                    g: 165,
                    b: 250,
                },
                cursor_text: Rgb { r: 8, g: 13, b: 24 },
                selection_bg: Rgb {
                    r: 30,
                    g: 58,
                    b: 138,
                },
                selection_alpha: 0.55,
                match_bg: Rgb {
                    r: 20,
                    g: 37,
                    b: 74,
                },
                active_match_bg: Rgb {
                    r: 37,
                    g: 99,
                    b: 235,
                },
                link_color: Rgb {
                    r: 147,
                    g: 197,
                    b: 253,
                },
                ansi: [
                    Rgb {
                        r: 17,
                        g: 24,
                        b: 38,
                    },
                    Rgb {
                        r: 248,
                        g: 113,
                        b: 113,
                    },
                    Rgb {
                        r: 110,
                        g: 231,
                        b: 160,
                    },
                    Rgb {
                        r: 253,
                        g: 230,
                        b: 138,
                    },
                    Rgb {
                        r: 96,
                        g: 165,
                        b: 250,
                    },
                    Rgb {
                        r: 196,
                        g: 181,
                        b: 253,
                    },
                    Rgb {
                        r: 103,
                        g: 232,
                        b: 249,
                    },
                    Rgb {
                        r: 219,
                        g: 231,
                        b: 245,
                    },
                    Rgb {
                        r: 125,
                        g: 142,
                        b: 168,
                    },
                    Rgb {
                        r: 252,
                        g: 165,
                        b: 165,
                    },
                    Rgb {
                        r: 167,
                        g: 243,
                        b: 208,
                    },
                    Rgb {
                        r: 254,
                        g: 240,
                        b: 138,
                    },
                    Rgb {
                        r: 147,
                        g: 197,
                        b: 253,
                    },
                    Rgb {
                        r: 221,
                        g: 214,
                        b: 254,
                    },
                    Rgb {
                        r: 165,
                        g: 243,
                        b: 252,
                    },
                    Rgb {
                        r: 240,
                        g: 247,
                        b: 255,
                    },
                ],
            },
            Scheme::Graphite => Theme {
                fg: Rgb {
                    r: 233,
                    g: 234,
                    b: 236,
                },
                bg: Rgb {
                    r: 17,
                    g: 18,
                    b: 20,
                },
                cursor: Rgb {
                    r: 199,
                    g: 204,
                    b: 212,
                },
                cursor_text: Rgb {
                    r: 17,
                    g: 18,
                    b: 20,
                },
                selection_bg: Rgb {
                    r: 63,
                    g: 68,
                    b: 77,
                },
                selection_alpha: 0.55,
                match_bg: Rgb {
                    r: 42,
                    g: 46,
                    b: 52,
                },
                active_match_bg: Rgb {
                    r: 148,
                    g: 163,
                    b: 184,
                },
                link_color: Rgb {
                    r: 184,
                    g: 196,
                    b: 214,
                },
                ansi: [
                    Rgb {
                        r: 28,
                        g: 30,
                        b: 34,
                    },
                    Rgb {
                        r: 248,
                        g: 113,
                        b: 113,
                    },
                    Rgb {
                        r: 134,
                        g: 239,
                        b: 172,
                    },
                    Rgb {
                        r: 253,
                        g: 230,
                        b: 138,
                    },
                    Rgb {
                        r: 147,
                        g: 197,
                        b: 253,
                    },
                    Rgb {
                        r: 216,
                        g: 180,
                        b: 254,
                    },
                    Rgb {
                        r: 103,
                        g: 232,
                        b: 249,
                    },
                    Rgb {
                        r: 225,
                        g: 228,
                        b: 233,
                    },
                    Rgb {
                        r: 138,
                        g: 143,
                        b: 152,
                    },
                    Rgb {
                        r: 252,
                        g: 165,
                        b: 165,
                    },
                    Rgb {
                        r: 187,
                        g: 247,
                        b: 208,
                    },
                    Rgb {
                        r: 254,
                        g: 240,
                        b: 138,
                    },
                    Rgb {
                        r: 191,
                        g: 219,
                        b: 254,
                    },
                    Rgb {
                        r: 245,
                        g: 208,
                        b: 254,
                    },
                    Rgb {
                        r: 165,
                        g: 243,
                        b: 252,
                    },
                    Rgb {
                        r: 250,
                        g: 250,
                        b: 252,
                    },
                ],
            },
        },
        Mode::Light => match scheme {
            Scheme::Crimson => Theme {
                fg: Rgb {
                    r: 46,
                    g: 26,
                    b: 33,
                },
                bg: Rgb {
                    r: 251,
                    g: 244,
                    b: 246,
                },
                cursor: Rgb {
                    r: 190,
                    g: 18,
                    b: 60,
                },
                cursor_text: Rgb {
                    r: 251,
                    g: 244,
                    b: 246,
                },
                selection_bg: Rgb {
                    r: 242,
                    g: 184,
                    b: 198,
                },
                selection_alpha: 0.55,
                match_bg: Rgb {
                    r: 247,
                    g: 220,
                    b: 226,
                },
                active_match_bg: Rgb {
                    r: 225,
                    g: 29,
                    b: 72,
                },
                link_color: Rgb {
                    r: 190,
                    g: 18,
                    b: 60,
                },
                ansi: [
                    Rgb {
                        r: 46,
                        g: 26,
                        b: 33,
                    },
                    Rgb {
                        r: 190,
                        g: 18,
                        b: 60,
                    },
                    Rgb {
                        r: 21,
                        g: 128,
                        b: 61,
                    },
                    Rgb {
                        r: 161,
                        g: 98,
                        b: 7,
                    },
                    Rgb {
                        r: 29,
                        g: 78,
                        b: 216,
                    },
                    Rgb {
                        r: 162,
                        g: 28,
                        b: 175,
                    },
                    Rgb {
                        r: 14,
                        g: 116,
                        b: 144,
                    },
                    Rgb {
                        r: 229,
                        g: 216,
                        b: 220,
                    },
                    Rgb {
                        r: 107,
                        g: 90,
                        b: 96,
                    },
                    Rgb {
                        r: 200,
                        g: 30,
                        b: 30,
                    },
                    Rgb {
                        r: 22,
                        g: 101,
                        b: 52,
                    },
                    Rgb {
                        r: 133,
                        g: 77,
                        b: 14,
                    },
                    Rgb {
                        r: 30,
                        g: 64,
                        b: 175,
                    },
                    Rgb {
                        r: 134,
                        g: 25,
                        b: 143,
                    },
                    Rgb {
                        r: 21,
                        g: 94,
                        b: 117,
                    },
                    Rgb {
                        r: 255,
                        g: 255,
                        b: 255,
                    },
                ],
            },
            Scheme::Rosewood => Theme {
                fg: Rgb {
                    r: 43,
                    g: 25,
                    b: 45,
                },
                bg: Rgb {
                    r: 250,
                    g: 244,
                    b: 250,
                },
                cursor: Rgb {
                    r: 162,
                    g: 28,
                    b: 107,
                },
                cursor_text: Rgb {
                    r: 250,
                    g: 244,
                    b: 250,
                },
                selection_bg: Rgb {
                    r: 239,
                    g: 194,
                    b: 226,
                },
                selection_alpha: 0.55,
                match_bg: Rgb {
                    r: 243,
                    g: 223,
                    b: 238,
                },
                active_match_bg: Rgb {
                    r: 190,
                    g: 24,
                    b: 93,
                },
                link_color: Rgb {
                    r: 162,
                    g: 28,
                    b: 175,
                },
                ansi: [
                    Rgb {
                        r: 43,
                        g: 25,
                        b: 45,
                    },
                    Rgb {
                        r: 190,
                        g: 24,
                        b: 93,
                    },
                    Rgb {
                        r: 21,
                        g: 128,
                        b: 61,
                    },
                    Rgb {
                        r: 161,
                        g: 98,
                        b: 7,
                    },
                    Rgb {
                        r: 67,
                        g: 56,
                        b: 202,
                    },
                    Rgb {
                        r: 162,
                        g: 28,
                        b: 175,
                    },
                    Rgb {
                        r: 14,
                        g: 116,
                        b: 144,
                    },
                    Rgb {
                        r: 231,
                        g: 217,
                        b: 230,
                    },
                    Rgb {
                        r: 109,
                        g: 90,
                        b: 109,
                    },
                    Rgb {
                        r: 190,
                        g: 24,
                        b: 93,
                    },
                    Rgb {
                        r: 22,
                        g: 101,
                        b: 52,
                    },
                    Rgb {
                        r: 133,
                        g: 77,
                        b: 14,
                    },
                    Rgb {
                        r: 55,
                        g: 48,
                        b: 163,
                    },
                    Rgb {
                        r: 134,
                        g: 25,
                        b: 143,
                    },
                    Rgb {
                        r: 21,
                        g: 94,
                        b: 117,
                    },
                    Rgb {
                        r: 255,
                        g: 255,
                        b: 255,
                    },
                ],
            },
            Scheme::Ember => Theme {
                fg: Rgb {
                    r: 47,
                    g: 34,
                    b: 24,
                },
                bg: Rgb {
                    r: 251,
                    g: 246,
                    b: 238,
                },
                cursor: Rgb {
                    r: 180,
                    g: 83,
                    b: 9,
                },
                cursor_text: Rgb {
                    r: 251,
                    g: 246,
                    b: 238,
                },
                selection_bg: Rgb {
                    r: 242,
                    g: 210,
                    b: 174,
                },
                selection_alpha: 0.55,
                match_bg: Rgb {
                    r: 245,
                    g: 228,
                    b: 206,
                },
                active_match_bg: Rgb {
                    r: 194,
                    g: 65,
                    b: 12,
                },
                link_color: Rgb {
                    r: 180,
                    g: 83,
                    b: 9,
                },
                ansi: [
                    Rgb {
                        r: 47,
                        g: 34,
                        b: 24,
                    },
                    Rgb {
                        r: 185,
                        g: 28,
                        b: 28,
                    },
                    Rgb {
                        r: 21,
                        g: 128,
                        b: 61,
                    },
                    Rgb {
                        r: 161,
                        g: 98,
                        b: 7,
                    },
                    Rgb {
                        r: 29,
                        g: 78,
                        b: 216,
                    },
                    Rgb {
                        r: 162,
                        g: 28,
                        b: 175,
                    },
                    Rgb {
                        r: 14,
                        g: 116,
                        b: 144,
                    },
                    Rgb {
                        r: 232,
                        g: 220,
                        b: 203,
                    },
                    Rgb {
                        r: 117,
                        g: 96,
                        b: 74,
                    },
                    Rgb {
                        r: 200,
                        g: 30,
                        b: 30,
                    },
                    Rgb {
                        r: 22,
                        g: 101,
                        b: 52,
                    },
                    Rgb {
                        r: 133,
                        g: 77,
                        b: 14,
                    },
                    Rgb {
                        r: 30,
                        g: 64,
                        b: 175,
                    },
                    Rgb {
                        r: 134,
                        g: 25,
                        b: 143,
                    },
                    Rgb {
                        r: 21,
                        g: 94,
                        b: 117,
                    },
                    Rgb {
                        r: 255,
                        g: 255,
                        b: 255,
                    },
                ],
            },
            Scheme::Ocean => Theme {
                fg: Rgb {
                    r: 20,
                    g: 40,
                    b: 44,
                },
                bg: Rgb {
                    r: 242,
                    g: 249,
                    b: 250,
                },
                cursor: Rgb {
                    r: 14,
                    g: 116,
                    b: 144,
                },
                cursor_text: Rgb {
                    r: 242,
                    g: 249,
                    b: 250,
                },
                selection_bg: Rgb {
                    r: 184,
                    g: 225,
                    b: 231,
                },
                selection_alpha: 0.55,
                match_bg: Rgb {
                    r: 216,
                    g: 238,
                    b: 241,
                },
                active_match_bg: Rgb {
                    r: 8,
                    g: 145,
                    b: 178,
                },
                link_color: Rgb {
                    r: 14,
                    g: 116,
                    b: 144,
                },
                ansi: [
                    Rgb {
                        r: 20,
                        g: 40,
                        b: 44,
                    },
                    Rgb {
                        r: 190,
                        g: 18,
                        b: 60,
                    },
                    Rgb {
                        r: 21,
                        g: 128,
                        b: 61,
                    },
                    Rgb {
                        r: 161,
                        g: 98,
                        b: 7,
                    },
                    Rgb {
                        r: 29,
                        g: 78,
                        b: 216,
                    },
                    Rgb {
                        r: 162,
                        g: 28,
                        b: 175,
                    },
                    Rgb {
                        r: 14,
                        g: 116,
                        b: 144,
                    },
                    Rgb {
                        r: 211,
                        g: 227,
                        b: 230,
                    },
                    Rgb {
                        r: 90,
                        g: 112,
                        b: 118,
                    },
                    Rgb {
                        r: 200,
                        g: 30,
                        b: 30,
                    },
                    Rgb {
                        r: 22,
                        g: 101,
                        b: 52,
                    },
                    Rgb {
                        r: 133,
                        g: 77,
                        b: 14,
                    },
                    Rgb {
                        r: 30,
                        g: 64,
                        b: 175,
                    },
                    Rgb {
                        r: 134,
                        g: 25,
                        b: 143,
                    },
                    Rgb {
                        r: 21,
                        g: 94,
                        b: 117,
                    },
                    Rgb {
                        r: 255,
                        g: 255,
                        b: 255,
                    },
                ],
            },
            Scheme::Evergreen => Theme {
                fg: Rgb {
                    r: 22,
                    g: 40,
                    b: 28,
                },
                bg: Rgb {
                    r: 244,
                    g: 250,
                    b: 245,
                },
                cursor: Rgb {
                    r: 22,
                    g: 101,
                    b: 52,
                },
                cursor_text: Rgb {
                    r: 244,
                    g: 250,
                    b: 245,
                },
                selection_bg: Rgb {
                    r: 190,
                    g: 230,
                    b: 200,
                },
                selection_alpha: 0.55,
                match_bg: Rgb {
                    r: 220,
                    g: 242,
                    b: 226,
                },
                active_match_bg: Rgb {
                    r: 22,
                    g: 163,
                    b: 74,
                },
                link_color: Rgb {
                    r: 22,
                    g: 101,
                    b: 52,
                },
                ansi: [
                    Rgb {
                        r: 22,
                        g: 40,
                        b: 28,
                    },
                    Rgb {
                        r: 185,
                        g: 28,
                        b: 28,
                    },
                    Rgb {
                        r: 21,
                        g: 128,
                        b: 61,
                    },
                    Rgb {
                        r: 133,
                        g: 77,
                        b: 14,
                    },
                    Rgb {
                        r: 29,
                        g: 78,
                        b: 216,
                    },
                    Rgb {
                        r: 162,
                        g: 28,
                        b: 175,
                    },
                    Rgb {
                        r: 14,
                        g: 116,
                        b: 144,
                    },
                    Rgb {
                        r: 216,
                        g: 233,
                        b: 220,
                    },
                    Rgb {
                        r: 94,
                        g: 114,
                        b: 100,
                    },
                    Rgb {
                        r: 200,
                        g: 30,
                        b: 30,
                    },
                    Rgb {
                        r: 22,
                        g: 101,
                        b: 52,
                    },
                    Rgb {
                        r: 133,
                        g: 77,
                        b: 14,
                    },
                    Rgb {
                        r: 30,
                        g: 64,
                        b: 175,
                    },
                    Rgb {
                        r: 134,
                        g: 25,
                        b: 143,
                    },
                    Rgb {
                        r: 21,
                        g: 94,
                        b: 117,
                    },
                    Rgb {
                        r: 255,
                        g: 255,
                        b: 255,
                    },
                ],
            },
            Scheme::Amethyst => Theme {
                fg: Rgb {
                    r: 36,
                    g: 27,
                    b: 51,
                },
                bg: Rgb {
                    r: 250,
                    g: 247,
                    b: 254,
                },
                cursor: Rgb {
                    r: 124,
                    g: 58,
                    b: 237,
                },
                cursor_text: Rgb {
                    r: 250,
                    g: 247,
                    b: 254,
                },
                selection_bg: Rgb {
                    r: 221,
                    g: 204,
                    b: 247,
                },
                selection_alpha: 0.55,
                match_bg: Rgb {
                    r: 240,
                    g: 232,
                    b: 252,
                },
                active_match_bg: Rgb {
                    r: 147,
                    g: 51,
                    b: 234,
                },
                link_color: Rgb {
                    r: 124,
                    g: 58,
                    b: 237,
                },
                ansi: [
                    Rgb {
                        r: 36,
                        g: 27,
                        b: 51,
                    },
                    Rgb {
                        r: 190,
                        g: 18,
                        b: 60,
                    },
                    Rgb {
                        r: 21,
                        g: 128,
                        b: 61,
                    },
                    Rgb {
                        r: 161,
                        g: 98,
                        b: 7,
                    },
                    Rgb {
                        r: 29,
                        g: 78,
                        b: 216,
                    },
                    Rgb {
                        r: 162,
                        g: 28,
                        b: 175,
                    },
                    Rgb {
                        r: 14,
                        g: 116,
                        b: 144,
                    },
                    Rgb {
                        r: 226,
                        g: 217,
                        b: 240,
                    },
                    Rgb {
                        r: 111,
                        g: 99,
                        b: 131,
                    },
                    Rgb {
                        r: 200,
                        g: 30,
                        b: 30,
                    },
                    Rgb {
                        r: 22,
                        g: 101,
                        b: 52,
                    },
                    Rgb {
                        r: 133,
                        g: 77,
                        b: 14,
                    },
                    Rgb {
                        r: 30,
                        g: 64,
                        b: 175,
                    },
                    Rgb {
                        r: 134,
                        g: 25,
                        b: 143,
                    },
                    Rgb {
                        r: 21,
                        g: 94,
                        b: 117,
                    },
                    Rgb {
                        r: 255,
                        g: 255,
                        b: 255,
                    },
                ],
            },
            Scheme::Cobalt => Theme {
                fg: Rgb {
                    r: 21,
                    g: 33,
                    b: 54,
                },
                bg: Rgb {
                    r: 243,
                    g: 247,
                    b: 253,
                },
                cursor: Rgb {
                    r: 29,
                    g: 78,
                    b: 216,
                },
                cursor_text: Rgb {
                    r: 243,
                    g: 247,
                    b: 253,
                },
                selection_bg: Rgb {
                    r: 191,
                    g: 219,
                    b: 254,
                },
                selection_alpha: 0.55,
                match_bg: Rgb {
                    r: 225,
                    g: 237,
                    b: 252,
                },
                active_match_bg: Rgb {
                    r: 37,
                    g: 99,
                    b: 235,
                },
                link_color: Rgb {
                    r: 29,
                    g: 78,
                    b: 216,
                },
                ansi: [
                    Rgb {
                        r: 21,
                        g: 33,
                        b: 54,
                    },
                    Rgb {
                        r: 190,
                        g: 18,
                        b: 60,
                    },
                    Rgb {
                        r: 21,
                        g: 128,
                        b: 61,
                    },
                    Rgb {
                        r: 161,
                        g: 98,
                        b: 7,
                    },
                    Rgb {
                        r: 29,
                        g: 78,
                        b: 216,
                    },
                    Rgb {
                        r: 162,
                        g: 28,
                        b: 175,
                    },
                    Rgb {
                        r: 14,
                        g: 116,
                        b: 144,
                    },
                    Rgb {
                        r: 217,
                        g: 226,
                        b: 240,
                    },
                    Rgb {
                        r: 102,
                        g: 117,
                        b: 140,
                    },
                    Rgb {
                        r: 200,
                        g: 30,
                        b: 30,
                    },
                    Rgb {
                        r: 22,
                        g: 101,
                        b: 52,
                    },
                    Rgb {
                        r: 133,
                        g: 77,
                        b: 14,
                    },
                    Rgb {
                        r: 30,
                        g: 64,
                        b: 175,
                    },
                    Rgb {
                        r: 134,
                        g: 25,
                        b: 143,
                    },
                    Rgb {
                        r: 21,
                        g: 94,
                        b: 117,
                    },
                    Rgb {
                        r: 255,
                        g: 255,
                        b: 255,
                    },
                ],
            },
            Scheme::Graphite => Theme {
                fg: Rgb {
                    r: 28,
                    g: 29,
                    b: 32,
                },
                bg: Rgb {
                    r: 247,
                    g: 247,
                    b: 248,
                },
                cursor: Rgb {
                    r: 63,
                    g: 70,
                    b: 80,
                },
                cursor_text: Rgb {
                    r: 247,
                    g: 247,
                    b: 248,
                },
                selection_bg: Rgb {
                    r: 199,
                    g: 204,
                    b: 211,
                },
                selection_alpha: 0.55,
                match_bg: Rgb {
                    r: 230,
                    g: 232,
                    b: 235,
                },
                active_match_bg: Rgb {
                    r: 71,
                    g: 85,
                    b: 105,
                },
                link_color: Rgb {
                    r: 51,
                    g: 65,
                    b: 85,
                },
                ansi: [
                    Rgb {
                        r: 28,
                        g: 29,
                        b: 32,
                    },
                    Rgb {
                        r: 185,
                        g: 28,
                        b: 28,
                    },
                    Rgb {
                        r: 21,
                        g: 128,
                        b: 61,
                    },
                    Rgb {
                        r: 133,
                        g: 77,
                        b: 14,
                    },
                    Rgb {
                        r: 29,
                        g: 78,
                        b: 216,
                    },
                    Rgb {
                        r: 134,
                        g: 25,
                        b: 143,
                    },
                    Rgb {
                        r: 14,
                        g: 116,
                        b: 144,
                    },
                    Rgb {
                        r: 226,
                        g: 228,
                        b: 232,
                    },
                    Rgb {
                        r: 107,
                        g: 114,
                        b: 128,
                    },
                    Rgb {
                        r: 200,
                        g: 30,
                        b: 30,
                    },
                    Rgb {
                        r: 22,
                        g: 101,
                        b: 52,
                    },
                    Rgb {
                        r: 133,
                        g: 77,
                        b: 14,
                    },
                    Rgb {
                        r: 30,
                        g: 64,
                        b: 175,
                    },
                    Rgb {
                        r: 134,
                        g: 25,
                        b: 143,
                    },
                    Rgb {
                        r: 21,
                        g: 94,
                        b: 117,
                    },
                    Rgb {
                        r: 255,
                        g: 255,
                        b: 255,
                    },
                ],
            },
        },
    }
}

impl fmt::Display for Scheme {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", scheme_name(*self))
    }
}

pub const VERSION: &str = "0.3.0";

pub fn tagline() -> &'static str {
    "crimson 0.3.0 — the terminal rewritten in Rust · zero GC · native Vulkan/Metal/D3D12"
}
