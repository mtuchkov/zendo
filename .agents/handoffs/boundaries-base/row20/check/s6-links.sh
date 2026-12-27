#!/bin/bash
# Scenario s6: ctrl-enter saved " mine"; the agent link kept " two"; the answer to "look at" added
# one mock line; main.rs got only the typed comment; design.md did not change.
. "$(dirname "$0")/lib.sh"
B=$(before s6-links); bp=$(snapfile s6-links-before repo/docs/notes/plan.md); bd=$(snapfile s6-links-before repo/docs/design.md)
m0=$( [ -n "$bp" ] && mocks "$bp" || echo 0 )
has "plan.md holds ' mine' (saved before the link opened)" "$PLAN" " mine"
has "plan.md holds ' two' (kept when the agent link opened)" "$PLAN" " two"
ok "plan.md: one more mock line (the answer to 'look at')" $((m0+1)) "$(mocks "$PLAN")"
M=$R/src/main.rs
has "src/main.rs holds the typed comment (saved by the definition from write mode)" "$M" "// see docs/notes/plan.md:3"
ok "src/main.rs: the typed comment is at the end of line 5 'fn greet() {'" "fn greet() { // see docs/notes/plan.md:3" "$(sed -n 5p "$M" | sed 's/[[:space:]]*$//')"
want=$(printf 'fn main() {\n    greet();\n}\n\nfn greet() {\n    println!("hi");\n}')
got=$(sed 's# *// see docs/notes/plan.md:3##' "$M")
if [ "$want" = "$got" ]; then pass "src/main.rs: no other change"; else fail "src/main.rs: no other change (expected the code of the test data, got $(printf %q "$got"))"; fi
if [ -n "$bd" ]; then same "design.md unchanged by the links" "$R/docs/design.md" "$bd"; fi
finish s6-links-after
