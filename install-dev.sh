#!/bin/sh
# zendo: build this checkout and install it as `zendo-dev`, beside the installed `zendo`.
# The installed `zendo` stays as it is. Safe to run again; never waits for input.
# The build has the mark of a development build (ZENDO_DEV_BUILD=1): it does not upgrade, and
# `zendo-dev upgrade` and the upgrade button say to run this script again (CMD-29).
#
#   ./install-dev.sh
#
# Then start it with ./run-dev.sh. It uses your usual config, data and Claude Code profile.
#
# Environment:
#   ZENDO_DEV_BIN     where to put the binary (default: ~/.local/bin/zendo-dev)
#   CARGO_TARGET_DIR  the build folder of cargo (default: target/ of this checkout)

set -eu

here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
bin="${ZENDO_DEV_BIN:-$HOME/.local/bin/zendo-dev}"
target="${CARGO_TARGET_DIR:-$here/target}"

say() { printf 'zendo-dev %s\n' "$*"; }
die() { printf 'zendo-dev %s\n' "$*" >&2; exit 1; }

command -v cargo >/dev/null 2>&1 || die "cargo is not on PATH. Install Rust, or run install.sh first."

say "building $(sed -n 's/^version = "\(.*\)"/\1/p' "$here/Cargo.toml" | head -n 1) from $here"
ZENDO_DEV_BUILD=1 cargo build --release --manifest-path "$here/Cargo.toml" </dev/null

built="$target/release/zendo"
[ -x "$built" ] || die "the build did not make $built"

# Copy next to the old binary, then rename over it: a running zendo-dev keeps its old file.
mkdir -p "$(dirname -- "$bin")"
cp "$built" "$bin.new"
chmod 755 "$bin.new"
mv -f "$bin.new" "$bin"

say "installed $bin"
say "start it with: $here/run-dev.sh"
