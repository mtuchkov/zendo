# Critic review of 01f987a2 (#312, round 2: fixes of findings 1, 3, 4, 6)

Reviewed: `git show 01f987a2` in `.worktrees/4` (6 files, +45/−11), against the round-1 report
`critic-312-1.md`, with the log of the full check of this tree (`/tmp/s4-check-312b.log`: clippy,
5004 tests passed, 16 skipped, 7 doc tests, format-check with and without `--base 6947133d`,
`EXIT-CORE 0`). HEAD of the worktree is `01f987a2`. I built nothing.

## Verdict: ACCEPT

All four findings are fixed. Behavior is unchanged, no key of `tests/graph-baseline.toml`
changed, and no snapshot changed. The new findings below are low or info, and none blocks the
commit.

## Findings of round 1

| # | Outcome | Evidence |
|---|---------|----------|
| 1 | fixed | `pub use crate::core::terms_io::Terminals;` is gone from `src/core/app/mod.rs`. `src/core/agent.rs:19` imports `crate::core::terms_io::Terminals`, and `src/session/mod.rs:46` names `terms_io::Terminals`. `grep Terminals src` outside `src/core/terms_io` finds only these three lines and the field/constructor in `agent.rs`, and no `app::Terminals` is left in `src`, `tests` or `docs`. |
| 3 | fixed | `mouse_to_program` (`src/core/app/terminal_mouse.rs:15-31`) finds the first `MouseTaken`/`Wheel` with `find`, then acts on it in a `match`, so the closure has no side effects. Parity with the old `any`: `any` ran the closure up to the first mouse out, gave `false` for any other out, acted on that first mouse out and returned `true`. The new code acts on the same first mouse out and returns `false` when there is none, so the result is the same. The comment "`Msg::Mouse` gives no other out" holds for the returned vector: `events::agent_update` already moves the `TermsAsk` of the write into `cmds.terms`, and `terms_io::mouse` gives at most one `Said`. |
| 4 | fixed | `the_view_of_the_group_draws_the_screen_of_a_slot` (`src/core/agent/terms_tests.rs:185-211`) gives the group alone its messages (`OpenShell`, `News::Screens`). It then calls `Agent::draw` and checks the painted row `"$ ls    "` and the cursor `(6, 1)`, which is the cursor of the snapshot (col 4, row 0) moved by the area `(2, 1)`. For slot 0, which has no program, the cursor is `None`. The test passed (log line 110), and its IDs pass traceability. |
| 6 | fixed | `Out::MouseTaken` and `Out::Wheel` (`src/core/agent.rs:175-180`) each have their own doc comment with their own requirement IDs (TERM-43/47, TERM-44). |

## Unchanged behavior, keys, snapshots

- Behavior: the only code path that changed is `mouse_to_program`, and it is equivalent (see 3).
  The other changes are an import path, doc comments, a test and a regenerated report.
- Keys: `tests/graph-baseline.toml` is not in the commit.
  `app_graph::the_numbers_of_the_graph_of_the_app_only_go_down` passed.
- Snapshots: no file of `tests/snapshots/` is in the commit.
- `tests/app-graph.md`: one cohesion row lost the target `Terminals.pressed`. Its numbers
  (0.53, 8, 15) stay the same, and the governance test, which checks the report, passed.
- Commit message: the header is a Conventional Commit of 61 characters, the body is short enough
  for a small change, and it has no `Co-Authored-By` line and names no AI tool. No version bump,
  which is the conflict between AGENTS.md and VERSION.md that existed before (round-1 finding 9).
- Sizes: `agent.rs`, `terminal_mouse.rs` (58 lines) and `app/mod.rs` pass `tests/code_size.rs`,
  and the new test function has fewer than 30 lines.

## New findings

| # | Location | Severity | Rule | Finding | Suggested fix |
|---|----------|----------|------|---------|---------------|
| 1 | `src/core/agent/terms_tests.rs:182-184, 209-210` | low | Tests (a test checks what it names) | The comment says "a slot without a program draws nothing", but the second draw only asserts `cursor == None`. It does not check that slot 0 left the buffer blank. A `draw` that painted a stale screen and gave no cursor would pass. | Also assert that row 1, columns 2..10, is blank after the second draw (the `TestBackend` buffer is cleared for each frame), or change the comment to "gives no cursor". |
| 2 | `src/core/app/terminal_mouse.rs:16-30` | info | Code (readability) | The two mouse variants are listed twice: in the `matches!` of `find`, then in the `match`. The `_ => false` arm also covers `Some(other)`, which cannot happen. Round 1 suggested `find_map`, which would name each variant once. | Optional: `find_map` to a small local enum or to the action, or keep the code as it is. Behavior is right either way. |
| 3 | `src/core/agent/terms_tests.rs:187-189` | info | style | The new test puts its `use ratatui::…` lines inside the function, while the rest of the file imports at the top. | Optional: move them to the imports of the file. |
| 4 | `tests/app-graph.md:964` | info | — | The commit message says the row "no longer names `Terminals.pressed`", but it does not say why a change outside `terms_io` changes a leaving edge of `core::terms_io`. The likely cause is that the re-export changed how the graph resolves the type. The numbers did not change and the check passed. | None. You can mention it in the PR. |

## Answer

Findings 1, 3, 4 and 6 are fixed. Behavior is unchanged, no key moved and no snapshot changed.
There is no new defect above low. **ACCEPT.**
