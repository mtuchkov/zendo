# Shared helpers of the check scripts. Each check prints PASS/FAIL lines, then ALL PASS or N FAIL.
# The rig is the folder above this one (setup.sh installs the checks into <rig>/check).
S=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
[ -d "$S/repo" ] && [ -x "$S/snap.sh" ] || { echo "check: $S is no rig of the manual pass; run setup.sh" >&2; exit 2; }
R=$S/repo
PLAN=$R/docs/notes/plan.md
MOCK='- WHEN the mock agent proposes a change, zendo shall show it as a diff before it writes the file.'
FAILS=0
pass() { echo "PASS $*"; }
fail() { echo "FAIL $*"; FAILS=$((FAILS+1)); }
# ok <description> <expected> <got>: PASS when equal.
ok() { if [ "$2" = "$3" ]; then pass "$1 ($3)"; else fail "$1 (expected $2, got $3)"; fi; }
# atleast <description> <min> <got>
atleast() { if [ "$3" -ge "$2" ] 2>/dev/null; then pass "$1 ($3 >= $2)"; else fail "$1 (expected >= $2, got $3)"; fi; }
# has <description> <file> <fixed text>
has() { if [ -f "$2" ] && grep -qF -- "$3" "$2"; then pass "$1"; else fail "$1 (expected the text '$3' in ${2#$S/}, got $( [ -f "$2" ] && echo 'no such text' || echo 'no file'))"; fi; }
hasnt() { if [ -f "$2" ] && ! grep -qF -- "$3" "$2"; then pass "$1"; elif [ ! -f "$2" ]; then fail "$1 (expected ${2#$S/}, got no file)"; else fail "$1 (expected no line with '$3' in ${2#$S/}, got $(grep -cF -- "$3" "$2") line(s))"; fi; }
# hasline <description> <file> <whole line>
hasline() { if [ -f "$2" ] && grep -qxF -- "$3" "$2"; then pass "$1"; else fail "$1 (expected the line '$3' in ${2#$S/}, got $( [ -f "$2" ] && echo 'no such line' || echo 'no file'))"; fi; }
hasre() { if [ -f "$2" ] && grep -qE -- "$3" "$2"; then pass "$1"; else fail "$1 (expected a line matching /$3/ in ${2#$S/}, got $( [ -f "$2" ] && echo 'none' || echo 'no file'))"; fi; }
exists() { if [ -e "$2" ]; then pass "$1"; else fail "$1 (expected ${2#$S/} to exist, got no file)"; fi; }
absent() { if [ ! -e "$2" ]; then pass "$1"; else fail "$1 (expected no ${2#$S/}, got a file)"; fi; }
same() { if [ -f "$2" ] && [ -f "$3" ] && cmp -s "$2" "$3"; then pass "$1"; else fail "$1 (expected ${2#$S/} equal to ${3#$S/}, got $( [ -f "$2" ] && [ -f "$3" ] && echo 'a difference' || echo 'a missing file'))"; fi; }
# equal <description> <file> <printf text>
equal() { local want; want=$(printf "$3"; echo .); want=${want%.}; local got; got=$( [ -f "$2" ] && cat "$2"; echo .); got=${got%.}; if [ -f "$2" ] && [ "$want" = "$got" ]; then pass "$1"; else fail "$1 (expected $(printf %q "$want"), got $( [ -f "$2" ] && printf %q "$got" || echo 'no file'))"; fi; }
# Counts in a file, 0 when it is missing.
mocks() { if [ -f "$1" ]; then grep -cF -- "$MOCK" "$1" || true; else echo 0; fi; }
xs() { if [ -f "$1" ]; then tr -cd x < "$1" | wc -c; else echo 0; fi; }
count() { if [ -f "$2" ]; then grep -cF -- "$1" "$2" || true; else echo 0; fi; }
# The copy of a repo file in the snapshot <name> (empty when the snapshot or the file is missing).
# The newest snapshot of a name: snap.sh adds .2, .3, ... when the name is taken.
snapdir() { ls -1td "$S/snaps/$1" "$S/snaps/$1".[0-9]* 2>/dev/null | head -n 1; }
snapfile() { local d; d=$(snapdir "$1"); [ -n "$d" ] && [ -f "$d/$2" ] && echo "$d/$2"; }
# before <scenario>: the snapshot that DRIVER-BEFORE took; a note when it is missing.
before() { local d; d=$(snapdir "$1-before"); if [ -n "$d" ]; then echo "$d"; else echo "NOTE no snapshot $1-before: the relative checks count from zero" >&2; fi; }
running() { ps -eo pid,args | grep -F -- "$1" | grep -vF -e 'grep' -e '/check/' ; }
zendo_up() { running "$S/zendo/target/release/zendo --mock" | grep -q .; }
finish() {
  [ -n "${1:-}" ] && "$S/snap.sh" "$1" >/dev/null 2>&1
  if [ "$FAILS" -eq 0 ]; then echo "ALL PASS"; else echo "$FAILS FAIL"; fi
  exit 0
}
