use crate::host::Host;
use crate::theme;
use crate::util;
use std::path::{Path, PathBuf};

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

pub fn config_path() -> Option<PathBuf> {
    if let Some(v) = util::env_var("CRIMSON_CONFIG") {
        let t = v.trim();
        if !t.is_empty() {
            return Some(PathBuf::from(t));
        }
    }
    if let Some(x) = util::env_var("XDG_CONFIG_HOME") {
        let t = x.trim();
        if !t.is_empty() {
            return Some(PathBuf::from(t).join("crimson/config"));
        }
    }
    if let Some(h) = util::env_var("HOME") {
        let t = h.trim();
        if !t.is_empty() {
            return Some(PathBuf::from(t).join(".config/crimson/config"));
        }
    }
    if let Some(h) = util::env_var("USERPROFILE") {
        let t = h.trim();
        if !t.is_empty() {
            return Some(PathBuf::from(t).join(".config/crimson/config"));
        }
    }
    if let Some(a) = util::env_var("APPDATA") {
        let t = a.trim();
        if !t.is_empty() {
            return Some(PathBuf::from(t).join("crimson/config"));
        }
    }
    None
}

pub fn config_load_from(path: &Path) -> theme::Config {
    match util::read_text(path) {
        Some(t) => theme::config_parse(&t),
        None => theme::Config::default(),
    }
}

pub fn config_load() -> theme::Config {
    match config_path() {
        Some(p) => config_load_from(&p),
        None => theme::Config::default(),
    }
}

pub fn config_save_to(path: &Path, cfg: theme::Config) -> bool {
    util::write_file(path, theme::config_text(cfg).as_bytes())
}

pub fn config_save(cfg: theme::Config) -> bool {
    match config_path() {
        Some(p) => config_save_to(&p, cfg),
        None => false,
    }
}

pub const CONTROL_NONE: u32 = 0;
pub const CONTROL_OPEN: u32 = 1;
pub const CONTROL_RELOAD: u32 = 2;

pub fn control_path() -> PathBuf {
    let base = match util::env_var("XDG_RUNTIME_DIR") {
        Some(v) if !v.trim().is_empty() => v,
        _ => "/tmp".to_string(),
    };
    PathBuf::from(base).join(format!("crimson-config-{}", util::pid()))
}

pub fn control_take(path: &Path) -> u32 {
    let Some(txt) = util::read_text(path) else {
        return CONTROL_NONE;
    };
    util::remove_file(path);
    if txt.contains("reload") {
        CONTROL_RELOAD
    } else {
        CONTROL_OPEN
    }
}

#[derive(Copy, Clone)]
struct Pal {
    base_bg: theme::Rgb,
    base_fg: theme::Rgb,
    card_bg: theme::Rgb,
    focus_bg: theme::Rgb,
    border: theme::Rgb,
    dim: theme::Rgb,
}

fn pal(t: theme::Theme) -> Pal {
    Pal {
        base_bg: t.bg.mix(t.fg, 0.025),
        base_fg: t.fg,
        card_bg: t.bg.mix(t.fg, 0.075),
        focus_bg: t.bg.mix(t.cursor, 0.28),
        border: t.bg.mix(t.fg, 0.20),
        dim: t.fg.mix(t.bg, 0.35),
    }
}

fn set_cell(
    cells: &mut [u32],
    cols: usize,
    rows: usize,
    col: usize,
    row: usize,
    cp: u32,
    fg: theme::Rgb,
    bg: theme::Rgb,
    flags: u32,
) {
    if col >= cols || row >= rows {
        return;
    }
    let base = (row * cols + col) * 4;
    cells[base] = cp;
    cells[base + 1] = fg.pack();
    cells[base + 2] = bg.pack();
    cells[base + 3] = flags;
}

fn fill(
    cells: &mut [u32],
    cols: usize,
    rows: usize,
    x: usize,
    y: usize,
    w: usize,
    h: usize,
    fg: theme::Rgb,
    bg: theme::Rgb,
) {
    for yy in 0..h {
        for xx in 0..w {
            set_cell(cells, cols, rows, x + xx, y + yy, 0, fg, bg, 0);
        }
    }
}

fn swatch(
    cells: &mut [u32],
    cols: usize,
    rows: usize,
    x: usize,
    y: usize,
    w: usize,
    c: theme::Rgb,
) {
    fill(cells, cols, rows, x, y, w, 1, c, c);
}

fn rule(
    cells: &mut [u32],
    cols: usize,
    rows: usize,
    x: usize,
    y: usize,
    w: usize,
    color: theme::Rgb,
    bg: theme::Rgb,
) {
    for i in 0..w {
        set_cell(cells, cols, rows, x + i, y, 0x2500, color, bg, 0);
    }
}

fn put_text(
    cells: &mut [u32],
    cols: usize,
    rows: usize,
    col0: usize,
    row: usize,
    text: &str,
    fg: theme::Rgb,
    bg: theme::Rgb,
    flags: u32,
) -> usize {
    if row >= rows {
        return col0;
    }
    let mut c = col0;
    for ch in text.chars() {
        if c >= cols {
            break;
        }
        set_cell(cells, cols, rows, c, row, ch as u32, fg, bg, flags);
        c += 1;
    }
    c
}

fn hex_str(c: theme::Rgb) -> String {
    format!("#{:02X}{:02X}{:02X}", c.r, c.g, c.b)
}

fn ratio_str(a: theme::Rgb, b: theme::Rgb) -> String {
    let tenths = (a.contrast(b) * 10.0 + 0.5) as u32;
    format!("{}.{}", tenths / 10, tenths % 10)
}

fn short_path(path: &str, max_chars: usize) -> String {
    if path.is_empty() {
        return String::new();
    }
    let chars: Vec<char> = path.chars().collect();
    if chars.len() <= max_chars {
        return path.to_string();
    }
    let start = chars.len() - max_chars;
    format!("...{}", chars[start..].iter().collect::<String>())
}

fn draw_card(
    cells: &mut [u32],
    cols: usize,
    rows: usize,
    x: usize,
    y: usize,
    w: usize,
    h: usize,
    title: &str,
    subtitle: &str,
    selected: bool,
    focused: bool,
    t: theme::Theme,
    p: Pal,
) {
    let bg = if selected {
        t.cursor
    } else if focused {
        p.focus_bg
    } else {
        p.card_bg
    };
    let fg = if selected { t.cursor_text } else { p.base_fg };
    fill(cells, cols, rows, x, y, w, h, bg, bg);
    let line = format!(
        "{}{}{}",
        if focused { "▶ " } else { "  " },
        if selected { "● " } else { "○ " },
        title
    );
    put_text(cells, cols, rows, x, y, &line, fg, bg, F_BOLD);
    if h > 1 {
        put_text(
            cells,
            cols,
            rows,
            x,
            y + 1,
            &format!("  {}", subtitle),
            fg,
            bg,
            0,
        );
    }
}

#[derive(Clone)]
pub struct CfgSession {
    pub path: String,
    pub mode: theme::Mode,
    pub scheme: theme::Scheme,
    pub shell: theme::Shell,
    pub blink: bool,
    pub scrollback: u64,
    pub cols: u64,
    pub rows: u64,
    pub page: usize,
    pub focus_row: usize,
    pub focus_col: usize,
    pub status: u32,
}

impl CfgSession {
    pub fn new(cfg: theme::Config, path: &str) -> Self {
        let mut s = Self {
            path: path.to_string(),
            mode: cfg.mode,
            scheme: cfg.scheme,
            shell: cfg.shell,
            blink: cfg.blink,
            scrollback: cfg.scrollback,
            cols: cfg.cols,
            rows: cfg.rows,
            page: 0,
            focus_row: 0,
            focus_col: 0,
            status: STATUS_INITIAL,
        };
        s.reset(cfg);
        s
    }

    pub fn reset(&mut self, cfg: theme::Config) {
        self.mode = cfg.mode;
        self.scheme = cfg.scheme;
        self.shell = cfg.shell;
        self.blink = cfg.blink;
        self.scrollback = cfg.scrollback;
        self.cols = cfg.cols;
        self.rows = cfg.rows;
        self.page = 0;
        self.focus_row = 0;
        self.focus_col = if cfg.mode == theme::Mode::Dark { 0 } else { 1 };
        self.status = STATUS_INITIAL;
    }

    pub fn sync(&mut self, cfg: theme::Config) {
        self.mode = cfg.mode;
        self.scheme = cfg.scheme;
        self.shell = cfg.shell;
        self.blink = cfg.blink;
        self.scrollback = cfg.scrollback;
        self.cols = cfg.cols;
        self.rows = cfg.rows;
        self.focus_col = self.selected_col(self.focus_row);
    }

    pub fn config(&self) -> theme::Config {
        theme::Config {
            mode: self.mode,
            scheme: self.scheme,
            shell: self.shell,
            blink: self.blink,
            scrollback: self.scrollback,
            cols: self.cols,
            rows: self.rows,
        }
    }

    fn selected_col(&self, row: usize) -> usize {
        if self.page == 0 {
            if row == 0 {
                return if self.mode == theme::Mode::Dark { 0 } else { 1 };
            }
            return self.scheme as usize;
        }
        match row {
            0 => self.shell as usize,
            1 => {
                if self.blink {
                    0
                } else {
                    1
                }
            }
            2 => theme::scrollback_index(self.scrollback),
            _ => theme::window_index(self.cols, self.rows),
        }
    }

    fn row_max(&self) -> usize {
        if self.page == 0 { 1 } else { 3 }
    }

    fn focus_to_row(&mut self, row: usize) {
        self.focus_row = row;
        self.focus_col = self.selected_col(row);
    }

    fn save_current(&mut self) {
        let ok = config_save_to(Path::new(&self.path), self.config());
        self.status = if ok { STATUS_SAVED } else { STATUS_FAILED };
    }

    fn move_choice(&mut self, dir: i32) -> bool {
        if self.page == 0 {
            if self.focus_row == 0 {
                if dir < 0 {
                    if self.mode == theme::Mode::Light {
                        self.mode = theme::Mode::Dark;
                        self.focus_col = 0;
                        self.save_current();
                        return true;
                    }
                } else if self.mode == theme::Mode::Dark {
                    self.mode = theme::Mode::Light;
                    self.focus_col = 1;
                    self.save_current();
                    return true;
                }
                return false;
            }
            let idx = self.scheme as usize;
            let next = cycle(idx, theme::scheme_count(), dir);
            self.scheme = theme::scheme_at(next);
            self.focus_col = next;
            self.save_current();
            return true;
        }
        match self.focus_row {
            0 => {
                let next = cycle(self.shell as usize, theme::shell_count(), dir);
                self.shell = theme::shell_at(next);
                self.focus_col = next;
            }
            1 => {
                self.blink = !self.blink;
                self.focus_col = if self.blink { 0 } else { 1 };
            }
            2 => {
                let next = cycle(
                    theme::scrollback_index(self.scrollback),
                    theme::scrollback_count(),
                    dir,
                );
                self.scrollback = theme::scrollback_at(next);
                self.focus_col = next;
            }
            _ => {
                let next = cycle(
                    theme::window_index(self.cols, self.rows),
                    theme::window_count(),
                    dir,
                );
                self.cols = theme::window_cols(next);
                self.rows = theme::window_rows(next);
                self.focus_col = next;
            }
        }
        self.save_current();
        true
    }

    fn reset_all(&mut self) {
        let def = theme::Config::default();
        self.mode = def.mode;
        self.scheme = def.scheme;
        self.shell = def.shell;
        self.blink = def.blink;
        self.scrollback = def.scrollback;
        self.cols = def.cols;
        self.rows = def.rows;
        self.page = 0;
        self.focus_row = 0;
        self.focus_col = 0;
        self.save_current();
    }

    pub fn key(&mut self, code: u32, cp: u32, mods: u32) -> u32 {
        let _ = mods;
        if code == 4 {
            return ACT_CLOSE;
        }
        if code == 1 {
            self.save_current();
            return ACT_CLOSE;
        }
        let mut act = 0;
        if code == 9 {
            if self.focus_row > 0 {
                self.focus_to_row(self.focus_row - 1);
            }
        } else if code == 10 {
            if self.focus_row < self.row_max() {
                self.focus_to_row(self.focus_row + 1);
            }
        } else if code == 2 {
            self.page = if self.page == 0 { 1 } else { 0 };
            self.focus_to_row(0);
        } else if code == 7 {
            if self.move_choice(-1) {
                act |= ACT_CHANGED;
            }
        } else if code == 8 {
            if self.move_choice(1) {
                act |= ACT_CHANGED;
            }
        } else if code == 0 && (cp == 'r' as u32 || cp == 'R' as u32) {
            self.reset_all();
            act |= ACT_CHANGED;
        }
        act
    }

    fn hit_card(
        col: usize,
        row: usize,
        y: usize,
        x0: usize,
        w: usize,
        step: usize,
        count: usize,
    ) -> Option<usize> {
        if row != y || col < x0 {
            return None;
        }
        let rel = col - x0;
        let k = rel / step;
        if k >= count || rel % step >= w {
            return None;
        }
        Some(k)
    }

    fn handle_mouse(&mut self, col: usize, row: usize) -> bool {
        if self.page == 0 {
            if row == 5 || row == 6 {
                if (4..40).contains(&col) {
                    self.focus_row = 0;
                    self.focus_col = 0;
                    if self.mode == theme::Mode::Light {
                        self.mode = theme::Mode::Dark;
                        self.save_current();
                        return true;
                    }
                } else if (44..80).contains(&col) {
                    self.focus_row = 0;
                    self.focus_col = 1;
                    if self.mode == theme::Mode::Dark {
                        self.mode = theme::Mode::Light;
                        self.save_current();
                        return true;
                    }
                }
                return false;
            }
            if (row == 9 || row == 10) && (4..79).contains(&col) {
                let base = if row == 9 { 0 } else { 4 };
                let col_i = (col - 4) / 19;
                let k = base + col_i;
                let x0 = 4 + col_i * 19;
                if k < theme::scheme_count() && col >= x0 && col < x0 + 18 {
                    let sc = theme::scheme_at(k);
                    self.focus_row = 1;
                    self.focus_col = k;
                    if self.scheme != sc {
                        self.scheme = sc;
                        self.save_current();
                        return true;
                    }
                }
            }
            return false;
        }
        if let Some(k) = Self::hit_card(col, row, 5, 4, 14, 15, theme::shell_count()) {
            let sh = theme::shell_at(k);
            self.focus_row = 0;
            self.focus_col = k;
            if self.shell != sh {
                self.shell = sh;
                self.save_current();
                return true;
            }
            return false;
        }
        if let Some(k) = Self::hit_card(col, row, 9, 4, 18, 19, 2) {
            let b = k == 0;
            self.focus_row = 1;
            self.focus_col = k;
            if self.blink != b {
                self.blink = b;
                self.save_current();
                return true;
            }
            return false;
        }
        if let Some(k) = Self::hit_card(col, row, 12, 4, 18, 19, theme::scrollback_count()) {
            let n = theme::scrollback_at(k);
            self.focus_row = 2;
            self.focus_col = k;
            if self.scrollback != n {
                self.scrollback = n;
                self.save_current();
                return true;
            }
            return false;
        }
        if let Some(k) = Self::hit_card(col, row, 16, 4, 23, 25, theme::window_count()) {
            let nc = theme::window_cols(k);
            let nr = theme::window_rows(k);
            self.focus_row = 3;
            self.focus_col = k;
            if self.cols != nc || self.rows != nr {
                self.cols = nc;
                self.rows = nr;
                self.save_current();
                return true;
            }
            return false;
        }
        false
    }

    pub fn mouse(&mut self, col: usize, row: usize, view_cols: usize, view_rows: usize) -> u32 {
        let ox = if view_cols > CFG_COLS {
            (view_cols - CFG_COLS) / 2
        } else {
            0
        };
        let oy = if view_rows > CFG_ROWS {
            (view_rows - CFG_ROWS) / 2
        } else {
            0
        };
        if col < ox || row < oy {
            return 0;
        }
        let lx = col - ox;
        let ly = row - oy;
        if lx >= CFG_COLS || ly >= CFG_ROWS {
            return 0;
        }
        if self.handle_mouse(lx, ly) {
            ACT_CHANGED
        } else {
            0
        }
    }

    pub fn render(&self, scratch: &mut [u32], dst: &mut [u32], cols: usize, rows: usize) {
        let needed = cells_needed();
        if scratch.len() < needed || dst.len() < cols * rows * 4 {
            return;
        }
        build_cells(self, &mut scratch[..needed], CFG_COLS, CFG_ROWS);
        let ox = if cols > CFG_COLS {
            (cols - CFG_COLS) / 2
        } else {
            0
        };
        let oy = if rows > CFG_ROWS {
            (rows - CFG_ROWS) / 2
        } else {
            0
        };
        let bw = CFG_COLS.min(cols);
        let bh = CFG_ROWS.min(rows);
        for ly in 0..bh {
            for lx in 0..bw {
                let src = (ly * CFG_COLS + lx) * 4;
                let d = ((oy + ly) * cols + ox + lx) * 4;
                dst[d..d + 4].copy_from_slice(&scratch[src..src + 4]);
            }
        }
    }
}

fn cycle(idx: usize, count: usize, dir: i32) -> usize {
    if count == 0 {
        return 0;
    }
    if dir < 0 {
        if idx == 0 { count - 1 } else { idx - 1 }
    } else {
        (idx + 1) % count
    }
}

pub fn cells_needed() -> usize {
    CFG_COLS * CFG_ROWS * 4
}
pub fn backdrop(t: theme::Theme) -> u32 {
    t.bg.mix(t.fg, 0.025).pack()
}

fn build_cells(app: &CfgSession, cells: &mut [u32], cols: usize, rows: usize) {
    let t = theme::theme_for(app.mode, app.scheme);
    let p = pal(t);
    for ci in 0..cols * rows {
        let base = ci * 4;
        cells[base] = 0;
        cells[base + 1] = p.base_fg.pack();
        cells[base + 2] = p.base_bg.pack();
        cells[base + 3] = 0;
    }
    put_text(
        cells, cols, rows, 4, 1, "CRIMSON", t.cursor, p.base_bg, F_BOLD,
    );
    put_text(
        cells,
        cols,
        rows,
        13,
        1,
        if app.page == 0 {
            "theme selector"
        } else {
            "terminal settings"
        },
        p.dim,
        p.base_bg,
        0,
    );
    put_text(
        cells,
        cols,
        rows,
        62,
        1,
        if app.page == 0 {
            "1/2  Appearance"
        } else {
            "2/2  Terminal"
        },
        p.dim,
        p.base_bg,
        0,
    );
    rule(cells, cols, rows, 4, 2, 76, p.border, p.base_bg);
    if app.page == 0 {
        put_text(cells, cols, rows, 4, 4, "MODE", t.cursor, p.base_bg, F_BOLD);
        put_text(
            cells,
            cols,
            rows,
            10,
            4,
            "choose Dark or Light",
            p.dim,
            p.base_bg,
            0,
        );
        for mi in 0..theme::mode_count() {
            let m = theme::mode_at(mi);
            draw_card(
                cells,
                cols,
                rows,
                4 + mi * 40,
                5,
                36,
                2,
                theme::mode_name(m),
                theme::mode_desc(m),
                app.mode == m,
                app.focus_row == 0 && app.focus_col == mi,
                t,
                p,
            );
        }
        put_text(
            cells,
            cols,
            rows,
            4,
            8,
            "COLOR SCHEME",
            t.cursor,
            p.base_bg,
            F_BOLD,
        );
        put_text(
            cells,
            cols,
            rows,
            18,
            8,
            "pick an accent family",
            p.dim,
            p.base_bg,
            0,
        );
        for si in 0..theme::scheme_count() {
            let sc = theme::scheme_at(si);
            let sc_col = si % 4;
            let sc_row = if si < 4 { 9 } else { 10 };
            draw_card(
                cells,
                cols,
                rows,
                4 + sc_col * 19,
                sc_row,
                18,
                1,
                theme::scheme_name(sc),
                "",
                app.scheme == sc,
                app.focus_row == 1 && app.focus_col == si,
                t,
                p,
            );
        }
        let sx = put_text(cells, cols, rows, 4, 11, "Selected: ", p.dim, p.base_bg, 0);
        let sx2 = put_text(
            cells,
            cols,
            rows,
            sx,
            11,
            theme::scheme_name(app.scheme),
            t.cursor,
            p.base_bg,
            F_BOLD,
        );
        let sx3 = put_text(cells, cols, rows, sx2, 11, " — ", p.dim, p.base_bg, 0);
        put_text(
            cells,
            cols,
            rows,
            sx3,
            11,
            theme::scheme_desc(app.scheme),
            p.dim,
            p.base_bg,
            0,
        );

        put_text(
            cells, cols, rows, 4, 12, "PREVIEW", t.cursor, p.base_bg, F_BOLD,
        );
        put_text(
            cells,
            cols,
            rows,
            13,
            12,
            "live sample of the active palette",
            p.dim,
            p.base_bg,
            0,
        );
        fill(cells, cols, rows, 4, 13, 76, 8, t.bg, t.bg);
        for bar_r in 13..21 {
            set_cell(cells, cols, rows, 4, bar_r, 0x2502, p.border, t.bg, 0);
            set_cell(cells, cols, rows, 79, bar_r, 0x2502, p.border, t.bg, 0);
        }
        let panel_dim = t.fg.mix(t.bg, 0.35);
        let px = put_text(cells, cols, rows, 6, 13, "user@crimson", t.ansi[6], t.bg, 0);
        put_text(
            cells,
            cols,
            rows,
            px + 2,
            13,
            "~/Projects/crimson",
            panel_dim,
            t.bg,
            0,
        );
        let px2 = put_text(cells, cols, rows, 6, 14, "❯ ", t.cursor, t.bg, F_BOLD);
        put_text(cells, cols, rows, px2, 14, "ls --color", t.fg, t.bg, 0);
        let px3 = put_text(
            cells,
            cols,
            rows,
            6,
            15,
            "src/  docs/  ",
            t.ansi[4],
            t.bg,
            0,
        );
        let px4 = put_text(cells, cols, rows, px3, 15, "theme.rs", t.ansi[3], t.bg, 0);
        put_text(
            cells,
            cols,
            rows,
            px4,
            15,
            "  README.md  build.sh",
            t.fg,
            t.bg,
            0,
        );
        let px5 = put_text(cells, cols, rows, 6, 16, "❯ ", t.cursor, t.bg, F_BOLD);
        put_text(
            cells,
            cols,
            rows,
            px5,
            16,
            "echo Readable by default",
            t.fg,
            t.bg,
            0,
        );
        put_text(
            cells,
            cols,
            rows,
            6,
            17,
            "Readable by default. Long sessions stay comfortable.",
            t.fg,
            t.bg,
            0,
        );
        for (si, &ansi) in t.ansi.iter().enumerate() {
            swatch(cells, cols, rows, 6 + si * 2, 18, 2, ansi);
        }
        put_text(
            cells,
            cols,
            rows,
            40,
            18,
            "ANSI palette",
            panel_dim,
            t.bg,
            0,
        );
        let sel_bg = t.bg.mix(t.selection_bg, t.selection_alpha);
        fill(cells, cols, rows, 6, 19, 10, 1, t.fg, sel_bg);
        put_text(cells, cols, rows, 6, 19, " Selected ", t.fg, sel_bg, 0);
        swatch(cells, cols, rows, 16, 19, 1, t.cursor);
        let sx_2 = put_text(
            cells,
            cols,
            rows,
            18,
            19,
            "link",
            t.link_color,
            t.bg,
            F_UNDERLINE,
        );
        let sx_3 = put_text(cells, cols, rows, sx_2 + 2, 19, "error", t.ansi[1], t.bg, 0);
        let sx_4 = put_text(cells, cols, rows, sx_3 + 2, 19, "ok", t.ansi[2], t.bg, 0);
        let sx_5 = put_text(cells, cols, rows, sx_4 + 2, 19, "warn", t.ansi[3], t.bg, 0);
        put_text(cells, cols, rows, sx_5 + 2, 19, "accent", t.cursor, t.bg, 0);
        put_text(
            cells,
            cols,
            rows,
            6,
            20,
            &format!(
                "theme: {} · {}",
                theme::mode_name(app.mode),
                theme::scheme_name(app.scheme)
            ),
            panel_dim,
            t.bg,
            0,
        );

        put_text(
            cells, cols, rows, 4, 22, "PALETTE", t.cursor, p.base_bg, F_BOLD,
        );
        let px_a = put_text(cells, cols, rows, 13, 22, "Ink ", p.dim, p.base_bg, 0);
        swatch(cells, cols, rows, px_a, 22, 2, t.fg);
        let ink = hex_str(t.fg);
        let px_b = put_text(
            cells,
            cols,
            rows,
            px_a + 2,
            22,
            &format!(" {}   ", ink),
            p.dim,
            p.base_bg,
            0,
        );
        let px_c = put_text(cells, cols, rows, px_b, 22, "Ground ", p.dim, p.base_bg, 0);
        swatch(cells, cols, rows, px_c, 22, 2, t.bg);
        let bg_hex = hex_str(t.bg);
        let px_d = put_text(
            cells,
            cols,
            rows,
            px_c + 2,
            22,
            &format!(" {}   ", bg_hex),
            p.dim,
            p.base_bg,
            0,
        );
        let px_e = put_text(cells, cols, rows, px_d, 22, "Cursor ", p.dim, p.base_bg, 0);
        swatch(cells, cols, rows, px_e, 22, 2, t.cursor);
        let cur_hex = hex_str(t.cursor);
        put_text(
            cells,
            cols,
            rows,
            px_e + 2,
            22,
            &format!(" {}", cur_hex),
            p.dim,
            p.base_bg,
            0,
        );

        put_text(
            cells, cols, rows, 4, 23, "CONTRAST", t.cursor, p.base_bg, F_BOLD,
        );
        let grade = if t.fg.contrast(t.bg) >= 7.0 {
            "AAA"
        } else if t.fg.contrast(t.bg) >= 4.5 {
            "AA"
        } else {
            "low"
        };
        let line = format!(
            "body {}:1 {}   cursor {}:1   link {}:1   ANSI red {}:1",
            ratio_str(t.fg, t.bg),
            grade,
            ratio_str(t.cursor, t.bg),
            ratio_str(t.link_color, t.bg),
            ratio_str(t.ansi[1], t.bg)
        );
        put_text(cells, cols, rows, 13, 23, &line, p.base_fg, p.base_bg, 0);
    } else {
        put_text(
            cells, cols, rows, 4, 4, "SHELL", t.cursor, p.base_bg, F_BOLD,
        );
        put_text(
            cells,
            cols,
            rows,
            10,
            4,
            "default shell for new Crimson tabs only",
            p.dim,
            p.base_bg,
            0,
        );
        for sh_i in 0..theme::shell_count() {
            let sh = theme::shell_at(sh_i);
            draw_card(
                cells,
                cols,
                rows,
                4 + sh_i * 15,
                5,
                14,
                1,
                theme::shell_name(sh),
                "",
                app.shell == sh,
                app.focus_row == 0 && app.focus_col == sh_i,
                t,
                p,
            );
        }
        let shx0 = put_text(cells, cols, rows, 4, 6, "Selected: ", p.dim, p.base_bg, 0);
        let shx1 = put_text(
            cells,
            cols,
            rows,
            shx0,
            6,
            theme::shell_name(app.shell),
            t.cursor,
            p.base_bg,
            F_BOLD,
        );
        let shx2 = put_text(cells, cols, rows, shx1, 6, " — ", p.dim, p.base_bg, 0);
        put_text(
            cells,
            cols,
            rows,
            shx2,
            6,
            theme::shell_desc(app.shell),
            p.dim,
            p.base_bg,
            0,
        );

        put_text(
            cells,
            cols,
            rows,
            4,
            8,
            "CURSOR BLINK",
            t.cursor,
            p.base_bg,
            F_BOLD,
        );
        put_text(
            cells,
            cols,
            rows,
            18,
            8,
            "blink or keep the cursor solid",
            p.dim,
            p.base_bg,
            0,
        );
        draw_card(
            cells,
            cols,
            rows,
            4,
            9,
            18,
            1,
            "On",
            "",
            app.blink,
            app.focus_row == 1 && app.focus_col == 0,
            t,
            p,
        );
        draw_card(
            cells,
            cols,
            rows,
            23,
            9,
            18,
            1,
            "Off",
            "",
            !app.blink,
            app.focus_row == 1 && app.focus_col == 1,
            t,
            p,
        );

        put_text(
            cells,
            cols,
            rows,
            4,
            11,
            "SCROLLBACK",
            t.cursor,
            p.base_bg,
            F_BOLD,
        );
        put_text(
            cells,
            cols,
            rows,
            16,
            11,
            "scrollback lines per tab (applies live)",
            p.dim,
            p.base_bg,
            0,
        );
        for sb_i in 0..theme::scrollback_count() {
            let n = theme::scrollback_at(sb_i);
            draw_card(
                cells,
                cols,
                rows,
                4 + sb_i * 19,
                12,
                18,
                1,
                &n.to_string(),
                "",
                app.scrollback == n,
                app.focus_row == 2 && app.focus_col == sb_i,
                t,
                p,
            );
        }
        put_text(
            cells,
            cols,
            rows,
            4,
            13,
            &format!(
                "Selected: {} lines — cold pages compress on idle",
                app.scrollback
            ),
            p.dim,
            p.base_bg,
            0,
        );

        put_text(
            cells,
            cols,
            rows,
            4,
            15,
            "WINDOW SIZE",
            t.cursor,
            p.base_bg,
            F_BOLD,
        );
        put_text(
            cells,
            cols,
            rows,
            17,
            15,
            "base size for new Crimson windows",
            p.dim,
            p.base_bg,
            0,
        );
        for w_i in 0..theme::window_count() {
            let wc = theme::window_cols(w_i);
            let wr = theme::window_rows(w_i);
            draw_card(
                cells,
                cols,
                rows,
                4 + w_i * 25,
                16,
                23,
                1,
                theme::window_name(w_i),
                "",
                app.cols == wc && app.rows == wr,
                app.focus_row == 3 && app.focus_col == w_i,
                t,
                p,
            );
        }
        put_text(
            cells,
            cols,
            rows,
            4,
            17,
            &format!(
                "Selected: {}x{} — applies live to this window",
                app.cols, app.rows
            ),
            p.dim,
            p.base_bg,
            0,
        );
        let active = format!(
            "Active: {}  ·  blink {}  ·  {} lines  ·  {}x{}",
            theme::shell_name(app.shell),
            if app.blink { "on" } else { "off" },
            app.scrollback,
            app.cols,
            app.rows
        );
        put_text(cells, cols, rows, 4, 19, &active, p.base_fg, p.base_bg, 0);
        put_text(
            cells,
            cols,
            rows,
            4,
            20,
            "Crimson-only: never changes your login shell or other terminals.",
            p.dim,
            p.base_bg,
            0,
        );
    }
    rule(cells, cols, rows, 4, 25, 76, p.border, p.base_bg);
    let status_fg = if app.status == STATUS_FAILED {
        t.ansi[1]
    } else if app.status == STATUS_SAVED {
        t.ansi[2]
    } else {
        p.dim
    };
    let status_prefix = if app.status == STATUS_FAILED {
        "  Could not save config: "
    } else if app.status == STATUS_SAVED {
        "  Saved to "
    } else {
        "  Config file: "
    };
    let shown = if app.path.is_empty() {
        "(set XDG_CONFIG_HOME or HOME)".to_string()
    } else {
        short_path(&app.path, 52)
    };
    put_text(
        cells,
        cols,
        rows,
        4,
        26,
        &format!("{}{}", status_prefix, shown),
        status_fg,
        p.base_bg,
        0,
    );
    put_text(
        cells,
        cols,
        rows,
        4,
        27,
        "  ←/→ choose  ↑/↓ row  Tab section  Enter save & close  R reset  Esc close",
        p.dim,
        p.base_bg,
        0,
    );
    put_text(
        cells,
        cols,
        rows,
        4,
        28,
        if app.page == 0 {
            "  Appearance changes apply live to Crimson windows."
        } else {
            "  Appearance, blink, scrollback and size apply live; shell to new tabs."
        },
        p.dim,
        p.base_bg,
        0,
    );
}

// ---------------------------------------------------------------------------
// CLI
// ---------------------------------------------------------------------------

#[derive(Default)]
pub struct CfgArgs {
    pub screenshot: Option<String>,
    pub mode: Option<theme::Mode>,
    pub scheme: Option<theme::Scheme>,
    pub page: usize,
    pub reload: bool,
    pub help: bool,
    pub version: bool,
    pub error_msg: Option<String>,
}

pub fn usage() -> &'static str {
    "crimson-config is confined to Crimson: type `crimson-config` (or `crimson config`)\ninside a running Crimson terminal to open the embedded selector, or\n`crimson-config reload` to re-read the saved config and apply it to the current\nCrimson window. Running it from another terminal is refused.\n\nHeadless development/testing options:\n  --mode <dark|light>    start on this mode (with --screenshot)\n  --scheme <name>        crimson | rosewood | ember | ocean | evergreen | amethyst | cobalt | graphite\n  --screenshot <png>     render the selector headlessly and exit\n  --page <appearance|terminal>  selector page for --screenshot\n  -V, --version          print version and exit\n  -h, --help             print this help and exit\n"
}

pub fn parse_args(args: &[String]) -> CfgArgs {
    let mut a = CfgArgs::default();
    let mut i = 0;
    while i < args.len() {
        let w = &args[i];
        if w == "-h" || w == "--help" {
            a.help = true;
        } else if w == "-V" || w == "--version" {
            a.version = true;
        } else if w == "reload" {
            a.reload = true;
        } else if w == "--screenshot" {
            if i + 1 < args.len() {
                i += 1;
                a.screenshot = Some(args[i].clone());
            } else if a.error_msg.is_none() {
                a.error_msg = Some("--screenshot needs a path".into());
            }
        } else if w == "--page" {
            if i + 1 < args.len() {
                i += 1;
                if args[i].eq_ignore_ascii_case("terminal") {
                    a.page = 1;
                } else if args[i].eq_ignore_ascii_case("appearance") {
                    a.page = 0;
                } else if a.error_msg.is_none() {
                    a.error_msg = Some("--page must be appearance or terminal".into());
                }
            } else if a.error_msg.is_none() {
                a.error_msg = Some("--page needs a value".into());
            }
        } else if w == "--mode" {
            if i + 1 < args.len() {
                i += 1;
                if let Some(m) = theme::parse_mode(&args[i]) {
                    a.mode = Some(m);
                } else if a.error_msg.is_none() {
                    a.error_msg = Some("--mode must be dark or light".into());
                }
            } else if a.error_msg.is_none() {
                a.error_msg = Some("--mode needs a value".into());
            }
        } else if w == "--scheme" {
            if i + 1 < args.len() {
                i += 1;
                if let Some(s) = theme::parse_scheme(&args[i]) {
                    a.scheme = Some(s);
                } else if a.error_msg.is_none() {
                    a.error_msg = Some("--scheme must be crimson, rosewood, ember, ocean, evergreen, amethyst, cobalt or graphite".into());
                }
            } else if a.error_msg.is_none() {
                a.error_msg = Some("--scheme needs a value".into());
            }
        } else if a.error_msg.is_none() {
            a.error_msg = Some(w.clone());
        }
        i += 1;
    }
    a
}

fn run_screenshot(initial: theme::Config, path: &str, shot: &str, page: usize) -> u8 {
    let Some((mut h, metrics)) = Host::new(CFG_FONT_PX * 2) else {
        util::err("crimson-config: failed to initialize native GPU capture\n");
        return 1;
    };
    let cw = metrics[0];
    let ch = metrics[1];
    let pad_x = CFG_PAD_X * 2;
    let pad_y = CFG_PAD_Y * 2;
    let w = CFG_COLS as u32 * cw + pad_x * 2;
    let height = CFG_ROWS as u32 * ch + pad_y * 2;
    if !h.open_capture(w, height) {
        util::err("crimson-config: failed to open native GPU capture target\n");
        h.close();
        return 1;
    }
    let mut sess = CfgSession::new(initial, path);
    sess.page = page;
    sess.focus_to_row(0);
    let mut cells = vec![0u32; cells_needed()];
    build_cells(&sess, &mut cells, CFG_COLS, CFG_ROWS);
    let t = theme::theme_for(sess.mode, sess.scheme);
    let ok = h.render(
        &cells,
        CFG_COLS as u64,
        CFG_ROWS as u64,
        cw,
        ch,
        pad_x,
        pad_y,
        backdrop(t),
        t.cursor.pack(),
    );
    let saved = ok && h.save_png(shot);
    h.close();
    if saved { 0 } else { 1 }
}

pub fn run_config_cli(args: &[String]) -> u8 {
    let a = parse_args(args);
    if let Some(msg) = &a.error_msg {
        util::err(&format!("crimson-config: {}\n", msg));
        util::err(usage());
        return 2;
    }
    if a.help {
        util::out(usage());
        return 0;
    }
    if a.version {
        util::out("crimson-config 0.3.0 — graphical theme selector for Crimson\n");
        return 0;
    }
    if a.screenshot.is_none() {
        if let Some(path) = util::env_var("CRIMSON_CONTROL_FILE") {
            let req = if a.reload { "reload\n" } else { "open\n" };
            if util::write_file(Path::new(&path), req.as_bytes()) {
                return 0;
            }
        }
        if a.reload {
            util::err(
                "crimson-config reload: this command is confined to Crimson. Run it inside a Crimson terminal.\n",
            );
        } else {
            util::err(
                "crimson-config: this command is confined to Crimson. Type `crimson-config` inside a Crimson terminal.\n",
            );
        }
        return 2;
    }
    if a.reload {
        util::err("crimson-config: reload cannot be combined with --screenshot\n");
        return 2;
    }
    let mut initial = config_load();
    if let Some(m) = a.mode {
        initial.mode = m;
    }
    if let Some(s) = a.scheme {
        initial.scheme = s;
    }
    let path = config_path()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();
    run_screenshot(initial, &path, a.screenshot.as_deref().unwrap(), a.page)
}
