# Critic review of 440e8e02 (#312, item 2: `Agent::cli()` gone)

Reviewed: `git show 440e8e02` in `.worktrees/4` (70 files, +1109/−609), with the log of the full
check of this tree (`/tmp/s4-check-312a.log`: clippy, 5003 tests passed, doc tests, format-check
with and without `--base 6947133d`). I did not build anything.

## Verdict: ACCEPT

The change is a real change of the design, not a trick on the graph. The root no longer gets
`&Terminals`. It reads facts through queries of its direct child, the group. The decisions that
need the screen of a program (cursor-key mode, mouse protocol, press/drag/release, nearest cell,
wheel → arrows) now live in `terms_io` and come back as `Said`/`Out`. No finding blocks the
commit. Every finding is low or info.

## Answers to the points checked

1. **Renames `view → full_screen`, `pane → pane_slot`.** These are real queries: `&self` → `Option<usize>`,
   a fact. The field-name rule in `tests/governance/app_graph/queries.rs` exists so that a read of
   a public field does not pass as a query. Here the fields `view`/`pane` are
   `pub(in crate::core::terms_io)`, so only code of the same component can read them (`terms_io.rs`,
   `input.rs`). The group cannot read them, and the root cannot either. The rename only ends the
   clash with those fields, and it hides no read across components. The old name `view` also
   clashed with the view rule ("a getter named `view` is none"), so the new name is more accurate.
2. **`Terminals::draw(f, n, area)`.** It paints cells into the `Buffer` of the `Frame`, in memory:
   no IO and no terminal call. This is the same kind of code as the core views that exist already
   (`help.rs` `draw`, `background/view.rs` `draw`), so CORE-1 holds. It is the view of the
   component by skill §6: it only reads the model, draws into `&mut Frame` and gives
   `Option<(u16, u16)>`. `Agent::draw` composes the view of its child. It gives a fact, not a type
   of the grandchild, so it is no forwarded view in the sense of
   `a_method_that_gives_a_part_of_the_model_is_no_query`.
3. **Input behavior.** I compared the old `mouse_to_program` with the new
   `Terminals::mouse` + root, case by case:
   - no slot shown → `false`, `pressed` untouched;
   - `Up` clears `pressed` for every slot;
   - the press of the same slot → the nearest cell, clamped;
   - no snapshot → `false`;
   - non-empty bytes → write; `Down` stores `(n, (col, row, w, h))`;
   - wheel → arrows only on the alternate screen with `MouseProtocolMode::None`;
   - `scroll_lines` is called only in that case, and the root keeps it;
   - `press_in_session` still clears the pointer and gives the focus under the same condition.

   The behavior is the same. One order changed: on a press, the write command now comes before the
   pointer clear and the focus (finding 5). `Msg::Key` and `Msg::Arrows` read `application_cursor`
   from the same snapshot as before.
4. **Group queries.** Each takes `&self` and facts (`usize`, `&str`) and gives a fact (`bool`,
   `Option<usize>`, `Option<State>`, `Option<u32>`, `Option<Instant>`, `Vec<usize>`, `String`).
   `Terminals::shown` changed from an iterator to `Vec<usize>`, so that it is a fact. Each query
   gives one fact.
5. **`result_text(n, name)`.** It is fine. The name is a `&str` fact that the root computes from
   its keymap (`cli::name`). The format (TERM-27/30/32/33) moved without a change, and the
   terminals do not learn the keymap.
6. **`handoff_cli`.** The value is the same. `Terminals.command` came only from
   `Start.programs.handoff`. `app/new.rs:143` builds that from `cfg.programs.clone()`, and nothing
   assigns `app.cfg` or `cfg.programs` after the start.
7. **Graph pairs.** The pairs that left are the reads `* → core::terms_io::terminals::Terminals`
   of 29 root/UI modules. There are also nine `* → core::agent::Agent (reads)` pairs, which came
   from `cli()` giving a part of the model, and two `→ text::terminal::fn` uses. The new pairs are
   only inside `terms_io` (`terms_io::input → shared::Output.*`, `terms_io → Mouse`). No new pair
   crosses components. The baseline went down on 5 keys, and no key went up.

Tests: they are named with requirement IDs. `terms_io/input_tests.rs` and `draw_tests.rs` give
the model of the terminals and a message (COMP-4). `agent/terms_tests.rs` goes through the
messages of the group. Snapshots: none changed. Sizes: every changed non-test file is under 300
lines of code (`agent.rs` about 295, `terms_io.rs` about 278). The commit message follows the
rules and names no AI tool.

## Findings

| # | Location | Severity | Rule | Finding | Suggested fix |
|---|----------|----------|------|---------|---------------|
| 1 | `src/core/app/mod.rs:129`, `src/core/agent.rs:18`, `src/session/mod.rs:46` | low | COMP-2; #312 "the root names no type of `terms_io`" | The root module still re-exports `pub use crate::core::terms_io::Terminals;`. Its only user is the group, which imports its own child through the root (`crate::core::app::Terminals`). The graph does not count the `pub use`, but the root still names the model type of a grandchild. | Import `Terminals` from `crate::core::terms_io` in `agent.rs`, delete the re-export, and change the doc line in `session/mod.rs` to `terms_io::Terminals`. |
| 2 | root, about 50 sites of `terms_io::Msg::*` | info | #312 Expected; skill §4 | The root still builds `terms_io::Msg` values wrapped in `agent::Msg::Terms`. The graph allows this (an ancestor builds a message that goes down its tree), so the 15 root → terms_io items left are all `Msg`. Read literally, the line "names no type of terms_io" of #312 is not met. | Say in the PR that only wrapped messages remain, by the rule. No code change needed. |
| 3 | `src/core/app/terminal_mouse.rs` `mouse_to_program` | low | Code (readability) | `outs.into_iter().any(\|o\| match o { … })` does side effects (`press_in_session`, `Msg::Arrows`) inside `any`. It stops at the first match and drops any other out without a word. Today `Msg::Mouse` gives at most one `Said`, so this is not a bug. | Use `find_map` to get the answer, then act on it. Or give the outs that are not mouse outs to `agent_said`. |
| 4 | `src/core/agent/terms_tests.rs` | low | COMP-4, Tests | `Agent::draw`, the view of the group, has no test of the group alone. `Terminals::draw` has one, and the snapshots cover the path end to end. The key `tea_components_without_shape` lost `core/agent` because of this forward alone. | Add one assertion that `g.draw(f, n, area)` paints the snapshot and gives the cursor. Say in the PR that the shape of the group is this composed view. |
| 5 | `terminal_mouse.rs` / `terms_io/input.rs` | low | behavior parity | On a press, the old code sent `Pressed`, cleared the pointer and moved the focus before the `Write`. Now the `Write` goes inside `update`, then the pointer clears and the focus moves. The commands go to different queues (`cmds.terms` against pointer), so nothing visible changes. | No change needed. Mention it in the PR. |
| 6 | `src/core/agent.rs` `Out::MouseTaken` / `Out::Wheel` | low | Code (docs) | One doc comment describes both variants, but rustdoc attaches it only to `MouseTaken`, so `Wheel` has no doc. `terms_io::Said` documents each variant on its own. | Split the comment, one per variant. |
| 7 | commit 440e8e02 | info | Commits (size) | One commit of 70 files. The implementer could not split it, because removing `cli()` is atomic for the compiler. I reviewed it as one change. | None. |
| 8 | commit 440e8e02 | info | Tests (TDD) | A single commit cannot show that the tests were written first. The new tests do test the new messages and queries, and they would fail without the code. | None. |
| 9 | `AGENTS.md` "Each commit shall increase the package version" against `VERSION.md`/ADR 0041 | info | outside the change | The commit does not bump `Cargo.toml`. That is correct by `VERSION.md` (version only on release), but AGENTS.md states the opposite. This conflict existed before the change. | Outside this PR. Tell the user, who owns AGENTS.md. |

## Can #312 close?

Yes, once the stack with #384 (items 1, 3, 4) merges together with this commit (item 2), and
preferably after finding 1 is fixed. Item 2 is done: no getter hands out `&Terminals`, the root
reads only group queries and the group view, and the decisions that need the screen are messages
and outs of the terminals. Finding 2 should go into the PR description so that the "names no type"
line is closed on purpose.
