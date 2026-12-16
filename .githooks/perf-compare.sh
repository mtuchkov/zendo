#!/bin/sh
# perf-compare.sh <rev-a> <rev-b>
#
# Part III of the boyscout review (AGENTS.md, "Boyscout review"; .skills/zendo-boyscout/SKILL.md):
# compares the acceptance test of the time budget (src/runtime/terminal_perf_tests.rs, BUDGET-1,
# BUDGET-6) on two revisions, usually `origin/main` and the head of the top pull request of a
# stack. AGENTS.md says when it runs, on which machine, and where its table goes.
#
# Each revision goes into a folder of its own (git archive) with a target of its own, in a folder
# of `mktemp -d` under $TMPDIR (or /tmp), which the script removes at its end; two release builds
# take some GB there. A revision without the test gets the files of the test of this checkout, with
# `mod perf` in src/runtime/terminal.rs and `pub(super)` on `waits_so_with` of
# src/runtime/terminal_tests.rs. Each revision runs
# `cargo test --release --lib -- runtime::terminal::perf --nocapture --test-threads=1`.
#
# The script prints the part [performance] of the .boyscout file: for each step the reference and
# the gate, only from the table of rev-a, the longest cycle of rev-a and of rev-b (for each step
# the least of the runs of the test: each step keeps its best of up to three runs), the change,
# and the verdict of rev-b: "within", "lower the reference" (faster than the reference by a whole
# millisecond or more), "OVER its gate" (above the gate), or "no value" (a step that one side has
# not, or that has no reference in rev-a). The step `start`, the start of the app, has no gate: its
# numbers go to stderr as information. It exits with 2 when rev-a gives no numbers, and with 1
# when a step of rev-b is not within its gate.
set -eu

[ $# -eq 2 ] || {
    echo "usage: .githooks/perf-compare.sh <rev-a> <rev-b>" >&2
    exit 2
}
rev_a=$1
rev_b=$2
tab=$(printf '\t')
top=$(git rev-parse --show-toplevel)
sha_a=$(git rev-parse --verify "$rev_a^{commit}")
sha_b=$(git rev-parse --verify "$rev_b^{commit}")
[ -f "$top/src/runtime/terminal_perf_tests.rs" ] || {
    echo "perf-compare: this checkout has no src/runtime/terminal_perf_tests.rs" >&2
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

# The files of the test of this checkout in the copy $1, which has none.
overlay() {
    for f in "$top"/src/runtime/terminal_perf*_tests.rs; do
        cp "$f" "$1/src/runtime/"
    done
    grep -q '^mod perf;' "$1/src/runtime/terminal.rs" ||
        printf '\n#[cfg(test)]\n#[path = "terminal_perf_tests.rs"]\nmod perf;\n' >>"$1/src/runtime/terminal.rs"
    sed 's/^fn waits_so_with(/pub(super) fn waits_so_with(/' "$1/src/runtime/terminal_tests.rs" >"$1/terminal_tests.rs.new"
    mv "$1/terminal_tests.rs.new" "$1/src/runtime/terminal_tests.rs"
}

# The test on the revision $2 in the copy $work/$1; its lines PERF go to $work/$1.perf.
measure() {
    copy=$work/$1
    mkdir "$copy"
    git -C "$top" archive "$2" | tar -x -C "$copy"
    [ -f "$copy/src/runtime/terminal_perf_tests.rs" ] || {
        echo "perf-compare: $2 has no perf test; it gets the test of this checkout" >&2
        overlay "$copy"
    }
    echo "perf-compare: $2: build and run in $copy" >&2
    (cd "$copy" && CARGO_INCREMENTAL=0 CARGO_TARGET_DIR="$work/target-$1" cargo test --release --lib -- runtime::terminal::perf --nocapture --test-threads=1) >"$work/$1.log" 2>&1 ||
        echo "perf-compare: the test of $2 failed" >&2
    # The first line of a test follows the name of the test on its line.
    sed -n "s/^.*PERF$tab/PERF$tab/p" "$work/$1.log" >"$work/$1.perf"
    [ -s "$work/$1.perf" ] || {
        echo "perf-compare: no numbers of $2; the end of its log:" >&2
        tail -n 30 "$work/$1.log" >&2
    }
}

measure a "$sha_a"
# The gates come only from rev-a: with no numbers of rev-a there is nothing to compare.
[ -s "$work/a.perf" ] || {
    echo "perf-compare: $rev_a gives no numbers, so no step has a gate" >&2
    exit 2
}
measure b "$sha_b"

short_a=$(git rev-parse --short "$sha_a")
short_b=$(git rev-parse --short "$sha_b")
printf '[performance]\ncompared = "%s %s -> %s %s"\ntable = """\n' "$rev_a" "$short_a" "$rev_b" "$short_b"
awk -F '\t' -v name_a="$rev_a" -v name_b="$rev_b" '
function ms(v) { return sprintf("%.3f ms", v / 1000) }
{
    key = $2 "\t" $3
    if (!(key in seen)) { seen[key] = 1; order[++n] = key }
    if (rev == "a") {
        if (!(key in ca) || $4 + 0 < ca[key]) ca[key] = $4 + 0
        ref[key] = $9 + 0; gate[key] = $10 + 0
    } else if (!(key in cb) || $4 + 0 < cb[key]) cb[key] = $4 + 0
}
END {
    print "| test | step | reference | gate | " name_a " | " name_b " | change | verdict |"
    print "|---|---|---|---|---|---|---|---|"
    for (i = 1; i <= n; i++) {
        k = order[i]; split(k, p, "\t")
        va = (k in ca) ? ms(ca[k]) : "-"
        vb = (k in cb) ? ms(cb[k]) : "-"
        # The start of the app has no gate: its numbers are information.
        if (p[2] == "start" && ref[k] == 0) {
            print "perf-compare: " p[1] " start, no gate: " name_a " " va ", " name_b " " vb | "cat 1>&2"
            continue
        }
        gated = (k in ca) && ref[k] > 0
        change = ((k in ca) && (k in cb) && ca[k] > 0) ? sprintf("%+.1f %%", (cb[k] - ca[k]) * 100 / ca[k]) : "-"
        if (!gated || !(k in cb)) verdict = "no value"
        else if (cb[k] > gate[k]) verdict = "OVER its gate"
        else if (cb[k] + 1000 <= ref[k]) verdict = "lower the reference"
        else verdict = "within"
        print "| " p[1] " | " p[2] " | " (gated ? ms(ref[k]) : "-") " | " (gated ? ms(gate[k]) : "-") " | " va " | " vb " | " change " | " verdict " |"
        if (verdict != "within" && verdict != "lower the reference") bad++
    }
    exit (bad > 0)
}' rev=a "$work/a.perf" rev=b "$work/b.perf" >"$work/table" || status=1
cat "$work/table"
printf '"""\n'
if [ "${status:-0}" -ne 0 ]; then
    echo "perf-compare: a step of $rev_b is not within its gate" >&2
    exit 1
fi
echo "perf-compare: each step of $rev_b is within its gate" >&2
