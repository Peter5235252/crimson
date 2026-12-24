<p align="center">
  <img src="assets/crimson-logo.png" width="180" alt="Crimson logo: a pixelated, straight-line blood-red C on a dark pixel grid">
</p>

<h1 align="center">Crimson</h1>

<p align="center"><strong>A GPU-accelerated, zero-GC terminal written in <a href="https://github.com/anomalyco/blood">Blood</a> — Anomaly's systems programming language.</strong></p>

<p align="center">
  <a href="https://github.com/Peter5235252/crimson"><img alt="Written in Blood" src="https://img.shields.io/badge/written%20in-Anomaly%27s%20Blood-DC143C?style=for-the-badge"></a>
  <img alt="Renderer" src="https://img.shields.io/badge/renderer-Vulkan%20%C2%B7%20Metal%20%C2%B7%20D3D12-8E0B23?style=for-the-badge">
</p>

Crimson is a terminal whose terminal logic is written in Blood: the CLI, PTY session, event loop,
input encoding/decoding, cell-grid builder, selection, theme and tests. Emulation is Anomaly's
pure-Blood `pkg/vt` VT500/xterm core and the PTY is `pkg/pty`.

Its renderer is a purpose-built native GPU host layer (C on Linux/Windows, Objective-C on macOS)
that talks directly to Vulkan on Linux, Metal on macOS and Direct3D 12 on Windows through SDL2 and
FreeType. There is no WebGPU or `wgpu-native` dependency, no browser/JS runtime, and no generic UI
toolkit in the frame path.

Default theme: **crimson ink on a pure black ground** — crimson text `#F02D4A` on `#000000`, a
classic crimson `#DC143C` cursor, and a red-shifted ANSI palette.

![Crimson showcase rendered by the native Vulkan backend](docs/crimson-showcase.png)

![Crimson running a command through a real PTY](docs/crimson-shell.png)

## How rendering works today

```
SDL2 events ──▶ Blood: cr_handle_key / cr_handle_text / mouse handlers
                 └─ pkg/vt encode_key / encode_mouse / encode_paste ──▶ PTY master (non-blocking)

PTY master ──▶ worker.blood (cr_pty_reader) ──▶ unbounded channel ──▶ SDL wake (cr_wake)
                 └─ Blood: term.feed(chunk) + cr_drain_replies (vt.Event.Reply answered to the PTY)
                      └─ cr_build_cells: 4 u32 words per cell [codepoint, fg, bg, flags]
                           └─ cr_host.c: FreeType glyph atlas + triangle-list vertex builder
                                └─ cr_gpu_vulkan.c / cr_gpu_metal.m / cr_gpu_d3d12.c ──▶ swapchain
```

- **Cell grid in Blood.** `cr_build_cells` walks the `pkg/vt` viewport, resolves colours against
  the Crimson palette (ANSI 16, 256-colour cube, truecolour, reverse, dim, selection tint, cursor)
  and writes four `u32` words per cell.
- **Flat vertex list on the GPU.** The C host merges equal `bg` cells into horizontal runs, draws
  one textured quad per glyph from a 2048×2048 R8 FreeType coverage atlas, and adds solid quads for
  underline/double-underline, strike, overline and bar/underline cursor accents. Each frame is a
  single render pass and a single draw call.
- **Window and input** are SDL2 (`SDL_WINDOW_VULKAN` on Linux; `CAMetalLayer` on macOS; HWND for
  D3D12 on Windows). Clipboard is SDL2 clipboard; title follows OSC 0/2; terminal queries (`DA1`,
  `DSR`, `XTWINOPS`, OSC colour, Kitty keyboard, …) are answered from `pkg/vt`'s `Event.Reply`.
- **Batched PTY worker.** A background thread polls the non-blocking master fd, reads up to
  ~512 KiB per batch into a channel and posts one coalesced SDL wake. Input writes retry on
  `WouldBlock` with a short `poll(POLLOUT)` so large pastes are never truncated.
- **Frame pacing.** User input bypasses the burst ceiling; PTY-driven repaints are coalesced to at
  most one per 6 ms. Idle sleeps in `SDL_WaitEventTimeout` until the next cursor-blink deadline.
- **Measured here** (NVIDIA GTX 1660 SUPER, NVIDIA 620.85 driver, Vulkan, KDE Wayland): window +
  device init ~126 ms, first frame on screen ~130 ms; 100×30 frame build ~60 µs with ~140–170 µs
  for C vertex building + GPU render + present; a fullscreen 190×46 frame is ~175 µs build and
  ~165 µs render + present. Run `CRIMSON_TRACE=1 ./bin/crimson` to see live numbers.

## Status: experimental (honest notes)

This is a new terminal written in a language that is itself new and early:

- **Blood is pre-alpha.** Crimson pins Blood `0.0.19`, the language's first public pre-alpha
  release (December 2026). Blood changes without backward compatibility before 1.0; Blood's own
  repository notes known gaps in its ownership checker and unaudited cryptography/TLS. Expect
  breaking 0.x changes and pin the toolchain.
- **Crimson is a newly written terminal in an already new language.** The Blood code sits on
  `pkg/vt` (emulation), `pkg/pty` (PTY) and the hand-written C/Objective-C GPU host in `native/`,
  not on a decade-hardened emulator or toolkit. Expect rough edges, missing conveniences and bugs;
  please report them.
- **Backend coverage is uneven.** The Linux Vulkan backend is the one built, tested and used here.
  The macOS Metal and Windows D3D12 backends are implemented in-tree but have **not** been run or
  verified on those platforms.
- **What is checked here:** `blood check`, 8 `blood test` cases, `./build.sh`, offscreen
  `--screenshot` renders through Vulkan, and fullscreen toggling on KDE Wayland / NVIDIA Vulkan
  (`CRIMSON_TEST_FULLSCREEN_MS=600 CRIMSON_TRACE=1 ./bin/crimson --cmd 'sleep 8'`).

## Native backends

| Platform | API | File | Status |
|---|---|---|---|
| Linux | **Vulkan** 1.1 (libvulkan, SDL2 `VkSurfaceKHR`, vendored headers) | `native/cr_gpu_vulkan.c` | Built and verified here (NVIDIA GTX 1660 SUPER, driver 620.85) |
| macOS | **Metal** (`CAMetalLayer` via SDL2, MSL compiled at launch) | `native/cr_gpu_metal.m` | Implemented in-tree; not run or verified on macOS |
| Windows | **Direct3D 12** (flip-model swapchain via HWND, HLSL via `D3DCompile`) | `native/cr_gpu_d3d12.c` | Implemented in-tree; not run or verified on Windows |

Shared host code (`native/cr_host.c`) handles SDL2 window/input/clipboard, FreeType rasterization
into the glyph atlas, quad building and PNG capture (zlib on Linux/macOS, a stored-deflate
fallback on Windows). The GPU interfaces are declared in `native/cr_gpu.h`.

The GLSL shaders live in `native/shaders/` and are compiled to SPIR-V embedded in
`native/cr_vulkan_shaders.h` by `tools/gen-vulkan-shaders.sh`. The Metal backend embeds MSL
source; the D3D12 backend embeds HLSL compiled at launch.

## Build

Linux prerequisites (Arch names): `clang`, `sdl2`, `vulkan-icd-loader` + a Vulkan driver,
`freetype2`, `zlib`. Vulkan headers are vendored under `native/third_party/vulkan` (Apache-2.0),
so no Vulkan SDK is needed.

```sh
export PATH="$HOME/.blood/bin:$PATH"
./build.sh                 # blood build crimson.main -o bin/crimson
blood check && blood test && blood lint
```

macOS (not verified here): `brew install sdl2 freetype`; the manifest passes Homebrew include
paths and links `Metal`, `QuartzCore`, `Foundation`. Windows (not verified here): SDL2 + FreeType
headers on the compiler include path, plus `d3d12`, `dxgi`, `d3dcompiler`, `dxguid`.

## Run

```sh
./bin/crimson                          # default shell, 100x30
./bin/crimson --cmd "ls --color"       # run one command
./bin/crimson --dir ~/code             # working directory
./bin/crimson --demo                   # print the Crimson showcase first
./bin/crimson --screenshot out.png     # native GPU offscreen 2x PNG of the showcase
./bin/crimson --screenshot out.png --cmd "sh demo.sh"   # run a command through a PTY and capture
```

### Using it

- Type directly; printable text uses SDL's text input, named/control keys go through `pkg/vt`'s
  encoder (application cursor keys, newline mode and Kitty keyboard flags are honoured).
- Terminal queries (`DA1`, cursor position `DSR`, `XTWINOPS`, OSC colour, Kitty keyboard, ...) are
  answered from `pkg/vt`'s `Event.Reply` stream, so shells like fish and bash finish their startup
  probing instead of waiting on an unanswered query.
- **Ctrl+Shift+C** copies the current selection; **Ctrl+Shift+V** pastes (bracketed paste when the
  application asked for it). Drag with the left mouse button to select; double/triple clicks are
  not specially handled.
- Mouse wheel scrolls the 10,000-line scrollback; **Shift+PageUp/PageDown** scroll by page.
  Typing snaps back to the bottom.
- **F11** toggles fullscreen (the window manager's fullscreen button / shortcut works too).
- The window title follows OSC 0/2 from the shell.
- Apps that enable mouse tracking receive left-button press/release, drag motion and wheel reports
  from `pkg/vt`'s encoder.
- `CRIMSON_TRACE=1` prints GPU backend, cell metrics, batches and per-frame `build_us`/`render_us`.

## Theme

`theme.blood` defines the palette as plain data, testable without a window:

- ground `#000000`, ink `#F02D4A` (5.2:1 on black), cursor `#DC143C` with black cursor text
- selection `#7A1028` at 62% alpha, links `#FF7086`
- 16-colour ANSI table red-shifted around crimson, with muted sage/amber/steel/rose/teal accents so
  coloured output stays distinguishable

## Source layout

| File | Role |
|---|---|
| `main.blood` | CLI, cell-grid builder (`cr_build_cells`), input handling, reply draining, render loop, headless capture |
| `worker.blood` | `cr_pty_reader`: background PTY reader on the master fd → unbounded channel + coalesced SDL wake |
| `theme.blood` | Crimson palette, `0xRRGGBB` packing, colour mixing, xterm-256 resolution |
| `theme_tests.blood` | Theme, colour maths, CLI parsing, title sanitizing and demo-text tests |
| `native/cr_host.c` | SDL2 window/events/clipboard, FreeType glyph atlas, quad builder, PNG writer |
| `native/cr_gpu_vulkan.c` | Linux Vulkan backend (instance, device, swapchain, pipeline, render pass) |
| `native/cr_gpu_metal.m` | macOS Metal backend |
| `native/cr_gpu_d3d12.c` | Windows D3D12 backend |
| `native/shaders/` + `tools/gen-vulkan-shaders.sh` | GLSL sources and SPIR-V header generator |
| `assets/crimson-logo.svg` / `.png` | Pixel-art, straight-line blood-red "C" logo |

## Design notes

- **Fullscreen and resize (Vulkan).** The swapchain is rebuilt *before* acquiring an image whenever
  the drawable extent differs from the current chain: after `vkDeviceWaitIdle`, the new chain is
  created with the old one passed as `oldSwapchain` and kept intact if creation fails. Only after
  the new chain (views + framebuffers) is fully built is the old one destroyed.
  `VK_NOT_READY`/`VK_TIMEOUT` from `vkAcquireNextImageKHR` means "surface mid-transition, skip this
  frame"; the swapchain is never destroyed inside `vkQueuePresentKHR`. A failed present keeps the
  pane dirty so the next paced frame retries. This fixed a device-loss crash and a ~1 s stall when
  toggling fullscreen on Wayland.
- **Logo.** Drawn on a 32×32 pixel grid: an angular, straight-line blood-red "C" (octagonal
  chamfered outline, no curves) with flat bevel pixels on a dark pixel-dithered ground
  (`assets/crimson-logo.svg`, rendered to PNG with `rsvg-convert`).
- **PTY writes.** `pkg/pty`'s master fd is non-blocking; the worker polls it and forwards raw
  chunks. Input writes retry on `WouldBlock` with a short `poll(POLLOUT)`.
- **Selection.** Tracked as absolute `(row, col)` points in Blood; copying builds a `vt.Selection`
  and asks `pkg/vt` for the text. Rendering overlays the selection tint by mixing it into `bg`.
- **Backgrounds.** The renderer clears to the theme ground and only emits background quads for
  cells whose background differs, merging horizontal runs first.
- **Compatibility.** Cursor blink, fullscreen (F11), resize reflow via `pkg/vt`, OSC 133 prompt
  marks (parsed by `pkg/vt`; no jump UI yet), and Kitty keyboard flags sent to the PTY are
  supported. Kitty graphics/image protocols are parsed by `pkg/vt` but not yet rendered natively.
