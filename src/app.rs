use crate::config::{self, CfgSession};
use crate::host::{self, Event, Host};
use crate::pty;
use crate::session::Session;
use crate::theme;
use crate::util;
use crate::vt::{self, Key, Terminal};
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

pub const VERSION: &str = theme::VERSION;
const FONT_PX: u32 = 17;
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

#[derive(Default)]
pub struct Args {
    pub cmd: Option<String>,
    pub dir: Option<String>,
    pub screenshot: Option<String>,
    pub mode: Option<theme::Mode>,
    pub scheme: Option<theme::Scheme>,
    pub demo: bool,
    pub help: bool,
    pub version: bool,
    pub error_msg: Option<String>,
}

pub fn usage() -> &'static str {
    "usage: crimson [options]\n       crimson config [options]\n\nA GPU-accelerated, zero-GC terminal rewritten in Rust.\nWarm blush ink on near-black by default; readable Dark/Light modes and eight color schemes.\n`crimson config` (alias: `crimson-config`) opens the embedded selector inside Crimson;\n`crimson-config reload` re-reads the saved config and applies it live.\n\nOptions:\n  --cmd <command>        run a command instead of the default shell\n  --dir <path>           start in this working directory\n  --demo                 print the Crimson showcase before the shell\n  --screenshot <png>     render the showcase headlessly to a 2x PNG and exit\n  --mode <dark|light>    override the saved appearance mode\n  --scheme <name>        crimson | rosewood | ember | ocean | evergreen | amethyst | cobalt | graphite\n  -V, --version          print version and exit\n  -h, --help             print this help and exit\n\nShortcuts:\n  Ctrl+Shift+T           new tab (max 8); Ctrl+Shift+W closes the active tab\n  Ctrl+Tab / Ctrl+Shift+Tab  cycle tabs; the top tab strip is clickable\n  Ctrl+Shift+F           search scrollback; Enter/Shift+Enter navigate, Esc closes\n  Ctrl+Click             open an OSC 8 or plain http(s)/file/mailto hyperlink\n  crimson-config         open the embedded selector (confined to Crimson)\n  crimson-config reload  re-read saved config and apply it to this Crimson window\n"
}

pub fn parse_args(args: &[String]) -> Args {
    let mut a = Args::default();
    let mut i = 0;
    while i < args.len() {
        let w = &args[i];
        if w == "-h" || w == "--help" {
            a.help = true;
        } else if w == "-V" || w == "--version" {
            a.version = true;
        } else if w == "--demo" {
            a.demo = true;
        } else if w == "--cmd" {
            if i + 1 < args.len() {
                i += 1;
                a.cmd = Some(args[i].clone());
            } else if a.error_msg.is_none() {
                a.error_msg = Some("--cmd needs a command".into());
            }
        } else if w == "--dir" {
            if i + 1 < args.len() {
                i += 1;
                a.dir = Some(args[i].clone());
            } else if a.error_msg.is_none() {
                a.error_msg = Some("--dir needs a path".into());
            }
        } else if w == "--screenshot" {
            if i + 1 < args.len() {
                i += 1;
                a.screenshot = Some(args[i].clone());
            } else if a.error_msg.is_none() {
                a.error_msg = Some("--screenshot needs a path".into());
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
                    a.error_msg = Some("--scheme must be crimson, rosewood, ember or ocean".into());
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

pub fn effective_config(args: &Args) -> theme::Config {
    let mut cfg = config::config_load();
    if let Some(m) = args.mode {
        cfg.mode = m;
    }
    if let Some(s) = args.scheme {
        cfg.scheme = s;
    }
    cfg
}

pub fn demo_text() -> &'static str {
    "\x1b]2;Crimson — Rust terminal\x07\x1b[0m\
  ██████╗██████╗ ██╗███╗   ███╗███████╗ ██████╗ ███╗   ██╗\r\n\
  ██╔════╝██╔══██╗██║████╗ ████║██╔════╝██╔═══██╗████╗  ██║\r\n\
  ██║     ██████╔╝██║██╔████╔██║███████╗██║   ██║██╔██╗ ██║\r\n\
  ██║     ██╔══██╗██║██║╚██╔╝██║╚════██║██║   ██║██║╚██╗██║\r\n\
  ╚██████╗██║  ██║██║██║ ╚═╝ ██║███████║╚██████╔╝██║ ╚████║\r\n\
   ╚═════╝╚═╝  ╚═╝╚═╝╚═╝     ╚═╝╚══════╝ ╚═════╝ ╚═╝  ╚═══╝\r\n\
  Crimson Terminal · GPU-rendered · zero GC · rewritten in Rust\r\n\
  native Vulkan host on Linux — no WebGPU, no wgpu-native\r\n\r\n\
\x1b[1mTheme\x1b[0m  Warm blush ink \x1b[38;2;243;229;233m#F3E5E9\x1b[0m on near-black \x1b[48;2;14;10;11;38;2;243;229;233m #0E0A0B \x1b[0m  crimson accent #F43F5E\r\n\
\x1b[2m─ ANSI palette ─\x1b[0m\r\n  \
\x1b[48;5;0m  \x1b[48;5;1m  \x1b[48;5;2m  \x1b[48;5;3m  \x1b[48;5;4m  \x1b[48;5;5m  \x1b[48;5;6m  \x1b[48;5;7m  \x1b[48;5;8m  \x1b[48;5;9m  \x1b[48;5;10m  \x1b[48;5;11m  \x1b[48;5;12m  \x1b[48;5;13m  \x1b[48;5;14m  \x1b[48;5;15m  \x1b[0m\r\n  \
\x1b[38;5;8m● \x1b[38;5;9m● \x1b[38;5;10m● \x1b[38;5;11m● \x1b[38;5;12m● \x1b[38;5;13m● \x1b[38;5;14m● \x1b[38;5;15m● \x1b[0m\r\n\r\n\
  \x1b[1mStyles\x1b[0m  \x1b[1mBold\x1b[0m  \x1b[3mItalic\x1b[0m  \x1b[2mDim\x1b[0m  \x1b[4mUnderline\x1b[0m  \x1b[4:2mDouble\x1b[0m  \x1b[9mStrike\x1b[0m  \x1b[7mReverse\x1b[0m\r\n\
  \x1b[38;2;110;140;180m●\x1b[0m \x1b[38;2;122;150;112m●\x1b[0m \x1b[38;2;218;165;75m●\x1b[0m \x1b[38;2;178;108;148m●\x1b[0m  Box drawing:  ╭──────────╮  ╭──────────╮\r\n\
  \x1b[38;2;95;160;165m●\x1b[0m \x1b[38;2;255;72;98m●\x1b[0m  Static:       │ ▁▂▃▄▅▆▇█ │  ╰──────────╯\r\n\r\n\
  \x1b[38;2;244;63;94mcrimson\x1b[0m \x1b[2m~/Projects/crimson\x1b[0m \x1b[38;2;244;63;94m❯\x1b[0m cargo test\r\n\
  \x1b[2mok · rewritten from the ground up in Rust · zero GC · native GPU\x1b[0m\r\n\r\n\
  \x1b[38;2;244;63;94mfn\x1b[0m \x1b[38;2;253;164;175mrender\x1b[0m() {\r\n\
      cell:///render cells through the native host\r\n\
  }\r\n"
}

#[derive(Clone)]
struct Chunk {
    tab_id: u32,
    data: Vec<u8>,
    eof: bool,
}

struct ReaderCtx {
    tab_id: u32,
    handle: pty::PtyHandle,
    queue: Arc<Mutex<VecDeque<Chunk>>>,
    stop: Arc<AtomicBool>,
}
unsafe impl Send for ReaderCtx {}

fn reader_main(ctx: ReaderCtx) {
    let mut buf = [0u8; 65536];
    while !ctx.stop.load(Ordering::Acquire) {
        if !pty::wait_readable(ctx.handle, 150) {
            continue;
        }
        let mut eof = false;
        loop {
            match pty::read_nonblock(ctx.handle, &mut buf) {
                pty::ReadStatus::Data(n) => {
                    let data = buf[..n].to_vec();
                    if let Ok(mut q) = ctx.queue.lock() {
                        q.push_back(Chunk {
                            tab_id: ctx.tab_id,
                            data,
                            eof: false,
                        });
                    }
                    Host::wake();
                }
                pty::ReadStatus::WouldBlock => break,
                pty::ReadStatus::Eof => {
                    eof = true;
                    break;
                }
            }
        }
        if eof {
            if let Ok(mut q) = ctx.queue.lock() {
                q.push_back(Chunk {
                    tab_id: ctx.tab_id,
                    data: Vec::new(),
                    eof: true,
                });
            }
            Host::wake();
            break;
        }
    }
}

#[derive(Clone, Default)]
struct Sel {
    active: bool,
    anchor_row: u64,
    anchor_col: usize,
    focus_row: u64,
    focus_col: usize,
}

struct Search {
    active: bool,
    query: String,
    matches: Vec<vt::Match>,
    idx: i64,
}
impl Default for Search {
    fn default() -> Self {
        Self {
            active: false,
            query: String::new(),
            matches: Vec::new(),
            idx: -1,
        }
    }
}
impl Search {
    fn reset(&mut self) {
        self.active = false;
        self.query.clear();
        self.matches.clear();
        self.idx = -1;
    }
}

struct Tab {
    term: Terminal,
    pty: pty::Pty,
    reader: Option<JoinHandle<()>>,
    stop: Arc<AtomicBool>,
    id: u32,
    title: String,
    cwd: String,
    sel: Sel,
    dragging: bool,
    exited: bool,
    cmd: [u8; CMD_MAX],
    cmd_len: usize,
    cmd_overflow: bool,
    search: Search,
}

struct App {
    control_path: PathBuf,
    theme: theme::Theme,
    config: theme::Config,
    tabs: Vec<Tab>,
    active: usize,
    next_tab_id: u32,
    cols: usize,
    rows: usize,
    tab_bar_rows: usize,
    view_rows: usize,
    cell_w: u32,
    cell_h: u32,
    pad_x: u32,
    pad_y: u32,
    dirty: bool,
    focused: bool,
    cursor_on: bool,
    fullscreen: bool,
    want_config: bool,
    want_reload: bool,
    queue: Arc<Mutex<VecDeque<Chunk>>>,
}

impl App {
    fn create_tab(
        &mut self,
        cwd: &str,
        command: Option<&str>,
        rows: usize,
        cols: usize,
        activate: bool,
    ) -> bool {
        if self.tabs.len() >= MAX_TABS {
            return false;
        }
        let Ok(pt) = pty::spawn(
            cwd,
            command,
            rows as u64,
            cols as u64,
            self.config.shell,
            self.control_path.to_str().unwrap_or(""),
        ) else {
            return false;
        };
        let term = Terminal::new(rows, cols, self.config.scrollback as usize);
        let id = self.next_tab_id;
        self.next_tab_id = self.next_tab_id.wrapping_add(1);
        let stop = Arc::new(AtomicBool::new(false));
        let ctx = ReaderCtx {
            tab_id: id,
            handle: pt.handle(),
            queue: self.queue.clone(),
            stop: stop.clone(),
        };
        let reader = std::thread::spawn(move || reader_main(ctx));
        self.tabs.push(Tab {
            term,
            pty: pt,
            reader: Some(reader),
            stop,
            id,
            title: "shell".into(),
            cwd: cwd.to_string(),
            sel: Sel::default(),
            dragging: false,
            exited: false,
            cmd: [0u8; CMD_MAX],
            cmd_len: 0,
            cmd_overflow: false,
            search: Search::default(),
        });
        if activate {
            self.active = self.tabs.len() - 1;
        }
        self.dirty = true;
        true
    }

    fn stop_tab(&mut self, tab: &mut Tab) {
        tab.stop.store(true, Ordering::Release);
        if let Some(th) = tab.reader.take() {
            let _ = th.join();
        }
        tab.pty.close();
    }

    fn drop_tab(&mut self, idx: usize) -> bool {
        if idx >= self.tabs.len() {
            return !self.tabs.is_empty();
        }
        let mut tab = self.tabs.remove(idx);
        self.stop_tab(&mut tab);
        if self.tabs.is_empty() {
            self.active = 0;
            return false;
        }
        if idx < self.active {
            self.active -= 1;
        }
        if self.active >= self.tabs.len() {
            self.active = self.tabs.len() - 1;
        }
        self.sync_tab_bar();
        self.dirty = true;
        true
    }

    fn sync_tab_bar(&mut self) {
        let want = if self.tabs.len() > 1 { 1 } else { 0 };
        if self.tab_bar_rows == want {
            return;
        }
        if want == 1 {
            if self.rows > 1 {
                self.rows -= 1;
            }
        } else {
            self.rows += 1;
        }
        self.tab_bar_rows = want;
        let rows = self.rows;
        let cols = self.cols;
        for tab in self.tabs.iter_mut() {
            tab.term.resize(rows, cols);
            let rep = tab.term.take_replies();
            if !rep.is_empty() {
                tab.pty.write(&rep);
            }
            tab.pty.resize(rows as u64, cols as u64);
        }
        self.dirty = true;
    }

    fn find_tab(&self, id: u32) -> Option<usize> {
        self.tabs.iter().position(|t| t.id == id)
    }

    fn apply_config_live(&mut self, host: &mut Host, raw_cfg: theme::Config) {
        let cfg = raw_cfg.clamp();
        let prev_cols = self.config.cols;
        let prev_rows = self.config.rows;
        self.theme = theme::theme_for(cfg.mode, cfg.scheme);
        self.config = cfg;
        for tab in self.tabs.iter_mut() {
            tab.term.set_scrollback_limit(cfg.scrollback as usize);
        }
        let new_cols = cfg.cols as usize;
        let new_view = cfg.rows as usize;
        let new_rows = if new_view > self.tab_bar_rows {
            new_view - self.tab_bar_rows
        } else {
            1
        };
        let size_changed = cfg.cols != prev_cols || cfg.rows != prev_rows;
        if size_changed && (new_cols != self.cols || new_rows != self.rows) {
            self.cols = new_cols;
            self.rows = new_rows;
            self.view_rows = new_view;
            for tab in self.tabs.iter_mut() {
                tab.sel.active = false;
                tab.dragging = false;
                tab.term.resize(new_rows, new_cols);
                let rep = tab.term.take_replies();
                if !rep.is_empty() {
                    tab.pty.write(&rep);
                }
                tab.pty.resize(new_rows as u64, new_cols as u64);
            }
            let ww = new_cols as u32 * self.cell_w + self.pad_x * 2;
            let wh = new_view as u32 * self.cell_h + self.pad_y * 2;
            host.set_size(ww, wh);
        } else {
            self.view_rows = self.rows + self.tab_bar_rows;
        }
        self.dirty = true;
    }
}

fn set_cell(
    cells: &mut [u32],
    cols: usize,
    rows: usize,
    col: usize,
    row: usize,
    cp: u32,
    fg: u32,
    bg: u32,
    flags: u32,
) {
    if col >= cols || row >= rows {
        return;
    }
    let base = (row * cols + col) * 4;
    cells[base] = cp;
    cells[base + 1] = fg;
    cells[base + 2] = bg;
    cells[base + 3] = flags;
}

fn fill_cells(
    cells: &mut [u32],
    cols: usize,
    rows: usize,
    x: usize,
    y: usize,
    w: usize,
    h: usize,
    fg: u32,
    bg: u32,
) {
    for yy in 0..h {
        for xx in 0..w {
            set_cell(cells, cols, rows, x + xx, y + yy, 0, fg, bg, 0);
        }
    }
}

fn put_text(
    cells: &mut [u32],
    cols: usize,
    rows: usize,
    col0: usize,
    row: usize,
    text: &str,
    fg: u32,
    bg: u32,
    flags: u32,
) -> usize {
    if row >= rows {
        return col0;
    }
    let mut cpos = col0;
    for ch in text.chars() {
        if cpos >= cols {
            break;
        }
        set_cell(cells, cols, rows, cpos, row, ch as u32, fg, bg, flags);
        cpos += 1;
    }
    cpos
}

fn short_text(raw: &str, max_chars: usize) -> String {
    if raw.is_empty() {
        return "shell".into();
    }
    let mut out = String::new();
    for ch in raw.chars().take(max_chars) {
        if (ch as u32) < 0x20 || ch == '\x7f' {
            out.push(' ');
        } else {
            out.push(ch);
        }
    }
    out
}

fn sel_le(r1: u64, c1: usize, r2: u64, c2: usize) -> bool {
    r1 < r2 || (r1 == r2 && c1 <= c2)
}

fn build_cells_into(
    term: &Terminal,
    t: theme::Theme,
    cols: usize,
    rows: usize,
    off_row: usize,
    view_rows: usize,
    sel: &Sel,
    cursor_on: bool,
    search: &Search,
    cells: &mut [u32],
) {
    let off = term.viewport_offset();
    let top_abs = term.abs_top();
    let cursor = term.cursor_view();
    let cursor_vis =
        cursor.visible && off == 0 && cursor_on && cursor.row < rows && cursor.col < cols;
    let sel_on = sel.active;
    let a_start = sel_le(sel.anchor_row, sel.anchor_col, sel.focus_row, sel.focus_col);
    let sr = if a_start {
        sel.anchor_row
    } else {
        sel.focus_row
    };
    let sc = if a_start {
        sel.anchor_col
    } else {
        sel.focus_col
    };
    let er = if a_start {
        sel.focus_row
    } else {
        sel.anchor_row
    };
    let ec = if a_start {
        sel.focus_col
    } else {
        sel.anchor_col
    };
    let search_on = search.active && !search.query.is_empty();
    for i in 0..rows {
        if off_row + i >= view_rows {
            continue;
        }
        let row_abs = top_abs + i as u64;
        for j in 0..cols {
            let cell = term.cell_at_view(i, j);
            let idx = ((off_row + i) * cols + j) * 4;
            let skip = cell.flags & vt::CELL_WIDE_TAIL != 0;
            let wide = cell.flags & vt::CELL_WIDE != 0;
            let mut fg = vt::color_to_rgb(cell.fg, &t, t.fg);
            let mut bg = vt::color_to_rgb(cell.bg, &t, t.bg);
            if cell.attrs & vt::ATTR_REVERSE != 0 {
                std::mem::swap(&mut fg, &mut bg);
            }
            if cell.attrs & vt::ATTR_DIM != 0 {
                fg = fg.mix(bg, 0.55);
            }
            if sel_on && sel_le(sr, sc, row_abs, j) && sel_le(row_abs, j, er, ec) {
                bg = bg.mix(t.selection_bg, t.selection_alpha);
            }
            if search_on {
                for (mi, m) in search.matches.iter().enumerate() {
                    if m.abs_row == row_abs && j >= m.start_col && j < m.end_col {
                        let cur = search.idx >= 0 && mi == search.idx as usize;
                        bg = if cur { t.active_match_bg } else { t.match_bg };
                        break;
                    }
                }
            }
            let mut flags = 0u32;
            if cell.attrs & vt::ATTR_BOLD != 0 {
                flags |= host::F_BOLD;
            }
            if cell.attrs & vt::ATTR_ITALIC != 0 {
                flags |= host::F_ITALIC;
            }
            if cell.attrs & vt::ATTR_HIDDEN != 0 {
                flags |= host::F_HIDE;
            }
            if cell.attrs & vt::ATTR_STRIKE != 0 {
                flags |= host::F_STRIKE;
            }
            if cell.attrs & vt::ATTR_OVERLINE != 0 {
                flags |= host::F_OVERLINE;
            }
            if cell.attrs & vt::ATTR_UNDERLINE2 != 0 {
                flags |= host::F_UNDERLINE | host::F_UNDERLINE2;
            } else if cell.attrs & vt::ATTR_UNDERLINE != 0 {
                flags |= host::F_UNDERLINE;
            }
            if wide {
                flags |= host::F_WIDE;
            }
            if cursor_vis && i == cursor.row && j == cursor.col {
                match cursor.shape {
                    vt::CursorShape::Block => {
                        bg = t.cursor;
                        fg = t.cursor_text;
                    }
                    vt::CursorShape::Bar => flags |= host::F_CURSOR_BAR,
                    vt::CursorShape::Underline => flags |= host::F_CURSOR_UNDERLINE,
                }
            }
            cells[idx] = if skip { 0 } else { cell.cp };
            cells[idx + 1] = fg.pack();
            cells[idx + 2] = bg.pack();
            cells[idx + 3] = flags;
        }
    }
}

fn draw_tab_bar(app: &App, cells: &mut [u32], cols: usize, view_rows: usize) {
    if app.tab_bar_rows == 0 || cols < 8 {
        return;
    }
    let t = app.theme;
    let bar_bg = t.bg.mix(t.fg, 0.085);
    let idle_bg = t.bg.mix(t.fg, 0.035);
    fill_cells(
        cells,
        cols,
        view_rows,
        0,
        0,
        cols,
        1,
        bar_bg.pack(),
        bar_bg.pack(),
    );
    let slot_w = 12;
    let max_slots = if cols >= 4 { (cols - 2) / slot_w } else { 1 };
    if max_slots == 0 {
        return;
    }
    let start = if app.active >= max_slots {
        app.active - max_slots + 1
    } else {
        0
    };
    let mut slot = 0;
    let mut ti = start;
    while ti < app.tabs.len() && slot < max_slots {
        let x = 1 + slot * slot_w;
        let active_tab = ti == app.active;
        let bg = if active_tab { t.cursor } else { idle_bg };
        let fg = if active_tab { t.cursor_text } else { t.fg };
        fill_cells(
            cells,
            cols,
            view_rows,
            x,
            0,
            slot_w - 1,
            1,
            bg.pack(),
            bg.pack(),
        );
        let label = format!(" {} {}", ti + 1, short_text(&app.tabs[ti].title, 7));
        put_text(
            cells,
            cols,
            view_rows,
            x + 1,
            0,
            &label,
            fg.pack(),
            bg.pack(),
            if active_tab { host::F_BOLD } else { 0 },
        );
        slot += 1;
        ti += 1;
    }
}

fn draw_search_bar(app: &App, cells: &mut [u32], cols: usize, view_rows: usize) {
    let tab = &app.tabs[app.active];
    if !tab.search.active || view_rows == 0 {
        return;
    }
    let row = view_rows - 1;
    let t = app.theme;
    let bg = t.bg.mix(t.fg, 0.13);
    fill_cells(
        cells,
        cols,
        view_rows,
        0,
        row,
        cols,
        1,
        bg.pack(),
        bg.pack(),
    );
    let x0 = put_text(
        cells,
        cols,
        view_rows,
        1,
        row,
        " /",
        t.cursor.pack(),
        bg.pack(),
        host::F_BOLD,
    );
    let x1 = put_text(
        cells,
        cols,
        view_rows,
        x0,
        row,
        &tab.search.query,
        t.fg.pack(),
        bg.pack(),
        0,
    );
    let count = if !tab.search.matches.is_empty() {
        let idx = if tab.search.idx < 0 {
            0
        } else {
            tab.search.idx as usize + 1
        };
        format!("  {}/{}", idx, tab.search.matches.len())
    } else if !tab.search.query.is_empty() {
        "  0/0".into()
    } else {
        String::new()
    };
    let x2 = put_text(
        cells,
        cols,
        view_rows,
        x1,
        row,
        &count,
        t.ansi[2].pack(),
        bg.pack(),
        0,
    );
    put_text(
        cells,
        cols,
        view_rows,
        x2 + 2,
        row,
        "  Enter next · Shift+Enter prev · Esc close",
        t.fg.mix(t.bg, 0.45).pack(),
        bg.pack(),
        0,
    );
}

fn build_cells(app: &App, cells: &mut [u32]) {
    let cols = app.cols;
    let view_rows = app.rows + app.tab_bar_rows;
    let tab = &app.tabs[app.active];
    build_cells_into(
        &tab.term,
        app.theme,
        cols,
        app.rows,
        app.tab_bar_rows,
        view_rows,
        &tab.sel,
        app.cursor_on,
        &tab.search,
        cells,
    );
    draw_tab_bar(app, cells, cols, view_rows);
    draw_search_bar(app, cells, cols, view_rows);
}

fn sanitize_title(raw: &[u8]) -> String {
    let mut out = String::new();
    let mut i = 0;
    while i < raw.len() && out.len() < 200 {
        let b = raw[i];
        if b < 0x20 || b == 0x7F {
            out.push(' ');
            i += 1;
            continue;
        }
        if b < 0x80 {
            out.push(b as char);
            i += 1;
            continue;
        }
        let need = if b & 0xE0 == 0xC0 {
            2
        } else if b & 0xF0 == 0xE0 {
            3
        } else if b & 0xF8 == 0xF0 {
            4
        } else {
            1
        };
        if need == 1 || i + need > raw.len() || out.len() + need > 200 {
            out.push(' ');
            i += 1;
        } else if let Ok(s) = std::str::from_utf8(&raw[i..i + need]) {
            out.push_str(s);
            i += need;
        } else {
            out.push(' ');
            i += 1;
        }
    }
    out
}

fn refresh_tab_title(app: &mut App, idx: usize) {
    let raw = app.tabs[idx].term.title().to_vec();
    if raw.is_empty() {
        return;
    }
    let clean = sanitize_title(&raw);
    if clean.is_empty() {
        return;
    }
    if app.tabs[idx].title != clean {
        app.tabs[idx].title = clean;
    }
}

fn update_window_title(app: &App, host: &mut Host) {
    let tab = &app.tabs[app.active];
    let raw = tab.term.title();
    if !raw.is_empty() {
        let clean = sanitize_title(raw);
        if !clean.is_empty() {
            host.set_title(&clean);
            return;
        }
    }
    if !tab.title.is_empty() && tab.title != "shell" {
        host.set_title(&tab.title);
    } else {
        host.set_title("Crimson");
    }
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'A'..=b'F' => Some(b - b'A' + 10),
        b'a'..=b'f' => Some(b - b'a' + 10),
        _ => None,
    }
}

fn clean_cwd(raw_in: &[u8]) -> String {
    let mut raw = raw_in;
    if raw.starts_with(b"file://") {
        let rest = &raw[7..];
        if !rest.is_empty() && rest[0] != b'/' {
            if let Some(pos) = rest.iter().position(|&b| b == b'/') {
                raw = &rest[pos..];
            } else {
                raw = b"/";
            }
        } else {
            raw = rest;
        }
    }
    let mut out = Vec::new();
    let mut i = 0;
    while i < raw.len() {
        let b = raw[i];
        if b == b'%'
            && i + 2 < raw.len()
            && let (Some(hi), Some(lo)) = (hex_val(raw[i + 1]), hex_val(raw[i + 2]))
        {
            out.push(hi * 16 + lo);
            i += 3;
            continue;
        }
        out.push(if b == b'\n' || b == b'\r' { b' ' } else { b });
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn save_app_session(app: &App) {
    let mut sess = Session {
        active: app.active as u64,
        tabs: Vec::new(),
    };
    for tab in &app.tabs {
        let raw = if !tab.term.cwd().is_empty() {
            tab.term.cwd()
        } else {
            tab.cwd.as_bytes()
        };
        sess.tabs.push(clean_cwd(raw));
    }
    sess.save();
}

fn cmd_clear(app: &mut App) {
    let tab = &mut app.tabs[app.active];
    tab.cmd_len = 0;
    tab.cmd_overflow = false;
}

fn cmd_append(app: &mut App, bytes: &[u8]) {
    let tab = &mut app.tabs[app.active];
    if bytes.is_empty() || tab.cmd_overflow {
        return;
    }
    if tab.cmd_len + bytes.len() > CMD_MAX {
        tab.cmd_overflow = true;
        tab.cmd_len = 0;
        return;
    }
    tab.cmd[tab.cmd_len..tab.cmd_len + bytes.len()].copy_from_slice(bytes);
    tab.cmd_len += bytes.len();
}

fn cmd_backspace(app: &mut App) {
    let tab = &mut app.tabs[app.active];
    if tab.cmd_overflow {
        tab.cmd_overflow = false;
        tab.cmd_len = 0;
        return;
    }
    if tab.cmd_len == 0 {
        return;
    }
    tab.cmd_len -= 1;
    while tab.cmd_len > 0 && (tab.cmd[tab.cmd_len] & 0xC0) == 0x80 {
        tab.cmd_len -= 1;
    }
}

pub fn cmd_config_action(cmd: &[u8], overflow: bool) -> u32 {
    if overflow || cmd.is_empty() || cmd.len() > CMD_MAX {
        return 0;
    }
    let mut start = 0;
    while start < cmd.len() && cmd[start] == b' ' {
        start += 1;
    }
    let mut end = cmd.len();
    while end > start && cmd[end - 1] == b' ' {
        end -= 1;
    }
    let n = end - start;
    if n < 14 {
        return 0;
    }
    let a = b"crimson-config";
    let b = b"crimson config";
    let slice = &cmd[start..start + 14];
    if slice != a && slice != b {
        return 0;
    }
    if n == 14 {
        return 1;
    }
    let p = start + 14;
    if cmd[p] != b' ' {
        return 0;
    }
    let mut w = p + 1;
    while w < end && cmd[w] == b' ' {
        w += 1;
    }
    if end - w != 6 {
        return 0;
    }
    let reload = b"reload";
    for k in 0..6 {
        let mut v = cmd[w + k];
        if v.is_ascii_uppercase() {
            v += 32;
        }
        if v != reload[k] {
            return 0;
        }
    }
    2
}

fn cmd_is_config(app: &App) -> bool {
    let tab = &app.tabs[app.active];
    cmd_config_action(&tab.cmd[..tab.cmd_len], tab.cmd_overflow) != 0
}

fn cmd_erase_shell(app: &mut App) {
    let tab = &mut app.tabs[app.active];
    let del = [127u8; 1];
    for _ in 0..tab.cmd_len {
        tab.pty.write(&del);
    }
}

fn search_apply(app: &mut App) {
    let tab = &mut app.tabs[app.active];
    tab.search.matches.clear();
    tab.search.idx = -1;
    if tab.search.query.is_empty() {
        app.dirty = true;
        return;
    }
    tab.search.matches = tab.term.search_all(&tab.search.query, SEARCH_MAX);
    if !tab.search.matches.is_empty() {
        tab.search.idx = 0;
        tab.term.scroll_to_abs_row(tab.search.matches[0].abs_row);
    }
    app.dirty = true;
}

fn search_toggle(app: &mut App) {
    let tab = &mut app.tabs[app.active];
    if tab.search.active {
        tab.search.reset();
    } else {
        tab.search.reset();
        tab.search.active = true;
    }
    cmd_clear(app);
    app.dirty = true;
}

fn search_key(app: &mut App, code: u32, cp: u32, mods: u32) -> bool {
    let tab = &mut app.tabs[app.active];
    if code == 4 || ((mods & 2) != 0 && cp == b'c' as u32) {
        tab.search.reset();
        app.dirty = true;
        return false;
    }
    if code == 3 {
        tab.search.query.pop();
        search_apply(app);
        return true;
    }
    if code == 1 {
        let n = tab.search.matches.len();
        if n > 0 {
            let shift = (mods & 1) != 0;
            let cur = tab.search.idx;
            let next = if shift {
                if cur <= 0 { n as i64 - 1 } else { cur - 1 }
            } else if cur < 0 || cur + 1 >= n as i64 {
                0
            } else {
                cur + 1
            };
            tab.search.idx = next;
            tab.term
                .scroll_to_abs_row(tab.search.matches[next as usize].abs_row);
        }
        app.dirty = true;
        return true;
    }
    if code == 13 {
        tab.term.scroll_delta(app.rows as i64);
        app.dirty = true;
        return true;
    }
    if code == 14 {
        tab.term.scroll_delta(-(app.rows as i64));
        app.dirty = true;
        return true;
    }
    true
}

fn search_text(app: &mut App, bytes: &[u8]) {
    let tab = &mut app.tabs[app.active];
    if bytes.is_empty() || tab.search.query.len() + bytes.len() > SEARCH_QUERY_MAX {
        return;
    }
    if let Ok(s) = std::str::from_utf8(bytes) {
        tab.search.query.push_str(s);
        search_apply(app);
    }
}

fn url_char_ok(b: u8) -> bool {
    !(b == b' '
        || b == b'\t'
        || b < 32
        || b == b'"'
        || b == b'\''
        || b == b'<'
        || b == b'>'
        || b == b'('
        || b == b')'
        || b == b'['
        || b == b']'
        || b == b'{'
        || b == b'}')
}

fn url_trim_end(s: &str) -> &str {
    let mut end = s.len();
    while end > 0 {
        let b = s.as_bytes()[end - 1];
        if b == b'.' || b == b',' || b == b';' || b == b':' || b == b'!' || b == b'?' {
            end -= 1;
        } else {
            break;
        }
    }
    &s[..end]
}

fn url_at(row_text: &str, col: usize) -> Option<&str> {
    if row_text.is_empty() {
        return None;
    }
    let bytes = row_text.as_bytes();
    let mut bpos = 0usize;
    let mut cell = 0usize;
    while cell < col && bpos < bytes.len() {
        let b = bytes[bpos];
        let adv = if b < 0x80 {
            1
        } else if b & 0xE0 == 0xC0 {
            2
        } else if b & 0xF0 == 0xE0 {
            3
        } else if b & 0xF8 == 0xF0 {
            4
        } else {
            1
        };
        if bpos + adv > bytes.len() {
            break;
        }
        bpos += adv;
        cell += 1;
    }
    if bpos >= bytes.len() {
        return None;
    }
    let mut start = bpos;
    while start > 0 && url_char_ok(bytes[start - 1]) {
        start -= 1;
    }
    let mut end = bpos;
    while end < bytes.len() && url_char_ok(bytes[end]) {
        end += 1;
    }
    if end <= start {
        return None;
    }
    let token = url_trim_end(&row_text[start..end]);
    if (token.starts_with("https://")
        || token.starts_with("http://")
        || token.starts_with("file://")
        || token.starts_with("mailto:"))
        && token.len() > 8
    {
        Some(token)
    } else {
        None
    }
}

fn open_link_at(app: &App, x: u32, y: u32) -> bool {
    let tab = &app.tabs[app.active];
    if y < app.pad_y {
        return false;
    }
    let view_row = ((y - app.pad_y) / app.cell_h) as usize;
    if view_row < app.tab_bar_rows {
        return false;
    }
    let row = (view_row - app.tab_bar_rows).min(app.rows - 1);
    let col = if x <= app.pad_x {
        0
    } else {
        (((x - app.pad_x) / app.cell_w) as usize).min(app.cols - 1)
    };
    let abs = tab.term.abs_top() + row as u64;
    if let Some(uri) = tab.term.hyperlink_at(abs, col)
        && util::open_uri(uri)
    {
        return true;
    }
    let text = tab.term.row_text(abs);
    if let Some(uri) = url_at(&text, col)
        && util::open_uri(uri)
    {
        return true;
    }
    false
}

fn copy_selection(app: &App, host: &mut Host) {
    let tab = &app.tabs[app.active];
    if !tab.sel.active {
        return;
    }
    if tab.sel.anchor_row == tab.sel.focus_row && tab.sel.anchor_col == tab.sel.focus_col {
        return;
    }
    let a_start = sel_le(
        tab.sel.anchor_row,
        tab.sel.anchor_col,
        tab.sel.focus_row,
        tab.sel.focus_col,
    );
    let sr = if a_start {
        tab.sel.anchor_row
    } else {
        tab.sel.focus_row
    };
    let sc = if a_start {
        tab.sel.anchor_col
    } else {
        tab.sel.focus_col
    };
    let er = if a_start {
        tab.sel.focus_row
    } else {
        tab.sel.anchor_row
    };
    let ec = if a_start {
        tab.sel.focus_col
    } else {
        tab.sel.anchor_col
    };
    let mut out = Vec::new();
    let mut r = sr;
    while r <= er && r - sr < 4096 {
        if r > sr {
            out.push(b'\n');
        }
        let c0 = if r == sr { sc } else { 0 };
        let c1 = if r == er { ec } else { app.cols - 1 };
        let mut col = c0;
        while col <= c1 && col < app.cols {
            if let Some(cell) = tab.term.cell_at_abs(r, col)
                && cell.flags & vt::CELL_WIDE_TAIL == 0
            {
                let cp = if cell.cp == 0 { 32 } else { cell.cp };
                if let Some(ch) = char::from_u32(cp) {
                    let mut buf = [0u8; 4];
                    out.extend_from_slice(ch.encode_utf8(&mut buf).as_bytes());
                }
                if cell.flags & vt::CELL_WIDE != 0 && col < c1 && col + 1 < app.cols {
                    col += 1;
                }
            }
            col += 1;
        }
        r += 1;
    }
    if !out.is_empty() {
        host.clipboard_set(&out);
    }
}

fn paste_clipboard(app: &mut App, host: &mut Host) {
    let tab = &mut app.tabs[app.active];
    let mut buf = [0u8; 65536];
    let len = host.clipboard_get(&mut buf);
    if len == 0 {
        return;
    }
    if tab.term.viewport_offset() > 0 {
        tab.term.scroll_to_bottom();
        app.dirty = true;
    }
    let txt = String::from_utf8_lossy(&buf[..len]);
    let enc = tab.term.encode_paste(&txt);
    tab.pty.write(&enc);
    touch(app);
}

fn touch(app: &mut App) {
    app.cursor_on = true;
    app.dirty = true;
}

fn drain_tab_static(tab: &mut Tab) {
    let rep = tab.term.take_replies();
    if !rep.is_empty() {
        tab.pty.write(&rep);
    }
}

fn handle_key(
    app: &mut App,
    host: &mut Host,
    code: u32,
    cp: u32,
    mods: u32,
    _repeat: bool,
    now_ns: u64,
) {
    let ctrl = (mods & 2) != 0;
    let alt = (mods & 4) != 0;
    let shift = (mods & 1) != 0;
    let superk = (mods & 8) != 0;
    let lower = if cp >= 'A' as u32 && cp <= 'Z' as u32 {
        cp + 32
    } else {
        cp
    };
    if ctrl && shift && code == 0 {
        if lower == 'c' as u32 {
            copy_selection(app, host);
            touch(app);
            return;
        }
        if lower == 'v' as u32 {
            paste_clipboard(app, host);
            cmd_clear(app);
            return;
        }
    }
    if shift && !ctrl && !alt && !superk {
        if code == 13 {
            let rows = app.rows as i64;
            app.tabs[app.active].term.scroll_delta(rows);
            app.dirty = true;
            return;
        }
        if code == 14 {
            let rows = app.rows as i64;
            app.tabs[app.active].term.scroll_delta(-rows);
            app.dirty = true;
            return;
        }
    }
    if superk {
        return;
    }
    if code == 25 && !ctrl && !alt && !shift {
        app.fullscreen = !app.fullscreen;
        host.set_fullscreen(app.fullscreen);
        return;
    }
    if code == 1
        && !ctrl
        && !alt
        && !superk
        && cmd_is_config(app)
        && !app.tabs[app.active].term.modes.alt_screen
    {
        let tab = &app.tabs[app.active];
        let act = cmd_config_action(&tab.cmd[..tab.cmd_len], tab.cmd_overflow);
        cmd_erase_shell(app);
        cmd_clear(app);
        if act == 2 {
            app.want_reload = true;
        } else {
            app.want_config = true;
        }
        return;
    }
    match code {
        3 => cmd_backspace(app),
        0 if !ctrl => {}
        _ => {
            let t = &mut app.tabs[app.active];
            t.cmd_len = 0;
            t.cmd_overflow = false;
        }
    }
    let named = code != 0;
    let send = named || (ctrl && !alt);
    if !send {
        return;
    }
    let tab = &mut app.tabs[app.active];
    if tab.term.viewport_offset() > 0 {
        tab.term.scroll_to_bottom();
    }
    let key = match code {
        0 => Some(Key::Char(cp)),
        1 => Some(Key::Enter),
        2 => Some(Key::Tab),
        3 => Some(Key::Backspace),
        4 => Some(Key::Escape),
        5 => Some(Key::Insert),
        6 => Some(Key::Delete),
        7 => Some(Key::Left),
        8 => Some(Key::Right),
        9 => Some(Key::Up),
        10 => Some(Key::Down),
        11 => Some(Key::Home),
        12 => Some(Key::End),
        13 => Some(Key::PageUp),
        14 => Some(Key::PageDown),
        17..=26 => Some(Key::F((code - 14) as u8)),
        _ => None,
    };
    if let Some(k) = key {
        let bytes = tab.term.encode_key(k, ctrl, alt, shift);
        if !bytes.is_empty() {
            tab.pty.write(&bytes);
        }
        touch(app);
    }
    let _ = now_ns;
}

fn handle_text(app: &mut App, text: &[u8], mods: u32) {
    if text.is_empty() {
        return;
    }
    if (mods & 2) != 0 || (mods & 8) != 0 {
        return;
    }
    let tab = &mut app.tabs[app.active];
    if tab.term.viewport_offset() > 0 {
        tab.term.scroll_to_bottom();
    }
    if (mods & 4) != 0 {
        tab.cmd_len = 0;
        tab.cmd_overflow = false;
        tab.pty.write(&[27]);
    } else {
        cmd_append(app, text);
    }
    let tab = &mut app.tabs[app.active];
    tab.pty.write(text);
    touch(app);
}

struct ViewPos {
    col: usize,
    row: usize,
    view_row: usize,
}

fn cell_at_view(app: &App, x: u32, y: u32) -> ViewPos {
    let col = if x <= app.pad_x {
        0
    } else {
        (((x - app.pad_x) / app.cell_w) as usize).min(app.cols - 1)
    };
    let total = app.rows + app.tab_bar_rows;
    let view_row = if y <= app.pad_y {
        0
    } else {
        (((y - app.pad_y) / app.cell_h) as usize).min(total.saturating_sub(1))
    };
    let row = if view_row < app.tab_bar_rows {
        0
    } else {
        (view_row - app.tab_bar_rows).min(app.rows - 1)
    };
    ViewPos { col, row, view_row }
}

fn mouse_button(sdl_button: u32) -> u8 {
    match sdl_button {
        1 => 0,
        3 => 1,
        2 => 2,
        _ => 3,
    }
}

fn handle_mouse_down(app: &mut App, x: u32, y: u32, button: u32, ctrl_click: bool, now_ns: u64) {
    if ctrl_click && button == 1 && open_link_at(app, x, y) {
        return;
    }
    let pos = cell_at_view(app, x, y);
    let tab = &mut app.tabs[app.active];
    if tab.term.modes.mouse_tracking != 0 {
        let enc = tab.term.encode_mouse(
            mouse_button(button),
            true,
            pos.col,
            pos.row,
            false,
            false,
            false,
        );
        tab.pty.write(&enc);
        return;
    }
    if button != 1 {
        return;
    }
    let abs_row = tab.term.abs_top() + pos.row as u64;
    tab.sel = Sel {
        active: true,
        anchor_row: abs_row,
        anchor_col: pos.col,
        focus_row: abs_row,
        focus_col: pos.col,
    };
    tab.dragging = true;
    app.dirty = true;
    touch(app);
    let _ = now_ns;
}

fn handle_mouse_move(app: &mut App, x: u32, y: u32, left_down: bool, now_ns: u64) {
    let _ = now_ns;
    let pos = cell_at_view(app, x, y);
    let tab = &mut app.tabs[app.active];
    if tab.term.modes.mouse_tracking != 0 {
        if left_down && (tab.term.modes.mouse_tracking == 2 || tab.term.modes.mouse_tracking == 3) {
            let enc =
                tab.term
                    .encode_mouse(mouse_button(1), true, pos.col, pos.row, false, false, false);
            tab.pty.write(&enc);
        }
        return;
    }
    if !tab.dragging {
        return;
    }
    let abs_row = tab.term.abs_top() + pos.row as u64;
    if abs_row != tab.sel.focus_row || pos.col != tab.sel.focus_col {
        tab.sel.focus_row = abs_row;
        tab.sel.focus_col = pos.col;
        app.dirty = true;
    }
}

fn handle_mouse_up(app: &mut App, x: u32, y: u32, button: u32) {
    let pos = cell_at_view(app, x, y);
    let tab = &mut app.tabs[app.active];
    if tab.term.modes.mouse_tracking != 0 {
        let enc = tab.term.encode_mouse(
            mouse_button(button),
            false,
            pos.col,
            pos.row,
            false,
            false,
            false,
        );
        tab.pty.write(&enc);
    }
    tab.dragging = false;
}

fn tab_index_at_col(app: &App, col: usize) -> Option<usize> {
    if app.tab_bar_rows == 0 || col < 1 {
        return None;
    }
    let slot_w = 12;
    let max_slots = if app.cols >= 4 {
        (app.cols - 2) / slot_w
    } else {
        1
    };
    if max_slots == 0 {
        return None;
    }
    let rel = col - 1;
    let slot = rel / slot_w;
    if slot >= max_slots || rel % slot_w >= slot_w - 1 {
        return None;
    }
    let start = if app.active >= max_slots {
        app.active - max_slots + 1
    } else {
        0
    };
    let ti = start + slot;
    if ti < app.tabs.len() { Some(ti) } else { None }
}

pub fn run_cli(args: &[String]) -> u8 {
    let a = parse_args(args);
    if let Some(msg) = &a.error_msg {
        util::err(&format!("crimson: {}\n", msg));
        util::err(usage());
        return 2;
    }
    if a.help {
        util::out(usage());
        return 0;
    }
    if a.version {
        util::out(&format!("{}\n", theme::tagline()));
        return 0;
    }
    if a.screenshot.is_some() {
        return run_screenshot(&a);
    }
    run_interactive(&a)
}

pub fn run_screenshot(args: &Args) -> u8 {
    let cfg = effective_config(args);
    let t = theme::theme_for(cfg.mode, cfg.scheme);
    let Some((mut h, metrics)) = Host::new(FONT_PX * 2) else {
        util::err("crimson: failed to initialize native GPU capture\n");
        return 1;
    };
    let cw = metrics[0];
    let ch = metrics[1];
    let pad = PAD_X * 2;
    let cols = 100usize;
    let rows = 44usize;
    let w = cols as u32 * cw + pad * 2;
    let hgt = rows as u32 * ch + pad * 2;
    if !h.open_capture(w, hgt) {
        util::err("crimson: failed to open native GPU capture target\n");
        h.close();
        return 1;
    }
    let mut term = Terminal::new(rows, cols, cfg.scrollback as usize);
    if let Some(command) = &args.cmd {
        let cwd = args.dir.as_deref().unwrap_or("");
        let Ok(mut pt) = pty::spawn(cwd, Some(command), rows as u64, cols as u64, cfg.shell, "")
        else {
            util::err("crimson: failed to start command\n");
            h.close();
            return 1;
        };
        let start_ns = util::now_ns();
        let mut last_rx_ns = start_ns;
        let mut saw = false;
        let mut eof = false;
        let mut buf = [0u8; 65536];
        while util::now_ns() - start_ns < 3_000_000_000 {
            let tnow = util::now_ns();
            if !eof {
                match pty::read_nonblock(pt.handle(), &mut buf) {
                    pty::ReadStatus::Data(n) => {
                        term.feed(&buf[..n]);
                        let rep = term.take_replies();
                        if !rep.is_empty() {
                            pt.write(&rep);
                        }
                        saw = true;
                        last_rx_ns = tnow;
                    }
                    pty::ReadStatus::Eof => eof = true,
                    pty::ReadStatus::WouldBlock => {}
                }
            }
            if eof {
                break;
            }
            if saw && tnow - last_rx_ns >= 180_000_000 {
                break;
            }
            util::sleep_ms(3);
        }
        pt.close();
    } else {
        term.feed(demo_text().as_bytes());
    }
    if util::env_var("CRIMSON_TRACE").is_some() {
        for dr in 0..rows {
            util::trace_fmt(format_args!(
                "row {}={}",
                dr,
                term.row_text(term.abs_top() + dr as u64).trim()
            ));
        }
    }
    let mut cells = vec![0u32; cols * rows * 4];
    build_cells_into(
        &term,
        t,
        cols,
        rows,
        0,
        rows,
        &Sel::default(),
        true,
        &Search::default(),
        &mut cells,
    );
    let ok = h.render(
        &cells,
        cols as u64,
        rows as u64,
        cw,
        ch,
        pad,
        pad,
        t.bg.pack(),
        t.cursor.pack(),
    );
    let saved = ok && h.save_png(args.screenshot.as_deref().unwrap());
    h.close();
    if saved { 0 } else { 1 }
}

pub fn run_interactive(args: &Args) -> u8 {
    let t_boot = util::now_ns();
    let trace_on = util::env_var("CRIMSON_TRACE").is_some();
    let fs_test_ms: u64 = util::env_var("CRIMSON_TEST_FULLSCREEN_MS")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    let exit_test_ms: u64 = util::env_var("CRIMSON_TEST_EXIT_MS")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    let mut cfg = effective_config(args);
    let t = theme::theme_for(cfg.mode, cfg.scheme);
    let Some((mut host, metrics)) = Host::new(FONT_PX) else {
        util::err("crimson: failed to initialize fonts\n");
        return 1;
    };
    let cw = metrics[0];
    let ch = metrics[1];
    let baseline = metrics[2];
    cfg = cfg.clamp();
    let cols = cfg.cols as usize;
    let view_rows = cfg.rows as usize;
    let win_w = cols as u32 * cw + PAD_X * 2;
    let win_h = view_rows as u32 * ch + PAD_Y * 2;
    let hidden = util::env_var("CRIMSON_TEST_HIDDEN").is_some();
    if !host.open("Crimson", win_w, win_h, hidden) {
        util::err("crimson: failed to open native GPU window\n");
        host.close();
        return 1;
    }
    if trace_on {
        util::trace_fmt(format_args!(
            "gpu={} cell={}x{} baseline={} open_ms={}",
            host.gpu_name(),
            cw,
            ch,
            baseline,
            (util::now_ns() - t_boot) / 1_000_000
        ));
    }
    let control_path = config::control_path();
    let _ = config::control_take(&control_path);
    let cmd_mode = args.cmd.is_some();
    let no_session =
        cmd_mode || args.dir.is_some() || util::env_var("CRIMSON_NO_SESSION").is_some();
    let session_enabled = !no_session;
    let restored = if session_enabled {
        Session::load()
    } else {
        Session::default()
    };
    let initial_bar = if session_enabled && restored.tabs.len() > 1 {
        1
    } else {
        0
    };
    let rows = if initial_bar == 1 && view_rows > 1 {
        view_rows - 1
    } else {
        view_rows
    };
    let queue: Arc<Mutex<VecDeque<Chunk>>> = Arc::new(Mutex::new(VecDeque::new()));
    let mut app = App {
        control_path: control_path.clone(),
        theme: t,
        config: cfg,
        tabs: Vec::new(),
        active: 0,
        next_tab_id: 0,
        cols,
        rows,
        tab_bar_rows: initial_bar,
        view_rows,
        cell_w: cw,
        cell_h: ch,
        pad_x: PAD_X,
        pad_y: PAD_Y,
        dirty: true,
        focused: true,
        cursor_on: true,
        fullscreen: false,
        want_config: false,
        want_reload: false,
        queue,
    };
    let mut active_cfg = cfg;
    if session_enabled && !restored.tabs.is_empty() {
        for cwd in restored.tabs.iter().take(MAX_TABS) {
            let _ = app.create_tab(cwd, None, rows, cols, false);
        }
        if (restored.active as usize) < app.tabs.len() {
            app.active = restored.active as usize;
        }
    }
    if app.tabs.is_empty() {
        let cwd = args.dir.clone().unwrap_or_default();
        if !app.create_tab(&cwd, args.cmd.as_deref(), rows, cols, true) {
            util::err("crimson: failed to start shell\n");
            while let Some(mut tab) = app.tabs.pop() {
                app.stop_tab(&mut tab);
            }
            host.close();
            return 1;
        }
    }
    app.sync_tab_bar();
    if args.demo {
        app.tabs[app.active].term.feed(demo_text().as_bytes());
        app.dirty = true;
    }
    update_window_title(&app, &mut host);
    if trace_on {
        util::trace_fmt(format_args!(
            "tabs={} active={} term_rows={} view_rows={}",
            app.tabs.len(),
            app.active,
            app.rows,
            view_rows
        ));
    }
    let config_path = config::config_path()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();
    let mut config_ui = CfgSession::new(active_cfg, &config_path);
    let cfg_override = args.mode.is_some() || args.scheme.is_some();
    let mut config_open = false;
    let mut cells: Vec<u32> = Vec::new();
    let mut cfg_cells: Vec<u32> = Vec::new();
    let mut events: [Event; 64] = std::array::from_fn(|_| Event::default());
    let mut open = true;
    let mut first_frame = true;
    let mut input_dirty = false;
    let mut has_presented = false;
    let mut last_present_ns = 0u64;
    let mut cursor_on = true;
    let mut next_blink_ns = t_boot + BLINK_NS;
    let mut close_after_render = false;
    let mut next_cfg_poll_ns = t_boot + CONFIG_POLL_NS;
    let mut fs_stage = 0u32;

    while open {
        let now = util::now_ns();
        let ctl = config::control_take(&control_path);
        if ctl == config::CONTROL_RELOAD {
            active_cfg = config::config_load();
            app.apply_config_live(&mut host, active_cfg);
            if config_open {
                config_ui.sync(active_cfg);
            }
            app.dirty = true;
            input_dirty = true;
            if trace_on {
                util::trace_fmt(format_args!(
                    "config reloaded by command mode={} scheme={}",
                    theme::mode_name(active_cfg.mode),
                    theme::scheme_name(active_cfg.scheme)
                ));
            }
        } else if ctl == config::CONTROL_OPEN && !config_open {
            config_open = true;
            config_ui.reset(active_cfg);
            host.set_title("Crimson Config");
            app.tabs[app.active].sel.active = false;
            app.tabs[app.active].dragging = false;
            app.dirty = true;
            input_dirty = true;
            if trace_on {
                util::trace("config overlay opened by CRIMSON_CONTROL_FILE");
            }
        }
        if exit_test_ms > 0 && now >= t_boot + exit_test_ms * 1_000_000 {
            if session_enabled {
                save_app_session(&app);
            }
            break;
        }
        if !cfg_override && now >= next_cfg_poll_ns {
            next_cfg_poll_ns = now + CONFIG_POLL_NS;
            let disk_cfg = config::config_load();
            if disk_cfg != active_cfg {
                active_cfg = disk_cfg;
                app.apply_config_live(&mut host, active_cfg);
                if config_open {
                    config_ui.sync(active_cfg);
                }
                if trace_on {
                    util::trace_fmt(format_args!(
                        "config hot-reload mode={} scheme={}",
                        theme::mode_name(active_cfg.mode),
                        theme::scheme_name(active_cfg.scheme)
                    ));
                }
            }
        }
        if fs_test_ms > 0 {
            let el = now.saturating_sub(t_boot);
            if fs_stage == 0 && el >= fs_test_ms * 1_000_000 {
                fs_stage = 1;
                if trace_on {
                    util::trace("test: fullscreen on");
                }
                host.set_fullscreen(true);
            } else if fs_stage == 1 && el >= fs_test_ms * 2_000_000 {
                fs_stage = 2;
                if trace_on {
                    util::trace("test: fullscreen off");
                }
                host.set_fullscreen(false);
            } else if fs_stage == 2 && el >= fs_test_ms * 3_000_000 {
                fs_stage = 3;
                if trace_on {
                    util::trace("test: fullscreen on (2)");
                }
                host.set_fullscreen(true);
            }
        }
        // Drain PTY output.
        let mut got_active = false;
        let mut batch_chunks = 0u64;
        let mut batch_bytes = 0u64;
        loop {
            let chunk = {
                let mut q = app.queue.lock().unwrap();
                q.pop_front()
            };
            let Some(chunk) = chunk else { break };
            let Some(ti) = app.find_tab(chunk.tab_id) else {
                continue;
            };
            if chunk.eof {
                if app.tabs.len() == 1 {
                    app.tabs[ti].exited = true;
                    close_after_render = true;
                    if session_enabled {
                        let empty = Session::default();
                        empty.save();
                    }
                    app.dirty = true;
                } else {
                    let was_active = ti == app.active;
                    app.drop_tab(ti);
                    if session_enabled {
                        save_app_session(&app);
                    }
                    if was_active {
                        update_window_title(&app, &mut host);
                        cursor_on = true;
                        next_blink_ns = now + BLINK_NS;
                    }
                    app.dirty = true;
                }
            } else if !chunk.data.is_empty() {
                app.tabs[ti].term.feed(&chunk.data);
                drain_tab_static(&mut app.tabs[ti]);
                let old_title = app.tabs[ti].title.clone();
                refresh_tab_title(&mut app, ti);
                batch_chunks += 1;
                batch_bytes += chunk.data.len() as u64;
                if ti == app.active {
                    got_active = true;
                } else if old_title != app.tabs[ti].title {
                    app.dirty = true;
                }
            }
        }
        if got_active {
            if !config_open {
                update_window_title(&app, &mut host);
                cursor_on = true;
                next_blink_ns = now + BLINK_NS;
                app.dirty = true;
            }
            if trace_on {
                util::trace_fmt(format_args!(
                    "pty batch chunks={} bytes={}",
                    batch_chunks, batch_bytes
                ));
            }
        }
        if !config_open && now >= next_blink_ns {
            if active_cfg.blink {
                if app.focused {
                    cursor_on = !cursor_on;
                } else {
                    cursor_on = true;
                }
                next_blink_ns = now + BLINK_NS;
                app.dirty = true;
            } else {
                if !cursor_on {
                    cursor_on = true;
                    app.dirty = true;
                }
                next_blink_ns = now + 1_000_000_000;
            }
        }
        app.cursor_on = cursor_on;
        let need_draw = app.dirty || first_frame || input_dirty || close_after_render;
        let now_frame = util::now_ns();
        let frame_due = first_frame
            || !has_presented
            || input_dirty
            || close_after_render
            || now_frame >= last_present_ns + FRAME_MIN_NS;
        if need_draw && frame_due {
            app.dirty = false;
            first_frame = false;
            input_dirty = false;
            let total_rows = app.rows + app.tab_bar_rows;
            let n4 = app.cols * total_rows * 4;
            if cells.len() < n4 {
                cells.resize(n4, 0);
            }
            cells[..n4].fill(0);
            let tb0 = util::now_ns();
            if config_open {
                let need_cfg = config::cells_needed();
                if cfg_cells.len() < need_cfg {
                    cfg_cells.resize(need_cfg, 0);
                }
                cfg_cells[..need_cfg].fill(0);
                config_ui.render(
                    &mut cfg_cells[..need_cfg],
                    &mut cells[..n4],
                    app.cols,
                    total_rows,
                );
            } else {
                build_cells(&app, &mut cells[..n4]);
            }
            let render_bg = if config_open {
                config::backdrop(app.theme)
            } else {
                app.theme.bg.pack()
            };
            let t0 = util::now_ns();
            let ok = host.render(
                &cells[..n4],
                app.cols as u64,
                total_rows as u64,
                app.cell_w,
                app.cell_h,
                app.pad_x,
                app.pad_y,
                render_bg,
                app.theme.cursor.pack(),
            );
            let t1 = util::now_ns();
            if !ok {
                app.dirty = true;
            }
            has_presented = true;
            last_present_ns = t1;
            if trace_on {
                util::trace_fmt(format_args!(
                    "frame build_us={} render_us={} ok={} since_boot_ms={} cols={} rows={} tabs={}",
                    if t0 >= tb0 { (t0 - tb0) / 1000 } else { 0 },
                    if t1 >= t0 { (t1 - t0) / 1000 } else { 0 },
                    if ok { 1 } else { 0 },
                    if t1 >= t_boot {
                        (t1 - t_boot) / 1_000_000
                    } else {
                        0
                    },
                    app.cols,
                    app.rows,
                    app.tabs.len()
                ));
            }
            if close_after_render {
                break;
            }
        }
        // Wait for input / PTY wake / deadline.
        let now_wait = util::now_ns();
        let still_dirty = app.dirty || first_frame || input_dirty;
        let draw_now = first_frame
            || !has_presented
            || input_dirty
            || now_wait >= last_present_ns + FRAME_MIN_NS;
        let wait_ms0: u64 = if still_dirty && !draw_now {
            let due_ns = last_present_ns + FRAME_MIN_NS;
            let rem_ns = due_ns.saturating_sub(now_wait);
            let ms = rem_ns.div_ceil(1_000_000);
            if ms < 1 { 1 } else { ms }
        } else {
            let blink_rem = if next_blink_ns > now_wait {
                (next_blink_ns - now_wait).div_ceil(1_000_000)
            } else {
                0
            };
            if blink_rem == 0 {
                0
            } else if blink_rem > MAX_WAIT_MS {
                MAX_WAIT_MS
            } else {
                blink_rem
            }
        };
        let mut poll_ms = MAX_WAIT_MS;
        if !cfg_override {
            let rem = next_cfg_poll_ns.saturating_sub(now_wait);
            poll_ms = rem.div_ceil(1_000_000);
        }
        let wait_ms = poll_ms.min(wait_ms0);
        let count = host.wait_events(&mut events, wait_ms as u32);
        for ev in events.iter().take(count) {
            if trace_on {
                util::trace_fmt(format_args!(
                    "ev kind={} a={} b={} c={} d={}",
                    ev.kind, ev.a, ev.b, ev.c, ev.d
                ));
            }
            if ev.kind == host::EV_QUIT {
                if session_enabled {
                    save_app_session(&app);
                }
                open = false;
                break;
            }
            let ev_now = util::now_ns();
            if ev.kind == host::EV_RESIZE {
                let w = ev.a;
                let hgt = ev.b;
                let new_cols = if w > PAD_X * 2 {
                    ((w - PAD_X * 2) / app.cell_w) as usize
                } else {
                    1
                };
                let new_view = if hgt > PAD_Y * 2 {
                    ((hgt - PAD_Y * 2) / app.cell_h) as usize
                } else {
                    2
                };
                let new_rows = if new_view > app.tab_bar_rows {
                    new_view - app.tab_bar_rows
                } else {
                    1
                };
                if new_cols != app.cols || new_rows != app.rows {
                    app.cols = new_cols;
                    app.rows = new_rows;
                    app.view_rows = new_rows + app.tab_bar_rows;
                    for tab in app.tabs.iter_mut() {
                        tab.sel.active = false;
                        tab.dragging = false;
                        tab.term.resize(new_rows, new_cols);
                        let rep = tab.term.take_replies();
                        if !rep.is_empty() {
                            tab.pty.write(&rep);
                        }
                        tab.pty.resize(new_rows as u64, new_cols as u64);
                    }
                    app.dirty = true;
                    input_dirty = true;
                }
            } else if ev.kind == host::EV_KEYDOWN {
                if config_open {
                    let act = config_ui.key(ev.a, ev.b, ev.c);
                    if (act & config::ACT_CHANGED) != 0 {
                        active_cfg = config_ui.config();
                        app.apply_config_live(&mut host, active_cfg);
                        if trace_on {
                            util::trace_fmt(format_args!(
                                "config hot-reload mode={} scheme={}",
                                theme::mode_name(active_cfg.mode),
                                theme::scheme_name(active_cfg.scheme)
                            ));
                        }
                    }
                    if (act & config::ACT_CLOSE) != 0 {
                        config_open = false;
                        app.tabs[app.active].sel.active = false;
                        app.tabs[app.active].dragging = false;
                        app.cursor_on = true;
                        cursor_on = true;
                        next_blink_ns = ev_now + BLINK_NS;
                        update_window_title(&app, &mut host);
                        app.dirty = true;
                    } else {
                        app.dirty = true;
                    }
                    input_dirty = true;
                } else {
                    let ctrl = (ev.c & 2) != 0;
                    let shift = (ev.c & 1) != 0;
                    let lower = if ev.b >= 'A' as u32 && ev.b <= 'Z' as u32 {
                        ev.b + 32
                    } else {
                        ev.b
                    };
                    let mut handled = false;
                    if ctrl && shift && ev.a == 0 && lower == 't' as u32 {
                        handled = true;
                        if app.tabs.len() < MAX_TABS {
                            let cur_tab = &app.tabs[app.active];
                            let raw_cwd = if !cur_tab.term.cwd().is_empty() {
                                cur_tab.term.cwd()
                            } else {
                                cur_tab.cwd.as_bytes()
                            };
                            let cwd = clean_cwd(raw_cwd);
                            if app.create_tab(&cwd, None, app.rows, app.cols, true) {
                                app.sync_tab_bar();
                                cmd_clear(&mut app);
                                update_window_title(&app, &mut host);
                                if session_enabled {
                                    save_app_session(&app);
                                }
                                cursor_on = true;
                                next_blink_ns = ev_now + BLINK_NS;
                                app.dirty = true;
                                input_dirty = true;
                            }
                        }
                    } else if ctrl && shift && ev.a == 0 && lower == 'w' as u32 {
                        handled = true;
                        if app.tabs.len() > 1 {
                            app.drop_tab(app.active);
                            update_window_title(&app, &mut host);
                            if session_enabled {
                                save_app_session(&app);
                            }
                            cmd_clear(&mut app);
                            cursor_on = true;
                            next_blink_ns = ev_now + BLINK_NS;
                            app.dirty = true;
                            input_dirty = true;
                        } else {
                            if session_enabled {
                                let empty = Session::default();
                                empty.save();
                            }
                            close_after_render = true;
                            app.dirty = true;
                            input_dirty = true;
                        }
                    } else if ctrl && ev.a == 2 {
                        handled = true;
                        if app.tabs.len() > 1 {
                            let n = app.tabs.len();
                            let cur = app.active;
                            app.active = if shift {
                                if cur == 0 { n - 1 } else { cur - 1 }
                            } else {
                                (cur + 1) % n
                            };
                            cmd_clear(&mut app);
                            update_window_title(&app, &mut host);
                            if session_enabled {
                                save_app_session(&app);
                            }
                            cursor_on = true;
                            next_blink_ns = ev_now + BLINK_NS;
                            app.dirty = true;
                            input_dirty = true;
                        }
                    } else if ctrl && shift && ev.a == 0 && lower == 'f' as u32 {
                        handled = true;
                        search_toggle(&mut app);
                        input_dirty = true;
                    }
                    if !handled {
                        if app.tabs[app.active].search.active {
                            let _ = search_key(&mut app, ev.a, ev.b, ev.c);
                            input_dirty = true;
                        } else {
                            handle_key(&mut app, &mut host, ev.a, ev.b, ev.c, ev.d != 0, ev_now);
                            input_dirty = true;
                            if app.want_config {
                                app.want_config = false;
                                config_open = true;
                                config_ui.reset(active_cfg);
                                host.set_title("Crimson Config");
                                app.tabs[app.active].sel.active = false;
                                app.tabs[app.active].dragging = false;
                                app.dirty = true;
                                input_dirty = true;
                                if trace_on {
                                    util::trace("config overlay opened by command");
                                }
                            }
                            if app.want_reload {
                                app.want_reload = false;
                                active_cfg = config::config_load();
                                app.apply_config_live(&mut host, active_cfg);
                                if config_open {
                                    config_ui.sync(active_cfg);
                                }
                                app.dirty = true;
                                input_dirty = true;
                                if trace_on {
                                    util::trace_fmt(format_args!(
                                        "config reloaded by command mode={} scheme={}",
                                        theme::mode_name(active_cfg.mode),
                                        theme::scheme_name(active_cfg.scheme)
                                    ));
                                }
                            }
                        }
                    }
                }
            } else if ev.kind == host::EV_TEXT {
                if !config_open && ev.text_len > 0 {
                    let txt = &ev.text[..ev.text_len as usize];
                    if app.tabs[app.active].search.active {
                        search_text(&mut app, txt);
                    } else {
                        handle_text(&mut app, txt, ev.c);
                    }
                    input_dirty = true;
                }
            } else if ev.kind == host::EV_MOUSEDOWN {
                let pos = cell_at_view(&app, ev.a, ev.b);
                if config_open {
                    if ev.c == 1 {
                        let act = config_ui.mouse(
                            pos.col,
                            pos.view_row,
                            app.cols,
                            app.rows + app.tab_bar_rows,
                        );
                        if (act & config::ACT_CHANGED) != 0 {
                            active_cfg = config_ui.config();
                            app.apply_config_live(&mut host, active_cfg);
                        }
                        app.dirty = true;
                        input_dirty = true;
                    }
                } else if pos.view_row < app.tab_bar_rows {
                    if ev.c == 1
                        && let Some(ti) = tab_index_at_col(&app, pos.col)
                        && ti != app.active
                    {
                        app.active = ti;
                        cmd_clear(&mut app);
                        update_window_title(&app, &mut host);
                        if session_enabled {
                            save_app_session(&app);
                        }
                        cursor_on = true;
                        next_blink_ns = ev_now + BLINK_NS;
                        app.dirty = true;
                        input_dirty = true;
                    }
                } else {
                    handle_mouse_down(&mut app, ev.a, ev.b, ev.c, (ev.mods & 2) != 0, ev_now);
                    input_dirty = true;
                }
            } else if ev.kind == host::EV_MOUSEMOVE {
                if !config_open {
                    handle_mouse_move(&mut app, ev.a, ev.b, ev.c != 0, ev_now);
                    input_dirty = true;
                }
            } else if ev.kind == host::EV_MOUSEUP {
                if !config_open {
                    handle_mouse_up(&mut app, ev.a, ev.b, ev.c);
                    input_dirty = true;
                }
            } else if ev.kind == host::EV_WHEEL {
                if !config_open {
                    let dx = ev.a as i32;
                    let dy = ev.b as i32;
                    let _ = dx;
                    let tab = &mut app.tabs[app.active];
                    tab.term.scroll_delta(dy as i64 * 3);
                    app.dirty = true;
                    input_dirty = true;
                }
            } else if ev.kind == host::EV_FOCUS {
                app.focused = ev.a != 0;
                if app.focused {
                    cursor_on = true;
                    next_blink_ns = ev_now + BLINK_NS;
                } else {
                    cursor_on = true;
                }
                app.dirty = true;
            }
        }
    }
    while let Some(mut tab) = app.tabs.pop() {
        app.stop_tab(&mut tab);
    }
    util::remove_file(&control_path);
    host.close();
    0
}
