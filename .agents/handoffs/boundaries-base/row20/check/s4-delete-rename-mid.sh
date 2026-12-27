#!/bin/bash
# Scenario s4 (middle): after the delete of the agent and esc, gone.md is back with the typed x's.
. "$(dirname "$0")/lib.sh"
G=$R/docs/notes/gone.md
exists "gone.md is back" "$G"
for l in '# Gone' '- first'; do hasline "gone.md keeps '$l'" "$G" "$l"; done
has "gone.md keeps 'The paragraph.'" "$G" "The paragraph."
atleast "gone.md holds the typed x's (x count)" 3 "$(xs "$G")"
absent "no gone-renamed.md yet" "$R/docs/notes/gone-renamed.md"
finish s4-delete-rename-mid
