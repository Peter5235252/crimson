# Crimson — working notes

A GPU terminal in Blood (`namespace crimson`), built on the first-party `pkg/ui`, `pkg/vt`,
`pkg/ui/terminal`, and `pkg/pty` packages pinned by `package.lock` (toolchain `0.0.19`).

## Build and verify

```sh
export PATH="$HOME/.blood/bin:$PATH"
export BLOOD_CC="$PWD/tools/wgpu-cc"     # wgpu-native C wrapper; required for any native build/test
blood check
blood test
blood lint                               # ignore warnings from .blood/pkgs/*; our files must be clean
./build.sh                               # blood build crimson.main -o bin/crimson
```

Linux needs wgpu-native v29 in `/usr/local` (`include/webgpu/`, `lib/libwgpu_native.so`).
Headless checks:

```sh
./bin/crimson --screenshot /tmp/showcase.png
./bin/crimson --screenshot /tmp/shell.png --cmd "printf 'hello\n'"
```

## Conventions

- Blood syntax only: `let` is mutable (no `let mut`), `Option`/`Result` as `.Some`/`.None`/`.Ok`/
  `.Err`, failures via `try { f()? } catch { E { .. } => ... }`, `priv` for internal items, `pub`
  for exported ones.
- `theme.blood` is pure data; keep palette changes there and cover them in `theme_tests.blood`.
- `main.blood` owns the UI thread and the `LocalSession`; `worker.blood` only reads the PTY master
  fd, pushes chunks into the channel, and posts `CR_EV_PTY_WAKE` via `CrHostPostSys`.
- Keep the hot path batched: `feed_local_deferred` per chunk, one `flush_snapshot()` per burst.
- No new `needs` without wiring the matching `provide` entries in `main` and the `grants`/`deps`
  in `package.blood`.

See `README.md` for the architecture and screenshots.
