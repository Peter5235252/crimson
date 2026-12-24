// Crimson native D3D12 backend (Windows). No WebGPU, no wgpu: D3D12 device, DXGI flip-model
// swapchain, root signature, PSO and command list are driven directly. Shaders are compiled at
// launch from HLSL with D3DCompile. This file is written for the Windows host and is not built
// on Linux; the Vulkan backend is the verified reference implementation of the same interface.
#include <windows.h>
#include <d3d12.h>
#include <dxgi1_4.h>
#include <d3dcompiler.h>
#include <SDL2/SDL.h>
#include <SDL2/SDL_syswm.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "cr_gpu.h"

#define VT(p) ((p)->lpVtbl)
#define NUM_RT 2
#define ATLAS_DIM 2048
#define ALIGN256(v) (((v) + 255u) & ~255u)

static ID3D12Device *dev;
static ID3D12CommandQueue *queue;
static IDXGISwapChain3 *swap;
static ID3D12DescriptorHeap *rtv_heap;
static UINT rtv_inc;
static ID3D12Resource *rt[NUM_RT];
static ID3D12RootSignature *root_sig;
static ID3D12PipelineState *pso;
static ID3D12CommandAllocator *alloc;
static ID3D12GraphicsCommandList *cmd;
static ID3D12Fence *fence;
static UINT64 fence_val;
static HANDLE fence_ev;
static ID3D12Resource *vb;
static uint8_t *vb_map;
static UINT vb_cap;
static ID3D12Resource *atlas;
static ID3D12DescriptorHeap *srv_heap;
static int capture;
static int cw, ch;
static ID3D12Resource *cap_tex;
static ID3D12Resource *cap_readback;
static uint8_t *cap_pixels;
static UINT cap_pitch;
static int cap_state_copy;
static char note[200];

static int d3d_ok(HRESULT hr, const char *what) {
    if (SUCCEEDED(hr)) return 1;
    snprintf(note, sizeof(note), "%s failed (0x%08lX)", what, (unsigned long)hr);
    return 0;
}

static void d3d_wait(void) {
    if (fence_val == 0u || !fence || !fence_ev) return;
    if (FAILED(VT(fence)->SetEventOnCompletion(fence, fence_val, fence_ev))) return;
    WaitForSingleObject(fence_ev, INFINITE);
}

static int d3d_signal_wait(void) {
    fence_val++;
    if (FAILED(VT(queue)->Signal(queue, fence, fence_val))) return 0;
    d3d_wait();
    return 1;
}

static int make_buffer(UINT64 size, D3D12_HEAP_TYPE heap_type, D3D12_RESOURCE_FLAGS flags,
                       D3D12_RESOURCE_STATES state, ID3D12Resource **out) {
    D3D12_HEAP_PROPERTIES hp;
    memset(&hp, 0, sizeof(hp));
    hp.Type = heap_type;
    D3D12_RESOURCE_DESC rd;
    memset(&rd, 0, sizeof(rd));
    rd.Dimension = D3D12_RESOURCE_DIMENSION_BUFFER;
    rd.Width = size < 4u ? 4u : size;
    rd.Height = 1;
    rd.DepthOrArraySize = 1;
    rd.MipLevels = 1;
    rd.SampleDesc.Count = 1;
    rd.Layout = D3D12_TEXTURE_LAYOUT_ROW_MAJOR;
    rd.Flags = flags;
    HRESULT hr = VT(dev)->CreateCommittedResource(dev, &hp, D3D12_HEAP_FLAG_NONE, &rd, state, NULL, &IID_ID3D12Resource, (void **)out);
    return d3d_ok(hr, "CreateCommittedResource(buffer)");
}

static int make_texture(UINT width, UINT height, DXGI_FORMAT fmt, D3D12_RESOURCE_FLAGS flags,
                        D3D12_RESOURCE_STATES state, ID3D12Resource **out) {
    D3D12_HEAP_PROPERTIES hp;
    memset(&hp, 0, sizeof(hp));
    hp.Type = D3D12_HEAP_TYPE_DEFAULT;
    D3D12_RESOURCE_DESC rd;
    memset(&rd, 0, sizeof(rd));
    rd.Dimension = D3D12_RESOURCE_DIMENSION_TEXTURE2D;
    rd.Width = width;
    rd.Height = height;
    rd.DepthOrArraySize = 1;
    rd.MipLevels = 1;
    rd.Format = fmt;
    rd.SampleDesc.Count = 1;
    rd.Layout = D3D12_TEXTURE_LAYOUT_UNKNOWN;
    rd.Flags = flags;
    HRESULT hr = VT(dev)->CreateCommittedResource(dev, &hp, D3D12_HEAP_FLAG_NONE, &rd, state, NULL, &IID_ID3D12Resource, (void **)out);
    return d3d_ok(hr, "CreateCommittedResource(texture)");
}

static void barrier(ID3D12Resource *res, D3D12_RESOURCE_STATES before, D3D12_RESOURCE_STATES after) {
    D3D12_RESOURCE_BARRIER b;
    memset(&b, 0, sizeof(b));
    b.Type = D3D12_RESOURCE_BARRIER_TYPE_TRANSITION;
    b.Transition.pResource = res;
    b.Transition.StateBefore = before;
    b.Transition.StateAfter = after;
    b.Transition.Subresource = D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES;
    VT(cmd)->ResourceBarrier(cmd, 1, &b);
}

static const char *kHLSL =
    "cbuffer ViewCB : register(b0) { float2 viewSize; float2 pad; };\n"
    "struct VSIn { float2 pos : POSITION; float2 uv : TEXCOORD0; float4 color : COLOR0; };\n"
    "struct PSIn { float4 pos : SV_POSITION; float2 uv : TEXCOORD0; float4 color : COLOR0; };\n"
    "PSIn VSMain(VSIn i) {\n"
    "    PSIn o;\n"
    "    o.pos = float4(i.pos.x / viewSize.x * 2.0 - 1.0, 1.0 - i.pos.y / viewSize.y * 2.0, 0.0, 1.0);\n"
    "    o.uv = i.uv; o.color = i.color; return o;\n"
    "}\n"
    "Texture2D<float> atlasTex : register(t0);\n"
    "SamplerState atlasSamp : register(s0);\n"
    "float4 PSMain(PSIn i) : SV_Target {\n"
    "    float a = atlasTex.Sample(atlasSamp, i.uv).r * i.color.a;\n"
    "    return float4(i.color.rgb * a, a);\n"
    "}\n";

static int make_root_sig(void) {
    D3D12_DESCRIPTOR_RANGE range;
    memset(&range, 0, sizeof(range));
    range.RangeType = D3D12_DESCRIPTOR_RANGE_TYPE_SRV;
    range.NumDescriptors = 1;
    range.BaseShaderRegister = 0;
    range.RegisterSpace = 0;
    range.OffsetInDescriptorsFromTableStart = 0;
    D3D12_ROOT_PARAMETER params[2];
    memset(params, 0, sizeof(params));
    params[0].ParameterType = D3D12_ROOT_PARAMETER_TYPE_32BIT_CONSTANTS;
    params[0].Constants.ShaderRegister = 0;
    params[0].Constants.RegisterSpace = 0;
    params[0].Constants.Num32BitValues = 2;
    params[0].ShaderVisibility = D3D12_SHADER_VISIBILITY_VERTEX;
    params[1].ParameterType = D3D12_ROOT_PARAMETER_TYPE_SRV;
    params[1].Descriptor.ShaderRegister = 0;
    params[1].Descriptor.RegisterSpace = 0;
    params[1].ShaderVisibility = D3D12_SHADER_VISIBILITY_PIXEL;
    D3D12_STATIC_SAMPLER_DESC samp;
    memset(&samp, 0, sizeof(samp));
    samp.Filter = D3D12_FILTER_MIN_MAG_MIP_POINT;
    samp.AddressU = D3D12_TEXTURE_ADDRESS_MODE_CLAMP;
    samp.AddressV = D3D12_TEXTURE_ADDRESS_MODE_CLAMP;
    samp.AddressW = D3D12_TEXTURE_ADDRESS_MODE_CLAMP;
    samp.ComparisonFunc = D3D12_COMPARISON_FUNC_NEVER;
    samp.BorderColor = D3D12_STATIC_BORDER_COLOR_OPAQUE_BLACK;
    samp.MaxLOD = D3D12_FLOAT32_MAX;
    samp.ShaderRegister = 0;
    samp.RegisterSpace = 0;
    samp.ShaderVisibility = D3D12_SHADER_VISIBILITY_PIXEL;
    D3D12_ROOT_SIGNATURE_DESC rs;
    memset(&rs, 0, sizeof(rs));
    rs.NumParameters = 2;
    rs.pParameters = params;
    rs.NumStaticSamplers = 1;
    rs.pStaticSamplers = &samp;
    rs.Flags = D3D12_ROOT_SIGNATURE_FLAG_ALLOW_INPUT_ASSEMBLER_INPUT_LAYOUT;
    ID3DBlob *blob = NULL, *err = NULL;
    HRESULT hr = D3D12SerializeRootSignature(&rs, D3D_ROOT_SIGNATURE_VERSION_1, &blob, &err);
    if (!d3d_ok(hr, "D3D12SerializeRootSignature")) return 0;
    hr = VT(dev)->CreateRootSignature(dev, 0, VT(blob)->GetBufferPointer(blob), VT(blob)->GetBufferSize(blob), &IID_ID3D12RootSignature, (void **)&root_sig);
    VT(blob)->Release(blob);
    return d3d_ok(hr, "CreateRootSignature");
}

static int make_pso(DXGI_FORMAT fmt) {
    ID3DBlob *vs = NULL, *ps = NULL, *err = NULL;
    HRESULT hr = D3DCompile(kHLSL, strlen(kHLSL), "cr.hlsl", NULL, NULL, "VSMain", "vs_5_0",
                            D3DCOMPILE_OPTIMIZATION_LEVEL3, 0, &vs, &err);
    if (!d3d_ok(hr, "D3DCompile(VS)")) return 0;
    hr = D3DCompile(kHLSL, strlen(kHLSL), "cr.hlsl", NULL, NULL, "PSMain", "ps_5_0",
                    D3DCOMPILE_OPTIMIZATION_LEVEL3, 0, &ps, &err);
    if (!d3d_ok(hr, "D3DCompile(PS)")) return 0;
    D3D12_INPUT_ELEMENT_DESC il[] = {
        { "POSITION", 0, DXGI_FORMAT_R32G32_FLOAT, 0, 0, D3D12_INPUT_CLASSIFICATION_PER_VERTEX_DATA, 0 },
        { "TEXCOORD", 0, DXGI_FORMAT_R32G32_FLOAT, 0, 8, D3D12_INPUT_CLASSIFICATION_PER_VERTEX_DATA, 0 },
        { "COLOR", 0, DXGI_FORMAT_R8G8B8A8_UNORM, 0, 16, D3D12_INPUT_CLASSIFICATION_PER_VERTEX_DATA, 0 },
    };
    D3D12_GRAPHICS_PIPELINE_STATE_DESC pd;
    memset(&pd, 0, sizeof(pd));
    pd.pRootSignature = root_sig;
    pd.VS.pShaderBytecode = VT(vs)->GetBufferPointer(vs);
    pd.VS.BytecodeLength = VT(vs)->GetBufferSize(vs);
    pd.PS.pShaderBytecode = VT(ps)->GetBufferPointer(ps);
    pd.PS.BytecodeLength = VT(ps)->GetBufferSize(ps);
    pd.InputLayout.pInputElementDescs = il;
    pd.InputLayout.NumElements = 3;
    pd.BlendState.RenderTarget[0].BlendEnable = TRUE;
    pd.BlendState.RenderTarget[0].SrcBlend = D3D12_BLEND_ONE;
    pd.BlendState.RenderTarget[0].DestBlend = D3D12_BLEND_INV_SRC_ALPHA;
    pd.BlendState.RenderTarget[0].BlendOp = D3D12_BLEND_OP_ADD;
    pd.BlendState.RenderTarget[0].SrcBlendAlpha = D3D12_BLEND_ONE;
    pd.BlendState.RenderTarget[0].DestBlendAlpha = D3D12_BLEND_INV_SRC_ALPHA;
    pd.BlendState.RenderTarget[0].BlendOpAlpha = D3D12_BLEND_OP_ADD;
    pd.BlendState.RenderTarget[0].RenderTargetWriteMask = D3D12_COLOR_WRITE_ENABLE_ALL;
    pd.RasterizerState.FillMode = D3D12_FILL_MODE_SOLID;
    pd.RasterizerState.CullMode = D3D12_CULL_MODE_NONE;
    pd.RasterizerState.DepthClipEnable = TRUE;
    pd.SampleMask = 0xFFFFFFFFu;
    pd.PrimitiveTopologyType = D3D12_PRIMITIVE_TOPOLOGY_TYPE_TRIANGLE;
    pd.NumRenderTargets = 1;
    pd.RTVFormats[0] = fmt;
    pd.SampleDesc.Count = 1;
    HRESULT hr2 = VT(dev)->CreateGraphicsPipelineState(dev, &pd, &IID_ID3D12PipelineState, (void **)&pso);
    VT(vs)->Release(vs);
    VT(ps)->Release(ps);
    return d3d_ok(hr2, "CreateGraphicsPipelineState");
}

int cr_gpu_init(void *sdl_window, int offscreen_w, int offscreen_h) {
    memset(note, 0, sizeof(note));
    capture = sdl_window == NULL;
    fence_ev = CreateEventW(NULL, FALSE, FALSE, NULL);
    if (FAILED(D3D12CreateDevice(NULL, D3D_FEATURE_LEVEL_11_0, &IID_ID3D12Device, (void **)&dev))) {
        snprintf(note, sizeof(note), "D3D12CreateDevice failed");
        return 0;
    }
    D3D12_COMMAND_QUEUE_DESC qd;
    memset(&qd, 0, sizeof(qd));
    qd.Type = D3D12_COMMAND_QUEUE_TYPE_DIRECT;
    if (!d3d_ok(VT(dev)->CreateCommandQueue(dev, &qd, &IID_ID3D12CommandQueue, (void **)&queue), "CreateCommandQueue")) return 0;
    if (!d3d_ok(VT(dev)->CreateCommandAllocator(dev, D3D12_COMMAND_LIST_TYPE_DIRECT, &IID_ID3D12CommandAllocator, (void **)&alloc), "CreateCommandAllocator")) return 0;
    if (!d3d_ok(VT(dev)->CreateCommandList(dev, 0, D3D12_COMMAND_LIST_TYPE_DIRECT, alloc, NULL, &IID_ID3D12GraphicsCommandList, (void **)&cmd), "CreateCommandList")) return 0;
    VT(cmd)->Close(cmd);
    if (!d3d_ok(VT(dev)->CreateFence(dev, 0, D3D12_FENCE_FLAG_NONE, &IID_ID3D12Fence, (void **)&fence), "CreateFence")) return 0;

    D3D12_DESCRIPTOR_HEAP_DESC hd;
    memset(&hd, 0, sizeof(hd));
    hd.Type = D3D12_DESCRIPTOR_HEAP_TYPE_RTV;
    hd.NumDescriptors = NUM_RT + 1;
    if (!d3d_ok(VT(dev)->CreateDescriptorHeap(dev, &hd, &IID_ID3D12DescriptorHeap, (void **)&rtv_heap), "CreateDescriptorHeap(RTV)")) return 0;
    rtv_inc = VT(dev)->GetDescriptorHandleIncrementSize(dev, D3D12_DESCRIPTOR_HEAP_TYPE_RTV);
    D3D12_CPU_DESCRIPTOR_HANDLE rtv0;
    VT(rtv_heap)->GetCPUDescriptorHandleForHeapStart(rtv_heap, &rtv0);

    DXGI_FORMAT fmt = capture ? DXGI_FORMAT_R8G8B8A8_UNORM : DXGI_FORMAT_B8G8R8A8_UNORM;
    if (!capture) {
        SDL_SysWMinfo wm;
        SDL_VERSION(&wm.version);
        if (!SDL_GetWindowWMInfo((SDL_Window *)sdl_window, &wm) || wm.subsystem != SDL_SYSWM_WINDOWS) {
            snprintf(note, sizeof(note), "SDL_GetWindowWMInfo failed");
            return 0;
        }
        HWND hwnd = wm.info.win.window;
        IDXGIFactory2 *fac = NULL;
        if (!d3d_ok(CreateDXGIFactory1(&IID_IDXGIFactory2, (void **)&fac), "CreateDXGIFactory1")) return 0;
        DXGI_SWAP_CHAIN_DESC1 sd;
        memset(&sd, 0, sizeof(sd));
        sd.Width = (UINT)(offscreen_w > 0 ? offscreen_w : 800);
        sd.Height = (UINT)(offscreen_h > 0 ? offscreen_h : 600);
        sd.Format = fmt;
        sd.SampleDesc.Count = 1;
        sd.BufferUsage = DXGI_USAGE_RENDER_TARGET_OUTPUT;
        sd.BufferCount = NUM_RT;
        sd.OutputWindow = hwnd;
        sd.Windowed = TRUE;
        sd.SwapEffect = DXGI_SWAP_EFFECT_FLIP_DISCARD;
        IDXGISwapChain1 *sc1 = NULL;
        HRESULT hr = VT(fac)->CreateSwapChainForHwnd(fac, (IUnknown *)queue, hwnd, &sd, NULL, NULL, &sc1);
        VT(fac)->Release(fac);
        if (!d3d_ok(hr, "CreateSwapChainForHwnd")) return 0;
        hr = VT(sc1)->QueryInterface(sc1, &IID_IDXGISwapChain3, (void **)&swap);
        VT(sc1)->Release(sc1);
        if (!d3d_ok(hr, "IDXGISwapChain3")) return 0;
        for (UINT i = 0; i < NUM_RT; i++) {
            if (!d3d_ok(VT(swap)->GetBuffer(swap, i, &IID_ID3D12Resource, (void **)&rt[i]), "GetBuffer")) return 0;
            D3D12_CPU_DESCRIPTOR_HANDLE h = { rtv0.ptr + (SIZE_T)i * rtv_inc };
            VT(dev)->CreateRenderTargetView(dev, rt[i], NULL, h);
        }
    } else {
        cw = offscreen_w > 0 ? offscreen_w : 1;
        ch = offscreen_h > 0 ? offscreen_h : 1;
        cap_pixels = calloc((size_t)cw * (size_t)ch * 4u, 1);
        cap_pitch = ALIGN256((UINT)cw * 4u);
        if (!make_texture((UINT)cw, (UINT)ch, fmt, D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET,
                          D3D12_RESOURCE_STATE_RENDER_TARGET, &cap_tex)) return 0;
        D3D12_CPU_DESCRIPTOR_HANDLE h = { rtv0.ptr + (SIZE_T)NUM_RT * rtv_inc };
        VT(dev)->CreateRenderTargetView(dev, cap_tex, NULL, h);
        if (!make_buffer((UINT64)cap_pitch * (UINT64)ch, D3D12_HEAP_TYPE_READBACK, D3D12_RESOURCE_FLAG_NONE,
                         D3D12_RESOURCE_STATE_COPY_DEST, &cap_readback)) return 0;
    }

    /* Atlas texture + SRV. */
    if (!make_texture(ATLAS_DIM, ATLAS_DIM, DXGI_FORMAT_R8_UNORM, D3D12_RESOURCE_FLAG_NONE,
                      D3D12_RESOURCE_STATE_COPY_DEST, &atlas)) return 0;
    D3D12_DESCRIPTOR_HEAP_DESC shd;
    memset(&shd, 0, sizeof(shd));
    shd.Type = D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV;
    shd.NumDescriptors = 1;
    shd.Flags = D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE;
    if (!d3d_ok(VT(dev)->CreateDescriptorHeap(dev, &shd, &IID_ID3D12DescriptorHeap, (void **)&srv_heap), "CreateDescriptorHeap(SRV)")) return 0;
    D3D12_SHADER_RESOURCE_VIEW_DESC srvd;
    memset(&srvd, 0, sizeof(srvd));
    srvd.Format = DXGI_FORMAT_R8_UNORM;
    srvd.ViewDimension = D3D12_SRV_DIMENSION_TEXTURE2D;
    srvd.Shader4ComponentMapping = D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING;
    srvd.Texture2D.MipLevels = 1;
    D3D12_CPU_DESCRIPTOR_HANDLE srv_cpu;
    VT(srv_heap)->GetCPUDescriptorHandleForHeapStart(srv_heap, &srv_cpu);
    VT(dev)->CreateShaderResourceView(dev, atlas, &srvd, srv_cpu);

    if (!make_root_sig()) return 0;
    if (!make_pso(fmt)) return 0;

    vb_cap = 65536u;
    if (!make_buffer((UINT64)vb_cap * sizeof(CrVertex), D3D12_HEAP_TYPE_UPLOAD, D3D12_RESOURCE_FLAG_NONE,
                     D3D12_RESOURCE_STATE_GENERIC_READ, &vb)) return 0;
    D3D12_RANGE rng = { 0, 0 };
    if (!d3d_ok(VT(vb)->Map(vb, 0, &rng, (void **)&vb_map), "Map(vb)")) return 0;
    return 1;
}

int cr_gpu_is_capture(void) { return capture; }
const char *cr_gpu_name(void) { return "D3D12"; }
const char *cr_gpu_note(void) { return note; }

void cr_gpu_drawable_size(void *sdl_window, int *w, int *h) {
    SDL_GetWindowSize((SDL_Window *)sdl_window, w, h);
}

int cr_gpu_upload_atlas(const uint8_t *r8, int w, int h) {
    if (!dev || !atlas || !r8 || w != ATLAS_DIM || h != ATLAS_DIM) return 0;
    d3d_wait();
    ID3D12Resource *staging = NULL;
    if (!make_buffer((UINT64)w * (UINT64)h, D3D12_HEAP_TYPE_UPLOAD, D3D12_RESOURCE_FLAG_NONE,
                     D3D12_RESOURCE_STATE_GENERIC_READ, &staging)) return 0;
    uint8_t *map = NULL;
    D3D12_RANGE rng = { 0, 0 };
    if (!d3d_ok(VT(staging)->Map(staging, 0, &rng, (void **)&map), "Map(staging)")) return 0;
    memcpy(map, r8, (size_t)w * (size_t)h);
    VT(staging)->Unmap(staging, 0, NULL);
    VT(alloc)->Reset(alloc);
    VT(cmd)->Reset(cmd, alloc, NULL);
    D3D12_TEXTURE_COPY_LOCATION dst, src;
    memset(&dst, 0, sizeof(dst));
    dst.pResource = atlas;
    dst.Type = D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX;
    dst.SubresourceIndex = 0;
    memset(&src, 0, sizeof(src));
    src.pResource = staging;
    src.Type = D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT;
    src.PlacedFootprint.Offset = 0;
    src.PlacedFootprint.Footprint.Format = DXGI_FORMAT_R8_UNORM;
    src.PlacedFootprint.Footprint.Width = ATLAS_DIM;
    src.PlacedFootprint.Footprint.Height = ATLAS_DIM;
    src.PlacedFootprint.Footprint.Depth = 1;
    src.PlacedFootprint.Footprint.RowPitch = ATLAS_DIM;
    VT(cmd)->CopyTextureRegion(cmd, &dst, 0, 0, 0, &src, NULL);
    barrier(atlas, D3D12_RESOURCE_STATE_COPY_DEST, D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE);
    VT(cmd)->Close(cmd);
    ID3D12CommandList *lists[1] = { (ID3D12CommandList *)cmd };
    VT(queue)->ExecuteCommandLists(queue, 1, lists);
    d3d_signal_wait();
    VT(staging)->Release(staging);
    return 1;
}

static int grow_vb(UINT need) {
    if (need <= vb_cap) return 1;
    d3d_wait();
    UINT cap = vb_cap;
    while (cap < need) cap *= 2u;
    VT(vb)->Unmap(vb, 0, NULL);
    VT(vb)->Release(vb);
    vb = NULL;
    if (!make_buffer((UINT64)cap * sizeof(CrVertex), D3D12_HEAP_TYPE_UPLOAD, D3D12_RESOURCE_FLAG_NONE,
                     D3D12_RESOURCE_STATE_GENERIC_READ, &vb)) return 0;
    D3D12_RANGE rng = { 0, 0 };
    if (!d3d_ok(VT(vb)->Map(vb, 0, &rng, (void **)&vb_map), "Map(vb grow)")) return 0;
    vb_cap = cap;
    return 1;
}

int cr_gpu_present(const CrVertex *verts, uint32_t count, int w, int h, uint32_t clear_rgb, uint8_t *out_rgba) {
    if (!dev || !pso) return 0;
    if (!capture && (w <= 0 || h <= 0)) return 0;
    if (!grow_vb(count ? count : 1u)) return 0;
    d3d_wait();
    if (count) memcpy(vb_map, verts, (size_t)count * sizeof(CrVertex));

    VT(alloc)->Reset(alloc);
    VT(cmd)->Reset(cmd, alloc, NULL);

    D3D12_CPU_DESCRIPTOR_HANDLE rtv0;
    VT(rtv_heap)->GetCPUDescriptorHandleForHeapStart(rtv_heap, &rtv0);
    ID3D12Resource *target = NULL;
    D3D12_CPU_DESCRIPTOR_HANDLE rtv;
    int is_win = !capture;
    if (is_win) {
        UINT idx = VT(swap)->GetCurrentBackBufferIndex(swap);
        target = rt[idx];
        rtv.ptr = rtv0.ptr + (SIZE_T)idx * rtv_inc;
        barrier(target, D3D12_RESOURCE_STATE_PRESENT, D3D12_RESOURCE_STATE_RENDER_TARGET);
    } else {
        target = cap_tex;
        rtv.ptr = rtv0.ptr + (SIZE_T)NUM_RT * rtv_inc;
        if (cap_state_copy) {
            barrier(cap_tex, D3D12_RESOURCE_STATE_COPY_SOURCE, D3D12_RESOURCE_STATE_RENDER_TARGET);
            cap_state_copy = 0;
        }
        w = cw; h = ch;
    }

    VT(cmd)->SetGraphicsRootSignature(cmd, root_sig);
    VT(cmd)->SetPipelineState(cmd, pso);
    ID3D12DescriptorHeap *heaps[1] = { srv_heap };
    VT(cmd)->SetDescriptorHeaps(cmd, 1, heaps);
    D3D12_VIEWPORT vp;
    vp.TopLeftX = 0.0f; vp.TopLeftY = 0.0f; vp.Width = (FLOAT)w; vp.Height = (FLOAT)h; vp.MinDepth = 0.0f; vp.MaxDepth = 1.0f;
    D3D12_RECT sc = { 0, 0, w, h };
    VT(cmd)->RSSetViewports(cmd, 1, &vp);
    VT(cmd)->RSSetScissorRects(cmd, 1, &sc);
    VT(cmd)->OMSetRenderTargets(cmd, 1, &rtv, FALSE, NULL);
    float clear[4] = {
        (float)((clear_rgb >> 16) & 0xFFu) / 255.0f,
        (float)((clear_rgb >> 8) & 0xFFu) / 255.0f,
        (float)(clear_rgb & 0xFFu) / 255.0f,
        1.0f
    };
    VT(cmd)->ClearRenderTargetView(cmd, rtv, clear, 0, NULL);
    VT(cmd)->IASetPrimitiveTopology(cmd, D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
    float view2[2] = { (float)w, (float)h };
    VT(cmd)->SetGraphicsRoot32BitConstants(cmd, 0, 2, view2, 0);
    VT(cmd)->SetGraphicsRootShaderResourceView(cmd, 1, VT(atlas)->GetGPUVirtualAddress(atlas));
    D3D12_VERTEX_BUFFER_VIEW vbv;
    vbv.BufferLocation = VT(vb)->GetGPUVirtualAddress(vb);
    vbv.SizeInBytes = count * (UINT)sizeof(CrVertex);
    vbv.StrideInBytes = (UINT)sizeof(CrVertex);
    VT(cmd)->IASetVertexBuffers(cmd, 0, 1, &vbv);
    if (count) VT(cmd)->DrawInstanced(cmd, count, 1, 0, 0);

    if (is_win) {
        barrier(target, D3D12_RESOURCE_STATE_RENDER_TARGET, D3D12_RESOURCE_STATE_PRESENT);
        VT(cmd)->Close(cmd);
        ID3D12CommandList *lists[1] = { (ID3D12CommandList *)cmd };
        VT(queue)->ExecuteCommandLists(queue, 1, lists);
        HRESULT hr = VT(swap)->Present(swap, 1, 0);
        if (FAILED(hr)) { d3d_signal_wait(); return 0; }
        d3d_signal_wait();
        return 1;
    }

    /* Capture: copy the offscreen texture into the readback buffer. */
    barrier(cap_tex, D3D12_RESOURCE_STATE_RENDER_TARGET, D3D12_RESOURCE_STATE_COPY_SOURCE);
    cap_state_copy = 1;
    D3D12_TEXTURE_COPY_LOCATION dst, src;
    memset(&dst, 0, sizeof(dst));
    dst.pResource = cap_readback;
    dst.Type = D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT;
    dst.PlacedFootprint.Offset = 0;
    dst.PlacedFootprint.Footprint.Format = DXGI_FORMAT_R8G8B8A8_UNORM;
    dst.PlacedFootprint.Footprint.Width = (UINT)cw;
    dst.PlacedFootprint.Footprint.Height = (UINT)ch;
    dst.PlacedFootprint.Footprint.Depth = 1;
    dst.PlacedFootprint.Footprint.RowPitch = cap_pitch;
    memset(&src, 0, sizeof(src));
    src.pResource = cap_tex;
    src.Type = D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX;
    src.SubresourceIndex = 0;
    VT(cmd)->CopyTextureRegion(cmd, &dst, 0, 0, 0, &src, NULL);
    VT(cmd)->Close(cmd);
    ID3D12CommandList *lists[1] = { (ID3D12CommandList *)cmd };
    VT(queue)->ExecuteCommandLists(queue, 1, lists);
    d3d_signal_wait();
    if (out_rgba && cap_pixels) {
        uint8_t *map = NULL;
        D3D12_RANGE rng = { 0, (SIZE_T)cap_pitch * (SIZE_T)ch };
        if (SUCCEEDED(VT(cap_readback)->Map(cap_readback, 0, &rng, (void **)&map))) {
            for (int y = 0; y < ch; y++) {
                memcpy(out_rgba + (size_t)y * (size_t)cw * 4u, map + (size_t)y * cap_pitch, (size_t)cw * 4u);
            }
            D3D12_RANGE wrange = { 0, 0 };
            VT(cap_readback)->Unmap(cap_readback, 0, &wrange);
        }
    }
    return 1;
}

void cr_gpu_shutdown(void) {
    d3d_wait();
    free(cap_pixels); cap_pixels = NULL;
    if (vb && vb_map) { VT(vb)->Unmap(vb, 0, NULL); vb_map = NULL; }
    if (vb) { VT(vb)->Release(vb); vb = NULL; }
    if (cap_readback) { VT(cap_readback)->Release(cap_readback); cap_readback = NULL; }
    if (cap_tex) { VT(cap_tex)->Release(cap_tex); cap_tex = NULL; }
    if (atlas) { VT(atlas)->Release(atlas); atlas = NULL; }
    if (srv_heap) { VT(srv_heap)->Release(srv_heap); srv_heap = NULL; }
    if (pso) { VT(pso)->Release(pso); pso = NULL; }
    if (root_sig) { VT(root_sig)->Release(root_sig); root_sig = NULL; }
    if (cmd) { VT(cmd)->Release(cmd); cmd = NULL; }
    if (alloc) { VT(alloc)->Release(alloc); alloc = NULL; }
    for (int i = 0; i < NUM_RT; i++) if (rt[i]) { VT(rt[i])->Release(rt[i]); rt[i] = NULL; }
    if (rtv_heap) { VT(rtv_heap)->Release(rtv_heap); rtv_heap = NULL; }
    if (fence) { VT(fence)->Release(fence); fence = NULL; }
    if (fence_ev) { CloseHandle(fence_ev); fence_ev = NULL; }
    if (swap) { VT(swap)->Release(swap); swap = NULL; }
    if (queue) { VT(queue)->Release(queue); queue = NULL; }
    if (dev) { VT(dev)->Release(dev); dev = NULL; }
}
