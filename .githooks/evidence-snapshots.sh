#!/bin/sh
# Copy the snapshots of the screen scenarios of a pull request into two folders (Visual evidence,
# EVID-34): those at the merge base of HEAD with <base>, and those of HEAD. The test
# draw_the_changed_snapshots of tests/evidence/evidence_changes.rs then draws the ones that differ.
#
#   .githooks/evidence-snapshots.sh <base, such as origin/main> <folder before> <folder after>
#
# The picture before comes only from the merge base, never from a run of the code of the pull
# request; a snapshot that only <base> changed since the merge base is in neither folder. Each
# folder is made when it is missing, and loses the snapshots of an earlier run. Never waits for
# input.

set -eu

[ $# -eq 3 ] || { echo "usage: evidence-snapshots.sh <base> <folder before> <folder after>" >&2; exit 2; }
base=$(git merge-base "$1" HEAD)
mkdir -p "$2" "$3"
# The snapshots of an earlier run in a folder would hide a snapshot that the pull request deletes.
rm -f "$2"/*.frames "$3"/*.frames

# copy <commit> <folder>: each tests/snapshots/*.frames of the commit into the folder.
copy() {
    git -c core.quotePath=false ls-tree --name-only "$1" tests/snapshots/ | while IFS= read -r path; do
        case $path in
            *.frames) git show "$1:$path" > "$2/${path##*/}" ;;
        esac
    done
}

copy "$base" "$2"
copy HEAD "$3"
