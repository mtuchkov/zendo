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
# no way around its number. A name that the base held in its table is no new exception, nor in a
# new table when the base held it in a table that the checkout has no more (a renamed table); a
# table that holds a name of the base goes on from the base. A table of the base that held a name leaves
# empty: the checkout keeps its header or one of its names.
#
# Issue #229: a new named exception, or an exception of the base with another end (`issue = <n>`
# or `by_design = "<date>"`), passes only when the body of the pull request has the line
# `Exception approved: <table>.<name>`, which the user reviews, and its end is new: an issue that
# no exception of the base names, or a date of approval not before the date of the base. The
# count of the exceptions, `governance_exceptions`, may rise by the approved new exceptions. CI
# gives the body in the variable PR_BODY; by hand, `--body <file>` gives it.
#
#   .githooks/baseline-check.sh --base <rev> [--body <file>]
#   .githooks/baseline-check.sh --list    (the files that the check reads, one on each line)
set -eu

start=$(pwd)
cd "$(git rev-parse --show-toplevel)"
tab=$(printf '\t')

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
	echo "usage: .githooks/baseline-check.sh --base <rev> [--body <file>] | --list" >&2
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

# The end of each named exception of the TOML file $1, one `table.name<TAB>end` on each line: the
# end is `issue <n>`, `by_design <date>`, or empty.
ends() {
	awk '
		/^\[[^]]+\][ \t]*$/ { table = $0; gsub(/[][ \t]/, "", table); next }
		table != "" && /^[ \t]*("[^"]+"|[A-Za-z0-9_.:-]+)[ \t]*=/ {
			name = $0
			sub(/[ \t]*=.*/, "", name)
			gsub(/^[ \t]*"?|"?[ \t]*$/, "", name)
			end = ""
			if (match($0, /[{,][ \t]*issue[ \t]*=[ \t]*[0-9]+[ \t]*[,}]/)) {
				end = substr($0, RSTART, RLENGTH)
				gsub(/[^0-9]/, "", end)
				end = "issue " end
			} else if (match($0, /[{,][ \t]*by_design[ \t]*=[ \t]*"[^"]*"/)) {
				end = substr($0, RSTART, RLENGTH)
				sub(/^[^"]*"/, "", end)
				sub(/"$/, "", end)
				end = "by_design " end
			}
			print table "." name "\t" end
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
# Each name is printed as it is, also with a space or a letter that is not ASCII.
base_files() {
	git -c core.quotePath=false ls-tree --name-only "$base" tests/ |
		awk '/^tests\/[^\/]*-baseline\.toml$/'
}

# The table headers of the TOML file $1, one on each line.
headers() {
	awk '/^\[[^]]+\][ \t]*$/ { t = $0; gsub(/[][ \t]/, "", t); print t }' "$1"
}

# Into files of $work: the keys of the base as `name number file`, its named exceptions as
# `table.name`, its tables that hold a name as `table file`, and of the checkout the keys as
# `name number`, the names without their table, and the table headers.
gather() {
	base_files >"$work/base-files"
	: >"$work/base-keys"
	: >"$work/base-names"
	: >"$work/base-tables"
	: >"$work/base-ends"
	while IFS= read -r file; do
		[ "$(git cat-file -t "$base:$file")" = blob ] || continue
		git show "$base:$file" >"$work/base"
		keys "$work/base" | f="$file" awk '{ print $0, ENVIRON["f"] }' >>"$work/base-keys"
		names "$work/base" >>"$work/base-names"
		ends "$work/base" >>"$work/base-ends"
		names "$work/base" | f="$file" awk '{ sub(/\..*/, ""); print $0, ENVIRON["f"] }' | sort -u >>"$work/base-tables"
	done <"$work/base-files"
	cut -d . -f 2- "$work/base-names" >"$work/base-held"
	: >"$work/head-keys"
	: >"$work/head-held"
	: >"$work/head-headers"
	for file in tests/*-baseline.toml; do
		if [ -f "$file" ]; then
			keys "$file" >>"$work/head-keys"
			names "$file" | cut -d . -f 2- >>"$work/head-held"
			headers "$file" >>"$work/head-headers"
		fi
	done
}

# The value of the key $2 at the base: in the file $1, else in any baseline file of the base.
was() {
	f="$1" awk -v k="$2" '
		$1 == k {
			file = $0
			sub(/^[^ ]+ [^ ]+ /, "", file)
			if (file == ENVIRON["f"]) { print $2; found = 1; exit }
			if (any == "") any = $2
		}
		END { if (!found && any != "") print any }
	' "$work/base-keys"
}

# The check that each key of the base above 0 is still in a baseline of the checkout.
check_gone() {
	bad=0
	while read -r key value file; do
		if [ "$value" -gt 0 ] && ! awk -v k="$key" '$1 == k { found = 1 } END { exit !found }' "$work/head-keys"; then
			echo "✗ \`$key\` of $file was $value at the base, and no baseline of the checkout holds it. A key leaves at 0: fix its items first (#229)."
			bad=1
		fi
	done <"$work/base-keys"
	return "$bad"
}

# The check that each table of the base that held a name is still a table of the checkout, or
# that one of its names is still in a table: a table leaves empty.
check_tables() {
	bad=0
	while read -r table file; do
		if grep -qxF -- "$table" "$work/head-headers"; then
			continue
		fi
		if grep "^$table\." "$work/base-names" | cut -d . -f 2- | grep -qxF -f "$work/head-held"; then
			continue
		fi
		echo "✗ table [$table] of $file held named exceptions at the base, and no baseline of the checkout holds it or one of its names. A table leaves empty: fix the code of its names first (#229)."
		bad=1
	done <"$work/base-tables"
	return "$bad"
}

# True when the base held the name $2 in the table $1, or, when the base had no table $1, in a
# table that has no header in the checkout: the table that $1 takes the place of.
held() {
	grep -qxF -- "$1.$2" "$work/base-names" && return 0
	grep -q "^$1\." "$work/base-names" && return 1
	t="$1" n="$2" awk '
		FILENAME == ARGV[1] { header[$0] = 1; next }
		{
			table = $0
			sub(/\..*/, "", table)
			name = substr($0, length(table) + 2)
			if (name == ENVIRON["n"] && !(table in header)) found = 1
		}
		END { exit !found }
	' "$work/head-headers" "$work/base-names"
}

# True when the table $1 of the baseline file whose names are in $work/names goes on from the base:
# the base had it, the tests of the base name it, or it holds a name that the base held.
goes_on() {
	grep -q "^$1\." "$work/base-names" || known "$1" ||
		grep "^$1\." "$work/names" | cut -d . -f 2- | grep -qxF -f "$work/base-held"
}

# True when a file of tests/ at the base names $1 in quotes: the check of the base knows it.
known() {
	git grep -q -F -e "\"$1\"" "$base" -- tests
}

# Into $work/approved: the names that the body of the pull request approves, one on each line,
# from each line `Exception approved: <table>.<name>` of the file $body_file or of PR_BODY.
approvals() {
	if [ -n "$body_file" ]; then
		cat -- "$body_file"
	else
		printf '%s\n' "${PR_BODY:-}"
	fi | tr -d '\r' | sed -n "s/^[ $tab]*Exception approved:[ $tab]*//p" | sed "s/[ $tab]*\$//" >"$work/approved"
}

# The end of the exception $1 in the baseline file whose ends are in $work/ends.
end_of() {
	awk -F "$tab" -v n="$1" '$1 == n { print $2; exit }' "$work/ends"
}

# The end of the exception $1 at the base: of the same table and name, else of the same name in
# the table that its table takes the place of.
base_end() {
	awk -F "$tab" -v n="$1" '
		$1 == n { print $2; found = 1; exit }
		substr($1, index($1, ".") + 1) == substr(n, index(n, ".") + 1) && !seen { any = $2; seen = 1 }
		END { if (!found && seen) print any }
	' "$work/base-ends"
}

# Why the end $1 of an approved exception is not new, or nothing: a new end is an issue that no
# exception of the base names, or a date of approval not before the date of the base.
stale_end() {
	case $1 in
	"issue "*)
		if cut -f 2 "$work/base-ends" | grep -qxF -- "$1"; then
			echo "its end, $1, is not new"
		fi
		;;
	by_design\ [0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9])
		if [ "$(echo "${1#by_design }" | tr -d -)" -lt "$(echo "$base_date" | tr -d -)" ]; then
			echo "its end, $1, is not new"
		fi
		;;
	*) echo "its end, ${1:-none}, is no issue and no date" ;;
	esac
}

# The check of the exception $1 of the file $2, of which $3 says what is new: it passes when the
# body of the pull request approves it and its end is new.
admit() {
	end=$(end_of "$1")
	if ! grep -qxF -- "$1" "$work/approved"; then
		echo "✗ $1 of $2 $3. Fix the code in its place; when the user approves the exception, add the line \`Exception approved: $1\` to the body of the pull request, with a new issue or the date of the approval as its end (#229)."
		return 1
	fi
	why=$(stale_end "$end")
	if [ -n "$why" ]; then
		echo "✗ $1 of $2 $3, and $why: an approved exception names a new issue or the date of its approval (#229)."
		return 1
	fi
	echo "✓ baseline-check: $1 of $2 is approved, with the end $end"
}

# The check of the exception $1 of the file $2 that the base held: another end passes only
# approved.
changed() {
	now=$(end_of "$1")
	before=$(base_end "$1")
	if [ "$now" = "$before" ]; then
		return 0
	fi
	admit "$1" "$2" "has the end ${now:-none}, and the base has ${before:-none}"
}

# True when the item $1 of [numbers] is the start of a new key: the base has no value of it, and
# its tests do not name it.
starts() {
	[ -z "$(was "$file" "$1")" ] && ! known "$1"
}

# The check that the count of the exceptions is not above its value at the base and the approved
# new exceptions.
check_count() {
	[ -s "$work/count" ] || return 0
	read -r key value was file <"$work/count"
	admitted=$(wc -l <"$work/admitted" | tr -d ' ')
	if [ "$value" -gt $((was + admitted)) ]; then
		echo "✗ \`$key\` of $file is $value, above $was at the base and its $admitted approved new exceptions. Fix the new exceptions: the count only goes down (#229)."
		return 1
	fi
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
	ends "$file" >"$work/ends"
	while read -r key value; do
		was=$(was "$file" "$key")
		if [ -n "$was" ] && [ "$key" = governance_exceptions ]; then
			echo "$key $value $was $file" >"$work/count"
		elif [ -n "$was" ]; then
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
		if held "$table" "${name#*.}"; then
			changed "$name" "$file" || bad=1
			continue
		fi
		if [ "$table" = numbers ] && starts "${name#*.}"; then
			continue
		fi
		if ! goes_on "$table"; then
			continue
		fi
		if admit "$name" "$file" "is a named exception that the base does not have"; then
			echo "$name" >>"$work/admitted"
		else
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
body_file=""
case $# in
2) [ "$1" = --base ] || usage ;;
4)
	[ "$1" = --base ] && [ "$3" = --body ] || usage
	case $4 in
	/*) body_file=$4 ;;
	*) body_file=$start/$4 ;;
	esac
	[ -f "$body_file" ] || usage
	;;
*) usage ;;
esac
base=$2
if ! git cat-file -e "$base^{commit}" 2>/dev/null; then
	echo "baseline-check: $base is no commit" >&2
	exit 2
fi
base_date=$(git show -s --format=%cs "$base")
gather
approvals
: >"$work/admitted"
: >"$work/count"
status=0
for file in tests/*-baseline.toml; do
	if [ -f "$file" ]; then
		check_file "$file" || status=1
	fi
done
check_gone || status=1
check_tables || status=1
check_count || status=1
exit "$status"
