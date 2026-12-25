# Crimson — working notes

A GPU terminal written entirely in Blood (`namespace crimson`). Emulation is the first-party
pure-Blood `pkg/vt`; the PTY is `pkg/pty`; the host layer (SDL2 window/events/clipboard, FreeType
glyph atlas, quad builder, PNG writer, and the Vulkan/Metal/D3D12 GPU backends) is Blood in
`host*.blood` with no C/Objective-C source in the repository. External boundaries are SDL2,
FreeType, libvulkan/libc/Windows system DLLs (FFI), and GPU shader programs (GLSL compiled to
SPIR-V data in `host_shaders.blood`; MSL/HLSL embedded as Blood strings and compiled at launch).

## Build and verify

```sh
export PATH="$HOME/.blood/bin:$PATH"
blood check
blood test
blood lint                         # ignore findings from external pkg caches; our files must be clean
./build.sh                         # builds bin/crimson; installs ~/.local/bin/crimson + crimson-config symlink alias
```

Toolchain: `package.blood` pins `toolchain: "0.0.23"`; install/switch with
`blood toolchain install 0.0.23` and `blood toolchain default 0.0.23`. Locked packages live in
`~/.cache/blood/v1/pkgs` (`$BLOOD_PKG_CACHE`), workspace stores in `~/.cache/blood/v1/ws`;
ignore stale repo-local `.blood/` directories. Linux deps: clang, `sdl2`, a Vulkan driver +
loader, `freetype2`. No zlib headers and no Vulkan headers are needed at build time (PNG deflate
is `std.compress`, ABI mirrors live in `host_vk_types.blood` / `host_d12_types.blood`).
Screenshots (offscreen Vulkan render, no window needed):

```sh
./bin/crimson --screenshot /tmp/showcase.png
./bin/crimson --screenshot /tmp/shell.png --cmd "printf 'hello\n'"
CRIMSON_TRACE=1 ./bin/crimson --cmd 'echo hi'   # gpu, cell metrics, batches, frame timings
./bin/crimson config --screenshot /tmp/config.png --mode light --scheme ocean
CRIMSON_CONFIG=/tmp/cfg ./bin/crimson config      # interactive selector; saves on change
# after ./build.sh: crimson-config (alias) and crimson config work from anywhere on PATH
# headless hidden-window checks (no visible window):
CRIMSON_TEST_HIDDEN=1 timeout 6 ./bin/crimson --cmd 'sleep 0.3; exit'   # exits 0, no visible window
CRIMSON_TEST_HIDDEN=1 CRIMSON_CONFIG=/tmp/cfg ./bin/crimson --cmd 'sleep 2; exit'  # edit /tmp/cfg mid-run -> hot reload
```

Cross-target lowering checks (no SDK needed; catches syntax/codegen drift in the macOS/Windows
backends without running them):

```sh
blood build crimson.main --target macos-arm64 --emit ir -o /tmp/crimson-mac
blood build crimson.main --target windows-x64 --emit ir -o /tmp/crimson-win
```

## Blood rules (see SKILL.md in this directory)

- `let` is mutable (no `let mut`), `Option`/`Result` as `.Some`/`.None`/`.Ok`/`.Err`, failures via
  `try { f()? } catch { E { .. } => ... }`, `priv` for internal items, `pub` for exported ones.
- `//` and `///` comments only; no block comments. `mut` parameters are declared `mut x: T` and
  called with `mut x`; ownership is `move x: T` / `f(move x)`.
- Extern services take `mut struct` by pointer, `mut scalar` as out pointers and `u64` raw
  addresses for handles/pointers. `std.Unsafe` is provided only at root `main` and in tests; host
  functions that dereference raw pointers must list `needs { std.Unsafe, ... }`.
- `@indirect` services (`Mac`, `D12`) are provided in a nested `provide { Mac, D12 }` inside the
  root `provide { ..., std.Unsafe }` block; `HostMetal`/`HostD3d12` use typed `@indirect` wrappers
  for `objc_msgSend` and COM vtable calls.
- Platform GPU selection lives in `host_gpu_*` in `host.blood`, branching on `std.os.target()`.
  Every `needs` row for functions that call `host_gpu_*` must include `Vk, Mac, D12` (and `Sdl`,
  `Crt`, `std.Unsafe` as needed); the Linux build prunes the other backends at link time.
- POSIX-only `std.os.Libc.poll/read/write` calls in `main.blood`/`worker.blood` sit in target
  branches/helpers that early-return on Windows; Windows uses `pkg/pty`'s ConPTY API plus
  `PeekNamedPipe`/`ReadFile` in `worker.blood` (`WinPty` service in `host_ffi.blood`).
  `pty.EnvPolicy.Overlay` is a struct variant since Blood 0.0.23 (`Overlay { set: ..., unset: ... }`).
- C ABI records: borrowed `@repr(C)` structs cross as pointers, `move s: S` crosses by value
  (e.g. Metal's `MTLClearColor`/`MTLRegion` `@indirect` wrappers use `move`).
- Keep `theme.blood` pure data/math (palettes, contrast, config text parse/format) and cover
  changes in `theme_tests.blood`; file/env persistence and the graphical selector live in
  `config.blood`. Pure host helpers (PNG CRC, key/mod mapping, GPU ABI struct sizes) are covered
  in `host_tests.blood`.
- `assets/crimson-logo.png` is the canonical pixel-art logo (identical render to the SVG);
  `packaging/crimson.desktop` uses `Icon=crimson-logo`, and `build.sh` installs the hicolor
  PNG/SVG icon files and desktop entry locally. Do not revert to the old circular icon or
  `Icon=crimson` cache alias.
- Shortcuts are part of the UI contract: Ctrl+Shift+T new tab, Ctrl+Shift+W close tab,
  Ctrl+Tab / Ctrl+Shift+Tab cycle tabs, Ctrl+Shift+F search, Ctrl+Shift+C/V copy/paste,
  Ctrl+Click hyperlinks, F11 fullscreen, Shift+PageUp/PageDown scroll, `crimson-config` embedded
  selector, `exit` closes. Keep README's Keyboard shortcuts table and `cr_usage` in sync. The tab
  bar is hidden with one tab (`CrApp.tab_bar_rows == 0`) and shown with 2+
  tabs via `cr_app_sync_tab_bar`, which resizes every tab PTY.
- `crimson-config` is an alias for `crimson config`, handled inside the same pure-Blood binary
  by `argv[0]` (so a shell alias `crimson-config='crimson config'` also works). `build.sh` installs
  `~/.local/bin/crimson` and a `crimson-config -> crimson` symlink there; never put symlinks in
  the project tree because the Blood package loader rejects them.
- `CrConfig` holds mode/scheme/shell/blink/scrollback/cols/rows; `cr_config_text`/`cr_config_parse`
  own the file format (unknown/invalid values keep defaults) and `CrShell` + option tables live in
  `theme.blood`. The shell paths are resolved at spawn in `main.blood`.
- Theme contrast is a requirement, not decoration: body ink must stay far above WCAG AAA and every
  palette's cursor/link/chromatic ANSI colors >= 4.5:1 against its ground (tested for all 16
  mode×scheme palettes). Running windows poll the config file every 500 ms and hot-reload every
  setting via `cr_apply_config_live`; `--mode`/`--scheme` override it for one run. In-window
  changes apply instantly, and `crimson-config reload` forces an immediate reread.
- `exit`/PTY EOF closes the Crimson window automatically after presenting the final frame; do not
  reintroduce an "press Enter to close" wait. Typing `crimson-config`/`crimson config` in the
  terminal is intercepted by the command buffer and opens the embedded config overlay in the same
  window (no new process/window).
- Memory/perf invariants: scrollback is 2,000 lines, glyph atlas 2048x512, glyph cache 4,096
  entries, PTY batch initial buffer 4 KiB, shared single PTY worker for up to 8 tabs, 150 ms
  worker poll timeout, 500 ms config poll, cold scrollback compression + `std.mem.trim_heap` on a
  5 s maintenance tick. Keep the config overlay/hot-reload allocation-light. Use
  `CRIMSON_TEST_HIDDEN=1` for any UI/PTY integration checks; never pull test windows into the live
  desktop session. Headless hooks: `CRIMSON_TEST_EXIT_MS` (quit after N ms), `CRIMSON_SESSION`,
  `CRIMSON_NO_SESSION=1`, `CRIMSON_TEST_FULLSCREEN_MS=...`.
- `crimson-config` is confined to Crimson: typing it in a Crimson terminal opens the embedded
  selector; `cr_run_config` refuses any interactive invocation outside Crimson (exit 2).
  Crimson exports `CRIMSON_CONTROL_FILE` to its child shells; if `crimson-config` is executed as a
  subprocess inside Crimson (for example after Tab completion or a shell alias), it writes that
  request file (`open`) and returns 0, and the running Crimson loop opens the embedded overlay.
  `crimson-config reload` (or `crimson config reload`) writes `reload` to the same request file;
  the Crimson loop re-reads the saved config and calls `cr_apply_config_live` immediately. Direct
  typing of either command is intercepted by the command buffer. Other terminals lack the env var
  and still get exit 2. `--screenshot` is the sole headless dev/test path. The embedded selector
  has two pages (Tab switches): Appearance (mode/schemes/preview) and Terminal (shell
  Auto/Bash/Zsh/Fish/Sh, cursor blink, scrollback 500/1000/2000/5000, base window
  84x29/100x30/120x34). Saving an embedded change applies it live to the current window
  (`cr_apply_config_live`: palette, blink, scrollback limit and SDL window size) and other windows
  hot-reload from the config file within 500 ms. Config must affect only Crimson:
  `cr_resolve_shell` chooses the shell for Crimson-spawned tabs and sets `SHELL` only in that
  child's env; never call `chsh` or touch login-shell files. Shell selection applies to new tabs;
  appearance, blink, scrollback and window size apply live.
- Tabs/session/search/hyperlinks: tabs live in `CrTab` inside `CrApp` (`active` index, tab bar row
  0, search per tab). Keep one shared worker and tag chunks with a 4-byte tab id; worker commands
  are 17 bytes (kind, tab, fd, win). Session restore only runs for plain shell sessions (skipped
  for `--cmd`, `--dir`, `CRIMSON_NO_SESSION`); cwd comes from OSC 7 via `cr_clean_cwd`. Search is
  bounded to 2,048 matches. Hyperlinks: Ctrl+Click checks OSC 8 via `hyperlink_at` then plain
  URLs in `row_text`; mouse button events carry modifier bits at `base+5`.
- After `term.feed`/`resize`, always call `cr_drain_replies`: `pkg/vt` queues `vt.Event.Reply`
  bytes for terminal queries (DA1, DSR, OSC color, kitty keyboard, ...); dropping them makes fish
  and bash hang at startup waiting for a terminal response.

## Host layout

- `main.blood`: CLI, cell-grid builder (`cr_build_cells` → 4 u32 words per cell), input, frames.
  Talks to `NativeHost` (`host.blood`) and `HostWake` (`HostWakeLive` layer).
- `config.blood`: config path/load/save (`CRIMSON_CONFIG` → XDG → HOME/profile), embedded
  (`CrCfgSession`, rendered centered in the current terminal grid) `crimson-config` /
  `crimson config` cell-grid UI, keyboard/mouse handlers, auto-save and headless `--screenshot`
  renderer. Interactive invocation outside Crimson is refused.
- `session.blood`: `CrSession` tab cwd/active-index file (`CRIMSON_SESSION` →
  XDG_STATE_HOME/HOME `.local/state/crimson/session`), parse/serialize/load/save.
- `theme.blood`: `CrMode`/`CrScheme`/`CrConfig`, 16 palettes (`theme_for`), WCAG luminance/contrast
  helpers, config text parse/format, `CrRgb` packing/mixing, xterm-256 resolution.
- `worker.blood`: one shared background PTY worker for up to 8 tabs; POSIX `poll(2)` over all
  fds or Windows ConPTY handle loop; tagged chunks + 17-byte add/remove commands; calls
  `HostWake.wake()` (SDL_PushEvent via a stateless shareable layer, safe from the worker thread).
- `host_ffi.blood`: extern services `Crt`, `Sdl`, `Ft`, `WinPty`, SDL/FreeType constants and
  FreeType LP64 offsets, raw-memory helpers (`raw_alloc`, `raw_copy`, `raw_u64`, ...).
- `host.blood`: `NativeHost` — SDL2 window/events/clipboard, FreeType atlas + glyph cache, vertex
  builder (direct mapped Vulkan memory on Linux, CPU buffer for Metal/D3D12 upload), pure-Blood PNG
  writer (CRC32 + `std.compress.deflate.deflate_zlib`), `host_gpu_*` backend dispatch,
  `HostWakeLive` layer.
- `host_vk.blood`: extern service `Vk` (libvulkan entry points), `HostVk` — instance/device,
  swapchain, render pass, pipeline, R8 atlas upload, present, offscreen capture, shutdown.
- `host_metal.blood`: extern service `Mac` (ObjC runtime + `@indirect` msgSend), `HostMetal` —
  SDL Metal view/layer, embedded MSL library, pipeline, atlas replaceRegion, render/blit capture.
- `host_d3d12.blood`: extern service `D12` (D3D12/DXGI/kernel32 entry points + `@indirect` COM
  wrappers), `HostD3d12` — device/queue/allocator/list/fence, DXGI flip swapchain, root signature,
  embedded-HLSL PSO, SRV/RTV heaps, barriers, present and capture readback.
- `host_vk_types.blood`: generated Vulkan ABI structs/constants (`tools/gen-vk-types.py`).
- `host_d12_types.blood`: generated D3D12/DXGI ABI structs/constants/GUIDs (`tools/gen-d12-types.py`
  from the Wine d3d12/dxgi headers).
- `host_shaders.blood`: generated SPIR-V `u32` arrays (`tools/gen-vulkan-shaders.sh` from
  `shaders/terminal.{vert,frag}` with `glslc`).
- `blood-lint.json`: allows `large_copy_struct` for generated Vulkan/D3D12 POD descriptors.
- Cell flag/event constants live in `main.blood`; `host.blood` uses them directly (single package
  namespace), and event wire values match `CR_EV_*`.
- Fullscreen/resize safety (Vulkan): rebuild the swapchain *before* acquiring when the drawable
  extent differs from `s.extent_w/h` (vkDeviceWaitIdle first; oldSwapchain chaining; keep the old
  chain if creation fails). Treat VK_NOT_READY/VK_TIMEOUT from vkAcquireNextImageKHR as "skip this
  frame", and never destroy the swapchain inside present. Regression check:
  `CRIMSON_TEST_FULLSCREEN_MS=600 CRIMSON_TRACE=1 ./bin/crimson --cmd 'sleep 8'` must print only
  `ok=1` frames and no crash.
- Honesty: the README "Status: experimental" section must keep saying Blood is pre-alpha, that
  Crimson is a newly written terminal in a new language, that the Linux Vulkan host is the
  run-verified backend, and that the macOS Metal / Windows D3D12 Blood ports are cross-target
  IR-checked but not run or verified on those platforms.
