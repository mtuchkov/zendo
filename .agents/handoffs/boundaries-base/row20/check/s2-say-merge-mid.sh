#!/bin/bash
# Scenario s2 (middle): after the gate opened, the line of the mock and the typed x's are both saved.
. "$(dirname "$0")/lib.sh"
B=$(before s2-say-merge); bp=$(snapfile s2-say-merge-before repo/docs/notes/plan.md)
m0=$( [ -n "$bp" ] && mocks "$bp" || echo 0 ); x0=$( [ -n "$bp" ] && xs "$bp" || echo 0 )
ok "plan.md: one more mock line" $((m0+1)) "$(mocks "$PLAN")"
atleast "plan.md: typed x's saved (x count)" $((x0+3)) "$(xs "$PLAN")"
last=$(grep -v '^[[:space:]]*$' "$PLAN" | tail -n 1)
if [[ "$last" == *xxx ]]; then pass "plan.md: the last line ends with the typed x's"; else fail "plan.md: the last line ends with the typed x's (expected ...xxx, got '${last:0:60}…')"; fi
if grep -nF -- "$MOCK" "$PLAN" | head -n 1 | grep -q . && [ "$(grep -nxF -- '- writes tabs' "$PLAN" | cut -d: -f1 | head -n1)" -lt "$(grep -nF -- "$MOCK" "$PLAN" | cut -d: -f1 | head -n1)" ]; then pass "plan.md: the mock line comes after '- writes tabs'"; else fail "plan.md: the mock line comes after '- writes tabs' (expected it below, got another place or none)"; fi
finish s2-say-merge-mid
