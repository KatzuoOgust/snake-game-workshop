# Snake Game Workshop

Prototype playground for snake-game variants. Each prototype is self-contained in its own folder.

## Prototypes

| Prototype | Path | Tech | Run |
|-----------|------|------|-----|
| HTML Snake | `prototypes/html/` | vanilla HTML/CSS/JS on `<canvas>` | open `prototypes/html/index.html` in a browser |
| GPUI Snake | `prototypes/rust-gpui/` | Rust + GPUI 0.3.0 (GPU-accelerated) | `./run.sh` in `prototypes/rust-gpui/` |
| .NET Snake | `prototypes/netcore/` | C# / .NET 10 console | `./run.sh` in `prototypes/netcore/` |

## GPUI prototype — build dependencies

GPUI's Linux X11 backend links libxkbcommon and (via font-kit) fontconfig at build time.
On Fedora install the dev packages first:

```
sudo dnf install libxkbcommon-devel libxkbcommon-x11-devel fontconfig-devel
```

then:

```
cd prototypes/rust-gpui
./run.sh            # applies a no-root build workaround; pass --release for an optimized build
```

Controls: arrow keys / WASD steer · space pauses · enter restarts.

## How to add a prototype

Create a new folder under `prototypes/<tech-or-name>/` and keep it self-contained (no shared build step). Link it in the table above.

To serve the HTML prototype locally: `python3 -m http.server` from this folder, then visit `http://localhost:8000/`.
