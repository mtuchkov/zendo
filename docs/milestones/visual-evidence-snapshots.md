---
status: "approved"
approved: "2026-12-11"
date: "2026-12-11"
parent: "visual-evidence.md"
version: "0.153.15"
spec: "../zendo/visual-evidence.md"
level: "the scope, the temporary behavior, and the acceptance of one milestone"
note: "From issue #122 and the task of the user on 2026-12-11. The version is the one that the branch has when the milestone ships. The user approved EVID-45 on 2026-12-11. Revised on 2026-12-11: the first run of the workflow answered the open item of `gh`, and the user chose a second workflow that attaches."
---

# Milestone: visual evidence, the snapshots and the pictures

After the [first milestone](visual-evidence.md), the rules and the script that attaches pictures
are in place, but no test makes a snapshot and nothing draws a picture. This milestone adds the
snapshots of the screen, the test renderer of PNG pictures, and the step of the workflow that
shows each changed snapshot before and after on a pull request. The perception tests and their
GIF pictures come in the next milestone.

## Scope

In scope:

- The snapshots: EVID-6, EVID-27, EVID-28 and EVID-30 of [Visual evidence](../zendo/visual-evidence.md)
  and [The snapshots](../zendo/visual-evidence-snapshots.md); EVID-40, by a line of
  `.gitattributes` that makes git merge no snapshot by lines.
- The scenarios of EVID-30: the file tree, the note, the chat, the delta, the top bar with the
  status bar, the find panel, the help, and the theme picker; and the edge cases of an empty
  repository, a line longer than its pane, and a small terminal of 40 × 12 cells.
- The test renderer of PNG pictures: EVID-1 to EVID-4, EVID-7 to EVID-12 and EVID-15 to EVID-17 of
  [The pictures](../zendo/visual-evidence-pictures.md). It lives in `tests/`, and its crates are
  dev-dependencies (EVID-2).
- The step of the workflow of a pull request: EVID-29, EVID-32, EVID-33, EVID-34 and EVID-45. The workflow
  takes the snapshots at the merge base with git, and gives the test renderer two folders: before
  and after. It attaches the pictures with `.githooks/evidence-comment.sh`.
- EVID-31: a critic checks that each changed snapshot follows from the change of the code, by the
  rule Visual evidence of `AGENTS.md`.
- The measurement of the time that the snapshot tests add to `cargo nextest run`.

Out of scope, in the milestone of the perception tests: the GIF pictures and the perception tests,
EVID-13, EVID-14, EVID-35 to EVID-39 and EVID-41 to EVID-43.

## The crates

These crates are dev-dependencies only; the user approves them before they come (AGENTS.md, Code):

| Crate | What it does | License |
| ----- | ------------ | ------- |
| `dejavu` 2.37 | Carries the fonts DejaVu Sans Mono, regular, bold, oblique and bold oblique, with their license | MIT or Apache-2.0; the fonts under the license of Bitstream Vera |
| `ab_glyph` 0.2 | Draws a glyph of a TrueType font into pixels, in Rust only | Apache-2.0 |
| `png` 0.18 | Writes a PNG, in Rust only | MIT or Apache-2.0 |

DejaVu Sans Mono has each letter of Russian in its four faces, and the box lines, the arrows, `✓`,
`✗` and `⏵` that zendo draws. A cell is 8 ×
16 px, so a frame of 200 columns is 1,600 px wide (EVID-12). A character of CJK has no glyph and
shows as the placeholder of EVID-9.

## Temporary behavior

EVID-20 ends with this milestone: a change of the screen gets its pictures from the snapshots.

| ID      | Pattern | Requirement | Source |
| ------- | ------- | ----------- | ------ |
| EVID-44 | State   | While the code has no perception tests, the agent shall describe in words, in the pull request, a change of what the user perceives over time, in place of the GIF of EVID-35. | User, 2026-12-11 |

## Acceptance

The milestone is accepted when these acceptance tests of the specification pass:
`a_frame_renders_without_a_terminal`, `the_renderer_is_test_code_only`,
`a_picture_goes_to_the_named_folder`, `a_snapshot_holds_no_machine_path`,
`a_changed_frame_fails_its_snapshot`, `the_pull_request_shows_its_changed_snapshots`,
`a_red_rectangle_frames_the_change`, `a_wide_character_takes_two_cells`,
`an_oversized_frame_writes_no_file`, `the_margin_holds_a_rectangle_at_the_edge`,
`twenty_snapshots_at_most`, `two_branches_do_not_merge_a_snapshot` and
`the_picture_before_comes_from_the_merge_base`.

In addition:

- `each_panel_has_a_scenario` (source check; EVID-30): the snapshot folder has a scenario for each
  panel and each edge case of the scope.
- `the_fix_updates_the_snapshots_it_means_to_change` (source check; EVID-44): the prompt of the fix
  of an investigation asks for words for a change over time.
- `the_workflow_draws_and_attaches_the_changed_snapshots` (source check; EVID-29): the workflow
  `evidence.yml` runs on the pull requests that change snapshots, takes the snapshots at the merge
  base and draws the changed ones; `evidence-attach.yml` attaches them.
- On a pull request that changes one panel, the comment of the workflow shows the picture before
  and after, with the red rectangle around the change (EVID-29, EVID-16).
- The completion record states the time of `cargo nextest run` with and without the snapshot tests.

## Measurement

On 2026-12-11, the 31 tests of visual evidence ran alone in 4.6 s, against about 100 s for a full
run of `cargo nextest run`: about 5 %, far below 20 %. The full runs with and without them, at a
load of about 130, spread by more than 20 % and cannot show the difference. So each pull request
runs all of them, and no job at night is needed.

## Answered items

The first run of the step on 2026-12-11 answered the question of `gh`: the runner has `gh` 2.106.0,
and `gh` attaches a file to a comment only with write access to the repository, which the token
of a pull request lacks also with `contents: write`. So the user chose on 2026-12-11 a second
workflow, `evidence-attach.yml`: it starts when `evidence.yml` ends, runs the code of `main` with
the token of the owner, and takes from the run only the pictures, checked by name and size. GitHub
starts such a workflow only from `main`, so the comment with pictures is accepted on the first pull
request after the merge.
