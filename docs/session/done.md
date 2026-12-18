# Session Done — Snake Game Workshop

Date: 2026-12-18

Three playable snake-game prototypes in a shared `prototypes/<tech>/` layout, each with a run script and per-prototype docs.

## Actions

1. **HTML Snake** (`prototypes/html/`) — single-file vanilla JS `<canvas>` game. Verified in a real browser (renders, animates, steering + reversal guard work).
2. **Repo restructure** — moved to `prototypes/<tech>/`, added root `README.md` (prototype index + build-dep instructions).
3. **GPUI Snake** (`prototypes/rust-gpui/`) — Rust + GPUI 0.3.0. Installed Rust 1.100.1 via rustup; researched the 0.3.0 API from the repo source before writing; built with a no-root workaround (missing C dev deps, no passwordless sudo); verified compile + a real window on `:0`.
4. **`run.sh`** for rust-gpui — self-contained (applies the no-root workaround, runs `cargo run`). Smoke-tested.
5. **Session docs split** — `done.md` (this summary) + per-prototype `html.md` / `gpui.md` / `netcore.md`, each with a Challenges section.
6. **Renamed** `prototypes/gpui` → `prototypes/rust-gpui` (updated all references, removed stale build cache).
7. **.NET Snake** (`prototypes/netcore/`) — C# / .NET 10 console game. Verified `dotnet build` clean + interactive run in a PTY (restart/pause/quit keys all work).
8. **`run.sh`** for netcore.

## Prototypes

- [HTML Snake](html.md) — vanilla JS
- [GPUI Snake](gpui.md) — Rust + GPUI 0.3.0
- [.NET Snake](netcore.md) — C# / .NET 10

## Repo layout

```
snake-game-workshop/
  README.md                 # prototype index + build-dep instructions
  docs/session/             # done.md + per-prototype notes
  prototypes/
    html/index.html         # prototype 1
    rust-gpui/              # prototype 2 (cargo project + run.sh)
    netcore/                # prototype 3 (.NET console + run.sh)
```

## Skills

- `gpui` (software-development) — verified GPUI 0.3.0 API patterns + the no-root build workaround.
