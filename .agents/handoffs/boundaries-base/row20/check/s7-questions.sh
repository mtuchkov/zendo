#!/bin/bash
# Scenario s7: the text typed while the questions waited is saved; no question changed a file.
. "$(dirname "$0")/lib.sh"
B=$(before s7-questions); bp=$(snapfile s7-questions-before repo/docs/notes/plan.md)
m0=$( [ -n "$bp" ] && mocks "$bp" || echo 0 ); x0=$( [ -n "$bp" ] && xs "$bp" || echo 0 )
has "plan.md holds ' One' (typed while the question waited)" "$PLAN" " One"
atleast "plan.md holds the x's typed while session 3 asked (x count)" $((x0+3)) "$(xs "$PLAN")"
ok "plan.md: no new mock line (questions and slow turns edit nothing)" "$m0" "$(mocks "$PLAN")"
absent "slow gate is back to holding (driver ran gate.sh unslow)" "$S/gate/slow-go"
finish s7-questions-after
