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
# missing; its field pr, or a field of a part, is wrong; part III is missing, names no run, has no
# step, or has a step that is not within its gate (its verdict, or its number of the head above
# its gate; "new step" and "removed" pass), or does not match the table of references of the
# head (a step of it with no row, or a row "removed" whose step it lists); no branch holds the
# file of the top pull request with such a table, matched against the table of that branch, and
# a field compared that names the head of that branch or an ancestor of it; a finding has no part,
# no severity or no outcome; the reviewed commit is not an ancestor of the head; the file is
# earlier than the reviewed commit; the pull request changed a Rust file or a file of docs/ after
# it (a file that a merge brought from the base unchanged does not count); or the head still holds
# a .boyscout file that the base holds. CI runs it in .github/workflows/pr-requirements.yml.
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

[ "$(field '' pr)" = "$pr" ] || fail "the field pr of $file is not $pr"
[ "$(field tea architect)" = done ] || fail "part I: the field architect of [tea] is not \"done\""
[ "$(field tea critic)" = agreed ] || fail "part I: the field critic of [tea] is not \"agreed\""
[ "$(field requirements reviewer)" = done ] || fail "part II: the field reviewer of [requirements] is not \"done\""
[ "$(field requirements critic)" = agreed ] || fail "part II: the field critic of [requirements] is not \"agreed\""

# Part III: the table of the steps, each within its gate, or the top pull request of the stack,
# whose file in a branch holds such a table.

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

# The steps of the table of references of the perf tests at the commit $1, "test|step" a line.
listed_steps() {
    git show "$1:src/runtime/terminal_perf_reference_tests.rs" 2>/dev/null |
        sed -n 's/^[[:space:]]*("\([^"]*\)",[[:space:]]*"\([^"]*\)",[[:space:]]*[0-9][0-9]*),.*/\1|\2/p'
}

# What the rows $1 and the steps $2 ("test|step" a line) do not agree on: a step with no row, and a
# row "removed" whose step the table of references still lists.
disagree() {
    { printf '%s\n' "$2" | sed 's/^/S|/'; printf '%s\n' "$1"; } | awk -F '|' '
        function trim(v) { gsub(/^[ \t]+|[ \t]+$/, "", v); return v }
        $1 == "S" { if ($2 != "") listed[$2 "|" $3] = 1; next }
        {
            key = trim($2) "|" trim($3); row[key] = 1
            if (trim($9) == "removed" && (key in listed)) print "a removed step that the head lists: " key
        }
        END { for (k in listed) if (!(k in row)) print "no row for the step " k }'
}

# The table of the evidence $1 agrees with the steps of the commit $2, and each of its steps is
# within its gate.
holds_table() {
    held_rows=$(perf_rows "$1")
    [ -n "$held_rows" ] && [ -z "$(over_rows "$held_rows")" ] && [ -z "$(disagree "$held_rows" "$(listed_steps "$2")")" ]
}

printf '%s\n' "$text" | grep -qx '\[performance\]' || fail "part III: $file has no [performance]"
[ -n "$(field performance compared)" ] || fail "part III: the field compared of [performance] is empty"
top=$(field performance top)
if [ -n "$top" ]; then
    case $top in
        "$pr" | *[!0-9]*) fail "part III: the field top of [performance] is not the number of another pull request" ;;
    esac
    # A branch holds the file of the top pull request, whose run (the last word of its field
    # compared) is the head of that branch or an ancestor of it, with a table of the steps of the
    # branch, each within its gate.
    held=""
    for ref in $(git for-each-ref --format='%(objectname)' refs/heads refs/remotes); do
        top_text=$(git show "$ref:$dir/pr-$top.boyscout" 2>/dev/null || true)
        measured=$(field performance compared "$top_text" | awk '{ print $NF }')
        if [ -n "$measured" ] && git merge-base --is-ancestor "$measured" "$ref" 2>/dev/null && holds_table "$top_text" "$ref"; then
            held=$ref
            break
        fi
    done
    [ -n "$held" ] || fail "part III: no branch holds $dir/pr-$top.boyscout with a run of its head and a table of its steps within their gates"
else
    rows=$(perf_rows "$text")
    [ -n "$rows" ] || fail "part III: the table of [performance] has no step; run .githooks/perf-compare.sh"
    over=$(over_rows "$rows")
    [ -z "$over" ] || fail "part III: a step is over its gate:
$over"
    steps=$(listed_steps "$head")
    [ -n "$steps" ] || fail "part III: the head has no table of references in src/runtime/terminal_perf_reference_tests.rs"
    unmatched=$(disagree "$rows" "$steps")
    [ -z "$unmatched" ] || fail "part III: the table does not match the steps of the head: $unmatched"
fi

reviewed=$(field '' reviewed)
[ -n "$reviewed" ] || fail "$file names no reviewed commit"
git cat-file -e "$reviewed^{commit}" 2>/dev/null || fail "the reviewed commit $reviewed is not in the history"
git merge-base --is-ancestor "$reviewed" "$head" || fail "the reviewed commit $reviewed is not an ancestor of the head"
# The evidence is not earlier than the review: the last commit that changed it descends from the
# reviewed commit.
written=$(git log -1 --format=%H "$head" -- "$file")
git merge-base --is-ancestor "$reviewed" "$written" || fail "$file was written before the reviewed commit $reviewed"
# The evidence is not earlier than any change of the pull request to a Rust file or to docs/: no
# such file changed after the reviewed commit. A file that a merge brought from the base unchanged
# is no change of the pull request.
fork=$(git merge-base "$head" "$base")
late=""
for f in $(git diff --name-only "$reviewed" "$head" -- '*.rs' docs); do
    git diff --quiet "$fork" "$head" -- "$f" || late="$late $f"
done
[ -z "$late" ] || fail "the pull request changed Rust files or docs/ after the review at $reviewed:$late"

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
