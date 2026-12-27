#!/bin/sh
# pr-requirements.sh <pull request number>
# pr-requirements.sh --body <file> [--closes <issues>] [--changed <file>]
#
# The description of each pull request to main shall have the section "## Architecture", the
# architecture note of docs/guides/templates/architecture-note.md, with text other than an HTML
# comment (AGENTS.md, "Architecture: the core and the runtime"). When a pull request closes an
# issue of the type Feature or Task, its description shall also have a section
# "## Requirement changes": a list item for each changed requirement, with its ID and a summary,
# and the path of the specification file whose diff holds the change. Each named file shall
# change in the pull request. An HTML comment of the description counts for neither section, as
# GitHub shows none of it. CI runs it in .github/workflows/pr-requirements.yml.
#
# With a number, the script reads the description, the closed issues and the changed files with
# `gh`. With `--body`, it reads the description from a file and needs no network: `--closes`
# gives the closed Features and Tasks as text, for example "#5 (Task)" (none when not given), and
# `--changed` a file of the changed paths, one on each line
# (crates/zendo-checks/tests/governance/pr_requirements.rs).
set -eu

usage() {
    echo "usage: $0 <pull request number> | --body <file> [--closes <issues>] [--changed <file>]" >&2
    exit 2
}

work=$(mktemp -d)
trap 'rm -r "$work"' EXIT

# The description of the pull request number $1 in $work/body; in $need the closed Features and
# Tasks, and in $work/changed the changed files when there is one.
read_pull_request() {
    repo=${GITHUB_REPOSITORY:-$(gh repo view --json nameWithOwner -q .nameWithOwner)}
    gh pr view "$1" -R "$repo" --json body -q .body >"$work/body"
    closes=$(gh pr view "$1" -R "$repo" --json closingIssuesReferences -q '.closingIssuesReferences[].number')
    for n in $closes; do
        type=$(gh api "repos/$repo/issues/$n" -q '.type.name // ""')
        case $type in
            Feature | Task) need="$need #$n ($type)" ;;
        esac
    done
    if [ -n "$need" ]; then
        # The list of files of the API goes by pages and has no limit of 300 files, as
        # `gh pr diff` has.
        gh api --paginate "repos/$repo/pulls/$1/files" -q '.[].filename' >"$work/changed"
    fi
}

need=""
: >"$work/changed"
if [ "${1:-}" = "--body" ]; then
    [ "$#" -ge 2 ] || usage
    cp -- "$2" "$work/body"
    shift 2
    while [ "$#" -gt 0 ]; do
        [ "$#" -ge 2 ] || usage
        case $1 in
            --closes) need=" $2" ;;
            --changed) cp -- "$2" "$work/changed" ;;
            *) usage ;;
        esac
        shift 2
    done
else
    [ "$#" -eq 1 ] || usage
    read_pull_request "$1"
fi

# The description without its HTML comments, into $work/text. A comment with no end runs to the
# end of the description, as in Markdown.
tr -d '\r' <"$work/body" | awk '
    { text = text $0 "\n" }
    END {
        while ((i = index(text, "<!--")) > 0) {
            rest = substr(text, i + 4)
            j = index(rest, "-->")
            if (j == 0) {
                text = substr(text, 1, i - 1)
                break
            }
            text = substr(text, 1, i - 1) substr(rest, j + 3)
        }
        printf "%s", text
    }' >"$work/text"

# The lines of the section "## $1" of the description, up to the next heading "##".
section() {
    awk -v name="## $1" '
        { line = $0; sub(/[[:space:]]+$/, "", line) }
        line == name { on = 1; next }
        /^## / { on = 0 }
        on' "$work/text"
}

note=$(section Architecture | tr -d '[:space:]')
if [ -z "$note" ]; then
    echo "pr-requirements: no section \"## Architecture\" with text other than an HTML comment" >&2
    echo "Add to the description of the pull request the architecture note of" >&2
    echo "docs/guides/templates/architecture-note.md: the section \"## Architecture\", its parts at the level \"###\"." >&2
    exit 1
fi
echo "pr-requirements: the architecture note is there"

fail() {
    echo "pr-requirements: $1" >&2
    echo "Add to the description of the pull request:" >&2
    echo "## Requirement changes" >&2
    echo "- FILES-13 (docs/zendo/files/files-actions.md): f2 renames in the row of the tree." >&2
    exit 1
}

if [ -z "$need" ]; then
    echo "pr-requirements: the pull request closes no Feature or Task: no requirement changes to check"
    exit 0
fi
echo "pr-requirements: closes$need"

items=$(section "Requirement changes" | grep -E '^[-*] ' || true)
[ -n "$items" ] || fail "no section \"## Requirement changes\" with list items"
printf '%s\n' "$items" | grep -qE '[A-Z][A-Z0-9]*-[0-9]+' || fail "the section names no requirement ID"

files=$(printf '%s\n' "$items" | grep -oE 'docs/[A-Za-z0-9_./-]+\.md' | sort -u || true)
[ -n "$files" ] || fail "the section names no specification file under docs/"
for f in $files; do
    grep -qxF -- "$f" "$work/changed" || fail "$f is named, but the pull request does not change it"
done
echo "pr-requirements: ok:" $files
