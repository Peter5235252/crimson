# Crimson — working notes

A GPU terminal rewritten from the ground up in **Rust**. Crimson went through a **three-stage
rewrite: Anomaly's Blood → Zig → Rust**. Both Blood and Zig are pre-1.0 (Blood is too niche/early;
Zig is more mature but still 0.x with breaking releases), which is why the active tree is now the
stage-three Rust rewrite. Old Anomaly's Blood and Zig code exists only in git history.
**Crimson branding — name, logo, theme, shortcuts, config UX — stays.** No `.blood` or `.zig`
source remains.

## Build and verify

```sh
cargo build                       # debug -> target/debug/crimson
cargo test                        # 9 tests (unit + offscreen Vulkan/PNG smoke)
cargo clippy --all-targets -- -D warnings
cargo build --release --locked    # optimized release
./build.sh                        # release build + installs ~/.local/bin/crimson + crimson-config symlink
cargo check --target aarch64-apple-darwin   # macOS Metal backend compile check
cargo check --target x86_64-pc-windows-gnu  # Windows D3D12 + ConPTY compile check
```

Toolchain: Rust **1.100.1** pinned in `rust-toolchain.toml`; cross targets installed with
`rustup target add aarch64-apple-darwin x86_64-pc-windows-gnu`. Linux deps: SDL2, FreeType,
libvulkan, zlib, libc headers. Cargo dependency is just `libc` on non-Windows targets. No build.rs,
no bindgen, no proc-macro-heavy crates: FFI is checked-in minimal declarations in `src/ffi.rs`,
`src/vk_types.rs`, `src/d12_types.rs`. Shaders: `tools/gen-vulkan-shaders.sh` regenerates
`src/shaders.rs` from `shaders/`.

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

## Rust conventions in this repo

- Safe Rust by default, with `#[forbid(unsafe_code)]` on the pure modules (`app`, `config`, `vt`,
  `theme`, `session`, `util`, `vk_types`, `d12_types`, `shaders`) and
  `#![deny(unsafe_op_in_unsafe_fn)]` crate-wide. All `unsafe` is confined to the FFI/platform
  boundary: `src/ffi.rs` (SDL2/FreeType/zlib extern declarations), `src/host.rs` (FFI calls),
  `src/pty.rs` (libc POSIX PTY + Win32 ConPTY), and `src/gpu/{vulkan,metal,d3d12}.rs`. Do not add
  unsafe to the safe modules; keep new FFI code inside the boundary files.
- Current safety audit (keep README in sync if this changes): 122 `unsafe` blocks, 3 unsafe helper
  functions, 14 `unsafe extern` declaration blocks — all in those six files; zero unsafe in the
  terminal core/config/theme/session/app loop. Verify with `rg -n '\bunsafe\b' src` and by checking
  the `#[forbid(unsafe_code)]` module list in `src/lib.rs`.
- Modules are `src/*.rs` with relative `crate::` imports. `src/lib.rs` exposes the modules; tests
  live in `src/tests.rs` (`cargo test`). The binary is a thin `src/main.rs` dispatching into
  `config::run_config_cli` or `app::run_cli`.
- FFI: SDL2/FreeType/zlib come from `src/ffi.rs`; Vulkan from `src/gpu/vulkan.rs` + generated-style
  mirrors in `src/vk_types.rs`; Metal uses `objc_msgSend` through `dlsym` in `src/gpu/metal.rs`;
  D3D12 uses COM vtable function pointers in `src/gpu/d3d12.rs` with `src/d12_types.rs`.
  `#[cfg(target_os = ...)]` selects backend type via `gpu::HostGpu`.
- `Host` (`src/host.rs`) holds the SDL window, FreeType faces/atlas/cache, vertex buffer and
  active GPU backend. On Linux vertices go to Vulkan mapped memory; on macOS/Windows a CPU `Vec<u8>`
  vertex buffer is passed to `present`.
- Keep `src/theme.rs` pure data/math (palettes, contrast, config text parse/format, option tables).
  Config UI/session is `src/config.rs`; config path resolution: `$CRIMSON_CONFIG` →
  `$XDG_CONFIG_HOME/crimson/config` → `~/.config/crimson/config`.
- `assets/crimson-logo.png` is the canonical pixel-art logo; `packaging/crimson.desktop` uses
  `Icon=crimson-logo`; `build.sh` installs hicolor PNG/SVG icons and desktop entry. Keep the old
  circular icon/`Icon=crimson` cache alias out.
- Shortcuts are part of the UI contract: Ctrl+Shift+T new tab, Ctrl+Shift+W close tab,
  Ctrl+Tab / Ctrl+Shift+Tab cycle tabs, Ctrl+Shift+F search, Ctrl+Shift+C/V copy/paste,
  Ctrl+Click hyperlinks, F11 fullscreen, Shift+PageUp/PageDown scroll, `crimson-config` embedded
  selector, `exit` closes. Keep README's shortcut table and `app::usage()` in sync. Tab strip is
  hidden with one tab (`App.tab_bar_rows == 0`) and shown with 2+ tabs via `App::sync_tab_bar`,
  which resizes every tab term + PTY.
- `crimson-config` is an alias for `crimson config`, handled inside the same Rust binary by
  `argv[0]` basename or a leading `config` argument. `build.sh` installs `~/.local/bin/crimson`
  and a `crimson-config -> crimson` symlink (keep project tree free of symlinks).
- `theme::Config` holds mode/scheme/shell/blink/scrollback/cols/rows; `Config::clamp()` clamps
  cols 40..300, rows 12..100 (invalid low row -> 30), scrollback 100..20000.
  `theme::config_text` / `theme::config_parse` own the `key=value` file format; unknown/invalid
  values keep defaults.
- Theme contrast is a requirement, not decoration: body ink must stay far above WCAG AAA and every
  palette's cursor/link/chromatic ANSI colors >= 4.5:1 against its ground (tested for all 16
  mode×scheme palettes). Running windows poll config every 500 ms and hot-reload via
  `App::apply_config_live`; `--mode`/`--scheme` override for one run. In-window changes apply
  instantly and `crimson-config reload` forces an immediate reread.
- `exit`/PTY EOF closes Crimson automatically after presenting the final frame; do not reintroduce
  an "press Enter to close" wait. Typing `crimson-config` / `crimson config` is intercepted by the
  command buffer (`cmd_config_action`) and opens the embedded overlay in the same window;
  `crimson-config reload` / `crimson config reload` intercepts as action 2 and reloads.
- Memory/perf invariants: scrollback default 2,000 lines (configurable 500..5000), glyph atlas
  2048×512, glyph cache 4,096 entries, up to 8 tabs, one reader thread per tab polling its handle
  with 150 ms timeout, 6 ms frame coalescing, 500 ms config poll. Keep the config overlay/hot-reload
  allocation-light.
- `crimson-config` is confined to Crimson: typing it in Crimson opens the selector; external
  interactive invocation exits 2. Crimson exports `CRIMSON_CONTROL_FILE` to child shells; a
  `crimson-config` child writes `open` or `reload` to that file and exits 0, and the running
  Crimson loop consumes it (removing the file) and opens the overlay or reloads config. Other
  terminals lack the env var and get exit 2. `--screenshot` is the only headless dev/test path.
  The embedded selector has two pages (Tab switches): Appearance (mode/schemes/preview) and
  Terminal (shell Auto/Bash/Zsh/Fish/Sh, cursor blink, scrollback 500/1000/2000/5000, base window
  84x29/100x30/120x34). Config must affect only Crimson: `pty::resolve_shell` chooses the shell for
  Crimson-spawned tabs and sets `SHELL` only in that child's env; never call `chsh` or touch
  login-shell files. Shell selection applies to new tabs; appearance, blink, scrollback and window
  size apply live (`App::apply_config_live` resizes the SDL window only when configured cols/rows
  changed).
- Tabs/session/search/hyperlinks: tabs live in `Tab` inside `App` (`src/app.rs`); max 8; reader
  chunks carry a 4-byte tab id through the shared `Mutex<VecDeque<Chunk>>`; session restore stores
  `active=` + `tab=` lines (max 8) and is skipped for `--cmd`, `--dir`, `CRIMSON_NO_SESSION`; cwd
  comes from OSC 7 via `clean_cwd`. Search is bounded to 2,048 matches. Hyperlinks: Ctrl+Click
  checks OSC 8 then plain URLs in row text. Always drain terminal replies after feed/resize and
  write them back to the PTY (`drain_tab_static`), or fish/bash hang waiting for DA/DSR responses.
- PTY: POSIX uses `libc::forkpty` with prebuilt CString argv/envp; Windows uses ConPTY in
  `pty::win_conpty` (pipes, `CreatePseudoConsole`, `InitializeProcThreadAttributeList`/
  `UpdateProcThreadAttribute`, suspended `CreateProcessW` + job object, `ResizePseudoConsole`,
  `ClosePseudoConsole`). macOS forkpty has a `*mut winsize` signature; keep the cfg-specific call.
- Honesty: README must state Crimson went through a three-stage rewrite — Anomaly's Blood → Zig →
  Rust — and that it is now rewritten in Rust because both Blood and Zig are pre-1.0 (Blood
  niche/early; Zig still early). It must also state that Crimson branding stays, that Linux Vulkan
  and POSIX PTY are run-verified, and that macOS Metal / Windows D3D12 + ConPTY are compile-checked
  with `cargo check --target` but not run-verified here.

## Layout

- `src/main.rs`: entry dispatch (`crimson-config` argv0, `config` subcommand, terminal).
- `src/app.rs`: CLI/demo, chunk queue + reader threads, `Tab`/`App`, `apply_config_live`, cell
  builder, titles/session/search/links/clipboard, input handlers, screenshot + interactive loops,
  fullscreen/resize/tabs/config reload handling.
- `src/vt.rs`: `Terminal`, `Screen`/`Row`/`Cell`, parser state machine, SGR/CSI/OSC, alternate
  screen, scrollback, search, hyperlinks, replies, key/mouse/paste encoders.
- `src/pty.rs`: POSIX `forkpty` + `resolve_shell`, nonblocking read/wait helpers, Windows ConPTY.
- `src/host.rs`: `Host` SDL2 window/events/clipboard, FreeType faces/atlas/cache, vertex builder,
  PNG save, `Host::wake()` via SDL user event. Event constants `EV_*`, cell flags `F_*`.
- `src/gpu/{mod,vulkan,metal,d3d12}.rs` + `src/vk_types.rs` + `src/d12_types.rs` + `src/shaders.rs`.
- `src/config.rs`: config path/load/save, `CfgSession` (two-page 84×29 cell-grid UI + key/mouse),
  runtime `control_path`/`control_take`, `run_config_cli`/`run_screenshot`.
- `src/theme.rs`: theme/config data, 16 palettes, config text parse/format, option tables.
- `src/session.rs`: session parse/serialize/load/save.
- `src/util.rs`: env, file read/write, paths, clock, sleep, trace/out/err, open_uri.
- `src/ffi.rs`: minimal SDL2/FreeType/zlib FFI declarations.
- `src/tests.rs`: test suite (`cargo test`).
- `shaders/`, `tools/gen-vulkan-shaders.sh`, `assets/`, `packaging/`, `docs/`.
