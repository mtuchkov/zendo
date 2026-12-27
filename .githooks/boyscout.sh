#!/bin/sh
# boyscout.sh <pull request number> <head commit> <base ref>
#
# Each pull request carries the evidence of its boyscout review (AGENTS.md, "Boyscout review";
# .skills/zendo-boyscout/SKILL.md): the file .boyscout/pr-<number>.boyscout. In part I an
# architect reviewed the change against the core and the runtime (TEA); in part II a reviewer
# reviewed it against the discipline of the requirements; a critic agreed with each part. Part III,
# [performance], holds the table of .githooks/perf-compare.sh (field table, with the field
# compared), or, in a pull request of a stack, the number of the top pull request of the stack
# whose file holds it (field top, with the field compared of its run). The check reads the files
# of the head of the pull request, not of the merge with the base, and fails when: the file is
# missing; its field pr, or a field of a part, is wrong; a finding has no part, no severity or no
# outcome; the reviewed commit is not an ancestor of the head; the file is earlier than the
# reviewed commit; the pull request changed a Rust file or a file of docs/ after it (a file that a
# merge brought from the base unchanged does not count); a commit of the base that the reviewed
# commit does not hold modified or deleted a rule file that existed at the reviewed commit:
# AGENTS.md or a file of docs/zendo/internals/ or docs/architecture/decisions/ (a change only in the
# front matter of a decision record does not count; ADR 0041); the head still holds a .boyscout
# file that the base holds; or part III is missing or has a fault. A fault of a table of part III
# at a head: its run (the commit after "->" in the field compared) is no ancestor of the head, or
# a Rust file changed after it; the commit before "->" is no commit of origin/main or of main; it
# has no step, or a step that is not within its gate (its verdict, or its number of the head above
# its gate; "new step" and "removed" pass); or it does not match the tables of references of the
# head and of main: a step of the head with no row, a row "removed" whose step the head lists, a
# row of another verdict whose step the head does not list, a row "new step" whose step main
# lists, a reference other than the one of .githooks/perf-compare.sh, or a gate other than the
# reference +20 %. In a stack, no branch that contains the head holds the file of the top pull
# request with a table with no fault at the head of that branch; the check prints the fault of
# each branch that holds the file. CI runs it in .github/workflows/pr-requirements.yml.
set -eu

pr=$1
head=$2
base=$3
dir=.boyscout
file=$dir/pr-$pr.boyscout

fail() {
    echo "boyscout: $1" >&2
    echo "Run .skills/zendo-boyscout/SKILL.md and commit $file." >&2
    exit 1
}

text=$(git show "$head:$file" 2>/dev/null) || fail "$file is missing"

# The lines of the table `[$1]` of the evidence $2 (the file of the pull request when none): from
# its header to the next header; none for the top level.
table() {
    printf '%s\n' "${2-$text}" | awk -v t="[$1]" 'index($0, "[") == 1 { seen = 1; on = ($0 == t); next } on || (t == "[]" && !seen)'
}

# The value of the field `$2 = "value"` or `$2 = value` of the table `$1` ("" for the top level)
# of the evidence $3 (the file of the pull request when none), without a comment at the end.
field() {
    table "$1" "${3-$text}" | sed -n "s/^$2[[:space:]]*=[[:space:]]*\"\{0,1\}\([^\"#]*[^\"#[:space:]]\)\"\{0,1\}[[:space:]]*\(#.*\)\{0,1\}\$/\1/p" | head -n 1
}

# The files of the paths $3... that the pull request changed between the commit $1 and its head
# $2. A file that a merge brought from the base unchanged is no change of the pull request.
changed_after() {
    from=$1
    to=$2
    shift 2
    fork=$(git merge-base "$to" "$base")
    git -c core.quotePath=false diff --name-only "$from" "$to" -- "$@" | while IFS= read -r f; do
        git diff --quiet "$fork" "$to" -- "$f" || printf ' %s' "$f"
    done
}

[ "$(field '' pr)" = "$pr" ] || fail "the field pr of $file is not $pr"
[ "$(field tea architect)" = done ] || fail "part I: the field architect of [tea] is not \"done\""
[ "$(field tea critic)" = agreed ] || fail "part I: the field critic of [tea] is not \"agreed\""
[ "$(field requirements reviewer)" = done ] || fail "part II: the field reviewer of [requirements] is not \"done\""
[ "$(field requirements critic)" = agreed ] || fail "part II: the field critic of [requirements] is not \"agreed\""

reviewed=$(field '' reviewed)
[ -n "$reviewed" ] || fail "$file names no reviewed commit"
git cat-file -e "$reviewed^{commit}" 2>/dev/null || fail "the reviewed commit $reviewed is not in the history"
git merge-base --is-ancestor "$reviewed" "$head" || fail "the reviewed commit $reviewed is not an ancestor of the head"
# The evidence is not earlier than the review: the last commit that changed it descends from the
# reviewed commit.
written=$(git log -1 --format=%H "$head" -- "$file")
git merge-base --is-ancestor "$reviewed" "$written" || fail "$file was written before the reviewed commit $reviewed"
# The evidence is not earlier than any change of the pull request to a Rust file or to docs/: no
# such file changed after the reviewed commit.
late=$(changed_after "$reviewed" "$head" '*.rs' docs)
[ -z "$late" ] || fail "the pull request changed Rust files or docs/ after the review at $reviewed:$late"

# The rules are not newer than the review (ADR 0041): no commit of the base after the reviewed
# commit modified or deleted a rule file that existed at the reviewed commit. A new file does not
# count, and neither does a change of a decision record that stays in its front matter. A merge
# commit does not count either: a resolution of a conflict that rewrites a rule file inside a merge
# of main goes unseen (an accepted limit).
body() {
    git show "$1" | awk 'NR == 1 && $0 == "---" { front = 1; next } front && $0 == "---" { front = 0; next } !front'
}
changes=$(git -c core.quotePath=false log --no-merges --no-renames --diff-filter=MD --format='commit %H' --name-status "$reviewed..$base" -- \
    AGENTS.md docs/zendo/internals docs/architecture/decisions)
commit=""
while read -r kind f; do
    case $kind in
        commit) commit=$f; continue ;;
        M | D) git cat-file -e "$reviewed:$f" 2>/dev/null || continue ;;
        *) continue ;;
    esac
    case $kind:$f in
        M:docs/architecture/decisions/*) [ "$(body "$commit^:$f")" = "$(body "$commit:$f")" ] && continue ;;
    esac
    fail "$base changed the rule file $f in $commit after the review at $reviewed"
done <<EOF
$changes
EOF

# Part III: the table of the steps, each within its gate, or the top pull request of the stack,
# whose file in a branch holds such a table.
references=crates/zendo-runtime/src/runtime/terminal_perf_reference_tests.rs

# The file of the table of references at the commit $1: beside the binding at the root of the crate
# of the runtime, or, in a commit from before the move of the binding, in the platform of that
# crate, or, from before the crate (ADR 0049), in src/runtime/platform, or, from before the move of
# the platform (#363), in src/runtime.
references_at() {
    for file in "$references" crates/zendo-runtime/src/runtime/platform/terminal_perf_reference_tests.rs src/runtime/platform/terminal_perf_reference_tests.rs; do
        git cat-file -e "$1:$file" 2>/dev/null && { echo "$file"; return; }
    done
    echo src/runtime/terminal_perf_reference_tests.rs
}

# The rows of the steps of the table of part III of the evidence $1.
perf_rows() {
    printf '%s\n' "$1" | awk 'index($0, "[") == 1 { on = ($0 == "[performance]"); next } on && /^\|/' |
        grep -vE '^[|[:space:]-]*$' | grep -vE '\|[[:space:]]*verdict[[:space:]]*\|[[:space:]]*$' || true
}

# The rows of $1 that are not within their gate: a verdict other than "within", "lower the
# reference", "new step" (a step that main has not, with the gate of the head) or "removed" (a step
# that the head has not), or, but for a removed step, a number of the head (the sixth column) that
# is not a number or is above the gate (the fourth column).
over_rows() {
    printf '%s\n' "$1" | awk -F '|' '{
        verdict = $9; gsub(/^[ \t]+|[ \t]+$/, "", verdict)
        number = "^[ \t]*[0-9]+([.][0-9]+)?[ \t]+ms[ \t]*$"
        measured = verdict == "within" || verdict == "lower the reference" || verdict == "new step"
        within = verdict == "removed" || (measured && $5 ~ number && $7 ~ number && $7 + 0 <= $5 + 0)
        if (!within) print
    }'
}

# The steps of the table of references of the perf tests at the commit $1, "test|step|reference in
# ms" a line; none when the commit has no such file. When it reads another number of steps than
# REFERENCE declares, it prints the reason and returns 1.
listed_steps() {
    at=$(references_at "$1")
    listing=$(git show "$1:$at" 2>/dev/null) || return 0
    declared=$(printf '%s\n' "$listing" | sed -n 's/.*REFERENCE:[[:space:]]*\[([^]]*);[[:space:]]*\([0-9][0-9]*\)\].*/\1/p' | head -n 1)
    read_steps=$(printf '%s\n' "$listing" |
        sed -n 's/^[[:space:]]*("\([^"]*\)",[[:space:]]*"\([^"]*\)",[[:space:]]*\([0-9][0-9]*\)),.*/\1|\2|\3/p')
    count=$(printf '%s' "$read_steps" | grep -c '' || true)
    [ "$count" = "$declared" ] || {
        echo "$at of $1 declares ${declared:-no number of} steps in REFERENCE, and the check reads $count"
        return 1
    }
    printf '%s\n' "$read_steps"
}

# What the rows $1 and the tables of references do not agree on, with the steps of the head $2 and
# of main $3 ("test|step|reference in ms" a line): a step of the head with no row; a row "removed"
# whose step the head lists; a row of another verdict whose step the head does not list; a row
# "new step" whose step main lists (perf-compare.sh gives such a step the verdict of the reference
# of main); a reference other than the one that .githooks/perf-compare.sh takes (of the head for a
# "new step", of main for any other row); a gate other than the reference +20 %.
disagree() {
    { printf '%s\n' "$2" | sed 's/^/H|/'; printf '%s\n' "$3" | sed 's/^/M|/'; printf '%s\n' "$1"; } | awk -F '|' '
        function trim(v) { gsub(/^[ \t]+|[ \t]+$/, "", v); return v }
        function us(v) { return int(trim(v) * 1000 + 0.5) }
        $1 == "H" { if ($2 != "") head[$2 "|" $3] = $4; next }
        $1 == "M" { if ($2 != "") main[$2 "|" $3] = $4; next }
        {
            key = trim($2) "|" trim($3); verdict = trim($9); row[key] = 1
            if (verdict == "removed" && (key in head)) print "a removed step that the head lists: " key
            if (verdict != "removed" && !(key in head)) print "a row for a step that the head does not list: " key
            if (verdict == "new step" && (key in main)) print "a new step that main lists: " key
            if (verdict == "new step") { listed = (key in head); ms = head[key] } else { listed = (key in main); ms = main[key] }
            if (!listed) print "no reference of the table of " (verdict == "new step" ? "the head" : "main") " for " key
            else if (us($4) != ms * 1000) print "the reference of " key " is not " ms " ms"
            if (us($5) != us($4) * 6 / 5) print "the gate of " key " is not its reference +20 %"
        }
        END { for (k in head) if (!(k in row)) print "no row for the step " k }'
}

# "ok", or the first fault of the table of part III of the evidence $1 at the head $2: no run, a
# run that is not an ancestor of the head, a Rust file of the pull request changed after the run,
# a commit before "->" in the field compared that is no commit of origin/main or of main, no step, a
# step over its gate, a table of references that the check cannot read, and what the rows and the
# tables of references do not agree on. The table of main is that of the commit before "->", or,
# where that commit has none, the table of the head: .githooks/perf-compare.sh then gives main the
# test of the checkout, or of the revision PERF_TEST_FROM, whose table of references must then be
# that of the head. The commit of main counts only when origin/main or main holds it, not the
# base: the base of the top pull request of a stack is the branch below it, whose commits main
# does not hold yet, and the commit of main can be newer than that branch.
table_faults() {
    compared=$(field performance compared "$1")
    run=$(printf '%s\n' "$compared" | awk '{ print $NF }')
    of_main=$(printf '%s\n' "$compared" | awk '{ for (i = 2; i < NF; i++) if ($(i + 1) == "->") print $i }')
    [ -n "$run" ] || { echo "the field compared of [performance] is empty"; return; }
    git merge-base --is-ancestor "$run" "$2" 2>/dev/null || { echo "the run $run is not an ancestor of the head"; return; }
    late=$(changed_after "$run" "$2" '*.rs')
    [ -z "$late" ] || { echo "the pull request changed Rust files after the run $run:$late"; return; }
    git cat-file -e "$of_main^{commit}" 2>/dev/null || { echo "the field compared names no commit of main before \"->\""; return; }
    in_main=""
    for r in origin/main main; do
        git merge-base --is-ancestor "$of_main" "$r" 2>/dev/null && in_main=$r && break
    done
    [ -n "$in_main" ] || { echo "the commit $of_main before \"->\" in the field compared is not a commit of main"; return; }
    held_rows=$(perf_rows "$1")
    [ -n "$held_rows" ] || { echo "the table of [performance] has no step; run .githooks/perf-compare.sh"; return; }
    over=$(over_rows "$held_rows")
    [ -z "$over" ] || { printf 'a step is over its gate:\n%s\n' "$over"; return; }
    steps=$(listed_steps "$2") || { echo "the table of references of the head cannot be read: $steps"; return; }
    [ -n "$steps" ] || { echo "the head has no table of references in $references"; return; }
    main_steps=$(listed_steps "$of_main") || { echo "the table of references of main cannot be read: $main_steps"; return; }
    unmatched=$(disagree "$held_rows" "$steps" "${main_steps:-$steps}")
    [ -z "$unmatched" ] || { printf 'the table does not match the steps of the head: %s\n' "$unmatched"; return; }
    echo ok
}

printf '%s\n' "$text" | grep -qx '\[performance\]' || fail "part III: $file has no [performance]"
[ -n "$(field performance compared)" ] || fail "part III: the field compared of [performance] is empty"
top=$(field performance top)
if [ -n "$top" ]; then
    case $top in
        "$pr" | *[!0-9]*) fail "part III: the field top of [performance] is not the number of another pull request" ;;
    esac
    # A branch that contains the head holds the file of the top pull request with a table of
    # part III with no fault at the head of that branch: its run then measured the code of the
    # head. The fault of each branch that holds the file goes into the message.
    held=""
    tried=""
    for ref in $(git for-each-ref --format='%(refname)' refs/heads refs/remotes); do
        top_text=$(git show "$ref:$dir/pr-$top.boyscout" 2>/dev/null) || continue
        fault="does not contain the head of this pull request"
        if git merge-base --is-ancestor "$head" "$ref"; then
            fault=$(table_faults "$top_text" "$ref" || true)
        fi
        [ "$fault" = ok ] && held=$ref && break
        name=${ref#refs/heads/}
        tried="$tried
  ${name#refs/remotes/}: ${fault:-the check of the table stopped}"
    done
    [ -n "$held" ] || fail "part III: no branch that contains the head of this pull request holds $dir/pr-$top.boyscout with a table that passes part III at the head of that branch${tried:+:$tried}"
else
    faults=$(table_faults "$text" "$head" || true)
    [ "$faults" = ok ] || fail "part III: ${faults:-the check of the table stopped}"
fi

findings=$(printf '%s\n' "$text" | grep -c '^\[\[finding\]\]' || true)
outcomes=$(printf '%s\n' "$text" | grep -cE '^outcome[[:space:]]*=[[:space:]]*"(fixed|skipped|no change needed)"' || true)
parts=$(printf '%s\n' "$text" | grep -cE '^part[[:space:]]*=[[:space:]]*"(tea|requirements)"' || true)
severities=$(printf '%s\n' "$text" | grep -cE '^severity[[:space:]]*=[[:space:]]*"(high|medium|low)"' || true)
[ "$findings" = "$outcomes" ] || fail "$findings findings in $file, $outcomes with an outcome"
[ "$findings" = "$parts" ] || fail "$findings findings in $file, $parts with a part (tea or requirements)"
[ "$findings" = "$severities" ] || fail "$findings findings in $file, $severities with a severity (high, medium or low)"

stale=""
for f in $(git ls-tree --name-only "$base" -- "$dir/"); do
    case $f in
        *.boyscout) git cat-file -e "$head:$f" 2>/dev/null && stale="$stale $f" ;;
    esac
done
[ -z "$stale" ] || fail "delete the files that $base already holds:$stale"

echo "boyscout: ok: $file, reviewed at $reviewed, $findings findings"
