#!/bin/bash
# Scenario s2 (end): the undo removed the typed x's and, after the question, the line of the mock.
. "$(dirname "$0")/lib.sh"
B=$(before s2-say-merge); bp=$(snapfile s2-say-merge-before repo/docs/notes/plan.md)
if [ -z "$bp" ]; then bp=$S/snaps/.head-plan.md; git -C "$R" show HEAD:docs/notes/plan.md > "$bp"; fi
m0=$(mocks "$bp"); x0=$(xs "$bp")
mp=$(snapfile s2-say-merge-mid repo/docs/notes/plan.md)
if [ -n "$mp" ] && [ "$(mocks "$mp")" -gt "$m0" ]; then pass "the merge came first (the middle snapshot holds the mock line)"; else fail "the merge came first (expected the snapshot of s2-say-merge-mid.sh with one more mock line, got $( [ -n "$mp" ] && echo 'no mock line' || echo 'no snapshot: run s2-say-merge-mid.sh at step 4'))"; fi
ok "plan.md: the mock line is gone again (mock lines)" "$m0" "$(mocks "$PLAN")"
ok "plan.md: the typed x's are undone (x count)" "$x0" "$(xs "$PLAN")"
if diff -q <(sed -e 's/[[:space:]]*$//' "$bp" | sed -e :a -e '/^\n*$/{$d;N;ba' -e '}') <(sed -e 's/[[:space:]]*$//' "$PLAN" | sed -e :a -e '/^\n*$/{$d;N;ba' -e '}') >/dev/null; then
  pass "plan.md: same text as before the scenario"
else
  fail "plan.md: same text as before the scenario (expected the text of ${bp#$S/}, got: $(diff <(cat "$bp") <(cat "$PLAN") | grep '^[<>]' | head -n 3 | tr '\n' '|'))"
fi
finish s2-say-merge-after
