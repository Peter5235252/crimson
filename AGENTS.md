# Crimson — working notes

A GPU terminal written entirely in Blood (`namespace crimson`). Emulation is the first-party
pure-Blood `pkg/vt`; the PTY is `pkg/pty`; the host layer (SDL2 window/events/clipboard, FreeType
glyph atlas, quad builder, PNG writer, Vulkan backend) is Blood in `host*.blood` with no
C/Objective-C source in the repository. External boundaries are SDL2, FreeType, libvulkan/libc
(FFI), and two GLSL shaders compiled to SPIR-V data embedded in `host_shaders.blood`.

## Build and verify

```sh
export PATH="$HOME/.blood/bin:$PATH"
blood check
blood test
blood lint                         # ignore findings from .blood/pkgs/*; our files must be clean
./build.sh                         # blood build crimson.main -o bin/crimson
```

Linux deps: clang, `sdl2`, a Vulkan driver + loader, `freetype2`. No zlib headers and no Vulkan
headers are needed at build time (PNG deflate is `std.compress`, Vulkan ABI mirrors live in
`host_vk_types.blood`). Screenshots (offscreen Vulkan render, no window needed):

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
- Extern services take `mut struct` by pointer, `mut scalar` as out pointers and `u64` raw
  addresses for handles/pointers. `std.Unsafe` is provided only at root `main` and in tests; host
  functions that dereference raw pointers must list `needs { std.Unsafe, ... }`.
- Keep `theme.blood` pure data/maths and cover changes in `theme_tests.blood`; pure host helpers
  (PNG CRC, key/mod mapping) are covered in `host_tests.blood`.
- After `term.feed`/`resize`, always call `cr_drain_replies`: `pkg/vt` queues `vt.Event.Reply`
  bytes for terminal queries (DA1, DSR, OSC colour, kitty keyboard, ...); dropping them makes fish
  and bash hang at startup waiting for a terminal response.

## Host layout

- `main.blood`: CLI, cell-grid builder (`cr_build_cells` → 4 u32 words per cell), input, frames.
  Talks to `NativeHost` (`host.blood`) and `HostWake` (`HostWakeLive` layer).
- `worker.blood`: background PTY reader; calls `HostWake.wake()` (SDL_PushEvent via a stateless
  shareable layer, safe from the worker thread).
- `host_ffi.blood`: extern services `Crt`, `Sdl`, `Ft`, SDL/FreeType constants and FreeType LP64
  offsets, raw-memory helpers (`raw_alloc`, `raw_copy`, `raw_u64`, ...).
- `host.blood`: `NativeHost` — SDL2 window/events/clipboard, FreeType atlas + glyph cache, vertex
  builder writing directly into mapped Vulkan vertex memory, pure-Blood PNG writer (CRC32 +
  `std.compress.deflate.deflate_zlib`), `HostWakeLive` layer.
- `host_vk.blood`: extern service `Vk` (libvulkan entry points), `HostVk` — instance/device,
  swapchain, render pass, pipeline, R8 atlas upload, present, offscreen capture, shutdown.
- `host_vk_types.blood`: generated Vulkan ABI structs/constants (`tools/gen-vk-types.py`).
- `host_shaders.blood`: generated SPIR-V `u32` arrays (`tools/gen-vulkan-shaders.sh` from
  `shaders/terminal.{vert,frag}` with `glslc`).
- `blood-lint.json`: allows `large_copy_struct` for generated Vulkan POD descriptors.
- Cell flag/event constants live in `main.blood`; `host.blood` uses them directly (single package
  namespace), and event wire values match `CR_EV_*`.
- Fullscreen/resize safety (Vulkan): rebuild the swapchain *before* acquiring when the drawable
  extent differs from `s.extent_w/h` (vkDeviceWaitIdle first; oldSwapchain chaining; keep the old
  chain if creation fails). Treat VK_NOT_READY/VK_TIMEOUT from vkAcquireNextImageKHR as "skip this
  frame", and never destroy the swapchain inside present. Regression check:
  `CRIMSON_TEST_FULLSCREEN_MS=600 CRIMSON_TRACE=1 ./bin/crimson --cmd 'sleep 8'` must print only
  `ok=1` frames and no crash.
- Honesty: the README "Status: experimental" section must keep saying Blood is pre-alpha, that
  Crimson is a newly written terminal in a new language, and that the macOS Metal / Windows D3D12
  backends are not ported to Blood or verified yet (the Linux Vulkan host is the verified one).
