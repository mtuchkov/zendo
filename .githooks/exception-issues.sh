#!/bin/sh
# The check that no exception of a governance check names a closed issue (issue #229). Each item of
# a table of a baseline file tests/*-baseline.toml that ends with `issue = <number>` waits for that
# issue to remove it: while the item stays, its issue stays open. CI runs it (.github/
# workflows/rust.yml, job `baselines`) with `gh`, which needs the network and a token; `cargo test`
# needs neither: crates/zendo-checks/tests/governance/exceptions.rs checks the form of the items,
# and that this script reads the issues that the check reads (`--list`).
#
#   .githooks/exception-issues.sh           ask GitHub for the state of each issue; fail while one
#                                           is closed, or when GitHub does not give it
#   .githooks/exception-issues.sh --list    each issue of an item, one `number table.name file`
#                                           on each line, in the order of the files
set -eu

cd "$(git rev-parse --show-toplevel)"

usage() {
	echo "usage: .githooks/exception-issues.sh [--list]" >&2
	exit 2
}

# The issues of the items of the baseline files, one `number table.name file` on each line; the
# issue is read with the text of each string blanked, so that a text in a reason is no issue.
issues() {
	for file in tests/*-baseline.toml; do
		[ -f "$file" ] || continue
		f="$file" awk '
			function blank(s,    out, i, c, q, esc) {
				out = ""
				for (i = 1; i <= length(s); i++) {
					c = substr(s, i, 1)
					if (q == "\"" && esc) { esc = 0; c = "x" }
					else if (q == "\"" && c == "\\") { esc = 1; c = "x" }
					else if (q != "" && c != q) { c = "x" }
					else if (q != "") { q = "" }
					else if (c == "\"" || c == "\047") { q = c }
					out = out c
				}
				return out
			}
			/^\[[^]]+\][ \t]*$/ { table = $0; gsub(/[][ \t]/, "", table); next }
			table != "" && /^[ \t]*("[^"]+"|[A-Za-z0-9_.:-]+)[ \t]*=[ \t]*\{/ {
				name = $0
				sub(/[ \t]*=.*/, "", name)
				gsub(/^[ \t]*"?|"?[ \t]*$/, "", name)
				if (match(blank($0), /[{,][ \t]*issue[ \t]*=[ \t]*[0-9]+[ \t]*[,}]/)) {
					n = substr($0, RSTART, RLENGTH)
					gsub(/[^0-9]/, "", n)
					print n, table "." name, ENVIRON["f"]
				}
			}
		' "$file"
	done
}

if [ $# -eq 1 ] && [ "$1" = --list ]; then
	issues
	exit 0
fi
[ $# -eq 0 ] || usage

work=$(mktemp -d "${TMPDIR:-/tmp}/exception-issues.XXXXXX")
cleanup() {
	case $work in "${TMPDIR:-/tmp}"/exception-issues.*) rm -rf -- "$work" ;; esac
}
trap cleanup EXIT
trap 'exit 1' HUP INT TERM

issues >"$work/items"
status=0
count=0
for n in $(cut -d ' ' -f 1 "$work/items" | sort -nu); do
	count=$((count + 1))
	# The items of the issue, each `table.name of file`.
	of=$(awk -v n="$n" '$1 == n { sub(/^[^ ]+ /, ""); sub(/ /, " of "); print }' "$work/items" | paste -sd ',' - | sed 's/,/, /g')
	if ! state=$(gh issue view "$n" --json state --jq .state 2>"$work/error"); then
		echo "✗ issue #$n of $of: GitHub does not give it: $(cat "$work/error")"
		status=1
	elif [ "$state" != OPEN ]; then
		echo "✗ issue #$n is closed, and its exceptions stay: $of. Fix the code of each and remove it, or ask the user for a new issue or for \"by design\" (#229)."
		status=1
	fi
done
if [ "$status" = 0 ]; then
	echo "✓ exception-issues: the $count issues of the exceptions are open"
fi
exit "$status"
