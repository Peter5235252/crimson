/* Crimson native GPU backend interface: Vulkan (Linux), Metal (macOS), D3D12 (Windows).
 * Vertex layout shared by all three backends; pixel coordinates, top-left origin. */
#ifndef CR_GPU_H
#define CR_GPU_H

#include <stdint.h>
#include <stddef.h>

typedef struct CrVertex {
    float x, y;      /* pixel coordinates */
    float u, v;      /* atlas coordinates in [0,1] */
    uint32_t color;  /* R | G<<8 | B<<16 | A<<24 */
} CrVertex;

/* sdl_window == NULL selects an offscreen capture target of offscreen_w x offscreen_h. */
int cr_gpu_init(void *sdl_window, int offscreen_w, int offscreen_h);
void cr_gpu_shutdown(void);
int cr_gpu_is_capture(void);
int cr_gpu_upload_atlas(const uint8_t *r8, int w, int h);
/* Renders `count` vertices, then presents (window mode) or copies RGBA pixels into out_rgba
 * (capture mode, out_rgba has w*h*4 bytes). Returns 1 on success. */
int cr_gpu_present(const CrVertex *verts, uint32_t count, int w, int h,
                   uint32_t clear_rgb, uint8_t *out_rgba);
const char *cr_gpu_name(void);
const char *cr_gpu_note(void);
void cr_gpu_drawable_size(void *sdl_window, int *w, int *h);

#endif
