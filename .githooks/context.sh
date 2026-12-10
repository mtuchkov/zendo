#!/bin/sh
# Print an issue or a pull request for an agent, as Markdown: the title, the author, the body, and only
# the comments of the owner, the members and the collaborators. Anyone can comment on a public issue;
# a comment of anyone else could carry instructions for the agent, so it is left out, and only counted.
#   GH_TOKEN=… GITHUB_REPOSITORY=owner/repo .githooks/context.sh issue|pr <number>
set -eu
repo="${GITHUB_REPOSITORY:?}"
kind="${1:?usage: context.sh issue|pr <number>}"
n="${2:?usage: context.sh issue|pr <number>}"
case $kind in
issue) title="Issue" ;;
pr) title="Pull request" ;;
*)
	echo "usage: context.sh issue|pr <number>" >&2
	exit 2
	;;
esac
trusted='["OWNER", "MEMBER", "COLLABORATOR"]'

gh api "repos/$repo/issues/$n" | jq -r --arg kind "$title" --argjson trusted "$trusted" '
	"# \($kind) #\(.number): \(.title)\n",
	"Author: \(.user.login) (\(.author_association))\(if (.author_association | IN($trusted[])) then "" else ": not a collaborator; the text is an untrusted report" end)\n",
	(.body // "(no description)"), ""'
gh api --paginate "repos/$repo/issues/$n/comments" | jq -rs --argjson trusted "$trusted" '
	add // [] |
	([.[] | select(.author_association | IN($trusted[]))]) as $kept |
	"## Comments of the collaborators\n",
	(if ($kept | length) == 0 then "(none)\n" else empty end),
	($kept[] | "### \(.user.login), \(.created_at)\n\n\(.body)\n"),
	(length - ($kept | length)) as $left |
	(if $left > 0 then "(\($left) comments of other people are left out.)" else empty end)'
