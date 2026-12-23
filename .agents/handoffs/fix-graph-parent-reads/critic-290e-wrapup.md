---
status: "draft"
date: "2026-12-23"
scope: "refactor/editor-draws, PR #426, range f822d006..022c9f74 (#290, wrap-up after five rounds)"
reviewer: "wrap-up critic with a new context"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: #290 wrap-up (f822d006..022c9f74)

The review checks that each finding of critic-290e-1 to critic-290e-5 is fixed or handled in the
text of PR #426, checks the round 5 fix 33cdf287, and checks the PR text and `Closes #290` against
the code. Each finding of rounds 1 to 5 is closed, the PR text matches the code, and #290 closes.
33cdf287 fixes R5-1, but it also drops the two cursor rows from the read-mode comparison of
`up_is_continuous`, which compared every row before: one new low finding.

Verdict: ACCEPT (W-1 is low, test-only, and does not block; the fix is small).

## Scope

Reviewed: the five round reports (`git show refactor/editor-draws:.agents/handoffs/fix-graph-parent-reads/critic-290e-{1..5}.md`);
`git show 33cdf287`; `tests/tree_worktrees/page_moves.rs` at f822d006, e7976cb8, 53265518 and
33cdf287; the PR body (`gh pr view 426`); issue #290; spot checks at 022c9f74 for each earlier fix
(code greps, `tests/graph-baseline.toml`, `tests/app-graph.md`, `tests/snapshots`).

Not reviewed: the design and the production code line by line (rounds 1 to 5 cover them).

## Findings of rounds 1 to 5

| Round / ID | Severity | Verified outcome | Evidence at 022c9f74 |
| ---------- | -------- | ---------------- | -------------------- |
| 1 R-1 | medium | fixed | each docs relay is named in a `docs/*_tests.rs` (round 3 count: 29) |
| 1 R-2 | low | fixed | front queries are their `_in(Pass::Front)` forms |
| 1 R-3 | low | fixed | `shared/doc_facts.rs`: `Save`, `CodeRun` |
| 1 R-4 | low | fixed | `text::decor::near` used by `decor_ask.rs:27` and `writer_document_facts.rs:21` |
| 1 R-5 | low | fixed | no `editor_mut()` in `writer_pass_facts_tests.rs` (the two in `editor_tests.rs` are older than the base) |
| 1 R-6 | low | fixed | `editor/screen.rs` gone |
| 1 R-7 | low | fixed | `fit::shown` and `ui::read_geometry` gone; `rows_of` on `kept_rows` |
| 1 R-8 | low | no change needed | report only; PR text: "`highlight_asks_in` gives `Vec<text::decor::Ask>` (+2 ...)" with the reason |
| 1 R-9 | low | fixed | report only in round 3, now fixed in code: `link_open::reader_at` asks `fit::shown_key` and `read_line_count(key)`, so the c106d398 message holds; no PR text needed |
| 2 R-1 | medium | fixed | `docs/editor_fit_queries_tests.rs`, `docs/editor_map_queries_tests.rs` |
| 2 R-2 | medium | fixed | `back_button` asks `read_row_of_line`; both `→ Geometry` items gone |
| 2 R-3 | low | no change needed | report only; PR text gives the corrected reason (generic over `Texts`, `LineRows`, `Flags`) and why a docs method would hide it |
| 2 R-4 | low | fixed | editor-alone tests for `kept`, `in_head`, lead, anchor, write growth, a non-identity map (8/5/6/15 tests in the four files) |
| 2 R-5 | low | fixed | `say_row`, `source_to_shown_in` private `use` in `editor.rs:18` |
| 2 R-6 | low | fixed | no stale `shown_to_source`/`source_to_shown` in `geometry_map.rs` docs |
| 2 R-7 | low | no change needed | report only; PR text lists the rises that remain (transcript map, `Docs → read::Msg`, `Vec<Ask>`, `view_window → text::counts`); the two `→ Geometry` rises left with 2 R-2 |
| 2 R-8 | low | no change needed | report only; PR decision "The root lends the source lines" with BUDGET-1 and the `KeepTextPlace` follow-up |
| 3 R-1 | medium | fixed | `Writer::draw_write` via `Docs::draw_write`; no `Seen`/`Writer`/`Geometry`/`Reader`/`Column` in `core/app` or `core/ui` (only the older re-export `app/mod.rs:113`, used by `core/docs`) |
| 3 R-2 | low | fixed | `read_view_is` draws the frame and compares the note column |
| 3 R-3 | low | fixed | three `view_tests` cases (table selection, head and scroll, other key) |
| 3 R-4 | low | fixed | `mod view_window;` private (`editor.rs:24`) |
| 3 R-5 | low | fixed | `ui::held_lines(app, note)` has no pass |
| 3 R-6 | low | fixed | no `crate::docs` in `src/core/shared` |
| 4 R-1 | low | fixed | `view_write_tests.rs:109` `the_cursor_row_shows_its_source` (mutant shown in round 5) |
| 4 R-2 | low | fixed | 33cdf287: `moved` skips the two cursor rows in place of the marker |
| 4 R-3 | low | fixed | `tests/common/mod.rs:376` "no row on the screen past the text" |
| 5 R-1 | low | fixed | 33cdf287: `text_on_screen` gives the drawn rows unchanged; `write_pages_up` and `landed` compare every drawn row with `==` again (see W-1 for a side effect) |

## Check of 33cdf287

- Index mapping of `moved` is right. For `s >= 0`, `a[k] = after[s+k]`, `b[k] = before[k]`, and the
  skip is `k == at.0` (cursor of `before`) and `k == at.1 - s` (cursor of `after`, none when above
  the overlap). For `s < 0`, `b[k] = before[k+|s|]`, skip `k == at.0 - |s|` (wraps to a value no
  `k` reaches when above the overlap) and `k == at.1`. Checked with a copy of `moved` in a small
  program: a clean shift of one gives `Some(1)`; a defect on a non-cursor row gives `None` (no
  shift) or `Some(9)` (with a shift), so `matches!(by, Some(0 | 1))` fails on both.
- Write mode: the same two rows are free as with the marker of 53265518 (the marker freed the row
  of `before` and of `after` at their cursor indices); no weaker, no stronger.
- Lazy against whole (`page_ups_in_write_mode_after_a_jump_...`, `..._through_tables_...`, the
  write half of the `g` landing tests): the cursor row is compared again, as R5-1 asked.
- Read mode: weaker than at f822d006, e7976cb8 and 53265518; see W-1.
- Requirement IDs: the test comments (DOC-25, D22-1, D22-2, DOC-4) are unchanged.
- Time: no sleep, no clock; the test counts keys.

## New findings

| ID  | Severity | Location | Finding | Requirement | Outcome |
| --- | -------- | -------- | ------- | ----------- | ------- |
| W-1 | low | `tests/tree_worktrees/page_moves.rs:434-452`, used by `up_in_read_mode_after_a_jump_keeps_the_text` (`:537`) | `moved` now skips the cursor rows in read mode too, where `text_on_screen` gives model rows with nothing special on the cursor row and every row was compared before; a read-mode row whose text changes in the step that the cursor lands on it is never compared (skipped as the cursor row of `after`, then of `before`). Copy of `moved`: such a change gives `None` with the old code and `Some(0)` with the new one. | DOC-25 (D22-2) | |

### W-1: read-mode comparison lost two rows

Suggested fix: skip the cursor rows only in write mode, for example let `text_on_screen` give
`Option<usize>` for the row to skip (`Some` only in its write branch) or let `up_is_continuous`
pass `(usize::MAX, usize::MAX)` when the mode is read; the read-mode test then compares every row
again, as at 53265518.

## PR text and #290

- The PR text matches the code: `Screen`, `Writer::view`, `fit::shown`, `ui::read_geometry` are
  gone; `ReadShown` lives only in `editor/view_window.rs`, `WriteRows` nowhere; the six keys of the
  table equal the diff of `tests/graph-baseline.toml`; `tests/app-graph.md` drops `core/docs (no
  view)` from `tea_components_without_shape` (19 → 18), as the PR says (round 5 named
  `core/editor` there; `core/editor` had left that list before the base, in 948f8b1a); no file
  under `tests/snapshots` changes in the range; the open item `core::editor → core::ui::memo`
  is in the graph and older than the range.
- #290 closes. Expected 1: `Writer::draw` and `Writer::draw_write` draw from the model, and no
  module of `core/app` or `core/ui` names an inner type of the editor for the frame. Expected 2:
  `an_edit_changes_the_text_and_its_version` lives in `src/core/app/files_apply_tests.rs` and
  `document.md:78` names it there (8415ed0d, before the base); no editor test names `ui::draw`,
  `app::Msg`, `app::Commands` or `docs::Msg`. Keys: `tea_components_without_shape` 19 → 18,
  `tea_edges_past_the_parent` 336 → 260, `graph_foreign_reads` 582 → 486;
  `tea_components_without_alone_test` had dropped before the base (3 → 3 in the range).

## Checks run

On an archive of 33cdf287 in `/data0/tmp-s4/critic-290e-w2` (own target, `CARGO_INCREMENTAL=0`,
deleted after):

- `cargo clippy --all-targets -- -D warnings`: clean (exit 0).
- `cargo nextest run --test tree_worktrees page_moves --no-fail-fast`: 13 run, 13 passed (exit 0).
- Full suite not run: 33cdf287 changes one test file, and the round 5 run covered the rest.
- A copy of `moved` (old and new) in a small program: the cases above.

## Follow-up

| Finding | Why it was skipped | Where it is tracked |
| ------- | ------------------ | ------------------- |
| W-1 | open: for the coordinator (fix in the PR, or the handoff plan) | this report |
