# Crimson — working notes

A GPU terminal in Blood (`namespace crimson`), written in Anomaly's Blood. Emulation is the
first-party pure-Blood `pkg/vt`; the PTY is `pkg/pty`; rendering is platform-native GPU code in
`native/` (Vulkan on Linux, Metal on macOS, D3D12 on Windows). No WebGPU, no wgpu-native.

## Build and verify

```sh
export PATH="$HOME/.blood/bin:$PATH"
blood check
blood test
blood lint                         # ignore warnings from .blood/pkgs/*; our files must be clean
./build.sh                         # blood build crimson.main -o bin/crimson
```

Linux deps: clang, `sdl2`, a Vulkan driver, `freetype2`, `zlib`; Vulkan headers are vendored in
`native/third_party/vulkan`. Screenshots (offscreen native GPU render, no window needed):

```sh
./bin/crimson --screenshot /tmp/showcase.png
./bin/crimson --screenshot /tmp/shell.png --cmd "printf 'hello\n'"
CRIMSON_TRACE=1 ./bin/crimson --cmd 'echo hi'   # gpu, cell metrics, batches, frame timings
```

## Blood rules (see SKILL.md in this directory)

- `let` is mutable (no `let mut`), `Option`/`Result` as `.Some`/`.None`/`.Ok`/`.Err`, failures via
  `try { f()? } catch { E { .. } => ... }`, `priv` for internal items, `pub` for exported ones.
- `//` and `///` comments only; no block comments. `mut` parameters are declared `mut x: T` and
  called with `mut x`; ownership is `move x: T` / `f(move x)`.
- FFI slice args `[T]` / `mut [T]` pass `(ptr, len)`; C prototypes in `native/` must include the
  matching length parameter right after the pointer.
- Keep `theme.blood` pure data/maths and cover changes in `theme_tests.blood`.
- After `term.feed`/`resize`, always call `cr_drain_replies`: `pkg/vt` queues `vt.Event.Reply`
  bytes for terminal queries (DA1, DSR, OSC colour, kitty keyboard, ...); dropping them makes fish
  and bash hang at startup waiting for a terminal response.

## Native layout

- `main.blood`: CLI, cell-grid builder (`cr_build_cells` → 4 u32 words per cell), input, frames.
- `worker.blood`: background PTY reader; calls `CrWakeSys.wake()` (`cr_wake` → `SDL_PushEvent`).
- `native/cr_host.c`: SDL2 window/events/clipboard, FreeType atlas, quad builder, PNG capture.
- `native/cr_gpu_vulkan.c` (verified), `native/cr_gpu_metal.m`, `native/cr_gpu_d3d12.c`.
- GPU interface in `native/cr_gpu.h`: init, upload_atlas, present, shutdown, drawable_size.
- Cell flag/event constants are duplicated in `main.blood` and `native/cr_host.c`; keep them in sync.
- Shader edits: run `tools/gen-vulkan-shaders.sh` (needs `glslc`) to regenerate
  `native/cr_vulkan_shaders.h`.
