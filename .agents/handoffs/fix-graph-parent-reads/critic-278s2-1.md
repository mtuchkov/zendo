# Critic review: #278 step 2, commit f9079a15 (round 1)

Reviewed: `f9079a15 refactor(docs): open a large document in the docs group` on
`refactor/large-module-move`. I read the diff and the code around it, and the log of the full check
of this tree, `/tmp/s4-check-278g.log`: clippy passed, 4948 tests passed, the doc tests passed, and
format-check passed with and without `--base f1ad49d9`. I built nothing.

## Verdict: ACCEPT

No finding has medium or high severity. The low findings below are optional fixes or notes for the
PR.

## What I checked

- **What the user sees.**
  - The refusal text is the same: `too_large` is a copy of the old `read_large::refused`.
  - The library sets the refusal only when the document of the answer is the one that shows
    (`shown`, `current == path`), as the old `Msg::Refused` did.
  - The open height comes from `files_open::visible_of`. It uses the same calculation as
    `read_large::height`: `ui::layout(Pass::Front)`, then `note_area` or `main`, then `read_area`.
    That height depends only on the terminal size. The rows have fixed heights, and the panes are
    split horizontally. `code_column` keeps the height.
  - The order of the commands does not change: the root still handles the commands of `Shown`
    first, then the scan `Index`.
- **The order of the model changes, but nothing visible changes.** The large view and the refusal
  are now in the model before the root handles `Shown`. I checked every read in the `Shown` path
  (`files_open::shown`, `after_open`, `place_when_open`, `fit::hold_document`, `fit::read_model`,
  `large::fit`). Only `write_large::start` behaves differently (finding 2).
- **The root no longer reads the layout to decide.** The root handles `Out::Large` with a no-op
  arm. The docs group, the nearest common parent of the library and `large`, sends its child
  `large::Msg::View` through its own `update` (COMP-3, COMP-7). The runtime supplies the height as
  data in the answer (COMP-6), so CORE-1 holds.
- **Nothing is lost in the no-op arms.** Only `answer_of_open` makes `Out::Large`. It runs only for
  `Answer::Large`, which only `library_news` makes from `News::LargeOpened`, and that path goes
  through `library_update`. `library_update` takes `Out::Large` before `moves::library_said` and
  `loads::said` see it. The other callers of the library (`loaded`, `opened`, `backups`) cannot
  receive an `Out::Large`.
- **The graph.** Two cross edges left (`core::app::read::large::fn → text::windows::{fn, Shape}`)
  and two came (`core::docs::Docs → text::windows::{fn, Shape}`). The root also lost the internal
  edge `library_said → read::large`. So the cross count stays the same, the `docs` out-count goes
  from 206 to 208, and the `root` out-count goes from 3937 to 3934. The numbers in `app-graph.md`
  agree with this.
- **Tests.**
  - The library test (COMP-4) gives the library model and `Msg::Opened`, and checks `Out` and
    `refused()`.
  - The group test gives the group and the news, and checks its outs, `large_shows`, the view
    lines `0..10` and the refusal.
  - The runtime test checks that the answer has `height` 17, taken from `visible`. Its folder is
    removed at setup.
  - All three name requirements.
  - The group test fails on the old code: the old group passed `Effect::Large` to the root.
  - The edit by hand of `write_large_props_tests.rs`, a file in `tests/unformatted-files.txt`, is
    one line and keeps the style of that file.
- **Size, snapshots and the commit.**
  - Every file that the commit changes is within the limits, and the full check passed.
  - The commit changes no snapshot.
  - `.githooks/commit-msg` accepts the message, and the message has no attribution.
  - The commit changes no version. That is correct by ADR 0041 and the `AGENTS.md` of the
    worktree.

## Findings

| # | Location | Severity | Rule | Finding | Suggested fix |
| - | -------- | -------- | ---- | ------- | ------------- |
| 1 | `src/core/docs/library_feed.rs` `large_opened`, `src/core/large/registry.rs` `view`/`moved` | low | DOC-27, DOC-28 | **A resize between the open and its answer.** The view starts at the height of the open command. Before the first scan, `moved` ignores `Fit`. On a taller terminal, the bottom rows show "loading" until the `Fit` after the scan. On a shorter terminal, the view reads a few lines that do not show. The old code had the same behavior for a resize between the answer and the end of the scan, so the change only moves the start of that time to the open. A rewrap (DOC-14) asks the open again with a new `visible`, so only a resize that changes the height alone keeps the old height. Judgement: acceptable, not a defect. The screen corrects itself and shows nothing wrong, only "loading" rows. | No change needed. Optional: state in the PR that the view takes the height of the open command. |
| 2 | `src/core/app/files_open.rs:75` `shown`, `src/core/app/write_large.rs:34` `start` | low (note) | DOC-32, FILES-19 | **The order of the model changes.** The large view and the refusal are now in the model before the root handles `Out::Shown`. Only `Shown { write: true }` sees the difference: `file_made` asks for it through `write_when_open`, and it reaches a large file only through a race, when the new file is larger than the budget at its open. The old code started a new-note editor over an empty text, then opened the large view. The new code starts the large write mode (DOC-32). That is better, but no test covers it, and the commit message says "the screen does not change". | Mention it in the PR. Optional: a test where an open with write mode answers `LargeOpened` and the large write mode starts. |
| 3 | `src/core/docs/library_feed.rs:50` | low | COMP-2 (graph cost) | **The group builds the child's shape.** The group builds `windows::Shape { budget, margin: windows::MARGIN }` for its child. That adds two edges from `core::docs::Docs` to `text::windows`, and `large` already names that module. | Optional: give `large` a message with `budget` (for example `Msg::View { path, budget, height }`) and let `large` build the `Shape`. The two edges then go, and `graph_cross_edges` drops by 2. |
| 4 | `src/core/docs_tests.rs:815` | low | Tests: tests name the requirements that they verify | **A requirement that the test does not check.** `a_large_file_that_opens_shows_in_the_view_of_the_group` names DOC-28 (the "loading" rows), but it asserts no loading row. | Remove DOC-28 from the comment, or assert the loading rows of `d.large.rows(10)` before the scan. |
| 5 | `src/core/library/opening.rs:131,261` | low | Tests: tests name requirements; traceability | **The refusal has no requirement.** The comment cites DOC-27 for the refusal. DOC-27 is about what stays in memory and says nothing about the actions that need the whole text. No requirement states the refusal text (this gap was there before: the old code had no ID and no test). The MB branch of `too_large` has no test. | Optional: a case with `budget >= 1 << 20` in the library test. Note in the handoff the missing requirement for the user's review. Do not add an ID without approval. |
| 6 | `src/runtime/perform_files.rs:130` | low | Documentation | **A stale reference.** The comment on the changed line still says "(A6b draft)". The commit changed the same references in `msg.rs` and `out.rs` to DOC-27. | Change it to DOC-27. |
| 7 | PR #394 description, issue #278 | low | Commits / PR description | **Step 3 is not recorded.** The PR description still says "#278 stays open for steps 2 … and 3". The decision on step 3 is in no commit, the PR or the issue. | Record the decision on step 3 (below) in the PR description and in the handoff before #278 closes. |
| 8 | `src/core/app/library_said.rs:81`, `src/core/docs/loads.rs:179` | info | tea-component: no arm drops an `Out` | **No-op arms that are needed.** The root and `loads::said` keep a no-op arm for `Out::Large`. The match must cover every variant, and the arm cannot run (see above). It follows the pattern of `Out::Backups`, and its comment names the place that handles it. | No change needed. |

## Step 3 (the kinds of the budget records)

I agree with the decision: no commit is needed. BUDGET-2 asks for measurement in one place, not
for the detail of the kinds. The requirements that name a kind are BUDGET-3 ("with the types of its
messages"), BUDGET-5 ("for each type of message") and BUDGET-6 ("with the type of its message"),
in `frame-and-budget.md` and `frame-and-budget-measurements.md`. The type of the root message that
carries the large answers is `Msg::Docs`, and `msg_kind.rs` names it "Docs". No requirement asks
for a kind for each child, and the large answers do their heavy work off the loop. A finer kind
would only help diagnosis. That would be a new decision of the user, not a gap.

The record of the decision should cite BUDGET-3, BUDGET-5 and BUDGET-6 as well as BUDGET-2, and
appear in the PR description (finding 7).
