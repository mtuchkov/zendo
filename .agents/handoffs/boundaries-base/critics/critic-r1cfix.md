# Critic of the fixes of R1 part C (round 2 of part C)

Change `0e487549..5e672712` (8 commits) of branch `r1`. I checked it in the clone `/data0/tmp-s4/s6/crit-r1cfix` at
`5e672712`. Inputs: the findings `/data0/tmp-s4/s6/critic-r1c.md`, the report `/data0/tmp-s4/s6/r1cfix-report.txt`
and plan `r1-plan.md` rev 4 §3.

## Verdict

**Changes requested: 1 medium, 3 low.**

The mechanics are clean. The full check is green and no baseline number rose. The graph is fresh in each commit
and the snapshots did not change. The messages pass, the author is the user, and there is no attribution.

F1, F3, F4 and F6 are real moves. F5 holds as the report states it. F2 is still open, and in a form that hides it
from the count (N1). The rise of the edge is real, but an honest form exists. Rule (a) is applied the same way in
the agent group and the docs group, and no reader asks the child for a kept fact any more. One weakness of rule (a)
as built is not guarded (N2). Two smaller points are N3 and N4.

## Findings

| Id | Location | Severity | Rule | What | Fix |
| -- | -- | -- | -- | -- | -- |
| N1 (F2) | `docs/navigation/library_feed.rs` `Navigation::save_base`, `library/text.rs` `Library::save_base`, `library_io::Out::SaveBase`, `library/msg.rs` `Msg::SaveBase` | medium | brief "no query as a message"; plan §3 (an owner method that only packs a fact into an out); the count is a recorded fact | The rise is real. In `r1cfix-logs/f2-graph.log` the attempt adds the pair `library_io::Out → text::shared::Shared`. `News → Shared` exists already, but the graph counts each type pair, so `graph_cross_edges` goes 1189 → 1190. The form that stays is the query as a message that F2 named: `SaveBase` changes nothing in the library, and navigation unpacks the out at once. The graph does not see this pattern. So the item is not counted, and 191 claims one item fewer than the code has. The report calls the read form a "rise", but it is a rise only against the tip. Folded into the commit of 5.4, that commit lowers the count by one less, and no commit raises a number. | Give the read back to `Navigation` as a counted item. Fold it into the 5.4 commit (`git commit --fixup` + autosquash) and move the later baseline numbers up by one, so that the count reads 192 and is true. Name the item as open, with the reason from `f2-graph.log`. Another form is to carry the body in a type that `library_io::Out` already holds (`Note`, path and body). That adds no edge, but only if a save really is a note to the user's eye. Otherwise it is a disguise. I recommend the read. |
| N2 | `navigation/library/update.rs` `Library::update` (`LoadWaits` last); `storage.rs` `Storage::update` (`Settle` → `Waiting` last) | low | rule (a) "the receiver keeps the change": the copy must end equal to the owner | Each copy is computed at the end of the child's update, but it is routed after the earlier outs of that update. Routing those outs can start a nested update of the same child: `Navigation::seen` → `ReloadSoon`, and the storage outs `Chose`, `Retry`, `Base` and `Old` → `Docs::storage_update`. If the outer and the nested update both change the fact, the receiver gets the older value last and keeps it. The owner then tells nothing more, because `told` and `was` are already new. I traced each recursion and found no reachable case today: `ReloadSoon` does not reload while a load waits, and each storage update that recurses does not change the waiting paths itself. No test pins this. The old reads could not go stale. | Pin it with a docs test: a cascade with a nested change, after which the library's kept paths equal the waiting writes and the loads' `waits` equals the library. Or tell `Waiting` once at the end of the docs cascade (route the outs, then settle the storage). Also state the condition in the doc comments of `LoadWaits` and `Msg::Settle`. |
| N3 | `storage/writes.rs` `Writes::in_no_file` against `storage/facts.rs` `Storage::texts_in_no_file` (used by `quit_warning`, `Docs::texts_in_no_file`) | low | one rule, one place (D-R1-1: the decision lives with its data) | The rule of S74-20 ("the text that waits is in no file") is now written twice. The writes judge it with the `zendo` of the out, and the storage group judges it again by reading `writes.text_of` and `conflicts.text_of_zendo`. A later change to one copy will not reach the other. | Let `texts_in_no_file` call the writes' judgement with the conflicts' fact, for example `writes.in_no_file(path, conflicts.text_of_zendo(path))` with `pub(in …storage)`, so that the rule has one body. |
| N4 | `navigation/library/update.rs:43` | low | BUDGET-1 (no copy that is not needed) | `Msg::News` clones `writes_wait` for every news, but `news::message` reads it only for `Loaded`. Hashes, folders and looks come often. | Pass the paths only for `News::Loaded`, or pass `&[PathBuf]`. |

Observations (no change needed in part C):

- `Docs::waiting_load` was read only by `tests/sessions_term/core_messages.rs:1107` already at `0e487549`. After
  be57b815, its only use in `src` is that wrapper (`Navigation::waiting_load` → `Docs::waiting_load`). A fact that is
  public only for a test predates this part. It belongs in the handoff, not in this round.
- Mutation M6 below was planted by mistake on `ChatPane::set_commands`: the slash commands were sent to the sessions but
  not to the tabs. No test of `zendo-core` caught it. This gap predates the change and is outside it, and I did not
  run the root tests on it. It also belongs in the handoff.

## Each fix of round 1

- **F1, rule (a): fixed and consistent.** In the agent group, `cannot_fork`, `takes_job`, `idle` and `recap_at` read
  the kept fields, and so do `api_ready` and `api_pending`. The link keeps no fork flag any more, and
  `BackgroundWork::takes_job` is private. `TakesJob` is told from `BackgroundWork::update` on each change. No `&mut`
  method of the work bypasses `update`. `takes_recap` still reads `work.has_no_job()` and `connection.ready()`, but
  those are other facts, not kept copies. In the docs group, the library keeps `writes_wait` and the loads keep
  `waits`. `Storage::waiting_paths` and `loads::writes_news` are gone, and nothing reads `navigation.waiting_load()`
  in storage or docs any more. N2 is the remaining risk.
- **`Loads._` removed from the tickets-outside-a-Latest list of `core_update`: a real change of representation.**
  `Loads` is now `HashMap<PathBuf, VecDeque<(Shared, bool)>>` plus `waits: bool` and holds no `Ticket`. So the entry
  could not stay, and nothing is hidden from the check. The behaviour is the same:
  - Tickets only grow, so "the ticket at the ask equals the ticket now" holds exactly when "a load waited at the ask
    and nothing changed since". `load_changed` clears every flag on each change.
  - The library updates whose outs are dropped (`HasText`, `Moved`, `SaveBase`, `GiveNotes`) do not change the load,
    so no `LoadWaits` is lost.
  - `Msg::News` now goes to `apply` instead of `update`, which avoids telling `LoadWaits` twice.
- **F3: fixed.** `zendo` is filled at the end of `Conflicts::update`, the same moment at which the old
  `Storage::hold` read it. `Held` runs the same hold, then the same comparison.
- **F4 `conflict_said`: fixed.** `held ∧ in_no_file(zendo) ∧ stopped_for` equals the old
  `stopped_for ∧ texts_in_no_file().contains`.
- **F4 `Out::Settled`: an event, not a packed fact.** It is told once, on the change from "ran" to "runs no more".
  The condition changed from "named ∧ ¬runs" to "named ∧ ran ∧ ¬runs". This makes no difference in reachable states:
  the loads note a write only while its path runs (an ask clears `failed`), and every message that stops a run is
  in `settles()`, `Chosen` included. M1 confirms it: the old condition fails only the three unit tests that check
  the exact outs, and no storage or docs behaviour test fails. `Loads::follow` still names `WritesMsg`. That type of
  a sibling is fewer places than before, but it is not gone.
- **F4 `chosen`: fixed.** The choice lives in `writes/choice.rs`. The write on the chosen file goes back as
  `Out::Again` through `Storage::write`, so S76-25 and `each_write_is_built_in_one_place` still hold.
- **F5:** the reason holds. `name_tick` carries the real decisions NAMES-1 and NAMES-2, and `save_base` carries none.
- **F6: fixed, and the change of behaviour is right.** CLAUDE-38 reads "When the name of a pasted image comes while
  its chip is in the chat input, the system shall label the chip". Each input that holds the chip meets that
  condition. CLAUDE-47 ("the chat input of the session of that chip") limits nothing when two inputs hold the same
  image. The pane reads no chips any more (`session_with` is gone).

## Mutations

Each mutation was planted in `5e672712` and run with `cargo nextest run -p zendo-core --no-fail-fast`. I reverted each
with `git checkout HEAD -- <literal path>`, and the tree was clean at the end.

| # | Mutation | Caught by |
| -- | -- | -- |
| M1 | `writes/msg.rs` `Writes::update`: `ran && !runs` → `!runs` (the old condition of the settle) | `writes::tests::{the_writes_tell_when_the_writes_of_a_path_stop_running, the_writes_take_the_choice_of_a_version, a_held_text_that_the_backup_does_not_hold_is_not_saved}` (3; only tests of the exact outs, see F4 above) |
| M2 | `writes.rs` `tell`: `Waiting` told on every settle, changed or not | `the_writes_tell_each_change_of_the_paths_that_wait`, `storage::tests::the_group_tells_the_paths_whose_write_waits` and other storage tests |
| M3 | `conflicts.rs` `update`: `zendo` filled only for `Hold`, not for `Failed` | `conflicts::tests::a_failure_is_told_and_the_backup_waits` |
| M4 | `pane.rs` `label_image`: the tabs left out | `pane::tests::the_input_with_the_chip_of_an_image_labels_it` |
| M5 | `library/update.rs` `Msg::News`: an empty list in place of `writes_wait` | `news::tests::the_library_takes_a_load_with_the_paths_that_wait`, `docs::tests::a_load_keeps_the_text_that_waits_for_its_write`, `navigation::tests::the_newest_load_keeps_a_waiting_text_and_asks_for_the_editors` |
| M6 | (planted by mistake) `pane.rs` `set_commands`: the tabs left out | not caught by `zendo-core`; outside the change (see the observations) |

M2, M3, M5 and M6 ran together, and their 13 failures fall into the areas named above. Logs:
`crit-r1cfix-logs/mut1.log` (M1: 3 failed), `mut2.log` (M2, M3, M5, M6: 13 failed) and `mut3.log` (M4: 1 failed).

## Evidence

- Full check on `5e672712` (`CARGO_INCREMENTAL=0`, target `crit-r1cfix-target`):
  - clippy `-D warnings`: exit 0.
  - nextest: 5691 passed, 0 failed, 14 skipped.
  - `cargo test --doc`: exit 0.
  - `fmt --check`: exit 0.
  - `.githooks/baseline-check.sh --base fd6a6e6b`: all five files pass.
  - Logs: `crit-r1cfix-logs/{clippy,nextest,doc,fmt,baseline}.log` and `full.log`.
- Baselines in each commit, which only go down:
  - `graph_decisions_outside_owner`: 198 → 197 → 196 → 194 → 193 → 192 → 191 → 191
  - `graph_core_cross_edges`: 246 → 245
  - `graph_cross_edges`: 1189 throughout
  - Against `fd6a6e6b`: no number is above it.
- Graph: at each of the 8 commits, the graph test with `ZENDO_UPDATE_GRAPH=1` exits 0 and leaves no diff in
  `tests/app-graph.{md,dot}` or `app-graph-top.dot` (`crit-r1cfix-logs/graph.log`, `graph-<sha>.log`).
- Snapshots: no file in `tests/snapshots` changed.
- Commits: each message passes `.githooks/commit-msg` (`msg-<sha>.txt`). The author and committer are the user.
  There is no `Co-Authored-By` and no AI attribution: "claude" appears only in CLAUDE-38/47, and "agent" only as the
  product's agent.
- The diff adds no `testing` hook, no `cfg(test)` re-export, no exception and no `by_design` line. Visibility only
  narrowed (`Writes::runs`, `BackgroundWork::takes_job`), and no new `pub` read appeared.
