#!/bin/bash
# Row 20, the manual pass: build the rig in one command, with no question. Idempotent: a rig that
# no process uses is removed and built again from the current tip of origin/boundaries/base.
#
#   .agents/handoffs/boundaries-base/row20/setup.sh
#
# ROW20_DIR picks the rig: /data0/tmp-s4/manual-pass (default, the pass) or
# /data0/tmp-s4/manual-pass-kittest (a test of this kit); no other path, so that each removal names
# a literal path. ROW20_REMOTE overrides the remote to clone (default: origin of this repository).
set -euo pipefail

KIT=$(cd "$(dirname "$0")" && pwd)
DIR=${ROW20_DIR:-/data0/tmp-s4/manual-pass}
case "$DIR" in
  /data0/tmp-s4/manual-pass | /data0/tmp-s4/manual-pass-kittest) ;;
  *) echo "setup.sh: ROW20_DIR is /data0/tmp-s4/manual-pass or /data0/tmp-s4/manual-pass-kittest" >&2; exit 2 ;;
esac
cd /

say() { printf '== %s\n' "$*"; }

# 1. Disk: the release build and the rig need about 10 GB; keep 15 GB free.
free=$(df -BG --output=avail /data0 | tail -n 1 | tr -dc '0-9')
if [ "$free" -lt 15 ]; then
  echo "setup.sh: only ${free} GB free on /data0, 15 GB needed. Wait, then run again." >&2
  exit 3
fi
say "disk: ${free} GB free on /data0"

# 2. A previous rig: remove it only when no process runs from it or in it.
ancestors() {
  local p=$$
  while [ "$p" -gt 1 ]; do
    echo "$p"
    p=$(awk '{print $4}' "/proc/$p/stat" 2>/dev/null || echo 1)
  done
}
users_of_rig() {
  local mine pid args cwd
  mine=" $(ancestors | tr '\n' ' ') "
  ps -eo pid=,args= | grep -E -- "$DIR(/| |\$)" | while read -r pid args; do
    case "$mine" in *" $pid "*) continue ;; esac
    case "$args" in *grep*) continue ;; esac
    echo "$pid $args"
  done
  for d in /proc/[0-9]*; do
    pid=${d#/proc/}
    case "$mine" in *" $pid "*) continue ;; esac
    cwd=$(readlink "$d/cwd" 2>/dev/null) || continue
    case "$cwd" in "$DIR" | "$DIR"/*) echo "$pid (works in $cwd)" ;; esac
  done
}
if [ -e "$DIR" ]; then
  busy=$(users_of_rig || true)
  if [ -n "$busy" ]; then
    echo "setup.sh: processes use $DIR; stop them (after the user confirms), then run again:" >&2
    echo "$busy" >&2
    exit 4
  fi
  say "removing the previous rig $DIR"
  case "$DIR" in
    /data0/tmp-s4/manual-pass) rm -rf /data0/tmp-s4/manual-pass ;;
    /data0/tmp-s4/manual-pass-kittest) rm -rf /data0/tmp-s4/manual-pass-kittest ;;
  esac
fi

# 3. The current tip of origin/boundaries/base, built in release mode (zendo and the mock agent).
REMOTE=${ROW20_REMOTE:-$(git -C "$KIT" remote get-url origin)}
REF=$(git -C "$KIT" rev-parse --path-format=absolute --git-common-dir)
mkdir -p "$DIR"
say "cloning boundaries/base of $REMOTE"
git clone -q --reference-if-able "$REF" --dissociate --branch boundaries/base --single-branch \
  "$REMOTE" "$DIR/zendo"
say "building $(git -C "$DIR/zendo" log -1 --format=%h) in release mode (several minutes)"
(cd "$DIR/zendo" && CARGO_INCREMENTAL=0 cargo build --release --quiet)
for b in zendo zendo-mock-agent; do
  [ -x "$DIR/zendo/target/release/$b" ] || { echo "setup.sh: no $b after the build" >&2; exit 5; }
done

# 4. The test data: the old config (music off), the repo with two worktrees, the old state, 50 MB.
mkdir -p "$DIR/home/.zendo" "$DIR/gate" "$DIR/repo"
printf '# mine\nmusic = false\n\n# the work account\n[profiles.work]\n# the folder\nA = "1"\nB = 2\n\n[lsp.rust]\non = ["%s"]\n' \
  "$DIR/repo" > "$DIR/home/.zendo/config.toml"
cd "$DIR/repo"
git init -q -b main
git config user.email t@example.invalid
git config user.name Test
mkdir -p docs/notes src
printf '.worktrees/\n' > .gitignore
printf '# a\n\nbody main\n' > a.md
printf '# Plan\n\n- reads tabs\n- writes tabs\n\nThe parser ships soon. See [the design](../design.md).\n' > docs/notes/plan.md
printf '# Gone\n\n- first\n\nThe paragraph.\n' > docs/notes/gone.md
printf 'The design has no title and no front matter yet.\n' > docs/design.md
printf '[package]\nname = "scratch"\nversion = "0.1.0"\nedition = "2021"\n' > Cargo.toml
printf 'fn main() {\n    greet();\n}\n\nfn greet() {\n    println!("hi");\n}\n' > src/main.rs
git add -A
git -c commit.gpgsign=false -c core.hooksPath=/dev/null commit -qm "test data"
git worktree add -q .worktrees/1 -b s1 && printf '# a\n\nbody one\n' > .worktrees/1/a.md
git worktree add -q .worktrees/2 -b s2 && printf '# a\n\nbody two\n' > .worktrees/2/a.md
mkdir -p .zendo && printf '{"theme":"old","session":2,"future":1}' > .zendo/state.json
awk 'BEGIN{for(i=1;i<=900000;i++) printf "Line %d of the large file, with words to fill it.\n", i}' > docs/big.md
cd /
size=$(stat -c %s "$DIR/repo/docs/big.md")
[ "$size" -eq 48488895 ] || { echo "setup.sh: big.md has $size bytes, not 48488895" >&2; exit 6; }

# 5. The helper scripts and the checks, the open edit gate, the first snapshot.
install -m 755 "$KIT"/run.sh "$KIT"/board.sh "$KIT"/gate.sh "$KIT"/snap.sh "$KIT"/big-append.sh "$DIR/"
mkdir -p "$DIR/check"
install -m 755 "$KIT"/check/s*.sh "$DIR/check/"
install -m 644 "$KIT"/check/lib.sh "$DIR/check/"
install -m 644 "$KIT"/scenarios.md "$DIR/"
"$DIR/gate.sh" open
"$DIR/gate.sh" unslow >/dev/null
"$DIR/snap.sh" setup >/dev/null
say "rig: $DIR"
say "tip: $(git -C "$DIR/zendo" log -1 --format='%H %s')"
echo ready
