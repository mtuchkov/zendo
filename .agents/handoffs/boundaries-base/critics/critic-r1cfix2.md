# Critic of the round 3 fixes of R1 part C (critic round 3 of part C)

Change `5e672712..eed39dc3` (4 commits) of branch `r1`. I checked it in the clone `/data0/tmp-s4/s6/crit-r1cfix2` at
`eed39dc3`. Inputs: `/data0/tmp-s4/s6/critic-r1cfix.md` (N1-N4) and `/data0/tmp-s4/s6/r1cfix2-report.txt`.

## Verdict

**Changes requested: 2 low.** (Critic round 3: a low finding still gets a fix round.)

The mechanics are clean. The full check is green on `eed39dc3`, and no baseline number is above `fd6a6e6b`. The
graph is fresh at each of the 4 commits, and the snapshots are byte-equal. Every message passes, the author is the
user, and there is no attribution. N1, N3 and N4 are fixed as asked.

N2 is fixed for the storage group, and for the library inside its own out vector. It does not hold for every nested
case at the level of the navigation group (L1). No reachable case breaks it today. The new docs test pins the end
state, and it fails when the settle is removed. It cannot tell the new order from the old one, because no reachable
cascade separates them, and the report says so. The move of the save-base test left the rule "the first known name"
of WRITE-13 unpinned (L2).

## Findings

| Id | Location | Severity | Rule | What | Fix |
| -- | -- | -- | -- | -- | -- |
| L1 | `navigation/library_feed.rs` `Navigation::seen` / `library_told`. The claims are in the doc comments of `storage::Msg::LoadWaits`, `library_io::Out::LoadWaits`, `navigation::Out::LoadWaits` and `Library::update`. | low | rule (a): the kept copy ends equal to its owner (critic-r1cfix N2) | "LoadWaits first" holds for each vector of `Library::update`, but the navigation group composes vectors. For a look that changed the notes without `came`, the group returns `[Backups, Seen, Touched, LoadWaits(Some t), Load t]`. The `LoadWaits` of the nested `ReloadSoon` comes after `Backups` and `Touched` of the outer update. The library already holds `t` while `Docs` routes `Backups` (→ `storage` conflicts) and `Touched` (→ editing large → `backup_waits`). If either route ever reloads, the storage group gets `Some(t2)` and then the stale `Some(t)` last. So the doc comment "the last one that the group gets is the load that waits" is false as stated. No route reloads today: conflicts `Seen` only asks looks, and `went`/`Reload` come from a later `News::Found`. Also, a nested change is only a new load (`Some`), because load answers come at the top of a cascade, and the loads keep only `waits: bool`. So no reachable state is wrong. | Make the guarantee hold at the level of the group. In `Navigation::update` (or in `library_told`), put each `Out::LoadWaits` first in the vector that the group returns, with a stable partition. Nothing is routed while the vector is built, so any change that routing starts then comes later. Pin it with a navigation unit test: a look with backups and changed notes, where `LoadWaits` is the first out. Another form: state the real condition in the four doc comments (per library update; a nested change is only a new load, and the loads keep a bool). |
| L2 | `navigation_tests.rs` `a_save_goes_on_the_text_that_the_library_has` (moved in 7857c329). Rule: `saves.rs` `save_names` ("the base of the save is the first text that the library has"). | low | WRITE-13 (and NOTE-35: a new note at the old name of a held move is another note) | The test gives `[gone, a]`, with only one known name. Mutation MA (`names.iter().rev().find_map`, last known in place of first known) passes the whole suite: 5692 passed. The gap predates this round, but this commit rewrote the line and the test. The case is reachable. A note moves from x to y while the move is held, and a new note takes x. The library then knows both y and x, and the save of y must take the text of y. | Add a case with two known names that have different texts: `[a, b]` both loaded, the base is the text of a. Better, use the names that `save_names` gives for a held move whose old name a new note took. |

Observations (no change needed):

- N1: the open item is recorded in the commit message of 7857c329 and in a comment at the read (`navigation.rs:94`,
  "rule 2 (ADR 0048)", which exists). It is not in `review-of-the-user.md`. The chain is squashed later, so the code
  comment is the record that survives. The integrator should keep the reason (the pair `library_io::Out →
  text::shared::Shared`, `graph_cross_edges` 1189 → 1190) in the squashed message or in the handoff.
- N1 raises `graph_decisions_outside_owner` 191 → 192 against its parent. The implementer brief allows it (no rebase
  of r1; the chain is squashed). Against `fd6a6e6b` it is 217 → 192.
- An old wart of the same cascade, not caused here and not run: if a reload ever happened while `Backups` is routed,
  the `Load` command of the replacing load would reach the runtime before the load that it replaces. For the handoff
  only.

## Each fix

- **N1: fixed.** `Library::save_base`, `library::Msg::SaveBase`, `library_io::Out::SaveBase` and
  `Navigation::save_base` are gone; `library_said` and `library_feed` no longer name them. `Navigation::update` reads
  `Library::shared_body_of` under the names, and `shared_body_of` finds the note by path just as the old `save_base`
  did. `tests/app-graph.md` lists
  `core::docs::navigation::Navigation::update → core/library (Library.shared_body_of)`, and the key reads 192, which
  is true. `graph_cross_edges` stays 1189. No `Note` disguise.
- **N2: fixed for the storage group, and per library update; see L1.**
  - `Storage::update` no longer settles itself.
  - `Docs::storage_update` routes the outs, then sends `storage::Msg::Settle` and routes its outs. Every call of
    `self.storage.update` goes through `storage_routed`, and every caller goes through `storage_update`.
  - The callers that drop the returned outs (`Saw`, `moves.rs`) drop them only after routing. So `Waiting` still
    reaches the library.
  - A nested update settles first, and the outer settle tells nothing new. This is correct.
  - The library inserts `LoadWaits` at index 0. Mutation MB shows that the copy is pinned at the level of the change.
  - The docs test is a real pin of the end state: M1 of the implementer, with no settle, fails it. It does not
    discriminate the order (M2 of the implementer).
- **N3: fixed.** `texts_in_no_file` calls `writes.in_no_file(path, conflicts.text_of_zendo(path))`, now
  `pub(in …storage)`. That is one body for S74-20. Mutation MC on that body is caught.
- **N4: fixed.** `news::message` takes `&[PathBuf]`, and only `loaded` collects `waiting ∪ busy`. No clone happens for
  the other news.

## Mutations

Planted on `eed39dc3` and reverted with `git checkout HEAD -- <literal path>`. The tree was clean at the end.

| # | Mutation | Run | Caught by |
| -- | -- | -- | -- |
| MA | `navigation.rs` SaveBase: `names.iter().rev().find_map(…)` (the last known name) | full `cargo nextest run` | **not caught**: 5692 passed (L2) |
| MB | `library/update.rs`: tell `LoadWaits` only when `is_some()` changes (no `Some → Some`) | `-p zendo-core` | 6: `library::tests::{a_load_names_the_open_note, a_load_that_waits_takes_the_next_one, the_newest_load_tells_the_files_that_it_saw}`, `navigation::tests::a_load_names_the_load_that_it_replaces`, `app::files_apply::tests::{a_load_asked_after_a_write_is_not_read_again, the_ticket_of_a_load_is_kept_for_each_write}` |
| MC | `writes.rs` `in_no_file`: `zendo != Some(latest)` → `zendo.is_none()` | `-p zendo-core` | `writes::tests::a_held_text_that_the_backup_does_not_hold_is_not_saved` |

MB and MC ran together: 7 failed (`crit-r1cfix2-logs/mut.log`). MA ran alone (`mutA.log`).

## Evidence

- Full check on `eed39dc3` (`CARGO_INCREMENTAL=0`, target `crit-r1cfix2-target`), logs in
  `/data0/tmp-s4/s6/crit-r1cfix2-logs/` (`full.log`, `clippy`, `nextest`, `doc`, `fmt`, `baseline`):
  - clippy `-D warnings`: exit 0.
  - nextest: 5692 passed, 0 failed, 14 skipped.
  - `cargo test --doc`: exit 0.
  - `fmt --check`: exit 0.
  - `.githooks/baseline-check.sh --base fd6a6e6b`: all five files pass.
- Baselines against `fd6a6e6b`:
  - `graph_decisions_outside_owner` 217 → 192
  - `graph_core_cross_edges` 250 → 245
  - `parent_doors` 24 → 1
  - `tea_components_without_shape` 22 → 9
  - No number rose.
  - In the chain: 191 → 192 at 7857c329 (allowed by the brief), then 192.
- Graph: at each of the 4 commits, `ZENDO_UPDATE_GRAPH=1 cargo nextest run -p zendo-checks app_graph` exits 0 and
  leaves no diff (`graph.log`, `graph-<sha>.log`).
- Snapshots: no file in `tests/snapshots` differs from `fd6a6e6b`.
- Commits: each message passes `.githooks/commit-msg` (`msg-<sha>.txt`). The author and committer are the user, with
  no `Co-Authored-By` and no AI attribution.
- No new `testing` hook, `cfg(test)` re-export, exception or `by_design` line. The only visibility change narrows
  `Writes::in_no_file` from private to `pub(in …storage)`.
