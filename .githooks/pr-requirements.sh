#!/bin/sh
# pr-requirements.sh <pull request number>
#
# When a pull request closes an issue of the type Feature or Task, its description shall have a
# section "## Requirement changes": a list item for each changed requirement, with its ID and a
# summary, and the path of the specification file whose diff holds the change. Each named file
# shall change in the pull request. CI runs it in .github/workflows/pr-requirements.yml.
set -eu

pr=$1
repo=${GITHUB_REPOSITORY:-$(gh repo view --json nameWithOwner -q .nameWithOwner)}

fail() {
    echo "pr-requirements: $1" >&2
    echo "Add to the description of the pull request:" >&2
    echo "## Requirement changes" >&2
    echo "- FILES-13 (docs/zendo/files/files-actions.md): f2 renames in the row of the tree." >&2
    exit 1
}

closes=$(gh pr view "$pr" -R "$repo" --json closingIssuesReferences -q '.closingIssuesReferences[].number')
need=""
for n in $closes; do
    type=$(gh api "repos/$repo/issues/$n" -q '.type.name // ""')
    case $type in
        Feature | Task) need="$need #$n ($type)" ;;
    esac
done
if [ -z "$need" ]; then
    echo "pr-requirements: the pull request closes no Feature or Task: nothing to check"
    exit 0
fi
echo "pr-requirements: closes$need"

section=$(gh pr view "$pr" -R "$repo" --json body -q .body | tr -d '\r' |
    awk '/^## Requirement changes[[:space:]]*$/ { on = 1; next } /^## / { on = 0 } on')
items=$(printf '%s\n' "$section" | grep -E '^[-*] ' || true)
[ -n "$items" ] || fail "no section \"## Requirement changes\" with list items"
printf '%s\n' "$items" | grep -qE '[A-Z][A-Z0-9]*-[0-9]+' || fail "the section names no requirement ID"

files=$(printf '%s\n' "$items" | grep -oE 'docs/[A-Za-z0-9_./-]+\.md' | sort -u || true)
[ -n "$files" ] || fail "the section names no specification file under docs/"
# The list of files of the API goes by pages and has no limit of 300 files, as `gh pr diff` has.
changed=$(gh api --paginate "repos/$repo/pulls/$pr/files" -q '.[].filename')
for f in $files; do
    printf '%s\n' "$changed" | grep -qxF "$f" || fail "$f is named, but the pull request does not change it"
done
echo "pr-requirements: ok:" $files
