#!/bin/bash
# Scenario s8 (end): the board task and "first" each added a mock line to plan.md and the typed x's
# stayed; after Allow, a.md of the main checkout got the mock line; the worktrees kept theirs.
. "$(dirname "$0")/lib.sh"
B=$(before s8-board-fork); bp=$(snapfile s8-board-fork-before repo/docs/notes/plan.md)
m0=$( [ -n "$bp" ] && mocks "$bp" || echo 0 ); x0=$( [ -n "$bp" ] && xs "$bp" || echo 0 )
ok "plan.md: two more mock lines (board task of session 3, 'first' of session 0)" $((m0+2)) "$(mocks "$PLAN")"
atleast "plan.md holds the x's typed during the board task (x count)" $((x0+3)) "$(xs "$PLAN")"
equal "a.md of the main checkout got the mock line after Allow" "$R/a.md" "# a\n\nbody main\n$MOCK\n"
equal ".worktrees/1/a.md unchanged" "$R/.worktrees/1/a.md" '# a\n\nbody one\n'
equal ".worktrees/2/a.md unchanged" "$R/.worktrees/2/a.md" '# a\n\nbody two\n'
finish s8-board-fork-after
