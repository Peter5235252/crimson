<p align="center">
  <img src="assets/crimson-logo.png" width="180" alt="Crimson logo: a pixelated, straight-line blood-red C on a dark pixel grid">
</p>

<h1 align="center">Crimson</h1>

<p align="center"><strong>A GPU-accelerated, zero-GC terminal written in <a href="https://github.com/anomalyco/blood">Blood</a> — Anomaly's systems programming language.</strong></p>

<p align="center">
  <a href="https://github.com/Peter5235252/crimson"><img alt="Written in Blood" src="https://img.shields.io/badge/written%20in-Anomaly%27s%20Blood-DC143C?style=for-the-badge"></a>
  <img alt="Renderer" src="https://img.shields.io/badge/renderer-Vulkan%20%C2%B7%20Metal%20%C2%B7%20D3D12-8E0B23?style=for-the-badge">
</p>

Every line of Crimson is Blood: the app, the PTY reader thread, the event loop, the theme, and the
tests. Emulation is Anomaly's pure-Blood `pkg/vt` VT500/xterm core and the PTY is `pkg/pty`.
Rendering is **platform-native GPU** — Vulkan on Linux, Metal on macOS, D3D12 on Windows — with a
bespoke terminal renderer written directly against those APIs. There is no WebGPU, no wgpu-native,
no JavaScript runtime, and no generic UI toolkit in the frame path.

Default theme: **crimson ink on a pure black ground** — crimson text `#F02D4A` on `#000000`, a
classic crimson `#DC143C` cursor, and a red-shifted ANSI palette.

![Crimson showcase rendered by the native Vulkan backend](docs/crimson-showcase.png)

![Crimson running a command through a real PTY](docs/crimson-shell.png)

## Why it is fast

- **No WebGPU layer.** The renderer talks Vulkan / Metal / D3D12 directly. On Linux the binary
  links `libvulkan`, SDL2 and FreeType — no `libwgpu_native`, no WGSL translation at runtime.
- **Terminal-specific renderer.** The frame is a flat triangle list: merged background runs, one
  textured quad per glyph from an R8 coverage atlas, and solid quads for underlines, strike,
  overline and cursor accents. One render pass, one draw call per frame.
- **Zero GC.** Blood has no garbage collector, no lifetime annotations, and compile-time ownership.
  Nothing pauses the terminal to collect.
- **Cell → cell words in Blood.** `cr_build_cells` walks the `pkg/vt` grid and writes four `u32`
  words per cell (`codepoint`, `fg`, `bg`, `flags`); the C host only rasterizes glyphs and emits
  vertices. Measured on the development machine (RTX 1660 SUPER, Vulkan): about **52 µs** to build
  a 100×30 frame and **170–220 µs** for vertex upload + GPU render + present in steady state.
- **Batched PTY input.** A worker thread drains up to ~512 KiB per batch from the PTY, posts one
  coalesced wake into SDL's event queue (`SDL_PushEvent`), and the UI thread feeds the emulator
  then coalesces repaints to at most one per 6 ms unless user input is waiting.
- **Event-driven idle.** Typing, wheel and resize wake the loop immediately; idle sleeps on
  `SDL_WaitEventTimeout` until the next cursor-blink deadline. Cursor blink repaints are cheap
  single-draw frames.
- **Faster start.** Window + device init measured at ~126 ms on this machine (the previous
  wgpu-native path took ~195 ms), with the first frame on screen at ~128 ms.

## Status: experimental (honest notes)

This is a new terminal written in a language that is itself new and early:

- **Blood is pre-alpha.** Crimson pins Blood `0.0.19`, the language's first public pre-alpha
  release (December 2026). Blood changes without backward compatibility before 1.0; Blood's own
  repository notes known gaps in its ownership checker and unaudited cryptography/TLS. Expect
  breaking 0.x changes and pin the toolchain.
- **Crimson is a newly written terminal in an already new language.** It is a small, fresh
  codebase on top of `pkg/vt` (emulation), `pkg/pty` (PTY) and a hand-written native GPU host
  (`native/`), not a decade-hardened emulator. Expect rough edges, missing conveniences and bugs;
  please report them.
- **Backend coverage is uneven.** The Linux Vulkan backend is the one built, tested and used here
  (KDE Wayland, NVIDIA). The macOS Metal and Windows D3D12 backends are implemented in-tree but
  have **not** been run or verified on those platforms.
- **What is checked here:** `blood check`, 8 `blood test` cases, `./build.sh`, offscreen
  `--screenshot` renders through Vulkan, and fullscreen toggling on KDE Wayland / NVIDIA Vulkan
  (`CRIMSON_TEST_FULLSCREEN_MS=600 CRIMSON_TRACE=1 ./bin/crimson --cmd 'sleep 8'`).

## Native backends

| Platform | API | File | Status |
|---|---|---|---|
| Linux | **Vulkan** 1.1 (libvulkan, SDL2 `VkSurfaceKHR`, vendored headers) | `native/cr_gpu_vulkan.c` | Built and verified on this machine (NVIDIA GTX 1660 SUPER, driver 620.85) |
| macOS | **Metal** (CAMetalLayer via SDL2, MSL compiled at launch) | `native/cr_gpu_metal.m` | Implemented in-tree; not run on this Linux host |
| Windows | **Direct3D 12** (flip-model swapchain via HWND, HLSL via D3DCompile) | `native/cr_gpu_d3d12.c` | Implemented in-tree; not run on this Linux host |

Shared host code (`native/cr_host.c`) handles SDL2 window/input/clipboard, FreeType rasterization
into a 2048×2048 glyph atlas, quad building, and PNG capture (zlib on Linux/macOS, a stored-deflate
fallback on Windows).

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

macOS (untested here): `brew install sdl2 freetype`; the manifest passes Homebrew include paths
and links `Metal`, `QuartzCore`, `Foundation`. Windows (untested here): SDL2 + FreeType headers on
the compiler include path, plus `d3d12`, `dxgi`, `d3dcompiler`, `dxguid`.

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
- Terminal queries (`DA1`, cursor position `DSR`, `XTWINOPS`, OSC colour, kitty keyboard, ...) are
  answered from `pkg/vt`'s `Event.Reply` stream, so shells like fish and bash finish their startup
  probing immediately instead of waiting on an unanswered query.
- **Ctrl+Shift+C** copies the current selection; **Ctrl+Shift+V** pastes (bracketed paste when the
  application asked for it). Drag with the left mouse button to select, double/triple clicks are
  passed through to apps that request mouse reporting.
- Mouse wheel scrolls the 10,000-line scrollback; **Shift+PageUp/PageDown** scroll by page.
  Typing snaps back to the bottom.
- **F11** toggles fullscreen (the window manager's fullscreen button / shortcut works too).
- The window title follows OSC 0/2 from the shell.
- Apps that enable mouse tracking receive press/release/move/wheel reports from `pkg/vt`'s encoder.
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
| `main.blood` | CLI, theme wiring, cell-grid builder, input handling, native render loop, headless capture |
| `worker.blood` | `cr_pty_reader`: background PTY reader on the master fd → unbounded channel + coalesced SDL wake |
| `theme.blood` | Crimson palette, `0xRRGGBB` packing, colour mixing, xterm-256 resolution |
| `theme_tests.blood` | Theme, colour maths, CLI parsing, title sanitizing and demo-text tests |
| `native/cr_host.c` | SDL2 window/events/clipboard, FreeType glyph atlas, quad builder, PNG writer |
| `native/cr_gpu_vulkan.c` | Linux Vulkan backend (instance, device, swapchain, pipeline, render pass) |
| `native/cr_gpu_metal.m` | macOS Metal backend |
| `native/cr_gpu_d3d12.c` | Windows D3D12 backend |
| `native/shaders/` + `tools/gen-vulkan-shaders.sh` | GLSL sources and SPIR-V header generator |
| `assets/crimson-logo.svg` / `.png` | Stylized blood-red "C" logo |

## Design notes

- Fullscreen and resize: the Vulkan swapchain is rebuilt *before* acquiring an image whenever the
  drawable extent differs from the current chain (after `vkDeviceWaitIdle`, with the old chain
  passed as `oldSwapchain` and kept intact if creation fails). `VK_NOT_READY`/`VK_TIMEOUT` from
  `vkAcquireNextImageKHR` is treated as "surface mid-transition, skip this frame"; the swapchain is
  never destroyed inside `vkQueuePresentKHR`. This fixed a device-loss crash and a ~1 s stall when
  toggling fullscreen on Wayland.

- The logo is drawn on a 32×32 pixel grid: an angular, straight-line blood-red "C" (octagonal
  chamfered outline, no curves) with flat bevel pixels on a dark pixel-dithered ground
  (`assets/crimson-logo.svg`, rendered to PNG with `rsvg-convert`).
- `pkg/pty`'s master fd is non-blocking; the worker polls it and forwards raw chunks. Input writes
  retry on `WouldBlock` with a short `poll(POLLOUT)` so large pastes are never truncated.
- Selection is tracked as absolute `(row, col)` points in Blood; copying builds a `vt.Selection`
  and asks `pkg/vt` for the text. Rendering overlays the selection tint by mixing it into `bg`.
- The renderer clears to the theme ground and only emits background quads for cells whose
  background differs, merging horizontal runs first.
