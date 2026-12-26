#![allow(non_snake_case, dead_code)]
use crate::ffi;
use std::ffi::{c_char, c_void};

const MAC_MSL: &str = r#"#include <metal_stdlib>
using namespace metal;
struct VIn { float2 pos [[attribute(0)]]; float2 uv [[attribute(1)]]; uchar4 color [[attribute(2)]]; };
struct VOut { float4 position [[position]]; float2 uv; float4 color; };
vertex VOut cr_vs(VIn in [[stage_in]], constant float2 &view [[buffer(1)]]) {
    VOut o;
    float2 n = float2(in.pos.x / view.x, in.pos.y / view.y);
    o.position = float4(n.x * 2.0 - 1.0, 1.0 - n.y * 2.0, 0.0, 1.0);
    o.uv = in.uv;
    o.color = float4(in.color) / 255.0;
    return o;
}
fragment float4 cr_fs(VOut in [[stage_in]], texture2d<float> atlas [[texture(0)]], sampler samp [[sampler(0)]]) {
    float a = atlas.sample(samp, in.uv).r * in.color.a;
    return float4(in.color.rgb * a, a);
}
"#;

#[link(name = "Metal", kind = "framework")]
unsafe extern "C" {
    fn MTLCreateSystemDefaultDevice() -> *mut c_void;
}
unsafe extern "C" {
    fn dlsym(handle: *mut c_void, name: *const c_char) -> *mut c_void;
    fn objc_getClass(name: *const c_char) -> u64;
    fn sel_registerName(name: *const c_char) -> u64;
    fn objc_autoreleasePoolPush() -> u64;
    fn objc_autoreleasePoolPop(token: u64);
}

#[repr(C)]
#[derive(Copy, Clone)]
struct MtlClearColor {
    r: f64,
    g: f64,
    b: f64,
    a: f64,
}
#[repr(C)]
#[derive(Copy, Clone)]
struct MtlCGSize {
    w: f64,
    h: f64,
}
#[repr(C)]
#[derive(Copy, Clone)]
struct MtlOrigin {
    x: u64,
    y: u64,
    z: u64,
}
#[repr(C)]
#[derive(Copy, Clone)]
struct MtlSize {
    w: u64,
    h: u64,
    d: u64,
}
#[repr(C)]
#[derive(Copy, Clone)]
struct MtlRegion {
    x: u64,
    y: u64,
    z: u64,
    w: u64,
    h: u64,
    d: u64,
}

const ATLAS_W: u32 = 2048;
const ATLAS_H: u32 = 512;
const MTL_PIXEL_R8_UNORM: u64 = 10;
const MTL_PIXEL_RGBA8_UNORM: u64 = 70;
const MTL_PIXEL_BGRA8_UNORM: u64 = 80;
const MTL_VFLOAT2: u64 = 2;
const MTL_VUCHAR4_NORMALIZED: u64 = 48;
const MTL_STEP_PER_VERTEX: u64 = 1;
const MTL_BLEND_ONE: u64 = 1;
const MTL_BLEND_ONE_MINUS_SRC_ALPHA: u64 = 5;
const MTL_SAMPLER_NEAREST: u64 = 0;
const MTL_ADDRESS_CLAMP_TO_EDGE: u64 = 0;
const MTL_USAGE_SHADER_READ: u64 = 1;
const MTL_USAGE_CAPTURE: u64 = 5;
const MTL_STORAGE_SHARED: u64 = 0;
const MTL_LOAD_CLEAR: u64 = 2;
const MTL_STORE_STORE: u64 = 1;
const MTL_PRIM_TRIANGLE: u64 = 3;

pub struct HostMetal {
    ready: bool,
    capture: bool,
    dev: u64,
    queue: u64,
    pipe: u64,
    sampler: u64,
    atlas: u64,
    view: u64,
    layer: u64,
    cap_w: u32,
    cap_h: u32,
    cap_tex: u64,
    cap_map: Vec<u8>,
    msg_send: u64,
    note: &'static str,
}

fn sel(name: &str) -> u64 {
    let c = std::ffi::CString::new(name).unwrap();
    unsafe { sel_registerName(c.as_ptr()) }
}

impl HostMetal {
    fn new_empty() -> Self {
        Self {
            ready: false,
            capture: false,
            dev: 0,
            queue: 0,
            pipe: 0,
            sampler: 0,
            atlas: 0,
            view: 0,
            layer: 0,
            cap_w: 0,
            cap_h: 0,
            cap_tex: 0,
            cap_map: Vec::new(),
            msg_send: 0,
            note: "",
        }
    }

    fn send0(&self, recv: u64, name: &str) -> u64 {
        let f: extern "C" fn(u64, u64) -> u64 = unsafe { std::mem::transmute(self.msg_send) };
        f(recv, sel(name))
    }
    fn send1(&self, recv: u64, name: &str, a: u64) -> u64 {
        let f: extern "C" fn(u64, u64, u64) -> u64 = unsafe { std::mem::transmute(self.msg_send) };
        f(recv, sel(name), a)
    }
    fn send2(&self, recv: u64, name: &str, a: u64, b: u64) -> u64 {
        let f: extern "C" fn(u64, u64, u64, u64) -> u64 =
            unsafe { std::mem::transmute(self.msg_send) };
        f(recv, sel(name), a, b)
    }
    fn send3(&self, recv: u64, name: &str, a: u64, b: u64, d: u64) -> u64 {
        let f: extern "C" fn(u64, u64, u64, u64, u64) -> u64 =
            unsafe { std::mem::transmute(self.msg_send) };
        f(recv, sel(name), a, b, d)
    }
    fn send4(&self, recv: u64, name: &str, a: u64, b: u64, d: u64, e: u64) -> u64 {
        let f: extern "C" fn(u64, u64, u64, u64, u64, u64) -> u64 =
            unsafe { std::mem::transmute(self.msg_send) };
        f(recv, sel(name), a, b, d, e)
    }
    fn send_size(&self, recv: u64, name: &str, sz: MtlCGSize) {
        let f: extern "C" fn(u64, u64, MtlCGSize) = unsafe { std::mem::transmute(self.msg_send) };
        f(recv, sel(name), sz);
    }
    fn send_clear(&self, recv: u64, name: &str, color: MtlClearColor) {
        let f: extern "C" fn(u64, u64, MtlClearColor) =
            unsafe { std::mem::transmute(self.msg_send) };
        f(recv, sel(name), color);
    }
    fn send_region(&self, recv: u64, name: &str, reg: MtlRegion, level: u64, bytes: u64, row: u64) {
        let f: extern "C" fn(u64, u64, MtlRegion, u64, u64, u64) =
            unsafe { std::mem::transmute(self.msg_send) };
        f(recv, sel(name), reg, level, bytes, row);
    }
    fn send_blit(
        &self,
        recv: u64,
        name: &str,
        tex: u64,
        slice: u64,
        level: u64,
        origin: MtlOrigin,
        size: MtlSize,
        buf: u64,
        off: u64,
        bpr: u64,
        bpi: u64,
    ) {
        let f: extern "C" fn(u64, u64, u64, u64, u64, MtlOrigin, MtlSize, u64, u64, u64, u64) =
            unsafe { std::mem::transmute(self.msg_send) };
        f(
            recv,
            sel(name),
            tex,
            slice,
            level,
            origin,
            size,
            buf,
            off,
            bpr,
            bpi,
        );
    }

    fn cls(name: &str) -> u64 {
        let c = std::ffi::CString::new(name).unwrap();
        unsafe { objc_getClass(c.as_ptr()) }
    }

    fn nsstr_self(&self, text: &str) -> u64 {
        let c = std::ffi::CString::new(text).unwrap();
        self.send1(
            Self::cls("NSString"),
            "stringWithUTF8String:",
            c.as_ptr() as u64,
        )
    }

    fn new_obj(&self, cls_name: &str) -> u64 {
        let inst = self.send1(Self::cls(cls_name), "alloc", 0);
        self.send0(inst, "init")
    }

    pub fn init(win: Option<*mut ffi::SDL_Window>, want_w: u32, want_h: u32) -> Option<Self> {
        let mut s = Self::new_empty();
        if !s.setup(win, want_w, want_h) {
            s.shutdown();
            return None;
        }
        s.ready = true;
        Some(s)
    }

    fn setup(&mut self, win: Option<*mut ffi::SDL_Window>, want_w: u32, want_h: u32) -> bool {
        self.capture = win.is_none();
        let pool = unsafe { objc_autoreleasePoolPush() };
        unsafe {
            let sym = dlsym(
                (-2isize) as *mut c_void,
                b"objc_msgSend\0".as_ptr() as *const c_char,
            );
            if sym.is_null() {
                self.note = "objc_msgSend not found";
                objc_autoreleasePoolPop(pool);
                return false;
            }
            self.msg_send = sym as u64;
            let dev = MTLCreateSystemDefaultDevice();
            if dev.is_null() {
                self.note = "no Metal device";
                objc_autoreleasePoolPop(pool);
                return false;
            }
            self.dev = dev as u64;
        }
        self.queue = self.send0(self.dev, "newCommandQueue");
        if self.queue == 0 {
            self.note = "newCommandQueue failed";
            unsafe {
                objc_autoreleasePoolPop(pool);
            }
            return false;
        }
        let src = self.nsstr_self(MAC_MSL);
        let lib = self.send3(self.dev, "newLibraryWithSource:options:error:", src, 0, 0);
        if lib == 0 {
            self.note = "MSL compile failed";
            unsafe {
                objc_autoreleasePoolPop(pool);
            }
            return false;
        }
        let vs = self.send1(lib, "newFunctionWithName:", self.nsstr_self("cr_vs"));
        let fs = self.send1(lib, "newFunctionWithName:", self.nsstr_self("cr_fs"));
        if vs == 0 || fs == 0 {
            self.note = "shader function lookup failed";
            unsafe {
                self.send0(lib, "release");
                objc_autoreleasePoolPop(pool);
            }
            return false;
        }
        let vd = self.new_obj("MTLVertexDescriptor");
        let attrs = self.send0(vd, "attributes");
        let a0 = self.send1(attrs, "objectAtIndexedSubscript:", 0);
        self.send1(a0, "setFormat:", MTL_VFLOAT2);
        self.send1(a0, "setOffset:", 0);
        self.send1(a0, "setBufferIndex:", 0);
        let a1 = self.send1(attrs, "objectAtIndexedSubscript:", 1);
        self.send1(a1, "setFormat:", MTL_VFLOAT2);
        self.send1(a1, "setOffset:", 8);
        self.send1(a1, "setBufferIndex:", 0);
        let a2 = self.send1(attrs, "objectAtIndexedSubscript:", 2);
        self.send1(a2, "setFormat:", MTL_VUCHAR4_NORMALIZED);
        self.send1(a2, "setOffset:", 16);
        self.send1(a2, "setBufferIndex:", 0);
        let layouts = self.send0(vd, "layouts");
        let l0 = self.send1(layouts, "objectAtIndexedSubscript:", 0);
        self.send1(l0, "setStride:", 20);
        self.send1(l0, "setStepFunction:", MTL_STEP_PER_VERTEX);

        let pd = self.new_obj("MTLRenderPipelineDescriptor");
        self.send1(pd, "setVertexFunction:", vs);
        self.send1(pd, "setFragmentFunction:", fs);
        self.send1(pd, "setVertexDescriptor:", vd);
        let catts = self.send0(pd, "colorAttachments");
        let ca0 = self.send1(catts, "objectAtIndexedSubscript:", 0);
        let pfmt = if self.capture {
            MTL_PIXEL_RGBA8_UNORM
        } else {
            MTL_PIXEL_BGRA8_UNORM
        };
        self.send1(ca0, "setPixelFormat:", pfmt);
        self.send1(ca0, "setBlendingEnabled:", 1);
        self.send1(ca0, "setSourceRGBBlendFactor:", MTL_BLEND_ONE);
        self.send1(
            ca0,
            "setDestinationRGBBlendFactor:",
            MTL_BLEND_ONE_MINUS_SRC_ALPHA,
        );
        self.send1(ca0, "setSourceAlphaBlendFactor:", MTL_BLEND_ONE);
        self.send1(
            ca0,
            "setDestinationAlphaBlendFactor:",
            MTL_BLEND_ONE_MINUS_SRC_ALPHA,
        );
        self.pipe = self.send2(
            self.dev,
            "newRenderPipelineStateWithDescriptor:error:",
            pd,
            0,
        );
        self.send0(pd, "release");
        self.send0(vd, "release");
        self.send0(vs, "release");
        self.send0(fs, "release");
        self.send0(lib, "release");
        if self.pipe == 0 {
            self.note = "pipeline failed";
            unsafe {
                objc_autoreleasePoolPop(pool);
            }
            return false;
        }

        let sd = self.new_obj("MTLSamplerDescriptor");
        self.send1(sd, "setMinFilter:", MTL_SAMPLER_NEAREST);
        self.send1(sd, "setMagFilter:", MTL_SAMPLER_NEAREST);
        self.send1(sd, "setSAddressMode:", MTL_ADDRESS_CLAMP_TO_EDGE);
        self.send1(sd, "setTAddressMode:", MTL_ADDRESS_CLAMP_TO_EDGE);
        self.sampler = self.send1(self.dev, "newSamplerStateWithDescriptor:", sd);
        self.send0(sd, "release");
        if self.sampler == 0 {
            self.note = "sampler failed";
            unsafe {
                objc_autoreleasePoolPop(pool);
            }
            return false;
        }
        let td_cls = Self::cls("MTLTextureDescriptor");
        let td = self.send4(
            td_cls,
            "texture2DDescriptorWithPixelFormat:width:height:mipmapped:",
            MTL_PIXEL_R8_UNORM,
            ATLAS_W as u64,
            ATLAS_H as u64,
            0,
        );
        self.send1(td, "setUsage:", MTL_USAGE_SHADER_READ);
        self.send1(td, "setStorageMode:", MTL_STORAGE_SHARED);
        self.atlas = self.send1(self.dev, "newTextureWithDescriptor:", td);
        if self.atlas == 0 {
            self.note = "atlas texture failed";
            unsafe {
                objc_autoreleasePoolPop(pool);
            }
            return false;
        }

        if !self.capture {
            let w = win.unwrap();
            let view = unsafe { ffi::SDL_Metal_CreateView(w) };
            if view.is_null() {
                self.note = "SDL_Metal_CreateView failed";
                unsafe {
                    objc_autoreleasePoolPop(pool);
                }
                return false;
            }
            self.view = view as u64;
            let layer = unsafe { ffi::SDL_Metal_GetLayer(view) };
            if layer.is_null() {
                self.note = "SDL_Metal_GetLayer failed";
                unsafe {
                    objc_autoreleasePoolPop(pool);
                }
                return false;
            }
            self.layer = layer as u64;
            self.send1(self.layer, "setDevice:", self.dev);
            self.send1(self.layer, "setPixelFormat:", MTL_PIXEL_BGRA8_UNORM);
            self.send1(self.layer, "setFramebufferOnly:", 1);
            let nearest = self.nsstr_self("nearest");
            let top_left = self.nsstr_self("topLeft");
            self.send1(self.layer, "setMagnificationFilter:", nearest);
            self.send1(self.layer, "setContentsGravity:", top_left);
            let mut dw: std::os::raw::c_int = 0;
            let mut dh: std::os::raw::c_int = 0;
            unsafe {
                ffi::SDL_Metal_GetDrawableSize(w, &mut dw, &mut dh);
            }
            if dw > 0 && dh > 0 {
                self.send_size(
                    self.layer,
                    "setDrawableSize:",
                    MtlCGSize {
                        w: dw as f64,
                        h: dh as f64,
                    },
                );
            }
        } else {
            self.cap_w = if want_w > 0 { want_w } else { 1 };
            self.cap_h = if want_h > 0 { want_h } else { 1 };
            self.cap_map = vec![0u8; self.cap_w as usize * self.cap_h as usize * 4];
            let cd = self.send4(
                td_cls,
                "texture2DDescriptorWithPixelFormat:width:height:mipmapped:",
                MTL_PIXEL_RGBA8_UNORM,
                self.cap_w as u64,
                self.cap_h as u64,
                0,
            );
            self.send1(cd, "setUsage:", MTL_USAGE_CAPTURE);
            self.send1(cd, "setStorageMode:", MTL_STORAGE_SHARED);
            self.cap_tex = self.send1(self.dev, "newTextureWithDescriptor:", cd);
            if self.cap_tex == 0 {
                self.note = "capture texture failed";
                unsafe {
                    objc_autoreleasePoolPop(pool);
                }
                return false;
            }
        }
        unsafe {
            objc_autoreleasePoolPop(pool);
        }
        true
    }

    pub fn upload_atlas(&mut self, r8: &[u8], w: u32, h: u32) -> bool {
        if !self.ready || self.atlas == 0 {
            return false;
        }
        let pool = unsafe { objc_autoreleasePoolPush() };
        let reg = MtlRegion {
            x: 0,
            y: 0,
            z: 0,
            w: w as u64,
            h: h as u64,
            d: 1,
        };
        self.send_region(
            self.atlas,
            "replaceRegion:mipmapLevel:withBytes:bytesPerRow:",
            reg,
            0,
            r8.as_ptr() as u64,
            w as u64,
        );
        unsafe {
            objc_autoreleasePoolPop(pool);
        }
        true
    }

    pub fn present(
        &mut self,
        verts: *const u8,
        count: u32,
        w: i32,
        h: i32,
        clear_rgb: u32,
    ) -> bool {
        if !self.ready || self.pipe == 0 || self.dev == 0 {
            return false;
        }
        if !self.capture && (w <= 0 || h <= 0) {
            return false;
        }
        let pool = unsafe { objc_autoreleasePoolPush() };
        let fw = if self.capture { self.cap_w } else { w as u32 };
        let fh = if self.capture { self.cap_h } else { h as u32 };
        let target;
        let drawable;
        if self.capture {
            target = self.cap_tex;
            drawable = 0u64;
        } else {
            self.send_size(
                self.layer,
                "setDrawableSize:",
                MtlCGSize {
                    w: w as f64,
                    h: h as f64,
                },
            );
            drawable = self.send0(self.layer, "nextDrawable");
            if drawable == 0 {
                unsafe {
                    objc_autoreleasePoolPop(pool);
                }
                return false;
            }
            target = self.send0(drawable, "texture");
        }
        let rpd = self.send0(Self::cls("MTLRenderPassDescriptor"), "renderPassDescriptor");
        let atts = self.send0(rpd, "colorAttachments");
        let ca0 = self.send1(atts, "objectAtIndexedSubscript:", 0);
        self.send1(ca0, "setTexture:", target);
        self.send1(ca0, "setLoadAction:", MTL_LOAD_CLEAR);
        self.send1(ca0, "setStoreAction:", MTL_STORE_STORE);
        let cc = MtlClearColor {
            r: ((clear_rgb >> 16) & 0xFF) as f64 / 255.0,
            g: ((clear_rgb >> 8) & 0xFF) as f64 / 255.0,
            b: (clear_rgb & 0xFF) as f64 / 255.0,
            a: 1.0,
        };
        self.send_clear(ca0, "setClearColor:", cc);
        let cb = self.send0(self.queue, "commandBuffer");
        let enc = self.send1(cb, "renderCommandEncoderWithDescriptor:", rpd);
        let mut held_vb = 0u64;
        if count > 0 {
            let nbytes = count as u64 * 20;
            held_vb = self.send3(
                self.dev,
                "newBufferWithBytes:length:options:",
                verts as u64,
                nbytes,
                0,
            );
            let view2 = [fw as f32, fh as f32];
            self.send1(enc, "setRenderPipelineState:", self.pipe);
            self.send3(enc, "setVertexBuffer:offset:atIndex:", held_vb, 0, 0);
            self.send3(
                enc,
                "setVertexBytes:length:atIndex:",
                view2.as_ptr() as u64,
                8,
                1,
            );
            self.send2(enc, "setFragmentTexture:atIndex:", self.atlas, 0);
            self.send2(enc, "setFragmentSamplerState:atIndex:", self.sampler, 0);
            self.send3(
                enc,
                "drawPrimitives:vertexStart:vertexCount:",
                MTL_PRIM_TRIANGLE,
                0,
                count as u64,
            );
            self.send0(enc, "endEncoding");
        } else {
            self.send0(enc, "endEncoding");
        }
        if self.capture {
            let nbytes = fw as u64 * fh as u64 * 4;
            let rb = self.send2(self.dev, "newBufferWithLength:options:", nbytes, 0);
            let bl = self.send0(cb, "blitCommandEncoder");
            let origin = MtlOrigin { x: 0, y: 0, z: 0 };
            let size = MtlSize {
                w: fw as u64,
                h: fh as u64,
                d: 1,
            };
            let bpr = fw as u64 * 4;
            self.send_blit(bl, "copyFromTexture:sourceSlice:sourceLevel:sourceOrigin:sourceSize:toBuffer:destinationOffset:destinationBytesPerRow:destinationBytesPerImage:", self.cap_tex, 0, 0, origin, size, rb, 0, bpr, nbytes);
            self.send0(bl, "endEncoding");
            self.send0(cb, "commit");
            self.send0(cb, "waitUntilCompleted");
            let contents = self.send0(rb, "contents");
            if contents != 0 {
                unsafe {
                    std::ptr::copy_nonoverlapping(
                        contents as *const u8,
                        self.cap_map.as_mut_ptr(),
                        nbytes as usize,
                    );
                }
            }
            self.send0(rb, "release");
            if held_vb != 0 {
                self.send0(held_vb, "release");
            }
            unsafe {
                objc_autoreleasePoolPop(pool);
            }
            return true;
        }
        self.send1(cb, "presentDrawable:", drawable);
        self.send0(cb, "commit");
        if held_vb != 0 {
            self.send0(held_vb, "release");
        }
        unsafe {
            objc_autoreleasePoolPop(pool);
        }
        true
    }

    pub fn cap_bytes(&self) -> Option<&[u8]> {
        if self.cap_map.is_empty() {
            None
        } else {
            Some(&self.cap_map)
        }
    }

    pub fn shutdown(&mut self) {
        if self.dev == 0 {
            self.ready = false;
            return;
        }
        let pool = unsafe { objc_autoreleasePoolPush() };
        if self.view != 0 {
            unsafe {
                ffi::SDL_Metal_DestroyView(self.view as *mut c_void);
            }
            self.view = 0;
        }
        for obj in [
            self.pipe,
            self.sampler,
            self.atlas,
            self.cap_tex,
            self.queue,
            self.dev,
        ] {
            if obj != 0 {
                self.send0(obj, "release");
            }
        }
        self.pipe = 0;
        self.sampler = 0;
        self.atlas = 0;
        self.cap_tex = 0;
        self.queue = 0;
        self.dev = 0;
        self.layer = 0;
        self.cap_map.clear();
        unsafe {
            objc_autoreleasePoolPop(pool);
        }
        self.ready = false;
    }
}
