<p align="center">
  <img src="assets/crimson-logo.png" width="180" alt="Crimson logo: a pixelated, straight-line crimson-red C on a dark pixel grid">
</p>

<h1 align="center">Crimson</h1>

<p align="center"><strong>The terminal rewritten from the ground up in Rust.</strong></p>

<p align="center">A GPU-accelerated, zero-GC terminal written in <a href="https://www.rust-lang.org">Rust</a> — Crimson branding stays.</p>

<p align="center">
  <a href="https://github.com/Peter5235252/crimson"><img alt="Written in Rust" src="https://img.shields.io/badge/written%20in-Rust-000000?style=for-the-badge&logo=rust"></a>
  <img alt="Renderer" src="https://img.shields.io/badge/renderer-Vulkan%20%C2%B7%20Metal%20%C2%B7%20D3D12-8E0B23?style=for-the-badge">
</p>

> **Rewrite notice — Crimson is being rewritten from the ground up in Rust.**
>
> Crimson has been through a **three-stage rewrite: Anomaly's Blood → Zig → Rust**. **Both Blood
> and Zig are pre-1.0**: Blood is too niche and early, and Zig is still technically early (0.x with
> breaking releases) even though it is more mature than Blood. **Rust is stable, memory-safe by
> default, GC-free, and mature enough to stop chasing language churn**, so the active tree is now a
> from-scratch Rust rewrite (stage three). Rust's memory-safety guarantee covers safe Rust; the
> unavoidable C/Objective-C FFI boundary is isolated and audited below.
> **The Crimson name, pixel-art logo, color identity, shortcuts, and configuration UX all stay.**
> The old Anomaly's Blood and Zig trees remain in git history; no Blood or Zig source is active
> here.

Crimson's current Rust tree implements the CLI, PTY session, terminal emulator, input encoding,
cell-grid renderer, selection, search, hyperlinks, tabs, session restore, theme/config system,
embedded `crimson-config` selector, tests, and a native host layer over SDL2, FreeType, Vulkan,
Metal and Direct3D 12. External dependencies are system libraries linked through FFI (SDL2,
FreeType, libvulkan/zlib on Linux, Metal/QuartzCore/Foundation on macOS, D3D12/DXGI/D3DCompile on
Windows) and the GPU shader programs in `shaders/` (SPIR-V data in `src/shaders.rs`; MSL/HLSL
embedded in the Rust Metal/D3D12 backends). There is **no C or Objective-C application source in
this repository**.

Default theme: **warm blush ink on a near-black ground** — readable `#F3E5E9` text on `#0E0A0B`
(16.1:1, WCAG AAA), crimson accent `#F43F5E` for prompts/cursor/selection, and contrast-tuned ANSI
colors. Sixteen palettes pair **Dark/Light** modes with eight schemes (**Crimson, Rosewood, Ember,
Ocean, Evergreen, Amethyst, Cobalt, Graphite**) and are selected with the embedded
`crimson-config` selector.

![Crimson showcase rendered by the Rust Vulkan host](docs/crimson-showcase.png)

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
SDL2 events ──▶ src/app.rs: handle_key / handle_text / mouse handlers
                 └─ src/vt.rs: encode_key / encode_mouse / encode_paste ──▶ PTY
                                                                          │
PTY reader thread ──▶ shared chunk queue (Mutex + VecDeque) ──▶ SDL_PushEvent wake ──▶ src/app.rs
                 └─ vt::Terminal::feed + take_replies ──▶ PTY replies
                      └─ build_cells_into: 4 u32 words per cell [codepoint, fg, bg, flags]
                           └─ src/host.rs: FreeType glyph atlas + triangle-list vertex builder
                                ├─ src/gpu/vulkan.rs: libvulkan ──▶ Vulkan swapchain / capture (Linux)
                                ├─ src/gpu/metal.rs: objc_msgSend + Metal ──▶ CAMetalLayer (macOS)
                                └─ src/gpu/d3d12.rs: COM vtables + D3D12 ──▶ DXGI flip swapchain (Windows)
```

- **Terminal core in Rust.** `src/vt.rs` is the VT/xterm engine: UTF-8 text, cursor movement,
  scroll regions, primary/alternate screens, scrollback, SGR colors (16/256/truecolor), attributes,
  insert/delete/erase, OSC title/cwd/8 hyperlinks, DSR/DA/XTWINOPS/OSC color replies, bracketed
  paste, focus/mouse modes and key encoding.
- **Cell grid in Rust.** `src/app.rs` walks the viewport, resolves colors against the active
  Crimson palette, applies reverse/dim/selection/search/cursor states and writes four `u32` words
  per cell.
- **Host layer in Rust.** `src/host.rs` opens the SDL2 window, translates SDL events, loads
  FreeType faces, rasterizes glyphs into a 2048×512 R8 atlas with a 4096-entry cache, merges equal
  background cells into runs, builds triangles into the active vertex buffer, and writes PNG
  captures (zlib `compress2` + Rust CRC32) via `src/ffi.rs`.
- **GPU backends in Rust.**
  - Linux: `src/gpu/vulkan.rs` drives libvulkan via `src/vk_types.rs` ABI mirrors and embedded
    SPIR-V in `src/shaders.rs` (instance/device, swapchain, render pass, pipeline, atlas upload,
    present, offscreen readback).
  - macOS: `src/gpu/metal.rs` drives the Metal runtime through `objc_msgSend` and SDL Metal views,
    compiling embedded MSL at launch, with texture atlas upload and capture readback.
  - Windows: `src/gpu/d3d12.rs` drives D3D12/DXGI COM vtables with `src/d12_types.rs` ABI mirrors
    and embedded HLSL compiled through `D3DCompile`, including flip-model swapchain, PS
    heaps, capture readback.
- **PTY in Rust.** `src/pty.rs` uses `forkpty` on POSIX with a prebuilt environment and a
  Windows ConPTY implementation (`CreatePseudoConsole`, attribute lists, job object,
  `ResizePseudoConsole`, `ClosePseudoConsole`). `CRIMSON_CONTROL_FILE` and the Crimson-only
  `SHELL` override are set only in the child environment. Each tab has a reader thread polling its
  handle with a 150 ms timeout and pushing tagged chunks to the shared queue.
- **Tabs/session/search/hyperlinks.** Tabs live in `App` in `src/app.rs`; the tab strip is hidden
  for one tab and shown for 2+ tabs. Session restore stores tab working directories and the active
  index under `$CRIMSON_SESSION` or `$XDG_STATE_HOME/crimson/session`. Search is bounded to 2,048
  matches. Ctrl+Click checks OSC 8 links then plain URLs in the row text.
- **Frame pacing.** User input bypasses the burst ceiling; PTY-driven repaints coalesce to at
  most one per 6 ms. Idle waits in `SDL_WaitEventTimeout` until the next cursor-blink or config
  poll deadline. `CRIMSON_TRACE=1` logs GPU, cell metrics, batches and per-frame timings.

## Using it

- Type directly; printable text uses SDL text input. Named/control keys are encoded by `src/vt.rs`
  with application-cursor mode and modifier support.
- **Ctrl+Shift+C** copies the selection; **Ctrl+Shift+V** pastes (bracketed paste when the app
  asks for it). Drag with the left mouse button to select.
- Mouse wheel and **Shift+PageUp/PageDown** scroll the scrollback. Typing snaps back to the bottom.
- **F11** toggles fullscreen.
- **Tabs:** **Ctrl+Shift+T** opens a new tab (up to 8), **Ctrl+Shift+W** closes the active tab,
  **Ctrl+Tab / Ctrl+Shift+Tab** cycle tabs, and the top strip is clickable. The top strip only
  appears when there are at least two tabs; with one tab the terminal uses the full window height.
- **Session restore:** normal shell sessions save open tab working directories (OSC 7) and the
  active tab under `$CRIMSON_SESSION` or `$XDG_STATE_HOME/crimson/session` (default
  `~/.local/state/crimson/session`). Startup restores them; `CRIMSON_NO_SESSION=1`, `--cmd` and
  `--dir` start clean.
- **Scrollback search:** **Ctrl+Shift+F** opens the bottom search bar; type to search history,
  **Enter / Shift+Enter** jump between matches with highlighted rows, and **Esc** closes.
- **Hyperlinks:** **Ctrl+Click** opens OSC 8 hyperlinks or plain `http(s)://`, `file://` and
  `mailto:` URLs using `xdg-open`/`open`/`cmd start`.
- Typing `crimson-config` (or `crimson config`) at the Crimson prompt switches the **current**
  window to the embedded selector; close it with Enter/Esc to return to the same shell. Saving a
  change applies it live to the current Crimson window immediately (including window size), with
  no reopen needed. Type `crimson-config reload` (or `crimson config reload`) to re-read the saved
  config file and apply it manually. Running these commands from another terminal is refused:
  they are Crimson-confined commands. `crimson-config --screenshot <png>` remains as a headless
  development renderer.
- Typing `exit` (or any shell exit) closes the active tab/window automatically.
- The window title follows OSC 0/2 from the shell.
- `CRIMSON_TRACE=1` prints GPU, cell metrics, batches and per-frame `build_us`/`render_us` numbers.

## Theme and configuration

- **Dark** on warm near-black grounds; **Light** on warm ivory grounds with deep ink text.
- **Crimson**, **Rosewood**, **Ember**, **Ocean**, **Evergreen**, **Amethyst**, **Cobalt** and
  **Graphite** schemes. Every palette keeps body text above WCAG AAA and cursor/link/chromatic
  ANSI colors at 4.5:1 or better against its ground; `src/tests.rs` checks all sixteen palettes.

`crimson-config` is a built-in alias for `crimson config` (installed as a symlink by `./build.sh`,
or use a shell alias), **confined to Crimson**: typing `crimson-config` in a Crimson terminal
switches the existing window to the embedded selector (centered over the current grid, title
temporarily switched to Crimson Config). Direct typing is intercepted before the shell; if it runs
as a child process inside Crimson (e.g., after Tab completion), it signals the existing Crimson
window through `$CRIMSON_CONTROL_FILE`. Invoking `crimson-config` from any other terminal is
refused with exit code 2; it never opens a standalone selector window. `--screenshot <png>` remains
as a headless development/testing renderer. Click cards or use:

- **Tab** switches between the two pages; **←/→** choose; **↑/↓** switch rows; **R** resets all
  settings; **Enter** saves and closes; **Esc** closes.
- **Appearance (1/2):** Dark/Light mode, eight color schemes, live preview, palette and contrast
  report.
- **Terminal (2/2):** default shell (**Auto, Bash, Zsh, Fish, Sh**), cursor blink on/off,
  scrollback lines (**500 / 1000 / 2000 / 5000**), and base window size (**84x29 / 100x30 /
  120x34**).

Every change saves immediately to `$CRIMSON_CONFIG` if set, else
`$XDG_CONFIG_HOME/crimson/config`, else `~/.config/crimson/config`, and applies live to the
current Crimson window (appearance, cursor blink, scrollback limit and window size); other running
Crimson windows hot-reload from the config file (checked every 500 ms). Use
`crimson-config reload` (or `crimson config reload`) to re-read the saved file and apply it
manually. **These settings affect only Crimson:** choosing Bash/Zsh/Fish/Sh changes the shell
spawned for new Crimson tabs (and sets `SHELL` only in those child processes); it never runs
`chsh`, edits your login shell, or modifies another terminal. Shell selection applies to new tabs;
appearance, blink, scrollback and window size apply live. `--mode` and `--scheme` override the
saved file for one invocation.

## Build

Requirements: Rust **1.100.1** (pinned in `rust-toolchain.toml`), SDL2, FreeType, zlib, and on
Linux libvulkan. For cross-target checks install targets with
`rustup target add aarch64-apple-darwin x86_64-pc-windows-gnu`.

```sh
cargo build                      # debug build in target/debug/crimson
cargo test                       # 9 unit/integration tests
cargo clippy --all-targets -- -D warnings
cargo build --release --locked   # optimized release build
./build.sh                       # Release build + installs ~/.local/bin/crimson + crimson-config alias
```

Cross-target compile checks (no target SDK libraries needed; checks syntax/FFI agreement):

```sh
cargo check --target aarch64-apple-darwin
cargo check --target x86_64-pc-windows-gnu
```

Headless developer checks (no visible window):

```sh
./bin/crimson --screenshot /tmp/showcase.png
./bin/crimson --screenshot /tmp/shell.png --cmd "printf 'hello\n'"
CRIMSON_TRACE=1 ./bin/crimson --cmd 'echo hi'
./bin/crimson config --screenshot /tmp/config.png --mode light --scheme ocean
CRIMSON_CONFIG=/tmp/cfg ./bin/crimson config reload   # inside a Crimson child env
CRIMSON_TEST_HIDDEN=1 timeout 8 ./bin/crimson --cmd 'sleep 0.3; exit'
CRIMSON_TEST_HIDDEN=1 CRIMSON_CONFIG=/tmp/cfg ./bin/crimson --cmd 'sleep 2; exit'  # hot reload
CRIMSON_TEST_HIDDEN=1 CRIMSON_TEST_FULLSCREEN_MS=600 CRIMSON_TRACE=1 ./bin/crimson --cmd 'sleep 8'
```

## Memory safety: no unsafe in the terminal core

Rust's memory safety holds for safe Rust, and Crimson enforces that boundary in code:

- **`#[forbid(unsafe_code)]`** is applied at the module level to `app`, `config`, `vt`, `theme`,
  `session`, `util`, `vk_types`, `d12_types`, `shaders`, and `tests`. These contain **zero** `unsafe`
  blocks; the terminal emulator, cell grid, input handling, config selector, themes, session,
  search, and app loop are entirely safe Rust.
- **`#![deny(unsafe_op_in_unsafe_fn)]`** is enabled crate-wide.
- **Unsafe is confined to the FFI/platform boundary**, where C/Objective-C APIs require it:
  - `src/ffi.rs` — 5 `unsafe extern "C"` declaration blocks (SDL2, FreeType, zlib)
  - `src/host.rs` — 22 `unsafe` blocks calling SDL2/FreeType/zlib FFI
  - `src/pty.rs` — 31 `unsafe` blocks + 2 unsafe helper functions + 2 `unsafe extern` blocks
    (libc `forkpty`/poll/read/write; Win32 ConPTY)
  - `src/gpu/vulkan.rs` — 15 `unsafe` blocks + 1 `unsafe extern` block
  - `src/gpu/metal.rs` — 36 `unsafe` blocks + 2 `unsafe extern` blocks (`objc_msgSend`/Metal)
  - `src/gpu/d3d12.rs` — 18 `unsafe` blocks + 1 unsafe helper function + 4 `unsafe extern` blocks
    (COM vtables/D3D12/DXGI/D3DCompile)
- The current audit is **122 `unsafe` blocks, 3 unsafe helper functions, and 14 `unsafe extern`
  declaration blocks**, all in the six FFI/platform files above. No `unsafe` appears in the terminal
  emulator, renderer logic, configuration, theme, session, or app loop. (`rg '\bunsafe\b' src`
  shows only those boundary files.)

So the README's claim is scoped precisely: **Crimson's application logic is memory-safe Rust;
only the thin FFI/platform layer uses audited unsafe blocks** to call external SDL2/FreeType/zlib,
POSIX/Win32 PTY, Vulkan, Metal, and Direct3D 12 APIs.

## Status: early rewrite, honest notes

- **Three-stage rewrite: Anomaly's Blood → Zig → Rust. Both Blood and Zig are pre-1.0, which is
  why Crimson moved to Rust.** The original Anomaly's Blood implementation (stage one) and the
  subsequent Zig rewrite (stage two) are preserved in git history; neither is active in this tree.
  The current Rust implementation is stage three. Rust is stable, memory-safe by default, and has
  no tracing GC.
- **Crimson is a rewrite in progress.** The Linux Vulkan host, POSIX PTY, terminal emulation, tabs,
  search, hyperlinks, session restore, config selector, live config reload and tests are run and
  verified here. Expect rough edges and report bugs.
- **Only Linux is run-verified in this Rust rewrite.** macOS Metal and Windows Direct3D 12 backends
  and the Windows ConPTY path have been ported to Rust and **`cargo check` cross-target verified**
  for `aarch64-apple-darwin` and `x86_64-pc-windows-gnu`, but they have **not been run or verified
  on macOS or Windows** in this environment.
- **What is checked here:** `cargo build`, `cargo test` (9 cases: all 16 theme contrast checks,
  config parse/serialize, option tables, VT parsing/SGR/queries/alt-screen/search/resize, key
  encoding, command-buffer interception, config session keyboard/mouse save/reset, session parse,
  and an offscreen Vulkan render + PNG smoke test), `cargo clippy --all-targets -- -D warnings`,
  cross-target `cargo check` for macOS/Windows, `./build.sh`, offscreen `--screenshot` renders,
  `crimson-config` headless rendering, hidden-window PTY exit, shell selection, window size,
  config-file hot reload, `crimson-config reload` via the control file, control-file overlay
  opening, tab/session restore, and fullscreen regression (`ok=1` frames only).

## Backends

| Platform | API | Implementation | Status |
|---|---|---|---|
| Linux | **Vulkan** 1.1 (libvulkan, SDL2 `VkSurfaceKHR`) | `src/gpu/vulkan.rs`, `src/vk_types.rs`, `src/shaders.rs` | Built and verified here (NVIDIA GTX 1660 SUPER, driver 620.85) |
| macOS | **Metal** (SDL2 Metal view/CAMetalLayer, MSL at launch) | `src/gpu/metal.rs` | Ported to Rust; `cargo check --target aarch64-apple-darwin` passes; not run-verified on macOS |
| Windows | **Direct3D 12** (DXGI flip swapchain, COM vtables, HLSL via `D3DCompile`) | `src/gpu/d3d12.rs`, `src/d12_types.rs` | Ported to Rust; `cargo check --target x86_64-pc-windows-gnu` passes; not run-verified on Windows |

Shared host code (`src/host.rs`) handles SDL2 window/input/clipboard, FreeType rasterization into
the glyph atlas, triangle building and PNG capture. Windows PTY uses ConPTY in `src/pty.rs`.
The GLSL shaders live in `shaders/`; regenerate `src/shaders.rs` with
`tools/gen-vulkan-shaders.sh` (needs `glslc`).

## Source layout

| File | Role |
|---|---|
| `src/main.rs` | Entry dispatch: `crimson-config` / `crimson config` vs terminal CLI |
| `src/app.rs` | CLI args, demo text, PTY reader threads + shared chunk queue, tabs/session/search/hyperlinks, input handling, cell grid, screenshot + interactive loops |
| `src/vt.rs` | Rust VT/xterm emulator: screens, scrollback, parser, SGR, OSC/DCS, replies, input/mouse/paste encoders |
| `src/pty.rs` | POSIX `forkpty` spawn, shell resolution, child env overlay, Windows ConPTY, resize/write/read/close |
| `src/host.rs` | SDL2 window/events/clipboard, FreeType glyph atlas/cache, vertex builder, PNG writer, wake event |
| `src/gpu/vulkan.rs` | Linux Vulkan instance/device/swapchain/pipeline/atlas/render/capture backend |
| `src/gpu/metal.rs` | macOS Metal backend via Objective-C runtime and MSL |
| `src/gpu/d3d12.rs` | Windows Direct3D 12 backend via COM vtables and HLSL |
| `src/vk_types.rs`, `src/d12_types.rs` | Checked-in C ABI mirrors for Vulkan and D3D12/DXGI |
| `src/shaders.rs` | Embedded SPIR-V vertex/fragment shader words |
| `src/config.rs` | Config path/load/save, embedded two-page `CfgSession` UI, keyboard/mouse handlers, headless config CLI |
| `src/theme.rs` | Modes/schemes/shell/window/scrollback tables, 16 palettes, contrast math, config text parse/format |
| `src/session.rs` | Tab cwd/active-index persistence (`active=` + `tab=` lines) |
| `src/util.rs` | Env, file/path, clock, trace/output, URI opener |
| `src/ffi.rs` | Hand-written minimal SDL2/FreeType/zlib FFI declarations (no build-time bindgen) |
| `src/tests.rs` | Unit/integration tests run by `cargo test` |
| `shaders/` | GLSL shader sources (`terminal.vert`, `terminal.frag`) |
| `tools/gen-vulkan-shaders.sh` | Regenerates `src/shaders.rs` from GLSL with `glslc` |
| `assets/`, `packaging/`, `docs/` | Pixel-art logo, desktop entry, screenshots |
