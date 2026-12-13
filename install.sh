#!/bin/sh
# zendo: install or upgrade in one line. Safe to run again.
#
#   curl -fsSL https://raw.githubusercontent.com/mtuchkov/zendo/main/install.sh | sh
#
# Environment:
# It installs the program of the latest GitHub release for this machine, after it checks the sum
# of the archive. When the release has no archive for the machine, or its program does not start,
# it builds zendo from source.
#
# Environment:
#   ZENDO_REPO        git URL to build from (default: HTTPS, then SSH); no release download
#   ZENDO_RELEASES    where the releases are, in the layout of GitHub: <url>/latest is the answer
#                     of the GitHub API, <url>/download/<tag>/<asset> an asset (tests use file://)
#   ZENDO_NO_SETUP=1  do not run `zendo setup` at the end
#   ZENDO_NO_RC=1     do not add ~/.cargo/bin to your shell rc file

set -eu

SSH_REPO="ssh://git@github.com/mtuchkov/zendo.git"
HTTPS_REPO="https://github.com/mtuchkov/zendo.git"
RUST_MIN="1.89"
RELEASES_API="https://api.github.com/repos/mtuchkov/zendo/releases/latest"
RELEASES_DOWNLOAD="https://github.com/mtuchkov/zendo/releases/download"

if [ -t 1 ]; then B="$(printf '\033[1m')"; D="$(printf '\033[2m')"; R="$(printf '\033[0m')"; else B=""; D=""; R=""; fi
say() { printf '%szendo%s %s\n' "$B" "$R" "$*"; }
note() { printf '%s     %s%s\n' "$D" "$*" "$R"; }
die() { printf '%szendo%s %s\n' "$B" "$R" "$*" >&2; exit 1; }
has() { command -v "$1" >/dev/null 2>&1; }

BIN="${CARGO_INSTALL_ROOT:-${CARGO_HOME:-$HOME/.cargo}}/bin"
old="$(zendo --version 2>/dev/null || "$BIN/zendo" --version 2>/dev/null || true)"

# 1. Where to build from. Run from a clone of zendo (./install.sh), the script builds that clone
#    and does not go to GitHub. Piped (`| sh`), it has no folder and takes the latest release.
is_zendo_repo() {
	git -C "$1" rev-parse --is-inside-work-tree >/dev/null 2>&1 &&
		grep -qx 'name = "zendo"' "$1/Cargo.toml" 2>/dev/null &&
		[ -f "$1/src/bin/zendo-mock-agent/main.rs" ]
}
SRC=""
case "$0" in
*install.sh)
	here="$(cd "$(dirname "$0")" 2>/dev/null && pwd || true)"
	if [ -z "${ZENDO_REPO:-}" ] && [ -n "$here" ] && has git && is_zendo_repo "$here"; then SRC="$here"; fi
	;;
esac

# 2. The release. The archive of this machine: Rosetta counts as arm64, so a Mac with Apple
#    silicon gets the arm64 program also from a shell that runs as x86_64.
target() {
	os="$(uname -s 2>/dev/null || true)"
	arch="$(uname -m 2>/dev/null || true)"
	if [ "$os/$arch" = Darwin/x86_64 ] && [ "$(sysctl -n sysctl.proc_translated 2>/dev/null || true)" = 1 ]; then
		arch=arm64
	fi
	case "$os/$arch" in
	Linux/x86_64 | Linux/amd64) echo x86_64-unknown-linux-gnu ;;
	Linux/aarch64 | Linux/arm64) echo aarch64-unknown-linux-gnu ;;
	Darwin/x86_64) echo x86_64-apple-darwin ;;
	Darwin/arm64 | Darwin/aarch64) echo aarch64-apple-darwin ;;
	esac
}
TMP=""
cleanup() {
	[ -n "$TMP" ] || return 0
	rm -f "$TMP/zendo" "$TMP/SHA256SUMS" "$TMP/sum" ${asset:+"$TMP/$asset"}
	rmdir "$TMP" 2>/dev/null || true
	TMP=""
	trap - INT TERM HUP
}
# A broken download stops the script: the old zendo stays, and nothing builds in its place.
stop() {
	cleanup
	die "$* zendo did not change. Run this line again; if it fails again, report it at https://github.com/mtuchkov/zendo/issues"
}
skip() {
	cleanup
	note "$*: building from source."
	return 1
}
# Installs the program of the latest release, or returns 1 when the script has to build from
# source. It runs in the condition of an `if`, where `set -e` is off: each step checks itself.
from_release() {
	t="$(target)"
	asset=""
	[ -n "$t" ] || skip "no release archive for $(uname -s) $(uname -m)" || return 1
	if has sha256sum; then sum_cmd="sha256sum -c"; elif has shasum; then sum_cmd="shasum -a 256 -c"; else skip "no sha256sum or shasum to check a release" || return 1; fi
	has curl && has tar || skip "no curl or tar to get a release" || return 1
	api="$RELEASES_API" download="$RELEASES_DOWNLOAD"
	if [ -n "${ZENDO_RELEASES:-}" ]; then api="$ZENDO_RELEASES/latest" download="$ZENDO_RELEASES/download"; fi
	tag="$(curl -fsSL "$api" 2>/dev/null | sed -n 's/.*"tag_name"[[:space:]]*:[[:space:]]*"\(v[0-9][^"]*\)".*/\1/p' | head -n 1)"
	[ -n "$tag" ] || skip "found no release" || return 1
	asset="zendo-${tag#v}-$t.tar.gz"
	TMP="${TMPDIR:-/tmp}/zendo-install.$$"
	mkdir -m 700 "$TMP" 2>/dev/null || { TMP="" && skip "could not make a folder in ${TMPDIR:-/tmp}" || return 1; }
	trap 'cleanup; exit 130' INT TERM HUP
	say "downloading zendo ${tag#v} for $t…"
	curl -fsSL -o "$TMP/$asset" "$download/$tag/$asset" 2>/dev/null || skip "release $tag has no archive for $t" || return 1
	curl -fsSL -o "$TMP/SHA256SUMS" "$download/$tag/SHA256SUMS" 2>/dev/null || stop "could not download SHA256SUMS of $tag to check $asset."
	# Only the line of this archive: a sum file can name archives that are not here.
	grep "^[0-9a-f]\{64\}  $(printf '%s' "$asset" | sed 's/\./\\./g')\$" "$TMP/SHA256SUMS" >"$TMP/sum" || stop "SHA256SUMS of $tag has no sum of $asset."
	(cd "$TMP" && $sum_cmd sum >/dev/null 2>&1) || stop "the sum of $asset is wrong: the download is broken or changed."
	tar -xzf "$TMP/$asset" -C "$TMP" zendo 2>/dev/null || skip "could not unpack $asset" || return 1
	"$TMP/zendo" --version >/dev/null 2>&1 || skip "the program of $asset does not start on this machine" || return 1
	# One rename: an install that stops halfway keeps the old zendo.
	new_bin="$BIN/.zendo-install.$$"
	{ mkdir -p "$BIN" && cp "$TMP/zendo" "$new_bin" && chmod 755 "$new_bin" && mv -f "$new_bin" "$BIN/zendo"; } || { rm -f "$new_bin"; stop "could not write $BIN/zendo."; }
	cleanup
	note "the sum of $asset is right; installed into $BIN."
}

# 3. The build from source: only this path needs git and Rust.
need_rust() {
	CARGO_BIN="${CARGO_HOME:-$HOME/.cargo}/bin"
	if ! has cargo && [ -x "$CARGO_BIN/cargo" ]; then
		PATH="$CARGO_BIN:$PATH"
	fi
	if ! has cargo; then
		has curl || die "Rust is not installed, and curl is missing to install it. Install Rust from https://rustup.rs"
		say "installing Rust with rustup (minimal profile)…"
		curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --no-modify-path >/dev/null
		PATH="$CARGO_BIN:$PATH"
	fi
	rust_v="$(rustc --version 2>/dev/null | awk '{print $2}')"
	if [ "$(printf '%s\n%s\n' "$RUST_MIN" "$rust_v" | sort -V | head -n1)" != "$RUST_MIN" ]; then
		if has rustup; then
			say "Rust $rust_v is older than $RUST_MIN: updating the stable toolchain…"
			rustup update stable >/dev/null
		else
			die "Rust $rust_v is older than $RUST_MIN. Update Rust, then run this line again."
		fi
	fi
}
build() {
	say "building zendo from $1 (a few minutes the first time)…"
	cargo install --git "$1" --locked --force --quiet zendo
}
# Build and install. HTTPS needs no account; SSH, the fallback, uses your key.
from_source() {
	has git || die "git is not installed. Install git, then run this line again."
	need_rust
	export CARGO_NET_GIT_FETCH_WITH_CLI=true
	# Keep the build folder, so that `zendo upgrade` later builds only zendo.
	export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-${XDG_CACHE_HOME:-$HOME/.cache}/zendo/target}"
	# Never wait for a prompt: no passphrase or host-key question in a piped script.
	export GIT_TERMINAL_PROMPT=0
	export GIT_SSH_COMMAND="${GIT_SSH_COMMAND:-ssh -o BatchMode=yes -o ConnectTimeout=10 -o StrictHostKeyChecking=accept-new}"
	if [ -n "$SRC" ]; then
		at="$(git -C "$SRC" rev-parse --short HEAD)"
		if [ -n "$(git -C "$SRC" status --porcelain --untracked-files=no)" ]; then at="$at, with your uncommitted changes"; fi
		say "building your clone $SRC ($at): no GitHub…"
		cargo install --path "$SRC" --locked --force --quiet || die "the build failed. See the cargo output above."
		# A clone is where you commit: turn on the commit message check, once.
		if [ -z "$(git -C "$SRC" config core.hooksPath 2>/dev/null)" ]; then
			git -C "$SRC" config core.hooksPath .githooks && note "commit messages: the check in .githooks is on in this clone (see .skills/git-commit)."
		fi
	elif [ -n "${ZENDO_REPO:-}" ]; then
		build "$ZENDO_REPO" || die "the build failed. See the cargo output above."
	elif ! build "$HTTPS_REPO"; then
		note "HTTPS did not work; trying SSH."
		build "$SSH_REPO" || die "could not fetch the repo from GitHub. Check your network or proxy, then run this line again."
	fi
}

if [ -n "$SRC" ] || [ -n "${ZENDO_REPO:-}" ] || ! from_release; then
	from_source
fi

# 4. PATH
rc_note=""
case ":$PATH:" in
*":$BIN:"*) ;;
*)
	PATH="$BIN:$PATH"
	if [ -z "${ZENDO_NO_RC:-}" ]; then
		case "${SHELL:-}" in
		*zsh) rc="$HOME/.zshrc" ;;
		*bash) rc="$HOME/.bashrc" ;;
		*) rc="$HOME/.profile" ;;
		esac
		line="export PATH=\"$BIN:\$PATH\""
		if ! grep -qsF "$line" "$rc"; then
			printf '\n# zendo (cargo bin)\n%s\n' "$line" >>"$rc"
			note "added $BIN to PATH in $rc."
		fi
		rc_note="$line"
	fi
	;;
esac

new="$("$BIN/zendo" --version)"
if [ -z "$old" ]; then
	say "installed $new"
elif [ "$old" = "$new" ]; then
	say "reinstalled $new"
else
	say "upgraded: $old → $new"
fi

# The shell that ran this line still has the old PATH.
finish() {
	if [ -n "$rc_note" ]; then
		say "open a new shell, or run this in the current one:"
		printf '     %s\n' "$rc_note"
	fi
}
trap finish EXIT

# 5. Claude: adapter, login, handshake.
if [ -n "${ZENDO_NO_SETUP:-}" ]; then
	exit 0
fi
if ! has node; then
	note "Node.js is not installed. zendo needs Node 22 for Claude."
	note "Install Node.js, then run: zendo setup"
	exit 0
fi
"$BIN/zendo" setup || {
	note "Fix the step above, then run: zendo setup"
	exit 0
}
