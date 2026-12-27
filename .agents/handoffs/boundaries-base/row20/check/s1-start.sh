#!/bin/bash
# Scenario s1-start: first start with the old config and state (A), worktrees (B).
. "$(dirname "$0")/lib.sh"
C=$S/home/.zendo/config.toml; W=$S/home/.zendo/profiles/work.toml
if zendo_up; then pass "zendo of the manual pass runs"; else fail "zendo of the manual pass runs (expected a process, got none)"; fi
hasnt "config: no [profiles.work]" "$C" "[profiles.work]"
hasnt "config: '# the folder' moved out" "$C" "# the folder"
hasnt "config: 'A = \"1\"' moved out" "$C" 'A = "1"'
hasnt "config: 'B = 2' moved out" "$C" 'B = 2'
for l in '# mine' 'music = false' '# the work account' '[lsp.rust]' "on = [\"$R\"]"; do
  hasline "config keeps: $l" "$C" "$l"
done
equal "profiles/work.toml is [env] with the comment and both variables" "$W" '[env]\n# the folder\nA = "1"\nB = 2\n'
equal "a.md of the main checkout unchanged" "$R/a.md" '# a\n\nbody main\n'
equal ".worktrees/1/a.md unchanged" "$R/.worktrees/1/a.md" '# a\n\nbody one\n'
equal ".worktrees/2/a.md unchanged" "$R/.worktrees/2/a.md" '# a\n\nbody two\n'
echo "INFO state files: $(ls "$R/.zendo" 2>/dev/null | tr '\n' ' ')"
echo "INFO config now: $(tr '\n' '|' < "$C" 2>/dev/null)"
finish s1-after
