#!/bin/sh
# release-check.sh <tag> [<main>]
#
# A release builds only from a tag vX.Y.Z that names a commit of main, and whose Cargo.toml holds
# the version X.Y.Z (ADR 0041). <main> is the ref of main, origin/main by default. The first job of
# .github/workflows/release.yml runs it; crates/zendo-checks/tests/governance/release.rs tests it.
set -eu

tag=${1:?usage: release-check.sh <tag> [<main>]}
main=${2:-origin/main}

fail() {
    echo "release-check: $1" >&2
    exit 1
}

case $tag in
    v*) version=${tag#v} ;;
    *) version="" ;;
esac
# X.Y.Z: three numbers, each with one digit at least, and nothing else.
if ! printf '%s\n' "$version" | grep -Eq '^[0-9]+\.[0-9]+\.[0-9]+$'; then
    fail "$tag is not a release tag vX.Y.Z"
fi

commit=$(git rev-parse --verify -q "refs/tags/$tag^{commit}") || fail "no tag $tag"
git rev-parse --verify -q "$main^{commit}" >/dev/null || fail "no ref $main: fetch main first"
git merge-base --is-ancestor "$commit" "$main" || fail "$tag is not on $main: tag a commit of main"

# The version of the section [package] of Cargo.toml at the tag; the end of a section is the next
# line that starts with "[".
found=$(git show "$commit:Cargo.toml" | sed -n '/^\[package\]/,/^\[/s/^version *= *"\([^"]*\)".*/\1/p' | head -n 1)
[ "$found" = "$version" ] || fail "$tag names the version $version, but its Cargo.toml has the version ${found:-none}"
echo "release-check: $tag is on $main and has the version of Cargo.toml"
