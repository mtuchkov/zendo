#!/bin/bash
# Scenario s9 (end): the line added outside is in the file, and zendo wrote nothing more.
. "$(dirname "$0")/lib.sh"
F=$R/docs/big.md
ok "big.md first line" "EDIT Line 1 of the large file, with words to fill it." "$(head -n 1 "$F")"
ok "big.md last line" "Line added outside." "$(tail -n 1 "$F")"
ok "big.md line before the last" "Line 900000 of the large file, with words to fill it." "$(tail -n 2 "$F" | head -n 1)"
ok "big.md size (48488900 + 20 bytes of the added line)" 48488920 "$(stat -c %s "$F")"
finish s9-big-after
