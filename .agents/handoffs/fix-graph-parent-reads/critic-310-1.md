# Critic review of 9c167abc (#310, the rest: item b, `Agent::chat()` and `info::composer`)

Reviewed: `git show 9c167abc` in `.worktrees/4` (64 files, +1580/−616), with issue #310, PR #385,
`.skills/tea-component/SKILL.md` (steps 4, 10, 11), `docs/guides/elm-refactoring.md` and
`AGENTS.md`. Log of the full check of this tree: `/tmp/s4-check-310a.log` (5016 tests passed,
16 skipped, 7 doc tests, format-check with and without `--base 09638d0f`, `EXIT-CORE 0`). I built
nothing.

## Verdict: ACCEPT

The change is a real change of the design. The keys go down because the readers changed, not
because something hides the reads. Behavior is unchanged at each site I compared. No snapshot
changed and no key went up. All findings are low or info, and none blocks the commit.

## Check (a): the private `Composer` helpers over the editor

They are honest. `facts.rs:150-183` (`text`, `empty`, `rows`, `cursor`, `selected`, `selection`,
`dating`) and `shown.rs:84-108` (`shown`) are `impl Composer` blocks. `Composer` holds the
`Editor`, so the read of `text::editor::Editor` still takes place, in the model that owns the
editor, inside `chat_input`. The graph still counts that read:
`core::chat_input::composer::Composer → text::editor::Editor` is in `graph_cross_edges` (has,
reads, uses) and in `graph_foreign_reads` (reads), as it was at `09638d0f`. `core/chat_input →
text` stays at 4.

Without the helpers, `ChatPane` would read the editor of its `Composer` past it, which would be a
worse shape. The graph does not lose the read through an untyped value either: the facts of
`ChatPane` call `self.composer(n).<helper>()`, and the graph lists those calls as
`ChatPane → Composer.cursor/dating/empty/...`, reads within the component. The 8 pairs that left
`graph_cross_edges` are `core::{app::chat_keys, app::questions, app::spec, app::chip_keys::tools,
ui::chat, ui::chat_input, ui::chat_plan, ui::status_keys}::fn → text::editor::Editor`. Each of
those root modules now calls a query of `Agent` and no longer touches the editor (`core/root →
text` 173 → 165).

## Check (b): the view types in `core::shared::input_view`

They are honest. `InputView`, `Picks` and `ChipHead` are owned plain data. They name no component
and hold no borrow, trait or function, which is the same shape as `shared::large_draw::Draw`
(which "the large documents give as plain data; the screen reads no model of them"). Their content
is computed for the screen, not copied from the model:

- `InputView` holds only the rows that show (`skip(top).take(height)` over the wrapped
  segments), the whole lines of those rows, the visual cursor relative to the box, the chip in
  focus, and the labels of the gone chips.
- `Picks` holds one page of at most `AT_ROWS` hits, with `sel`, `first` and `total`.
- `ChipHead` holds the three fields that the head draws (label, style, widest line).

None of them is a copy of the state with getters (the `Pointer::view() -> Gesture` case of §11).
No decision of the root reads them: decisions use the separate std-typed facts. They have to live
in `shared`: by step 4 / §11 a fact that reaches the root must be "of the child or of `shared`", and
`chat_input` is the grandchild of the root. That is the documented home, not a move made only to
turn a type into a fact.

## Check (c): behavior

Each new query returns what the old read gave:

| Site | Old read | New | Same |
|---|---|---|---|
| `branch::named_paths` | chips → attach paths | `chip_files` | yes |
| `chat::attach_pasted_image` | `chips().any(label == …)` per n | `chip_labels` once, then `contains` | yes (nothing changes the input between them) |
| `chat::send_input` | `composer.sends_image()` | `sends_image` | yes |
| `chat_keys` Back, `questions` | `input().is_empty()` | `input_empty` | yes |
| `chat_keys::send_to_claude_code` | two reads of the trimmed text | one `typed`, reused | yes (the first branch returns early) |
| `chat_keys::remember_input` | `history_entry()` | `history_entry` | yes |
| `input::key_screen` | `at().is_some()`, `slash().open` | `at_open`, `slash_open` | yes |
| `overlays::open_now` | `view().is_some()` | `chip_window_open` | yes |
| `spec::free_session`, `spec_into_input` | `is_blank`, chip labels + text | `input_blank`, `chip_labels`, `input_text` | yes |
| `tools_keys` | `tools().cursor()`, `doc_selected`, text starts with `/` | `tools_cursor`, `doc_selected`, `input_text` | yes |
| `wake::timers` | `chat().due_at()` | `drafts_due_at` | yes |
| `ui::chat` hint | `has_context()` then `about()` | `context_about` → `Some(about)` only with a context | yes |
| `ui::chat_plan` | segments len max 1; `at` clamp, else slash clamp if open, else 0 | `input_rows`, `pick_rows` | yes |
| `ui::chat_input::draw_input` | segments, `cursor_visual`, `top`, rows, `lines[line]`, `chip_in_focus`, `gone(absent)` | `input_view` with the same steps | yes (`height.max(1)` differs only at `in_h == 0`, which `chat_rows` never gives: it is at least 1) |
| `draw_picks`/`draw_at`/`draw_slash` | `at` first, else slash if open; page `sel / 4 * 4`; `is_empty` | `picks`: same order and page; `total == 0`; `start + k` gives the global index | yes |
| `ui::chip_view` | `view()` label/style/widest, `wrapped_rows`, `shown` | `chip_window`, `chip_window_rows`, `chip_window_lines` | yes |
| `ui::status_keys` | `selection().is_some()` | `input_selected` | yes |

The facts of different slots stay apart. The tests check slots 0/1/2/3/7 against each other, and a
tab slot (7) against an agent session.

Drafts: the old `save_drafts` set `app.state.drafts = chat().drafts()`, then `save_state`, then
`ChatMsg::Saved`, which ran `mark_saved` (`saved = drafts(); seen = saved`). The new
`ChatMsg::Save` runs `mark_saved`, then returns `Out::Drafts(self.saved.clone())`, which is the
same map as `drafts()`. `lift::chat_said` lifts it to `agent::Out::Drafts`, and
`events::agent_said` stores it in `app.state.drafts` and calls `save_state`. `agent_msg` is
synchronous, so all four callers (`chat::switch_session`, `chat::send_input`, `cli` after a paste
to the CLI, `cli::quit_now`) save at the same moment, with the same content, and get the same
state command as before. The only difference is the order of `mark_saved` and the state write
inside one update, which nobody can observe. `the_input_of_a_session_comes_back_after_a_restart`
(CLAUDE-45, quit → restart) covers the whole path end to end and passed.

## Check (d): pairs

The 22 pairs that left `graph_core_cross_edges` and `tea_edges_past_the_parent` are each a root
module's read or use of `Composer`, `ChatPane`, `Slash` or `Tools`. Each site now calls an `Agent`
query. That makes 22, which matches 833 → 811 and 412 → 390.

The new edges are:

- root → `Agent` (reads), the parent's queries;
- root → `side_info::fn`, inside the root;
- root → `shared::input_view` (uses/reads);
- `Agent` → `ChatPane` (reads), a delegation to the child;
- `Agent`/`ChatPane`/`Composer` → `shared`;
- `ChatPane` → `Slash`/`Tools`/`at::fn`, inside `chat_input`.

None of them is a cross pair. `tea_edges_past_the_parent` lists no `chat_input` item now. Every
remaining root → `chat_input` edge is a `uses` of a message or command that the root builds
(`composer_msg::Msg`, `pane::Msg`, `window::Msg`, `tools::Msg`, `EditMsg`, `cmd::Cmd`, the
`ChipMove` payload). The app-graph governance test passed.

## Check (e): tests, sizes, snapshots, commit

- New tests: `facts_tests.rs` (5), `shown_tests.rs` (3), `agent/input_tests.rs` (3),
  `pane_tests::save_gives_the_drafts_for_the_state`. Each names its requirements and passes
  traceability. Each gives the model and messages of the component, or of the group with its
  child, and checks queries/outs (COMP-4).
- The tests were written after the code, against AGENTS.md "Tests". The implementer saw them fail
  by breaking the code, which is the last rule of skill §11 (finding 5).
- The integration tests now read through `tests/common/input.rs`. I compared each changed
  assertion: same meaning, apart from findings 4 and 6.
- Sizes: `tests/code_size.rs` passed. `facts.rs` 186, `agent/input.rs` 180, `shown.rs` 114 lines.
  `pane.rs` has 347 physical lines (342 before), but fewer than 300 lines of code by the clippy
  count that the test uses.
- No file of `tests/snapshots/` changed.
- Commit: the header has 59 characters. The body has Motivation/Modifications/Result, no
  `Co-Authored-By` and names no tool. There is no version bump, which follows VERSION.md / ADR 0041.

## Findings

| # | Location | Severity | Rule | Finding | Suggested fix |
|---|---|---|---|---|---|
| 1 | `src/core/chat_input/shown.rs:2` | low | Code style (the rest of the file keeps to 100 columns) | The second line of the module doc is 165 characters long: two sentences that a rewrap missed. | Rewrap the doc comment to 100 columns. |
| 2 | `src/core/app/mod.rs:141`, `src/core/ui/chip_view_tests.rs:1-30` | low | COMP-4; commit claim "the root names no type of the model of the chat input" | The root still re-exports `ChipView` and `context_lines` of `chat_input::composer::chip_view`. After this change, the only user of `app::ChipView` is the screen's unit test `a_frame_takes_the_rows_that_fill_the_window` (and `an_empty_line_is_a_row_of_the_window`). That test builds and scrolls a model of `chat_input` from `ui`, and the screen no longer touches that type. `app::context_lines` has no user. The graph does not count tests or `pub use`, so the keys do not show this. | Move the two BUDGET-1/CLAUDE-49 tests next to `ChipView` in `chat_input`, or write them through `ChatPane::chip_window_lines`/`chip_window_rows` with a 90,000-line window. Then drop `ChipView` and `context_lines` from the re-export (keep `ChipMove`, which the root uses for messages). |
| 3 | `src/core/agent/input.rs`, `src/core/chat_input/facts.rs` | low | Step 4 (a query exists for a reader) | Seven queries have no caller in `src`, only `tests/common/input.rs`: `input_cursor`, `input_selection`, `date_open`, `chip_text`, `chip_file`, `slash_commands`, `chip_window_scroll`. They are valid queries and replace the old `composer(..)` reads of the integration tests, but their doc comments do not say that only the tests read them. | Say in the PR (or in one line per doc comment) that the tests are their readers. No code change needed. |
| 4 | `tests/common/input.rs:58-66` and callers (`session_input.rs:95`, `ui_flows.rs`, `chat_history.rs`, `note_to_spec.rs`) | info | Tests | `chip_text(label)` finds the first chip with that label. A test that used to read `chips()[1].context` now reads `chip_text(chips()[1])`, so if two chips shared a label it would read the first one's text. All current callers use distinct labels, so the assertions keep their meaning. | No change needed. A `chip_texts` by index would make it exact if a future test needs duplicate labels. |
| 5 | commit `9c167abc` | low | AGENTS.md Tests (test first) | The tests were written after the code. The implementer saw each one fail by breaking the code once (skill §11, last rule), which shows that the tests guard the code but is not test-first. | Record it in the PR description. No code change. |
| 6 | `tests/common/input.rs` `at_hits`, `tests/ui_panes/ui_flows.rs` | info | Tests | `at_hits` now gives the page of hits (at most 4) instead of all hits. `ui_flows` checks `hits[0]` with the selection on the first page, so the meaning is the same. | No change needed. |

## Can #310 close?

Yes, when this commit lands together with PR #385. The issue is of type Task.

The expected results of #310 are all met:

- The root and the screen get views of the input and the lifted outs: this commit and #385 (a).
- No getter hands out the child's model: `Agent::chat()` and `info::composer` are gone, and
  `ChatPane::composer` is `pub(in crate::core::chat_input)`.
- The group has one message per child: #385 (c).
- The time is a parameter of `update`: #385 (d).
- No graph key ends above its base: all four keys went down.

The 4 listed `tea_edges_past_the_parent` items are gone. The root still names `EditMsg`, but only
as a message it builds, which the key does not count.

The PR that closes #310 needs a `## Requirement changes` section (Task). Finding 2 is optional
cleanup and does not hold the issue open.
