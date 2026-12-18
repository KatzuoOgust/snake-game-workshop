# GPUI Snake

Path: `prototypes/rust-gpui/`. Rust + GPUI 0.3.0 (Zed's GPU-accelerated framework).

- `Cargo.toml` — `gpui = "0.3.0"` + `gpui_platform` (x11 feature only)
- `src/main.rs` — 20x20 grid painted with `canvas` + `fill`/`paint_quad` quads; game loop on a background timer (`App::spawn`); arrow/WASD input via `actions!` + `bind_keys` + `on_action` (app-level, no focus juggling); score text + translucent pause/game-over overlay

Run: `cargo run` (see README for build deps).

## Verification

- `cargo build` → 0 errors, 0 warnings
- ran on `:0` → opened a real window (X `_NET_WM_PID` matched the process pid), ran the event loop without crashing, exited cleanly on close

## Challenges

- No Rust toolchain → installed rustup 1.100.1 stable.
- GPUI 0.3.0 API too volatile to guess → researched the actual repo source (`crates/gpui/examples/`, `crates/gpui/src/`) before writing any code.
- Missing C build deps (`libxkbcommon-devel`, `libxkbcommon-x11-devel`, `fontconfig-devel`) and no passwordless sudo → built without root: `RUST_FONTCONFIG_DLOPEN=1` (fontconfig dlopen) + user-space `.so` symlinks + `RUSTFLAGS="-L native=..."`. Clean path is the `sudo dnf install ...` line in the README.
- `Context::spawn` (two-param closure) → E0282 when unannotated, higher-ranked lifetime error when annotated → switched to `App::spawn` (single `&mut AsyncApp` param), the pattern gpui's own examples use.
- `open_window` closure borrowed the root entity (E0373) → `move` the entity into the closure.
