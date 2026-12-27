#!/bin/bash
# Scenario s4 (end): after the rename of the agent and esc, only gone-renamed.md, with all typed x's.
. "$(dirname "$0")/lib.sh"
G=$R/docs/notes/gone.md; N=$R/docs/notes/gone-renamed.md
mid=$(snapfile s4-delete-rename-mid repo/docs/notes/gone.md)
x1=$( [ -n "$mid" ] && xs "$mid" || echo 3 )
absent "gone.md is gone" "$G"
exists "gone-renamed.md is there" "$N"
for l in '# Gone' '- first'; do hasline "gone-renamed.md keeps '$l'" "$N" "$l"; done
has "gone-renamed.md keeps 'The paragraph.'" "$N" "The paragraph."
atleast "gone-renamed.md holds the x's of both steps (x count)" $((x1+3)) "$(xs "$N")"
others=$(cd "$R/docs/notes" && ls gone* 2>/dev/null | grep -vx 'gone-renamed.md' | tr '\n' ' ')
ok "no other gone*.md file in docs/notes" "" "$others"
finish s4-delete-rename-after
