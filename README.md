# Crimson

**A GPU-accelerated, zero-GC terminal written in [Blood](https://github.com/anomalyco/blood) — Anomaly's systems programming language.**

![Written in Blood](https://img.shields.io/badge/written%20in-Anomaly%27s%20Blood-DC143C?style=for-the-badge)

Every line of Crimson is Blood: the app, the PTY reader thread, the event loop, the theme, and the
tests. It is built directly on Anomaly's first-party Blood packages (`pkg/ui`, `pkg/vt`,
`pkg/ui/terminal`, `pkg/pty`), with no Rust, C++, or other host application code.

Default theme: **crimson ink on a pure black ground** — crimson text `#F02D4A` on `#000000`, a
classic crimson `#DC143C` cursor, and a red-shifted ANSI palette.

![Crimson showcase](docs/crimson-showcase.png)

![Crimson running a command through a real PTY](docs/crimson-shell.png)

## What it is

Crimson is a native desktop terminal built directly on Blood's own first-party stack:

| Layer | Blood package | What Crimson uses |
|---|---|---|
| Rendering | `pkg/ui` | wgpu-native 29 (Vulkan on Linux, Metal on macOS, D3D12 on Windows), GPU glyph atlas, quad/text batches |
| Terminal pane | `pkg/ui/terminal` | `PaneState` session, selection, find, links, Kitty media, GPU paint runs (`view_pane`) |
| Emulation | `pkg/vt` | Pure-Blood VT500/xterm emulator: 8-byte cells, SIMD printable-ASCII path, paged scrollback, OSC 133, Kitty graphics |
| PTY | `pkg/pty` | Cross-platform pseudo-terminal with non-blocking master reads |

The only Crimson-owned code is the app itself: CLI, Crimson palette, PTY reader thread, event
loop, and the window chrome.

## Written in Anomaly's Blood

- **Blood is Anomaly's language** (the company behind OpenCode): a native-compiling, memory-safe
  systems language with no garbage collector and no lifetime annotations.
- **The stack is Blood all the way down**: `pkg/vt` is a pure-Blood VT500 emulator, `pkg/ui` draws
  the GPU window, `pkg/ui/terminal` drives the pane, `pkg/pty` spawns the shell.
- **The toolchain is Blood's own**: checks, tests, lint, benchmarks and builds run through the
  `blood` CLI pinned by `package.lock`.

## Speed by construction

- **Zero GC** — Blood has no garbage collector, no lifetime annotations, compile-time ownership,
  and 24-byte inline buffers. Nothing pauses the terminal to collect.
- **Deferred, batched feed** — the PTY reader drains up to 512 KiB per batch, the UI thread feeds
  every queued chunk with `feed_local_deferred`, then publishes **one** snapshot per burst.
- **Lock-free wake** — the reader thread posts `blood_ui_post_event` to wake `Window.poll`; idle
  wait is 0% CPU and output is handled immediately.
- **Direct GPU paint** — `view_pane` emits `paint_rect`/`paint_text` runs straight to the GPU
  frame (no per-cell retained nodes); dirty state drives frames, with a 250 fps coalescing floor
  for bursts.
- **Event-driven ticks** — cursor blink, DEC 2026 synchronized-output holds, resize debounce and
  Kitty animation deadlines wake the loop only when due.
- **Pure-Blood hot path** — the VT core keeps a `u8x32` SIMD ASCII fast path with zero-alloc
  steady-state feeding.

## Theme

`theme.blood` defines the palette as plain data, so it is testable without a window:

- ground `#000000`, ink `#F02D4A` (5.2:1 on black)
- cursor `#DC143C` with black cursor text
- selection `#7A1028` at 62% alpha, links `#FF7086`
- 16-colour ANSI table red-shifted around crimson, with muted sage/amber/steel/rose/teal accents
  so coloured output stays distinguishable

## Build

Requires Linux x86-64 (or arm64) with Clang 16+, Vulkan, Wayland/XCB, xkbcommon, FreeType,
HarfBuzz, Fontconfig, and **wgpu-native v29** in `/usr/local` (`include/webgpu`, `lib/libwgpu_native.so`).
macOS needs Xcode Command Line Tools 16.3+. The project pins Blood `0.0.19` (`package.lock`).

```sh
./build.sh            # builds bin/crimson
blood check && blood test && blood lint
```

`tools/wgpu-cc` is a small Clang wrapper: it adds `-DUI_LINUX_HAS_WGPU=1` and strips Blood's
`-fno-gnu-inline-asm` for the C23 UI sources so `pkg/ui`'s `.deplibs` metadata compiles on newer
Clang. `build.sh` exports it as `BLOOD_CC`; `blood test` needs the same:

```sh
export PATH="$HOME/.blood/bin:$PATH"
export BLOOD_CC="$PWD/tools/wgpu-cc"
```

## Run

```sh
./bin/crimson                          # default shell, 100x30
./bin/crimson --cmd "ls --color"       # run one command
./bin/crimson --dir ~/code             # working directory
./bin/crimson --demo                   # print the Crimson showcase first
./bin/crimson --screenshot out.png     # headless 2x render of the showcase
./bin/crimson --screenshot out.png --cmd "sh demo.sh"   # run a command through a real PTY and capture
```

Interactive shortcuts come from `pkg/ui/terminal`: copy/paste, selection, find, prompt jumps,
Kitty keyboard and graphics, mouse reporting, bracketed paste, and IME.

## Source layout

| File | Role |
|---|---|
| `main.blood` | CLI, theme wiring, PTY session, wake-driven event loop, GPU present, headless capture |
| `worker.blood` | `cr_pty_reader`: background PTY reader on the raw master fd → unbounded channel + wake event |
| `theme.blood` | Crimson palette (`crimson_theme`, `CRIMSON`, `INK`, `GROUND`) |
| `theme_tests.blood` | Theme, CLI parsing, title sanitizing and demo-text tests |
| `package.blood` | Manifest: deps, capability grants, `blood_ui_post_event` FFI symbol |
| `tools/wgpu-cc` | Clang wrapper for building `pkg/ui` with wgpu-native |

## Event loop

1. The reader thread polls the PTY master (`poll(2)` with 50 ms shutdown slices), reads whatever
   is available, pushes one `Vec<u8>` into an unbounded channel, and calls
   `blood_ui_post_event(host, CR_EV_PTY_WAKE, …)`.
2. The UI thread drains the channel with `try_recv`, calls `PaneState.feed_local_deferred` for
   each chunk, then `flush_snapshot()` once, then `tick()` for blink/hold/resize deadlines.
3. Outbound `PaneAction`s (`SendBytes`, `ResizePty`, `CopyText`, `RequestPaste`, `TitleChanged`,
   `Bell`) are applied to the `LocalSession` or window.
4. Dirty frames go through `ui.Scene.step_host_with` and `Window.present`; the GPU does the rest.
5. On exit the reader is stopped, the PTY is closed to unblock its poll, and the scoped task is joined.
