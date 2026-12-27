#!/bin/bash
# Scenario s8 (middle): after Reject, a.md of the main checkout is unchanged.
. "$(dirname "$0")/lib.sh"
equal "a.md of the main checkout unchanged after Reject" "$R/a.md" '# a\n\nbody main\n'
wt=$(git -C "$R" worktree list | grep -oE '\.worktrees/0-[0-9]+' | tr '\n' ' ')
# zendo makes no worktree for a fork: the agent makes it (FORK-1), and the mock agent does not.
echo "INFO fork worktrees: ${wt:-none}"
finish s8-board-fork-mid
