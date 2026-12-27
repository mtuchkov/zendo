#!/bin/bash
# Scenario s10 (end): zendo quit, no process of the pass is left, the typed text and the moved
# profile stay.
. "$(dirname "$0")/lib.sh"
if zendo_up; then fail "zendo has quit (expected no process, got: $(running "$S/zendo/target/release/zendo --mock" | head -n 1))"; else pass "zendo has quit"; fi
for p in 'sleep 600' 'sleep 700' "$S/zendo/target/release/"; do
  left=$(running "$p" | head -n 2 | tr '\n' '|')
  ok "no process left: $p" "" "$left"
done
has "plan.md holds ' last words'" "$PLAN" " last words"
hasnt "config still has no [profiles.work]" "$S/home/.zendo/config.toml" "[profiles.work]"
exists "profiles/work.toml stays" "$S/home/.zendo/profiles/work.toml"
finish s10-quit-after
