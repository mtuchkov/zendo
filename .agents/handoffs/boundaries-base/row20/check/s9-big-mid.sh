#!/bin/bash
# Scenario s9 (middle): the edit of the large file is saved, from the file.
. "$(dirname "$0")/lib.sh"
F=$R/docs/big.md
ok "big.md first line" "EDIT Line 1 of the large file, with words to fill it." "$(head -n 1 "$F")"
ok "big.md last line" "Line 900000 of the large file, with words to fill it." "$(tail -n 1 "$F")"
ok "big.md size (48488895 + 5 bytes of 'EDIT ')" 48488900 "$(stat -c %s "$F")"
ok "big.md line count" 900000 "$(wc -l < "$F")"
finish s9-big-mid
