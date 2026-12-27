#!/bin/sh
# Flow C step 4: change the large file from outside zendo.
S=$(cd "$(dirname "$0")" && pwd) || exit 1
printf 'Line added outside.\n' >> "$S/repo/docs/big.md" && echo "appended: $(tail -n 1 "$S/repo/docs/big.md")"
