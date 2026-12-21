# Critic review: #316, items 2 and 3 (945db4c8, a9603c64, 063e6c50)

Range: `08fd2589..063e6c50` on `refactor/jobs-decide-recaps`. Read-only review of the diff, the
graph report and the check log `/tmp/s4-check-316a.log` (clippy, 4960 tests passed, doc tests,
format-check with and without `--base 08fd2589`). No build of my own.

## Verdict

**ACCEPT** for the three commits: behavior is unchanged, each new query takes `&self` and facts
and gives a fact, each lifted out is handled as before, and each pair that left is real.

**Do not close #316 as planned.** The ticket names the wrapped sends themselves as the defect,
and two of them are still decisions of the root about the subtree of the group (see "Closing
#316"). Finding 1 also leaves one bullet of "Expected" unmet.

## Behavior check

| New | Old | Same? |
| --- | --- | --- |
| `Agent::takes_job` = `jobs.idle()` | `agent_free` = `jobs().idle()` | yes |
| `Agent::idle` = `takes_job() && !threads.any_busy()` | `agent_idle` = `agent_free && threads().values().all(busy.is_none())` | yes: `Threads::values` is `map.values()`, and `any_busy` is the negation of that `all` |
| `Agent::works_on(rel)` = `jobs.works_on(rel)` = `job.is_some_and(job.rel == rel)` | `jobs().job().is_some_and(\|j\| j.rel == rel)` in `work_recap`, `read_head`, `tree` | yes |
| `Agent::has_no_job` = `jobs.free()` | `jobs().free()` in `worktree.rs` (3 places) | yes. `link_view().ready` is kept, and it is needed: `ready` is `name.is_some()`, while `agent_up` is `running && name.is_some()`, and `Down` keeps the name. So `takes_job()` would stop the worktree recap after a crash, and FILES-29 needs no idle agent. |
| `Agent::recap_at(now)` = `jobs.recap_at(now)` | `jobs().recap_at(now)` | yes |
| `Out::Waits` | `reviews::Out::Asked` and `meta::Out::Waits`, both `chat::ensure_agent` | yes |
| `Out::ReviewNow`, `ReviewHint`, `ReviewStart` | `review_now`, the hint body (moved unchanged), `return start_review(..)` | yes, and the return value is the same |
| `Out::MetaAsk(rel)` | `ask_meta(..); return true` | yes |
| `Out::MetaWrite`, `Out::Flash` | `change_doc` plus flash; `info::flash(text)` with no `names().fill` (as before, unlike `RecapFlash`) | yes |
| all other outs | `false` | yes |

No snapshot changed. No source file is over 300 lines: `jobs.rs` 283, `events.rs` 256, `reads.rs`
104. Clippy passed, so function length and complexity pass too. The commits have no attribution
lines. Since 787744bc and ADR 0041, the version is not bumped for each commit.

## Pairs that left

These pairs are all real. The code no longer names the type or calls through it, and nothing
hides the read (skill §11). Each new call is a direct method call on `app.agent` or on
`query::agent(app)`, with no binding in a pattern and no callback.

- `work::meta::fn → meta::Out` and `work::review::fn → reviews::Out`: the jobs lift these outs now,
  so the root names neither `Out`.
- `work::recap::fn → Agent`, `→ Jobs`, `→ Threads`: the root now calls queries of its child.
- `worktree::fn → Jobs`: `has_no_job`.
- `ui::read_head::fn` and `ui::tree::fn` `→ Agent`, `→ Jobs`: `works_on`.

## Findings

| # | Location | Severity | Rule | Finding | Suggested fix |
| --- | --- | --- | --- | --- | --- |
| 1 | `src/core/app/worktree.rs:64-68, 77-78, 108` | Medium | #316 "Expected" 1; item 2 ("the agent is up is known in two places"); COMP-9 | The worktree recap still decides from `app.agent.link_view().ready` next to `has_no_job()`. So the root still decides a recap from the view of the link, and "up" is still known in two places (`jobs.agent_up` and `link.ready`). | Give the group one query that combines the facts of its two children, for example `Agent::takes_worktree_recap() = self.jobs.free() && self.link.view().ready`. Add a COMP-4 test that covers ready-then-`Down`. Behavior stays the same, and the `Agent.link_view` and `View.ready` reads of `worktree.rs` go. |
| 2 | `src/core/app/work_recap.rs:111-137` (`recap_tick`) | Medium | COMP-7, COMP-9; #316 item 3 | The root decides the order of the jobs: `Reviews::Next`, then `Meta::Next`, then the title and name ticks, then `Recaps::Next`. This rule spans the children of the jobs and of the group, so it is the decision that item 3 asks to move, not delivery of an event. | Keep it as an open item (see "Closing #316"). The honest move puts the order into the group: one message of the group, with the title and name ticks as children's work. That costs a flat variant unless titles and names move too, so it needs the user or a later ticket. |
| 3 | `src/core/app/work_recap.rs:25-33` (`recap_now`) | Low | COMP-7; #316 "Expected" 1 | The root reads `works_on(rel)` from the jobs and sends it back down as `in_work` in `RecapsMsg::Ask`. The jobs already know this fact, the same way they fill `free` for `Read` themselves. This round trip existed before the change; the query only made it legal for the graph. | When item 3 moves: let the jobs fill `in_work` (as they do `free` in `Msg::Read`), or record the round trip as a remaining item. |
| 4 | `src/core/jobs.rs:89-104` | Low | Code clarity | One doc comment describes seven variants of `Out`, but rustdoc attaches it to `Waits` alone. The other six have no doc. | Give each variant its own one-line doc comment. |
| 5 | `src/core/jobs.rs:259-267`, `src/core/agent/reads.rs:27-42` | Low | Naming | `Jobs::idle` means "can take a job", while `Agent::idle` means "can take a job and no chat answers". `Agent::takes_job` is `Jobs::idle`, and `Agent::has_no_job` is `Jobs::free`. The same word means two facts, one level apart. | Rename `Jobs::idle` → `takes_job` and `Jobs::free` → `has_no_job`, so that each level uses one vocabulary. |
| 6 | `src/core/app/wake.rs:245` | Low | Reuse; graph | `app.agent.threads().values().any(\|t\| t.busy.is_some())` is the fact that `Threads::any_busy` now gives. It is still a root read of the threads past the group. | Add an `Agent` query (for example `answers()` = `threads.any_busy()`) and use it here. One more root read of `transcript` goes. |
| 7 | `src/core/app/work_review.rs:54-61`, `src/core/ui/review.rs:14-17`, `src/core/app/work_title.rs:186-193` | Low | COMP-2 (outside the scope of item 2, which is "for recaps") | Root reads of the jobs past the group remain: `jobs().reviews().shown()`, `jobs().reviews().waits(..)`, `jobs().job().title`. They are still in `tea_edges_past_the_parent`. | Record them in the handoff, or in #187 as the epic of this work. Do not claim them done under #316. |
| 8 | `src/core/agent_tests.rs:886-916` | Low | COMP-4 | The new group test names the grandchild `recaps::Msg::AutoOff`. `core/agent` already had `core::recaps::Msg` in `tea_components_without_alone_test`, so no count rises, but the test reaches past the child. | Turn the automatic recaps off through a message of the group's own interface, if one exists. Otherwise no change is needed. |
| 9 | `src/core/app/events.rs:115` | Low | Visibility | `jobs_said` was widened from private to `pub(crate)` only so that `work_said_tests` can call it. | Use `pub(in crate::core::app)`, or no change needed. |
| 10 | all three commits | Info | Tests: test first | The history cannot show test-first, because each test is in the same commit as its code. The new tests would not compile without their queries. The widened `the_jobs_route_the_reviews_and_the_metadata` and `a_job_that_starts_counts_as_asked` fail against the old outs. Each test names its requirements and is in COMP-4 shape: model, message, query or out. | No change needed. |

## Closing #316

The ticket's item 3 says: "The root sends `Jobs(Recaps(..))`, `Reviews(..)` and `Meta(..)`
messages straight to the grandchildren." That is the wrapped form, word for word. PR #381 then
listed these sends under "What waits" as "decisions from its own data". So by its own text, the
ticket counts the wrapped form as "past the jobs". Closing it now would redefine the ticket rather
than do it.

The rules split the sends into two kinds:

- **Event delivery: conforms, and is not "past the jobs" in the rules' sense.** These are
  `Recaps::Input` (keys, mouse), `Recaps::Stir` (a write), `Recaps::AutoOff` (settings at start),
  `Reviews::Key`, `Reviews::Here`, `Reviews::Ask(rel)`, `Recaps::Auto(candidates)` (from
  `state.files`), `Meta::Ask` and `Meta::Done`.
  - COMP-5 says that keys, clicks, pastes and answers reach a component as its own messages,
    wrapped by each parent. Skill step 7 says the parent passes the content on and does nothing
    more.
  - The `tea_edges_past_the_parent` comment in `graph-baseline.toml` exempts an edge that a message
    of the ancestor wraps.
  - Skill step 8's nested wrap (`agent::Msg::Board(board_link::Msg::News(n))`) is about answers of
    the runtime. The same reasoning applies to an event that only the root has.
- **Decisions about the subtree: this is what the ticket wants moved.**
  - `recap_tick` chooses the order of reviews, metadata, title, name and recap (finding 2).
  - `recap_now` sends back the jobs' own `works_on` (finding 3).
  - By COMP-9, a rule across children lives in their parent. Here the nearest common parent is
    the agent group, not the root.

There are three honest shapes. Choose one; do not just close the ticket:

1. **Close #316 for items 1, 2 and 4, and for item 3 as event delivery.** Item 2 then also needs
   finding 1 fixed. The PR description must name the two remaining decisions (finding 2,
   finding 3) and the remaining reads (finding 7), and record them in #187, the existing epic
   (no new ticket). The text must not claim that the root "sends no message past the jobs".
2. **Keep #316 open, narrowed to the tick order and `in_work`.** Moving the tick order fully needs
   the title and name ticks in the group. The move probably costs one flat variant (a tick message
   of the group or of the jobs), which the no-raise rule forbids without a balancing reduction or
   the user's decision.
3. **Ask the user** whether wrapped delivery of an event counts as done for "It sends no message
   past the jobs". It is a question about what the ticket means, not about risk, so record the
   default (shape 1) in the plan and go on.

My judgement: shape 1, with finding 1 fixed first.
