#!/bin/bash
# Scenario s8 (middle): after Reject, a.md of the main checkout is unchanged.
. "$(dirname "$0")/lib.sh"
equal "a.md of the main checkout unchanged after Reject" "$R/a.md" '# a\n\nbody main\n'
wt=$(git -C "$R" worktree list | grep -oE '\.worktrees/0-[0-9]+' | tr '\n' ' ')
if [ -n "$wt" ]; then pass "a fork worktree exists ($wt)"; else fail "a fork worktree exists (expected .worktrees/0-N, got none)"; fi
finish s8-board-fork-mid
