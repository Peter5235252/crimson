// Crimson native Metal backend (macOS). No WebGPU, no wgpu: Metal device, command queue and
// render pipeline state driven directly, drawing into SDL2's CAMetalLayer drawable (or an
// offscreen RGBA8Unorm texture for --screenshot). Shaders are compiled from the MSL source below
// at launch (no offline Metal toolchain needed).
#import <Foundation/Foundation.h>
#import <Metal/Metal.h>
#import <QuartzCore/CAMetalLayer.h>
#include <SDL2/SDL.h>
#include <SDL2/SDL_metal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "cr_gpu.h"

static id<MTLDevice> g_dev;
static id<MTLCommandQueue> g_queue;
static id<MTLRenderPipelineState> g_pipe;
static id<MTLSamplerState> g_sampler;
static id<MTLTexture> g_atlas;
static SDL_MetalView g_view;
static CAMetalLayer *g_layer;
static int g_capture;
static int g_cw, g_ch;
static id<MTLTexture> g_cap_tex;
static uint8_t *g_cap_pixels;
static char g_note[160];

static const char *kMSL =
    "#include <metal_stdlib>\n"
    "using namespace metal;\n"
    "struct VIn { float2 pos [[attribute(0)]]; float2 uv [[attribute(1)]]; uchar4 color [[attribute(2)]]; };\n"
    "struct VOut { float4 position [[position]]; float2 uv; float4 color; };\n"
    "vertex VOut cr_vs(VIn in [[stage_in]], constant float2 &view [[buffer(1)]]) {\n"
    "    VOut o;\n"
    "    float2 n = float2(in.pos.x / view.x, in.pos.y / view.y);\n"
    "    o.position = float4(n.x * 2.0 - 1.0, 1.0 - n.y * 2.0, 0.0, 1.0);\n"
    "    o.uv = in.uv;\n"
    "    o.color = float4(in.color) / 255.0;\n"
    "    return o;\n"
    "}\n"
    "fragment float4 cr_fs(VOut in [[stage_in]], texture2d<float> atlas [[texture(0)]], sampler samp [[sampler(0)]]) {\n"
    "    float a = atlas.sample(samp, in.uv).r * in.color.a;\n"
    "    return float4(in.color.rgb * a, a);\n"
    "}\n";

int cr_gpu_init(void *sdl_window, int offscreen_w, int offscreen_h) {
    memset(g_note, 0, sizeof(g_note));
    g_capture = sdl_window == NULL;
    g_dev = MTLCreateSystemDefaultDevice();
    if (!g_dev) { snprintf(g_note, sizeof(g_note), "no Metal device"); return 0; }
    g_queue = [g_dev newCommandQueue];
    if (!g_queue) { snprintf(g_note, sizeof(g_note), "newCommandQueue failed"); return 0; }
    NSError *err = nil;
    NSString *src = [NSString stringWithUTF8String:kMSL];
    id<MTLLibrary> lib = [g_dev newLibraryWithSource:src options:nil error:&err];
    if (!lib) {
        snprintf(g_note, sizeof(g_note), "MSL compile failed: %s", err ? [[err localizedDescription] UTF8String] : "?");
        return 0;
    }
    MTLVertexDescriptor *vd = [MTLVertexDescriptor vertexDescriptor];
    vd.attributes[0].format = MTLVertexFormatFloat2; vd.attributes[0].offset = 0; vd.attributes[0].bufferIndex = 0;
    vd.attributes[1].format = MTLVertexFormatFloat2; vd.attributes[1].offset = 8; vd.attributes[1].bufferIndex = 0;
    vd.attributes[2].format = MTLVertexFormatUChar4Normalized; vd.attributes[2].offset = 16; vd.attributes[2].bufferIndex = 0;
    vd.layouts[0].stride = sizeof(CrVertex); vd.layouts[0].stepFunction = MTLVertexStepFunctionPerVertex;
    MTLRenderPipelineDescriptor *pd = [MTLRenderPipelineDescriptor new];
    pd.vertexFunction = [lib newFunctionWithName:@"cr_vs"];
    pd.fragmentFunction = [lib newFunctionWithName:@"cr_fs"];
    pd.vertexDescriptor = vd;
    pd.colorAttachments[0].pixelFormat = g_capture ? MTLPixelFormatRGBA8Unorm : MTLPixelFormatBGRA8Unorm;
    pd.colorAttachments[0].blendingEnabled = YES;
    pd.colorAttachments[0].sourceRGBBlendFactor = MTLBlendFactorOne;
    pd.colorAttachments[0].destinationRGBBlendFactor = MTLBlendFactorOneMinusSourceAlpha;
    pd.colorAttachments[0].sourceAlphaBlendFactor = MTLBlendFactorOne;
    pd.colorAttachments[0].destinationAlphaBlendFactor = MTLBlendFactorOneMinusSourceAlpha;
    g_pipe = [g_dev newRenderPipelineStateWithDescriptor:pd error:&err];
    if (!g_pipe) {
        snprintf(g_note, sizeof(g_note), "pipeline failed: %s", err ? [[err localizedDescription] UTF8String] : "?");
        return 0;
    }
    MTLSamplerDescriptor *sd = [MTLSamplerDescriptor new];
    sd.minFilter = MTLSamplerMinMagFilterNearest;
    sd.magFilter = MTLSamplerMinMagFilterNearest;
    sd.sAddressMode = MTLSamplerAddressModeClampToEdge;
    sd.tAddressMode = MTLSamplerAddressModeClampToEdge;
    g_sampler = [g_dev newSamplerStateWithDescriptor:sd];
    MTLTextureDescriptor *td = [MTLTextureDescriptor texture2DDescriptorWithPixelFormat:MTLPixelFormatR8Unorm width:2048 height:2048 mipmapped:NO];
    td.usage = MTLTextureUsageShaderRead;
    td.storageMode = MTLStorageModeManaged;
    g_atlas = [g_dev newTextureWithDescriptor:td];
    if (!g_atlas) { snprintf(g_note, sizeof(g_note), "atlas texture failed"); return 0; }
    if (!g_capture) {
        SDL_Window *w = (SDL_Window *)sdl_window;
        g_view = SDL_Metal_CreateView(w);
        if (!g_view) { snprintf(g_note, sizeof(g_note), "SDL_Metal_CreateView failed"); return 0; }
        g_layer = (__bridge CAMetalLayer *)SDL_Metal_GetLayer(g_view);
        g_layer.device = g_dev;
        g_layer.pixelFormat = MTLPixelFormatBGRA8Unorm;
        g_layer.framebufferOnly = YES;
        g_layer.magnificationFilter = kCAFilterNearest;
        g_layer.contentsGravity = kCAGravityTopLeft;
        int dw = 0, dh = 0;
        SDL_Metal_GetDrawableSize(w, &dw, &dh);
        if (dw > 0 && dh > 0) g_layer.drawableSize = CGSizeMake(dw, dh);
    } else {
        g_cw = offscreen_w > 0 ? offscreen_w : 1;
        g_ch = offscreen_h > 0 ? offscreen_h : 1;
        g_cap_pixels = calloc((size_t)g_cw * (size_t)g_ch * 4u, 1);
        if (!g_cap_pixels) return 0;
        MTLTextureDescriptor *cd = [MTLTextureDescriptor texture2DDescriptorWithPixelFormat:MTLPixelFormatRGBA8Unorm width:(NSUInteger)g_cw height:(NSUInteger)g_ch mipmapped:NO];
        cd.usage = MTLTextureUsageRenderTarget | MTLTextureUsageShaderRead;
        cd.storageMode = MTLStorageModeShared;
        g_cap_tex = [g_dev newTextureWithDescriptor:cd];
        if (!g_cap_tex) { snprintf(g_note, sizeof(g_note), "capture texture failed"); return 0; }
    }
    return 1;
}

int cr_gpu_is_capture(void) { return g_capture; }
const char *cr_gpu_name(void) { return "Metal"; }
const char *cr_gpu_note(void) { return g_note; }

void cr_gpu_drawable_size(void *sdl_window, int *w, int *h) {
    SDL_Metal_GetDrawableSize((SDL_Window *)sdl_window, w, h);
}

int cr_gpu_upload_atlas(const uint8_t *r8, int w, int h) {
    if (!g_atlas || !r8) return 0;
    [g_atlas replaceRegion:MTLRegionMake2D(0, 0, (NSUInteger)w, (NSUInteger)h)
               mipmapLevel:0 withBytes:r8 bytesPerRow:(NSUInteger)w];
    return 1;
}

int cr_gpu_present(const CrVertex *verts, uint32_t count, int w, int h, uint32_t clear_rgb, uint8_t *out_rgba) {
    if (!g_dev || !g_pipe) return 0;
    if (!g_capture && (w <= 0 || h <= 0)) return 0;
    id<MTLTexture> target = nil;
    id<CAMetalDrawable> drawable = nil;
    if (g_capture) {
        target = g_cap_tex;
        w = g_cw; h = g_ch;
    } else {
        g_layer.drawableSize = CGSizeMake(w, h);
        drawable = [g_layer nextDrawable];
        if (!drawable) return 0;
        target = drawable.texture;
    }
    MTLRenderPassDescriptor *rpd = [MTLRenderPassDescriptor renderPassDescriptor];
    rpd.colorAttachments[0].texture = target;
    rpd.colorAttachments[0].loadAction = MTLLoadActionClear;
    rpd.colorAttachments[0].storeAction = MTLStoreActionStore;
    rpd.colorAttachments[0].clearColor = MTLClearColorMake(
        (double)((clear_rgb >> 16) & 0xFFu) / 255.0,
        (double)((clear_rgb >> 8) & 0xFFu) / 255.0,
        (double)(clear_rgb & 0xFFu) / 255.0, 1.0);
    id<MTLCommandBuffer> cb = [g_queue commandBuffer];
    id<MTLRenderCommandEncoder> enc = [cb renderCommandEncoderWithDescriptor:rpd];
    if (count > 0u) {
        id<MTLBuffer> vb = [g_dev newBufferWithBytes:verts length:(NSUInteger)count * sizeof(CrVertex) options:MTLResourceStorageModeShared];
        float view[2] = { (float)w, (float)h };
        [enc setRenderPipelineState:g_pipe];
        [enc setVertexBuffer:vb offset:0 atIndex:0];
        [enc setVertexBytes:view length:sizeof(view) atIndex:1];
        [enc setFragmentTexture:g_atlas atIndex:0];
        [enc setFragmentSamplerState:g_sampler atIndex:0];
        [enc drawPrimitives:MTLPrimitiveTypeTriangle vertexStart:0 vertexCount:(NSUInteger)count];
    }
    [enc endEncoding];
    if (g_capture) {
        id<MTLBuffer> rb = [g_dev newBufferWithLength:(NSUInteger)w * (NSUInteger)h * 4u options:MTLResourceStorageModeShared];
        id<MTLBlitCommandEncoder> bl = [cb blitCommandEncoder];
        [bl copyFromTexture:g_cap_tex sourceSlice:0 sourceLevel:0 sourceOrigin:MTLOriginMake(0, 0, 0)
                  sourceSize:MTLSizeMake((NSUInteger)w, (NSUInteger)h, 1)
                    toBuffer:rb destinationOffset:0 destinationBytesPerRow:(NSUInteger)w * 4u
       destinationBytesPerImage:(NSUInteger)w * (NSUInteger)h * 4u];
        [bl endEncoding];
        [cb commit];
        [cb waitUntilCompleted];
        if (out_rgba) memcpy(out_rgba, [rb contents], (size_t)w * (size_t)h * 4u);
        return 1;
    }
    [cb presentDrawable:drawable];
    [cb commit];
    return 1;
}

void cr_gpu_shutdown(void) {
    if (!g_dev) return;
    g_pipe = nil; g_sampler = nil; g_atlas = nil; g_cap_tex = nil;
    if (g_queue) { [g_queue finish]; g_queue = nil; }
    if (g_view) { SDL_Metal_DestroyView(g_view); g_view = NULL; }
    g_layer = nil;
    free(g_cap_pixels); g_cap_pixels = NULL;
    g_dev = nil;
}
