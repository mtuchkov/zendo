# Critic of the round 3 fixes of R1 part F (critic round 3 of part F)

Change `0804dd12..2c380219` (2 commits) of branch `r1comb`, checked in the clone `/data0/tmp-s4/s6/crit-r1f3` at
`2c380219`. Inputs: `critic-r1f2.md` (N1 to N4), section "Round 3" of `r1f-report.txt`, `r1f-user-items.txt`.

## Verdict

**Changes requested: 1 medium.**

The mechanics are clean:

- The full check on `2c380219` is green.
- `.githooks/baseline-check.sh --base fd6a6e6b` passes, and no number is above `fd6a6e6b`.
- The graph is fresh in both commits.
- No snapshot changed, and no flow test changed.
- Both messages pass `.githooks/commit-msg`. The author and the committer are the user, and there is no attribution.

Fix by fix:

- N2, N3 and N4 are fixed.
- N1 is fixed for G1 to G4. Three other forms still compile, pass clippy `-D warnings` and pass both tests of the
  guard (R3-1 below).

## Findings

| Id | Location | Severity | Rule | What | Fix |
| -- | -- | -- | -- | -- | -- |
| R3-1 | `crates/zendo-checks/tests/governance/shown_updates.rs` `FORMS` | medium | rule change 3 of common.md (a check that misses a planted violation is at least medium); D-R1-2; part F N1 | The guard reads a list of forms, and each form names its own spelling. Three spellings update the docs pillar past `app::shown` and pass the guard. Each one compiles, passes clippy `-D warnings` and leaves both tests green. **G5** is `let App { ref mut docs, .. } = *app; let _ = docs.update(logs, app.now);`. With no white space the text is `refmutdocs`, so `\bdocs\b` finds no word boundary. **G6** is `use crate::core::app::App as Root; let Root { docs, now, .. } = &mut *app; let _ = docs.update(logs, *now);`. A pattern under another name of `App` is not found (a `Self { docs, .. }` in an `impl App` is the same gap). **G8** is `let d = &mut (app.docs); let _ = d.update(logs, app.now);`. `rustc` and clippy accept the parentheses, and the `&mut` form needs an identifier right after `&mut`. The three forms of the brief are caught: a helper fn that takes `&mut Docs`, a closure, and `std::mem::take`/`replace`. All three need `&mut app.docs` at the call. `&mut (*app).docs` (G7) passes the guard, but clippy rejects it (`explicit_auto_deref`). | The fix of round 2 asked for the compiler, and the text check keeps losing to new spellings. Prefer the compiler: put the four pillars in a struct of `shown.rs` whose fields are private to `shown.rs`, and give `core/app` `&` reads only. Keep the text check only if that cost is really too high. Then find each binding of a pillar, not a spelling of one. Reject any `.docs`, `.agent`, `.sound` or `.look` after `&mut`, with or without parentheses. Reject a word that ends in `docs`, `agent`, `sound` or `look` inside a struct pattern (`ref mut`), under any type name (`Self`, an alias). Also reject `as` on `App` in `core/app`. Add G5, G6 and G8 to the fixture test. |

## Check of each fix

| Fix | State | Evidence |
| -- | -- | -- |
| N1 | Fixed in part. G1 to G4 are in the fixture and fail the guard. The fixture also holds a read and a comment, which pass. G5, G6 and G8 pass (R3-1). | `mut-G5.log`, `mut-G6.log`, `mut-G8.log` (each: clippy exit 0, guard 2/2 passed); `mut-G7.log` (clippy error) |
| N2 | Fixed. `a_fork_never_takes_the_slot_that_waits_for_the_end_of_a_turn` fills the fork slots, holds the first, and expects the next one. MB (`held = None`) now fails it and nothing else. | `mut-MB.log` |
| N3 | Fixed. The close with the notes off goes through `Wish::CloseFloat`. `float_failed` implies an open float, so the act closes it and tells `FloatClosed`. `made.filter(\|_\| !off)` blocks the title and the recent file, and `place_when_open` still runs, as before. The change keeps the save gate `if !off`. `editor_float_rect` is `pub(in crate::core::docs)`. The doc of `editor_close_float` names why it stays public. One gap is older than this change: making the save gate always true (MC) fails no test. A save of a float with the notes off has no text and makes no file, so the gate is likely redundant. This is not a finding. | `mut-MC.log` (3088 passed) |
| N4 | Fixed. Each one is a real move. `StepToChat`: the group reads `step_chip`, builds the chip label (`CHAT_MARK` and `text_label`), routes `input_chip` and tells `Told::StepAdded`. The root only flashes the `Label`. `WorktreeRecap`: the group holds the `takes_worktree_recap` gate. It tells `Told::RecapBusy`, and on that the root calls `recap_again`. The prompt and `recap_job` are routed inside the group. The order of the link command is the same as with the old `to_agent` and then `agent_msg`. `Out::Told` is ignored in `agent_said`, as for `CliBlocks`. The red logs of the implementer exist (`r3-step-red.log`, `r3-wt-red.log`). `toggle_chat` and `ask_agent` are listed as deviations from plan §2 in `r1f-user-items.txt`, each with a reason. | MS: 1 flow (`interactivity::a_step_with_a_long_output_gives_its_last_200_lines_to_the_question`); MW1: `worktree::tests::an_old_or_busy_recap_diff_starts_no_recap`; MW2 and MW3: `worktree::the_worktree_recap_refreshes_every_10_minutes_when_it_changed` |

## Mutations

Each mutation ran alone and was reverted with `git checkout HEAD -- <literal path>`. The tree was clean after each.

- Guard mutations: each one replaced `shown::docs(app, logs);` in `new_loaded.rs` and dropped the import that became
  unused. Each then ran `cargo clippy -p zendo-core -- -D warnings` and `nextest -p zendo-checks shown_updates`.
- Behaviour mutations: each one ran `nextest -p zendo-core -p zendo` (3088 tests).
- Logs and diffs: `crit-r1f3-logs/mut-*.log` and `mut-*.diff`. Summary: `crit-r1f3-logs/muts-summary.txt`.

| Id | Mutation | Result |
| -- | -- | -- |
| G5 | `let App { ref mut docs, .. } = *app; let _ = docs.update(logs, app.now);` | **not caught** (clippy 0, guard passes) |
| G6 | `use crate::core::app::App as Root; let Root { docs, now, .. } = &mut *app; let _ = docs.update(logs, *now);` | **not caught** (clippy 0, guard passes) |
| G7 | `let d = &mut (*app).docs; let _ = d.update(logs, app.now);` | guard passes; clippy rejects it (`explicit_auto_deref`) |
| G8 | `let d = &mut (app.docs); let _ = d.update(logs, app.now);` | **not caught** (clippy 0, guard passes) |
| — | the forms of the brief: a helper fn that takes `&mut Docs`, a closure, `std::mem::take`/`replace` | caught: each one needs `&mut app.docs` at the call (checked against the regexes) |
| MB | `Wish::ForkSlot` with `held = None` | caught: 1 unit test |
| MS | `StepToChat` does not tell `Told::StepAdded` | caught: 1 flow |
| MW1 | root `worktree_diff`: `if false && busy` | caught: 1 unit test |
| MW2 | `WorktreeRecap` does not route `recap_job` | caught: 1 flow |
| MW3 | `WorktreeRecap` does not send the prompt | caught: 1 flow |
| MC | `close_float`: `if true \|\| !off` (save with the notes off) | not caught; older than this change, likely equivalent (see N3) |

## Evidence

- **Full check** on `2c380219` (`CARGO_INCREMENTAL=0`, target `crit-r1f3-target`):
  - clippy `--all-targets -D warnings`: exit 0.
  - nextest: 5761 run, 5761 passed, 14 skipped.
  - `cargo test --doc`: exit 0.
  - `fmt --check` (1.100.1): exit 0.
  - `baseline-check --base fd6a6e6b`: all five files pass.
  - Log: `crit-r1f3-logs/full.log`.
- **Baselines** against `fd6a6e6b`:
  - `parent_doors`: 24 → 1.
  - `graph_core_cross_edges`: 250 → 243.
  - `graph_decisions_outside_owner`: 217 → 126 (128 → 126 in this change).
  - `tea_components_without_shape`: 22 → 8.
  - No other number moved.
- **Graph**: at `d0d6239c` and `2c380219`, `ZENDO_UPDATE_GRAPH=1` with
  `the_numbers_of_the_graph_of_the_app_only_go_down` exits 0 and leaves no diff (`crit-r1f3-logs/graph.log`).
- **Commits**:
  - Both messages pass `.githooks/commit-msg` (`crit-r1f3-logs/msg-<sha>.txt`).
  - The author and the committer are the user.
  - There is no `Co-Authored-By` line and no AI attribution.
- **Guards**:
  - No snapshot changed.
  - No new `testing` hook, `cfg(test)` re-export, exception or `by_design` line.
  - `tests/` changes only in the graph files and in `graph-baseline.toml` (128 → 126).
