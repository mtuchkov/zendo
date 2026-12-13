#!/bin/sh
# The check of the baselines against a base (issues #223, #227): no number of a baseline of the
# checkout, each file tests/*-baseline.toml, is above its value at the base, and no table of named
# exceptions has a name that the base does not have. CI runs it (.github/workflows/rust.yml, job
# `baselines`) against the merge base of a pull request, or against the commit before a push.
# `cargo test` checks that each number equals the code; this script checks that it did not go up.
# A baseline file that the base does not have is taken as it is, once: in the pull request that
# adds its check. tests/governance/baseline_check.rs checks that each baseline of tests/ is such a
# file (`--list`).
#
# A key is a line `name = <number>` before the first table of the file; a named exception is a
# line `"name" = { ... }` or `name = { ... }` in a table `[table]`. Any other line that is not
# blank and no comment fails: the check reads no other form. A key or a table that no file of tests/
# at the base names in quotes is new: its number and its names are the start. A key that the tests
# of the base name and that the baseline of the base does not hold was strict at 0.
#
#   .githooks/baseline-check.sh --base <rev>
#   .githooks/baseline-check.sh --list    (the files that the check reads, one on each line)
set -eu

cd "$(git rev-parse --show-toplevel)"

# The baseline files of the checkout, one on each line.
files() {
	for file in tests/*-baseline.toml; do
		if [ -f "$file" ]; then
			echo "$file"
		fi
	done
}

work=$(mktemp -d "${TMPDIR:-/tmp}/baseline-check.XXXXXX")
cleanup() {
	case $work in "${TMPDIR:-/tmp}"/baseline-check.*) rm -rf -- "$work" ;; esac
}
trap cleanup EXIT
trap 'exit 1' HUP INT TERM

usage() {
	echo "usage: .githooks/baseline-check.sh --base <rev> | --list" >&2
	exit 2
}

# The keys of the TOML file $1, one `name number` on each line.
keys() {
	awk '
		/^\[/ { exit }
		/^[A-Za-z0-9_]+[ \t]*=[ \t]*[0-9]+[ \t]*(#.*)?$/ {
			line = $0
			sub(/[ \t]*#.*/, "", line)
			split(line, part, "=")
			gsub(/[ \t]/, "", part[1])
			gsub(/[ \t]/, "", part[2])
			print part[1], part[2]
		}
	' "$1"
}

# The named exceptions of the TOML file $1, one `table.name` on each line.
names() {
	awk '
		/^\[[^]]+\][ \t]*$/ { table = $0; gsub(/[][ \t]/, "", table); next }
		table != "" && /^[ \t]*("[^"]+"|[A-Za-z0-9_.:-]+)[ \t]*=/ {
			name = $0
			sub(/[ \t]*=.*/, "", name)
			gsub(/^[ \t]*"?|"?[ \t]*$/, "", name)
			print table "." name
		}
	' "$1"
}

# The numbers of the lines of the TOML file $1 that the check cannot read: each line shall be
# blank, a comment, a key before the first table, a table header, or a name in a table.
unread() {
	awk '
		/^[ \t]*(#.*)?$/ { next }
		/^\[[A-Za-z0-9_]+\][ \t]*$/ { table = 1; next }
		!table && /^[A-Za-z0-9_]+[ \t]*=[ \t]*[0-9]+[ \t]*(#.*)?$/ { next }
		table && /^[ \t]*("[^"]+"|[A-Za-z0-9_]+)[ \t]*=[ \t]*\{.*\}[ \t]*(#.*)?$/ { next }
		{ print NR }
	' "$1"
}

# True when a file of tests/ at the base names $1 in quotes: the check of the base knows it.
known() {
	git grep -q -F -e "\"$1\"" "$base" -- tests
}

# The check of the baseline file $1 against its version at the base.
check_file() {
	file=$1
	bad=0
	for n in $(unread "$file"); do
		echo "✗ line $n of $file: the check cannot read it. Write \`name = <number>\` before the first table, \`[table]\`, or \`\"name\" = { ... }\` in a table."
		bad=1
	done
	if ! git show "$base:$file" >"$work/base" 2>/dev/null; then
		if [ "$bad" = 0 ]; then
			echo "✓ baseline-check: the base has no $file, so it has no number to compare"
		fi
		return "$bad"
	fi
	keys "$work/base" >"$work/base-keys"
	names "$work/base" >"$work/base-names"
	keys "$file" >"$work/keys"
	names "$file" >"$work/names"
	while read -r key value; do
		was=$(awk -v k="$key" '$1 == k { print $2 }' "$work/base-keys")
		if [ -n "$was" ]; then
			if [ "$value" -gt "$was" ]; then
				echo "✗ \`$key\` of $file is $value, above $was at the base. Fix the new items: a number does not go up (#229)."
				bad=1
			fi
		elif known "$key" && [ "$value" -gt 0 ]; then
			echo "✗ \`$key\` of $file is $value, and the base had no line: it was strict at 0. Fix the new items."
			bad=1
		fi
	done <"$work/keys"
	while read -r name; do
		table=${name%%.*}
		if grep -qxF -- "$name" "$work/base-names"; then
			continue
		fi
		if grep -q "^$table\." "$work/base-names" || known "$table"; then
			echo "✗ $name of $file is a named exception that the base does not have. Fix the code in its place (#229)."
			bad=1
		fi
	done <"$work/names"
	if [ "$bad" = 0 ]; then
		echo "✓ baseline-check: no number of $file is above the base, and no named exception is new"
	fi
	return "$bad"
}

if [ $# -eq 1 ] && [ "$1" = --list ]; then
	files
	exit 0
fi
[ $# -eq 2 ] && [ "$1" = --base ] || usage
base=$2
if ! git cat-file -e "$base^{commit}" 2>/dev/null; then
	echo "baseline-check: $base is no commit" >&2
	exit 2
fi
status=0
for file in tests/*-baseline.toml; do
	if [ -f "$file" ]; then
		check_file "$file" || status=1
	fi
done
exit "$status"
