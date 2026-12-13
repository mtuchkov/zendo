#!/bin/sh
# The format check of ADR 0040: each tracked .rs file of src/, tests/ and build.rs that is not in
# tests/unformatted-files.txt equals the output of rustfmt of Rust 1.100.1 for it, and each listed
# file differs from that output. CI runs it (.github/workflows/rust.yml, job `format`); run it by
# hand before a push. `cargo test` checks only the list itself (tests/governance/format_list.rs).
#
#   .githooks/format-check.sh                  check the files of the checkout
#   .githooks/format-check.sh --base <rev>     the check, and fail when the list has a line that
#                                              the list of <rev> does not have
#   .githooks/format-check.sh --fix <file>...  format each file and delete its line from the list
#   .githooks/format-check.sh --self-test      run the check on two files in a temporary folder
set -eu

TOOLCHAIN=1.100.1
VERSION="rustfmt 1.11.0-stable (20ddd01716 2026-11-25)"
INSTALL="rustup toolchain install $TOOLCHAIN --profile minimal -c rustfmt"
LIST=tests/unformatted-files.txt

self=$(cd "$(dirname "$0")" && pwd)/$(basename "$0")
start=$(pwd)
cd "$(git rev-parse --show-toplevel)"

work=$(mktemp -d "${TMPDIR:-/tmp}/format-check.XXXXXX")
cleanup() {
	case $work in "${TMPDIR:-/tmp}"/format-check.*) rm -rf -- "$work" ;; esac
}
trap cleanup EXIT
trap 'exit 1' HUP INT TERM

usage() {
	echo "usage: .githooks/format-check.sh [--base <rev> | --fix <file>... | --self-test]" >&2
	exit 2
}

# The pinned rustfmt, or a failure that names the command that installs it.
need_rustfmt() {
	found=$(RUSTUP_AUTO_INSTALL=0 rustfmt "+$TOOLCHAIN" --version 2>/dev/null) || found=""
	if [ "$found" != "$VERSION" ]; then
		echo "format-check: the check needs $VERSION; found: ${found:-none}." >&2
		echo "Install it with: $INSTALL" >&2
		exit 1
	fi
}

# The file $1 as the pinned rustfmt formats it. rustfmt reads stdin, so it follows no `mod`, and
# --config-path /dev/null keeps out a rustfmt.toml of a folder above the checkout.
formatted() {
	RUSTUP_AUTO_INSTALL=0 rustfmt "+$TOOLCHAIN" --edition 2024 --config-path /dev/null --emit stdout <"$1"
}

# The tracked files and the lines of the list, each sorted.
read_files() {
	if [ ! -f "$LIST" ]; then
		echo "format-check: $LIST is missing" >&2
		exit 1
	fi
	git ls-files -- 'src/*.rs' 'tests/*.rs' build.rs | LC_ALL=C sort >"$work/tracked"
	LC_ALL=C sort -u "$LIST" >"$work/listed"
}

check() {
	bad=0
	LC_ALL=C comm -13 "$work/tracked" "$work/listed" >"$work/stale"
	LC_ALL=C comm -23 "$work/tracked" "$work/listed" >"$work/unlisted"
	LC_ALL=C comm -12 "$work/tracked" "$work/listed" >"$work/kept"
	while IFS= read -r f; do
		echo "✗ $f: the list names it, and git tracks no such .rs file of src/, tests/ or build.rs"
		bad=1
	done <"$work/stale"
	while IFS= read -r f; do
		if ! formatted "$f" >"$work/out" 2>"$work/err"; then
			echo "✗ $f: rustfmt cannot format it:"
			sed 's/^/    /' "$work/err"
			bad=1
		elif ! cmp -s "$work/out" "$f"; then
			echo "✗ $f: rustfmt changes it. Format it with: .githooks/format-check.sh --fix $f"
			bad=1
		fi
	done <"$work/unlisted"
	while IFS= read -r f; do
		if formatted "$f" >"$work/out" 2>/dev/null && cmp -s "$work/out" "$f"; then
			echo "✗ $f: it is formatted, and the list still names it. Delete its line from $LIST."
			bad=1
		fi
	done <"$work/kept"
	if [ "$bad" = 0 ]; then
		echo "✓ format-check: $(wc -l <"$work/unlisted" | tr -d ' ') files have the format of rustfmt; $(wc -l <"$work/kept" | tr -d ' ') listed files wait for it"
	fi
	return "$bad"
}

# The list of the checkout has no line that the list of the commit $1 does not have.
check_base() {
	if ! git cat-file -e "$1^{commit}" 2>/dev/null; then
		echo "format-check: $1 is no commit" >&2
		exit 2
	fi
	if ! git show "$1:$LIST" >"$work/base" 2>/dev/null; then
		echo "✓ format-check: $1 has no $LIST, so the list has no line to compare"
		return 0
	fi
	LC_ALL=C sort -u "$work/base" -o "$work/base"
	LC_ALL=C comm -13 "$work/base" "$work/listed" >"$work/gained"
	if [ -s "$work/gained" ]; then
		echo "✗ the list has lines that the list of $1 does not have:"
		sed 's/^/    /' "$work/gained"
		echo "A new, moved or renamed file gets formatted, not listed: .githooks/format-check.sh --fix <file>"
		return 1
	fi
	echo "✓ format-check: the list has no line that the list of $1 does not have"
}

# The path from the root of the repository of the file $1, a path from the folder where the script
# started; empty when $1 is outside the repository or names no single file.
repo_path() {
	found=$(cd "$start" && git ls-files --full-name --cached --others -- ":(literal)$1" 2>/dev/null) || found=""
	case $found in *"
"*) found="" ;; esac
	printf '%s' "$found"
}

# Write the formatted text into each file, and delete its line from the list.
fix() {
	status=0
	for arg in "$@"; do
		f=$(repo_path "$arg")
		if [ -z "$f" ] || [ ! -f "$f" ]; then
			echo "✗ $arg: no file of this repository"
			status=1
		elif ! formatted "$f" >"$work/out" 2>"$work/err"; then
			echo "✗ $f: rustfmt cannot format it:"
			sed 's/^/    /' "$work/err"
			status=1
		else
			cmp -s "$work/out" "$f" || cat "$work/out" >"$f"
			if [ -f "$LIST" ]; then
				grep -vxF -- "$f" "$LIST" >"$work/list" || true
				cmp -s "$work/list" "$LIST" || cat "$work/list" >"$LIST"
			fi
			echo "✓ $f: formatted, and not in the list"
		fi
	done
	return "$status"
}

# One case of the self-test: the list of the test folder holds the words of $3, and the check
# with the options after $3 shall end with $1 (pass or fail).
expect() {
	want=$1
	what=$2
	for line in $3; do printf '%s\n' "$line"; done >"$repo/$LIST"
	shift 3
	if (cd "$repo" && sh "$self" "$@") >"$work/self.out" 2>&1; then got=pass; else got=fail; fi
	if [ "$got" = "$want" ]; then
		echo "✓ self-test: $what"
	else
		echo "✗ self-test: $what: the check shall $want, and it did $got:"
		sed 's/^/    /' "$work/self.out"
		failed=1
	fi
}

# The check on a formatted file a.rs and an unformatted file b.rs, in a repository of their own
# whose first commit has an empty list.
self_test() {
	repo=$work/repo
	failed=0
	mkdir -p "$repo/src" "$repo/tests"
	printf 'fn main() {}\n' >"$repo/src/a.rs"
	printf 'fn  main( ){}\n' >"$repo/src/b.rs"
	: >"$repo/$LIST"
	git -C "$repo" init -q
	git -C "$repo" add -A
	git -C "$repo" -c user.name=format-check -c user.email=format-check@localhost -c commit.gpgsign=false \
		-c core.hooksPath=/dev/null commit -q --no-verify -m base
	expect pass "a formatted file and a listed file that rustfmt changes pass" "src/b.rs"
	expect fail "a file that rustfmt changes and that the list does not name fails" ""
	expect fail "a listed file that is formatted fails" "src/a.rs src/b.rs"
	expect fail "a line that names no tracked file fails" "src/b.rs src/c.rs"
	expect fail "a line that the list of the base does not have fails" "src/b.rs" --base HEAD
	printf 'fn  main( ){}\n' >"$work/outside.rs"
	expect fail "--fix of a file outside the repository fails" "src/b.rs" --fix "$work/outside.rs"
	expect pass "--fix formats a file, named by any path, and deletes its line" "src/b.rs" --fix "$repo/src/../src/b.rs"
	if [ -s "$repo/$LIST" ] || ! formatted "$repo/src/b.rs" | cmp -s - "$repo/src/b.rs"; then
		echo "✗ self-test: after --fix, src/b.rs is formatted and the list is empty"
		failed=1
	fi
	expect pass "after --fix the check passes against the base" "" --base HEAD
	return "$failed"
}

case "${1:-}" in
--self-test)
	[ $# -eq 1 ] || usage
	need_rustfmt
	self_test
	;;
--fix)
	shift
	[ $# -gt 0 ] || usage
	need_rustfmt
	fix "$@"
	;;
--base)
	[ $# -eq 2 ] || usage
	need_rustfmt
	read_files
	status=0
	check || status=1
	check_base "$2" || status=1
	exit "$status"
	;;
"")
	need_rustfmt
	read_files
	check
	;;
*) usage ;;
esac
