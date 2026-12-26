#!/bin/sh
# perf-compare.sh <rev-a> <rev-b>
#
# Part III of the boyscout review (AGENTS.md, "Boyscout review"; .skills/zendo-boyscout/SKILL.md):
# compares the acceptance test of the time budget
# (crates/zendo-runtime/src/runtime/terminal_perf_tests.rs, BUDGET-1)
# on two revisions, usually `origin/main` and the head of the top pull request of a stack.
# AGENTS.md says when it runs, and the skill gives the details.
#
# Each revision goes into a folder of its own (git archive) with a target of its own, in a folder
# of `mktemp -d` under $TMPDIR (or /tmp), which the script removes at its end; two release builds
# take some GB there. A revision without the test gets the files of the test of this checkout, or
# of the revision PERF_TEST_FROM when the test of the checkout needs an API that the revision has
# not, with `mod perf` in terminal.rs and `pub(super)` on `waits_so_with` of terminal_tests.rs.
# These files live beside the binding at the root of the crate of the runtime, in the platform of
# that crate in a revision from before the move of the binding, in src/runtime/platform in a
# revision from before the crate (ADR 0049), or in src/runtime in a revision from before the move of
# the platform (#363); the test goes into the folder of the revision. Each revision runs
# `cargo test --release --workspace --lib -- terminal::perf:: --nocapture --test-threads=1` with
# ZENDO_PERF_RUNS=3: each test runs exactly three times, and each step keeps its best of the three,
# its least longest cycle.
#
# The script prints the part [performance] of the .boyscout file: for each step the reference, the
# gate, the longest cycle of rev-a and of rev-b, the change, and the verdict of rev-b:
# - "within", "lower the reference" (faster than the reference by a whole millisecond or more) or
#   "OVER its gate" (above the gate), with the reference and the gate of rev-a;
# - "new step": a step that rev-a has not, within the gate of the table of rev-b, which the row
#   shows; above it, "OVER its gate";
# - "removed": a step of rev-a that the table of rev-b no longer lists;
# - "no value": a step with no number of rev-b that the table of rev-b still lists, or with no
#   reference.
# The step `start`, the loop from its first commands up to its first frame after the data are
# loaded, has no gate: its numbers go to stderr as information.
# It exits with 2 when rev-a or rev-b gives no numbers, and with 1 when a step is "OVER its gate"
# or has "no value".
#
# Two parts of the run work alone, with no build, for the tests of the script
# (crates/zendo-checks/tests/governance/boyscout/perf_compare.rs):
#   .githooks/perf-compare.sh --table <name-a> <name-b> <a.perf> <b.perf>
#       the rows of the table from the lines PERF and PERF-REF of the two files, with the exit
#       codes of the run;
#   .githooks/perf-compare.sh --copy <rev> <folder>
#       the revision in the folder, with the files of the test of this checkout, or of the
#       revision PERF_TEST_FROM, when it has none.
set -eu

usage() {
    echo "usage: .githooks/perf-compare.sh <rev-a> <rev-b>" >&2
    echo "       .githooks/perf-compare.sh --table <name-a> <name-b> <a.perf> <b.perf>" >&2
    echo "       .githooks/perf-compare.sh --copy <rev> <folder>" >&2
    exit 2
}
tab=$(printf '\t')

# The folders of the terminal of the runtime, from the newest layout: the root of the crate of the
# runtime, where the binding lives, the platform in the crate of the runtime (ADR 0049), the
# platform in src (ADR 0045), and the runtime itself from before the move of the platform (#363).
dirs="crates/zendo-runtime/src/runtime crates/zendo-runtime/src/runtime/platform src/runtime/platform src/runtime"

# The folder of the terminal of the runtime in the tree $1.
terminal_dir() {
    for dir in $dirs; do
        [ -f "$1/$dir/terminal.rs" ] && { echo "$dir"; return; }
    done
    echo src/runtime
}

# The files of the test of the checkout $top, or of the revision PERF_TEST_FROM, in the copy $1,
# which has none. A revision PERF_TEST_FROM without the test fails with exit 2 before the copy, so
# that tar, which may take the empty stream of a failed git for an empty archive, gets none; any
# other failure of the copy stops the script.
overlay() {
    into=$(terminal_dir "$1")
    if [ -n "${PERF_TEST_FROM-}" ]; then
        from=""
        for dir in $dirs; do
            git -C "$top" cat-file -e "$PERF_TEST_FROM:$dir/terminal_perf_tests.rs" 2>/dev/null &&
                from=$dir && break
        done
        [ -n "$from" ] || {
            echo "perf-compare: PERF_TEST_FROM $PERF_TEST_FROM has no perf test" >&2
            exit 2
        }
        git -C "$top" archive "$PERF_TEST_FROM" "$from/terminal_perf*_tests.rs" | tar -x -C "$1"
        [ "$from" = "$into" ] || {
            mv "$1/$from"/terminal_perf*_tests.rs "$1/$into/"
            # The folder of the test and each folder above it that it leaves empty go: the copy
            # keeps the folders of its revision.
            [ "$from" = src/runtime ] || (cd "$1" && rmdir -p "$from" 2>/dev/null) || true
        }
    else
        for f in "$top/$(terminal_dir "$top")"/terminal_perf*_tests.rs; do
            cp "$f" "$1/$into/"
        done
    fi
    grep -q '^mod perf;' "$1/$into/terminal.rs" ||
        printf '\n#[cfg(test)]\n#[path = "terminal_perf_tests.rs"]\nmod perf;\n' >>"$1/$into/terminal.rs"
    sed 's/^fn waits_so_with(/pub(super) fn waits_so_with(/' "$1/$into/terminal_tests.rs" >"$1/terminal_tests.rs.new"
    mv "$1/terminal_tests.rs.new" "$1/$into/terminal_tests.rs"
}

# The revision $1 in the new folder $2, with the files of the test of this checkout, or of the
# revision PERF_TEST_FROM, when it has none.
copy() {
    mkdir "$2"
    git -C "$top" archive "$1" | tar -x -C "$2"
    [ -f "$2/$(terminal_dir "$2")/terminal_perf_tests.rs" ] || {
        echo "perf-compare: $1 has no perf test; it gets the test of ${PERF_TEST_FROM:-this checkout}" >&2
        overlay "$2"
    }
}

# The test on the revision $2 in the copy $work/$1; its lines PERF (the numbers of a step in a run)
# and PERF-REF (the reference table of a test) go to $work/$1.perf.
measure() {
    folder=$work/$1
    copy "$2" "$folder"
    echo "perf-compare: $2: build and run in $folder" >&2
    (cd "$folder" && CARGO_INCREMENTAL=0 CARGO_TARGET_DIR="$work/target-$1" ZENDO_PERF_RUNS=3 cargo test --release --workspace --lib -- terminal::perf:: --nocapture --test-threads=1) >"$work/$1.log" 2>&1 ||
        echo "perf-compare: the test of $2 failed" >&2
    # The first line of a test follows the name of the test on its line.
    sed -n -e "s/^.*PERF$tab/PERF$tab/p" -e "s/^.*PERF-REF$tab/PERF-REF$tab/p" "$work/$1.log" >"$work/$1.perf"
    grep -q "^PERF$tab" "$work/$1.perf" || {
        echo "perf-compare: no numbers of $2; the end of its log:" >&2
        tail -n 30 "$work/$1.log" >&2
    }
}

# The rows of the table of part III, with its header, from the lines PERF and PERF-REF of rev-a in
# the file $3 and of rev-b in the file $4, with the names $1 and $2 of the revisions in the header;
# the numbers of the step `start` go to stderr. It returns 2 when a file has no line PERF, and 1
# when a step is "OVER its gate" or has "no value".
table() {
    grep -q "^PERF$tab" "$3" || { echo "perf-compare: $1 gives no numbers" >&2; return 2; }
    grep -q "^PERF$tab" "$4" || { echo "perf-compare: $2 gives no numbers" >&2; return 2; }
    awk -F '\t' -v name_a="$1" -v name_b="$2" '
function ms(v) { return sprintf("%.3f ms", v / 1000) }
function row(ref, gate, verdict) {
    change = ((k in ca) && (k in cb) && ca[k] > 0) ? sprintf("%+.1f %%", (cb[k] - ca[k]) * 100 / ca[k]) : "-"
    print "| " p[1] " | " p[2] " | " (ref > 0 ? ms(ref) : "-") " | " (gate > 0 ? ms(gate) : "-") " | " va " | " vb " | " change " | " verdict " |"
    if (verdict == "OVER its gate" || verdict == "no value") bad++
}
# The verdict of the number of rev-b against a reference and a gate.
function against(ref, gate, fine) {
    if (cb[k] > gate) return "OVER its gate"
    return (fine == "within" && cb[k] + 1000 <= ref) ? "lower the reference" : fine
}
$1 == "PERF-REF" { if (rev == "b") listed[$2 "\t" $3] = 1; next }
{
    key = $2 "\t" $3
    if (!(key in seen)) { seen[key] = 1; order[++n] = key }
    if (rev == "a") {
        if (!(key in ca) || $4 + 0 < ca[key]) ca[key] = $4 + 0
        ref_a[key] = $9 + 0; gate_a[key] = $10 + 0
    } else {
        if (!(key in cb) || $4 + 0 < cb[key]) cb[key] = $4 + 0
        ref_b[key] = $9 + 0; gate_b[key] = $10 + 0
    }
}
END {
    print "| test | step | reference | gate | " name_a " | " name_b " | change | verdict |"
    print "|---|---|---|---|---|---|---|---|"
    for (i = 1; i <= n; i++) {
        k = order[i]; split(k, p, "\t")
        va = (k in ca) ? ms(ca[k]) : "-"
        vb = (k in cb) ? ms(cb[k]) : "-"
        # The step start has no gate: its numbers are information.
        if (p[2] == "start" && ref_a[k] + ref_b[k] == 0) {
            print "perf-compare: " p[1] " start, no gate: " name_a " " va ", " name_b " " vb | "cat 1>&2"
            continue
        }
        if (!(k in cb)) row(ref_a[k], gate_a[k], (k in listed) ? "no value" : "removed")
        else if (ref_a[k] > 0) row(ref_a[k], gate_a[k], against(ref_a[k], gate_a[k], "within"))
        else if (ref_b[k] > 0) row(ref_b[k], gate_b[k], against(ref_b[k], gate_b[k], "new step"))
        else row(0, 0, "no value")
    }
    exit (bad > 0)
}' rev=a "$3" rev=b "$4"
}

case ${1-} in
    --table)
        [ $# -eq 5 ] || usage
        shift
        table "$@"
        exit
        ;;
    --copy)
        [ $# -eq 3 ] || usage
        top=$(git rev-parse --show-toplevel)
        copy "$2" "$3"
        exit
        ;;
esac

[ $# -eq 2 ] || usage
rev_a=$1
rev_b=$2
top=$(git rev-parse --show-toplevel)
sha_a=$(git rev-parse --verify "$rev_a^{commit}")
sha_b=$(git rev-parse --verify "$rev_b^{commit}")
[ -f "$top/$(terminal_dir "$top")/terminal_perf_tests.rs" ] || {
    echo "perf-compare: this checkout has no $(terminal_dir "$top")/terminal_perf_tests.rs" >&2
    exit 2
}

echo "perf-compare: make the machine quiet first: post cpu:perf-measurement on the board, ask the other zendo sessions to pause, and run no other cargo (AGENTS.md, Boyscout review)." >&2

work=$(mktemp -d "${TMPDIR:-/tmp}/zendo-perf.XXXXXX")
cleanup() {
    case $work in
        */zendo-perf.?*) [ -d "$work" ] && rm -rf "$work" ;;
    esac
}
trap cleanup EXIT
trap 'exit 130' INT TERM

measure a "$sha_a"
# The gates come from rev-a: with no numbers of rev-a there is nothing to compare.
grep -q "^PERF$tab" "$work/a.perf" || {
    echo "perf-compare: $rev_a gives no numbers, so no step has a gate" >&2
    exit 2
}
measure b "$sha_b"
grep -q "^PERF$tab" "$work/b.perf" || {
    echo "perf-compare: $rev_b gives no numbers" >&2
    exit 2
}

short_a=$(git rev-parse --short "$sha_a")
short_b=$(git rev-parse --short "$sha_b")
printf '[performance]\ncompared = "%s %s -> %s %s"\ntable = """\n' "$rev_a" "$short_a" "$rev_b" "$short_b"
table "$rev_a" "$rev_b" "$work/a.perf" "$work/b.perf" >"$work/table" || status=$?
cat "$work/table"
printf '"""\n'
if [ "${status:-0}" -ne 0 ]; then
    echo "perf-compare: a step of $rev_b is not within its gate" >&2
    exit 1
fi
echo "perf-compare: each step of $rev_b is within its gate" >&2
