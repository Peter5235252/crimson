#![allow(non_snake_case)]
use crate::ffi;
use crate::gpu::HostGpu;
use std::ffi::{CStr, CString, c_int, c_void};
use std::mem::zeroed;
use std::ptr::null_mut;

pub const F_BOLD: u32 = 1;
pub const F_ITALIC: u32 = 2;
pub const F_UNDERLINE: u32 = 4;
pub const F_STRIKE: u32 = 8;
pub const F_OVERLINE: u32 = 16;
pub const F_HIDE: u32 = 32;
pub const F_WIDE: u32 = 64;
pub const F_CURSOR_BAR: u32 = 128;
pub const F_CURSOR_UNDERLINE: u32 = 256;
pub const F_UNDERLINE2: u32 = 512;

pub const EV_QUIT: u32 = 1;
pub const EV_RESIZE: u32 = 2;
pub const EV_KEYDOWN: u32 = 3;
pub const EV_KEYUP: u32 = 4;
pub const EV_TEXT: u32 = 5;
pub const EV_MOUSEMOVE: u32 = 6;
pub const EV_MOUSEDOWN: u32 = 7;
pub const EV_MOUSEUP: u32 = 8;
pub const EV_WHEEL: u32 = 9;
pub const EV_FOCUS: u32 = 10;

const ATLAS_W: u32 = 2048;
const ATLAS_H: u32 = 512;
const CACHE_CAP: usize = 4096;
const CACHE_MASK: usize = 4095;

#[derive(Copy, Clone, Default)]
pub struct Event {
    pub kind: u32,
    pub a: u32,
    pub b: u32,
    pub c: u32,
    pub d: u32,
    pub mods: u32,
    pub text: [u8; 16],
    pub text_len: u8,
}

#[derive(Copy, Clone, Default)]
struct Glyph {
    key: u32,
    ax: i32,
    ay: i32,
    left: i32,
    top: i32,
    adv: i32,
    w: u32,
    h: u32,
}

#[repr(C)]
#[derive(Copy, Clone)]
struct Vertex {
    x: f32,
    y: f32,
    u: f32,
    v: f32,
    color: u32,
}

pub struct Host {
    pub win: Option<*mut ffi::SDL_Window>,
    pub capture: bool,
    pub cap_w: u32,
    pub cap_h: u32,
    ft_lib: ffi::FT_Library,
    faces: [ffi::FT_Face; 4],
    face_ok: [bool; 4],
    pub font_px: u32,
    pub cell_w: u32,
    pub cell_h: u32,
    pub baseline: u32,
    atlas: Vec<u8>,
    atlas_dirty: bool,
    atlas_x: i32,
    atlas_y: i32,
    atlas_shelf: i32,
    cache: Vec<Glyph>,
    gpu: Option<HostGpu>,
    #[cfg(not(target_os = "linux"))]
    cpu_vb: Vec<u8>,
    vcount: u32,
    uv: f32,
    vv: f32,
}

impl Host {
    pub fn new(font_px: u32) -> Option<(Host, [u32; 3])> {
        let mut ft_lib: ffi::FT_Library = null_mut();
        if unsafe { ffi::FT_Init_FreeType(&mut ft_lib) } != 0 {
            return None;
        }
        let mut h = Host {
            win: None,
            capture: false,
            cap_w: 0,
            cap_h: 0,
            ft_lib,
            faces: [null_mut(); 4],
            face_ok: [false; 4],
            font_px,
            cell_w: 10,
            cell_h: 23,
            baseline: 17,
            atlas: vec![0u8; (ATLAS_W * ATLAS_H) as usize],
            atlas_dirty: true,
            atlas_x: 2,
            atlas_y: 0,
            atlas_shelf: 2,
            cache: vec![Glyph::default(); CACHE_CAP],
            gpu: None,
            #[cfg(not(target_os = "linux"))]
            cpu_vb: Vec::new(),
            vcount: 0,
            uv: 0.5 / ATLAS_W as f32,
            vv: 0.5 / ATLAS_H as f32,
        };
        h.atlas_reset();
        h.load_fonts();
        if !h.face_ok[0] {
            h.close();
            return None;
        }
        let face = h.faces[0];
        let m = unsafe { (*(*face).size).metrics };
        let asc = (m.ascender >> 6) as i32;
        let desc = (-(m.descender >> 6)) as i32;
        let height = (m.height >> 6) as i32;
        let gap = (height - asc - desc).clamp(0, 6);
        let mut adv = ((font_px * 3) / 5) as i32;
        if unsafe { ffi::FT_Load_Char(face, b'M' as std::os::raw::c_ulong, 0) } == 0 {
            adv = (unsafe { (*(*face).glyph).advance.x } >> 6) as i32;
        }
        h.cell_w = if adv < 4 {
            (font_px * 3) / 5
        } else {
            adv as u32
        };
        h.baseline = (asc + 1) as u32;
        h.cell_h = (asc + desc + gap + 2) as u32;
        let metrics = [h.cell_w, h.cell_h, h.baseline];
        Some((h, metrics))
    }

    fn try_face(&mut self, style: usize, path: &str, index: std::os::raw::c_long) -> bool {
        let Ok(cpath) = CString::new(path) else {
            return false;
        };
        let mut face: ffi::FT_Face = null_mut();
        if unsafe { ffi::FT_New_Face(self.ft_lib, cpath.as_ptr(), index, &mut face) } != 0 {
            return false;
        }
        unsafe { ffi::FT_Set_Pixel_Sizes(face, 0, self.font_px) };
        self.faces[style] = face;
        self.face_ok[style] = true;
        true
    }

    fn load_fonts(&mut self) {
        #[cfg(target_os = "windows")]
        {
            if !self.try_face(0, "C:/Windows/Fonts/consola.ttf", 0) {
                let _ = self.try_face(0, "C:/Windows/Fonts/lucon.ttf", 0);
            }
            let _ = self.try_face(1, "C:/Windows/Fonts/consolab.ttf", 0);
            let _ = self.try_face(2, "C:/Windows/Fonts/consolai.ttf", 0);
            let _ = self.try_face(3, "C:/Windows/Fonts/consolaz.ttf", 0);
        }
        #[cfg(target_os = "macos")]
        {
            if !self.try_face(0, "/System/Library/Fonts/Menlo.ttc", 0) {
                if !self.try_face(0, "/System/Library/Fonts/Monaco.ttf", 0) {
                    let _ = self.try_face(0, "/System/Library/Fonts/SFNSMono.ttf", 0);
                }
            }
            let _ = self.try_face(1, "/System/Library/Fonts/Menlo.ttc", 1);
            let _ = self.try_face(2, "/System/Library/Fonts/Menlo.ttc", 2);
            let _ = self.try_face(3, "/System/Library/Fonts/Menlo.ttc", 3);
            if !self.face_ok[1] {
                let _ = self.try_face(1, "/System/Library/Fonts/SFNSMono.ttf", 0);
            }
            if !self.face_ok[2] {
                let _ = self.try_face(2, "/System/Library/Fonts/SFNSMono.ttf", 0);
            }
            if !self.face_ok[3] {
                let _ = self.try_face(3, "/System/Library/Fonts/SFNSMono.ttf", 0);
            }
        }
        #[cfg(target_os = "linux")]
        {
            if !self.try_face(0, "/usr/share/fonts/TTF/DejaVuSansMono.ttf", 0)
                && !self.try_face(0, "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf", 0)
                && !self.try_face(0, "/usr/share/fonts/noto/NotoSansMono-Regular.ttf", 0)
            {
                let _ = self.try_face(
                    0,
                    "/usr/share/fonts/truetype/noto/NotoSansMono-Regular.ttf",
                    0,
                );
            }
            if !self.try_face(1, "/usr/share/fonts/TTF/DejaVuSansMono-Bold.ttf", 0) {
                let _ = self.try_face(
                    1,
                    "/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Bold.ttf",
                    0,
                );
            }
            if !self.try_face(2, "/usr/share/fonts/TTF/DejaVuSansMono-Oblique.ttf", 0) {
                let _ = self.try_face(
                    2,
                    "/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Oblique.ttf",
                    0,
                );
            }
            if !self.try_face(3, "/usr/share/fonts/TTF/DejaVuSansMono-BoldOblique.ttf", 0) {
                let _ = self.try_face(
                    3,
                    "/usr/share/fonts/truetype/dejavu/DejaVuSansMono-BoldOblique.ttf",
                    0,
                );
            }
        }
        if self.face_ok[0] {
            for i in 1..4 {
                if !self.face_ok[i] {
                    self.faces[i] = self.faces[0];
                    self.face_ok[i] = true;
                }
            }
        }
    }

    fn atlas_reset(&mut self) {
        self.atlas.fill(0);
        self.atlas[0] = 255;
        self.atlas[1] = 255;
        self.atlas[ATLAS_W as usize] = 255;
        self.atlas[ATLAS_W as usize + 1] = 255;
        self.atlas_x = 2;
        self.atlas_y = 0;
        self.atlas_shelf = 2;
        self.cache.fill(Glyph::default());
        self.atlas_dirty = true;
    }

    fn cache_find(&self, key: u32) -> Option<usize> {
        let mut i: usize = (key as u64).wrapping_mul(2654435761) as usize & CACHE_MASK;
        for _ in 0..CACHE_CAP {
            let g = self.cache[i];
            if g.key == key || g.key == 0 {
                return Some(i);
            }
            i = (i + 1) & CACHE_MASK;
        }
        None
    }

    fn glyph_get(&mut self, cp: u32, style: u32) -> Option<Glyph> {
        let mut raw_key = (style << 24) | (cp & 0xFFFFFF);
        if raw_key == 0 {
            raw_key = 1;
        }
        for _ in 0..2 {
            let Some(idx) = self.cache_find(raw_key) else {
                self.atlas_reset();
                continue;
            };
            if self.cache[idx].key == raw_key {
                return Some(self.cache[idx]);
            }
            let mut g = Glyph {
                key: raw_key,
                ..Default::default()
            };
            let face_idx = if style < 4 && self.face_ok[style as usize] {
                style as usize
            } else {
                0
            };
            let face = self.faces[face_idx];
            let mut reset = false;
            if !face.is_null()
                && unsafe {
                    ffi::FT_Load_Char(face, cp as std::os::raw::c_ulong, ffi::FT_LOAD_RENDER)
                } == 0
            {
                unsafe {
                    let slot = (*face).glyph;
                    g.adv = ((*slot).advance.x >> 6) as i32;
                    g.left = (*slot).bitmap_left;
                    g.top = (*slot).bitmap_top;
                    let bm = (*slot).bitmap;
                    if bm.pixel_mode as u8 == ffi::FT_PIXEL_MODE_GRAY && bm.width > 0 && bm.rows > 0
                    {
                        let w = (bm.width as u32).min(255);
                        let hh = (bm.rows as u32).min(255);
                        if self.atlas_x + w as i32 + 2 > ATLAS_W as i32 {
                            self.atlas_x = 1;
                            self.atlas_y += self.atlas_shelf + 1;
                            self.atlas_shelf = 1;
                        }
                        if self.atlas_y + hh as i32 + 2 > ATLAS_H as i32 {
                            self.atlas_reset();
                            reset = true;
                        }
                        if !reset {
                            for row in 0..hh {
                                let dst_off = (self.atlas_y as usize + row as usize)
                                    * ATLAS_W as usize
                                    + self.atlas_x as usize;
                                let src_off = (row as i64 * bm.pitch as i64) as usize;
                                let src_ptr = bm.buffer.add(src_off);
                                self.atlas[dst_off..dst_off + w as usize].copy_from_slice(
                                    std::slice::from_raw_parts(src_ptr, w as usize),
                                );
                            }
                            g.ax = self.atlas_x;
                            g.ay = self.atlas_y;
                            g.w = w;
                            g.h = hh;
                            self.atlas_x += w as i32 + 1;
                            if hh as i32 > self.atlas_shelf {
                                self.atlas_shelf = hh as i32;
                            }
                            self.atlas_dirty = true;
                        }
                    }
                }
            } else {
                g.adv = self.cell_w as i32;
            }
            if reset {
                continue;
            }
            self.cache[idx] = g;
            return Some(g);
        }
        None
    }

    pub fn open(&mut self, title: &str, w: u32, h: u32, hidden: bool) -> bool {
        unsafe {
            if ffi::SDL_WasInit(ffi::SDL_INIT_VIDEO) == 0 && ffi::SDL_Init(ffi::SDL_INIT_VIDEO) != 0
            {
                return false;
            }
            let title_c = CString::new(title).unwrap_or_else(|_| CString::new("Crimson").unwrap());
            let backend_flag = if cfg!(target_os = "linux") {
                ffi::SDL_WINDOW_VULKAN
            } else if cfg!(target_os = "macos") {
                ffi::SDL_WINDOW_METAL
            } else {
                0
            };
            let flags = backend_flag
                | ffi::SDL_WINDOW_RESIZABLE
                | if hidden {
                    ffi::SDL_WINDOW_HIDDEN
                } else {
                    ffi::SDL_WINDOW_SHOWN
                };
            let win = ffi::SDL_CreateWindow(
                title_c.as_ptr(),
                ffi::SDL_WINDOWPOS_CENTERED,
                ffi::SDL_WINDOWPOS_CENTERED,
                w as c_int,
                h as c_int,
                flags,
            );
            if win.is_null() {
                return false;
            }
            self.win = Some(win);
            ffi::SDL_StartTextInput();
            self.capture = false;
            let Some(gpu) = HostGpu::init(Some(win), w, h) else {
                return false;
            };
            self.gpu = Some(gpu);
            self.atlas_dirty = true;
            let _ = self
                .gpu
                .as_mut()
                .unwrap()
                .upload_atlas(&self.atlas, ATLAS_W, ATLAS_H);
            self.atlas_dirty = false;
            true
        }
    }

    pub fn open_capture(&mut self, w: u32, h: u32) -> bool {
        if w == 0 || h == 0 {
            return false;
        }
        self.capture = true;
        self.cap_w = w;
        self.cap_h = h;
        let Some(gpu) = HostGpu::init(None, w, h) else {
            return false;
        };
        self.gpu = Some(gpu);
        self.atlas_dirty = true;
        let _ = self
            .gpu
            .as_mut()
            .unwrap()
            .upload_atlas(&self.atlas, ATLAS_W, ATLAS_H);
        self.atlas_dirty = false;
        true
    }

    pub fn close(&mut self) {
        if let Some(mut gpu) = self.gpu.take() {
            gpu.shutdown();
        }
        unsafe {
            if ffi::SDL_WasInit(ffi::SDL_INIT_VIDEO) != 0 {
                if let Some(win) = self.win.take() {
                    ffi::SDL_StopTextInput();
                    ffi::SDL_DestroyWindow(win);
                }
                ffi::SDL_QuitSubSystem(ffi::SDL_INIT_VIDEO);
            }
            if !self.ft_lib.is_null() {
                let a = self.faces[0];
                for f in self.faces.iter().copied() {
                    if !f.is_null() && f != a {
                        ffi::FT_Done_Face(f);
                    }
                }
                if !a.is_null() {
                    ffi::FT_Done_Face(a);
                }
                ffi::FT_Done_FreeType(self.ft_lib);
                self.ft_lib = null_mut();
            }
        }
    }

    fn ensure_vb(&mut self, need: u32) -> bool {
        #[cfg(target_os = "linux")]
        {
            self.gpu
                .as_mut()
                .map(|g| g.ensure_vb(need))
                .unwrap_or(false)
        }
        #[cfg(not(target_os = "linux"))]
        {
            let need_bytes = need as usize * std::mem::size_of::<Vertex>();
            if self.cpu_vb.len() < need_bytes {
                self.cpu_vb.resize(need_bytes, 0);
            }
            true
        }
    }

    fn vb_ptr(&mut self) -> *mut u8 {
        #[cfg(target_os = "linux")]
        {
            self.gpu.as_mut().map(|g| g.vb_ptr()).unwrap_or(null_mut())
        }
        #[cfg(not(target_os = "linux"))]
        {
            self.cpu_vb.as_mut_ptr()
        }
    }

    fn vb_cap(&self) -> u32 {
        #[cfg(target_os = "linux")]
        {
            self.gpu.as_ref().map(|g| g.vb_cap()).unwrap_or(0)
        }
        #[cfg(not(target_os = "linux"))]
        {
            (self.cpu_vb.len() / std::mem::size_of::<Vertex>()) as u32
        }
    }

    fn present_gpu(&mut self, count: u32, w: i32, h: i32, clear_rgb: u32) -> bool {
        #[cfg(target_os = "linux")]
        {
            self.gpu
                .as_mut()
                .map(|g| g.present(count, w, h, clear_rgb))
                .unwrap_or(false)
        }
        #[cfg(not(target_os = "linux"))]
        {
            let ptr = if count > 0 && !self.cpu_vb.is_empty() {
                self.cpu_vb.as_ptr()
            } else {
                std::ptr::null()
            };
            self.gpu
                .as_mut()
                .map(|g| g.present(ptr, count, w, h, clear_rgb))
                .unwrap_or(false)
        }
    }

    fn col_rgba(rgb: u32, a: u32) -> u32 {
        ((rgb >> 16) & 0xFF) | (((rgb >> 8) & 0xFF) << 8) | ((rgb & 0xFF) << 16) | (a << 24)
    }

    fn emit_v(&mut self, x: f32, y: f32, u: f32, v: f32, color: u32) {
        if self.vcount >= self.vb_cap() {
            return;
        }
        let ptr = self.vb_ptr() as *mut Vertex;
        if ptr.is_null() {
            return;
        }
        unsafe {
            *ptr.add(self.vcount as usize) = Vertex { x, y, u, v, color };
        }
        self.vcount += 1;
    }

    fn emit_quad(
        &mut self,
        x0: f32,
        y0: f32,
        x1: f32,
        y1: f32,
        ua: f32,
        va: f32,
        ub: f32,
        vb: f32,
        col: u32,
    ) {
        if self.vcount + 6 > self.vb_cap() {
            return;
        }
        self.emit_v(x0, y0, ua, va, col);
        self.emit_v(x1, y0, ub, va, col);
        self.emit_v(x1, y1, ub, vb, col);
        self.emit_v(x0, y0, ua, va, col);
        self.emit_v(x1, y1, ub, vb, col);
        self.emit_v(x0, y1, ua, vb, col);
    }

    fn emit_rect(&mut self, x: f32, y: f32, w: f32, h: f32, rgb: u32, a: u32) {
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        self.emit_quad(
            x,
            y,
            x + w,
            y + h,
            self.uv,
            self.vv,
            self.uv,
            self.vv,
            Self::col_rgba(rgb, a),
        );
    }

    pub fn render(
        &mut self,
        cells: &[u32],
        cols: u64,
        rows: u64,
        cw: u32,
        ch: u32,
        pad_x: u32,
        pad_y: u32,
        bg_rgb: u32,
        cursor_rgb: u32,
    ) -> bool {
        if cols == 0 || rows == 0 {
            return false;
        }
        let need: u32 = (cols * rows * 18 + 4096) as u32;
        if !self.ensure_vb(need) {
            return false;
        }
        self.vcount = 0;
        let fcw = cw as f32;
        let fch = ch as f32;
        let fpx = pad_x as f32;
        let fpy = pad_y as f32;
        for r in 0..rows {
            let mut run_rgb = bg_rgb;
            let mut run_start = 0u64;
            let ry = fpy + r as f32 * fch;
            for col in 0..=cols {
                let b = if col < cols {
                    cells[((r * cols + col) * 4 + 2) as usize]
                } else {
                    bg_rgb
                };
                if b != run_rgb {
                    if run_rgb != bg_rgb && col > run_start {
                        self.emit_rect(
                            fpx + run_start as f32 * fcw,
                            ry,
                            (col - run_start) as f32 * fcw,
                            fch,
                            run_rgb,
                            255,
                        );
                    }
                    run_rgb = b;
                    run_start = col;
                }
            }
        }
        let lw: f32 = if ch >= 26 { 2.0 } else { 1.0 };
        for r in 0..rows {
            let ry = fpy + r as f32 * fch;
            for col in 0..cols {
                let base = ((r * cols + col) * 4) as usize;
                let cp = cells[base];
                let fg = cells[base + 1];
                let flags = cells[base + 3];
                let cx = fpx + col as f32 * fcw;
                if cp != 0 && cp != 32 && (flags & F_HIDE) == 0 {
                    let style = (if (flags & F_BOLD) != 0 { 1 } else { 0 })
                        | (if (flags & F_ITALIC) != 0 { 2 } else { 0 });
                    if let Some(g) = self.glyph_get(cp, style)
                        && g.w > 0
                        && g.h > 0
                    {
                        let gx = cx
                            + g.left as f32
                            + if (flags & F_WIDE) != 0 {
                                ((2 * cw) as i32 - g.adv) as f32 * 0.5
                            } else {
                                0.0
                            };
                        let gy = ry + self.baseline as f32 - g.top as f32;
                        let uu0 = g.ax as f32 / ATLAS_W as f32;
                        let vv0 = g.ay as f32 / ATLAS_H as f32;
                        let uu1 = (g.ax + g.w as i32) as f32 / ATLAS_W as f32;
                        let vv1 = (g.ay + g.h as i32) as f32 / ATLAS_H as f32;
                        self.emit_quad(
                            gx,
                            gy,
                            gx + g.w as f32,
                            gy + g.h as f32,
                            uu0,
                            vv0,
                            uu1,
                            vv1,
                            Self::col_rgba(fg, 255),
                        );
                    }
                }
                let span = if (flags & F_WIDE) != 0 {
                    2.0 * fcw
                } else {
                    fcw
                };
                if (flags & (F_UNDERLINE | F_UNDERLINE2)) != 0 {
                    let uy = ry + self.baseline as f32 + 2.0;
                    self.emit_rect(cx, uy, span, lw, fg, 255);
                    if (flags & F_UNDERLINE2) != 0 {
                        self.emit_rect(cx, uy + lw + 1.0, span, lw, fg, 255);
                    }
                }
                if (flags & F_STRIKE) != 0 {
                    self.emit_rect(cx, ry + fch * 0.5, span, lw, fg, 255);
                }
                if (flags & F_OVERLINE) != 0 {
                    self.emit_rect(cx, ry + 1.0, span, lw, fg, 255);
                }
                if (flags & F_CURSOR_BAR) != 0 {
                    self.emit_rect(
                        cx,
                        ry,
                        if cw >= 10 { 2.0 } else { 1.0 },
                        fch,
                        cursor_rgb,
                        255,
                    );
                }
                if (flags & F_CURSOR_UNDERLINE) != 0 {
                    self.emit_rect(cx, ry + fch - 2.0, fcw, 2.0, cursor_rgb, 255);
                }
            }
        }
        if self.atlas_dirty {
            if let Some(g) = self.gpu.as_mut() {
                let _ = g.upload_atlas(&self.atlas, ATLAS_W, ATLAS_H);
            }
            self.atlas_dirty = false;
        }
        if self.capture {
            return self.present_gpu(self.vcount, 0, 0, bg_rgb);
        }
        let mut dw: c_int = 0;
        let mut dh: c_int = 0;
        unsafe {
            if let Some(win) = self.win {
                #[cfg(target_os = "linux")]
                ffi::SDL_Vulkan_GetDrawableSize(win, &mut dw, &mut dh);
                #[cfg(target_os = "macos")]
                ffi::SDL_Metal_GetDrawableSize(win, &mut dw, &mut dh);
                #[cfg(target_os = "windows")]
                {
                    ffi::SDL_GetWindowSize(win, &mut dw, &mut dh);
                }
            }
        }
        if dw <= 0 || dh <= 0 {
            return true;
        }
        self.present_gpu(self.vcount, dw, dh, bg_rgb)
    }

    fn crc_update(mut crc: u32, data: &[u8]) -> u32 {
        crc ^= 0xFFFF_FFFF;
        for &b in data {
            crc ^= b as u32;
            for _ in 0..8 {
                crc = if (crc & 1) != 0 {
                    (crc >> 1) ^ 0xEDB8_8320
                } else {
                    crc >> 1
                };
            }
        }
        crc ^ 0xFFFF_FFFF
    }

    fn png_chunk(out: &mut Vec<u8>, kind: &[u8], data: &[u8]) {
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        out.extend_from_slice(kind);
        out.extend_from_slice(data);
        let mut crc = Self::crc_update(0, kind);
        crc = Self::crc_update(crc, data);
        out.extend_from_slice(&crc.to_be_bytes());
    }

    pub fn save_png(&self, path: &str) -> bool {
        let Some(bytes) = self.gpu.as_ref().and_then(|g| g.cap_bytes()) else {
            return false;
        };
        let w = self.cap_w;
        let h = self.cap_h;
        let stride = w as usize * 4;
        let mut raw = Vec::with_capacity((stride + 1) * h as usize);
        for y in 0..h as usize {
            raw.push(0);
            raw.extend_from_slice(&bytes[y * stride..(y + 1) * stride]);
        }
        let bound = unsafe { ffi::compressBound(raw.len() as std::os::raw::c_ulong) } as usize;
        let mut comp = vec![0u8; bound];
        let mut comp_len = comp.len() as std::os::raw::c_ulong;
        let ok = unsafe {
            ffi::compress2(
                comp.as_mut_ptr(),
                &mut comp_len,
                raw.as_ptr(),
                raw.len() as std::os::raw::c_ulong,
                6,
            )
        } == ffi::Z_OK;
        if !ok {
            return false;
        }
        comp.truncate(comp_len as usize);
        let mut out = Vec::with_capacity(comp.len() + 128);
        out.extend_from_slice(&[137, 80, 78, 71, 13, 10, 26, 10]);
        let mut ihdr = [0u8; 13];
        ihdr[0..4].copy_from_slice(&w.to_be_bytes());
        ihdr[4..8].copy_from_slice(&h.to_be_bytes());
        ihdr[8] = 8;
        ihdr[9] = 6;
        Self::png_chunk(&mut out, b"IHDR", &ihdr);
        Self::png_chunk(&mut out, b"IDAT", &comp);
        Self::png_chunk(&mut out, b"IEND", &[]);
        crate::util::write_file(std::path::Path::new(path), &out)
    }

    pub fn set_title(&self, title: &str) {
        let Ok(c) = CString::new(title) else {
            return;
        };
        if let Some(win) = self.win {
            unsafe {
                ffi::SDL_SetWindowTitle(win, c.as_ptr());
            }
        }
    }

    pub fn set_size(&self, w: u32, h: u32) {
        if self.capture {
            return;
        }
        if let Some(win) = self.win {
            unsafe {
                ffi::SDL_SetWindowSize(win, w as c_int, h as c_int);
            }
        }
    }

    pub fn set_fullscreen(&self, on: bool) {
        if self.capture {
            return;
        }
        if let Some(win) = self.win {
            unsafe {
                ffi::SDL_SetWindowFullscreen(
                    win,
                    if on {
                        ffi::SDL_WINDOW_FULLSCREEN_DESKTOP
                    } else {
                        0
                    },
                );
            }
        }
    }

    pub fn clipboard_get(&self, out: &mut [u8]) -> usize {
        if out.is_empty() {
            return 0;
        }
        unsafe {
            if ffi::SDL_HasClipboardText() == 0 {
                return 0;
            }
            let p = ffi::SDL_GetClipboardText();
            if p.is_null() {
                return 0;
            }
            let s = CStr::from_ptr(p).to_bytes();
            let n = s.len().min(out.len());
            out[..n].copy_from_slice(&s[..n]);
            ffi::SDL_free(p as *mut c_void);
            n
        }
    }

    pub fn clipboard_set(&self, data: &[u8]) {
        let text = String::from_utf8_lossy(data);
        let Ok(c) = CString::new(text.as_ref()) else {
            return;
        };
        unsafe {
            ffi::SDL_SetClipboardText(c.as_ptr());
        }
    }

    pub fn wake() {
        unsafe {
            let mut ev: ffi::SDL_Event = zeroed();
            ev.type_ = ffi::SDL_USEREVENT;
            ffi::SDL_PushEvent(&ev);
        }
    }

    fn mod_bits(m: u32) -> u32 {
        let mut b = 0;
        if (m & ffi::SDL_KMOD_SHIFT) != 0 {
            b |= 1;
        }
        if (m & ffi::SDL_KMOD_CTRL) != 0 {
            b |= 2;
        }
        if (m & ffi::SDL_KMOD_ALT) != 0 {
            b |= 4;
        }
        if (m & ffi::SDL_KMOD_GUI) != 0 {
            b |= 8;
        }
        b
    }

    fn key_code_of(sym: i32, cp: &mut u32) -> u32 {
        if sym == ffi::SDLK_RETURN || sym == ffi::SDLK_KP_ENTER {
            return 1;
        }
        if sym == ffi::SDLK_TAB {
            return 2;
        }
        if sym == ffi::SDLK_BACKSPACE {
            return 3;
        }
        if sym == ffi::SDLK_ESCAPE {
            return 4;
        }
        if sym == ffi::SDLK_INSERT {
            return 5;
        }
        if sym == ffi::SDLK_DELETE {
            return 6;
        }
        if sym == ffi::SDLK_LEFT {
            return 7;
        }
        if sym == ffi::SDLK_RIGHT {
            return 8;
        }
        if sym == ffi::SDLK_UP {
            return 9;
        }
        if sym == ffi::SDLK_DOWN {
            return 10;
        }
        if sym == ffi::SDLK_HOME {
            return 11;
        }
        if sym == ffi::SDLK_END {
            return 12;
        }
        if sym == ffi::SDLK_PAGEUP {
            return 13;
        }
        if sym == ffi::SDLK_PAGEDOWN {
            return 14;
        }
        if (ffi::SDLK_F1..=ffi::SDLK_F12).contains(&sym) {
            return 15 + (sym - ffi::SDLK_F1) as u32;
        }
        if (0x20..=0x10FFFF).contains(&sym) {
            *cp = sym as u32;
            return 0;
        }
        u32::MAX
    }

    fn convert_event(&self, ev: &ffi::SDL_Event, out: &mut Event) -> bool {
        unsafe {
            let kind = ev.type_;
            if kind == ffi::SDL_QUIT {
                *out = Event {
                    kind: EV_QUIT,
                    ..Default::default()
                };
                return true;
            }
            if kind == ffi::SDL_WINDOWEVENT {
                let we = ev.window;
                if we.event == ffi::SDL_WINDOWEVENT_CLOSE {
                    *out = Event {
                        kind: EV_QUIT,
                        ..Default::default()
                    };
                    return true;
                }
                if we.event == ffi::SDL_WINDOWEVENT_SIZE_CHANGED
                    || we.event == ffi::SDL_WINDOWEVENT_RESIZED
                {
                    *out = Event {
                        kind: EV_RESIZE,
                        a: we.data1.max(0) as u32,
                        b: we.data2.max(0) as u32,
                        ..Default::default()
                    };
                    return true;
                }
                if we.event == ffi::SDL_WINDOWEVENT_FOCUS_GAINED {
                    *out = Event {
                        kind: EV_FOCUS,
                        a: 1,
                        ..Default::default()
                    };
                    return true;
                }
                if we.event == ffi::SDL_WINDOWEVENT_FOCUS_LOST {
                    *out = Event {
                        kind: EV_FOCUS,
                        a: 0,
                        ..Default::default()
                    };
                    return true;
                }
                return false;
            }
            if kind == ffi::SDL_KEYDOWN {
                let k = ev.key;
                let sym = k.keysym.sym;
                let mut cp = 0u32;
                let kc = Self::key_code_of(sym, &mut cp);
                if kc == u32::MAX {
                    return false;
                }
                *out = Event {
                    kind: EV_KEYDOWN,
                    a: kc,
                    b: cp,
                    c: Self::mod_bits(k.keysym.mod_ as u32),
                    d: if k.repeat != 0 { 1 } else { 0 },
                    ..Default::default()
                };
                return true;
            }
            if kind == ffi::SDL_KEYUP {
                return false;
            }
            if kind == ffi::SDL_TEXTINPUT {
                let te = ev.text;
                let mut txt = [0u8; 16];
                let mut n = 0;
                while n < 15 && te.text[n] != 0 {
                    txt[n] = te.text[n];
                    n += 1;
                }
                *out = Event {
                    kind: EV_TEXT,
                    c: Self::mod_bits(ffi::SDL_GetModState()),
                    text: txt,
                    text_len: n as u8,
                    ..Default::default()
                };
                return n > 0;
            }
            if kind == ffi::SDL_MOUSEMOTION {
                let m = ev.motion;
                *out = Event {
                    kind: EV_MOUSEMOVE,
                    a: m.x.max(0) as u32,
                    b: m.y.max(0) as u32,
                    c: m.state & 1,
                    ..Default::default()
                };
                return true;
            }
            if kind == ffi::SDL_MOUSEBUTTONDOWN {
                let b = ev.button;
                *out = Event {
                    kind: EV_MOUSEDOWN,
                    a: b.x.max(0) as u32,
                    b: b.y.max(0) as u32,
                    c: b.button as u32,
                    d: b.clicks as u32,
                    mods: Self::mod_bits(ffi::SDL_GetModState()),
                    ..Default::default()
                };
                return true;
            }
            if kind == ffi::SDL_MOUSEBUTTONUP {
                let b = ev.button;
                *out = Event {
                    kind: EV_MOUSEUP,
                    a: b.x.max(0) as u32,
                    b: b.y.max(0) as u32,
                    c: b.button as u32,
                    ..Default::default()
                };
                return true;
            }
            if kind == ffi::SDL_MOUSEWHEEL {
                let w = ev.wheel;
                *out = Event {
                    kind: EV_WHEEL,
                    a: w.x as u32,
                    b: w.y as u32,
                    ..Default::default()
                };
                return true;
            }
            false
        }
    }

    pub fn wait_events(&self, out: &mut [Event], timeout_ms: u32) -> usize {
        let mut n = 0;
        unsafe {
            let mut ev: ffi::SDL_Event = zeroed();
            if timeout_ms > 0 {
                if ffi::SDL_WaitEventTimeout(&mut ev, timeout_ms as c_int) == 0 {
                    return 0;
                }
                if self.convert_event(&ev, &mut out[n]) {
                    n += 1;
                }
            }
            while n < out.len() && ffi::SDL_PollEvent(&mut ev) != 0 {
                if self.convert_event(&ev, &mut out[n]) {
                    n += 1;
                }
            }
        }
        n
    }

    pub fn gpu_name(&self) -> &'static str {
        if cfg!(target_os = "linux") {
            "Vulkan"
        } else if cfg!(target_os = "macos") {
            "Metal"
        } else {
            "D3D12"
        }
    }
}
