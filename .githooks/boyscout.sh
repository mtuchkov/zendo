#!/bin/sh
# boyscout.sh <pull request number> <head commit> <base ref>
#
# Each pull request carries the evidence of its boyscout review (AGENTS.md, "Boyscout review";
# .skills/zendo-boyscout/SKILL.md): the file .boyscout/pr-<number>.boyscout. In part I an
# architect reviewed the change against the core and the runtime (TEA); in part II a reviewer
# reviewed it against the discipline of the requirements; a critic agreed with each part. The
# check reads the files of the head of the pull request, not of the merge with the base, and fails
# when: the file is missing; its field pr, or a field of a part, is wrong; a finding has no part,
# no severity or no outcome; the reviewed commit is not an ancestor of the head; the file is earlier than the
# reviewed commit; the pull request changed a Rust file or a file of docs/ after it (a file that a
# merge brought from the base unchanged does not count); a commit of the base that the reviewed
# commit does not hold modified or deleted a rule file that existed at the reviewed commit:
# AGENTS.md or a file of docs/zendo/internals/ or docs/architecture/decisions/ (a change only in the
# front matter of a decision record does not count; ADR 0041); or the head still holds a .boyscout
# file that the base holds. CI runs it in .github/workflows/pr-requirements.yml.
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

# The lines of the table `[$1]`: from its header to the next header; none for the top level.
table() {
    printf '%s\n' "$text" | awk -v t="[$1]" 'index($0, "[") == 1 { seen = 1; on = ($0 == t); next } on || (t == "[]" && !seen)'
}

# The value of the field `$2 = "value"` or `$2 = value` of the table `$1` ("" for the top level),
# without a comment at the end.
field() {
    table "$1" | sed -n "s/^$2[[:space:]]*=[[:space:]]*\"\{0,1\}\([^\"#]*[^\"#[:space:]]\)\"\{0,1\}[[:space:]]*\(#.*\)\{0,1\}\$/\1/p" | head -n 1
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
# such file changed after the reviewed commit. A file that a merge brought from the base unchanged
# is no change of the pull request.
fork=$(git merge-base "$head" "$base")
late=""
changed=$(git -c core.quotePath=false diff --name-only "$reviewed" "$head" -- '*.rs' docs)
while IFS= read -r f; do
    [ -n "$f" ] || continue
    git diff --quiet "$fork" "$head" -- "$f" || late="$late $f"
done <<EOF
$changed
EOF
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
