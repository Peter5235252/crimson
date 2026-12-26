#![allow(non_snake_case, dead_code)]
use crate::d12_types::*;
use crate::ffi;
use std::ffi::{CString, c_void};
use std::mem::zeroed;
use std::ptr::null_mut;

const D12_HLSL: &str = r#"cbuffer ViewCB : register(b0) { float2 viewSize; float2 pad; };
struct VSIn { float2 pos : POSITION; float2 uv : TEXCOORD0; float4 color : COLOR0; };
struct PSIn { float4 pos : SV_POSITION; float2 uv : TEXCOORD0; float4 color : COLOR0; };
PSIn VSMain(VSIn i) {
    PSIn o;
    o.pos = float4(i.pos.x / viewSize.x * 2.0 - 1.0, 1.0 - i.pos.y / viewSize.y * 2.0, 0.0, 1.0);
    o.uv = i.uv; o.color = i.color; return o;
}
Texture2D<float> atlasTex : register(t0);
SamplerState atlasSamp : register(s0);
float4 PSMain(PSIn i) : SV_Target {
    float a = atlasTex.Sample(atlasSamp, i.uv).r * i.color.a;
    return float4(i.color.rgb * a, a);
}
"#;

#[link(name = "d3d12")]
unsafe extern "system" {
    fn D3D12CreateDevice(
        adapter: *const c_void,
        min_feature: u32,
        riid: *const D12Guid,
        out: *mut u64,
    ) -> i32;
    fn D3D12SerializeRootSignature(
        desc: *const D3D12_ROOT_SIGNATURE_DESC,
        version: u32,
        blob: *mut u64,
        err: *mut u64,
    ) -> i32;
}
#[link(name = "dxgi")]
unsafe extern "system" {
    fn CreateDXGIFactory1(riid: *const D12Guid, out: *mut u64) -> i32;
}
#[link(name = "d3dcompiler")]
unsafe extern "system" {
    fn D3DCompile(
        data: *const c_void,
        data_size: usize,
        filename: *const std::ffi::c_char,
        defines: *const c_void,
        include: *const c_void,
        entry: *const std::ffi::c_char,
        target: *const std::ffi::c_char,
        flags1: u32,
        flags2: u32,
        code: *mut u64,
        err: *mut u64,
    ) -> i32;
}
#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateEventW(
        attrs: *const c_void,
        manual_reset: i32,
        initial_state: i32,
        name: *const u16,
    ) -> *mut c_void;
    fn WaitForSingleObject(h: *mut c_void, ms: u32) -> u32;
    fn CloseHandle(h: *mut c_void) -> i32;
}

const NUM_RT: usize = 2;
const ATLAS_W: u32 = 2048;
const ATLAS_H: u32 = 512;

const VT_QI: usize = 0;
const VT_RELEASE: usize = 2;
const VT_DEV_CREATE_QUEUE: usize = 8;
const VT_DEV_CREATE_ALLOC: usize = 9;
const VT_DEV_CREATE_PSO: usize = 10;
const VT_DEV_CREATE_LIST: usize = 12;
const VT_DEV_CREATE_HEAP: usize = 14;
const VT_DEV_HEAP_INC: usize = 15;
const VT_DEV_CREATE_ROOT: usize = 16;
const VT_DEV_CREATE_SRV: usize = 18;
const VT_DEV_CREATE_RTV: usize = 20;
const VT_DEV_CREATE_RES: usize = 27;
const VT_DEV_CREATE_FENCE: usize = 36;
const VT_QUEUE_EXECUTE: usize = 10;
const VT_QUEUE_SIGNAL: usize = 14;
const VT_ALLOC_RESET: usize = 8;
const VT_LIST_CLOSE: usize = 9;
const VT_LIST_RESET: usize = 10;
const VT_LIST_DRAW: usize = 12;
const VT_LIST_COPY_TEX: usize = 16;
const VT_LIST_TOPOLOGY: usize = 20;
const VT_LIST_VIEWPORTS: usize = 21;
const VT_LIST_SCISSORS: usize = 22;
const VT_LIST_SET_PSO: usize = 25;
const VT_LIST_BARRIER: usize = 26;
const VT_LIST_HEAPS: usize = 28;
const VT_LIST_ROOT_SIG: usize = 30;
const VT_LIST_CONSTANTS: usize = 36;
const VT_LIST_SRV_ROOT: usize = 40;
const VT_LIST_VB: usize = 44;
const VT_LIST_OM: usize = 46;
const VT_LIST_CLEAR: usize = 48;
const VT_HEAP_CPU_START: usize = 9;
const VT_RES_MAP: usize = 8;
const VT_RES_UNMAP: usize = 9;
const VT_RES_GPU_VA: usize = 11;
const VT_FENCE_EVENT: usize = 9;
const VT_FACTORY_SWAPCHAIN: usize = 15;
const VT_SWAP_PRESENT: usize = 8;
const VT_SWAP_GETBUFFER: usize = 9;
const VT_SWAP_CURRENT: usize = 36;
const VT_BLOB_PTR: usize = 3;
const VT_BLOB_SIZE: usize = 4;

const G_DEVICE: usize = 0;
const G_QUEUE: usize = 1;
const G_ALLOC: usize = 2;
const G_LIST: usize = 3;
const G_FENCE: usize = 4;
const G_HEAP: usize = 5;
const G_RESOURCE: usize = 6;
const G_ROOT: usize = 7;
const G_PSO: usize = 8;
const G_FACTORY2: usize = 9;
const G_SWAPCHAIN3: usize = 10;

#[repr(C)]
#[derive(Clone, Copy)]
struct D12Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

unsafe fn vfn<T: Copy>(obj: u64, idx: usize) -> T {
    unsafe {
        let table = *(obj as *const u64);
        let faddr = *(table as *const u64).add(idx);
        std::mem::transmute_copy(&faddr)
    }
}

fn release_obj(obj: u64) {
    if obj == 0 {
        return;
    }
    unsafe {
        let f: extern "system" fn(u64) -> u32 = vfn(obj, VT_RELEASE);
        let _ = f(obj);
    }
}

fn z<T>() -> T {
    unsafe { zeroed() }
}

pub struct HostD3d12 {
    ready: bool,
    capture: bool,
    dev: u64,
    queue: u64,
    swap: u64,
    rtv_heap: u64,
    rtv_inc: u32,
    rt: [u64; NUM_RT],
    root_sig: u64,
    pso: u64,
    alloc: u64,
    cmd: u64,
    fence: u64,
    fence_val: u64,
    fence_ev: *mut c_void,
    vb: u64,
    vb_map: *mut u8,
    vb_cap: u32,
    atlas: u64,
    srv_heap: u64,
    cap_w: u32,
    cap_h: u32,
    cap_tex: u64,
    cap_readback: u64,
    cap_map: Vec<u8>,
    cap_pitch: u32,
    cap_state_copy: bool,
    atlas_uploaded: bool,
    guids: [D12Guid; 11],
    note: &'static str,
}

impl HostD3d12 {
    fn new_empty() -> Self {
        Self {
            ready: false,
            capture: false,
            dev: 0,
            queue: 0,
            swap: 0,
            rtv_heap: 0,
            rtv_inc: 0,
            rt: [0; NUM_RT],
            root_sig: 0,
            pso: 0,
            alloc: 0,
            cmd: 0,
            fence: 0,
            fence_val: 0,
            fence_ev: null_mut(),
            vb: 0,
            vb_map: null_mut(),
            vb_cap: 0,
            atlas: 0,
            srv_heap: 0,
            cap_w: 0,
            cap_h: 0,
            cap_tex: 0,
            cap_readback: 0,
            cap_map: Vec::new(),
            cap_pitch: 0,
            cap_state_copy: false,
            atlas_uploaded: false,
            guids: [z(); 11],
            note: "",
        }
    }

    fn signal_wait(&mut self) -> bool {
        self.fence_val += 1;
        if self.fence == 0 || self.fence_ev.is_null() || self.queue == 0 {
            return false;
        }
        unsafe {
            let f: extern "system" fn(u64, u64, u64) -> i32 = vfn(self.queue, VT_QUEUE_SIGNAL);
            if f(self.queue, self.fence, self.fence_val) < 0 {
                return false;
            }
            let fe: extern "system" fn(u64, u64, *mut c_void) -> i32 =
                vfn(self.fence, VT_FENCE_EVENT);
            if fe(self.fence, self.fence_val, self.fence_ev) >= 0 {
                WaitForSingleObject(self.fence_ev, 0xFFFF_FFFF);
            }
        }
        true
    }

    fn wait(&self) {
        if self.fence_val == 0 || self.fence == 0 || self.fence_ev.is_null() {
            return;
        }
        unsafe {
            let fe: extern "system" fn(u64, u64, *mut c_void) -> i32 =
                vfn(self.fence, VT_FENCE_EVENT);
            if fe(self.fence, self.fence_val, self.fence_ev) >= 0 {
                WaitForSingleObject(self.fence_ev, 0xFFFF_FFFF);
            }
        }
    }

    fn make_buffer(
        &mut self,
        size: u64,
        heap_type: u32,
        flags: u32,
        state: u32,
        out: &mut u64,
    ) -> bool {
        unsafe {
            let hp = D3D12_HEAP_PROPERTIES {
                Type: heap_type,
                ..z()
            };
            let rd = D3D12_RESOURCE_DESC {
                Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
                Width: if size < 4 { 4 } else { size },
                Height: 1,
                DepthOrArraySize: 1,
                MipLevels: 1,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, ..z() },
                Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
                Flags: flags,
                ..z()
            };
            let f: extern "system" fn(
                u64,
                *const D3D12_HEAP_PROPERTIES,
                u32,
                *const D3D12_RESOURCE_DESC,
                u32,
                *const c_void,
                *const D12Guid,
                *mut u64,
            ) -> i32 = vfn(self.dev, VT_DEV_CREATE_RES);
            f(
                self.dev,
                &hp,
                D3D12_HEAP_FLAG_NONE,
                &rd,
                state,
                std::ptr::null(),
                &self.guids[G_RESOURCE],
                out,
            ) >= 0
        }
    }

    fn make_texture(
        &mut self,
        width: u32,
        height: u32,
        fmt: u32,
        flags: u32,
        state: u32,
        out: &mut u64,
    ) -> bool {
        unsafe {
            let hp = D3D12_HEAP_PROPERTIES {
                Type: D3D12_HEAP_TYPE_DEFAULT,
                ..z()
            };
            let rd = D3D12_RESOURCE_DESC {
                Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
                Width: width as u64,
                Height: height,
                DepthOrArraySize: 1,
                MipLevels: 1,
                Format: fmt,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, ..z() },
                Layout: D3D12_TEXTURE_LAYOUT_UNKNOWN,
                Flags: flags,
                ..z()
            };
            let f: extern "system" fn(
                u64,
                *const D3D12_HEAP_PROPERTIES,
                u32,
                *const D3D12_RESOURCE_DESC,
                u32,
                *const c_void,
                *const D12Guid,
                *mut u64,
            ) -> i32 = vfn(self.dev, VT_DEV_CREATE_RES);
            f(
                self.dev,
                &hp,
                D3D12_HEAP_FLAG_NONE,
                &rd,
                state,
                std::ptr::null(),
                &self.guids[G_RESOURCE],
                out,
            ) >= 0
        }
    }

    fn barrier(&self, res: u64, before: u32, after: u32) {
        if self.cmd == 0 || res == 0 {
            return;
        }
        let b = D3D12_RESOURCE_BARRIER {
            Type: D3D12_RESOURCE_BARRIER_TYPE_TRANSITION,
            Flags: 0,
            u: D3D12_RESOURCE_BARRIER__union_3 {
                Transition: D3D12_RESOURCE_TRANSITION_BARRIER {
                    pResource: res,
                    Subresource: D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES,
                    StateBefore: before,
                    StateAfter: after,
                },
            },
        };
        unsafe {
            let f: extern "system" fn(u64, u32, *const D3D12_RESOURCE_BARRIER) =
                vfn(self.cmd, VT_LIST_BARRIER);
            f(self.cmd, 1, &b);
        }
    }

    fn heap_start(&self, heap: u64) -> u64 {
        let mut h = 0u64;
        unsafe {
            let f: extern "system" fn(u64, *mut u64) = vfn(heap, VT_HEAP_CPU_START);
            f(heap, &mut h);
        }
        h
    }

    fn make_root_sig(&mut self) -> bool {
        let p0 = D3D12_ROOT_PARAMETER {
            ParameterType: D3D12_ROOT_PARAMETER_TYPE_32BIT_CONSTANTS,
            u: D3D12_ROOT_PARAMETER__union_2 {
                Constants: D3D12_ROOT_CONSTANTS {
                    ShaderRegister: 0,
                    RegisterSpace: 0,
                    Num32BitValues: 2,
                },
            },
            ShaderVisibility: D3D12_SHADER_VISIBILITY_VERTEX,
        };
        let p1 = D3D12_ROOT_PARAMETER {
            ParameterType: D3D12_ROOT_PARAMETER_TYPE_SRV,
            u: D3D12_ROOT_PARAMETER__union_2 {
                Descriptor: D3D12_ROOT_DESCRIPTOR {
                    ShaderRegister: 0,
                    RegisterSpace: 0,
                },
            },
            ShaderVisibility: D3D12_SHADER_VISIBILITY_PIXEL,
        };
        let params = [p0, p1];
        let samp = D3D12_STATIC_SAMPLER_DESC {
            Filter: D3D12_FILTER_MIN_MAG_MIP_POINT,
            AddressU: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
            AddressV: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
            AddressW: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
            ComparisonFunc: D3D12_COMPARISON_FUNC_NEVER,
            BorderColor: D3D12_STATIC_BORDER_COLOR_OPAQUE_BLACK,
            MaxLOD: D3D12_FLOAT32_MAX,
            ShaderRegister: 0,
            RegisterSpace: 0,
            ShaderVisibility: D3D12_SHADER_VISIBILITY_PIXEL,
            ..z()
        };
        let rs = D3D12_ROOT_SIGNATURE_DESC {
            NumParameters: 2,
            pParameters: params.as_ptr() as u64,
            NumStaticSamplers: 1,
            pStaticSamplers: &samp as *const _ as u64,
            Flags: D3D12_ROOT_SIGNATURE_FLAG_ALLOW_INPUT_ASSEMBLER_INPUT_LAYOUT,
        };
        let mut blob = 0u64;
        let mut err = 0u64;
        unsafe {
            let hr =
                D3D12SerializeRootSignature(&rs, D3D_ROOT_SIGNATURE_VERSION_1, &mut blob, &mut err);
            if err != 0 {
                release_obj(err);
            }
            if hr < 0 || blob == 0 {
                return false;
            }
            let bp: extern "system" fn(u64) -> u64 = vfn(blob, VT_BLOB_PTR);
            let bs: extern "system" fn(u64) -> u64 = vfn(blob, VT_BLOB_SIZE);
            let code_ptr = bp(blob) as *const u8;
            let code_len = bs(blob);
            let mut out = 0u64;
            let f: extern "system" fn(u64, u32, *const u8, u64, *const D12Guid, *mut u64) -> i32 =
                vfn(self.dev, VT_DEV_CREATE_ROOT);
            let hr2 = f(
                self.dev,
                0,
                code_ptr,
                code_len,
                &self.guids[G_ROOT],
                &mut out,
            );
            release_obj(blob);
            if hr2 < 0 {
                return false;
            }
            if self.root_sig != 0 {
                release_obj(self.root_sig);
            }
            self.root_sig = out;
            true
        }
    }

    fn make_pso(&mut self, fmt: u32) -> bool {
        let mut vs = 0u64;
        let mut ps = 0u64;
        let mut err_vs = 0u64;
        let mut err_ps = 0u64;
        let fname = CString::new("cr.hlsl").unwrap();
        let entry_vs = CString::new("VSMain").unwrap();
        let entry_ps = CString::new("PSMain").unwrap();
        let target_vs = CString::new("vs_5_0").unwrap();
        let target_ps = CString::new("ps_5_0").unwrap();
        unsafe {
            let hr_vs = D3DCompile(
                D12_HLSL.as_ptr() as *const c_void,
                D12_HLSL.len(),
                fname.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                entry_vs.as_ptr(),
                target_vs.as_ptr(),
                D3DCOMPILE_OPTIMIZATION_LEVEL3,
                0,
                &mut vs,
                &mut err_vs,
            );
            let hr_ps = D3DCompile(
                D12_HLSL.as_ptr() as *const c_void,
                D12_HLSL.len(),
                fname.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                entry_ps.as_ptr(),
                target_ps.as_ptr(),
                D3DCOMPILE_OPTIMIZATION_LEVEL3,
                0,
                &mut ps,
                &mut err_ps,
            );
            if err_vs != 0 {
                release_obj(err_vs);
            }
            if err_ps != 0 {
                release_obj(err_ps);
            }
            if hr_vs < 0 || hr_ps < 0 || vs == 0 || ps == 0 {
                release_obj(vs);
                release_obj(ps);
                return false;
            }
            let pos = CString::new("POSITION").unwrap();
            let tex = CString::new("TEXCOORD").unwrap();
            let col = CString::new("COLOR").unwrap();
            let elems = [
                D3D12_INPUT_ELEMENT_DESC {
                    SemanticName: pos.as_ptr() as u64,
                    Format: DXGI_FORMAT_R32G32_FLOAT,
                    InputSlotClass: D3D12_INPUT_CLASSIFICATION_PER_VERTEX_DATA,
                    ..z()
                },
                D3D12_INPUT_ELEMENT_DESC {
                    SemanticName: tex.as_ptr() as u64,
                    Format: DXGI_FORMAT_R32G32_FLOAT,
                    AlignedByteOffset: 8,
                    InputSlotClass: D3D12_INPUT_CLASSIFICATION_PER_VERTEX_DATA,
                    ..z()
                },
                D3D12_INPUT_ELEMENT_DESC {
                    SemanticName: col.as_ptr() as u64,
                    Format: DXGI_FORMAT_R8G8B8A8_UNORM,
                    AlignedByteOffset: 16,
                    InputSlotClass: D3D12_INPUT_CLASSIFICATION_PER_VERTEX_DATA,
                    ..z()
                },
            ];
            let bp: extern "system" fn(u64) -> u64 = vfn(vs, VT_BLOB_PTR);
            let bs: extern "system" fn(u64) -> u64 = vfn(vs, VT_BLOB_SIZE);
            let pb: extern "system" fn(u64) -> u64 = vfn(ps, VT_BLOB_PTR);
            let psz: extern "system" fn(u64) -> u64 = vfn(ps, VT_BLOB_SIZE);
            let mut pd: D3D12_GRAPHICS_PIPELINE_STATE_DESC = z();
            pd.pRootSignature = self.root_sig;
            pd.VS = D3D12_SHADER_BYTECODE {
                pShaderBytecode: bp(vs),
                BytecodeLength: bs(vs),
            };
            pd.PS = D3D12_SHADER_BYTECODE {
                pShaderBytecode: pb(ps),
                BytecodeLength: psz(ps),
            };
            pd.BlendState.RenderTarget[0].BlendEnable = 1;
            pd.BlendState.RenderTarget[0].SrcBlend = D3D12_BLEND_ONE;
            pd.BlendState.RenderTarget[0].DestBlend = D3D12_BLEND_INV_SRC_ALPHA;
            pd.BlendState.RenderTarget[0].BlendOp = D3D12_BLEND_OP_ADD;
            pd.BlendState.RenderTarget[0].SrcBlendAlpha = D3D12_BLEND_ONE;
            pd.BlendState.RenderTarget[0].DestBlendAlpha = D3D12_BLEND_INV_SRC_ALPHA;
            pd.BlendState.RenderTarget[0].BlendOpAlpha = D3D12_BLEND_OP_ADD;
            pd.BlendState.RenderTarget[0].RenderTargetWriteMask =
                D3D12_COLOR_WRITE_ENABLE_ALL as u8;
            pd.RasterizerState.FillMode = D3D12_FILL_MODE_SOLID;
            pd.RasterizerState.CullMode = D3D12_CULL_MODE_NONE;
            pd.RasterizerState.DepthClipEnable = 1;
            pd.SampleMask = 0xFFFF_FFFF;
            pd.PrimitiveTopologyType = D3D12_PRIMITIVE_TOPOLOGY_TYPE_TRIANGLE;
            pd.NumRenderTargets = 1;
            pd.RTVFormats[0] = fmt;
            pd.SampleDesc.Count = 1;
            pd.InputLayout = D3D12_INPUT_LAYOUT_DESC {
                pInputElementDescs: elems.as_ptr() as u64,
                NumElements: 3,
            };
            let mut out = 0u64;
            let f: extern "system" fn(
                u64,
                *const D3D12_GRAPHICS_PIPELINE_STATE_DESC,
                *const D12Guid,
                *mut u64,
            ) -> i32 = vfn(self.dev, VT_DEV_CREATE_PSO);
            let hr = f(self.dev, &pd, &self.guids[G_PSO], &mut out);
            release_obj(vs);
            release_obj(ps);
            if hr < 0 {
                return false;
            }
            if self.pso != 0 {
                release_obj(self.pso);
            }
            self.pso = out;
            true
        }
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
        self.guids[G_DEVICE] = IID_ID3D12Device;
        self.guids[G_QUEUE] = IID_ID3D12CommandQueue;
        self.guids[G_ALLOC] = IID_ID3D12CommandAllocator;
        self.guids[G_LIST] = IID_ID3D12GraphicsCommandList;
        self.guids[G_FENCE] = IID_ID3D12Fence;
        self.guids[G_HEAP] = IID_ID3D12DescriptorHeap;
        self.guids[G_RESOURCE] = IID_ID3D12Resource;
        self.guids[G_ROOT] = IID_ID3D12RootSignature;
        self.guids[G_PSO] = IID_ID3D12PipelineState;
        self.guids[G_FACTORY2] = IID_IDXGIFactory2;
        self.guids[G_SWAPCHAIN3] = IID_IDXGISwapChain3;
        unsafe {
            self.fence_ev = CreateEventW(std::ptr::null(), 0, 0, std::ptr::null());
            if self.fence_ev.is_null() {
                self.note = "CreateEventW failed";
                return false;
            }
            if D3D12CreateDevice(
                std::ptr::null(),
                D3D_FEATURE_LEVEL_11_0,
                &self.guids[G_DEVICE],
                &mut self.dev,
            ) < 0
                || self.dev == 0
            {
                self.note = "D3D12CreateDevice failed";
                return false;
            }
            let qd = D3D12_COMMAND_QUEUE_DESC {
                Type: D3D12_COMMAND_LIST_TYPE_DIRECT,
                ..z()
            };
            let fcq: extern "system" fn(
                u64,
                *const D3D12_COMMAND_QUEUE_DESC,
                *const D12Guid,
                *mut u64,
            ) -> i32 = vfn(self.dev, VT_DEV_CREATE_QUEUE);
            if fcq(self.dev, &qd, &self.guids[G_QUEUE], &mut self.queue) < 0 {
                self.note = "CreateCommandQueue failed";
                return false;
            }
            let fca: extern "system" fn(u64, u32, *const D12Guid, *mut u64) -> i32 =
                vfn(self.dev, VT_DEV_CREATE_ALLOC);
            if fca(
                self.dev,
                D3D12_COMMAND_LIST_TYPE_DIRECT,
                &self.guids[G_ALLOC],
                &mut self.alloc,
            ) < 0
            {
                self.note = "CreateCommandAllocator failed";
                return false;
            }
            let fcl: extern "system" fn(u64, u32, u32, u64, u64, *const D12Guid, *mut u64) -> i32 =
                vfn(self.dev, VT_DEV_CREATE_LIST);
            if fcl(
                self.dev,
                0,
                D3D12_COMMAND_LIST_TYPE_DIRECT,
                self.alloc,
                0,
                &self.guids[G_LIST],
                &mut self.cmd,
            ) < 0
            {
                self.note = "CreateCommandList failed";
                return false;
            }
            let close_f: extern "system" fn(u64) -> i32 = vfn(self.cmd, VT_LIST_CLOSE);
            let _ = close_f(self.cmd);
            let fcf: extern "system" fn(u64, u64, u32, *const D12Guid, *mut u64) -> i32 =
                vfn(self.dev, VT_DEV_CREATE_FENCE);
            if fcf(
                self.dev,
                0,
                D3D12_FENCE_FLAG_NONE,
                &self.guids[G_FENCE],
                &mut self.fence,
            ) < 0
            {
                self.note = "CreateFence failed";
                return false;
            }
            let rtv_hd = D3D12_DESCRIPTOR_HEAP_DESC {
                Type: D3D12_DESCRIPTOR_HEAP_TYPE_RTV,
                NumDescriptors: (NUM_RT + 1) as u32,
                ..z()
            };
            let fch: extern "system" fn(
                u64,
                *const D3D12_DESCRIPTOR_HEAP_DESC,
                *const D12Guid,
                *mut u64,
            ) -> i32 = vfn(self.dev, VT_DEV_CREATE_HEAP);
            if fch(self.dev, &rtv_hd, &self.guids[G_HEAP], &mut self.rtv_heap) < 0 {
                self.note = "CreateDescriptorHeap(RTV) failed";
                return false;
            }
            let fhi: extern "system" fn(u64, u32) -> u32 = vfn(self.dev, VT_DEV_HEAP_INC);
            self.rtv_inc = fhi(self.dev, D3D12_DESCRIPTOR_HEAP_TYPE_RTV);
            let rtv0 = self.heap_start(self.rtv_heap);
            let fmt = if self.capture {
                DXGI_FORMAT_R8G8B8A8_UNORM
            } else {
                DXGI_FORMAT_B8G8R8A8_UNORM
            };
            let create_rtv: extern "system" fn(u64, u64, *const c_void, u64) =
                vfn(self.dev, VT_DEV_CREATE_RTV);
            if !self.capture {
                let w = win.unwrap();
                let mut info = [0u8; 256];
                info[0] = 2;
                if ffi::SDL_GetWindowWMInfo(w, info.as_mut_ptr() as *mut c_void) != 1 {
                    self.note = "SDL_GetWindowWMInfo failed";
                    return false;
                }
                let mut hwnd_bytes = [0u8; 8];
                hwnd_bytes.copy_from_slice(&info[8..16]);
                let hwnd = u64::from_ne_bytes(hwnd_bytes);
                if hwnd == 0 {
                    self.note = "SDL window HWND unavailable";
                    return false;
                }
                let mut fac = 0u64;
                if CreateDXGIFactory1(&self.guids[G_FACTORY2], &mut fac) < 0 {
                    self.note = "CreateDXGIFactory1 failed";
                    return false;
                }
                let sd = DXGI_SWAP_CHAIN_DESC1 {
                    Width: if want_w > 0 { want_w } else { 800 },
                    Height: if want_h > 0 { want_h } else { 600 },
                    Format: fmt,
                    SampleDesc: DXGI_SAMPLE_DESC { Count: 1, ..z() },
                    BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
                    BufferCount: NUM_RT as u32,
                    SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
                    ..z()
                };
                let mut sc1 = 0u64;
                let fsc: extern "system" fn(
                    u64,
                    u64,
                    u64,
                    *const DXGI_SWAP_CHAIN_DESC1,
                    *const c_void,
                    *const c_void,
                    *mut u64,
                ) -> i32 = vfn(fac, VT_FACTORY_SWAPCHAIN);
                let hrsc = fsc(
                    fac,
                    self.queue,
                    hwnd,
                    &sd,
                    std::ptr::null(),
                    std::ptr::null(),
                    &mut sc1,
                );
                release_obj(fac);
                if hrsc < 0 || sc1 == 0 {
                    self.note = "CreateSwapChainForHwnd failed";
                    return false;
                }
                let fqi: extern "system" fn(u64, *const D12Guid, *mut u64) -> i32 = vfn(sc1, VT_QI);
                let hrqi = fqi(sc1, &self.guids[G_SWAPCHAIN3], &mut self.swap);
                release_obj(sc1);
                if hrqi < 0 || self.swap == 0 {
                    self.note = "IDXGISwapChain3 failed";
                    return false;
                }
                for i in 0..NUM_RT {
                    let fgb: extern "system" fn(u64, u32, *const D12Guid, *mut u64) -> i32 =
                        vfn(self.swap, VT_SWAP_GETBUFFER);
                    if fgb(
                        self.swap,
                        i as u32,
                        &self.guids[G_RESOURCE],
                        &mut self.rt[i],
                    ) < 0
                    {
                        return false;
                    }
                    create_rtv(
                        self.dev,
                        self.rt[i],
                        std::ptr::null(),
                        rtv0 + i as u64 * self.rtv_inc as u64,
                    );
                }
            } else {
                self.cap_w = if want_w > 0 { want_w } else { 1 };
                self.cap_h = if want_h > 0 { want_h } else { 1 };
                self.cap_map = vec![0u8; self.cap_w as usize * self.cap_h as usize * 4];
                self.cap_pitch = ((self.cap_w * 4) + 255) & 0xFFFF_FF00;
                let mut cap_tex = 0u64;
                if !self.make_texture(
                    self.cap_w,
                    self.cap_h,
                    fmt,
                    D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET,
                    D3D12_RESOURCE_STATE_RENDER_TARGET,
                    &mut cap_tex,
                ) {
                    self.note = "capture texture failed";
                    return false;
                }
                self.cap_tex = cap_tex;
                create_rtv(
                    self.dev,
                    self.cap_tex,
                    std::ptr::null(),
                    rtv0 + NUM_RT as u64 * self.rtv_inc as u64,
                );
                let mut cap_readback = 0u64;
                if !self.make_buffer(
                    self.cap_pitch as u64 * self.cap_h as u64,
                    D3D12_HEAP_TYPE_READBACK,
                    D3D12_RESOURCE_FLAG_NONE,
                    D3D12_RESOURCE_STATE_COPY_DEST,
                    &mut cap_readback,
                ) {
                    self.note = "capture readback failed";
                    return false;
                }
                self.cap_readback = cap_readback;
            }
            let mut atlas = 0u64;
            if !self.make_texture(
                ATLAS_W,
                ATLAS_H,
                DXGI_FORMAT_R8_UNORM,
                D3D12_RESOURCE_FLAG_NONE,
                D3D12_RESOURCE_STATE_COPY_DEST,
                &mut atlas,
            ) {
                self.note = "atlas texture failed";
                return false;
            }
            self.atlas = atlas;
            let srv_hd = D3D12_DESCRIPTOR_HEAP_DESC {
                Type: D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,
                NumDescriptors: 1,
                Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                ..z()
            };
            let fch2: extern "system" fn(
                u64,
                *const D3D12_DESCRIPTOR_HEAP_DESC,
                *const D12Guid,
                *mut u64,
            ) -> i32 = vfn(self.dev, VT_DEV_CREATE_HEAP);
            if fch2(self.dev, &srv_hd, &self.guids[G_HEAP], &mut self.srv_heap) < 0 {
                self.note = "CreateDescriptorHeap(SRV) failed";
                return false;
            }
            let srvd = D3D12_SHADER_RESOURCE_VIEW_DESC {
                Format: DXGI_FORMAT_R8_UNORM,
                ViewDimension: D3D12_SRV_DIMENSION_TEXTURE2D,
                Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
                u: D3D12_SHADER_RESOURCE_VIEW_DESC__union_1 {
                    Texture2D: D3D12_TEX2D_SRV {
                        MipLevels: 1,
                        ..z()
                    },
                },
            };
            let srv_cpu = self.heap_start(self.srv_heap);
            let fcs: extern "system" fn(u64, u64, *const D3D12_SHADER_RESOURCE_VIEW_DESC, u64) =
                vfn(self.dev, VT_DEV_CREATE_SRV);
            fcs(self.dev, self.atlas, &srvd, srv_cpu);
            if !self.make_root_sig() {
                self.note = "root signature failed";
                return false;
            }
            if !self.make_pso(fmt) {
                self.note = "pipeline failed";
                return false;
            }
            self.vb_cap = 65536;
            let mut vb = 0u64;
            if !self.make_buffer(
                self.vb_cap as u64 * 20,
                D3D12_HEAP_TYPE_UPLOAD,
                D3D12_RESOURCE_FLAG_NONE,
                D3D12_RESOURCE_STATE_GENERIC_READ,
                &mut vb,
            ) {
                self.note = "vertex buffer failed";
                return false;
            }
            self.vb = vb;
            let rng = D3D12_RANGE { Begin: 0, End: 0 };
            let mut vb_map = 0u64;
            let fmap: extern "system" fn(u64, u32, *const D3D12_RANGE, *mut u64) -> i32 =
                vfn(self.vb, VT_RES_MAP);
            if fmap(self.vb, 0, &rng, &mut vb_map) < 0 || vb_map == 0 {
                self.note = "Map(vb) failed";
                return false;
            }
            self.vb_map = vb_map as *mut u8;
            true
        }
    }

    pub fn upload_atlas(&mut self, r8: &[u8], w: u32, h: u32) -> bool {
        if !self.ready || self.dev == 0 || self.atlas == 0 || w != ATLAS_W || h != ATLAS_H {
            return false;
        }
        self.wait();
        let bytes = w as u64 * h as u64;
        let mut staging = 0u64;
        if !self.make_buffer(
            bytes,
            D3D12_HEAP_TYPE_UPLOAD,
            D3D12_RESOURCE_FLAG_NONE,
            D3D12_RESOURCE_STATE_GENERIC_READ,
            &mut staging,
        ) {
            return false;
        }
        unsafe {
            let r0 = D3D12_RANGE { Begin: 0, End: 0 };
            let mut map = 0u64;
            let fmap: extern "system" fn(u64, u32, *const D3D12_RANGE, *mut u64) -> i32 =
                vfn(staging, VT_RES_MAP);
            if fmap(staging, 0, &r0, &mut map) < 0 || map == 0 {
                release_obj(staging);
                return false;
            }
            std::ptr::copy_nonoverlapping(r8.as_ptr(), map as *mut u8, bytes as usize);
            let funmap: extern "system" fn(u64, u32, *const c_void) = vfn(staging, VT_RES_UNMAP);
            funmap(staging, 0, std::ptr::null());
            let frst: extern "system" fn(u64) -> i32 = vfn(self.alloc, VT_ALLOC_RESET);
            let _ = frst(self.alloc);
            let flst: extern "system" fn(u64, u64, u64) -> i32 = vfn(self.cmd, VT_LIST_RESET);
            let _ = flst(self.cmd, self.alloc, 0);
            if self.atlas_uploaded {
                self.barrier(
                    self.atlas,
                    D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE,
                    D3D12_RESOURCE_STATE_COPY_DEST,
                );
            }
            let dst_loc = D3D12_TEXTURE_COPY_LOCATION {
                pResource: self.atlas,
                Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
                u: D3D12_TEXTURE_COPY_LOCATION__union_4 {
                    SubresourceIndex: 0,
                },
            };
            let src_loc = D3D12_TEXTURE_COPY_LOCATION {
                pResource: staging,
                Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
                u: D3D12_TEXTURE_COPY_LOCATION__union_4 {
                    PlacedFootprint: D3D12_PLACED_SUBRESOURCE_FOOTPRINT {
                        Offset: 0,
                        Footprint: D3D12_SUBRESOURCE_FOOTPRINT {
                            Format: DXGI_FORMAT_R8_UNORM,
                            Width: ATLAS_W,
                            Height: ATLAS_H,
                            Depth: 1,
                            RowPitch: ATLAS_W,
                        },
                    },
                },
            };
            let fcopy: extern "system" fn(
                u64,
                *const D3D12_TEXTURE_COPY_LOCATION,
                u32,
                u32,
                u32,
                *const D3D12_TEXTURE_COPY_LOCATION,
                *const D3D12_BOX,
            ) = vfn(self.cmd, VT_LIST_COPY_TEX);
            fcopy(self.cmd, &dst_loc, 0, 0, 0, &src_loc, std::ptr::null());
            self.barrier(
                self.atlas,
                D3D12_RESOURCE_STATE_COPY_DEST,
                D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE,
            );
            self.atlas_uploaded = true;
            let fclose: extern "system" fn(u64) -> i32 = vfn(self.cmd, VT_LIST_CLOSE);
            let _ = fclose(self.cmd);
            let lists = [self.cmd];
            let fexec: extern "system" fn(u64, u32, *const u64) = vfn(self.queue, VT_QUEUE_EXECUTE);
            fexec(self.queue, 1, lists.as_ptr());
            let _ = self.signal_wait();
            release_obj(staging);
            true
        }
    }

    fn grow_vb(&mut self, need: u32) -> bool {
        if need <= self.vb_cap {
            return true;
        }
        self.wait();
        let mut cap = self.vb_cap;
        while cap < need {
            cap *= 2;
        }
        unsafe {
            if !self.vb_map.is_null() {
                let funmap: extern "system" fn(u64, u32, *const c_void) =
                    vfn(self.vb, VT_RES_UNMAP);
                funmap(self.vb, 0, std::ptr::null());
            }
        }
        release_obj(self.vb);
        self.vb = 0;
        self.vb_map = null_mut();
        let mut vb = 0u64;
        if !self.make_buffer(
            cap as u64 * 20,
            D3D12_HEAP_TYPE_UPLOAD,
            D3D12_RESOURCE_FLAG_NONE,
            D3D12_RESOURCE_STATE_GENERIC_READ,
            &mut vb,
        ) {
            return false;
        }
        self.vb = vb;
        unsafe {
            let rng = D3D12_RANGE { Begin: 0, End: 0 };
            let mut map = 0u64;
            let fmap: extern "system" fn(u64, u32, *const D3D12_RANGE, *mut u64) -> i32 =
                vfn(self.vb, VT_RES_MAP);
            if fmap(self.vb, 0, &rng, &mut map) < 0 || map == 0 {
                return false;
            }
            self.vb_map = map as *mut u8;
        }
        self.vb_cap = cap;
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
        if !self.ready || self.dev == 0 || self.pso == 0 {
            return false;
        }
        if !self.capture && (w <= 0 || h <= 0) {
            return false;
        }
        let need = if count > 0 { count } else { 1 };
        if !self.grow_vb(need) {
            return false;
        }
        self.wait();
        if count > 0 && !verts.is_null() && !self.vb_map.is_null() {
            unsafe {
                std::ptr::copy_nonoverlapping(verts, self.vb_map, count as usize * 20);
            }
        }
        unsafe {
            let frst: extern "system" fn(u64) -> i32 = vfn(self.alloc, VT_ALLOC_RESET);
            let _ = frst(self.alloc);
            let flst: extern "system" fn(u64, u64, u64) -> i32 = vfn(self.cmd, VT_LIST_RESET);
            let _ = flst(self.cmd, self.alloc, 0);
            let rtv0 = self.heap_start(self.rtv_heap);
            let is_win = !self.capture;
            let fw = if self.capture { self.cap_w } else { w as u32 };
            let fh = if self.capture { self.cap_h } else { h as u32 };
            let target;
            let rtv;
            if is_win {
                let fcur: extern "system" fn(u64) -> u32 = vfn(self.swap, VT_SWAP_CURRENT);
                let idx = fcur(self.swap);
                target = self.rt[idx as usize];
                rtv = rtv0 + idx as u64 * self.rtv_inc as u64;
                self.barrier(
                    target,
                    D3D12_RESOURCE_STATE_PRESENT,
                    D3D12_RESOURCE_STATE_RENDER_TARGET,
                );
            } else {
                target = self.cap_tex;
                rtv = rtv0 + NUM_RT as u64 * self.rtv_inc as u64;
                if self.cap_state_copy {
                    self.barrier(
                        self.cap_tex,
                        D3D12_RESOURCE_STATE_COPY_SOURCE,
                        D3D12_RESOURCE_STATE_RENDER_TARGET,
                    );
                    self.cap_state_copy = false;
                }
            }
            let froot: extern "system" fn(u64, u64) = vfn(self.cmd, VT_LIST_ROOT_SIG);
            froot(self.cmd, self.root_sig);
            let fpso: extern "system" fn(u64, u64) = vfn(self.cmd, VT_LIST_SET_PSO);
            fpso(self.cmd, self.pso);
            let heaps = [self.srv_heap];
            let fheaps: extern "system" fn(u64, u32, *const u64) = vfn(self.cmd, VT_LIST_HEAPS);
            fheaps(self.cmd, 1, heaps.as_ptr());
            let vp = D3D12_VIEWPORT {
                TopLeftX: 0.0,
                TopLeftY: 0.0,
                Width: fw as f32,
                Height: fh as f32,
                MinDepth: 0.0,
                MaxDepth: 1.0,
            };
            let fvp: extern "system" fn(u64, u32, *const D3D12_VIEWPORT) =
                vfn(self.cmd, VT_LIST_VIEWPORTS);
            fvp(self.cmd, 1, &vp);
            let sc = D12Rect {
                left: 0,
                top: 0,
                right: fw as i32,
                bottom: fh as i32,
            };
            let fsc: extern "system" fn(u64, u32, *const D12Rect) = vfn(self.cmd, VT_LIST_SCISSORS);
            fsc(self.cmd, 1, &sc);
            let rtvp = [rtv];
            let fom: extern "system" fn(u64, u32, *const u64, i32, u64) = vfn(self.cmd, VT_LIST_OM);
            fom(self.cmd, 1, rtvp.as_ptr(), 0, 0);
            let clear = [
                ((clear_rgb >> 16) & 0xFF) as f32 / 255.0,
                ((clear_rgb >> 8) & 0xFF) as f32 / 255.0,
                (clear_rgb & 0xFF) as f32 / 255.0,
                1.0,
            ];
            let fclear: extern "system" fn(u64, u64, *const f32, u32, *const c_void) =
                vfn(self.cmd, VT_LIST_CLEAR);
            fclear(self.cmd, rtv, clear.as_ptr(), 0, std::ptr::null());
            let ftopo: extern "system" fn(u64, u32) = vfn(self.cmd, VT_LIST_TOPOLOGY);
            ftopo(self.cmd, D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            let view2 = [fw as f32, fh as f32];
            let fconst: extern "system" fn(u64, u32, u32, *const f32, u32) =
                vfn(self.cmd, VT_LIST_CONSTANTS);
            fconst(self.cmd, 0, 2, view2.as_ptr(), 0);
            let fgpu: extern "system" fn(u64) -> u64 = vfn(self.atlas, VT_RES_GPU_VA);
            let fsrv: extern "system" fn(u64, u32, u64) = vfn(self.cmd, VT_LIST_SRV_ROOT);
            fsrv(self.cmd, 1, fgpu(self.atlas));
            let fvbgpu: extern "system" fn(u64) -> u64 = vfn(self.vb, VT_RES_GPU_VA);
            let vbv = D3D12_VERTEX_BUFFER_VIEW {
                BufferLocation: fvbgpu(self.vb),
                SizeInBytes: count * 20,
                StrideInBytes: 20,
            };
            let fvb: extern "system" fn(u64, u32, u32, *const D3D12_VERTEX_BUFFER_VIEW) =
                vfn(self.cmd, VT_LIST_VB);
            fvb(self.cmd, 0, 1, &vbv);
            if count > 0 {
                let fdraw: extern "system" fn(u64, u32, u32, u32, u32) =
                    vfn(self.cmd, VT_LIST_DRAW);
                fdraw(self.cmd, count, 1, 0, 0);
            }
            let fclose: extern "system" fn(u64) -> i32 = vfn(self.cmd, VT_LIST_CLOSE);
            if is_win {
                self.barrier(
                    target,
                    D3D12_RESOURCE_STATE_RENDER_TARGET,
                    D3D12_RESOURCE_STATE_PRESENT,
                );
                let _ = fclose(self.cmd);
                let lists = [self.cmd];
                let fexec: extern "system" fn(u64, u32, *const u64) =
                    vfn(self.queue, VT_QUEUE_EXECUTE);
                fexec(self.queue, 1, lists.as_ptr());
                let fpresent: extern "system" fn(u64, u32, u32) -> i32 =
                    vfn(self.swap, VT_SWAP_PRESENT);
                if fpresent(self.swap, 1, 0) < 0 {
                    let _ = self.signal_wait();
                    return false;
                }
                let _ = self.signal_wait();
                return true;
            }
            self.barrier(
                self.cap_tex,
                D3D12_RESOURCE_STATE_RENDER_TARGET,
                D3D12_RESOURCE_STATE_COPY_SOURCE,
            );
            self.cap_state_copy = true;
            let dst_loc = D3D12_TEXTURE_COPY_LOCATION {
                pResource: self.cap_readback,
                Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
                u: D3D12_TEXTURE_COPY_LOCATION__union_4 {
                    PlacedFootprint: D3D12_PLACED_SUBRESOURCE_FOOTPRINT {
                        Offset: 0,
                        Footprint: D3D12_SUBRESOURCE_FOOTPRINT {
                            Format: DXGI_FORMAT_R8G8B8A8_UNORM,
                            Width: self.cap_w,
                            Height: self.cap_h,
                            Depth: 1,
                            RowPitch: self.cap_pitch,
                        },
                    },
                },
            };
            let src_loc = D3D12_TEXTURE_COPY_LOCATION {
                pResource: self.cap_tex,
                Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
                u: D3D12_TEXTURE_COPY_LOCATION__union_4 {
                    SubresourceIndex: 0,
                },
            };
            let fcopy: extern "system" fn(
                u64,
                *const D3D12_TEXTURE_COPY_LOCATION,
                u32,
                u32,
                u32,
                *const D3D12_TEXTURE_COPY_LOCATION,
                *const D3D12_BOX,
            ) = vfn(self.cmd, VT_LIST_COPY_TEX);
            fcopy(self.cmd, &dst_loc, 0, 0, 0, &src_loc, std::ptr::null());
            let _ = fclose(self.cmd);
            let lists = [self.cmd];
            let fexec: extern "system" fn(u64, u32, *const u64) = vfn(self.queue, VT_QUEUE_EXECUTE);
            fexec(self.queue, 1, lists.as_ptr());
            let _ = self.signal_wait();
            let rr = D3D12_RANGE {
                Begin: 0,
                End: self.cap_pitch as u64 * self.cap_h as u64,
            };
            let mut map = 0u64;
            let fmap: extern "system" fn(u64, u32, *const D3D12_RANGE, *mut u64) -> i32 =
                vfn(self.cap_readback, VT_RES_MAP);
            if fmap(self.cap_readback, 0, &rr, &mut map) < 0 || map == 0 {
                return false;
            }
            let row_bytes = self.cap_w as usize * 4;
            for y in 0..self.cap_h as usize {
                let src = (map + y as u64 * self.cap_pitch as u64) as *const u8;
                let dst_off = y * row_bytes;
                std::ptr::copy_nonoverlapping(
                    src,
                    self.cap_map.as_mut_ptr().add(dst_off),
                    row_bytes,
                );
            }
            let wr = D3D12_RANGE { Begin: 0, End: 0 };
            let funmap: extern "system" fn(u64, u32, *const D3D12_RANGE) =
                vfn(self.cap_readback, VT_RES_UNMAP);
            funmap(self.cap_readback, 0, &wr);
            true
        }
    }

    pub fn cap_bytes(&self) -> Option<&[u8]> {
        if self.cap_map.is_empty() {
            None
        } else {
            Some(&self.cap_map)
        }
    }

    pub fn shutdown(&mut self) {
        unsafe {
            if self.dev == 0 {
                if !self.fence_ev.is_null() {
                    CloseHandle(self.fence_ev);
                    self.fence_ev = null_mut();
                }
                self.ready = false;
                return;
            }
            self.wait();
            self.cap_map.clear();
            if self.vb != 0 && !self.vb_map.is_null() {
                let funmap: extern "system" fn(u64, u32, *const c_void) =
                    vfn(self.vb, VT_RES_UNMAP);
                funmap(self.vb, 0, std::ptr::null());
                self.vb_map = null_mut();
            }
            for obj in [
                self.vb,
                self.cap_readback,
                self.cap_tex,
                self.atlas,
                self.srv_heap,
                self.pso,
                self.root_sig,
                self.cmd,
                self.alloc,
                self.rt[0],
                self.rt[1],
                self.rtv_heap,
                self.fence,
                self.swap,
                self.queue,
                self.dev,
            ] {
                release_obj(obj);
            }
            self.vb = 0;
            self.cap_readback = 0;
            self.cap_tex = 0;
            self.atlas = 0;
            self.srv_heap = 0;
            self.pso = 0;
            self.root_sig = 0;
            self.cmd = 0;
            self.alloc = 0;
            self.rt = [0, 0];
            self.rtv_heap = 0;
            self.fence = 0;
            self.swap = 0;
            self.queue = 0;
            self.dev = 0;
            if !self.fence_ev.is_null() {
                CloseHandle(self.fence_ev);
                self.fence_ev = null_mut();
            }
            self.atlas_uploaded = false;
            self.ready = false;
        }
    }
}
