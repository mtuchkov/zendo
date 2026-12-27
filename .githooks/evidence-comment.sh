#!/bin/sh
# Attach the pictures of the screen in a folder to comments of an issue or a pull request
# (Visual evidence, EVID-5, EVID-21). PNG and GIF only, the extension in any case.
#
#   .githooks/evidence-comment.sh <folder> issue <number>
#   .githooks/evidence-comment.sh <folder> pr <number or branch>
#
# <scenario>-before.png and <scenario>-after.png of one scenario go into one comment, the picture
# before first; so do the two .gif pictures. Each picture before takes one picture after that no
# other pair has, of the same extension, in the same case when one exists. The comments come in
# passes: the pairs of one case, the pairs of mixed case, the pictures before alone, the pictures
# after alone, then each other picture in comments of at most 4. A picture with "-->" in its name
# is skipped with a message, because it would end its hidden mark. Each comment holds a hidden
# mark of each picture, its name and checksum: a run again posts a picture only when its content
# differs from the newest comment with it, and posts a pair again when one of its pictures changed.
# No folder or no picture: no comment.
# gh 2.99.0 or newer (`--attach`) is necessary; gh takes the repository from the clone or from
# GH_REPO. Never waits for input.

set -eu
LC_ALL=C
export LC_ALL
cr=$(printf '\r')

die() { printf 'evidence-comment: %s\n' "$*" >&2; exit 1; }

[ $# -eq 3 ] || die "usage: evidence-comment.sh <folder> issue|pr <target>"
dir=$1 kind=$2 target=$3
case $kind in issue | pr) ;; *) die "the kind is issue or pr, not '$kind'" ;; esac
shift 3

lower() { printf '%s' "$1" | tr 'A-Z' 'a-z'; }

# Whether $1 is a PNG or GIF file, the extension in any case.
picture() {
	case $(lower "${1##*.}") in png | gif) [ -f "$1" ] ;; *) return 1 ;; esac
}

# Whether $1 is a picture that the script attaches: no "-->" in its name.
usable() {
	picture "$1" || return 1
	case ${1##*/} in *'-->'*) return 1 ;; esac
}

# The stage of a picture: before, after or none.
stage() {
	case $(lower "${1##*/}") in
	*-before.png | *-before.gif) echo before ;;
	*-after.png | *-after.gif) echo after ;;
	*) echo none ;;
	esac
}

# The scenario of a picture before or after: its path without "-<stage>.<ext>".
scenario() { s=${1%.*}; printf '%s' "${s%-*}"; }

found=0
for f in "$dir"/*; do
	picture "$f" || continue
	if usable "$f"; then
		found=1
	else
		printf 'evidence-comment: skip %s: "-->" would end its mark\n' "${f##*/}" >&2
	fi
done
[ "$found" = 1 ] || exit 0

gh "$kind" comment --help 2>/dev/null </dev/null | grep -q -- '--attach' ||
	die "gh has no --attach: update gh to 2.99.0 or newer"

posted=$(gh "$kind" view "$target" --json comments -q '.comments[].body' </dev/null)
text='**Visual evidence**: pictures of the screen from test data, before and after the change.'

# The hidden mark of a picture: its name and the checksum of its content.
mark() { printf '<!-- evidence: %s %s -->' "${1##*/}" "$(cksum <"$1" | cut -d ' ' -f 1)"; }

# Whether the newest mark of this picture holds its current content. A mark is a whole line
# "<!-- evidence: NAME DIGITS -->"; a quote ("> ...") or a longer name is no mark of it.
seen() {
	newest=''
	prefix="<!-- evidence: ${1##*/} "
	while IFS= read -r line; do
		line=${line%"$cr"}
		case $line in "$prefix"*) ;; *) continue ;; esac
		rest=${line#"$prefix"}
		digits=${rest%' -->'}
		[ "$digits -->" = "$rest" ] || continue
		case $digits in '' | *[!0-9]*) continue ;; esac
		newest=$line
	done <<EOF_POSTED
$posted
EOF_POSTED
	[ "$newest" = "$(mark "$1")" ]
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

used='
'
taken() { case $used in *"
$1
"*) return 0 ;; *) return 1 ;; esac; }

# Whether the folder lists the name $1 as it is written: a file system that does not tell names
# apart by case, as the one of macOS, finds m-after.PNG when only m-after.png is there.
listed() {
	for g in "${1%-*}"-*; do [ "$g" = "$1" ] && return 0; done
	return 1
}

# The picture after for the picture before $1 that no pair has: with "exact", only the same
# extension in the same case; with "any", the same extension in any case.
after_of() {
	b=${1%.*}
	case ${b##*-} in BEFORE) word=AFTER ;; Before) word=After ;; *) word=after ;; esac
	exact="$(scenario "$1")-$word.${1##*.}"
	if usable "$exact" && listed "$exact" && ! taken "$exact"; then printf '%s' "$exact"; return 0; fi
	[ "$2" = any ] || return 0
	for g in "$(scenario "$1")"-*; do
		usable "$g" && [ "$(stage "$g")" = after ] && [ "$(scenario "$g")" = "$(scenario "$1")" ] &&
			[ "$(lower "${g##*.}")" = "$(lower "${1##*.}")" ] && ! taken "$g" &&
			{ printf '%s' "$g"; return 0; }
	done
	return 0
}

# Pairs first: each picture before with its picture after in the same case, then in any case,
# then alone.
for mode in exact any alone; do
	for f in "$dir"/*; do
		usable "$f" && [ "$(stage "$f")" = before ] && ! taken "$f" || continue
		after=''
		[ "$mode" = alone ] || after=$(after_of "$f" "$mode")
		if [ -n "$after" ]; then
			used="$used$f
$after
"
			{ seen "$f" && seen "$after"; } || post --attach "$f" --attach "$after"
		elif [ "$mode" = alone ]; then
			seen "$f" || post --attach "$f"
		fi
	done
done

# Then each picture after that no pair took, alone.
for f in "$dir"/*; do
	usable "$f" && [ "$(stage "$f")" = after ] || continue
	taken "$f" || seen "$f" || post --attach "$f"
done

# Then the other pictures, at most 4 in one comment.
n=0
for f in "$dir"/*; do
	usable "$f" && [ "$(stage "$f")" = none ] || continue
	seen "$f" && continue
	set -- "$@" --attach "$f"
	n=$((n + 1))
	if [ "$n" -eq 4 ]; then
		post "$@"
		set --
		n=0
	fi
done
[ "$n" -eq 0 ] || post "$@"
