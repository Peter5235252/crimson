/* Crimson native host: SDL2 window + input, FreeType glyph atlas, CPU quad building, PNG capture.
 * The GPU work is delegated to the platform-native backend in cr_gpu_*.c (Vulkan / Metal / D3D12). */
#define SDL_MAIN_HANDLED
#include <SDL2/SDL.h>

#include <ft2build.h>
#include FT_FREETYPE_H
#include FT_GLYPH_H

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "cr_gpu.h"

#ifndef CR_NO_ZLIB
#include <zlib.h>
#endif

#define CR_ATLAS_W 2048
#define CR_ATLAS_H 2048
#define CR_CACHE_CAP 32768u

/* Cell flags shared with Blood. */
#define CR_F_BOLD 1u
#define CR_F_ITALIC 2u
#define CR_F_UNDERLINE 4u
#define CR_F_STRIKE 8u
#define CR_F_OVERLINE 16u
#define CR_F_HIDE 32u
#define CR_F_WIDE 64u
#define CR_F_CURSOR_BAR 128u
#define CR_F_CURSOR_UNDERLINE 256u
#define CR_F_UNDERLINE2 512u

/* Event kinds (10 u32 words each). */
enum {
    CR_EV_QUIT = 1, CR_EV_RESIZE = 2, CR_EV_KEYDOWN = 3, CR_EV_KEYUP = 4, CR_EV_TEXT = 5,
    CR_EV_MOUSEMOVE = 6, CR_EV_MOUSEDOWN = 7, CR_EV_MOUSEUP = 8, CR_EV_WHEEL = 9, CR_EV_FOCUS = 10
};

typedef struct CrGlyph {
    uint32_t key;
    int16_t ax, ay;
    int16_t left, top, adv;
    uint16_t w, h;
} CrGlyph;

static FT_Library ft;
static FT_Face faces[4];
static int face_ok[4];
static int cell_w = 10, cell_h = 22, baseline = 17;
static uint32_t font_px = 17;

static uint8_t atlas[CR_ATLAS_W * CR_ATLAS_H];
static int atlas_dirty = 1;
static int atlas_x = 2, atlas_y = 0, atlas_shelf = 2;
static CrGlyph cache[CR_CACHE_CAP];
static uint32_t cache_used = 0;

static SDL_Window *win;
static int capture_mode = 0;
static int cap_w = 0, cap_h = 0;
static uint8_t *cap_pixels = NULL;
static int want_quit = 0;

static CrVertex *verts = NULL;
static uint32_t vcount = 0, vcap = 0;

/* ------------------------------------------------------------------ glyphs */

static const float WHITE_U = 0.5f / (float)CR_ATLAS_W;
static const float WHITE_V = 0.5f / (float)CR_ATLAS_H;

static void atlas_reset(void) {
    memset(atlas, 0, sizeof(atlas));
    atlas[0] = 255; atlas[1] = 255; atlas[CR_ATLAS_W] = 255; atlas[CR_ATLAS_W + 1] = 255;
    atlas_x = 2; atlas_y = 0; atlas_shelf = 2;
    memset(cache, 0, sizeof(cache));
    cache_used = 0;
    atlas_dirty = 1;
}

static CrGlyph *cache_slot(uint32_t key) {
    uint32_t mask = CR_CACHE_CAP - 1u;
    uint32_t i = (key * 2654435761u) & mask;
    for (uint32_t probe = 0; probe < CR_CACHE_CAP; probe++) {
        CrGlyph *g = &cache[i];
        if (g->key == key) return g;
        if (g->key == 0) return g;
        i = (i + 1u) & mask;
    }
    return NULL;
}

static void cache_put(CrGlyph *slot, CrGlyph val) {
    if (slot->key == 0 && val.key != 0) cache_used++;
    *slot = val;
}

/* Rasterize one glyph (style idx: 0 regular, 1 bold, 2 italic, 3 bold-italic). */
static CrGlyph *glyph_get(uint32_t cp, uint32_t style) {
    uint32_t key = (style << 24) | (cp & 0xFFFFFFu);
    if (key == 0) key = 1;
    for (int attempt = 0; attempt < 2; attempt++) {
        CrGlyph *slot = cache_slot(key);
        if (!slot) { atlas_reset(); slot = cache_slot(key); }
        if (!slot) return NULL;
        if (slot->key == key) return slot;
        CrGlyph gl;
        memset(&gl, 0, sizeof(gl));
        gl.key = key;
        FT_Face face = face_ok[style] ? faces[style] : faces[0];
        if (face && FT_Load_Char(face, (FT_ULong)cp, FT_LOAD_RENDER | FT_LOAD_TARGET_NORMAL) == 0) {
            FT_GlyphSlot gs = face->glyph;
            gl.adv = (int16_t)(gs->advance.x >> 6);
            gl.left = (int16_t)gs->bitmap_left;
            gl.top = (int16_t)gs->bitmap_top;
            if (gs->bitmap.pixel_mode == FT_PIXEL_MODE_GRAY && gs->bitmap.width > 0 && gs->bitmap.rows > 0) {
                uint32_t w = gs->bitmap.width > 255 ? 255u : gs->bitmap.width;
                uint32_t h = gs->bitmap.rows > 255 ? 255u : gs->bitmap.rows;
                if (atlas_x + (int)w + 2 > CR_ATLAS_W) {
                    atlas_x = 1;
                    atlas_y += atlas_shelf + 1;
                    atlas_shelf = 1;
                }
                if (atlas_y + (int)h + 2 > CR_ATLAS_H) {
                    atlas_reset();
                    continue;
                }
                for (uint32_t r = 0; r < h; r++) {
                    memcpy(atlas + (size_t)(atlas_y + (int)r) * CR_ATLAS_W + atlas_x,
                           gs->bitmap.buffer + (size_t)r * gs->bitmap.pitch, w);
                }
                gl.ax = (int16_t)atlas_x;
                gl.ay = (int16_t)atlas_y;
                gl.w = (uint16_t)w;
                gl.h = (uint16_t)h;
                atlas_x += (int)w + 1;
                if ((int)h > atlas_shelf) atlas_shelf = (int)h;
                atlas_dirty = 1;
            }
        } else {
            gl.adv = (int16_t)cell_w;
        }
        cache_put(slot, gl);
        return slot;
    }
    return NULL;
}

/* ------------------------------------------------------------------ fonts */

typedef struct { const char *path; int index; } FaceCandidate;

static int try_faces(const FaceCandidate *cands, int n, int style) {
    for (int i = 0; i < n; i++) {
        if (FT_New_Face(ft, cands[i].path, cands[i].index, &faces[style]) == 0) {
            FT_Set_Pixel_Sizes(faces[style], 0, font_px);
            face_ok[style] = 1;
            return 1;
        }
        faces[style] = NULL;
    }
    face_ok[style] = 0;
    return 0;
}

static int load_fonts(uint32_t px) {
    font_px = px;
    if (FT_Init_FreeType(&ft) != 0) return 0;
#if defined(_WIN32)
    static const FaceCandidate reg[] = { {"C:/Windows/Fonts/consola.ttf", 0}, {"C:/Windows/Fonts/lucon.ttf", 0} };
    static const FaceCandidate bold[] = { {"C:/Windows/Fonts/consolab.ttf", 0} };
    static const FaceCandidate italic[] = { {"C:/Windows/Fonts/consolai.ttf", 0} };
    static const FaceCandidate bi[] = { {"C:/Windows/Fonts/consolaz.ttf", 0} };
#elif defined(__APPLE__)
    static const FaceCandidate reg[] = { {"/System/Library/Fonts/Menlo.ttc", 0}, {"/System/Library/Fonts/Monaco.ttf", 0}, {"/System/Library/Fonts/SFNSMono.ttf", 0} };
    static const FaceCandidate bold[] = { {"/System/Library/Fonts/Menlo.ttc", 1}, {"/System/Library/Fonts/SFNSMono.ttf", 0} };
    static const FaceCandidate italic[] = { {"/System/Library/Fonts/Menlo.ttc", 2}, {"/System/Library/Fonts/SFNSMono.ttf", 0} };
    static const FaceCandidate bi[] = { {"/System/Library/Fonts/Menlo.ttc", 3}, {"/System/Library/Fonts/SFNSMono.ttf", 0} };
#else
    static const FaceCandidate reg[] = {
        {"/usr/share/fonts/TTF/DejaVuSansMono.ttf", 0},
        {"/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf", 0},
        {"/usr/share/fonts/dejavu/DejaVuSansMono.ttf", 0},
        {"/usr/share/fonts/noto/NotoSansMono-Regular.ttf", 0},
        {"/usr/share/fonts/truetype/noto/NotoSansMono-Regular.ttf", 0},
    };
    static const FaceCandidate bold[] = {
        {"/usr/share/fonts/TTF/DejaVuSansMono-Bold.ttf", 0},
        {"/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Bold.ttf", 0},
        {"/usr/share/fonts/dejavu/DejaVuSansMono-Bold.ttf", 0},
    };
    static const FaceCandidate italic[] = {
        {"/usr/share/fonts/TTF/DejaVuSansMono-Oblique.ttf", 0},
        {"/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Oblique.ttf", 0},
        {"/usr/share/fonts/dejavu/DejaVuSansMono-Oblique.ttf", 0},
    };
    static const FaceCandidate bi[] = {
        {"/usr/share/fonts/TTF/DejaVuSansMono-BoldOblique.ttf", 0},
        {"/usr/share/fonts/truetype/dejavu/DejaVuSansMono-BoldOblique.ttf", 0},
        {"/usr/share/fonts/dejavu/DejaVuSansMono-BoldOblique.ttf", 0},
    };
#endif
    if (!try_faces(reg, (int)(sizeof(reg) / sizeof(reg[0])), 0)) return 0;
    if (!try_faces(bold, (int)(sizeof(bold) / sizeof(bold[0])), 1)) { faces[1] = faces[0]; face_ok[1] = 2; }
    if (!try_faces(italic, (int)(sizeof(italic) / sizeof(italic[0])), 2)) { faces[2] = faces[0]; face_ok[2] = 2; }
    if (!try_faces(bi, (int)(sizeof(bi) / sizeof(bi[0])), 3)) { faces[3] = faces[0]; face_ok[3] = 2; }

    FT_Face f = faces[0];
    FT_Load_Char(f, 'M', FT_LOAD_DEFAULT);
    int adv = (int)(f->glyph->advance.x >> 6);
    if (adv < 4) adv = (int)(font_px * 3u / 5u);
    cell_w = adv;
    int asc = (int)(f->size->metrics.ascender >> 6);
    int desc = (int)(-f->size->metrics.descender >> 6);
    int gap = (int)(f->size->metrics.height >> 6) - asc - desc;
    if (gap < 0) gap = 0;
    if (gap > 6) gap = 6;
    baseline = asc + 1;
    cell_h = asc + desc + gap + 2;
    return 1;
}

/* ------------------------------------------------------------------ vertices */

static int v_ensure(uint32_t need) {
    if (need <= vcap) return 1;
    uint32_t nc = vcap ? vcap : 4096u;
    while (nc < need) nc *= 2u;
    CrVertex *nv = realloc(verts, (size_t)nc * sizeof(CrVertex));
    if (!nv) return 0;
    verts = nv;
    vcap = nc;
    return 1;
}

static uint32_t col_rgba(uint32_t rgb, uint32_t a) {
    return ((rgb >> 16) & 0xFFu) | (((rgb >> 8) & 0xFFu) << 8) | ((rgb & 0xFFu) << 16) | (a << 24);
}

static inline void emit_v(float x, float y, float u, float v, uint32_t c) {
    verts[vcount].x = x; verts[vcount].y = y; verts[vcount].u = u; verts[vcount].v = v; verts[vcount].color = c;
    vcount++;
}

static void emit_quad(float x0, float y0, float x1, float y1, float u0, float v0, float u1, float v1, uint32_t c) {
    if (!v_ensure(vcount + 6u)) return;
    emit_v(x0, y0, u0, v0, c); emit_v(x1, y0, u1, v0, c); emit_v(x1, y1, u1, v1, c);
    emit_v(x0, y0, u0, v0, c); emit_v(x1, y1, u1, v1, c); emit_v(x0, y1, u0, v1, c);
}

static void emit_rect(float x, float y, float w, float h, uint32_t rgb, uint32_t a) {
    if (w <= 0.0f || h <= 0.0f) return;
    emit_quad(x, y, x + w, y + h, WHITE_U, WHITE_V, WHITE_U, WHITE_V, col_rgba(rgb, a));
}

/* ------------------------------------------------------------------ PNG */

#ifndef CR_NO_ZLIB
static void put_be32(uint8_t *p, uint32_t v) { p[0] = (uint8_t)(v >> 24); p[1] = (uint8_t)(v >> 16); p[2] = (uint8_t)(v >> 8); p[3] = (uint8_t)v; }
static int write_chunk(FILE *f, const char *tag, const uint8_t *data, uint32_t len) {
    uint8_t hdr[8];
    put_be32(hdr, len);
    memcpy(hdr + 4, tag, 4);
    if (fwrite(hdr, 1, 8, f) != 8) return 0;
    if (len && fwrite(data, 1, len, f) != len) return 0;
    uLong crc = crc32(0L, Z_NULL, 0);
    crc = crc32(crc, (const Bytef *)tag, 4);
    if (len) crc = crc32(crc, data, len);
    uint8_t tail[4];
    put_be32(tail, (uint32_t)crc);
    return fwrite(tail, 1, 4, f) == 4;
}

static int write_png_rgba(const char *path, const uint8_t *rgba, int w, int h) {
    size_t row = (size_t)w * 4u + 1u;
    size_t raw_len = row * (size_t)h;
    uint8_t *raw = malloc(raw_len);
    if (!raw) return 0;
    for (int y = 0; y < h; y++) {
        raw[(size_t)y * row] = 0;
        memcpy(raw + (size_t)y * row + 1u, rgba + (size_t)y * (size_t)w * 4u, (size_t)w * 4u);
    }
    uLongf clen = compressBound((uLong)raw_len);
    uint8_t *comp = malloc((size_t)clen);
    if (!comp) { free(raw); return 0; }
    int zr = compress2((Bytef *)comp, &clen, (const Bytef *)raw, (uLong)raw_len, 6);
    free(raw);
    if (zr != Z_OK) { free(comp); return 0; }
    FILE *f = fopen(path, "wb");
    if (!f) { free(comp); return 0; }
    static const uint8_t sig[8] = { 137, 80, 78, 71, 13, 10, 26, 10 };
    int ok = fwrite(sig, 1, 8, f) == 8;
    uint8_t ihdr[13];
    put_be32(ihdr, (uint32_t)w);
    put_be32(ihdr + 4, (uint32_t)h);
    ihdr[8] = 8; ihdr[9] = 6; ihdr[10] = 0; ihdr[11] = 0; ihdr[12] = 0;
    if (ok) ok = write_chunk(f, "IHDR", ihdr, 13);
    if (ok) ok = write_chunk(f, "IDAT", comp, (uint32_t)clen);
    if (ok) ok = write_chunk(f, "IEND", NULL, 0);
    fclose(f);
    free(comp);
    return ok;
}
#else
/* Portable fallback: uncompressed deflate blocks (larger files, no zlib dependency). */
static void put_be32(uint8_t *p, uint32_t v) { p[0] = (uint8_t)(v >> 24); p[1] = (uint8_t)(v >> 16); p[2] = (uint8_t)(v >> 8); p[3] = (uint8_t)v; }
static uint32_t crc_table[256];
static void crc_init(void) {
    for (uint32_t n = 0; n < 256; n++) { uint32_t c = n; for (int k = 0; k < 8; k++) c = (c & 1) ? 0xEDB88320u ^ (c >> 1) : c >> 1; crc_table[n] = c; }
}
static int write_chunk_stored(FILE *f, const char *tag, const uint8_t *data, uint32_t len) {
    uint8_t hdr[8]; put_be32(hdr, len); memcpy(hdr + 4, tag, 4);
    if (fwrite(hdr, 1, 8, f) != 8) return 0;
    if (len && fwrite(data, 1, len, f) != len) return 0;
    uint32_t crc = 0xFFFFFFFFu;
    for (int i = 0; i < 4; i++) crc = crc_table[(crc ^ (uint8_t)tag[i]) & 0xFFu] ^ (crc >> 8);
    for (uint32_t i = 0; i < len; i++) crc = crc_table[(crc ^ data[i]) & 0xFFu] ^ (crc >> 8);
    uint8_t tail[4]; put_be32(tail, crc ^ 0xFFFFFFFFu);
    return fwrite(tail, 1, 4, f) == 4;
}
static int write_png_rgba(const char *path, const uint8_t *rgba, int w, int h) {
    crc_init();
    size_t row = (size_t)w * 4u + 1u;
    size_t raw_len = row * (size_t)h;
    uint8_t *raw = calloc(1, raw_len);
    if (!raw) return 0;
    for (int y = 0; y < h; y++) { raw[(size_t)y * row] = 0; memcpy(raw + (size_t)y * row + 1u, rgba + (size_t)y * (size_t)w * 4u, (size_t)w * 4u); }
    /* zlib stream with stored blocks */
    size_t zcap = raw_len + (raw_len / 65535u + 1u) * 5u + 16u;
    uint8_t *z = malloc(zcap);
    if (!z) { free(raw); return 0; }
    size_t zp = 0;
    z[zp++] = 0x78; z[zp++] = 0x01;
    size_t off = 0;
    while (off < raw_len) {
        size_t n = raw_len - off; if (n > 65535u) n = 65535u;
        int final = (off + n >= raw_len);
        z[zp++] = (uint8_t)(final ? 1 : 0);
        z[zp++] = (uint8_t)(n & 0xFFu); z[zp++] = (uint8_t)((n >> 8) & 0xFFu);
        z[zp++] = (uint8_t)((~n) & 0xFFu); z[zp++] = (uint8_t)(((~n) >> 8) & 0xFFu);
        memcpy(z + zp, raw + off, n); zp += n; off += n;
    }
    uint32_t a = 1, b = 0;
    for (size_t i = 0; i < raw_len; i++) { a = (a + raw[i]) % 65521u; b = (b + a) % 65521u; }
    put_be32(z + zp, (b << 16) | a); zp += 4;
    free(raw);
    FILE *f = fopen(path, "wb");
    if (!f) { free(z); return 0; }
    static const uint8_t sig[8] = { 137, 80, 78, 71, 13, 10, 26, 10 };
    int ok = fwrite(sig, 1, 8, f) == 8;
    uint8_t ihdr[13]; put_be32(ihdr, (uint32_t)w); put_be32(ihdr + 4, (uint32_t)h);
    ihdr[8] = 8; ihdr[9] = 6; ihdr[10] = 0; ihdr[11] = 0; ihdr[12] = 0;
    if (ok) ok = write_chunk_stored(f, "IHDR", ihdr, 13);
    if (ok) ok = write_chunk_stored(f, "IDAT", z, (uint32_t)zp);
    if (ok) ok = write_chunk_stored(f, "IEND", NULL, 0);
    fclose(f);
    free(z);
    return ok;
}
#endif

/* ------------------------------------------------------------------ public ABI */

uint64_t cr_init(uint32_t px, uint32_t *metrics, uint64_t metrics_len) {
    if (metrics_len < 3) return 0;
    if (!load_fonts(px)) return 0;
    atlas_reset();
    if (!face_ok[0]) return 0;
    metrics[0] = (uint32_t)cell_w;
    metrics[1] = (uint32_t)cell_h;
    metrics[2] = (uint32_t)baseline;
    return 1;
}

static void copy_title(char *dst, size_t cap, const uint8_t *src, size_t len);

uint64_t cr_open(const uint8_t *title, uint64_t title_len, uint32_t w, uint32_t h, uint64_t hidden) {
    if (!face_ok[0]) return 0;
    if (SDL_InitSubSystem(SDL_INIT_VIDEO) != 0) {
        fprintf(stderr, "crimson: SDL_Init(VIDEO): %s\n", SDL_GetError());
        return 0;
    }
    char tbuf[256];
    copy_title(tbuf, sizeof(tbuf), title, (size_t)title_len);
    Uint32 flags = SDL_WINDOW_VULKAN | SDL_WINDOW_RESIZABLE | (hidden ? SDL_WINDOW_HIDDEN : SDL_WINDOW_SHOWN);
    win = SDL_CreateWindow(tbuf, SDL_WINDOWPOS_CENTERED, SDL_WINDOWPOS_CENTERED, (int)w, (int)h, flags);
    if (!win) {
        fprintf(stderr, "crimson: SDL_CreateWindow(Vulkan): %s\n", SDL_GetError());
        return 0;
    }
    SDL_StartTextInput();
    capture_mode = 0;
    if (!cr_gpu_init(win, (int)w, (int)h)) {
        fprintf(stderr, "crimson: %s GPU init failed: %s\n", cr_gpu_name(), cr_gpu_note());
        return 0;
    }
    atlas_dirty = 1;
    if (atlas_dirty) { cr_gpu_upload_atlas(atlas, CR_ATLAS_W, CR_ATLAS_H); atlas_dirty = 0; }
    return 1;
}

uint64_t cr_open_capture(uint32_t w, uint32_t h) {
    if (!face_ok[0] || w == 0 || h == 0) return 0;
    capture_mode = 1;
    cap_w = (int)w; cap_h = (int)h;
    cap_pixels = calloc((size_t)w * (size_t)h * 4u, 1);
    if (!cap_pixels) return 0;
    if (!cr_gpu_init(NULL, (int)w, (int)h)) {
        fprintf(stderr, "crimson: %s offscreen GPU init failed: %s\n", cr_gpu_name(), cr_gpu_note());
        return 0;
    }
    atlas_dirty = 1;
    if (atlas_dirty) { cr_gpu_upload_atlas(atlas, CR_ATLAS_W, CR_ATLAS_H); atlas_dirty = 0; }
    return 1;
}

uint64_t cr_render(const uint32_t *cells, uint64_t cells_len, uint64_t cols, uint64_t rows, uint32_t cw, uint32_t ch,
                   uint32_t pad_x, uint32_t pad_y, uint32_t bg_rgb, uint32_t cursor_rgb) {
    (void)cells_len;
    if (!cells || cols == 0 || rows == 0) return 0;
    vcount = 0;
    if (!v_ensure((uint32_t)(cols * rows * 18u + 4096u))) return 0;
    float fcw = (float)cw, fch = (float)ch;
    float fpx = (float)pad_x, fpy = (float)pad_y;

    /* Background runs (merged horizontally when adjacent cells share an explicit bg). */
    for (uint64_t r = 0; r < rows; r++) {
        uint32_t run_rgb = bg_rgb;
        uint64_t run_start = 0;
        float ry = fpy + (float)r * fch;
        for (uint64_t c = 0; c <= cols; c++) {
            uint32_t b = bg_rgb;
            if (c < cols) b = cells[(r * cols + c) * 4u + 2u];
            if (b != run_rgb) {
                if (run_rgb != bg_rgb && c > run_start) {
                    emit_rect(fpx + (float)run_start * fcw, ry, (float)(c - run_start) * fcw, fch, run_rgb, 255u);
                }
                run_rgb = b;
                run_start = c;
            }
        }
    }

    /* Glyphs, decorations and cursor accents. */
    int lw = ch >= 26u ? 2 : 1;
    for (uint64_t r = 0; r < rows; r++) {
        float ry = fpy + (float)r * fch;
        for (uint64_t c = 0; c < cols; c++) {
            const uint32_t *cell = &cells[(r * cols + c) * 4u];
            uint32_t cp = cell[0], fg = cell[1], flags = cell[3];
            float cx = fpx + (float)c * fcw;
            if (cp != 0 && cp != ' ' && !(flags & CR_F_HIDE)) {
                uint32_t style = ((flags & CR_F_BOLD) ? 1u : 0u) | ((flags & CR_F_ITALIC) ? 2u : 0u);
                CrGlyph *g = glyph_get(cp, style);
                if (g && g->w > 0 && g->h > 0) {
                    float gx = cx + (float)g->left;
                    if (flags & CR_F_WIDE) gx += (float)((int)(2u * cw) - (int)g->adv) * 0.5f;
                    float gy = ry + (float)baseline - (float)g->top;
                    float u0 = (float)g->ax / (float)CR_ATLAS_W, v0 = (float)g->ay / (float)CR_ATLAS_H;
                    float u1 = (float)(g->ax + g->w) / (float)CR_ATLAS_W, v1 = (float)(g->ay + g->h) / (float)CR_ATLAS_H;
                    emit_quad(gx, gy, gx + (float)g->w, gy + (float)g->h, u0, v0, u1, v1, col_rgba(fg, 255u));
                }
            }
            float span = (flags & CR_F_WIDE) ? 2.0f * fcw : fcw;
            if (flags & (CR_F_UNDERLINE | CR_F_UNDERLINE2)) {
                float uy = ry + (float)baseline + 2.0f;
                emit_rect(cx, uy, span, (float)lw, fg, 255u);
                if (flags & CR_F_UNDERLINE2) emit_rect(cx, uy + (float)(lw + 1), span, (float)lw, fg, 255u);
            }
            if (flags & CR_F_STRIKE) emit_rect(cx, ry + fch * 0.5f, span, (float)lw, fg, 255u);
            if (flags & CR_F_OVERLINE) emit_rect(cx, ry + 1.0f, span, (float)lw, fg, 255u);
            if (flags & CR_F_CURSOR_BAR) emit_rect(cx, ry, (float)(cw >= 10u ? 2u : 1u), fch, cursor_rgb, 255u);
            if (flags & CR_F_CURSOR_UNDERLINE) emit_rect(cx, ry + fch - 2.0f, fcw, 2.0f, cursor_rgb, 255u);
        }
    }

    if (atlas_dirty) { cr_gpu_upload_atlas(atlas, CR_ATLAS_W, CR_ATLAS_H); atlas_dirty = 0; }
    int w = 0, h = 0;
    if (capture_mode) {
        w = cap_w; h = cap_h;
        if (!cr_gpu_present(verts, vcount, w, h, bg_rgb, cap_pixels)) return 0;
    } else {
        cr_gpu_drawable_size(win, &w, &h);
        if (w <= 0 || h <= 0) return 1;
        if (!cr_gpu_present(verts, vcount, w, h, bg_rgb, NULL)) return 0;
    }
    return 1;
}

uint64_t cr_save_png(const uint8_t *path, uint64_t path_len) {
    if (!capture_mode || !cap_pixels) return 0;
    char pbuf[1024];
    size_t n = path_len < sizeof(pbuf) - 1 ? (size_t)path_len : sizeof(pbuf) - 1;
    memcpy(pbuf, path, n);
    pbuf[n] = 0;
    return (uint64_t)write_png_rgba(pbuf, cap_pixels, cap_w, cap_h);
}

/* ------------------------------------------------------------------ events */

static uint32_t mod_bits(uint16_t m) {
    uint32_t b = 0;
    if (m & KMOD_SHIFT) b |= 1u;
    if (m & KMOD_CTRL) b |= 2u;
    if (m & KMOD_ALT) b |= 4u;
    if (m & KMOD_GUI) b |= 8u;
    return b;
}

/* Compact key codes shared with Blood: 0=Char, 1=Enter, 2=Tab, 3=Backspace, 4=Escape,
 * 5=Insert, 6=Delete, 7=Left, 8=Right, 9=Up, 10=Down, 11=Home, 12=End, 13=PageUp, 14=PageDown,
 * 15..26 = F1..F12. */
static uint32_t key_code(SDL_Keycode k, uint32_t *out_cp) {
    switch (k) {
        case SDLK_RETURN: case SDLK_KP_ENTER: return 1;
        case SDLK_TAB: return 2;
        case SDLK_BACKSPACE: return 3;
        case SDLK_ESCAPE: return 4;
        case SDLK_INSERT: return 5;
        case SDLK_DELETE: return 6;
        case SDLK_LEFT: return 7;
        case SDLK_RIGHT: return 8;
        case SDLK_UP: return 9;
        case SDLK_DOWN: return 10;
        case SDLK_HOME: return 11;
        case SDLK_END: return 12;
        case SDLK_PAGEUP: return 13;
        case SDLK_PAGEDOWN: return 14;
        default: break;
    }
    if (k >= SDLK_F1 && k <= SDLK_F12) return 15u + (uint32_t)(k - SDLK_F1);
    if (k >= 0x20 && k <= 0x10FFFF) { *out_cp = (uint32_t)k; return 0; }
    return 0xFFFFFFFFu;
}

static uint64_t emit_event(uint32_t *dst, uint64_t cap, uint64_t n, uint32_t kind,
                           uint32_t a, uint32_t b, uint32_t c, uint32_t d, const char *text) {
    if (n >= cap) return n;
    uint32_t *e = dst + n * 10u;
    memset(e, 0, 10u * sizeof(uint32_t));
    e[0] = kind; e[1] = a; e[2] = b; e[3] = c; e[4] = d;
    if (text) {
        size_t tl = strlen(text);
        if (tl > 15u) tl = 15u;
        memcpy(&e[5], text, tl);
    }
    return n + 1u;
}

static uint64_t convert_event(const SDL_Event *ev, uint32_t *out, uint64_t cap, uint64_t n) {
    switch (ev->type) {
        case SDL_QUIT:
            return emit_event(out, cap, n, CR_EV_QUIT, 0, 0, 0, 0, NULL);
        case SDL_WINDOWEVENT:
            if (ev->window.event == SDL_WINDOWEVENT_CLOSE) {
                want_quit = 1;
                return emit_event(out, cap, n, CR_EV_QUIT, 0, 0, 0, 0, NULL);
            }
            if (ev->window.event == SDL_WINDOWEVENT_SIZE_CHANGED || ev->window.event == SDL_WINDOWEVENT_RESIZED) {
                int w = 0, h = 0;
                if (win && !capture_mode) cr_gpu_drawable_size(win, &w, &h);
                return emit_event(out, cap, n, CR_EV_RESIZE, (uint32_t)w, (uint32_t)h, 0, 0, NULL);
            }
            if (ev->window.event == SDL_WINDOWEVENT_FOCUS_GAINED) return emit_event(out, cap, n, CR_EV_FOCUS, 1, 0, 0, 0, NULL);
            if (ev->window.event == SDL_WINDOWEVENT_FOCUS_LOST) return emit_event(out, cap, n, CR_EV_FOCUS, 0, 0, 0, 0, NULL);
            return n;
        case SDL_KEYDOWN: {
            uint32_t cp = 0;
            uint32_t kc = key_code(ev->key.keysym.sym, &cp);
            if (kc == 0xFFFFFFFFu) return n;
            return emit_event(out, cap, n, CR_EV_KEYDOWN, kc, cp, mod_bits(ev->key.keysym.mod),
                              (uint32_t)(ev->key.repeat ? 1 : 0), NULL);
        }
        case SDL_KEYUP: {
            uint32_t cp = 0;
            uint32_t kc = key_code(ev->key.keysym.sym, &cp);
            if (kc == 0xFFFFFFFFu) return n;
            return emit_event(out, cap, n, CR_EV_KEYUP, kc, cp, mod_bits(ev->key.keysym.mod), 0, NULL);
        }
        case SDL_TEXTINPUT:
            return emit_event(out, cap, n, CR_EV_TEXT, 0, 0, mod_bits(SDL_GetModState()), 0, ev->text.text);
        case SDL_MOUSEMOTION:
            return emit_event(out, cap, n, CR_EV_MOUSEMOVE, (uint32_t)ev->motion.x, (uint32_t)ev->motion.y,
                              (uint32_t)((ev->motion.state & SDL_BUTTON_LMASK) ? 1u : 0u), 0, NULL);
        case SDL_MOUSEBUTTONDOWN:
            return emit_event(out, cap, n, CR_EV_MOUSEDOWN, (uint32_t)ev->button.x, (uint32_t)ev->button.y,
                              (uint32_t)ev->button.button, (uint32_t)ev->button.clicks, NULL);
        case SDL_MOUSEBUTTONUP:
            return emit_event(out, cap, n, CR_EV_MOUSEUP, (uint32_t)ev->button.x, (uint32_t)ev->button.y,
                              (uint32_t)ev->button.button, 0, NULL);
        case SDL_MOUSEWHEEL:
            return emit_event(out, cap, n, CR_EV_WHEEL, (uint32_t)(int32_t)ev->wheel.x, (uint32_t)(int32_t)ev->wheel.y, 0, 0, NULL);
        default:
            return n;
    }
}

uint64_t cr_wait_events(uint32_t *out, uint64_t out_len, uint32_t timeout_ms) {
    uint64_t cap_events = out_len / 10u;
    if (!out || cap_events == 0) return 0;
    SDL_Event ev;
    uint64_t n = 0;
    if (timeout_ms > 0u) {
        if (!SDL_WaitEventTimeout(&ev, (int)timeout_ms)) return 0;
        n = convert_event(&ev, out, cap_events, n);
    }
    while (n < cap_events && SDL_PollEvent(&ev)) {
        n = convert_event(&ev, out, cap_events, n);
    }
    return n;
}

uint64_t cr_wake(void) {
    SDL_Event ev;
    memset(&ev, 0, sizeof(ev));
    ev.type = SDL_USEREVENT;
    return SDL_PushEvent(&ev) == 1 ? 1u : 0u;
}

static void copy_title(char *dst, size_t cap, const uint8_t *src, size_t len) {
    size_t i = 0;
    for (; i + 1 < cap && i < len && src[i]; i++) dst[i] = (char)src[i];
    dst[i] = 0;
}

void cr_set_title(const uint8_t *title, uint64_t len) {
    if (!win) return;
    char tbuf[512];
    copy_title(tbuf, sizeof(tbuf), title, (size_t)len);
    SDL_SetWindowTitle(win, tbuf);
}

uint64_t cr_clipboard_get(uint8_t *out, uint64_t cap) {
    if (!out || cap == 0) return 0;
    char *txt = SDL_HasClipboardText() ? SDL_GetClipboardText() : NULL;
    if (!txt) { out[0] = 0; return 0; }
    size_t len = strlen(txt);
    if (len >= cap) len = (size_t)cap - 1u;
    memcpy(out, txt, len);
    out[len] = 0;
    SDL_free(txt);
    return (uint64_t)len;
}

void cr_clipboard_set(const uint8_t *text, uint64_t len) {
    char *t = malloc((size_t)len + 1u);
    if (!t) return;
    memcpy(t, text, (size_t)len);
    t[len] = 0;
    SDL_SetClipboardText(t);
    free(t);
}

uint64_t cr_gpu_info(uint8_t *out, uint64_t cap) {
    if (!out || cap == 0) return 0;
    const char *n = cr_gpu_name();
    size_t len = strlen(n);
    if (len >= cap) len = (size_t)cap - 1u;
    memcpy(out, n, len);
    out[len] = 0;
    return (uint64_t)len;
}

void cr_close(void) {
    if (SDL_WasInit(SDL_INIT_VIDEO)) {
        if (win) { SDL_StopTextInput(); }
        cr_gpu_shutdown();
        if (win) SDL_DestroyWindow(win);
        win = NULL;
        SDL_QuitSubSystem(SDL_INIT_VIDEO);
    } else {
        cr_gpu_shutdown();
    }
    free(cap_pixels); cap_pixels = NULL;
    free(verts); verts = NULL; vcount = vcap = 0;
    for (int i = 0; i < 4; i++) {
        if (face_ok[i] == 1 && faces[i]) FT_Done_Face(faces[i]);
        faces[i] = NULL; face_ok[i] = 0;
    }
    if (ft) { FT_Done_FreeType(ft); ft = NULL; }
}
