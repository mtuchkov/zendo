#!/bin/sh
# The gates of the mock agent: close|open (edits, titles, recaps, reviews), slow|unslow (turns that say "slow"), status.
S=$(cd "$(dirname "$0")" && pwd) || exit 1
G=$S/gate
case "$1" in
  close)  rm -f "$G/edit-go" ;;
  open)   touch "$G/edit-go" ;;
  slow)   touch "$G/slow-go" ;;
  unslow) rm -f "$G/slow-go" ;;
  status) ;;
  *) echo "usage: $0 close|open|slow|unslow|status" >&2; exit 2 ;;
esac
[ -e "$G/edit-go" ] && e="open (edits go)" || e="CLOSED (edits wait)"
[ -e "$G/slow-go" ] && s="released (slow turns end at once)" || s="holding (slow turns work)"
echo "edit gate: $e; slow gate: $s"
