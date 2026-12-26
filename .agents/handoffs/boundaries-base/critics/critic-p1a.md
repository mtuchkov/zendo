# Critic of P1 part A (commits 0-5, `36bcd19a..0b1aab52`)

Clone `/data0/tmp-s4/s6/crit-p1a` at `0b1aab52`, target `/data0/tmp-s4/s6/crit-p1a-target` (deleted at the end).
Logs: `/data0/tmp-s4/s6/crit-p1a-logs/`.

## Verdict

**Accepted.** Each commit does what plan rev 3 §3 (commits 0-5) says, with the counts it names. The moves are
pure. Decisions D-A1 to D-A5 hold up. No door, no `testing` hook, no `cfg(test)` re-export, no baseline rise.
The list items follow the moves honestly. The docs of commit 0 stay `draft`. Snapshots, `docs/book` and
`Cargo.toml` are unchanged. The full check and baseline-check pass. The findings below are Low or Info. None
blocks the next commits. F1 and F2 are text fixes that can go into commit 0 with a fixup.

## Findings

| id | location | severity | rule | what | fix |
| -- | -------- | -------- | ---- | ---- | --- |
| F1 | `docs/zendo/internals/pillars.md`, acceptance test `the_platform_names_neither_the_core_nor_a_pillar` (commit 0) | Low | AGENTS.md "Documentation" (specification template: Given / When / Then) | The new acceptance test has a Given and a Then but no When. Every other test of the document has all three steps. | Add a step such as "- When the test reads the dependencies of the crate and the edges of its nodes." |
| F2 | `pillars.md`, Terms "The interface of a pillar" and the open point on the models of the root (commit 0) | Low | plan §6 ("No growth: the notes of the retired IDs get shorter"); commit message | Commit 0 also rewrote a term: "the root holds the model … constructor and `update` … are in it" became "PILLAR-4 lists them". It also dropped "reword after the user's review" from an open point. Plan §6 and the commit message name only the retired notes. The meaning stays (PILLAR-4 lists the constructor, `update` and the model type), but the change is not stated anywhere. | Name the term change and the dropped open-point words in the commit message (and in §7 for the user), or restore the words. |
| F3 | `crates/zendo-runtime/src/runtime/perform_keys.rs` `change_of`; test `the_router_names_what_a_command_of_the_lane_changes` (commit 3) | Low | AGENTS.md Tests (TDD, test strength) | The new test checks 4 of the 10 arms. Mutation M2 (drop the arm `Cmd::File(_) => "a file operation"`) survives the whole suite. No test anywhere asserts that name, and none did at the base either, so this is an old gap, not a weakening. | Make the key test a table over every arm of `change_of` (Conflicts, File, SetConfig, Rekey write, Agent Stop/Log, the `None` arms, the fallback). |
| F4 | `crates/zendo-runtime/src/runtime/platform/executor.rs:95` (`note if (keys::WRITES.goes)(&note)`) (commit 5) | Low | AGENTS.md Tests; WRITE-1 / WRITE-29 | No executor test shows that a backup command goes to the writer. Mutation M5 (route by `write` in place of `goes`, so a backup command goes through the lane after `settle(None)`) survives all 5,639 tests. The key test checks `goes(&backup)` only at the key. The same gap existed before (the old `match` arm). D-A3 justifies `goes` with exactly this routing, so the gap now matters more. | Add an executor test (WRITE-29) where a backup command of path A stays behind a write of A while a write of path B goes on. Or assert that the writer receives the backup command. |
| F5 | `project-structure.toml:215`; `docs/milestones/pillars-move.md:66,74,93` | Info | plan §7, commits 14/20 | Both still name the test driver (and the router and the services) in the platform. As planned, the milestone follows in commits 14/20, and the `project-structure.toml` diff waits for the user. | No change needed now. Keep this on the §7 list. |
| F6 | `platform/lane_tests.rs`, `platform/writer_tests.rs` | Info | PILLAR-18 (target) | Platform tests import `crate::runtime::perform::keys` (D-A4). This is acceptable until commit 19, as planned. | No change needed now. Commit 19 has to remove these imports before the crate move in commit 20. |

## Checks per commit

- **0** (`17857289`): docs only. pillars.md rev 7 is `draft`: PILLAR-18 is new (PILLAR-5 retired, not reused,
  and absent from local `main`/`origin/main`), PILLAR-1 and PILLAR-12 are changed, and the open point reads as
  the plan says. ADR 0049 is `draft`: one layer row and one Verification line, about 47 words (≤ 60). doc_limits
  passes (998 words).
- **1** (`e1728afa`): driver, driver_msgs, driver_screen (+ children and tests) move to the runtime root. Only
  `super::` paths change (16 lines of `driver.rs`, every other file is a 100 % rename). The tests now use
  `zendo::runtime::Driver`. 93→67.
- **2** (`59898fe2`): `perform.rs` and its tests move. Only the `clipboard` and `placed` paths change. Both
  `[own_writes]` and `[rename_writes]` items follow the move with unchanged reasons; `write_own`/`log_line` stay
  in the file. `one_arm.rs` follows. 67→53.
- **3** (`5cda4533`): the body of `change_of` moves byte-identical into `perform_keys.rs`. `Lane::start(work,
  change)` keeps the key in `Shared`. No pillar type is left in `lane.rs`. 53→50.
- **4** (`b665c85a`): `services.rs` moves at 99 % similarity (2 path lines); its tests are identical. The module
  is now private (D-A5); it compiles. 50→36.
- **5** (`0b1aab52`): `path_of`/`write_path`/`failure`/`replace` move byte-identical into `perform_keys.rs` as
  `queue_of`/`write_of`/`failure`/`replace`. `writer::Keys` holds fn pointers. The `gated` rewrite behaves the
  same: a Write is never an Agent, so the order of `expect` and `hold` cannot matter. The lane closure tests
  `goes`, the same predicate as the old match. 36→34.
- Counts: I recomputed platform → core::app/ui / runtime root / libraries from each commit's
  `tests/app-graph.dot` with `p1a-tools/counts.py`. They give 96/0/69, 77/0/60, 71/4/55, 68/5/55, 64/6/50 and
  64/8/50, equal to every commit message. Each baseline number at each commit matches the base except
  `graph_platform_to_pillar` 93→67→53→50→36→34 (and the two moved list items).
- D-A1 holds: the 34 remaining pairs at HEAD include none from `lane` or `abort`, so the cancel tickets hold no
  pillar pair. D-A2, D-A3 and D-A5 hold. D-A4 is acceptable (F6).
- Stale paths: no file outside test fixtures names `platform/{perform,driver,services}` or
  `platform::{perform,Driver,services}`, except the planned F5 and a historical issue reference in a comment of
  `bindings_tests.rs:305`.
- Commit messages: `.githooks/commit-msg` gives rc 0 for all 6. Headers are 57-71 characters. No attribution.
  The author is the user.

## Mutations (each reverted with `git checkout HEAD -- <literal path>`; clean tree after each)

| id | commit | mutation | result |
| -- | ------ | -------- | ------ |
| M1 | 3 | `lane.rs` `next()`: the close keeps every command (`retain(|_| true)`) | **killed**: `executor::tests::the_exit_does_not_start_a_read_whose_answer_nobody_takes`, `terminal::scenario::an_idle_loop_does_not_wake`. A control run of both on the clean tree passes. |
| M2 | 3 | `perform_keys.rs` `change_of`: drop the arm `Cmd::File(_)` | **survived** the zendo-runtime suite; no test anywhere asserts the name (F3, old gap) |
| M3 | 5 | `perform_keys.rs` `replace`: `new: fresh \|\| new` → `new` | **killed**: `writer::tests::a_new_note_stays_new_when_its_write_is_replaced` |
| M4 | 5 | `executor.rs` `gated`: no `writer.expect(path)` for `write_of` | **killed**: 5 executor tests (COMMAND-7 questions behind writes) |
| M5 | 5 | `executor.rs` lane closure: route by `WRITES.write` in place of `WRITES.goes` | **survived** the whole workspace, 5,639 tests (F4, old gap) |

## Evidence

- Full check on `0b1aab52` (`CARGO_INCREMENTAL=0`, own target): clippy `--all-targets -D warnings` OK; nextest:
  5,639 passed, 14 skipped, 0 failed; `cargo test --doc` OK; `cargo +1.100.1 fmt --all -- --check` OK;
  `.githooks/baseline-check.sh --base 36bcd19a` OK ("follows the move" for both perform.rs list items, no number
  above the base). Logs: `crit-p1a-logs/{clippy,nextest,doc,fmt,baseline}.log`.
- Mutation logs: `crit-p1a-logs/m1..m5.log`, `m5-all.log`. No SIGSEGV, no rustc crash, no unexplained failure.
