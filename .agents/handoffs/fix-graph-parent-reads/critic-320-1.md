# Critic review of #320, round 1: `fbee2c46` and `54b8e2c2`

Branch `refactor/music-player-in-runtime`, worktree `.worktrees/4`. Read-only review, plus probes of
`.githooks/baseline-check.sh` in a scratch repository under `/tmp` (removed at the end).

## Verdict: ACCEPT

Neither commit has a blocking finding. The new rule (`moved`) lets an item pass only when four
things hold: the item is in `[external_programs]`, git sees a rename, the old item is gone from
every baseline, and the programs and the end are the same. Each probe of a case outside Auto
approve was refused, or passed through the `held` path that was there before this change (finding
1). The move of `src/music` keeps behavior: twelve files moved at 100% similarity, and the other
edits change only paths.

## Probes of the rule (scratch repository, base vs. checkout)

| Case | Result |
|---|---|
| Pure `git mv`, key follows, same programs and end | pass ("follows the move") |
| Move with about half the file rewritten (`R057`), same programs | pass: git's default `-M` is 50% (finding 2) |
| Move with programs reordered (`["aplay","paplay"]`) | refused: the comparison is textual, so it fails closed |
| Move in `[own_writes]` | refused: a named exception that the base does not have |
| Old file deleted, a new file of the same programs that git does not pair | refused (also covered by a test) |
| Move onto a path that already had an item, whose programs then change | pass, through `held`/`changed`, which existed before this change (finding 1) |
| Item of the base widened in place (`["curl"]` to `["curl","wget"]`) | pass, through the same path as above (finding 1) |
| `color.ui=always` and `color.diff=always` in the repository config | pass: `--name-status` output is not colored |

Two old paths cannot map to one new key: rename detection pairs each destination with one
source, and the old item of an unpaired source just leaves. A multi-line item cannot reach
`programs()`: `unread` fails any item that is not on one line. Blanking before the match keeps
`programs = [` inside a reason out of the parse, and spaces around the commas and brackets are
dropped before the compare. POSIX sh holds: there is no `local`, no arrays and no `[[ ]]`; the
script uses `${1%%.*}`, `${1#*.}` and `awk -v`, and the shared `ITEM` awk is the code that was there
before. A `git diff` failure under `set -eu` stops the script, so it fails closed.

## Part 2: the move (`54b8e2c2`)

- `src/music` is gone. No `crate::music` or `src/music` is left in code or tests. The moved files
  hold no `crate::` paths, so the macOS `cfg` code of `output.rs` still resolves.
- `tests/app-graph.md` drops the two items of the issue (`runtime::perform_music::fn →
  music::Speaker`, `runtime::services::Services → music::Speaker`). It also drops
  `perform_music::fn → music::Control` and `setup::doctor::checks::fn → music::fn`, and adds
  `setup::doctor::checks::fn → runtime::music::fn`: net −3, which matches 1055 → 1052. The read
  `perform_music → music::Control` leaves `graph_foreign_reads` (708 → 707).
- `only_the_loop_writes_to_the_terminal`: `files()` recurses, so `"runtime"` covers
  `src/runtime/music`, and the check loses nothing.
- `core_source.rs` changes only paths. `app_graph.rs` IO 15 → 14: `runtime`, already an IO module,
  now covers music, and `graph_core_to_io` stays 0. CORE-1 holds: `src/core` names `runtime::` only
  in comments.
- `src/lib.rs` and `src/setup/doctor/checks.rs` are in `tests/unformatted-files.txt`. Hand edits are
  the right way, because the rule forbids `cargo fmt` while a file is listed. No moved file was on
  the list, and format-check passed with and without `--base` (`/tmp/s4-check-320a.log`).
- The full check log shows 4976 tests passed, doc tests ok, and `baseline-check` exit 0 with the
  "follows the move" line.

## Findings

| # | Location | Severity | Rule | Finding | Suggested fix |
|---|---|---|---|---|---|
| 1 | `.githooks/baseline-check.sh`, `changed()` / `held()` (from before this change) | Medium | AGENTS.md, Code: a new program needs the approval of the user; Auto approve covers only "the same programs" | An item of `[external_programs]` that the base holds can change its `programs` with no approval line: `changed()` compares only the end. Probes: widening `["curl"]` to `["curl","wget"]` passes, and so does a rename onto a path that already had an item whose programs then become those of the moved file. `cargo test` only checks that the file and the list agree. The new `moved` route is strict on programs; the `held` route is not. | `programs()` now exists, so for the table `external_programs` let `changed()` also compare `value_of "$1" "$work/programs"` with the base, and call `admit` with "has the programs X, and the base has Y" when they differ. Add a test. Do it in a commit of its own (a defect outside the change), or record it in the handoff for the next PR. |
| 2 | `.githooks/baseline-check.sh` header and `gather()` (`git diff -M -l0`) | Low | Auto approve ("a rename or a move") | `-M` takes git's default similarity of 50%, so a move with up to half the file rewritten counts as a rename (probe: `R057` passed). This is not looser than an edit in place: `cargo test` ties the listed programs to the file. The only exception is items with `programs = []`, which an edit in place could change unseen as well. The header does not state the threshold. | Name the threshold in the header ("git's rename detection, 50% similar by default"), or use `-M90%` to keep the rule close to a pure move. |
| 3 | `moved()` | Low | Auto approve: "its key in the list follows the file" | The reason of the moved item is not compared, so a move can also reword the reason. The `held` route lets a reason change pass too, so this is consistent, but the header says only that "the item names the same programs with the same end". | Compare the reason as well, or state in the header that the reason may change. |
| 4 | `tests/governance/baseline_check.rs` | Low | AGENTS.md, Tests | The refusal of a rename in another table (for example `[own_writes]`) has no test. The probe shows it is refused, but a later edit that drops the table guard of `moved` would not fail a test. Reordered or requoted programs also have no test (the probe shows they fail closed). | Add `a_moved_file_of_own_writes_needs_its_approval`. Optionally pin the textual comparison of programs with a test. |
| 5 | `moved()` / `check_file()` | Info | — | `moved` gives its caller the old path through the global `old` (and sets `path`). This works, but it is a side channel between functions. | Optional: let the caller compute the old path itself, or print the "follows" line inside `moved`. No change needed. |
| 6 | `gather()` | Info | — | `git diff -M -l0` runs for every pull request, also with no new item, and costs O(added × deleted) on a large diff. | Optional: compute the renames the first time `moved` needs them. No change needed. |
| 7 | `.skills/tea-component/SKILL.md:184` | Low | — | The example "into the core from `src/music`, say" names a folder that no longer exists. It still reads as history of #240. | Change the example to `src/runtime/music`, or leave it (no change needed). |
| 8 | `.agents/handoffs/fix-graph-parent-reads.md:118-119`, pull request body | Info | Commits: the body of the pull request | The decision of 2026-12-18 recorded #320 option (a), the line `Exception approved: external_programs.src/runtime/music/output.rs`. The branch now passes through the Auto approve rule instead, with no line. The edge `setup::doctor::checks::fn → runtime::music::fn` is a new cross-edge item, in place of `→ music::fn`. | Say in the PR body that the key follows by Auto approve (the line is not needed), and name the item that replaces the old one. Update the handoff entry. |
