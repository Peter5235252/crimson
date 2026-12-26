<p align="center">
  <img src="assets/crimson-logo.png" width="180" alt="Crimson logo: a pixelated, straight-line blood-red C on a dark pixel grid">
</p>

<h1 align="center">Crimson</h1>

<p align="center"><strong>The terminal rewritten from the ground up in Zig.</strong></p>

<p align="center">A GPU-accelerated, zero-GC terminal written in <a href="https://ziglang.org">Zig</a> — Crimson branding stays.</p>

<p align="center">
  <a href="https://github.com/Peter5235252/crimson"><img alt="Written in Zig" src="https://img.shields.io/badge/written%20in-Zig-F7A41D?style=for-the-badge"></a>
  <img alt="Renderer" src="https://img.shields.io/badge/renderer-Vulkan%20%C2%B7%20Zig-8E0B23?style=for-the-badge">
</p>

> **Rewrite notice — Crimson is being rewritten from the ground up in Zig.**
>
> The original Blood implementation was a useful experiment, but **Blood is too niche and too early**
> to be the foundation for a maintainable terminal. **Zig is technically still early too** (0.17.x,
> pre-1.0), **but it is meaningfully more mature**: clearer tooling and build system, fast compile
> times, first-class C ABI and cross-compilation, a growing production ecosystem, and a direct
> terminal precedent in Ghostty. The active source tree is now the Zig port: no Blood source files
> remain (the old implementation is preserved in git history). **The Crimson name, pixel-art logo,
> color identity, shortcuts, and configuration UX all stay the same.**

Crimson's current Zig tree implements the CLI, PTY session, terminal emulator, input encoding,
cell-grid renderer, selection, search, hyperlinks, tabs, session restore, theme/config system,
embedded `crimson-config` selector, tests, and a native SDL2/FreeType/Vulkan host. External
dependencies are system libraries linked through C ABIs (SDL2, FreeType, libvulkan, zlib) and the
GPU shader programs in `shaders/` (compiled to SPIR-V data in `src/shaders.zig`). There is **no
C or Objective-C application source in this repository**; Zig calls the system headers directly
through a small `src/c.h` FFI import and uses hand-maintained Vulkan ABI declarations.

Default theme: **warm blush ink on a near-black ground** — readable `#F3E5E9` text on `#0E0A0B`
(16.1:1, WCAG AAA), crimson accent `#F43F5E` for prompts/cursor/selection, and contrast-tuned ANSI
colors. Sixteen palettes pair **Dark/Light** modes with eight schemes (**Crimson, Rosewood, Ember,
Ocean, Evergreen, Amethyst, Cobalt, Graphite**) and are selected with the embedded
`crimson-config` selector.

![Crimson showcase rendered by the Zig Vulkan host](docs/crimson-showcase.png)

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
SDL2 events ──▶ src/app.zig: handleKey / handleText / mouse handlers
                 └─ src/vt.zig: encodeKey / encodeMouse / encodePaste ──▶ PTY master
                                                                             │
PTY reader thread ──▶ ChunkQueue (spinlock) ──▶ SDL_PushEvent wake ──▶ src/app.zig
                 └─ vt.Terminal.feed(chunk) + takeReplies ──▶ PTY replies
                      └─ buildCellsInto: 4 u32 words per cell [codepoint, fg, bg, flags]
                           └─ src/host.zig: FreeType glyph atlas + triangle-list vertex builder
                                └─ src/vulkan.zig: libvulkan ──▶ Vulkan swapchain / offscreen capture
```

- **Terminal core in Zig.** `src/vt.zig` is the VT/xterm engine: UTF-8 text, cursor movement,
  scroll regions, primary/alternate screens, scrollback, SGR colors (16/256/truecolor), attributes,
  insert/delete/erase, OSC title/cwd/8 hyperlinks, DSR/DA/XTWINOPS/OSC color replies, bracketed
  paste, focus/mouse modes and key encoding.
- **Cell grid in Zig.** `src/app.zig` walks the viewport, resolves colors against the active
  Crimson palette, applies reverse/dim/selection/search/cursor states and writes four `u32` words
  per cell.
- **Host layer in Zig.** `src/host.zig` opens the SDL2 window, translates SDL events, loads
  FreeType faces, rasterizes glyphs into a 2048×512 R8 atlas with a 4096-entry cache, merges equal
  background cells into runs, builds triangles directly into mapped Vulkan vertex memory, and
  writes pure-Zig PNG captures (zlib from the system library + CRC32 in Zig).
- **Vulkan in Zig.** `src/vulkan.zig` drives libvulkan: instance/device selection, swapchain,
  render pass, descriptor sets, pipeline, R8 atlas upload, present, offscreen capture readback.
  `src/vk_types.zig` holds the Vulkan C ABI mirrors so the build needs no Vulkan headers.
- **PTY in Zig.** `src/pty.zig` uses `forkpty` with a prebuilt environment; `CRIMSON_CONTROL_FILE`
  and Crimson-only `SHELL` overrides are set only in the child environment. Each tab has a reader
  thread polling its non-blocking master fd and pushing tagged chunks to the shared queue.
- **Tabs/session/search/hyperlinks.** Tabs live in `CrApp` in `src/app.zig`; the tab strip is
  hidden for one tab and shown for 2+ tabs. Session restore stores tab working directories and
  the active index under `$CRIMSON_SESSION` or `$XDG_STATE_HOME/crimson/session`. Search is bounded
  to 2,048 matches. Ctrl+Click checks OSC 8 links then plain URLs in the row text.
- **Frame pacing.** User input bypasses the burst ceiling; PTY-driven repaints coalesce to at
  most one per 6 ms. Idle waits in `SDL_WaitEventTimeout` until the next cursor-blink or config
  poll deadline. `CRIMSON_TRACE=1` logs GPU, cell metrics, batches and per-frame timings.

## Using it

- Type directly; printable text uses SDL text input. Named/control keys are encoded by
  `src/vt.zig` with application-cursor mode and modifier support.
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
  `mailto:` URLs using `xdg-open`.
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
  ANSI colors at 4.5:1 or better against its ground; `src/tests.zig` checks all sixteen palettes.

`crimson-config` is a built-in alias for `crimson config` (installed as a symlink by `./build.sh`,
or use a shell alias), **confined to Crimson**: typing `crimson-config` in a Crimson terminal
switches the existing window to the Zig-rendered selector (centered over the current grid, title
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

Requirements: Zig **0.17.1+** on `PATH`, SDL2, FreeType, libvulkan, zlib, and the usual C
toolchain headers for those libraries. On Fedora/KDE the packages are typically `SDL2-devel`,
`freetype-devel`, `vulkan-loader-devel`, `zlib-devel`.

```sh
zig build                         # debug build in zig-out/bin/crimson
zig build test                    # unit tests (9 cases)
zig build -Doptimize=ReleaseSafe  # optimized safe build
./build.sh                        # build and install ~/.local/bin/crimson + crimson-config alias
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

## Status: early rewrite, honest notes

- **Blood is pre-alpha and too niche; that is why Crimson moved to Zig.** The old Blood
  implementation has been removed from the active tree and remains in git history. Blood changes
  without backward compatibility before 1.0 and has a tiny ecosystem; it was not a sustainable
  base for a terminal.
- **Zig is still early too (0.17.x, pre-1.0) — but more mature.** Crimson pins `0.17.1` in
  `build.zig.zon`. Zig still has breaking releases; upgrade deliberately and never track `master`.
  The payoff is fast compile/build iteration, explicit allocator control, no GC/runtime, clean C
  ABI and cross-compilation, and a real production terminal precedent (Ghostty).
- **Crimson is a rewrite in progress.** The Linux Vulkan host, PTY session, terminal emulation,
  tabs, search, hyperlinks, session restore, config selector, live config reload and tests are
  working here. Expect rough edges and report bugs.
- **Only Linux Vulkan is run-verified in the Zig port.** The macOS Metal and Windows Direct3D 12
  backends were present in the previous Blood implementation but have **not yet been ported to
  Zig**; the Zig tree currently builds and runs the native Vulkan host on Linux. Those backends
  are planned follow-up work.
- **What is checked here:** `zig build`, `zig build test` (9 cases: all 16 theme contrast checks,
  config parse/serialize, option tables, VT parsing/SGR/queries/alt-screen/search/resize, key
  encoding, command-buffer interception, config session keyboard/mouse save/reset, session parse,
  and an offscreen Vulkan render + PNG smoke test), `./build.sh`, offscreen `--screenshot` renders,
  `crimson-config` headless rendering, hidden-window PTY exit, shell selection, window size,
  config-file hot reload, `crimson-config reload` via the control file, control-file overlay
  opening, tab/session restore, and fullscreen regression (`ok=1` frames only).

## Backends

| Platform | API | Implementation | Status |
|---|---|---|---|
| Linux | **Vulkan** 1.1 (libvulkan, SDL2 `VkSurfaceKHR`) | `src/vulkan.zig`, `src/vk_types.zig` | Built and verified here (NVIDIA GTX 1660 SUPER, driver 620.85) |
| macOS | **Metal** | not yet ported to Zig | Planned follow-up |
| Windows | **Direct3D 12** | not yet ported to Zig | Planned follow-up |

Shared host code (`src/host.zig`) handles SDL2 window/input/clipboard, FreeType rasterization into
the glyph atlas, quad building and PNG capture. GPU shaders live in `shaders/`; regenerate
`src/shaders.zig` with `tools/gen-vulkan-shaders.sh` (needs `glslc`).

## Source layout

| File | Role |
|---|---|
| `src/main.zig` | Entry dispatch: `crimson-config` / `crimson config` vs terminal CLI |
| `src/app.zig` | CLI args, demo text, PTY reader queue, tabs/session/search/hyperlinks, input handling, cell grid, screenshot + interactive loops |
| `src/vt.zig` | Zig VT/xterm emulator: screens, scrollback, parser, SGR, OSC/DCS, replies, input/mouse/paste encoders |
| `src/pty.zig` | POSIX `forkpty` spawn, shell resolution, child env overlay, resize/write/close |
| `src/host.zig` | SDL2 window/events/clipboard, FreeType glyph atlas/cache, vertex builder, PNG writer, wake event |
| `src/vulkan.zig` | Vulkan instance/device/swapchain/pipeline/atlas/render/capture backend |
| `src/vk_types.zig` | Vulkan C ABI structs/constants for the Zig backend |
| `src/shaders.zig` | Embedded SPIR-V vertex/fragment shader words |
| `src/config.zig` | Config path/load/save, embedded two-page `CfgSession` UI, keyboard/mouse handlers, headless config CLI |
| `src/theme.zig` | Modes/schemes/shell/window/scrollback tables, 16 palettes, contrast math, config text parse/format |
| `src/session.zig` | Tab cwd/active-index persistence (`session.zig` format: `active=` + `tab=` lines) |
| `src/util.zig` | Small libc-based helpers: env, files, dirs, clock, URI opener |
| `src/c.h` | System C header wrapper translated to the Zig `c` module at build time (FFI declarations only) |
| `src/tests.zig` | Unit/integration tests run by `zig build test` |
| `shaders/` | GLSL shader sources (`terminal.vert`, `terminal.frag`) |
| `tools/gen-vulkan-shaders.sh` | Regenerates `src/shaders.zig` from GLSL with `glslc` |
| `assets/`, `packaging/`, `docs/` | Pixel-art logo, desktop entry, screenshots |
