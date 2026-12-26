# Critic of the round 4 fixes of R1 part C (critic round 4 of part C)

Change `eed39dc3..9ed5cae3` (2 commits) of branch `r1`, checked in the clone `/data0/tmp-s4/s6/crit-r1cfix3` at
`9ed5cae3`. Inputs: `/data0/tmp-s4/s6/critic-r1cfix2.md` (L1, L2) and section "Round 4" of
`/data0/tmp-s4/s6/r1cfix2-report.txt`.

## Verdict

**Approved.** One low finding, which goes to the handoff. Nothing needs a fix round.

L1 and L2 are fixed as asked. The full check is green on `9ed5cae3`, and no baseline number is above `fd6a6e6b`. The
graph is fresh at both commits, and the snapshots are byte-equal. Both messages pass `.githooks/commit-msg`, the
author and committer are the user, and there is no attribution.

## Findings

| Id | Location | Severity | Rule | What | Fix | Goes to |
| -- | -- | -- | -- | -- | -- | -- |
| O1 | `navigation.rs` `Navigation::update` and the doc comment of `navigation::Out::LoadWaits` ("in their order") | low | WRITE-31 (the last change that the storage group gets is the load that waits) | Mutation M2 reverses the order of the `LoadWaits` outs (`waits.into_iter().rev()`), and it passes `-p zendo-core`. No test has two changes of the load in one update of the group. No reachable cascade makes two today. A look with `came` reloads first, so the nested `ReloadSoon` finds a load that waits and only sets `again`. The order would matter only for an outer `None` followed by a nested `Some`, and no route builds that. | Where such a cascade ever becomes possible, add a navigation test with two changes in one update whose last one is the load that waits. | handoff |

## Each fix

- **L1: fixed.**
  - `Navigation::update` is now a stable partition over the private `Navigation::apply`. Each `Out::LoadWaits`
    comes first, in its order.
  - `Msg::Plain` recurses through `update`, so it is partitioned too.
  - The docs group routes the outs of `navigation.update` only after it has the whole vector. This holds for both
    callers, `navigation_update` and `library_news`, so a change that the routing starts comes later.
  - In `library_news`, the `Blocks` pairing still works: a `LoadWaits` before `Blocks` gives the blocks back.
  - The new test `the_load_that_waits_comes_first_of_the_outs_of_the_group` was red before the fix. M3 (no
    partition) fails exactly that test.
  - The four doc comments state only what holds. I checked the claim that the dropped library updates change no
    load (`HasText`, `Moved`, `GiveNotes`): `has_text`/`keep_note`, `moved` and `notes_due` only edit
    `Latest::value` and `notes_rev`, never `Latest::waiting`. Every other call of the library goes through
    `library_update`/`library_told` or `said`, and these keep `LoadWaits`.
  - The reorder is safe for the storage group. `Storage` keeps only a bool (`Loads::load_changed`), and
    `Msg::Load` does not read it, so a nested `LoadWaits` that now comes before an outer `Load` changes nothing.
- **L2: fixed.**
  - The docs test `a_save_under_a_held_move_takes_the_text_of_the_new_name` gives the library two known names
    with different texts: b.md "moved" and a.md "other".
  - It asserts that the base of the write is the hash of "moved\n".
  - Re-planted mutation MA (`names.iter().rev().find_map`) fails it. It is the only failure in `-p zendo-core`.

## Mutations

Planted on `9ed5cae3` and reverted with `git checkout HEAD -- <literal path>`. The tree was clean at the end.

| # | Mutation | Run | Caught by |
| -- | -- | -- | -- |
| MA (re-plant) | `navigation.rs` SaveBase: `names.iter().rev().find_map` | `-p zendo-core`, with M2 (`mutA2.log`) | `docs::tests::a_save_under_a_held_move_takes_the_text_of_the_new_name` (1 failed of 1651) |
| M2 | `Navigation::update`: `waits.into_iter().rev().chain(rest)` | same run | **not caught** (O1, unreachable today) |
| M1 | `Navigation::update`: `rest.into_iter().chain(waits)` (`LoadWaits` last) | `-p zendo-core` (`mut1.log`) | 4: `navigation::tests::{the_load_that_waits_comes_first_of_the_outs_of_the_group, a_load_names_the_load_that_it_replaces, a_reload_of_the_storage_group_goes_up_as_the_load, the_newest_load_keeps_a_waiting_text_and_asks_for_the_editors}` |
| M3 | `Navigation::update` = `self.apply(msg, at)` (no partition: the old behaviour) | `-p zendo-core` (`mut3.log`) | `navigation::tests::the_load_that_waits_comes_first_of_the_outs_of_the_group` (red before confirmed) |

## Evidence

Logs are in `/data0/tmp-s4/s6/crit-r1cfix3-logs/`.

- Full check on `9ed5cae3` (`CARGO_INCREMENTAL=0`, target `crit-r1cfix3-target`; `full.log`, `clippy.log`,
  `nextest.log`, `doc.log`, `fmt.log`, `baseline.log`):
  - clippy `-D warnings`: exit 0.
  - nextest: 5694 passed, 0 failed, 14 skipped.
  - `cargo test --doc`: exit 0.
  - `cargo +1.100.1 fmt --all -- --check`: exit 0.
  - The tree was clean after the run.
- `.githooks/baseline-check.sh --base fd6a6e6b`: all five baseline files pass, and no named exception is new.
- Graph: `ZENDO_UPDATE_GRAPH=1 cargo nextest run -p zendo-checks app_graph` exits 0 at `70481ddf` and at `9ed5cae3`,
  and leaves no diff (`graph-<sha>.log`). The only graph change renames the read of `Library.shared_body_of` from
  `Navigation::update` to `Navigation::apply`, which is true. No count changed.
- Snapshots: no file in `tests/snapshots` differs from `fd6a6e6b`.
- Commits: both messages pass `.githooks/commit-msg` (`msg-<sha>.txt`). The author and committer are the user,
  with no `Co-Authored-By` line and no AI attribution in the messages or the diff.
- No new `testing` hook, `cfg(test)` re-export, exception, `by_design` date or public field. The visibility of
  `update` is unchanged (`pub(in crate::core::docs)`), and `apply` is private.
