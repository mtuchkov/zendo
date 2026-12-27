#!/bin/bash
# Scenario s10 (middle): after the first ctrl-q, zendo still runs, " last words" is saved, and the
# background process and the terminal command still run.
. "$(dirname "$0")/lib.sh"
has "plan.md holds ' last words'" "$PLAN" " last words"
if zendo_up; then pass "zendo still runs"; else fail "zendo still runs (expected a process, got none)"; fi
if running 'sleep 600' | grep -q .; then pass "the background 'sleep 600' runs"; else fail "the background 'sleep 600' runs (expected a process, got none)"; fi
if running 'sleep 700' | grep -q .; then pass "the terminal 'sleep 700' runs"; else fail "the terminal 'sleep 700' runs (expected a process, got none)"; fi
finish s10-quit-mid
