#!/bin/sh
# Attach the pictures of the screen in a folder to comments of an issue or a pull request
# (Visual evidence, EVID-5, EVID-21). PNG and GIF only.
#
#   .githooks/evidence-comment.sh <folder> issue <number>
#   .githooks/evidence-comment.sh <folder> pr <number or branch>
#
# <scenario>-before.png and <scenario>-after.png (or .gif) of one scenario go into one comment,
# the picture before first. Each other picture goes into comments of at most 4 pictures.
# No folder or no picture: no comment. gh 2.99.0 or newer (`--attach`) is necessary; gh takes the
# repository from the clone or from GH_REPO. Never waits for input.

set -eu

die() { printf 'evidence-comment: %s\n' "$*" >&2; exit 1; }

[ $# -eq 3 ] || die "usage: evidence-comment.sh <folder> issue|pr <target>"
dir=$1 kind=$2 target=$3
case $kind in issue | pr) ;; *) die "the kind is issue or pr, not '$kind'" ;; esac
shift 3

# The picture of a scenario at a stage (before or after), or nothing.
picture() {
	for ext in png gif; do
		[ -f "$1-$2.$ext" ] && { printf '%s' "$1-$2.$ext"; return; }
	done
	return 0
}

found=0
for f in "$dir"/*.png "$dir"/*.gif; do
	[ -f "$f" ] && found=1 && break
done
[ "$found" = 1 ] || exit 0

gh "$kind" comment --help 2>/dev/null </dev/null | grep -q -- '--attach' ||
	die "gh has no --attach: update gh to 2.99.0 or newer"

body='**Visual evidence**: pictures of the screen from test data, before and after the change.'
post() { gh "$kind" comment "$target" --body "$body" "$@" </dev/null; }

n=0
for f in "$dir"/*; do
	[ -f "$f" ] || continue
	case $f in
	*-before.png | *-before.gif)
		after=$(picture "${f%-before.*}" after)
		if [ -n "$after" ]; then post --attach "$f" --attach "$after"; else post --attach "$f"; fi
		;;
	*-after.png | *-after.gif)
		[ -n "$(picture "${f%-after.*}" before)" ] || post --attach "$f"
		;;
	*.png | *.gif)
		set -- "$@" --attach "$f"
		n=$((n + 1))
		if [ "$n" -eq 4 ]; then
			post "$@"
			set --
			n=0
		fi
		;;
	esac
done
[ "$n" -eq 0 ] || post "$@"
