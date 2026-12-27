#!/bin/bash
# Scenario s3: the edit of "rewrite" (a selection) and the queued "add a requirement" both landed.
. "$(dirname "$0")/lib.sh"
B=$(before s3-select-queue); bp=$(snapfile s3-select-queue-before repo/docs/notes/plan.md)
m0=$( [ -n "$bp" ] && mocks "$bp" || echo 0 )
ok "plan.md: two more mock lines (rewrite, then the queued say)" $((m0+2)) "$(mocks "$PLAN")"
hasline "plan.md keeps '- reads tabs'" "$PLAN" '- reads tabs'
hasline "plan.md keeps '- writes tabs'" "$PLAN" '- writes tabs'
absent "slow gate is back to holding (driver ran gate.sh unslow)" "$S/gate/slow-go"
finish s3-select-queue-after
