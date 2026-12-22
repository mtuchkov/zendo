# Critic review: #301 group `exit` (`leaving`, commit 840f0fc2), round 1

Reviewer: a critic with a fresh context that did not write the change. Read-only review of
840f0fc2 on `refactor/group-exit`; no cargo run (a build ran at the same time).

## Verdict

**Changes needed, text only.** The code is sound and I accept it as it is. F1 asks for an honest
statement of one of the five pairs that the key drops: in the commit text (or the PR body) and in
a comment at the arm. The other findings are low or info.

## Answers to the questions of the brief

1. **A real component: yes.** `src/core/leaving.rs` has a private model of three children, a `Msg`
   that wraps each child (COMP-5) with `From` impls, its own `Cmd` and `Out`, and an `update` that
   matches every child `Out` variant with no catch-all. The production code of `src/core/app` and
   `src/core/ui` names no type of `ending`, `background` or `agent_log` (grep). Only the root unit
   tests in `background_app_tests.rs` and the runtime and test driver name them (F3). The edge
   background → agent_log is decided in `Leaving::background_msg` (`LogFailed` →
   `log_msg(agent_log::Msg::Failed)`). `the_group_gives_the_failure_of_a_stop_to_the_log` fails if
   the arm drops the failure (first assertion) or bypasses the log (second assertion: the once-a-run
   state lives in `AgentLog`). `a_failure_of_the_start_hides_the_failure_of_a_stop` shows the
   shared state.
2. **ending → background: not a hidden route in the §11 sense, but under-declared (F1).** The root
   code is unchanged (`settle_quit`, only the constructor changed), and the pair left the key only
   because `tea_root.rs:283` drops pairs `a == b`. So the design of this route did not change.
   However, the route was never a link between the two leaves. It is the root's rule of the quit
   (COMP-9), which spans the terminals of the agent (`CheckQuit`/`QuitOver`/`QuitAgain`), the docs
   and the status. The rule was attributed to `ending` because `Settle` starts it. After the change,
   the root holds a request and its answers to one child (`Out::Settle` → `quit_processes`,
   `settled`). This is the same shape as `Out::Place` → `Placed`, which the key never counted
   (background → background). The -1 is the unit of the key (pairs of root children), like the
   three merges, and is no form of the §11 list.
   The fix that would meet COMP-8 by its letter: the group gets the answer of the terminals and
   itself sends the background its quit. That answer is either a group-own message (flat:
   `tea_flat_messages` +1, which may not rise) or a pass-through variant of `ending`
   (`Ready{ok}` → `Out::StopProcesses{ok}`, plus a `settling` state for TICKET-1, which COMP-10
   discourages). The root still needs `MayQuit` back to go on (`n == 0` → `quit_now`, `QuitAgain`,
   flash), so no root logic goes away. The cost is about 30 to 50 lines and 2 variants, and the
   gain is nothing. I do not ask for it.
   What is wrong is the text. The Motivation says that the root routed "two of the pairs … against
   COMP-8", which reads as if both are fixed. The Result counts -5 with no breakdown.
3. **New background protocol: behavior unchanged, TICKET-1 holds.** `Procs` stores `placing` and
   emits `Place(Vec<(under, started)>)` in the same position as before (after the scanned outs).
   The root's `place` keeps the same rule (owner → `exec_step` → none). `Placed` zips the groups
   with their threads, drops `None`, and joins the list through the same dedup as `Found`. Label,
   pgid and start come from the stored group, as they did. The root answers inside the same step
   (`leaving_msg` → `place` → `leaving_msg(placed)`), so `placing` is empty between steps. A
   `Placed` that no scan waits for is a no-op (`mem::take` of an empty vector), and
   `the_threads_of_the_parent_place_the_new_groups` checks it. `Group` is private now.
   `Found` stays as a test step, with its reason in `NAMED` (Leaving). The tests of BG-3
   (`a_refused_stop_whose_log_fails_shows_both`), BG-4 (`quit_asks_about_background_processes`,
   `quit_again_stops_background_processes`, the new group test), WRITE-7 and TERM-18
   (`the_exit_settles_the_quit_and_the_query_tells_the_end`,
   `the_exit_with_a_terminal_waits_for_its_answer`) are kept with their IDs. Only a positional
   match remains (F2).
4. **The drops of graph_core_cross_edges / graph_foreign_reads: real.** The root used to read
   `Background::list()` (`&Vec<Bg>`, a borrow of the model, and then `.pgid`) in `background_sub`
   and `wake.rs`, and `of(key)` (an iterator of `&Bg`) in `ui/cli.rs`. Now the child computes the
   facts (`Background::pgids() -> Vec<u32>`, `count(key) -> usize`), and the root reads std values
   of its direct child. This is the change §11 asks for: the parent's decision on a getter becomes a
   query of plain data. The 1:1 forwarders on `Leaving` are a direct parent reading a fact query of
   its own child, which is free (§11 step 4). The drop is not caused by the wrapper: `app.bg.pgids()`
   with no group would drop the same reads. `draw` is the group's view that composes its child's
   view. It takes `&self` and gives plain data `(Option<Rect>, Vec<(Rect, u32, bool)>)`, the graph
   excludes `draw`, and no number changes through it. It is a view, not a hidden getter.
5. **Limits, tests, attribution, docs.** `leaving.rs` 257, `leaving_tests.rs` 170,
   `background.rs` 292, `background/view.rs` 207, `app/leaving.rs` 46, `app/background.rs` 103,
   `app/cli.rs` 267 lines. Every function is well under 70 lines. The tests of the group are COMP-4
   (a model and a message → outs, model and queries), and each names its requirements. The commit
   names no AI tool and has no `Co-Authored-By` line. The only doc change is a reference
   (`commands.md:96`, F4). The module docs of `ending.rs` and `agent_log.rs` follow the new parent.

## Findings

| # | Location | Severity | Requirement | Problem | Suggested fix | Outcome |
|---|----------|----------|-------------|---------|---------------|---------|
| F1 | commit 840f0fc2 message (Motivation, Result); `src/core/app/leaving.rs` arm `Out::Settle` | medium | COMP-8, skill §11 (honest counts) | The pair ending → background left `tea_edges_through_the_root` only because both ends are in one child (`a != b` in `tea_root.rs:283`). The root still routes the `Settle` of the ending to the quit of the background through its rule of the quit. The Motivation says that both pairs were against COMP-8, and the Result gives -5 with no breakdown, so a reader takes all five as earned by the group. The Modifications bullet discloses it only in part. | State the breakdown in the commit text (amend while it is unpushed) or in the PR body: -1 for the internal edge background → agent_log that the group decides; -3 for merged parallel pairs (agent ×2 → 1, status ×3 → 1); and -1 for ending → background, now a request (`Out::Settle`) with answers (`quit_processes`, `settled`) of one child, which the root's rule of the quit keeps (COMP-9: the terminals of the agent answer in between). Mark that pair in the PR body for the final review. Add a comment at the `Out::Settle` arm with the same reason. No code change: a group-side state machine needs a flat message (+1 `tea_flat_messages`) or a pass-through in `ending` (COMP-10), and removes no root logic. | open |
| F2 | `src/core/background.rs` `Msg::Placed` arm | low | TICKET-1 (robustness) | The threads match the waiting groups only by position (`zip`). An answer of another length is truncated silently. Today the root answers in the same step, so this is safe, but nothing states or checks it. | Either carry the pgid with each thread (`Placed(Vec<(u32, Option<String>)>)`) and match by pgid, or add a doc line on `Placed` saying that the parent answers in the same step as `Place`, so the order is that of `Out::Place`. Optional. | open |
| F3 | `src/core/app/background_app_tests.rs:106-170` | info | COMP-2 (tests) | The root unit tests build `background::Msg::{Refused, LogFailed}` and `agent_log::Msg::Failed`, which are types of grandchildren (the same as sound F4). These are runtime messages and have no group constructor. | No change needed. The production root names no grandchild. | no change needed |
| F4 | `docs/zendo/internals/commands.md:96` | low | — | "the runtime performs `Leaving` (`agent_log::Cmd::Append`)" skips the group's variant. | Write `Leaving` (`leaving::Cmd::Log(agent_log::Cmd::Append)`). | open |
| F5 | `src/core/leaving.rs` `background()`; `tests/sessions_term/background.rs:297,315` | info | MODEL-2 | A read door to the child model, used only by tests (precedent sound F5). | No change needed. | no change needed |
