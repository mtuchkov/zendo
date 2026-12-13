#!/bin/sh
# The check of the baselines against a base (issues #223, #227): no number of a baseline of the
# checkout, each file tests/*-baseline.toml, is above its value at the base, and no table of named
# exceptions has a name that the base does not have. CI runs it (.github/workflows/rust.yml, job
# `baselines`) against the merge base of a pull request, or against the commit before a push.
# `cargo test` checks that each number equals the code; this script checks that it did not go up.
# tests/governance/baseline_check.rs checks that each baseline of tests/ is such a file (`--list`).
#
# A key is a line `name = <number>` before the first table of the file; a named exception is a
# line `"name" = { ... }` or `name = { ... }` in a table `[table]`. Any other line that is not
# blank and no comment fails: the check reads no other form. A key is compared with its value in
# the same file at the base, else with its value in any baseline file of the base, so a renamed
# file keeps its numbers. A key or a table that no file of tests/ at the base names in quotes is
# new: its number and its names are the start, also in a file that the base does not have, which
# the pull request that adds its check brings. A key that the tests of the base name and that no
# baseline of the base holds was strict at 0. A key of the base above 0 that no baseline of the
# checkout holds fails, also with its file: a key leaves at 0, so a new name or a deleted file is
# no way around its number.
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

# The baseline files of the base, one on each line.
base_files() {
	git ls-tree "$base" tests/ | awk -F '\t' '$1 ~ / blob / && $2 ~ /^tests\/[^\/]*-baseline\.toml$/ { print $2 }'
}

# The keys of the base as `file name number`, its named exceptions as `table.name`, and the keys
# of the checkout as `name number`, each into a file of $work.
gather() {
	: >"$work/base-keys"
	: >"$work/base-names"
	for file in $(base_files); do
		git show "$base:$file" >"$work/base"
		keys "$work/base" | awk -v f="$file" '{ print f, $0 }' >>"$work/base-keys"
		names "$work/base" >>"$work/base-names"
	done
	: >"$work/head-keys"
	for file in tests/*-baseline.toml; do
		if [ -f "$file" ]; then
			keys "$file" >>"$work/head-keys"
		fi
	done
}

# The value of the key $2 at the base: in the file $1, else in any baseline file of the base.
was() {
	awk -v f="$1" -v k="$2" '
		$1 == f && $2 == k { print $3; found = 1; exit }
		$2 == k && any == "" { any = $3 }
		END { if (!found && any != "") print any }
	' "$work/base-keys"
}

# The check that each key of the base above 0 is still in a baseline of the checkout.
check_gone() {
	bad=0
	while read -r file key value; do
		if [ "$value" -gt 0 ] && ! awk -v k="$key" '$1 == k { found = 1 } END { exit !found }' "$work/head-keys"; then
			echo "✗ \`$key\` of $file was $value at the base, and no baseline of the checkout holds it. A key leaves at 0: fix its items first (#229)."
			bad=1
		fi
	done <"$work/base-keys"
	return "$bad"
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
	keys "$file" >"$work/keys"
	names "$file" >"$work/names"
	while read -r key value; do
		was=$(was "$file" "$key")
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
	if [ "$bad" = 0 ] && ! git cat-file -e "$base:$file" 2>/dev/null; then
		echo "✓ baseline-check: the base has no $file; no key of it is above its value in a baseline of the base"
	elif [ "$bad" = 0 ]; then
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
gather
status=0
for file in tests/*-baseline.toml; do
	if [ -f "$file" ]; then
		check_file "$file" || status=1
	fi
done
check_gone || status=1
exit "$status"
