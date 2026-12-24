#ifndef CR_HOST_ABI_H
#define CR_HOST_ABI_H
#include <stdint.h>
uint64_t cr_init(uint32_t px, uint32_t *metrics, uint64_t metrics_len);
uint64_t cr_open(const uint8_t *title, uint64_t title_len, uint32_t w, uint32_t h, uint64_t hidden);
uint64_t cr_open_capture(uint32_t w, uint32_t h);
uint64_t cr_render(const uint32_t *cells, uint64_t cells_len, uint64_t cols, uint64_t rows, uint32_t cw, uint32_t ch, uint32_t pad_x, uint32_t pad_y, uint32_t bg_rgb, uint32_t cursor_rgb);
uint64_t cr_save_png(const uint8_t *path, uint64_t path_len);
uint64_t cr_wait_events(uint32_t *out, uint64_t out_len, uint32_t timeout_ms);
uint64_t cr_wake(void);
void cr_set_title(const uint8_t *title, uint64_t len);
void cr_set_fullscreen(uint64_t on);
uint64_t cr_clipboard_get(uint8_t *out, uint64_t cap);
void cr_clipboard_set(const uint8_t *text, uint64_t len);
uint64_t cr_gpu_info(uint8_t *out, uint64_t cap);
void cr_close(void);
#endif
