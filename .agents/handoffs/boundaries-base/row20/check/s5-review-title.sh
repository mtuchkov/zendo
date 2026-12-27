#!/bin/bash
# Scenario s5: the review in write mode saved " more"; design.md got the title and front matter of
# the mock and kept the typed text.
. "$(dirname "$0")/lib.sh"
D=$R/docs/design.md
B=$(before s5-review-title); bp=$(snapfile s5-review-title-before repo/docs/notes/plan.md)
c0=$( [ -n "$bp" ] && count ' more' "$bp" || echo 0 )
atleast "plan.md holds the typed ' more' (saved by the review)" $((c0+1)) "$(count ' more' "$PLAN")"
ok "design.md starts with front matter (first line)" "---" "$(head -n 1 "$D" 2>/dev/null)"
hasline "design.md front matter: status: draft" "$D" "status: draft"
hasre "design.md has the mock title '# Mock title of N lines'" "$D" '^# Mock title of [0-9]+ lines$'
has "design.md keeps its sentence" "$D" "The design has no title and no front matter yet."
has "design.md holds the typed ' later'" "$D" " later"
exists "edit gate is open (driver ran gate.sh open)" "$S/gate/edit-go"
finish s5-review-title-after
