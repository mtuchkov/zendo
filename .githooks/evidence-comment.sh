#!/bin/sh
# Attach the pictures of the screen in a folder to comments of an issue or a pull request
# (Visual evidence, EVID-5, EVID-21). PNG and GIF only, the extension in any case.
#
#   .githooks/evidence-comment.sh <folder> issue <number>
#   .githooks/evidence-comment.sh <folder> pr <number or branch>
#
# <scenario>-before.png and <scenario>-after.png of one scenario go into one comment, the picture
# before first, the extension in any case; so do the two .gif pictures. A name with "-->" is
# skipped, because it would end its hidden mark. A picture before or after with no pair comes alone.
# Each other picture goes into comments of at most 4 pictures. Each comment holds a hidden mark of
# each picture, its name and checksum: a run again posts a picture only when its content differs
# from the newest comment with it, and posts a pair again when one of its pictures changed.
# No folder or no picture: no comment.
# gh 2.99.0 or newer (`--attach`) is necessary; gh takes the repository from the clone or from
# GH_REPO. Never waits for input.

set -eu
LC_ALL=C
export LC_ALL

die() { printf 'evidence-comment: %s\n' "$*" >&2; exit 1; }

[ $# -eq 3 ] || die "usage: evidence-comment.sh <folder> issue|pr <target>"
dir=$1 kind=$2 target=$3
case $kind in issue | pr) ;; *) die "the kind is issue or pr, not '$kind'" ;; esac
shift 3

picture() {
	case ${1##*/} in
	*'-->'*) return 1 ;;
	*.[pP][nN][gG] | *.[gG][iI][fF]) [ -f "$1" ] ;;
	*) return 1 ;;
	esac
}

found=0
for f in "$dir"/*; do
	picture "$f" && found=1 && break
done
[ "$found" = 1 ] || exit 0

gh "$kind" comment --help 2>/dev/null </dev/null | grep -q -- '--attach' ||
	die "gh has no --attach: update gh to 2.99.0 or newer"

posted=$(gh "$kind" view "$target" --json comments -q '.comments[].body' </dev/null)
text='**Visual evidence**: pictures of the screen from test data, before and after the change.'

# The hidden mark of a picture: its name and the checksum of its content.
mark() { printf '<!-- evidence: %s %s -->' "${1##*/}" "$(cksum <"$1" | cut -d ' ' -f 1)"; }

# Whether the newest comment with this picture holds its current content. A line that quotes a
# mark ("> <!-- ...") is no mark.
seen() {
	newest=$(printf '%s\n' "$posted" | grep -F -- "<!-- evidence: ${1##*/} " | grep '^<!-- evidence: ' | tail -n 1)
	case $newest in *"$(mark "$1")"*) return 0 ;; *) return 1 ;; esac
}

# Post one comment with the pictures of "--attach <file>" pairs and the mark of each picture.
post() {
	body=$text
	for a in "$@"; do
		[ "$a" = --attach ] || body="$body
$(mark "$a")"
	done
	gh "$kind" comment "$target" --body "$body" "$@" </dev/null
}

lower() { printf '%s' "$1" | tr 'A-Z' 'a-z'; }

# The picture "<stem>-<stage>.<ext>" with the extension in any case, or nothing.
partner() {
	for g in "$1-$2".*; do
		e=${g##*.}
		[ -f "$g" ] && [ "$g" = "$1-$2.$e" ] && [ "$(lower "$e")" = "$(lower "$3")" ] &&
			{ printf '%s' "$g"; return 0; }
	done
	return 0
}

n=0
for f in "$dir"/*; do
	case ${f##*/} in *'-->'*)
		printf 'evidence-comment: skip %s: "-->" would end its mark\n' "${f##*/}" >&2
		continue
		;;
	esac
	picture "$f" || continue
	ext=${f##*.}
	case ${f##*/} in
	*-before.[pP][nN][gG] | *-before.[gG][iI][fF])
		after=$(partner "${f%-before.*}" after "$ext")
		if [ -n "$after" ]; then
			{ seen "$f" && seen "$after"; } || post --attach "$f" --attach "$after"
		else
			seen "$f" || post --attach "$f"
		fi
		;;
	*-after.[pP][nN][gG] | *-after.[gG][iI][fF])
		# Skip only the picture after that its picture before takes into a pair.
		before=$(partner "${f%-after.*}" before "$ext")
		{ [ -n "$before" ] && [ "$(partner "${f%-after.*}" after "${before##*.}")" = "$f" ]; } ||
			seen "$f" || post --attach "$f"
		;;
	*)
		seen "$f" && continue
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
