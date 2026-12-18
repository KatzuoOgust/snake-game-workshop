#!/usr/bin/env bash
# Run the GPUI snake game. Self-contained: sets up the no-root build workaround
# when the system -devel packages are missing, so it works out of the box.
set -euo pipefail

cd "$(dirname "$0")"

# Make sure cargo is available.
if ! command -v cargo >/dev/null 2>&1; then
    [ -s "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"
fi
if ! command -v cargo >/dev/null 2>&1; then
    echo "error: cargo not found (install rustup: https://rustup.rs)" >&2
    exit 1
fi

# No-root build workaround: GPUI links libxkbcommon(-x11) and, via pkg-config,
# fontconfig. Without the -devel packages, point the linker at user-space .so
# symlinks and make fontconfig dlopen at runtime. Harmless if the packages exist.
DEPS_LIB="$HOME/.local/gpui-deps/lib"
mkdir -p "$DEPS_LIB"
for lib in libxkbcommon libxkbcommon-x11; do
    if [ -e "/lib64/$lib.so.0" ]; then
        ln -sf "/lib64/$lib.so.0" "$DEPS_LIB/$lib.so"
    fi
done
export RUST_FONTCONFIG_DLOPEN=1
export RUSTFLAGS="${RUSTFLAGS:+$RUSTFLAGS }-L native=$DEPS_LIB"

# Debug build by default (fast to start); pass --release for an optimized build.
exec cargo run "$@"
