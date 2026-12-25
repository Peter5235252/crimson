<p align="center">
  <img src="assets/crimson-logo.png" width="180" alt="Crimson logo: a pixelated, straight-line blood-red C on a dark pixel grid">
</p>

<h1 align="center">Crimson</h1>

<p align="center"><strong>The terminal written in Blood.</strong></p>

<p align="center">A GPU-accelerated, zero-GC terminal written entirely in <a href="https://github.com/anomalyco/blood">Blood</a> — Anomaly's systems programming language.</p>

<p align="center">
  <a href="https://github.com/Peter5235252/crimson"><img alt="Written in Blood" src="https://img.shields.io/badge/written%20in-Anomaly%27s%20Blood-DC143C?style=for-the-badge"></a>
  <img alt="Renderer" src="https://img.shields.io/badge/renderer-Vulkan%20%C2%B7%20Metal%20%C2%B7%20D3D12%20%C2%B7%20Blood-8E0B23?style=for-the-badge">
</p>

Crimson is a terminal whose own code is written in Blood: the CLI, PTY session, event loop,
input encoding/decoding, cell-grid builder, selection, theme, tests, and the native host layer
(SDL2 window/events/clipboard, FreeType glyph atlas, vertex builder, PNG writer and the Vulkan,
Metal and Direct3D 12 GPU backends). Emulation is Anomaly's pure-Blood `pkg/vt` VT500/xterm core
and the PTY is `pkg/pty`.

There is **no C or Objective-C source in this repository**. Every Crimson-owned program line is
Blood; the only non-Blood pieces are external libraries linked through FFI (SDL2, FreeType,
libvulkan/libc) and GPU shader programs: two GLSL shaders compiled to SPIR-V data in
`host_shaders.blood`, while the Metal MSL and D3D12 HLSL sources are embedded as Blood strings
and compiled at launch. The external `pkg/pty` dependency keeps its POSIX spawn helper as C on
Linux/macOS (its Windows ConPTY backend is pure Blood); that package is not Crimson-owned code.
No WebGPU or `wgpu-native` dependency, no browser/JS runtime, and no generic UI toolkit in the
frame path.

Default theme: **warm blush ink on a near-black ground** — readable `#F3E5E9` text on `#0E0A0B`
(16.1:1, WCAG AAA), crimson accent `#F43F5E` for prompts/cursor/selection, and contrast-tuned ANSI
colors. Sixteen palettes pair **Dark/Light** modes with eight schemes (**Crimson, Rosewood, Ember,
Ocean, Evergreen, Amethyst, Cobalt, Graphite**) and are selected with the built-in graphical
`crimson-config` alias.

![Crimson showcase rendered by the pure-Blood Vulkan host](docs/crimson-showcase.png)

![Crimson running a command through a real PTY](docs/crimson-shell.png)

![Crimson's graphical theme selector — Appearance page](docs/crimson-config.png)

![Crimson's graphical theme selector — Terminal page](docs/crimson-config-terminal.png)

## Keyboard shortcuts

Crimson keeps the common actions on single chords; the tab strip stays hidden while only one
tab is open, so a single-tab window uses the full terminal height.

| Action | Shortcut |
|---|---|
| New tab (up to 8) | **Ctrl+Shift+T** |
| Close active tab | **Ctrl+Shift+W** |
| Next / previous tab | **Ctrl+Tab** / **Ctrl+Shift+Tab**, or click the top tab strip |
| Search scrollback | **Ctrl+Shift+F**; **Enter** / **Shift+Enter** next/previous, **Esc** closes |
| Open hyperlink | **Ctrl+Click** an OSC 8 or plain URL |
| Copy / paste selection | **Ctrl+Shift+C** / **Ctrl+Shift+V** |
| Scroll scrollback | Mouse wheel, **Shift+PageUp** / **Shift+PageDown** |
| Toggle fullscreen | **F11** |
| Open embedded theme selector | Type `crimson-config` or `crimson config`; **←/→**, **↑/↓** or **Tab**, **R** reset, **Enter** save/close, **Esc** close |
| Reload saved config now | Type `crimson-config reload` (or `crimson config reload`) in Crimson |
| Close terminal | Type `exit` |

## How rendering works today

```
SDL2 events ──▶ Blood: cr_handle_key / cr_handle_text / mouse handlers
                 └─ pkg/vt encode_key / encode_mouse / encode_paste ──▶ PTY master (non-blocking)

PTY master ──▶ worker.blood (cr_pty_reader) ──▶ unbounded channel ──▶ HostWake.wake() (SDL_PushEvent)
                 └─ Blood: term.feed(chunk) + cr_drain_replies (vt.Event.Reply answered to the PTY)
                      └─ cr_build_cells: 4 u32 words per cell [codepoint, fg, bg, flags]
                           └─ host.blood: FreeType glyph atlas + triangle-list vertex builder
                                ├─ host_vk.blood: libvulkan via FFI ──▶ Vulkan swapchain (Linux)
                                ├─ host_metal.blood: objc_msgSend + Metal ──▶ CAMetalLayer (macOS)
                                └─ host_d3d12.blood: COM vtables + D3D12 ──▶ DXGI flip swapchain (Windows)
```

- **Cell grid in Blood.** `cr_build_cells` walks the `pkg/vt` viewport, resolves colors against
  the Crimson palette (ANSI 16, 256-color cube, truecolor, reverse, dim, selection tint, cursor)
  and writes four `u32` words per cell.
- **Host layer in Blood.** `host.blood` opens the SDL2 window, translates SDL events, loads the
  FreeType faces, rasterizes glyphs into a 2048×512 R8 atlas with a 4096-entry cache, merges
  equal `bg` cells into horizontal runs, and writes triangles directly into mapped Vulkan vertex
  memory (`std.ffi.MutPtr<CrVertex>.write_at`). It adds solid quads for underline/double-underline,
  strike, overline and bar/underline cursor accents. Each frame is a single render pass and a
  single draw call.
- **Vulkan in Blood.** `host_vk.blood` declares the libvulkan entry points as an `extern service`
  and drives instance/device selection, swapchain, render pass, descriptor sets, pipeline,
  atlas upload and present. `host_vk_types.blood` mirrors the needed Vulkan C ABI structs and
  constants (generated by `tools/gen-vk-types.py`), so the build needs no Vulkan headers.
- **Metal in Blood.** `host_metal.blood` creates the SDL2 Metal view and `CAMetalLayer`, resolves
  `objc_msgSend`/`objc_getClass`/`sel_registerName` through the Objective-C runtime, sends messages
  through `@indirect` calls, compiles the embedded MSL at launch and drives the render pass,
  texture atlas and capture blit. `host_gpu_*` in `host.blood` dispatches to the platform backend.
- **Direct3D 12 in Blood.** `host_d3d12.blood` drives D3D12/DXGI COM vtables with `@indirect`
  calls: device, command queue/allocator/list, flip-model swapchain, root signature, PSO compiled
  from embedded HLSL via `D3DCompile`, SRV/RTV heaps, render target barriers and offscreen readback.
  `host_d12_types.blood` mirrors the required Windows x64 ABI structs/constants/GUIDs, generated by
  `tools/gen-d12-types.py` from the Wine d3d12/dxgi headers.
- **PNG in Blood.** `--screenshot` renders offscreen to an RGBA8 target and writes the PNG using
  `std.compress.deflate.deflate_zlib` plus a pure-Blood CRC32; no zlib C calls.
- **Window and input** are SDL2 (`SDL_WINDOW_VULKAN` on Linux, SDL Metal view on macOS, HWND via
  `SDL_GetWindowWMInfo` on Windows); clipboard is SDL2 clipboard; title follows OSC 0/2; terminal
  queries (`DA1`, `DSR`, `XTWINOPS`, OSC color, Kitty keyboard, …) are answered from `pkg/vt`'s
  `Event.Reply`.
- **Batched PTY worker.** On POSIX a background thread polls the non-blocking master fd, reads up
  to ~512 KiB per batch into a channel and posts one coalesced wake through the stateless
  `HostWake` layer (`SDL_PushEvent`); input writes retry on `WouldBlock` with a short
  `poll(POLLOUT)`. On Windows the worker drains the ConPTY output pipe with `PeekNamedPipe` +
  `ReadFile` and UI writes go through `pkg/pty`'s pure-Blood ConPTY path.
- **Frame pacing.** User input bypasses the burst ceiling; PTY-driven repaints are coalesced to at
  most one per 6 ms. Idle sleeps in `SDL_WaitEventTimeout` until the next cursor-blink deadline.
- **Measured here** (NVIDIA GTX 1660 SUPER, NVIDIA 620.85 driver, Vulkan, KDE Wayland): window +
  device init ~135 ms; 100×30 frame build ~54 µs with ~105–145 µs for GPU render + present; a
  fullscreen 190×46 frame is ~180 µs build and ~120–185 µs render + present. Run
  `CRIMSON_TRACE=1 ./bin/crimson` to see live numbers.

## Status: experimental (honest notes)

This is a new terminal written in a language that is itself new and early:

- **Blood is pre-alpha.** Crimson pins Blood `0.0.23` via `toolchain: "0.0.23"` in
  `package.blood`, on top of the language's first public pre-alpha release `0.0.19` (December
  2026). Blood changes without backward compatibility before 1.0; Blood's own repository notes
  known gaps in its ownership checker and unaudited cryptography/TLS. Expect breaking 0.x
  changes and pin the toolchain.
- **Crimson is a newly written terminal in an already new language.** The Blood code sits on
  `pkg/vt` (emulation), `pkg/pty` (PTY) and a hand-written Blood host layer over SDL2/FreeType/
  libvulkan, not on a decade-hardened emulator or toolkit. Expect rough edges, missing
  conveniences and bugs; please report them.
- **Only Linux Vulkan is run-verified here.** The pure-Blood host + Vulkan backend is built,
  tested and used here on Linux. The macOS Metal and Windows D3D12 backends are now implemented in
  Blood (no C/Objective-C in the tree) and both targets emit LLVM IR in cross-target checks, but
  they have **not been run or verified on macOS or Windows**; the Windows App PTY path uses
  pure-Blood ConPTY plumbing but is equally unverified.
- **Port parity was checked here.** During the migration, the pure-Blood host produced
  pixel-identical offscreen renders to the previous C host for the same PTY command and DSR query
  test, and the fullscreen toggle regression produced only `ok=1` frames.
- **What is checked here:** `blood check`, 23 `blood test` cases (including PNG CRC32, key/mod
  mapping, GPU ABI struct sizes, contrast of all sixteen themes, config parsing, command-buffer
  interception, embedded overlay rendering, session parsing, URL detection and headless
  config-session save/mouse/key behavior and terminal-settings selection),
  `blood lint` (our files clean), `./build.sh`, offscreen `--screenshot` renders through Vulkan,
  `crimson-config` headless rendering, hidden-window PTY auto-close and live config hot-reload
  tests (`CRIMSON_TEST_HIDDEN=1`), DSR reply handling, fullscreen toggling on KDE Wayland /
  NVIDIA Vulkan (`CRIMSON_TEST_FULLSCREEN_MS=600 CRIMSON_TRACE=1 ./bin/crimson --cmd 'sleep 8'`),
  and cross-target lowering with
  `blood build crimson.main --target macos-arm64 --emit ir` and
  `blood build crimson.main --target windows-x64 --emit ir`.

## Backends

| Platform | API | Implementation | Status |
|---|---|---|---|
| Linux | **Vulkan** 1.1 (libvulkan, SDL2 `VkSurfaceKHR`) | `host_vk.blood`, `host_vk_types.blood` | Built and verified here (NVIDIA GTX 1660 SUPER, driver 620.85) |
| macOS | **Metal** (`CAMetalLayer` via SDL2, MSL compiled at launch) | `host_metal.blood` | Implemented in Blood; cross-target IR emitted; not run or verified on macOS |
| Windows | **Direct3D 12** (flip-model swapchain via HWND, HLSL via `D3DCompile`) | `host_d3d12.blood`, `host_d12_types.blood` | Implemented in Blood; cross-target IR emitted; not run or verified on Windows |

Shared host code (`host.blood`, `host_ffi.blood`) handles SDL2 window/input/clipboard, FreeType
rasterization into the glyph atlas, quad building and PNG capture on every platform; `host_gpu_*`
in `host.blood` selects the backend at compile time via `std.os.target()`.

The GLSL shaders live in `shaders/` and are compiled to SPIR-V `u32` arrays in
`host_shaders.blood` by `tools/gen-vulkan-shaders.sh` (needs `glslc`). The Metal and D3D12
backends embed their MSL/HLSL source as Blood strings and compile at launch. `tools/gen-vk-types.py`
and `tools/gen-d12-types.py` regenerate the checked-in ABI mirrors from Vulkan and Wine d3d12/dxgi
headers respectively.

## Build

The package pins Blood `0.0.23` (`toolchain` in `package.blood`); install it with
`blood toolchain install 0.0.23` and select it with `blood toolchain default 0.0.23` (or install the
v0.0.23 release archive into `~/.blood/toolchains/v0.0.23`). Linux prerequisites (Arch names):
`clang`, `sdl2`, `vulkan-icd-loader` + a Vulkan driver, `freetype2`. No zlib development package
and no Vulkan SDK/headers are needed: PNG deflate comes from Blood's `std.compress`, and the
Vulkan struct/constant mirror is checked in as Blood code.

```sh
export PATH="$HOME/.blood/bin:$PATH"
./build.sh                 # builds bin/crimson; installs ~/.local/bin/crimson + crimson-config alias
blood check && blood test && blood lint
```

Offscreen screenshots need no display server (only a Vulkan device/ICD).

## Run

```sh
./build.sh                             # also installs `crimson` and the `crimson-config` alias on PATH
crimson                                # default shell, 100x30
crimson --cmd "ls --color"             # run one command
crimson --dir ~/code                   # working directory
crimson --demo                         # print the Crimson showcase first
crimson --screenshot out.png           # GPU offscreen 2x PNG of the showcase
crimson --screenshot out.png --cmd "sh demo.sh"   # run a command through a PTY and capture
crimson config                         # graphical Dark/Light + color scheme selector
crimson-config                         # built-in alias for `crimson config`
crimson-config reload                  # re-read the saved config and apply it live
crimson --mode light --scheme ocean    # one-off override of the saved theme
crimson-config --screenshot out.png --mode light --scheme ocean
```

### Using it

- Type directly; printable text uses SDL's text input, named/control keys go through `pkg/vt`'s
  encoder (application cursor keys, newline mode and Kitty keyboard flags are honored).
- Terminal queries (`DA1`, cursor position `DSR`, `XTWINOPS`, OSC color, Kitty keyboard, ...) are
  answered from `pkg/vt`'s `Event.Reply` stream, so shells like fish and bash finish their startup
  probing instead of waiting on an unanswered query.
- **Ctrl+Shift+C** copies the current selection; **Ctrl+Shift+V** pastes (bracketed paste when the
  application asked for it). Drag with the left mouse button to select; double/triple clicks are
  not specially handled.
- Mouse wheel scrolls the 2,000-line scrollback; **Shift+PageUp/PageDown** scroll by page.
  Typing snaps back to the bottom.
- **F11** toggles fullscreen (the window manager's fullscreen button / shortcut works too).
- **Tabs:** **Ctrl+Shift+T** opens a new tab (up to 8), **Ctrl+Shift+W** closes the active tab,
  **Ctrl+Tab / Ctrl+Shift+Tab** cycle tabs, and the top strip is clickable. The top tab strip only
  appears when there are at least two tabs; with one tab the terminal uses the full window height.
  The worker thread is shared across tabs and only the active tab triggers redraws for background
  output.
- **Session restore:** normal shell sessions save the open tabs, their working directories (OSC 7)
  and the active tab under `$CRIMSON_SESSION` or `$XDG_STATE_HOME/crimson/session` (default
  `~/.local/state/crimson/session`). Startup restores them; `CRIMSON_NO_SESSION=1`, `--cmd` and
  `--dir` start clean.
- **Scrollback search:** **Ctrl+Shift+F** opens the bottom search bar; type to search history
  (bounded to 2,048 matches to keep memory flat), **Enter / Shift+Enter** jump between matches
  with highlighted rows, and **Esc** closes.
- **Hyperlinks:** **Ctrl+Click** opens OSC 8 hyperlinks or plain `http(s)://`, `file://` and
  `mailto:` URLs using `xdg-open` on Linux or `open` on macOS.
- Typing `crimson-config` (or `crimson config`) at the Crimson prompt switches the **current**
  window to the embedded theme selector; close it with Enter/Esc to return to the same shell.
  Saving a change applies it live to the current Crimson window immediately (including a new
  window size), with no reopen needed. Type `crimson-config reload` (or `crimson config reload`)
  to re-read the saved config file and apply it manually. Running these commands from another
  terminal is refused: they are Crimson-confined commands. `crimson-config --screenshot <png>`
  remains as a headless development renderer.
- Typing `exit` (or any shell exit) closes the active tab/window automatically.
- The window title follows OSC 0/2 from the shell.
- Apps that enable mouse tracking receive left-button press/release, drag motion and wheel reports
  from `pkg/vt`'s encoder.
- `CRIMSON_TRACE=1` prints GPU backend, cell metrics, batches and per-frame `build_us`/`render_us`.

## Theme

The default is warm blush ink on a warm near-black ground: `#F3E5E9` on `#0E0A0B` measures 16.1:1
(WCAG AAA), while crimson `#F43F5E` is reserved for the cursor, prompt, selection and highlights.
The earlier default (`#F02D4A` on pure black) cleared WCAG AA only barely at 5.2:1; saturated red
contributes little to relative luminance (only its R channel is high), so thin 17px monospace strokes
look dim and halate on black, and the old `#DC143C` ANSI red fell to 4.2:1 (below AA). The new
palette decouples brand red accents from body ink and checks every palette's contrast.

`theme.blood` defines 2 modes × 8 schemes = 16 palettes as plain data, testable without a window:

- **Dark** on warm near-black grounds; **Light** on warm ivory grounds with deep ink text.
- **Crimson** (classic red), **Rosewood** (dusty rose/plum), **Ember** (amber/copper), **Ocean**
  (teal/blue), **Evergreen** (forest green), **Amethyst** (violet/orchid), **Cobalt** (royal blue)
  and **Graphite** (neutral graphite).
- Every palette keeps body text far above WCAG AAA (the default is 16.1:1) and keeps cursor, link
  and chromatic ANSI colors at 4.5:1 or better against its ground; `theme_tests.blood` checks all
  sixteen palettes. Each palette defines foreground, ground, cursor, cursor text, selection, link and
  the 16 ANSI colors.

`crimson-config` is a built-in alias for `crimson config` (installed as a symlink by `./build.sh`,
or use a shell alias), **confined to Crimson**: typing `crimson-config` in a Crimson terminal
switches the existing window to the pure-Blood selector (rendered by the same SDL2/FreeType/GPU
host, centered over the current grid and with the window title temporarily switched to Crimson
Config). Direct typing is intercepted before the shell; if it runs as a child process inside
Crimson (e.g., after Tab completion), it signals the existing Crimson window through a private
request file. Invoking `crimson-config` from any other terminal is refused with a clear message; it
never opens a standalone selector window. `--screenshot <png>` remains as a headless
development/testing renderer. The embedded selector has mode cards, scheme cards, a live terminal
preview with ANSI swatches and a contrast report. Click cards or use **←/→** to choose, **↑/↓** to
switch rows, **Tab** to switch pages, **R** to reset all settings, **Enter** to save and close,
and **Esc** to close. The two pages are:

- **Appearance (1/2):** Dark/Light mode, eight color schemes, live preview, palette and contrast
  report.
- **Terminal (2/2):** default shell (**Auto, Bash, Zsh, Fish, Sh**), cursor blink on/off,
  scrollback lines (**500 / 1000 / 2000 / 5000**), and base window size (**84x29 / 100x30 /
  120x34**).

Every change saves immediately to `$CRIMSON_CONFIG` if set, else
`$XDG_CONFIG_HOME/crimson/config`, else `~/.config/crimson/config`, and applies live to the
current Crimson window (appearance, cursor blink, scrollback limit and window size); other
running Crimson windows also hot-reload from the config file (checked every 500 ms). Use
`crimson-config reload` (or `crimson config reload`) to re-read the saved file and apply it
manually. **These settings affect only Crimson:** choosing Bash/Zsh/Fish/Sh changes the shell
spawned for new Crimson tabs (and sets `SHELL` only in those child processes); it never runs
`chsh`, edits your login shell, or modifies another terminal. Shell selection applies to new
tabs; appearance, blink, scrollback and window size apply live. `--mode` and `--scheme` override
the saved file for one invocation.

## Source layout

| File | Role |
|---|---|
| `main.blood` | CLI, tabs/session/search/hyperlinks, cell-grid builder (`cr_build_cells`), input handling, reply draining, render loop, headless capture |
| `worker.blood` | `cr_pty_reader`: one shared worker for up to 8 tabs (POSIX `poll(2)` over all fds, Windows ConPTY handles), tagged chunks → unbounded channel + coalesced SDL wake |
| `config.blood` | Config path/load/save (`CRIMSON_CONFIG`, XDG, HOME), embedded two-page (`CrCfgSession`) `crimson-config` cell-grid UI (Appearance + Terminal settings), keyboard/mouse handlers and headless `--screenshot` render |
| `session.blood` | Lightweight session file (`active`, per-tab cwd) load/save and parsing for tab restore |
| `theme.blood` | Modes, schemes, palettes, shell/scrollback/window option tables, contrast math, config text parse/format, `0xRRGGBB` packing, color mixing, xterm-256 resolution |
| `theme_tests.blood` | Theme contrast, palette, config parsing, CLI parsing, title sanitizing and demo-text tests |
| `host.blood` | `NativeHost`: SDL2 window/events/clipboard, FreeType glyph atlas + cache, quad builder, PNG writer, platform GPU dispatch, `HostWakeLive` |
| `host_ffi.blood` | Extern services `Crt`, `Sdl`, `Ft`, `WinPty`, SDL/FreeType constants + FreeType LP64 offsets, raw-memory helpers |
| `host_vk.blood` | Extern service `Vk` and `HostVk`: instance/device, swapchain, render pass, pipeline, uploads, present, capture, shutdown |
| `host_metal.blood` | Extern service `Mac` and `HostMetal`: Objective-C runtime + Metal view/layer/pipeline/atlas/capture via `@indirect` msgSend |
| `host_d3d12.blood` | Extern service `D12` and `HostD3d12`: D3D12/DXGI COM vtables, root signature, PSO, atlas upload, present and capture readback |
| `host_vk_types.blood` | Generated Vulkan ABI structs and constants |
| `host_d12_types.blood` | Generated D3D12/DXGI ABI structs, constants and GUIDs |
| `host_shaders.blood` | Generated SPIR-V `u32` arrays for the terminal shaders |
| `host_tests.blood` | Pure-Blood PNG CRC32, key mapping, modifier-bit and GPU ABI struct-size tests |
| `shaders/terminal.{vert,frag}` | GLSL shader sources (GPU shader programs; not Crimson application code) |
| `tools/gen-vulkan-shaders.sh` | Regenerates `host_shaders.blood` from `shaders/` with `glslc` |
| `tools/gen-vk-types.py` | Regenerates `host_vk_types.blood` from a Vulkan `vulkan_core.h` |
| `tools/gen-d12-types.py` | Regenerates `host_d12_types.blood` from the Wine d3d12/dxgi headers |
| `blood-lint.json` | Allows `large_copy_struct` for generated Vulkan/D3D12 POD descriptors |
| `assets/crimson-logo.svg` / `.png` | Pixel-art, straight-line blood-red "C" logo; `build.sh` installs it under hicolor as `crimson-logo` and `crimson` |

## Design notes

- **Fullscreen and resize (Vulkan).** The swapchain is rebuilt *before* acquiring an image whenever
  the drawable extent differs from the current chain: after `vkDeviceWaitIdle`, the new chain is
  created with the old one passed as `oldSwapchain` and kept intact if creation fails. Only after
  the new chain (views + framebuffers) is fully built is the old one destroyed.
  `VK_NOT_READY`/`VK_TIMEOUT` from `vkAcquireNextImageKHR` means "surface mid-transition, skip this
  frame"; the swapchain is never destroyed inside `vkQueuePresentKHR`. A failed present keeps the
  pane dirty so the next paced frame retries. This fixed a device-loss crash and a ~1 s stall when
  toggling fullscreen on Wayland.
- **Logo and local icon.** Drawn on a 32×32 pixel grid: an angular, straight-line blood-red "C"
  (octagonal chamfered outline, no curves) with flat bevel pixels on a dark pixel-dithered ground
  (`assets/crimson-logo.svg`, rendered to PNG with `rsvg-convert`; both render identically).
  `./build.sh` installs all hicolor PNG sizes plus the scalable SVG under both `crimson-logo` and
  `crimson`, updates `~/.local/share/applications/crimson.desktop` (`Icon=crimson-logo`), and
  refreshes the icon/desktop caches so local installs use this logo instead of the old icon.
- **PTY writes.** On POSIX `pkg/pty`'s master fd is non-blocking; the worker polls it and forwards
  raw chunks, and input writes retry on `WouldBlock` with a short `poll(POLLOUT)`. On Windows the
  worker uses `PeekNamedPipe`/`ReadFile` on the ConPTY output pipe and input writes use
  `pkg/pty`'s pure-Blood `write_all`.
- **Metal/D3D12 interop.** Both backends keep unsafe ABI work in Blood: Metal resolves
  `objc_msgSend` with `dlsym` and calls it through typed `@indirect` wrappers; D3D12 reads COM
  function pointers out of each object's `lpVtbl` and calls them through typed `@indirect` wrappers.
  D3D12 GUIDs are checked-in Blood constants (extracted from the Wine d3d12/dxgi headers), so the
  Windows build needs no C headers either.
- **Selection.** Tracked as absolute `(row, col)` points in Blood; copying builds a `vt.Selection`
  and asks `pkg/vt` for the text. Rendering overlays the selection tint by mixing it into `bg`.
- **Backgrounds.** The renderer clears to the theme ground and only emits background quads for
  cells whose background differs, merging horizontal runs first.
- **Theme readability and live switching.** Body ink is a high-luminance warm neutral and crimson
  is an accent, so long sessions stay readable in both modes. All sixteen palettes are contrast-checked
  in `theme_tests.blood`; the graphical selector saves immediately and running windows apply the
  palette live without a restart. The selector is also embedded in the current terminal window, so
  switching modes or terminal settings does not spawn another process or window.
- **Memory and latency.** Scrollback defaults to 2,000 lines (configurable 500–5,000; ~1.7 MB worst case at 100 columns),
  the glyph atlas is 1 MB (2048×512) with a 4,096-entry glyph cache, and PTY batches start at a
  smaller 4 KiB buffer instead of allocating 64 KiB per burst; cold scrollback pages are
  compressed periodically and free heap pages are returned with `std.mem.trim_heap`. The shared
  PTY worker polls all tab fds in one `poll(2)` with a 150 ms command timeout, config polling is
  2 Hz, and in-window config changes skip cursor-blink redraws while applying palette, blink,
  scrollback limits and window size live (`crimson-config reload` forces an immediate reread).
- **Compatibility.** Cursor blink, fullscreen (F11), resize reflow via `pkg/vt`, OSC 133 prompt
  marks (parsed by `pkg/vt`; no jump UI yet), and Kitty keyboard flags sent to the PTY are
  supported. Kitty graphics/image protocols are parsed by `pkg/vt` but not yet rendered natively.
