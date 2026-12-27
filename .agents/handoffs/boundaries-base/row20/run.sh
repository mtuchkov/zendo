#!/bin/sh
# Start zendo of the manual pass in the test repo, with the scratch HOME and the gates of the mock agent.
# The rig is the folder of this script (setup.sh installs it there).
S=$(cd "$(dirname "$0")" && pwd) || exit 1
cd "$S/repo" || exit 1
exec env -i HOME="$S/home" USER="$USER" PATH="$PATH" TERM="$TERM" COLORTERM="$COLORTERM" LANG="${LANG:-C.UTF-8}" RUSTUP_HOME="${RUSTUP_HOME:-$HOME/.rustup}" CARGO_HOME="${CARGO_HOME:-$HOME/.cargo}" ZENDO_NO_UPDATE_CHECK=1 ZENDO_MOCK_EDIT_UNTIL="$S/gate/edit-go" ZENDO_MOCK_SLOW_UNTIL="$S/gate/slow-go" "$S/zendo/target/release/zendo" --mock
