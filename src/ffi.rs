#![allow(non_snake_case, non_camel_case_types, dead_code)]
use std::ffi::c_void;
use std::os::raw::{c_char, c_int, c_long, c_short, c_uchar, c_uint, c_ulong, c_ushort};

pub const SDL_INIT_VIDEO: u32 = 0x0000_0020;
pub const SDL_WINDOW_FULLSCREEN: u32 = 1;
pub const SDL_WINDOW_SHOWN: u32 = 4;
pub const SDL_WINDOW_HIDDEN: u32 = 8;
pub const SDL_WINDOW_RESIZABLE: u32 = 0x20;
pub const SDL_WINDOW_VULKAN: u32 = 0x1000_0000;
pub const SDL_WINDOW_METAL: u32 = 0x2000_0000;
pub const SDL_WINDOW_FULLSCREEN_DESKTOP: u32 = 0x0000_1001;
pub const SDL_WINDOWPOS_CENTERED: c_int = 0x2FFF_0000;
pub const SDL_QUIT: u32 = 0x100;
pub const SDL_WINDOWEVENT: u32 = 0x200;
pub const SDL_KEYDOWN: u32 = 0x300;
pub const SDL_KEYUP: u32 = 0x301;
pub const SDL_TEXTINPUT: u32 = 0x303;
pub const SDL_MOUSEMOTION: u32 = 0x400;
pub const SDL_MOUSEBUTTONDOWN: u32 = 0x401;
pub const SDL_MOUSEBUTTONUP: u32 = 0x402;
pub const SDL_MOUSEWHEEL: u32 = 0x403;
pub const SDL_USEREVENT: u32 = 0x8000;
pub const SDL_WINDOWEVENT_RESIZED: u8 = 5;
pub const SDL_WINDOWEVENT_SIZE_CHANGED: u8 = 6;
pub const SDL_WINDOWEVENT_FOCUS_GAINED: u8 = 12;
pub const SDL_WINDOWEVENT_FOCUS_LOST: u8 = 13;
pub const SDL_WINDOWEVENT_CLOSE: u8 = 14;
pub const SDL_KMOD_SHIFT: u32 = 0x0003;
pub const SDL_KMOD_CTRL: u32 = 0x00C0;
pub const SDL_KMOD_ALT: u32 = 0x0300;
pub const SDL_KMOD_GUI: u32 = 0x0C00;

pub const SDLK_RETURN: i32 = 13;
pub const SDLK_ESCAPE: i32 = 27;
pub const SDLK_BACKSPACE: i32 = 8;
pub const SDLK_TAB: i32 = 9;
pub const SDLK_DELETE: i32 = 127;
pub const SDLK_INSERT: i32 = 1_073_741_897;
pub const SDLK_LEFT: i32 = 1_073_741_904;
pub const SDLK_RIGHT: i32 = 1_073_741_903;
pub const SDLK_UP: i32 = 1_073_741_906;
pub const SDLK_DOWN: i32 = 1_073_741_905;
pub const SDLK_HOME: i32 = 1_073_741_898;
pub const SDLK_END: i32 = 1_073_741_901;
pub const SDLK_PAGEUP: i32 = 1_073_741_899;
pub const SDLK_PAGEDOWN: i32 = 1_073_741_902;
pub const SDLK_F1: i32 = 1_073_741_882;
pub const SDLK_F12: i32 = 1_073_741_893;
pub const SDLK_KP_ENTER: i32 = 1_073_741_912;

pub enum SDL_Window {}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct SDL_Keysym {
    pub scancode: i32,
    pub sym: i32,
    pub mod_: u16,
    pub unused: u32,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SDL_WindowEvent {
    pub type_: u32,
    pub timestamp: u32,
    pub windowID: u32,
    pub event: u8,
    pub padding1: u8,
    pub padding2: u8,
    pub padding3: u8,
    pub data1: i32,
    pub data2: i32,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SDL_KeyboardEvent {
    pub type_: u32,
    pub timestamp: u32,
    pub windowID: u32,
    pub state: u8,
    pub repeat: u8,
    pub padding2: u8,
    pub padding3: u8,
    pub keysym: SDL_Keysym,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SDL_TextInputEvent {
    pub type_: u32,
    pub timestamp: u32,
    pub windowID: u32,
    pub text: [u8; 32],
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SDL_MouseMotionEvent {
    pub type_: u32,
    pub timestamp: u32,
    pub windowID: u32,
    pub which: u32,
    pub state: u32,
    pub x: i32,
    pub y: i32,
    pub xrel: i32,
    pub yrel: i32,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SDL_MouseButtonEvent {
    pub type_: u32,
    pub timestamp: u32,
    pub windowID: u32,
    pub which: u32,
    pub button: u8,
    pub state: u8,
    pub clicks: u8,
    pub padding1: u8,
    pub x: i32,
    pub y: i32,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SDL_MouseWheelEvent {
    pub type_: u32,
    pub timestamp: u32,
    pub windowID: u32,
    pub which: u32,
    pub x: i32,
    pub y: i32,
    pub direction: u32,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub union SDL_Event {
    pub type_: u32,
    pub window: SDL_WindowEvent,
    pub key: SDL_KeyboardEvent,
    pub text: SDL_TextInputEvent,
    pub motion: SDL_MouseMotionEvent,
    pub button: SDL_MouseButtonEvent,
    pub wheel: SDL_MouseWheelEvent,
    pub padding: [u8; 56],
}

#[cfg(not(target_os = "windows"))]
#[link(name = "SDL2")]
unsafe extern "C" {
    pub fn SDL_Init(flags: u32) -> c_int;
    pub fn SDL_WasInit(flags: u32) -> u32;
    pub fn SDL_QuitSubSystem(flags: u32);
    pub fn SDL_CreateWindow(
        title: *const c_char,
        x: c_int,
        y: c_int,
        w: c_int,
        h: c_int,
        flags: u32,
    ) -> *mut SDL_Window;
    pub fn SDL_DestroyWindow(win: *mut SDL_Window);
    pub fn SDL_SetWindowTitle(win: *mut SDL_Window, title: *const c_char);
    pub fn SDL_SetWindowSize(win: *mut SDL_Window, w: c_int, h: c_int);
    pub fn SDL_SetWindowFullscreen(win: *mut SDL_Window, flags: u32) -> c_int;
    pub fn SDL_StartTextInput();
    pub fn SDL_StopTextInput();
    pub fn SDL_WaitEventTimeout(event: *mut SDL_Event, timeout: c_int) -> c_int;
    pub fn SDL_PollEvent(event: *mut SDL_Event) -> c_int;
    pub fn SDL_PushEvent(event: *const SDL_Event) -> c_int;
    pub fn SDL_GetModState() -> u32;
    pub fn SDL_HasClipboardText() -> c_int;
    pub fn SDL_GetClipboardText() -> *mut c_char;
    pub fn SDL_SetClipboardText(text: *const c_char) -> c_int;
    pub fn SDL_free(ptr: *mut c_void);
    pub fn SDL_GetWindowWMInfo(win: *mut SDL_Window, info: *mut c_void) -> c_int;
    pub fn SDL_Vulkan_GetInstanceExtensions(
        win: *mut SDL_Window,
        count: *mut u32,
        names: *mut *const c_char,
    ) -> c_int;
    pub fn SDL_Vulkan_CreateSurface(
        win: *mut SDL_Window,
        instance: *mut c_void,
        surface: *mut *mut c_void,
    ) -> c_int;
    pub fn SDL_Vulkan_GetDrawableSize(win: *mut SDL_Window, w: *mut c_int, h: *mut c_int);
    #[cfg(target_os = "macos")]
    pub fn SDL_Metal_CreateView(win: *mut SDL_Window) -> *mut c_void;
    #[cfg(target_os = "macos")]
    pub fn SDL_Metal_DestroyView(view: *mut c_void);
    #[cfg(target_os = "macos")]
    pub fn SDL_Metal_GetLayer(view: *mut c_void) -> *mut c_void;
    #[cfg(target_os = "macos")]
    pub fn SDL_Metal_GetDrawableSize(win: *mut SDL_Window, w: *mut c_int, h: *mut c_int);
}
#[cfg(target_os = "windows")]
#[link(name = "SDL2")]
unsafe extern "C" {
    pub fn SDL_GetWindowSize(win: *mut SDL_Window, w: *mut c_int, h: *mut c_int);
    pub fn SDL_Init(flags: u32) -> c_int;
    pub fn SDL_WasInit(flags: u32) -> u32;
    pub fn SDL_QuitSubSystem(flags: u32);
    pub fn SDL_CreateWindow(
        title: *const c_char,
        x: c_int,
        y: c_int,
        w: c_int,
        h: c_int,
        flags: u32,
    ) -> *mut SDL_Window;
    pub fn SDL_DestroyWindow(win: *mut SDL_Window);
    pub fn SDL_SetWindowTitle(win: *mut SDL_Window, title: *const c_char);
    pub fn SDL_SetWindowSize(win: *mut SDL_Window, w: c_int, h: c_int);
    pub fn SDL_SetWindowFullscreen(win: *mut SDL_Window, flags: u32) -> c_int;
    pub fn SDL_StartTextInput();
    pub fn SDL_StopTextInput();
    pub fn SDL_WaitEventTimeout(event: *mut SDL_Event, timeout: c_int) -> c_int;
    pub fn SDL_PollEvent(event: *mut SDL_Event) -> c_int;
    pub fn SDL_PushEvent(event: *const SDL_Event) -> c_int;
    pub fn SDL_GetModState() -> u32;
    pub fn SDL_HasClipboardText() -> c_int;
    pub fn SDL_GetClipboardText() -> *mut c_char;
    pub fn SDL_SetClipboardText(text: *const c_char) -> c_int;
    pub fn SDL_free(ptr: *mut c_void);
    pub fn SDL_GetWindowWMInfo(win: *mut SDL_Window, info: *mut c_void) -> c_int;
}

// FreeType minimal ABI (LP64; matches the system FreeType headers).
pub type FT_Library = *mut c_void;
pub type FT_Face = *mut FT_FaceRec;
pub type FT_Size = *mut FT_SizeRec;
pub type FT_GlyphSlot = *mut FT_GlyphSlotRec;
pub type FT_CharMap = *mut c_void;
pub type FT_Driver = *mut c_void;
pub type FT_Memory = *mut c_void;
pub type FT_Stream = *mut c_void;
pub type FT_Face_Internal = *mut c_void;
pub type FT_Size_Internal = *mut c_void;
pub type FT_Slot_Internal = *mut c_void;
pub type FT_SubGlyph = *mut c_void;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct FT_Vector {
    pub x: c_long,
    pub y: c_long,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct FT_BBox {
    pub xMin: c_long,
    pub yMin: c_long,
    pub xMax: c_long,
    pub yMax: c_long,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct FT_Generic {
    pub data: *mut c_void,
    pub finalizer: *mut c_void,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct FT_ListRec {
    pub head: *mut c_void,
    pub tail: *mut c_void,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct FT_Bitmap {
    pub rows: c_int,
    pub width: c_int,
    pub pitch: c_int,
    pub buffer: *mut c_uchar,
    pub num_grays: c_short,
    pub pixel_mode: c_char,
    pub palette_mode: c_char,
    pub palette: *mut c_void,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct FT_Size_Metrics {
    pub x_ppem: c_ushort,
    pub y_ppem: c_ushort,
    pub x_scale: c_long,
    pub y_scale: c_long,
    pub ascender: c_long,
    pub descender: c_long,
    pub height: c_long,
    pub max_advance: c_long,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct FT_Glyph_Metrics {
    pub width: c_long,
    pub height: c_long,
    pub horiBearingX: c_long,
    pub horiBearingY: c_long,
    pub horiAdvance: c_long,
    pub vertBearingX: c_long,
    pub vertBearingY: c_long,
    pub vertAdvance: c_long,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct FT_Outline {
    pub n_contours: c_short,
    pub n_points: c_short,
    pub points: *mut c_void,
    pub tags: *mut c_char,
    pub contours: *mut c_short,
    pub flags: c_int,
}
#[repr(C)]
pub struct FT_FaceRec {
    pub num_faces: c_long,
    pub face_index: c_long,
    pub face_flags: c_long,
    pub style_flags: c_long,
    pub num_glyphs: c_long,
    pub family_name: *mut c_char,
    pub style_name: *mut c_char,
    pub num_fixed_sizes: c_int,
    pub available_sizes: *mut c_void,
    pub num_charmaps: c_int,
    pub charmaps: *mut FT_CharMap,
    pub generic: FT_Generic,
    pub bbox: FT_BBox,
    pub units_per_EM: c_ushort,
    pub ascender: c_short,
    pub descender: c_short,
    pub height: c_short,
    pub max_advance_width: c_short,
    pub max_advance_height: c_short,
    pub underline_position: c_short,
    pub underline_thickness: c_short,
    pub glyph: FT_GlyphSlot,
    pub size: FT_Size,
    pub charmap: FT_CharMap,
    pub driver: FT_Driver,
    pub memory: FT_Memory,
    pub stream: FT_Stream,
    pub sizes_list: FT_ListRec,
    pub autohint: FT_Generic,
    pub extensions: *mut c_void,
    pub internal: FT_Face_Internal,
}
#[repr(C)]
pub struct FT_GlyphSlotRec {
    pub library: FT_Library,
    pub face: FT_Face,
    pub next: FT_GlyphSlot,
    pub reserved: c_uint,
    pub generic: FT_Generic,
    pub metrics: FT_Glyph_Metrics,
    pub linearHoriAdvance: c_long,
    pub linearVertAdvance: c_long,
    pub advance: FT_Vector,
    pub format: c_uint,
    pub bitmap: FT_Bitmap,
    pub bitmap_left: c_int,
    pub bitmap_top: c_int,
    pub outline: FT_Outline,
    pub num_subglyphs: c_uint,
    pub subglyphs: FT_SubGlyph,
    pub control_data: *mut c_void,
    pub control_len: c_long,
    pub lsb_delta: c_long,
    pub rsb_delta: c_long,
    pub other: *mut c_void,
    pub internal: FT_Slot_Internal,
}
#[repr(C)]
pub struct FT_SizeRec {
    pub face: FT_Face,
    pub generic: FT_Generic,
    pub metrics: FT_Size_Metrics,
    pub internal: FT_Size_Internal,
}

pub const FT_LOAD_RENDER: i32 = 1 << 2;
pub const FT_PIXEL_MODE_GRAY: u8 = 2;

#[cfg(not(target_os = "windows"))]
#[link(name = "freetype")]
unsafe extern "C" {
    pub fn FT_Init_FreeType(lib: *mut FT_Library) -> c_int;
    pub fn FT_Done_FreeType(lib: FT_Library) -> c_int;
    pub fn FT_New_Face(
        lib: FT_Library,
        path: *const c_char,
        face_index: c_long,
        face: *mut FT_Face,
    ) -> c_int;
    pub fn FT_Done_Face(face: FT_Face) -> c_int;
    pub fn FT_Set_Pixel_Sizes(face: FT_Face, width: c_uint, height: c_uint) -> c_int;
    pub fn FT_Load_Char(face: FT_Face, code: c_ulong, flags: i32) -> c_int;
}
#[cfg(target_os = "windows")]
#[link(name = "freetype")]
unsafe extern "C" {
    pub fn FT_Init_FreeType(lib: *mut FT_Library) -> c_int;
    pub fn FT_Done_FreeType(lib: FT_Library) -> c_int;
    pub fn FT_New_Face(
        lib: FT_Library,
        path: *const c_char,
        face_index: c_long,
        face: *mut FT_Face,
    ) -> c_int;
    pub fn FT_Done_Face(face: FT_Face) -> c_int;
    pub fn FT_Set_Pixel_Sizes(face: FT_Face, width: c_uint, height: c_uint) -> c_int;
    pub fn FT_Load_Char(face: FT_Face, code: c_ulong, flags: i32) -> c_int;
}

#[link(name = "z")]
unsafe extern "C" {
    pub fn compressBound(source_len: c_ulong) -> c_ulong;
    pub fn compress2(
        dest: *mut u8,
        dest_len: *mut c_ulong,
        source: *const u8,
        source_len: c_ulong,
        level: c_int,
    ) -> c_int;
}

pub const Z_OK: c_int = 0;
