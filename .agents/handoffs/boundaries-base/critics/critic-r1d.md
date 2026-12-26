# Critic of R1 part D (plan rev 4, parts 6 and 7) and of the cherry-pick of the part C fixes

Change `8d3d890b..ba97ac34` (13 commits) of branch `r1comb`, checked in the clone `/data0/tmp-s4/s6/crit-r1d` at
`ba97ac34`. Inputs: plan `/data0/tmp-s4/s6/r1-plan.md` rev 4 (§2, §3, §4 parts 6 and 7), the implementer report
`/data0/tmp-s4/s6/r1d-report.txt`, and the earlier critics `critic-r1c.md` and `critic-r1cfix.md`. This is round 1
of part D.

## Verdict

**Changes requested: 4 medium, 5 low.**

The mechanics are clean:

- The full check is green, and no baseline number rose against `fd6a6e6b`.
- The graph is fresh in each of the 13 commits.
- No snapshot and no flow test changed.
- The messages pass, the author is the user, and there is no attribution.
- The 8 cherry-picks carry the same code and the same messages as `0e487549..5e672712`.

The `Shown` copies are built as the plan says:

- Each pillar tells its record once per change, at the end of `update` only.
- The records hold only flags and slots. They hold no path, no text and no key.
- The root keeps the copy in a private field and sets it before the caller reads the outs.

Each of the 17 items of 7.1 to 7.3 that went is a real move. None is a query as a message.

The open points:

- 5 of the 23 copy items have no test that fails when their copy read is inverted, and 2 more are pinned only in part (F1).
- Three pillar updates bypass `app::shown`, against the invariant that the copy depends on (F2).
- Two items left in D-RD1 and D-RD3 could move honestly (F3, F4).

## Findings

| Id | Location | Severity | Rule | What | Fix |
| -- | -- | -- | -- | -- | -- |
| F1 | `app/find.rs` `find_said` (Left), `app/selection.rs` `add_to_chat`, `add_line_to_chat`, `mouse_to_chat`, `app/mouse.rs` `wheel` (writing), `mouse_in` (full screen), `app/chat.rs` `paste_in` (full screen) | medium | plan §3 D-R1-2 "a test of each item pins it"; brief "each pinned?" | I flipped each copy read on its own and ran `zendo-core` + `zendo` each time (mutations C1–C29 below). No test failed for 5 items: `find::find_said` (C12), `selection::add_to_chat` (C25), `selection::add_line_to_chat` (C24), `selection::mouse_to_chat → agent` (C26 the terminal label, C27 the focus) and `mouse::wheel → docs` (C22, write mode). Two items are pinned only in part: the full-screen branch of `chat::paste_in` (C3) and of `mouse::mouse_in` (C19). `pane_terminal` reads the pillar, not the copy, so C3 is no equivalent mutant. Commit 22bd0353 says that "the flow tests … pin the other items through real messages". For these 7 reads that is not true. | Add a unit test in `app/shown_tests.rs` for each read, in the form of the five that are there already: set the copy against the pillar and check the receiver. For example: find left with a full screen in the copy; `add_to_chat` and `add_line_to_chat` keep the focus and flash while the copy says that the chat shows; `mouse_to_chat` labels "Text from the terminal" by `pane_slot` and moves the focus by the copy; the wheel over the note moves rows while the copy says write mode; a paste and a mouse move go to the full-screen session of the copy. |
| F2 | `app/new_loaded.rs:26-27` (`app.docs.update(Logs Loaded)`), `app/note_tabs.rs:62-63` `rename_tabs` (`app.docs.update(tabs_renamed)`), `app/selection.rs:85-86` `transcript_text` (`app.agent.update(view_settle_selection)`) | medium | plan §11 risk "Shown comes from one function after each update"; the doc of `app/shown.rs` ("Each update of the four pillars goes through a function of this module"); commit 7a048044 | The change routed every single-line call through `shown::*`. These three calls are split over two lines by rustfmt, and they still call the pillar directly. An `Out::Shown` of these updates would be dropped, and the copy would go stale. None of the three messages changes a fact today, so no route is wrong now. But the invariant that the copy depends on is broken, its doc states the opposite, and nothing guards it. | Send the three calls through `shown::docs` and `shown::agent`. Guard the invariant with a source check: `.(docs\|agent\|sound\|look)` followed by `.update(` across lines appears in `core/app` only in `app/shown.rs`. Plant a two-line call to show that the check fails on it. |
| F3 | `app/delta.rs:29` `delta::key`; report D-RD1 | medium | brief "each item left: could it move honestly?"; plan §3 D-R1-2 | The only read of the item is `Docs.writing`. That read only picks whether the key goes to `files::start_write` or nowhere: `Some(DeltaAct::Write) if !writing`, else `_ => {}`. The reason in D-RD1 ("the start of write mode runs root code") argues against a move into docs. It does not argue against the copy. Write mode is a routing fact, and this item has the same shape as `count_selection` and `mouse::wheel`. | Read `app.shown.docs.writing` and pin it with a `shown_tests` test: with write mode in the copy, the key of the delta starts nothing. The count goes 151 → 150. |
| F4 | `app/files_open.rs:106` `files_open::shown`; report D-RD3 | medium | brief "each item left: could it move honestly?"; plan §3 one-pillar move | The reason in D-RD3 ("the layout of the note pane, the rows of the key, the source lines of the root") holds for `to_line`, `to_name` and `rewrap`, but not for `shown`. The only read of `shown` is `Docs.writing`, and it guards `fit::model::hold_document`. `hold_document` reads only docs facts (`library_view().current`, `held_version`, `text_of`) and sends one docs message (`editor_hold(path, text)`). Both are one-pillar decisions. As a docs act ("hold the current document of the library unless write mode"), they leave the root together, and the text copy through the root goes too (BUDGET-1). `hold_document` is an 8.1 item of the plan. | Move both in part 8.1 as one docs act, test first. Or, if they stay, give `shown` its true reason in D-RD3 and in the commit message of the part. |
| F5 | `docs/msgs/editor.rs` `editor_resume_log`, `editor_anchor`; `msgs/writes.rs` `writes_then`; `msgs/work.rs` `work_want_diff`; `msgs/read.rs` `read_click`, `read_soft_stop`; `msgs/large.rs` `large_reopen`; `msgs/tree.rs` `tree_moved_here`; `msgs/library.rs` `library_take_place` | low | S6 "narrow the interface of each pillar" | No code outside docs calls these 9 constructors any more, and no test does either. Only `docs/wish.rs` uses them. They are still `pub`, so the root can send the raw act and skip the decision that is now in `Wish`. The graph would count such a read again, so this is low. | `pub(in crate::core::docs)`, or private where `wish.rs` is the only caller. |
| F6 | `docs/wish.rs:6`, `docs/wish_tests.rs:4` `use crate::core::app::Mode` | low | COMP-2 (a component names no type of its parent) | The docs pillar names the base type `edit_mode::Mode` through the path of its parent, `core::app`. `wish.rs` is the only non-test file of docs that does so. `docs/editing/editor.rs` takes it from `shared::edit_mode`. | `use crate::core::shared::edit_mode::Mode;` |
| F7 | `zendo-base/src/core/shared/shown.rs` module doc | low | a doc must state what holds | The doc says that "the root reads nothing else of a pillar to pick a receiver". But `input::key_pane`, `input::slash_types`, `input::help_pane_now` and `terminal::pane_terminal` still pick receivers from the pillar queries of the same facts. `pane_terminal` is even called by the copy items `paste_in` and `key_screen`, so one route reads two sources. The graph does not count them because they send no message. | State the true scope (the copy items of 6.2; the other readers follow in parts 8–10), or let these readers take the copy. |
| F8 | `docs/wish_tests.rs` | low | tests pin what they name (COMP-4) | `the_delta_wants_the_diff_of_the_document_of_the_note_pane` passes when no `DiffWanted` comes at all, because `all` over an empty match is true. The reopen half of `the_acts_of_a_large_document_need_one` still passes with the `large_shows` guard removed (P5). The "no held key" guard of `LargeStart` fails no test (P9). The unit tests of `ClickRow`, `HoldsOp` and `TreeMovedHere` cover only the branch that does nothing. Their other branch is pinned by flows (P4, implementer m4). | Assert that one `DiffWanted` comes, with the empty path. Add a large document with and without a peek for `LargeStart` and `LargeReopen`, a click on an annotation row, and a move inside the repository. |
| F9 | `app/files_apply.rs:28-30`, `app/events_said.rs:24`, `app/modes.rs:65`, `app/sound.rs:52` | low | one writer of the copy; outs that are lost | The four `Out::Shown` arms cannot be reached, because `shown::*` filters the record out. They write the copy a second time. `docs_said` drops `Autosave`, `LargeWrites` and `HeldBack` with no action. A later caller that sends `Wish::HoldsOp` through `docs_msg` would lose `HeldBack`, and the op would not wait. | Let the four arms do nothing, with a comment that `shown::*` keeps the record. Name in a comment on the three dropped answers that only the callers of their acts read them, or add a `debug_assert!` that no other caller gets them. |

## The `Shown` copies (6.1)

- **Told only on change**: `Agent::update`, `Docs::update`, `Sound::update` and `Look::update` compare the record before and after, and push `Out::Shown` last. `Docs::news` now calls `route` for `News::Plain`, so the record is not told twice. Four owner tests check this: one change, no change, and the start equal to the default.
- **The root keeps the copy**: `App.shown` is private to `core::app`. Every single-line pillar update goes through `shown::{docs, agent, sound, look}`, which sets the copy while it collects the outs. The copy is therefore current before the caller handles the first out, and in a nested update the newest record wins. F2 lists the three updates that bypass it.
- **No decision in disguise**: `DocsShown {writing, float_open}`, `AgentShown {chat, full_screen, pane_slot, held}`, `SoundShown {focused}` and `LookShown {open}` are the facts that §3 names. `held` is `hold().is_some()`, so it carries no session data. The slots choose which terminal gets a key. No public `&mut self` method of the four pillars changes a fact outside `update`. The pillars are never replaced after `new::model`.
- **Owner-side mutations**: O1 (`pane_slot` never told) and O2 (`held` never told) are caught by flows. The root copy test compares only 6 of the 8 facts, but the flows cover the other two.

## Items of 7.1–7.3 that went (17)

Each is a real move. The group decides with its own facts and acts through its own children. No out only packs a fact:

- `Autosave`, `LargeWrites` and `HeldBack` each carry the result of a decision of the group, and the group also acts.
- `LargeRefused` is a `Flash` with the words that the group makes from its own fact, so it is an event, not a query.
- `ReadMark` and `SoftStop` (D-RD4): the root kept the cursor in a local; the group now keeps it in the private `read_mark`. `key_read` always sends the pair, and nothing else sends either. MODEL-2 holds.
- The order of `Anchor` changed: the anchor is now set before `move_rows`. This is equivalent, because `Vertical` and `Place` keep the anchor. P8 and the flow test `select_up_starts_where_the_cursor_was` pin it.
- `prose` moved into the editor, which reads `path_in(Front)`, the same path that `edit_path` gives. P3 pins it.

## Items left

- D-RD1: `start_write`, `write_note`, `open_float`, `close_float` and `write_vertical`. The reasons hold: BUDGET-1, root saves between the decision and the act, and the screen spans. `delta::key` is F3.
- D-RD2: `read::large::fit`, `cursor_to_read`, `click_task`, `click_task_in_write` and `jump_to`. The reasons hold.
- D-RD3: `file_done`, `undo_move`, `move_file`, `rewrap`, `when_open`, `to_line`, `to_name` and `start_step`. The reasons hold. `files_open::shown` is F4.

## Mutations

Mutation method:

- All 38 mutations were planted at once, each gated by an env var through a temporary `zendo_core::zmut`.
- The planted tree passed with no mutation (3057 passed).
- Each mutation ran alone with `cargo nextest run -p zendo-core -p zendo`, which stops at the first failure.
- All files were reverted with `git checkout HEAD -- <literal paths>`, and the tree was clean at the end.

Summary: `crit-r1d-logs/mut-summary.txt`; logs: `crit-r1d-logs/mut-<id>.log`.

| Id | Mutation | Caught by (first) |
| -- | -- | -- |
| C1 | `attach_tree_file` chat flipped | `ui_flows::a_in_the_tree_adds_the_file_to_the_chat` |
| C2 / C4 / C5 | `paste_in` held / chat / writing flipped | chat and editor flows (10+ each) |
| C3 | `paste_in` full screen → none | **not caught** |
| C6 | `code_hover::moved` focus flipped | `code_hover::a_key_closes_the_hover_…` |
| C7 | `count_selection` writing flipped | `usage::a_mouse_selection_counts_as_a_copy` |
| C8 | `open_find_with` full screen → none | `terminal::alt_slash_opens_find_over_a_full_screen_session` |
| C9–C11 | `track_recent` look / float / full screen | `annotations::an_answer_to_an_earlier_document_…` |
| C12 | `find_said` full screen → none | **not caught** |
| C13 / C14 | `key_screen` full screen / held | sessions and chat flows |
| C15 / C16 | `click_back` / `click_tab` float flipped | jumps and doc_tabs flows |
| C17 / C18 | `mouse_in` held / float flipped | chat flows |
| C19 | `mouse_in` full screen → none | **not caught** |
| C20 / C21 | `press` / `wheel` pane slot flipped | transcript_selection flows |
| C22 | `wheel` writing flipped | **not caught** |
| C23 | `read_action` chat flipped | `interactivity::a_switch_of_the_session_or_a_close_…` |
| C24 / C25 | `add_line_to_chat` / `add_to_chat` chat flipped | **not caught** |
| C26 / C27 | `mouse_to_chat` pane slot / chat flipped | **not caught** |
| C28 / C29 | `press_in_session` full screen / look flipped | `terminal_mouse::a_program_in_the_chat_pane_gets_the_mouse` |
| O1 / O2 | the agent never tells `pane_slot` / `held` | terminal_mouse and handoff flows |
| P1 | `ChatShows` guard flipped | `wish::tests::write_mode_stays_when_the_chat_takes_the_screen` |
| P2 | `SoftStop` ignores the mark | `table_selection::the_keys_stop_at_the_edge_of_a_cell_…` |
| P3 | a new note is code | `text_input::a_new_note_before_its_first_save_is_prose` |
| P4 | `ClickRow` keeps the head rows | `annotations::a_click_on_an_annotation_keeps_the_cursor_out` |
| P5 | `LargeReopen` without the `large_shows` guard | **not caught** (F8) |
| P7 | `Autosave` without changes | `files_apply::tests::a_title_move_asked_before_…` |
| P8 | `Anchor` always at the cursor | `wish::tests::a_selection_by_rows_starts_at_the_cursor_…` |
| P9 | `LargeStart` ignores the peek | **not caught** (F8) |

## Evidence

- **Cherry-picks**: for each pair (286930a9→71484bdb … 5e672712→8403e234), `git diff` of each commit without the graph files is identical line for line (`difflines=0`). The full messages are equal. Script: `crit-r1d-logs/cp.sh`.
- **Full check** on `ba97ac34` (`CARGO_INCREMENTAL=0`, target `crit-r1d-target`):
  - clippy `-D warnings`: exit 0.
  - nextest: 5728 passed, 0 failed, 14 skipped.
  - `cargo test --doc`: exit 0.
  - `fmt --check`: exit 0.
  - `.githooks/baseline-check.sh --base fd6a6e6b`: all five files pass.
  - Logs: `crit-r1d-logs/{full,clippy,nextest,doc,fmt,baseline}.log`.
- **Graph**: at each of the 13 commits, `ZENDO_UPDATE_GRAPH=1` with `the_numbers_of_the_graph_of_the_app_only_go_down` exits 0 and leaves no diff (`crit-r1d-logs/graph.log`). `graph_decisions_outside_owner` goes 198, 197, 196, 194, 193, 192, 191, 191, 191, 168, 159, 154, 151.
- **Items**: `comm` of the item lists (`crit-r1d-logs/items-<sha>.txt`):
  - 6.2 removes 25 entries and re-adds 2 narrower ones (`track_recent → docs (library_view)`, `mouse_to_chat → docs (edit_path, read_scroll)`), net 23.
  - 7.1 removes 9, 7.2 removes 5 and 7.3 removes 3, with nothing added.
  - The items that stay in the modules of part 7 equal D-RD1 to D-RD3 plus the 10.x items (`read_action → docs`, `terminal::*` → agent).
- **Snapshots and flows**: `tests/` changes only in `tests/graph-baseline.toml` and the graph files.
- **Commits**:
  - Each message passes `.githooks/commit-msg` (`crit-r1d-logs/msg-<sha>.txt`).
  - The author and committer are the user.
  - There is no `Co-Authored-By` and no AI attribution.
- **No guard weakened**:
  - No new `testing` hook, no `cfg(test)` re-export, no exception and no `by_design` line. The only new `cfg(test)` lines are the `mod tests` of `shown_tests.rs` and `wish_tests.rs`.
  - The one change of a check (`core_update.rs`, `Loads._`) comes from the cherry-pick df120a24, which critic-r1cfix accepted.
- **Note for the orchestrator**: the round-3 and round-4 fixes of part C (`r1cfix2`, N1: the counted read of `save_base`, count 192) are not on `r1comb`. Until they land, every count on this branch is one lower than the true count.
