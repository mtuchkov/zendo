# Critic of R1 part C (plan rev 4, part 5: decisions in the pillars)

Change `00544380..0e487549` (5 commits) of branch `r1`, checked in the clone `/data0/tmp-s4/s6/crit-r1c` at
`0e487549`. Plan `/data0/tmp-s4/s6/r1-plan.md` §3 and §4 part 5; report `/data0/tmp-s4/s6/r1c-report.txt`.

## Verdict

**Changes requested: 3 medium, 3 low.** The mechanics are clean. The full check is green, no baseline number
rose, the graph is fresh in each commit, the snapshots did not change, the messages pass, the author is the
user, and there is no attribution. The 19 items that went are real moves, with one exception: the item that 5.4
clears with `SaveBase` (F2). The tests are strong: 8 of 8 mutations were caught. The open points are about how
the rule is applied. 5.2 keeps copies of child facts in the group, while D-RC4 and D-RC6 call such a copy
forbidden (F1). 5.4 clears an item with an out that only packs facts, which D-RC6 calls forbidden (F2). Two of
the D-RC3 items could move with no copy and no new out (F3).

## Findings

| Id | Location | Severity | Rule | What | Fix |
| -- | -- | -- | -- | -- | -- |
| F1 | `agent/mod.rs:88-93`, `agent/said.rs:23-27`, `agent/processes.rs:116` against `agent/reads.rs:56,94,111`; report D-RC4, D-RC6 | medium | brief "no copy state"; plan §3 D-R1-1; consistency of the decisions | 5.2 keeps copies of child facts in the group (`api_ready`, `api_pending`, `cannot_fork`, `takes_job`, filled by `Light`, `Forks`, `TakesJob`), and clears 4 items with them. The group still has readers that ask the child for the same facts: `Agent::cannot_fork()` asks the connection, and `Agent::takes_job()` / `idle()` (also used by `recap_at`) ask the work. So one group has two sources for one fact, and an out that is missed makes them disagree. No test compares the copy with the child. D-RC4 and D-RC6 use the opposite rule: they keep items because "a copy in the receiver would be a second state that only outs keep equal". Part C cannot use both rules. | Choose one rule. **(a)**, which the part-5 heading "the parent gets facts by outs" supports: the group reads only its kept fact (`cannot_fork()`, `takes_job()` and `idle()` read the fields), with a test that the copy follows each change. Then judge D-RC4 `writes_news` (`waiting_load`, one ticket) and D-RC6 `library_news` (`waiting_paths`) again by the same rule: the owner tells each change, as `TakesJob` does. **(b)**: copies are forbidden. Then the items of `sessions_update`, `settle` and `job_tick` stay open. |
| F2 | `docs/navigation/library/text.rs` `save_base`; `library/msg.rs` `Msg::SaveBase`; `shared/library_io.rs` `Out::SaveBase`; `docs/navigation/library_feed.rs` `Navigation::save_base` | medium | plan §3 "an owner method that only packs a fact into a type named …Msg/…Out" | `Library::save_base(&self)` changes nothing and decides nothing. It returns the note found under the first known name and `waiting_load()`. `Navigation::save_base` sends the message and unpacks the out at once. This is a query in the form of a message, and it clears `Navigation::update → core/library`. D-RC6 keeps 5 items for exactly this reason. | Give the save itself to the library: a library message with path, body, new and names. The library then tells the save with its facts, and navigation forwards it as `Out::SaveOn`. The fact goes with an event, not with a query. Otherwise keep the item open in D-RC4 (count 199). |
| F3 | `docs/storage/backups.rs` `Storage::hold` (2 items: `Writes.text_of`, `Conflicts.text_of_zendo`); D-RC3 | medium | brief "judge HARD each item left"; plan §3 D-R1-1 | The item could move honestly. `ConflictsOut::Hold` is sent from three places (`conflicts.rs` Keep and Look, `conflicts/found.rs:41`). After the message, the conflicts could add their text of zendo to it, as 5.4 already does for the open note in `Load { open }`. The writes, whose waiting text is the subject, then decide `lost` (`WritesMsg::Hold { …, zendo }` → `Out::NotWritten`). This needs no copy and no new out. The reason "a new fact on many outs" does not hold for three places of one out. | Move it. Otherwise give the exact reason in the item list. |
| F4 | `storage/backups.rs` `conflict_said` (Failed), `storage.rs:139` `writes_update`, `storage/choice.rs` `chosen`; D-RC3 | low | as F3 | Each could move, at a higher cost than the report says. **`conflict_said`**: the same mechanism as F3, with the text of zendo on `ConflictsOut::Failed`. The writes decide `stopped_for && held && latest != zendo`. **`writes_update`**: `Loads` (`load_before`) has no model of its own and already matches on `WritesMsg`, the message of a sibling. If it moves into the writes, the decision goes with its data and the sibling type goes too; an out `Settled(path)` would also work. **`chosen`**: the choice changes only the writes (release, hold, write) and reads only their waiting text. D-R1-1 says "the component whose state changes decides", so `choice.rs` belongs in the writes, whose outs would be Take, KeepBoth, the write, Flash, Reload and NotWritten. "Same reason" is not the reason. | Move them, or name these alternatives and their cost for the user. |
| F5 | `agent/conversation.rs` `Msg::Names`, `conversation/transcript/names.rs` `Threads::names(&self)`, `agent/settle.rs` `name_tick` | low | plan §3, same shape as F2 | A request and answer through the message type that changes nothing (`names_due` → `NameOut::Due`, unpacked at once in `name_tick`). It passes because it holds a real decision: the NAMES-1 gate `size_to_name` and the prompt of NAMES-2. It has the same shape as F2, though. | No change needed if F2 is fixed as proposed. Otherwise give the reason that it passes in the commit, so that the rule stays one rule. |
| F6 | `agent/conversation/chat_input/pane.rs:260` `session_with` | low | plan §3 "a read moved into a helper" | The old item `label_image → Composer.chips` went honestly, because the composer now finds and labels the chip. The choice of the session still reads the chips of each composer, through `session_with`. That read was there before, and the graph does not count it. | Optional: give `LabelImage` to each composer; the one that has the chip labels it. |

D-RC6, item by item. I agree for `keep_both`, `storage_said` and both `loaded_into_editors` items. They pass on
texts of the library and of the editors with no decision. A copy of the texts would be large, and an out would
only pack them. For `library_news`, see F1.

D-RC7: I agree. The writes own the failed writes, so they build the one `Cmd::LoadNotes` (`Writes::load`,
`storage/writes/ends.rs`). `loads::load` sends the cancel of the old load before the new load (TICKET-6, the
same order as before). The command is the base type `library_io::Cmd`, so this is no COMP-2 issue.
`each_write_is_built_in_one_place` now names `docs/storage/writes/ends.rs`. When the S76-22 add is removed,
three tests fail (M4).

D-RC1: no change needed. In `hover_out` the path is `here.doc`, as before. For a hover that the root sends, the
servers now judge the server that the request actually goes to. This is more exact, and NAV-15 still holds.

D-RC5: no change needed. `Library::today` was `pub`. It is now `#[cfg(test)] pub` (narrower), and the tree gets
the day in `Out::Notes`.

## Mutations

Each was planted in `0e487549`, run with `cargo nextest run -p zendo-core --no-fail-fast`, and reverted with
`git checkout HEAD -- <literal path>`. The tree was clean afterwards.

| # | Mutation | Caught by |
| -- | -- | -- |
| M1 | `codenav/lsp.rs`: the Hover guard `if !self.ready(path)` → `if false && …` | `a_hover_asks_only_a_server_that_reads_no_code` |
| M2 | `connection/link.rs` `ask_api`: an image always comes back unasked | `an_image_comes_back_unasked_only_where_the_agent_takes_images`, `asks::the_group_chooses_how_a_pasted_image_gets_its_name` |
| M3 | `writes/outside.rs` `apart`: the filter "unless the chosen file holds it" removed | `a_text_apart_from_the_chosen_version_waits_for_a_new_backup` |
| M4 | `writes/ends.rs` `load`: the files of failed writes not added | `docs::tests::a_load_looks_at_the_files_of_failed_writes`, `storage::tests::a_load_looks_at_the_files_of_failed_writes`, `backups::tests::every_load_looks_at_the_files_of_failed_writes` |
| M5 | `background_work.rs`: `TakesJob` told only on true → false | `the_work_tells_when_the_agent_can_take_a_job` + 9 tests of settle and work |
| M6 | `library/text.rs` `saw`: the check of the newest load removed | `the_newest_load_tells_the_files_that_it_saw`, `only_the_newest_load_marks_the_file_of_a_failed_write` |
| M7 | `transcript/names.rs`: the gate `size_to_name()?` → `.size` | `a_session_is_due_for_a_name_when_its_conversation_has_a_question_and_an_answer` |
| M8 | `storage/writes.rs` `base_of`: `new: false` after a failed write | `the_write_of_a_new_note_whose_write_failed_is_new_again` |

Logs: `/data0/tmp-s4/s6/crit-r1c-logs/mut1.log` (M1-M4: 7 failed), `mut2.log` (M5-M8: 14 failed).

## Evidence

- Full check on `0e487549` (`CARGO_INCREMENTAL=0`, target `crit-r1c-target`):
  - clippy `-D warnings`: exit 0.
  - nextest: 5680 passed, 0 failed, 14 skipped.
  - `cargo test --doc`: exit 0.
  - `fmt --check`: exit 0.
  - `.githooks/baseline-check.sh --base fd6a6e6b`: all five files pass.
  - Logs: `crit-r1c-logs/{clippy,nextest,doc,fmt,baseline}.log`.
- Baselines against `fd6a6e6b`: only lower.
  - `graph_decisions_outside_owner` 217 → 198
  - `graph_core_cross_edges` 250 → 246
  - `tea_components_without_shape` 22 → 9
  - `parent_doors` 24 → 1
- Items: 217 at `00544380`, 198 at `0e487549`. 19 removed, 0 added (`comm` of the item lists, `crit-r1c-logs/items-{a,b}.txt`). The 11 pillar items that stay equal the report's list.
- Graph: at each of the 5 commits, `ZENDO_UPDATE_GRAPH=1` with the graph test gives exit 0 and no diff of `tests/app-graph.{md,dot}` or `app-graph-top.dot` (`crit-r1c-logs/graph-<sha>.log`).
- Snapshots: no `tests/snapshots` file changed. The commits change only `crates/`, the graph files and `tests/graph-baseline.toml`.
- Commits: each message passes `.githooks/commit-msg`. The author and committer are the user. There is no `Co-Authored-By` and no AI attribution ("agent" appears only as the product's agent).
- No new `testing` hook, no `cfg(test)` re-export, no exception, no `by_design` line. The only new `#[cfg(test)]` items are `mod tests` and the narrowed `Library::today`.
