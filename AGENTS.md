# Crimson — working notes

A GPU terminal rewritten from the ground up in **Zig**. The previous Blood implementation was
removed from the active tree because Blood is too niche and too early; Zig (currently 0.17.1,
still pre-1.0) is more mature, fast to build, allocator-explicit and has direct production
terminal precedent (Ghostty). **Crimson branding — name, logo, theme, shortcuts, config UX —
stays.** No `.blood` source remains; old code is in git history.

## Build and verify

```sh
zig build                         # debug build -> zig-out/bin/crimson
zig build test                    # 9 tests (unit + offscreen Vulkan/PNG smoke)
zig build -Doptimize=ReleaseSafe  # optimized safe build
./build.sh                        # ReleaseSafe + installs ~/.local/bin/crimson + crimson-config symlink
```

Toolchain: Zig **0.17.1** (installed locally at `~/.local/bin/zig`, under
`~/.local/share/zig/zig-x86_64-linux-0.17.1`). Linux deps: SDL2, FreeType, libvulkan, zlib, libc
headers. `src/c.h` is translated by `build.zig` via `addTranslateC` into the module imported as
`@import("c")`; Zig 0.17 has no `@cImport`, so keep FFI declarations in `src/c.h` and import the
`c` module. `src/vk_types.zig` holds the Vulkan ABI mirrors (no Vulkan headers needed).
Shaders: `tools/gen-vulkan-shaders.sh` regenerates `src/shaders.zig` from `shaders/`.

Headless checks (never pull test windows into the live desktop session):

```sh
./bin/crimson --screenshot /tmp/showcase.png
./bin/crimson --screenshot /tmp/shell.png --cmd "printf 'hello\n'"
./bin/crimson config --screenshot /tmp/config.png --page terminal --mode dark --scheme crimson
CRIMSON_TRACE=1 ./bin/crimson --cmd 'echo hi'
CRIMSON_TEST_HIDDEN=1 timeout 8 ./bin/crimson --cmd 'sleep 0.3; exit'
CRIMSON_TEST_HIDDEN=1 CRIMSON_CONFIG=/tmp/cfg ./bin/crimson --cmd 'sleep 2; exit'  # edit /tmp/cfg -> hot reload
CRIMSON_TEST_HIDDEN=1 CRIMSON_TEST_FULLSCREEN_MS=400 CRIMSON_TRACE=1 ./bin/crimson --cmd 'sleep 1.3; exit'
```

Hidden hooks: `CRIMSON_TEST_HIDDEN`, `CRIMSON_TEST_EXIT_MS`, `CRIMSON_TEST_FULLSCREEN_MS`,
`CRIMSON_NO_SESSION`, `CRIMSON_SESSION`, `CRIMSON_CONFIG`, `CRIMSON_CONTROL_FILE`, `CRIMSON_TRACE`.

## Zig conventions in this repo

- Zig 0.17 idioms changed from older Zig: `std.ArrayList(T)` is unmanaged (`var list: std.ArrayList(T) = .empty;`
  then `append(gpa, item)`, `deinit(gpa)`); `std.meta.fields` is gone, use
  `@typeInfo(T).@"enum".field_names` (or `field_names/field_types`); array repeat uses `@splat` not
  `**`; `std.fs.File`/`std.time` high-level APIs are not used here — use libc via `c` and `src/util.zig`.
- All modules use explicit `std.mem.Allocator` (`gpa` from `main(init: std.process.Init)`).
  Free allocated titles/cwd/search matches/replies; tests use `std.testing.allocator` (leak-checked).
- Relative imports use file names: `@import("theme.zig")`, `@import("vt.zig")`, etc. The only module
  import is `@import("c")` (translated from `src/c.h`).
- FFI: libc/POSIX/SDL2/FreeType/zlib come from `c`; Vulkan functions are `extern fn` declarations
  in `src/vulkan.zig`, structs/constants in `src/vk_types.zig`. All C ABI structs use `extern struct`.
- Main entry is `pub fn main(init: std.process.Init) u8`; collect CLI slices from
  `init.minimal.args.vector`. Use `src/util.zig` for env/files/clock/trace output.
- Keep `src/theme.zig` pure data/math (palettes, contrast, config parse/format, option tables) and
  cover changes in `src/tests.zig`. Config UI/session lives in `src/config.zig`; terminal config
  path resolution: `$CRIMSON_CONFIG` → `$XDG_CONFIG_HOME/crimson/config` → `~/.config/crimson/config`.
- `assets/crimson-logo.png` is the canonical pixel-art logo; `packaging/crimson.desktop` uses
  `Icon=crimson-logo`; `build.sh` installs hicolor PNG/SVG icons and desktop entry. Keep the old
  circular icon/`Icon=crimson` cache alias out.
- Shortcuts are part of the UI contract: Ctrl+Shift+T new tab, Ctrl+Shift+W close tab,
  Ctrl+Tab / Ctrl+Shift+Tab cycle tabs, Ctrl+Shift+F search, Ctrl+Shift+C/V copy/paste,
  Ctrl+Click hyperlinks, F11 fullscreen, Shift+PageUp/PageDown scroll, `crimson-config` embedded
  selector, `exit` closes. Keep README's shortcut table and `app.usage()` in sync. Tab strip is
  hidden with one tab (`App.tab_bar_rows == 0`) and shown with 2+ tabs via `syncTabBar`, which
  resizes every tab term + PTY.
- `crimson-config` is an alias for `crimson config`, handled inside the same Zig binary by
  `argv[0]` basename or a leading `config` argument. `build.sh` installs `~/.local/bin/crimson`
  and a `crimson-config -> crimson` symlink (keep project tree free of symlinks).
- `theme.Config` holds mode/scheme/shell/blink/scrollback/cols/rows; `Config.clamp()` clamps
  cols 40..300, rows 12..100 (invalid low row -> 30), scrollback 100..20000. `theme.configTextAlloc`
  / `theme.configParse` own the `key=value` file format; unknown/invalid values keep defaults.
- Theme contrast is a requirement, not decoration: body ink must stay far above WCAG AAA and every
  palette's cursor/link/chromatic ANSI colors >= 4.5:1 against its ground (tested for all 16
  mode×scheme palettes). Running windows poll config every 500 ms and hot-reload via
  `applyConfigLive`; `--mode`/`--scheme` override for one run. In-window changes apply instantly and
  `crimson-config reload` forces an immediate reread.
- `exit`/PTY EOF closes Crimson automatically after presenting the final frame; do not reintroduce
  an "press Enter to close" wait. Typing `crimson-config` / `crimson config` is intercepted by the
  command buffer (`cmdConfigAction`) and opens the embedded overlay in the same window;
  `crimson-config reload` / `crimson config reload` intercepts as action 2 and reloads.
- Memory/perf invariants: scrollback default 2,000 lines (configurable 500..5000), glyph atlas
  2048×512, glyph cache 4,096 entries, up to 8 tabs, one reader thread per tab polling its fd with
  150 ms timeout, 6 ms frame coalescing, 500 ms config poll. Keep the config overlay/hot-reload
  allocation-light.
- `crimson-config` is confined to Crimson: typing it in Crimson opens the selector; external
  interactive invocation exits 2. Crimson exports `CRIMSON_CONTROL_FILE` to child shells; a
  `crimson-config` child writes `open` or `reload` to that file and exits 0, and the running
  Crimson loop consumes it (removing the file) and opens the overlay or reloads config. Other
  terminals lack the env var and get exit 2. `--screenshot` is the only headless dev/test path.
  The embedded selector has two pages (Tab switches): Appearance (mode/schemes/preview) and
  Terminal (shell Auto/Bash/Zsh/Fish/Sh, cursor blink, scrollback 500/1000/2000/5000, base window
  84x29/100x30/120x34). Config must affect only Crimson: `pty.resolveShell` chooses the shell for
  Crimson-spawned tabs and sets `SHELL` only in that child's env; never call `chsh` or touch
  login-shell files. Shell selection applies to new tabs; appearance, blink, scrollback and window
  size apply live (`applyConfigLive` resizes the SDL window only when configured cols/rows changed).
- Tabs/session/search/hyperlinks: tabs live in `Tab` inside `App` (`src/app.zig`); max 8; worker
  chunks carry a 4-byte tab id via `ChunkQueue`; session restore stores `active=` + `tab=` lines
  (max 8) and is skipped for `--cmd`, `--dir`, `CRIMSON_NO_SESSION`; cwd comes from OSC 7 via
  `cleanCwdAlloc`. Search is bounded to 2,048 matches. Hyperlinks: Ctrl+Click checks OSC 8 then
  plain URLs in row text. Always drain terminal replies after feed/resize and write them back to
  the PTY (`drainTabReplies`), or fish/bash hang waiting for DA/DSR responses.
- Honesty: README must state Crimson is rewritten from the ground up in Zig because Blood is too
  niche/early, that Zig is still early (0.17.x) but more mature, that Crimson branding stays, that
  Linux Vulkan is the run-verified backend, and that macOS Metal / Windows D3D12 backends are not
  yet ported in this Zig tree.

## Layout

- `src/main.zig`: entry dispatch (`crimson-config` argv0, `config` subcommand, terminal).
- `src/app.zig`: CLI/demo, `ChunkQueue`, `ReaderCtx`/reader threads, `Tab`/`App`, `applyConfigLive`,
  cell builder, titles/session/search/links/clipboard, input handlers, screenshot + interactive
  loops, fullscreen/resize/tabs/config reload handling.
- `src/vt.zig`: `Terminal`, `Screen`/`Row`/`Cell`, parser state machine, SGR/CSI/OSC, alternate
  screen, scrollback, search, hyperlinks, replies, key/mouse/paste encoders.
- `src/pty.zig`: `Pty.spawn` (forkpty + prebuilt envp), `resolveShell`, write/resize/close.
- `src/host.zig`: `Host` SDL2 window/events/clipboard, FreeType faces/atlas/cache, vertex builder,
  PNG save, `Host.wake()` via SDL user event. Event constants `EV_*`, cell flags `F_*`.
- `src/vulkan.zig` + `src/vk_types.zig` + `src/shaders.zig`: Vulkan backend and SPIR-V data.
- `src/config.zig`: config path/load/save, `CfgSession` (two-page 84×29 cell-grid UI + key/mouse),
  runtime `controlPathAlloc`/`controlTake`, `runConfigCli`/`runScreenshot`.
- `src/theme.zig`: theme/config data, 16 palettes, config text parse/format, option tables.
- `src/session.zig`: session parse/serialize/load/save.
- `src/util.zig`: env, file read/write, mkdir, clock, sleep, trace/out/err, openUri.
- `src/c.h`: C header wrapper for translate-c (FFI declarations only, not compiled as C app code).
- `src/tests.zig`: test suite (`zig build test`).
- `shaders/`, `tools/gen-vulkan-shaders.sh`, `assets/`, `packaging/`, `docs/`.
