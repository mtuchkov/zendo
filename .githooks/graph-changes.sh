#!/bin/sh
# The changes of the app graph from a base to the checkout, as the text of a comment of a pull
# request (issue #228, ADR 0040). The workflow Graph changes (.github/workflows/graph-changes.yml)
# runs it against the merge base and posts the text;
# crates/zendo-checks/tests/governance/graph_changes.rs checks it.
#
# Usage: .githooks/graph-changes.sh --base <rev>
#
# It reads two files that `cargo test` keeps equal to the code: the edges of
# tests/app-graph-top.dot, one per top module of src/ or component of src/core, each a line
# `"a" -> "b" [label="<count>"];`, and the keys of tests/graph-baseline.toml, each a line
# `name = <number>` before its first table. It prints the edges that the checkout adds, removes or
# counts again, and each key whose number changed; the named exceptions of the tables of the
# baseline show only through the key `governance_exceptions`. When nothing changed, it prints
# nothing. Both files must exist in the checkout; at the base, a file that is not there has no
# edge and no key. A base that is no commit, or an edge line or a key line of another form, fails.
set -eu

TOP=tests/app-graph-top.dot
BASELINE=tests/graph-baseline.toml

if [ "$#" -ne 2 ] || [ "$1" != "--base" ]; then
    echo "usage: $0 --base <rev>" >&2
    exit 2
fi
base=$2
if ! git rev-parse --verify -q "$base^{commit}" >/dev/null; then
    echo "graph-changes: no commit $base" >&2
    exit 2
fi
for file in "$TOP" "$BASELINE"; do
    if [ ! -f "$file" ]; then
        echo "graph-changes: the checkout has no $file" >&2
        exit 2
    fi
done
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT

# The edges of the top graph `$1` (its text on stdin): `a|b|count`, sorted. An edge line of
# another form fails, so that a new form of the lines of the test does not empty the comment.
edges() {
    cat >"$work/$1.dot"
    other=$(grep -e '->' "$work/$1.dot" | grep -v '^ *"[^"][^"]*" -> "[^"][^"]*" \[label="[0-9][0-9]*"\];$' || true)
    if [ -n "$other" ]; then
        printf 'graph-changes: an edge line of another form in %s at %s:\n%s\n' "$TOP" "$1" "$other" >&2
        exit 1
    fi
    sed -n 's/^ *"\([^"][^"]*\)" -> "\([^"][^"]*\)" \[label="\([0-9][0-9]*\)"\];$/\1|\2|\3/p' "$work/$1.dot" | sort
}

# The keys of the baseline `$1` (its text on stdin), before its first table: `name|number`,
# sorted. A line there that is no key, no comment and not blank fails, as an edge line does.
keys() {
    sed '/^\[/,$d' >"$work/$1.toml"
    other=$(grep -v -e '^[A-Za-z_][A-Za-z0-9_]* = [0-9][0-9]*$' -e '^#' -e '^ *$' "$work/$1.toml" || true)
    if [ -n "$other" ]; then
        printf 'graph-changes: a line of another form in %s at %s:\n%s\n' "$BASELINE" "$1" "$other" >&2
        exit 1
    fi
    sed -n 's/^\([A-Za-z_][A-Za-z0-9_]*\) = \([0-9][0-9]*\)$/\1|\2/p' "$work/$1.toml" | sort
}

# The file `$1` at the base, or nothing when the base does not have it.
at_base() {
    if git cat-file -e "$base:$1" 2>/dev/null; then
        git show "$base:$1"
    fi
}

at_base "$TOP" >"$work/old-top"
edges base <"$work/old-top" >"$work/old-edges"
edges head <"$TOP" >"$work/new-edges"
at_base "$BASELINE" >"$work/old-baseline"
keys base <"$work/old-baseline" >"$work/old-keys"
keys head <"$BASELINE" >"$work/new-keys"

# The pairs `a|b` of an edge file.
pairs() {
    cut -d'|' -f1,2 "$1" | sort -u
}
pairs "$work/old-edges" >"$work/old-pairs"
pairs "$work/new-edges" >"$work/new-pairs"

# The edges of file `$2` whose pair is in the list `$1`, as items of a list.
items() {
    awk -F'|' 'FILENAME == ARGV[1] { want[$0] = 1; next } ($1 "|" $2) in want { printf "- `%s` → `%s` (%s)\n", $1, $2, $3 }' "$1" "$2"
}
comm -13 "$work/old-pairs" "$work/new-pairs" >"$work/added-pairs"
comm -23 "$work/old-pairs" "$work/new-pairs" >"$work/removed-pairs"
items "$work/added-pairs" "$work/new-edges" >"$work/added"
items "$work/removed-pairs" "$work/old-edges" >"$work/removed"
awk -F'|' 'FILENAME == ARGV[1] { old[$1 "|" $2] = $3; next }
    ($1 "|" $2) in old && old[$1 "|" $2] != $3 { printf "- `%s` → `%s`: %s → %s\n", $1, $2, old[$1 "|" $2], $3 }' \
    "$work/old-edges" "$work/new-edges" >"$work/counted"
awk -F'|' 'FILENAME == ARGV[1] { old[$1] = $2; next } { new[$1] = $2 }
    END {
        for (k in old) if (!(k in new)) printf "| `%s` | %s | — |\n", k, old[k]
        for (k in new) if (!(k in old)) printf "| `%s` | — | %s |\n", k, new[k]
            else if (old[k] != new[k]) printf "| `%s` | %s | %s |\n", k, old[k], new[k]
    }' "$work/old-keys" "$work/new-keys" | sort >"$work/keys"

if [ ! -s "$work/added" ] && [ ! -s "$work/removed" ] && [ ! -s "$work/counted" ] && [ ! -s "$work/keys" ]; then
    exit 0
fi

# A part of the comment: its heading `$1` and the lines of file `$2`, when it has any.
part() {
    if [ -s "$2" ]; then
        printf '\n%s\n\n' "$1"
        cat "$2"
    fi
}
echo "<!-- graph-changes -->"
echo "## Changes of the app graph"
echo
echo "From the merge base to the head: the edges of \`$TOP\` between the top modules of \`src/\` and the components of \`src/core\`, with the number of pairs of nodes in each, and the numbers of \`$BASELINE\` before its tables."
part "### Added edges" "$work/added"
part "### Removed edges" "$work/removed"
part "### Edges counted again" "$work/counted"
if [ -s "$work/keys" ]; then
    printf '\n### Numbers of the baseline\n\n| Key | Base | Head |\n| --- | ---: | ---: |\n'
    cat "$work/keys"
fi
