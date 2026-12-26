# Critic of P1 part B (commits 6-10 and the fixes F1-F4, `0b1aab52..16b8f320`)

Clone `/data0/tmp-s4/s6/crit-p1b` at `16b8f320`, target `/data0/tmp-s4/s6/crit-p1b-target` (deleted at the end).
Logs: `/data0/tmp-s4/s6/crit-p1b-logs/`. Tools: `/data0/tmp-s4/s6/crit-p1b-tools/` (`plant.py`, `mut.sh`).

## Verdict

**Accepted.** Commits 6-10 each do what plan rev 3 §3 says, and the counts match. The rewritten commits 0-5
differ from the old ones only by the F1/F2 text. F1-F4 are fixed as the part A critic asked: re-planted M2
and M5 are now both caught. Decisions D-B1 to D-B5 hold up. There is no door, no `testing` hook, no
`cfg(test)` re-export (only `mod tests` declarations are new), no baseline rise, no exception and no
`by_design` date. Snapshots, `docs/book` and every `Cargo.toml` are unchanged. The full check and
baseline-check pass on the tip. Six of the seven mutations are killed. The one that survives (P1) is an old
gap, Low. P2 is Info. Neither blocks commit 11.

## Findings

| id | location | severity | rule | what | fix |
| -- | -------- | -------- | ---- | ---- | --- |
| P1 | `crates/zendo-runtime/src/runtime/starter_tests.rs`, `a_source_of_a_pillar_starts_and_stops_with_its_subscription` (commit 9) | Low | AGENTS.md Tests (test strength); SUB-2, SUB-4 | The starter test checks that the board and process sources start and stop. For the syntaxes source it only checks that the source does not start without its subscription. Mutation MF (drop the `follow` of the syntaxes source in `Starter::sync`) survives all 5,649 tests. This is an old gap: at `36bcd19a` no runtime test started the syntaxes source through `Sources::sync` either. | Add `Sub::Syntaxes(<own test folder>)` to the second `sync` of the test. Assert `starter.syntaxes.is_some()`, and after `sync(&[])` assert that it is `None` and that its `Watched` is cleared. |
| P2 | `crates/zendo-runtime/src/runtime/perform_keys.rs` `effect` (commit 10) | Info | none (behavior kept) | The old loop caught every `SafeCmd::Look(_)` and `SafeCmd::Sound(_)` and dropped the ones with no bytes. The router now catches only `Fonts(Escape)` and `Attention(Ring)`, and sends any other variant to the executor. Today each of the four enums has exactly one variant, so the behavior is the same, as the commit message says. A future variant would now reach the executor instead of being dropped silently, and neither version gets a compiler check. | No change needed. Commit 15 or 16 can make the match exhaustive if it wants the compiler to flag a new variant. |

## Checks per commit

- **Rewritten 0-5**: `git diff` of each old/new pair (`17857289/ed1e9235` … `0b1aab52/9f9190e6`) shows only
  `docs/zendo/internals/pillars.md`, 3 lines. `git range-diff` gives `=` for commits 1-5. For commit 0 it
  shows only the new Given/When/Then and the new message paragraph that names the term change and the
  dropped open-point words, which closes F1 and F2. The pre-rebase trees of 6-10 (`a8eb72aa`, `9fee4b8f`,
  `ee6b8abc`, `c189028d`, `87031cb9`) also differ from the new ones only in pillars.md, so the per-commit
  checks of the implementer still apply.
- **6** (`0dd64747`): the exit uses `keys::write_of` in place of `Cmd::Docs(docs::Cmd::Writes(_))`. This is
  equivalent: `writes_io::Cmd` has the one variant `Write`. The status message goes through the new root
  constructor `Msg::say`, which has its own test. The router also gives the exit its wait on the writer
  service, so the exit names no pillar command. 34→32.
- **7** (`3aacd9e1`): the platform trait `Gate`/`Let`. `AgentGate` (already in `runtime/agent`) implements
  it over its own writer and wake. `Let::Tell(Msg::agent(..))` gives the same message as the old
  `tell(NotSent|Event)`: the sink routes both to `Msg::agent`. `keys::to_gate` equals the old
  `Cmd::Agent(ask) if ask.to_agent().is_some()`. The commit adds 3 gate tests. 32→28.
- **8** (`56002740`): `sink.rs` and its tests move whole to the root, with the sealed `Owned`, the `owned!`
  routes and both compile_fail doc tests (now `runtime::sink`). The platform `Outlet<T>` is implemented
  for `Sink<M>`. The base facts `WatchStop` and `WatchFailed` live in zendo-base. The core
  `watch_limit::Msg::Heard(WatchStop)` and `status::Msg::Watch(WatchFailed)` keep their texts. 28→22.
- **9** (`e3cb6dc7`): the root `starter::sources` builds the outlets and gives `disk_look::look`, so there
  is no default look. `Start::sync` keeps procs, board and syntaxes in the old order (ptys, disk, the
  pillars, tree). `sources_polled` moves to `runtime/agent` with its board test. `keys::to_sources` →
  `Asked` removes the last `docs::Cmd` match from the executor. The `status::Msg` route leaves the sink.
  22→14.
- **10** (`cd9458c5`): `keys::effect` → `Effect {Bytes, Ring, Copy, Read, Run}`. `run` takes `played` from
  its callers. The pointer read is a router closure, and the guard of `shown()` is held as before. See
  P2. 14→8.
- **F** (`16b8f320`): the `change_of` table covers all 16 arms: the 5 answer-only commands, State, Logs,
  document write, NoteFollowed, Conflicts, File, SetConfig, Rekey write, agent Stop, agent Log, and the
  fallback. The backup test asserts the queue (`writer.waiting == 1`, a `#[cfg(test)]` reader that was
  already at the base) under the `WITHIN` deadline, with no sleep, and asserts the order through the
  shared list.
- **Counts**: `p1a-tools/counts.py` on each commit's `tests/app-graph.dot` gives 64/8/50, 67/8/50, 65/18/50,
  64/15/46 and 64/16/45 (the tip is the same as 10). These equal every commit message.
  `graph_platform_to_pillar` reads 34→32→28→22→14→8, and the key in `tests/graph-baseline.toml` is lowered
  in the same commit. The 8 pairs left are `terminal::start` (5), `syntax_load::Loader → syntax_watch`,
  `terminal::fn` and `frame::Shown → pointer::Mouse`. These belong to commits 12-14, as the report says.
- **Baselines vs `36bcd19a`**: only `graph_platform_to_pillar` 93→8 and the two `perform.rs` list items
  (moves of part A). There is no `by_design`, no `Exception approved:` and no door.
- **Stale paths**: `git grep` finds no `platform::sink`, `platform/sources_polled`, `sources::scan`,
  `TreeWatchFailed` or `status::Msg::WatchFailed`.
- **Messages**: `.githooks/commit-msg` gives rc 0 for 6-10 and F. The author is the user. There is no
  attribution line.

## Mutations (each planted with `plant.py`, reverted with `git checkout HEAD -- <literal path>`; clean tree after each)

| id | commit | mutation | result |
| -- | ------ | -------- | ------ |
| M2 | F (3) | `perform_keys.rs`: drop `Cmd::File(_) => "a file operation"` | **killed**: `the_router_names_what_a_command_of_the_lane_changes` (left `Some("a command")`) |
| M5 | F (5) | `executor.rs`: route by `(keys::WRITES.write)(&note).is_some()` in place of `goes` | **killed**: `a_command_of_a_backup_waits_only_for_the_writes_of_its_file` ("not within 30s: the command of the backup waits in the queue of its file") |
| MA | 6 | `exit.rs` `late_writes`: `keys::write_of(cmd).is_some()` → `false` | **killed**: 6 exit tests (`a_way_out_writes_a_save_that_a_move_done_in_its_drain_releases`, …) |
| MB | 7 | `perform_keys.rs` `to_gate` → `false && …` | **killed**: 6 tests (`agent_gate::tests::the_gate_takes_only_the_commands_for_the_agent`, 5 executor COMMAND-7 tests) |
| MC | 8/9 | `sources.rs` `watch_disk`: `WatchFailed::Disk` → `WatchFailed::Tree` | **killed**: `sources::tests::a_refused_watch_is_told`, `a_watch_that_does_not_start_is_told` |
| MD | 9 | `starter.rs`: drop the `follow` of the board | **killed**: `starter::tests::a_source_of_a_pillar_starts_and_stops_with_its_subscription` |
| ME | 10 | `perform_keys.rs` `effect`: a copy → `Effect::Run` with no OSC 52 bytes | **killed**: `the_router_names_the_effects_of_the_loop`, `terminal::effects::tests::the_loop_writes_the_copy_and_the_bell_to_the_terminal_itself` |
| MF | 9 | `starter.rs`: drop the `follow` of the syntaxes | **survived** zendo-runtime (1,261 tests) and the whole workspace (5,649 tests): P1, an old gap |

## Evidence

- Full check on `16b8f320` (`CARGO_INCREMENTAL=0`, own target): clippy `--all-targets -D warnings` OK.
  nextest: 5,649 passed, 14 skipped, 0 failed. `cargo test --doc` OK. `cargo +1.100.1 fmt --all -- --check`
  OK. `.githooks/baseline-check.sh --base 36bcd19a` OK: no number above the base, and both `perform.rs`
  items "follow the move". Logs: `crit-p1b-logs/full-{clippy,nextest,doc,fmt,base}.log`.
- Mutation logs: `crit-p1b-logs/{m2,m5,ma,mb,mc,md,me,mf,mf-all}.log`. The first M2 run used a filter that
  matched no test (rc 4, 0 run). I ran it again with the test name. No test failed in the full check, and
  there was no SIGSEGV and no rustc crash.
