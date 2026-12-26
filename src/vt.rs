use crate::theme::{Rgb, Theme};
use std::collections::{HashMap, VecDeque};

pub const ATTR_BOLD: u16 = 1;
pub const ATTR_ITALIC: u16 = 2;
pub const ATTR_UNDERLINE: u16 = 4;
pub const ATTR_UNDERLINE2: u16 = 8;
pub const ATTR_STRIKE: u16 = 16;
pub const ATTR_OVERLINE: u16 = 32;
pub const ATTR_DIM: u16 = 64;
pub const ATTR_HIDDEN: u16 = 128;
pub const ATTR_REVERSE: u16 = 256;

pub const CELL_WIDE: u8 = 1;
pub const CELL_WIDE_TAIL: u8 = 2;

pub const fn color_indexed(idx: u8) -> u32 {
    0x4000_0000 | idx as u32
}
pub const fn color_rgb(r: u8, g: u8, b: u8) -> u32 {
    0x8000_0000 | ((r as u32) << 16) | ((g as u32) << 8) | b as u32
}
pub fn color_to_rgb(c: u32, t: &Theme, fallback: Rgb) -> Rgb {
    if (c & 0x4000_0000) != 0 {
        t.indexed((c & 0xFF) as u8)
    } else if (c & 0x8000_0000) != 0 {
        Rgb::new(
            ((c >> 16) & 0xFF) as u8,
            ((c >> 8) & 0xFF) as u8,
            (c & 0xFF) as u8,
        )
    } else {
        fallback
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Cell {
    pub cp: u32,
    pub fg: u32,
    pub bg: u32,
    pub attrs: u16,
    pub flags: u8,
    pub link: u32,
}
impl Default for Cell {
    fn default() -> Self {
        Self {
            cp: 32,
            fg: 0,
            bg: 0,
            attrs: 0,
            flags: 0,
            link: 0,
        }
    }
}

#[derive(Clone, Default)]
pub struct Row {
    pub cells: Vec<Cell>,
    pub wrapped: bool,
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum CursorShape {
    Block,
    Bar,
    Underline,
}

#[derive(Clone, Debug)]
pub struct Modes {
    pub app_cursor: bool,
    pub cursor_visible: bool,
    pub auto_wrap: bool,
    pub origin_mode: bool,
    pub insert_mode: bool,
    pub bracketed_paste: bool,
    pub focus_events: bool,
    pub mouse_tracking: u8,
    pub mouse_sgr: bool,
    pub alt_screen: bool,
}
impl Default for Modes {
    fn default() -> Self {
        Self {
            app_cursor: false,
            cursor_visible: true,
            auto_wrap: true,
            origin_mode: false,
            insert_mode: false,
            bracketed_paste: false,
            focus_events: false,
            mouse_tracking: 0,
            mouse_sgr: false,
            alt_screen: false,
        }
    }
}

#[derive(Clone, Default)]
pub struct Style {
    pub fg: u32,
    pub bg: u32,
    pub attrs: u16,
}

pub struct Screen {
    pub lines: VecDeque<Row>,
    pub vh: usize,
    pub vw: usize,
    pub cur_row: usize,
    pub cur_col: usize,
    pub saved_row: usize,
    pub saved_col: usize,
    pub scroll_top: usize,
    pub scroll_bottom: usize,
    pub view_offset: usize,
    pub evicted: u64,
    pub scrollback_limit: usize,
    pub last_cp: u32,
}

impl Screen {
    fn new(vh: usize, vw: usize, limit: usize) -> Self {
        let mut lines = VecDeque::with_capacity(vh.max(1));
        for _ in 0..vh {
            lines.push_back(Row {
                cells: vec![Cell::default(); vw],
                wrapped: false,
            });
        }
        Self {
            lines,
            vh,
            vw,
            cur_row: 0,
            cur_col: 0,
            saved_row: 0,
            saved_col: 0,
            scroll_top: 0,
            scroll_bottom: vh.saturating_sub(1),
            view_offset: 0,
            evicted: 0,
            scrollback_limit: limit,
            last_cp: 32,
        }
    }

    fn base(&self) -> usize {
        self.lines.len().saturating_sub(self.vh)
    }
    pub fn scrollback_len(&self) -> usize {
        self.lines.len().saturating_sub(self.vh)
    }

    fn blank_row(&self) -> Row {
        Row {
            cells: vec![Cell::default(); self.vw],
            wrapped: false,
        }
    }

    fn append_blank(&mut self) {
        let row = self.blank_row();
        self.lines.push_back(row);
    }

    fn evict_oldest(&mut self) {
        self.lines.pop_front();
        self.evicted += 1;
        self.view_offset = self.view_offset.min(self.scrollback_len());
    }

    fn trim_scrollback(&mut self) {
        let max = self.vh + self.scrollback_limit;
        while self.lines.len() > max {
            self.evict_oldest();
        }
        if self.view_offset > self.scrollback_len() {
            self.view_offset = self.scrollback_len();
        }
    }

    fn clear_row_range(row: &mut Row, start: usize, end: usize) {
        let e = end.min(row.cells.len());
        if start >= e {
            return;
        }
        for c in &mut row.cells[start..e] {
            *c = Cell::default();
        }
    }

    fn view_storage(&self, view_row: usize) -> Option<usize> {
        if view_row >= self.vh || self.lines.len() < self.vh {
            return None;
        }
        let top_logical = self.lines.len() - self.vh - self.view_offset;
        Some(top_logical + view_row)
    }
}

#[derive(Copy, Clone, Debug, Default)]
pub struct Match {
    pub abs_row: u64,
    pub start_col: usize,
    pub end_col: usize,
}

#[derive(Copy, Clone, Debug)]
pub struct CursorView {
    pub row: usize,
    pub col: usize,
    pub visible: bool,
    pub shape: CursorShape,
}

#[derive(Copy, Clone, Debug)]
pub enum Key {
    Char(u32),
    Enter,
    Tab,
    Backspace,
    Escape,
    Insert,
    Delete,
    Up,
    Down,
    Left,
    Right,
    Home,
    End,
    PageUp,
    PageDown,
    F(u8),
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
enum ParserState {
    Ground,
    Esc,
    Csi,
    Osc,
    OscEsc,
    Dcs,
    DcsEsc,
    Charset,
}

pub struct Terminal {
    pub primary: Screen,
    pub alt: Screen,
    pub using_alt: bool,
    pub modes: Modes,
    pub style: Style,
    pub cursor_shape: CursorShape,
    title_buf: Vec<u8>,
    cwd_buf: Vec<u8>,
    state: ParserState,
    csi_buf: Vec<u8>,
    osc_buf: Vec<u8>,
    replies: Vec<u8>,
    utf8_cp: u32,
    utf8_need: u8,
    utf8_have: u8,
    wrap_pending: bool,
    current_link: u32,
    next_link_id: u32,
    links: HashMap<u32, String>,
    pub pixel_w: u32,
    pub pixel_h: u32,
}

impl Terminal {
    pub fn new(rows: usize, cols: usize, scrollback: usize) -> Self {
        Self {
            primary: Screen::new(rows, cols, scrollback),
            alt: Screen::new(rows, cols, 0),
            using_alt: false,
            modes: Modes::default(),
            style: Style::default(),
            cursor_shape: CursorShape::Block,
            title_buf: Vec::new(),
            cwd_buf: Vec::new(),
            state: ParserState::Ground,
            csi_buf: Vec::with_capacity(160),
            osc_buf: Vec::new(),
            replies: Vec::new(),
            utf8_cp: 0,
            utf8_need: 0,
            utf8_have: 0,
            wrap_pending: false,
            current_link: 0,
            next_link_id: 1,
            links: HashMap::new(),
            pixel_w: 0,
            pixel_h: 0,
        }
    }

    pub fn rows(&self) -> usize {
        self.primary.vh
    }
    pub fn cols(&self) -> usize {
        self.primary.vw
    }
    fn screen(&self) -> &Screen {
        if self.using_alt {
            &self.alt
        } else {
            &self.primary
        }
    }
    fn screen_mut(&mut self) -> &mut Screen {
        if self.using_alt {
            &mut self.alt
        } else {
            &mut self.primary
        }
    }
    pub fn scrollback_len(&self) -> usize {
        self.screen().scrollback_len()
    }
    pub fn viewport_offset(&self) -> usize {
        self.screen().view_offset
    }
    pub fn set_view_offset(&mut self, off: usize) {
        let s = self.screen_mut();
        s.view_offset = off.min(s.scrollback_len());
    }
    pub fn scroll_delta(&mut self, delta: i64) {
        let s = self.screen_mut();
        let cur = s.view_offset as i64;
        let max = s.scrollback_len() as i64;
        s.view_offset = (cur + delta).clamp(0, max) as usize;
    }
    pub fn scroll_to_bottom(&mut self) {
        self.screen_mut().view_offset = 0;
    }

    pub fn set_scrollback_limit(&mut self, limit: usize) {
        let limit = limit.clamp(100, 20000);
        self.primary.scrollback_limit = limit;
        self.primary.trim_scrollback();
        self.alt.scrollback_limit = 0;
    }

    pub fn scroll_to_abs_row(&mut self, abs_row: u64) {
        let s = self.screen_mut();
        if abs_row < s.evicted {
            s.view_offset = s.scrollback_len();
            return;
        }
        let idx = (abs_row - s.evicted) as usize;
        let base = s.base();
        if idx >= base && idx < base + s.vh {
            s.view_offset = 0;
            return;
        }
        let max_off = s.scrollback_len();
        let off = max_off.saturating_sub(idx.min(max_off));
        s.view_offset = off;
    }

    pub fn cell_at_view(&self, view_row: usize, col: usize) -> Cell {
        let s = self.screen();
        let Some(idx) = s.view_storage(view_row) else {
            return Cell::default();
        };
        if col >= s.vw {
            return Cell::default();
        }
        s.lines[idx].cells[col]
    }

    pub fn cell_at_abs(&self, abs_row: u64, col: usize) -> Option<Cell> {
        let s = self.screen();
        if abs_row < s.evicted {
            return None;
        }
        let idx = (abs_row - s.evicted) as usize;
        if idx >= s.lines.len() {
            return None;
        }
        let row = &s.lines[idx];
        if col >= s.vw {
            return None;
        }
        Some(row.cells[col])
    }

    pub fn abs_top(&self) -> u64 {
        let s = self.screen();
        let n = s.lines.len();
        let top_logical = n.saturating_sub(s.vh).saturating_sub(s.view_offset);
        s.evicted + top_logical as u64
    }

    pub fn cursor_view(&self) -> CursorView {
        let s = self.screen();
        CursorView {
            row: s.cur_row,
            col: s.cur_col,
            visible: self.modes.cursor_visible
                && s.view_offset == 0
                && s.cur_row < s.vh
                && s.cur_col < s.vw,
            shape: self.cursor_shape,
        }
    }

    pub fn title(&self) -> &[u8] {
        &self.title_buf
    }
    pub fn cwd(&self) -> &[u8] {
        &self.cwd_buf
    }
    pub fn take_replies(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.replies)
    }

    fn reply(&mut self, bytes: &[u8]) {
        self.replies.extend_from_slice(bytes);
    }

    // ---- parser ---------------------------------------------------------

    pub fn feed(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.feed_byte(b);
        }
    }

    fn feed_byte(&mut self, b: u8) {
        if self.utf8_need > 0 {
            if (b & 0xC0) == 0x80 {
                self.utf8_cp = (self.utf8_cp << 6) | (b & 0x3F) as u32;
                self.utf8_have += 1;
                if self.utf8_have >= self.utf8_need {
                    let cp = self.utf8_cp;
                    self.utf8_need = 0;
                    self.utf8_have = 0;
                    if self.state == ParserState::Ground {
                        self.put_char(cp);
                    }
                }
                return;
            }
            self.utf8_need = 0;
            self.utf8_have = 0;
        }
        match self.state {
            ParserState::Ground => self.ground_byte(b),
            ParserState::Esc => self.esc_byte(b),
            ParserState::Csi => self.csi_byte(b),
            ParserState::Osc => self.osc_byte(b),
            ParserState::OscEsc => {
                if b == b'\\' {
                    self.finish_osc();
                    self.state = ParserState::Ground;
                } else {
                    if self.osc_buf.len() < 4096 {
                        self.osc_buf.push(0x1b);
                    }
                    self.osc_byte(b);
                }
            }
            ParserState::Dcs => {
                if b == 0x1b {
                    self.state = ParserState::DcsEsc;
                }
            }
            ParserState::DcsEsc => {
                self.state = if b == b'\\' {
                    ParserState::Ground
                } else {
                    ParserState::Dcs
                };
            }
            ParserState::Charset => {
                self.state = ParserState::Ground;
            }
        }
    }

    fn ground_byte(&mut self, b: u8) {
        match b {
            0x00 | 0x7f => {}
            0x07 => {}
            0x08 => {
                let s = self.screen_mut();
                if s.cur_col > 0 {
                    s.cur_col -= 1;
                }
                self.wrap_pending = false;
            }
            0x09 => {
                let s = self.screen_mut();
                let next = ((s.cur_col / 8) + 1) * 8;
                s.cur_col = next.min(s.vw.saturating_sub(1));
                self.wrap_pending = false;
            }
            0x0a..=0x0c => self.line_feed(),
            0x0d => {
                self.screen_mut().cur_col = 0;
                self.wrap_pending = false;
            }
            0x0e | 0x0f => {}
            0x1b => {
                self.state = ParserState::Esc;
                self.csi_buf.clear();
                self.osc_buf.clear();
            }
            _ => {
                if (0x20..0x7f).contains(&b) {
                    self.put_char(b as u32);
                } else if b >= 0x80 {
                    if (b & 0xE0) == 0xC0 {
                        self.utf8_cp = (b & 0x1F) as u32;
                        self.utf8_need = 1;
                        self.utf8_have = 0;
                    } else if (b & 0xF0) == 0xE0 {
                        self.utf8_cp = (b & 0x0F) as u32;
                        self.utf8_need = 2;
                        self.utf8_have = 0;
                    } else if (b & 0xF8) == 0xF0 {
                        self.utf8_cp = (b & 0x07) as u32;
                        self.utf8_need = 3;
                        self.utf8_have = 0;
                    } else {
                        self.put_char(0xFFFD);
                    }
                }
            }
        }
    }

    fn esc_byte(&mut self, b: u8) {
        match b {
            b'[' => {
                self.state = ParserState::Csi;
                self.csi_buf.clear();
            }
            b']' => {
                self.state = ParserState::Osc;
                self.osc_buf.clear();
            }
            b'P' => {
                self.state = ParserState::Dcs;
            }
            b'\\' => {
                self.state = ParserState::Ground;
            }
            b'7' => {
                self.save_cursor();
                self.state = ParserState::Ground;
            }
            b'8' => {
                self.restore_cursor();
                self.state = ParserState::Ground;
            }
            b'M' => {
                self.reverse_index();
                self.state = ParserState::Ground;
            }
            b'D' => {
                self.line_feed();
                self.state = ParserState::Ground;
            }
            b'E' => {
                self.screen_mut().cur_col = 0;
                self.line_feed();
                self.state = ParserState::Ground;
            }
            b'c' => {
                self.reset();
                self.state = ParserState::Ground;
            }
            b'(' | b')' | b'*' | b'+' | b'#' | b'%' => {
                self.state = ParserState::Charset;
            }
            _ => {
                self.state = ParserState::Ground;
            }
        }
    }

    fn csi_byte(&mut self, b: u8) {
        if b == 0x1b {
            self.state = ParserState::Esc;
            return;
        }
        if b == 0x18 || b == 0x1a {
            self.state = ParserState::Ground;
            return;
        }
        if (0x40..=0x7e).contains(&b) {
            let buf = std::mem::take(&mut self.csi_buf);
            self.handle_csi(&buf, b);
            self.csi_buf = buf;
            self.csi_buf.clear();
            self.state = ParserState::Ground;
            return;
        }
        if self.csi_buf.len() < 160 {
            self.csi_buf.push(b);
        }
    }

    fn osc_byte(&mut self, b: u8) {
        if b == 0x07 {
            self.finish_osc();
            self.state = ParserState::Ground;
        } else if b == 0x1b {
            self.state = ParserState::OscEsc;
        } else if b == 0x18 || b == 0x1a {
            self.state = ParserState::Ground;
        } else if self.osc_buf.len() < 4096 {
            self.osc_buf.push(b);
        }
    }

    fn finish_osc(&mut self) {
        let data = std::mem::take(&mut self.osc_buf);
        self.handle_osc(&data);
        self.osc_buf = data;
        self.osc_buf.clear();
    }

    fn handle_osc(&mut self, data: &[u8]) {
        let Some(semi) = data.iter().position(|&b| b == b';') else {
            return;
        };
        let code = String::from_utf8_lossy(&data[..semi]).trim().to_string();
        let body = &data[semi + 1..];
        if code == "0" || code == "2" {
            self.title_buf = body.iter().copied().take(256).collect();
        } else if code == "7" {
            self.cwd_buf = body.iter().copied().take(1024).collect();
        } else if code == "8" {
            let Some(sep) = body.iter().position(|&b| b == b';') else {
                return;
            };
            let uri = &body[sep + 1..];
            if uri.is_empty() {
                self.current_link = 0;
            } else {
                let id = self.next_link_id;
                self.next_link_id = self.next_link_id.wrapping_add(1);
                if self.next_link_id == 0 {
                    self.next_link_id = 1;
                }
                self.links
                    .insert(id, String::from_utf8_lossy(uri).into_owned());
                self.current_link = id;
            }
        } else if (code == "10" || code == "11" || code == "12")
            && String::from_utf8_lossy(body).trim() == "?"
        {
            let t = crate::theme::crimson_theme();
            let c = match code.as_str() {
                "10" => t.fg,
                "11" => t.bg,
                _ => t.cursor,
            };
            let s = format!(
                "\x1b]{};rgb:{:04x}/{:04x}/{:04x}\x1b\\",
                code,
                c.r as u16 * 257,
                c.g as u16 * 257,
                c.b as u16 * 257
            );
            self.reply(s.as_bytes());
        }
    }

    fn parse_params(raw: &[u8]) -> Vec<i64> {
        let mut out = Vec::new();
        if raw.is_empty() {
            return out;
        }
        let mut i = 0;
        while i <= raw.len() && out.len() < 32 {
            let mut val = 0i64;
            let start = i;
            while i < raw.len() && raw[i].is_ascii_digit() {
                val = val * 10 + (raw[i] - b'0') as i64;
                i += 1;
            }
            let _ = start;
            out.push(val);
            if i < raw.len() && (raw[i] == b';' || raw[i] == b':') {
                i += 1;
                if i == raw.len() {
                    out.push(0);
                    break;
                }
            } else {
                break;
            }
        }
        out
    }

    fn pget(p: &[i64], idx: usize, default: i64) -> i64 {
        match p.get(idx) {
            Some(&0) | None => default,
            Some(&v) => v,
        }
    }
    fn pval(p: &[i64], idx: usize) -> i64 {
        p.get(idx).copied().unwrap_or(0)
    }

    fn set_cursor_view(&mut self, row: usize, col: usize) {
        let vh = self.screen().vh;
        let vw = self.screen().vw;
        let s = self.screen_mut();
        s.cur_row = row.min(vh.saturating_sub(1));
        s.cur_col = col.min(vw.saturating_sub(1));
        self.wrap_pending = false;
    }

    fn handle_csi(&mut self, raw: &[u8], final_byte: u8) {
        let mut body = raw;
        let mut private = 0u8;
        if let Some(&b) = body.first()
            && (b == b'?' || b == b'>' || b == b'<' || b == b'=')
        {
            private = b;
            body = &body[1..];
        }
        let mut inter = 0u8;
        if body.last() == Some(&b' ') {
            inter = b' ';
            body = &body[..body.len() - 1];
        }
        if final_byte == b'm' && private == 0 {
            self.handle_sgr_raw(body);
            return;
        }
        let p = Self::parse_params(body);
        match final_byte {
            b'A' => {
                let s = self.screen_mut();
                s.cur_row = s.cur_row.saturating_sub(Self::pget(&p, 0, 1) as usize);
            }
            b'B' => {
                let v = Self::pget(&p, 0, 1) as usize;
                let row = self.screen().cur_row;
                self.set_cursor_view(row + v, self.screen().cur_col);
            }
            b'C' => {
                let v = Self::pget(&p, 0, 1) as usize;
                let (row, col) = (self.screen().cur_row, self.screen().cur_col);
                self.set_cursor_view(row, col.saturating_add(v));
            }
            b'D' => {
                let s = self.screen_mut();
                s.cur_col = s.cur_col.saturating_sub(Self::pget(&p, 0, 1) as usize);
            }
            b'E' => {
                let row = self
                    .screen()
                    .cur_row
                    .saturating_add(Self::pget(&p, 0, 1) as usize);
                self.set_cursor_view(row, 0);
            }
            b'F' => {
                let row = self
                    .screen()
                    .cur_row
                    .saturating_sub(Self::pget(&p, 0, 1) as usize);
                self.set_cursor_view(row, 0);
            }
            b'G' | b'`' => {
                let row = self.screen().cur_row;
                self.set_cursor_view(row, (Self::pget(&p, 0, 1) - 1).max(0) as usize);
            }
            b'd' => {
                let col = self.screen().cur_col;
                self.set_cursor_view((Self::pget(&p, 0, 1) - 1).max(0) as usize, col);
            }
            b'H' | b'f' => {
                let row = (Self::pget(&p, 0, 1) - 1).max(0) as usize;
                let col = (if p.len() > 1 && p[1] > 0 { p[1] - 1 } else { 0 }) as usize;
                self.set_cursor_view(row, col);
            }
            b'J' => self.erase_display(Self::pval(&p, 0) as u32),
            b'K' => self.erase_line(Self::pval(&p, 0) as u32),
            b'L' => self.insert_lines(Self::pget(&p, 0, 1) as usize),
            b'M' => self.delete_lines(Self::pget(&p, 0, 1) as usize),
            b'@' => self.insert_chars(Self::pget(&p, 0, 1) as usize),
            b'P' => self.delete_chars(Self::pget(&p, 0, 1) as usize),
            b'X' => self.erase_chars(Self::pget(&p, 0, 1) as usize),
            b'S' => self.scroll_up_region(Self::pget(&p, 0, 1) as usize),
            b'T' => self.scroll_down_region(Self::pget(&p, 0, 1) as usize),
            b'r' => {
                let vh = self.screen().vh;
                let top = (Self::pget(&p, 0, 1) - 1).max(0) as usize;
                let bot = if p.len() > 1 && p[1] > 0 {
                    (p[1] - 1) as usize
                } else {
                    vh.saturating_sub(1)
                };
                let s = self.screen_mut();
                if top < bot && bot < s.vh {
                    s.scroll_top = top;
                    s.scroll_bottom = bot;
                } else {
                    s.scroll_top = 0;
                    s.scroll_bottom = s.vh.saturating_sub(1);
                }
                self.set_cursor_view(0, 0);
            }
            b's' => self.save_cursor(),
            b'u' => self.restore_cursor(),
            b'h' | b'l' => {
                let on = final_byte == b'h';
                if private == b'?' {
                    for &v in &p {
                        match v {
                            1 => self.modes.app_cursor = on,
                            7 => self.modes.auto_wrap = on,
                            25 => self.modes.cursor_visible = on,
                            1004 => self.modes.focus_events = on,
                            2004 => self.modes.bracketed_paste = on,
                            1000 => self.modes.mouse_tracking = if on { 1 } else { 0 },
                            1002 => self.modes.mouse_tracking = if on { 2 } else { 0 },
                            1003 => self.modes.mouse_tracking = if on { 3 } else { 0 },
                            1006 => self.modes.mouse_sgr = on,
                            47 | 1047 | 1049 if on != self.modes.alt_screen => {
                                if on {
                                    self.enter_alt(v == 1049);
                                } else {
                                    self.leave_alt();
                                }
                            }
                            _ => {}
                        }
                    }
                } else {
                    for &v in &p {
                        if v == 4 {
                            self.modes.insert_mode = on;
                        }
                    }
                }
            }
            b'm' => {}
            b'q' => {
                if inter == b' ' {
                    let v = Self::pval(&p, 0);
                    self.cursor_shape = match v {
                        3 | 4 => CursorShape::Underline,
                        5 | 6 => CursorShape::Bar,
                        _ => CursorShape::Block,
                    };
                }
            }
            b'c' => {
                if private == b'>' {
                    self.reply(b"\x1b[>0;0;0c");
                } else {
                    self.reply(b"\x1b[?62;22c");
                }
            }
            b'n' => {
                let v = Self::pval(&p, 0);
                if v == 5 {
                    self.reply(b"\x1b[0n");
                } else if v == 6 {
                    let row = self.screen().cur_row + 1;
                    let col = self.screen().cur_col + 1;
                    let s = format!("\x1b[{};{}R", row, col);
                    self.reply(s.as_bytes());
                }
            }
            b't' => {
                let v = Self::pval(&p, 0);
                if v == 18 {
                    let s = format!("\x1b[8;{};{}t", self.rows(), self.cols());
                    self.reply(s.as_bytes());
                } else if v == 14 {
                    let h = if self.pixel_h > 0 {
                        self.pixel_h
                    } else {
                        (self.rows() * 23) as u32
                    };
                    let w = if self.pixel_w > 0 {
                        self.pixel_w
                    } else {
                        (self.cols() * 10) as u32
                    };
                    let s = format!("\x1b[4;{};{}t", h, w);
                    self.reply(s.as_bytes());
                } else if v == 21 {
                    self.reply(b"\x1b]l");
                    let title = self.title_buf.clone();
                    self.reply(&title);
                    self.reply(b"\x1b\\");
                }
            }
            b'p' => {
                if private == b'>' && inter == 0 {
                    self.reply(b"\x1bP>|Crimson 0.3.0\x1b\\");
                }
            }
            b'b' => {
                let col = self.screen().cur_col;
                if col > 0 {
                    let row = self.screen().cur_row;
                    let base = self.screen().base();
                    let cp = self.screen().lines[base + row].cells[col - 1].cp;
                    let times = (Self::pval(&p, 0).max(0) as usize).min(16);
                    for _ in 0..times {
                        self.put_char(cp);
                    }
                }
            }
            b'I' => {
                let s = self.screen_mut();
                let times = (Self::pget(&p, 0, 1) as usize).min(16);
                for _ in 0..times {
                    let next = ((s.cur_col / 8) + 1) * 8;
                    s.cur_col = next.min(s.vw.saturating_sub(1));
                }
            }
            b'Z' => {
                let s = self.screen_mut();
                let times = (Self::pget(&p, 0, 1) as usize).min(16);
                for _ in 0..times {
                    s.cur_col = if s.cur_col == 0 {
                        0
                    } else {
                        (((s.cur_col - 1) / 8) * 8).min(s.vw.saturating_sub(1))
                    };
                }
            }
            _ => {}
        }
    }

    fn handle_sgr_raw(&mut self, body: &[u8]) {
        let mut params: Vec<i64> = Vec::new();
        for group in body.split(|&b| b == b';') {
            if group.is_empty() {
                params.push(0);
                continue;
            }
            for tok in group.split(|&b| b == b':') {
                if params.len() >= 64 {
                    break;
                }
                let s = String::from_utf8_lossy(tok);
                params.push(s.parse::<i64>().unwrap_or(0));
            }
        }
        if params.is_empty() {
            self.style = Style::default();
            return;
        }
        let mut i = 0;
        while i < params.len() {
            let v = params[i];
            match v {
                0 => self.style = Style::default(),
                1 => self.style.attrs |= ATTR_BOLD,
                2 => self.style.attrs |= ATTR_DIM,
                3 => self.style.attrs |= ATTR_ITALIC,
                4 => {
                    let next = params.get(i + 1).copied();
                    if matches!(next, Some(0..=5)) {
                        i += 1;
                        self.style.attrs &= !(ATTR_UNDERLINE | ATTR_UNDERLINE2);
                        match params[i] {
                            1 => self.style.attrs |= ATTR_UNDERLINE,
                            2 => self.style.attrs |= ATTR_UNDERLINE2,
                            3..=5 => self.style.attrs |= ATTR_UNDERLINE,
                            _ => {}
                        }
                    } else {
                        self.style.attrs |= ATTR_UNDERLINE;
                    }
                }
                7 => self.style.attrs |= ATTR_REVERSE,
                8 => self.style.attrs |= ATTR_HIDDEN,
                9 => self.style.attrs |= ATTR_STRIKE,
                21 => self.style.attrs |= ATTR_UNDERLINE2,
                22 => self.style.attrs &= !(ATTR_BOLD | ATTR_DIM),
                23 => self.style.attrs &= !ATTR_ITALIC,
                24 => self.style.attrs &= !(ATTR_UNDERLINE | ATTR_UNDERLINE2),
                27 => self.style.attrs &= !ATTR_REVERSE,
                28 => self.style.attrs &= !ATTR_HIDDEN,
                29 => self.style.attrs &= !ATTR_STRIKE,
                30..=37 => self.style.fg = color_indexed((v - 30) as u8),
                38 => {
                    if let Some(&mode) = params.get(i + 1) {
                        if mode == 5 && i + 2 < params.len() {
                            self.style.fg = color_indexed(params[i + 2].clamp(0, 255) as u8);
                            i += 2;
                        } else if mode == 2 && i + 4 < params.len() {
                            let mut r = params[i + 2];
                            let mut g = params[i + 3];
                            let mut b = params[i + 4];
                            if i + 5 < params.len() && params[i + 3] != 0 && params[i + 4] != 0 {
                                r = params[i + 3];
                                g = params[i + 4];
                                b = params[i + 5];
                                i += 5;
                            } else {
                                i += 4;
                            }
                            self.style.fg = color_rgb(
                                r.clamp(0, 255) as u8,
                                g.clamp(0, 255) as u8,
                                b.clamp(0, 255) as u8,
                            );
                        }
                    }
                }
                39 => self.style.fg = 0,
                40..=47 => self.style.bg = color_indexed((v - 40) as u8),
                48 => {
                    if let Some(&mode) = params.get(i + 1) {
                        if mode == 5 && i + 2 < params.len() {
                            self.style.bg = color_indexed(params[i + 2].clamp(0, 255) as u8);
                            i += 2;
                        } else if mode == 2 && i + 4 < params.len() {
                            let mut r = params[i + 2];
                            let mut g = params[i + 3];
                            let mut b = params[i + 4];
                            if i + 5 < params.len() && params[i + 3] != 0 && params[i + 4] != 0 {
                                r = params[i + 3];
                                g = params[i + 4];
                                b = params[i + 5];
                                i += 5;
                            } else {
                                i += 4;
                            }
                            self.style.bg = color_rgb(
                                r.clamp(0, 255) as u8,
                                g.clamp(0, 255) as u8,
                                b.clamp(0, 255) as u8,
                            );
                        }
                    }
                }
                49 => self.style.bg = 0,
                53 => self.style.attrs |= ATTR_OVERLINE,
                55 => self.style.attrs &= !ATTR_OVERLINE,
                90..=97 => self.style.fg = color_indexed((v - 90 + 8) as u8),
                100..=107 => self.style.bg = color_indexed((v - 100 + 8) as u8),
                _ => {}
            }
            i += 1;
        }
    }

    // ---- screen operations ---------------------------------------------

    fn save_cursor(&mut self) {
        let s = self.screen_mut();
        s.saved_row = s.cur_row;
        s.saved_col = s.cur_col;
    }

    fn restore_cursor(&mut self) {
        let s = self.screen_mut();
        s.cur_row = s.saved_row.min(s.vh.saturating_sub(1));
        s.cur_col = s.saved_col.min(s.vw.saturating_sub(1));
        self.wrap_pending = false;
    }

    fn enter_alt(&mut self, save: bool) {
        if save {
            self.save_cursor();
        }
        self.modes.alt_screen = true;
        self.using_alt = true;
        let s = &mut self.alt;
        s.view_offset = 0;
        for row in s.lines.iter_mut() {
            for c in row.cells.iter_mut() {
                *c = Cell::default();
            }
            row.wrapped = false;
        }
        s.cur_row = 0;
        s.cur_col = 0;
        self.wrap_pending = false;
    }

    fn leave_alt(&mut self) {
        self.modes.alt_screen = false;
        self.using_alt = false;
        self.wrap_pending = false;
        self.restore_cursor();
    }

    fn put_char(&mut self, cp_in: u32) {
        let w = char_width(cp_in);
        if w == 0 {
            return;
        }
        if self.wrap_pending {
            if self.modes.auto_wrap {
                self.screen_mut().cur_col = 0;
                self.line_feed();
            }
            self.wrap_pending = false;
        }
        if w == 2 && self.screen().cur_col + 1 >= self.screen().vw {
            if self.modes.auto_wrap {
                self.screen_mut().cur_col = 0;
                self.line_feed();
            } else {
                let vw = self.screen().vw;
                self.screen_mut().cur_col = vw.saturating_sub(2);
            }
        }
        let vw = self.screen().vw;
        let cur_row = self.screen().cur_row;
        let cur_col = self.screen().cur_col;
        let insert = self.modes.insert_mode;
        let style = self.style.clone();
        let link = self.current_link;
        let base = self.screen().base();
        {
            let row = &mut self.screen_mut().lines[base + cur_row];
            if insert {
                let mut k = vw.saturating_sub(1);
                while k + 1 > cur_col + w - 1 && k >= w {
                    row.cells[k] = row.cells[k - w];
                    k -= 1;
                }
            }
            if row.cells[cur_col].flags & CELL_WIDE_TAIL != 0 && cur_col > 0 {
                row.cells[cur_col - 1] = Cell::default();
            }
            if row.cells[cur_col].flags & CELL_WIDE != 0 && cur_col + 1 < vw {
                row.cells[cur_col + 1] = Cell::default();
            }
            let mut c = Cell {
                cp: cp_in,
                fg: style.fg,
                bg: style.bg,
                attrs: style.attrs,
                flags: 0,
                link,
            };
            if w == 2 {
                c.flags = CELL_WIDE;
                row.cells[cur_col] = c;
                if cur_col + 1 < vw {
                    row.cells[cur_col + 1] = Cell {
                        cp: 0,
                        fg: c.fg,
                        bg: c.bg,
                        attrs: c.attrs,
                        flags: CELL_WIDE_TAIL,
                        link: c.link,
                    };
                }
            } else {
                row.cells[cur_col] = c;
            }
        }
        self.screen_mut().last_cp = cp_in;
        let s = self.screen_mut();
        if cur_col + w >= vw {
            s.cur_col = vw.saturating_sub(1);
            self.wrap_pending = self.modes.auto_wrap;
        } else {
            s.cur_col = cur_col + w;
        }
    }

    fn line_feed(&mut self) {
        let scroll_bottom = self.screen().scroll_bottom;
        let cur_row = self.screen().cur_row;
        if cur_row == scroll_bottom {
            self.scroll_up_region(1);
        } else if cur_row + 1 < self.screen().vh {
            self.screen_mut().cur_row += 1;
        }
        self.wrap_pending = false;
    }

    fn reverse_index(&mut self) {
        let scroll_top = self.screen().scroll_top;
        let cur_row = self.screen().cur_row;
        if cur_row == scroll_top {
            self.scroll_down_region(1);
        } else {
            self.screen_mut().cur_row = cur_row.saturating_sub(1);
        }
        self.wrap_pending = false;
    }

    fn scroll_up_region(&mut self, n_in: usize) {
        let vh = self.screen().vh;
        let st = self.screen().scroll_top;
        let sb = self.screen().scroll_bottom;
        if st == 0 && sb == vh.saturating_sub(1) {
            let n = n_in.min(vh);
            let s = self.screen_mut();
            if s.view_offset > 0 {
                s.view_offset += 1;
            }
            for _ in 0..n {
                s.append_blank();
            }
            s.trim_scrollback();
            s.cur_row = sb;
        } else {
            let count = sb - st + 1;
            let n = n_in.min(count);
            let base = self.screen().base();
            for k in 0..count.saturating_sub(n) {
                let src = self.screen().lines[base + st + k + n].cells.clone();
                let wrapped = self.screen().lines[base + st + k + n].wrapped;
                let row = &mut self.screen_mut().lines[base + st + k];
                row.cells = src;
                row.wrapped = wrapped;
            }
            for k in 0..n {
                let row = &mut self.screen_mut().lines[base + sb - n + 1 + k];
                for c in row.cells.iter_mut() {
                    *c = Cell::default();
                }
                row.wrapped = false;
            }
        }
    }

    fn scroll_down_region(&mut self, n_in: usize) {
        let vh = self.screen().vh;
        let st = self.screen().scroll_top;
        let sb = self.screen().scroll_bottom;
        if st == 0 && sb == vh.saturating_sub(1) && !self.using_alt {
            // Reverse index at top of full primary screen: push a blank row above viewport.
            if self.screen().base() > 0
                && self.screen().view_offset < self.screen().scrollback_len()
            {
                self.screen_mut().view_offset += 1;
            }
        }
        let count = sb - st + 1;
        let n = n_in.min(count);
        let base = self.screen().base();
        let mut k = count;
        while k > n {
            k -= 1;
            let src_cells = self.screen().lines[base + st + k - n].cells.clone();
            let src_wrapped = self.screen().lines[base + st + k - n].wrapped;
            let row = &mut self.screen_mut().lines[base + st + k];
            row.cells = src_cells;
            row.wrapped = src_wrapped;
        }
        for j in 0..n {
            let row = &mut self.screen_mut().lines[base + st + j];
            for c in row.cells.iter_mut() {
                *c = Cell::default();
            }
            row.wrapped = false;
        }
    }

    fn erase_display(&mut self, mode: u32) {
        if mode == 3 {
            let s = self.screen_mut();
            while s.lines.len() > s.vh {
                s.evict_oldest();
            }
            for row in s.lines.iter_mut() {
                for c in row.cells.iter_mut() {
                    *c = Cell::default();
                }
                row.wrapped = false;
            }
            s.view_offset = 0;
            return;
        }
        let base = self.screen().base();
        let vh = self.screen().vh;
        let cur_row = self.screen().cur_row;
        let cur_col = self.screen().cur_col;
        if mode == 2 {
            for r in 0..vh {
                let row = &mut self.screen_mut().lines[base + r];
                for c in row.cells.iter_mut() {
                    *c = Cell::default();
                }
                row.wrapped = false;
            }
            return;
        }
        if mode == 0 {
            let vw = self.screen().vw;
            {
                let row = &mut self.screen_mut().lines[base + cur_row];
                Screen::clear_row_range(row, cur_col, vw);
            }
            for r in cur_row + 1..vh {
                let row = &mut self.screen_mut().lines[base + r];
                for c in row.cells.iter_mut() {
                    *c = Cell::default();
                }
                row.wrapped = false;
            }
        } else if mode == 1 {
            for r in 0..cur_row {
                let row = &mut self.screen_mut().lines[base + r];
                for c in row.cells.iter_mut() {
                    *c = Cell::default();
                }
                row.wrapped = false;
            }
            let row = &mut self.screen_mut().lines[base + cur_row];
            Screen::clear_row_range(row, 0, cur_col + 1);
        }
    }

    fn erase_line(&mut self, mode: u32) {
        let base = self.screen().base();
        let cur_row = self.screen().cur_row;
        let cur_col = self.screen().cur_col;
        let vw = self.screen().vw;
        let row = &mut self.screen_mut().lines[base + cur_row];
        match mode {
            0 => Screen::clear_row_range(row, cur_col, vw),
            1 => Screen::clear_row_range(row, 0, cur_col + 1),
            2 => Screen::clear_row_range(row, 0, vw),
            _ => {}
        }
    }

    fn insert_lines(&mut self, n_in: usize) {
        let st = self.screen().scroll_top;
        let sb = self.screen().scroll_bottom;
        let rv = self.screen().cur_row;
        if rv < st || rv > sb {
            return;
        }
        let n = n_in.min(sb - rv + 1);
        let base = self.screen().base();
        let mut k = sb;
        loop {
            if k >= rv + n {
                let src_cells = self.screen().lines[base + k - n].cells.clone();
                let src_wrapped = self.screen().lines[base + k - n].wrapped;
                let row = &mut self.screen_mut().lines[base + k];
                row.cells = src_cells;
                row.wrapped = src_wrapped;
            } else {
                let row = &mut self.screen_mut().lines[base + k];
                for c in row.cells.iter_mut() {
                    *c = Cell::default();
                }
                row.wrapped = false;
            }
            if k == rv {
                break;
            }
            k -= 1;
        }
        for j in 0..n {
            let row = &mut self.screen_mut().lines[base + rv + j];
            for c in row.cells.iter_mut() {
                *c = Cell::default();
            }
            row.wrapped = false;
        }
    }

    fn delete_lines(&mut self, n_in: usize) {
        let st = self.screen().scroll_top;
        let sb = self.screen().scroll_bottom;
        let rv = self.screen().cur_row;
        if rv < st || rv > sb {
            return;
        }
        let n = n_in.min(sb - rv + 1);
        let base = self.screen().base();
        for k in rv..=sb {
            if k + n <= sb {
                let src_cells = self.screen().lines[base + k + n].cells.clone();
                let src_wrapped = self.screen().lines[base + k + n].wrapped;
                let row = &mut self.screen_mut().lines[base + k];
                row.cells = src_cells;
                row.wrapped = src_wrapped;
            } else {
                let row = &mut self.screen_mut().lines[base + k];
                for c in row.cells.iter_mut() {
                    *c = Cell::default();
                }
                row.wrapped = false;
            }
        }
    }

    fn insert_chars(&mut self, n: usize) {
        let base = self.screen().base();
        let vw = self.screen().vw;
        let cur_row = self.screen().cur_row;
        let cur_col = self.screen().cur_col;
        if cur_col >= vw {
            return;
        }
        let row = &mut self.screen_mut().lines[base + cur_row];
        let mut k = vw;
        while k > cur_col {
            k -= 1;
            row.cells[k] = if k >= cur_col + n {
                row.cells[k - n]
            } else {
                Cell::default()
            };
        }
    }

    fn delete_chars(&mut self, n: usize) {
        let base = self.screen().base();
        let vw = self.screen().vw;
        let cur_row = self.screen().cur_row;
        let cur_col = self.screen().cur_col;
        if cur_col >= vw {
            return;
        }
        let row = &mut self.screen_mut().lines[base + cur_row];
        for k in cur_col..vw {
            row.cells[k] = if k + n < vw {
                row.cells[k + n]
            } else {
                Cell::default()
            };
        }
    }

    fn erase_chars(&mut self, n: usize) {
        let base = self.screen().base();
        let vw = self.screen().vw;
        let cur_row = self.screen().cur_row;
        let cur_col = self.screen().cur_col;
        let row = &mut self.screen_mut().lines[base + cur_row];
        Screen::clear_row_range(row, cur_col, (cur_col + n).min(vw));
    }

    pub fn resize(&mut self, new_rows: usize, new_cols: usize) {
        let nr = new_rows.max(1);
        let nc = new_cols.max(1);
        for screen in [&mut self.primary, &mut self.alt] {
            if nc != screen.vw {
                for row in screen.lines.iter_mut() {
                    row.cells.resize(nc, Cell::default());
                }
                screen.vw = nc;
                screen.cur_col = screen.cur_col.min(nc.saturating_sub(1));
                screen.saved_col = screen.saved_col.min(nc.saturating_sub(1));
            }
            screen.vh = nr;
            if screen.scrollback_limit == 0 {
                while screen.lines.len() > nr {
                    screen.lines.pop_front();
                }
                while screen.lines.len() < nr {
                    screen.append_blank();
                }
            } else {
                while screen.lines.len() < nr {
                    screen.append_blank();
                }
                while screen.lines.len() > nr + screen.scrollback_limit {
                    screen.evict_oldest();
                }
            }
            screen.scroll_top = 0;
            screen.scroll_bottom = screen.vh.saturating_sub(1);
            screen.cur_row = screen.cur_row.min(screen.vh.saturating_sub(1));
            screen.saved_row = screen.saved_row.min(screen.vh.saturating_sub(1));
            if screen.view_offset > screen.scrollback_len() {
                screen.view_offset = screen.scrollback_len();
            }
        }
        self.wrap_pending = false;
    }

    pub fn reset(&mut self) {
        {
            let s = &mut self.primary;
            while s.lines.len() > s.vh {
                s.evict_oldest();
            }
            for row in s.lines.iter_mut() {
                for c in row.cells.iter_mut() {
                    *c = Cell::default();
                }
                row.wrapped = false;
            }
            s.cur_row = 0;
            s.cur_col = 0;
            s.scroll_top = 0;
            s.scroll_bottom = s.vh.saturating_sub(1);
            s.view_offset = 0;
        }
        self.style = Style::default();
        self.modes = Modes::default();
        self.using_alt = false;
        self.wrap_pending = false;
        self.title_buf.clear();
        self.cwd_buf.clear();
        self.cursor_shape = CursorShape::Block;
    }

    pub fn row_text(&self, abs_row: u64) -> String {
        let s = self.screen();
        if abs_row < s.evicted {
            return String::new();
        }
        let idx = (abs_row - s.evicted) as usize;
        if idx >= s.lines.len() {
            return String::new();
        }
        let mut out = String::new();
        let row = &s.lines[idx];
        let mut col = 0;
        while col < s.vw {
            let c = row.cells[col];
            if c.flags & CELL_WIDE_TAIL == 0 {
                let cp = if c.cp == 0 { 32 } else { c.cp };
                if let Some(ch) = char::from_u32(cp) {
                    out.push(ch);
                } else {
                    out.push(' ');
                }
                if c.flags & CELL_WIDE != 0 && col + 1 < s.vw {
                    col += 1;
                }
            }
            col += 1;
        }
        out
    }

    pub fn hyperlink_at(&self, abs_row: u64, col: usize) -> Option<&str> {
        let cell = self.cell_at_abs(abs_row, col)?;
        if cell.link == 0 {
            return None;
        }
        self.links.get(&cell.link).map(|s| s.as_str())
    }

    pub fn search_all(&self, query: &str, max_matches: usize) -> Vec<Match> {
        let mut matches = Vec::new();
        if query.is_empty() {
            return matches;
        }
        let s = self.screen();
        for idx in 0..s.lines.len() {
            if matches.len() >= max_matches {
                break;
            }
            let row = &s.lines[idx];
            let mut text = String::new();
            let mut col_map: Vec<usize> = Vec::new();
            let mut col = 0;
            while col < s.vw {
                let c = row.cells[col];
                if c.flags & CELL_WIDE_TAIL == 0 {
                    let cp = if c.cp == 0 { 32 } else { c.cp };
                    let ch = char::from_u32(cp).unwrap_or(' ');
                    let start_len = text.len();
                    text.push(ch);
                    for _ in start_len..text.len() {
                        col_map.push(col);
                    }
                    if c.flags & CELL_WIDE != 0 && col + 1 < s.vw {
                        col += 1;
                    }
                }
                col += 1;
            }
            let abs = s.evicted + idx as u64;
            let mut pos = 0;
            while pos <= text.len() {
                let Some(found_rel) = text[pos..].find(query) else {
                    break;
                };
                let found = pos + found_rel;
                let end = found + query.len();
                if found < col_map.len() && end >= 1 && end - 1 < col_map.len() {
                    matches.push(Match {
                        abs_row: abs,
                        start_col: col_map[found],
                        end_col: col_map[end - 1] + 1,
                    });
                    if matches.len() >= max_matches {
                        break;
                    }
                }
                pos = found + 1;
            }
        }
        matches
    }

    pub fn encode_paste(&self, text: &str) -> Vec<u8> {
        let mut out = Vec::new();
        if self.modes.bracketed_paste {
            out.extend_from_slice(b"\x1b[200~");
        }
        for b in text.bytes() {
            if b == b'\n' {
                out.push(b'\r');
            } else {
                out.push(b);
            }
        }
        if self.modes.bracketed_paste {
            out.extend_from_slice(b"\x1b[201~");
        }
        out
    }

    pub fn encode_key(&self, key: Key, ctrl: bool, alt: bool, shift: bool) -> Vec<u8> {
        let mut out = Vec::new();
        let app = self.modes.app_cursor;
        let mod_num: u8 = 1 + (shift as u8) + if alt { 2 } else { 0 } + if ctrl { 4 } else { 0 };
        match key {
            Key::Char(cp) => {
                if ctrl {
                    let c: u8 = match cp {
                        c if (b'a' as u32..=b'z' as u32).contains(&c) => {
                            (c - b'a' as u32 + 1) as u8
                        }
                        c if (b'A' as u32..=b'Z' as u32).contains(&c) => {
                            (c - b'A' as u32 + 1) as u8
                        }
                        c if c == b' ' as u32 => 0,
                        c if c == b'[' as u32 || c == b'3' as u32 => 27,
                        c if c == b'\\' as u32 || c == b'4' as u32 => 28,
                        c if c == b']' as u32 || c == b'5' as u32 => 29,
                        c if c == b'^' as u32 || c == b'6' as u32 => 30,
                        c if c == b'_' as u32 || c == b'7' as u32 => 31,
                        c if c == b'?' as u32 => 127,
                        _ => 0,
                    };
                    if alt && c != 0 {
                        out.push(27);
                    }
                    if c != 0 {
                        out.push(c);
                    }
                    return out;
                }
                if alt {
                    out.push(27);
                }
                if cp < 0x80 {
                    out.push(cp as u8);
                } else if let Some(ch) = char::from_u32(cp) {
                    let mut buf = [0u8; 4];
                    out.extend_from_slice(ch.encode_utf8(&mut buf).as_bytes());
                }
            }
            Key::Enter => {
                if alt {
                    out.push(27);
                }
                out.push(b'\r');
            }
            Key::Tab => {
                if alt {
                    out.push(27);
                }
                out.extend_from_slice(if shift { b"\x1b[Z" } else { b"\t" });
            }
            Key::Backspace => {
                if alt {
                    out.push(27);
                }
                out.push(if ctrl { 8 } else { 127 });
            }
            Key::Escape => {
                if alt {
                    out.push(27);
                }
                out.push(27);
            }
            Key::Insert => csi_tilde(&mut out, 2, mod_num),
            Key::Delete => csi_tilde(&mut out, 3, mod_num),
            Key::PageUp => csi_tilde(&mut out, 5, mod_num),
            Key::PageDown => csi_tilde(&mut out, 6, mod_num),
            Key::Up => cursor_key(&mut out, b'A', app, mod_num),
            Key::Down => cursor_key(&mut out, b'B', app, mod_num),
            Key::Right => cursor_key(&mut out, b'C', app, mod_num),
            Key::Left => cursor_key(&mut out, b'D', app, mod_num),
            Key::Home => cursor_key(&mut out, b'H', app, mod_num),
            Key::End => cursor_key(&mut out, b'F', app, mod_num),
            Key::F(n) => {
                if n <= 4 {
                    cursor_key(&mut out, b"PQRS"[n as usize - 1], false, mod_num);
                } else {
                    let tilde = match n {
                        5 => 15,
                        6 => 17,
                        7 => 18,
                        8 => 19,
                        9 => 20,
                        10 => 21,
                        11 => 23,
                        _ => 24,
                    };
                    csi_tilde(&mut out, tilde, mod_num);
                }
            }
        }
        out
    }

    pub fn encode_mouse(
        &self,
        button: u8,
        press: bool,
        col: usize,
        row: usize,
        ctrl: bool,
        alt: bool,
        shift: bool,
    ) -> Vec<u8> {
        let mut out = Vec::new();
        if self.modes.mouse_tracking == 0 {
            return out;
        }
        let mods: u8 =
            (if shift { 4 } else { 0 }) | (if alt { 8 } else { 0 }) | (if ctrl { 16 } else { 0 });
        if self.modes.mouse_sgr {
            let s = format!(
                "\x1b[<{};{};{}{}",
                button as u32 + mods as u32,
                col + 1,
                row + 1,
                if press { 'M' } else { 'm' }
            );
            out.extend_from_slice(s.as_bytes());
        } else {
            out.extend_from_slice(&[
                27,
                b'[',
                b'M',
                (32u16 + button as u16 + mods as u16).min(255) as u8,
                (32 + col + 1).min(255) as u8,
                (32 + row + 1).min(255) as u8,
            ]);
        }
        out
    }

    pub fn encode_focus(&self, focused: bool) -> Vec<u8> {
        if !self.modes.focus_events {
            return Vec::new();
        }
        if focused {
            b"\x1b[I".to_vec()
        } else {
            b"\x1b[O".to_vec()
        }
    }
}

fn cursor_key(out: &mut Vec<u8>, ch: u8, app: bool, mod_num: u8) {
    if mod_num > 1 {
        out.extend_from_slice(format!("\x1b[1;{}{}", mod_num, ch as char).as_bytes());
    } else if app {
        out.extend_from_slice(&[27, b'O', ch]);
    } else {
        out.extend_from_slice(&[27, b'[', ch]);
    }
}

fn csi_tilde(out: &mut Vec<u8>, code: u8, mod_num: u8) {
    if mod_num > 1 {
        out.extend_from_slice(format!("\x1b[{};{}~", code, mod_num).as_bytes());
    } else {
        out.extend_from_slice(format!("\x1b[{}~", code).as_bytes());
    }
}

fn char_width(cp: u32) -> usize {
    if (0x0300..=0x036F).contains(&cp)
        || (0x1AB0..=0x1AFF).contains(&cp)
        || (0x1DC0..=0x1DFF).contains(&cp)
        || (0x20D0..=0x20FF).contains(&cp)
        || (0xFE20..=0xFE2F).contains(&cp)
        || cp == 0x200B
        || cp == 0xFE0F
    {
        return 0;
    }
    if (0x1100..=0x115F).contains(&cp)
        || ((0x2E80..=0xA4CF).contains(&cp) && cp != 0x303F)
        || (0xAC00..=0xD7A3).contains(&cp)
        || (0xF900..=0xFAFF).contains(&cp)
        || (0xFE10..=0xFE19).contains(&cp)
        || (0xFE30..=0xFE6F).contains(&cp)
        || (0xFF00..=0xFF60).contains(&cp)
        || (0xFFE0..=0xFFE6).contains(&cp)
        || (0x1F300..=0x1FAFF).contains(&cp)
        || (0x20000..=0x3FFFD).contains(&cp)
    {
        return 2;
    }
    1
}
