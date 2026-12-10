#!/bin/sh
# zendo: start the build of this checkout that install-dev.sh installed as `zendo-dev`.
# It uses your usual config, data, notes and Claude Code profile, as the installed `zendo` does,
# and passes its arguments on:
#
#   ./run-dev.sh            # the TUI in the current folder
#   ./run-dev.sh doctor     # any command of zendo
#
# It does not offer upgrades: an upgrade would replace this build with the released one. It marks
# the build as a development build (ZENDO_DEV=1), so `upgrade` and the upgrade button say to run
# install-dev.sh (CMD-29).
# While the installed `zendo` runs, start `zendo-dev` in another repository: each writes the
# files and the worktrees of the repository where it runs.
#
# Environment:
#   ZENDO_DEV_BIN  the binary to start (default: ~/.local/bin/zendo-dev)

set -eu

bin="${ZENDO_DEV_BIN:-$HOME/.local/bin/zendo-dev}"

if [ ! -x "$bin" ]; then
	here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
	printf 'zendo-dev %s is not installed; run %s/install-dev.sh first\n' "$bin" "$here" >&2
	exit 1
fi

ZENDO_NO_UPDATE_CHECK=1
ZENDO_DEV=1
export ZENDO_NO_UPDATE_CHECK ZENDO_DEV
exec "$bin" "$@"
