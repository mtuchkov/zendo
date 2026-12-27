#!/bin/bash
# Copy the text files that the checks read (not big.md: only its size, first and last line) into
# snaps/<name>/, and show the diff against the snapshot before it. It changes no file of the pass.
set -u
S=$(cd "$(dirname "$0")" && pwd) || exit 1
name=${1:?usage: snap.sh <name>}
case "$name" in */*|.*) echo "snap.sh: a plain name, please" >&2; exit 2 ;; esac
prev=$(ls -1td "$S"/snaps/*/ 2>/dev/null | head -n 1)
dest="$S/snaps/$name"
if [ -e "$dest" ]; then
  n=2; while [ -e "$dest.$n" ]; do n=$((n+1)); done; dest="$dest.$n"
fi
mkdir -p "$dest"
cd "$S" || exit 1
for f in repo/a.md repo/docs/design.md repo/src/main.rs repo/.worktrees/1/a.md repo/.worktrees/2/a.md \
         repo/docs/notes/*.md home/.zendo/config.toml home/.zendo/profiles/*.toml; do
  [ -f "$f" ] && cp --parents "$f" "$dest/"
done
big=repo/docs/big.md
if [ -f "$big" ]; then
  { echo "size $(stat -c %s "$big")"; echo "head $(head -n 1 "$big")"; echo "tail $(tail -n 1 "$big")"; } > "$dest/big.meta"
fi
echo "snapshot: $dest"
if [ -n "$prev" ] && [ "${prev%/}" != "$dest" ]; then
  echo "--- changes since $(basename "$prev"):"
  diff -ru "${prev%/}" "$dest" | sed "s#$S/snaps/##g" || true
  diff -rq "${prev%/}" "$dest" >/dev/null && echo "(no change)"
fi
exit 0
