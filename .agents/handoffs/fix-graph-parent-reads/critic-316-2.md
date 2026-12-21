# Critic review: #316, round 2 (8a0c3b39, 51ae6405, 0a5cd979, 97485fc0)

Range: `063e6c50..97485fc0` on `refactor/jobs-decide-recaps`. Read-only review of the diff against
the round-1 report `critic-316-1.md`, the code at both ends, and the check log
`/tmp/s4-check-316b.log` (clippy, 4961 tests passed, doc tests, format-check with and without
`--base 08fd2589`). No build of my own.

## Verdict

**ACCEPT.** Each fix is right and complete, and behavior is the same. The new findings are low,
except N1: a defect that is older than #316. The fixes keep it exactly as it was, and the doc and
the new test of 97485fc0 now describe it as intended.

## Round-1 findings

| # | Outcome | Check |
| --- | --- | --- |
| 1 | fixed | `Agent::takes_worktree_recap() = jobs.has_no_job() && link.view().ready` replaces `has_no_job() && link_view().ready` in all three places of `worktree.rs` (`worktree_recap_at`, `worktree_recap_tick`, `worktree_diff`); the last one was `!a \|\| !b`, now `!(a && b)`, so it is the same. `Agent::has_no_job` is gone, and nothing outside tests calls it. `link::Msg::Down` sets only `running` and `down` and keeps `name`, so `ready` stays true after `Down`. The new test `the_group_tells_whether_the_agent_takes_the_recap_of_a_worktree` covers no name, a busy chat (still true), a job, `Drop`, and ready-then-`Down` (true, while `takes_job()` is false). The graph keys fell by one each (888→887, 724→723, 456→455). No key rose. |
| 3 | fixed | Old `in_work` was `app.agent.works_on(&rel)` = `job.is_some_and(\|(_, j)\| j.rel == rel)`. At 08fd2589 it was `jobs().job().is_some_and(\|j\| j.rel == rel)`. It was true for **any** job of that `rel`: a recap, a review (`work_review.rs:121`), a metadata job (`work_meta.rs:86`), and a title job (`work_title.rs:172`). The new guard, `job == Some(rel.as_str())` with `job = self.job.as_ref().map(\|(_, j)\| j.rel.as_str())`, is the same predicate. It is also evaluated against the same state: `recap_now` → `agent_msg` → `agent_step` → `Agent::update(Msg::Jobs)` (`agent.rs:321`) → `Jobs::update` → `recap_msg`, with no change of `self.job` in between. Only the `Ask` arm reads `job`. **COMP-5:** the jobs do not match on the message of the recaps. They give a fact of their own model as a parameter of `update`, as time is given (MSG-3). `Background::update(msg, at, terminals: &[u32])` is a precedent. The decision now sits in the nearest common parent of the job and the queue (COMP-7). This conforms. The root no longer reads `works_on` in `work_recap.rs`. |
| 4 | fixed | Each of the seven lifted variants of `jobs::Out` has its own doc line. |
| 5 | fixed | `Jobs::idle` → `takes_job`, `Jobs::free` → `has_no_job`. No old call is left in `src`, `tests`, `docs`, `.skills` or `.agents`: the hits of `.free()`/`.idle()` are other types. `app-graph.md` has the new member names. |
| 6 | fixed | `Agent::answers() = threads.any_busy()`. `wake.rs:245` uses it, and `Agent::idle` reuses it. The test covers both states. The root still reads `Agent.threads` elsewhere in `wake.rs`, so no key falls; the commit message says so. |
| 9 | fixed | `jobs_said` is `pub(in crate::core::app)`. |
| 8 | no change needed (agreed) | The root itself sends `recaps::Msg::AutoOff` wrapped as `Msg::Jobs(jobs::Msg::Recaps(..))` (`new.rs:295`). The group has no message of its own for it, so the test sends what production sends, through the group's wrapped interface. The round-1 fix was conditional on such a message existing. |
| 2, 7 | open (PR body) | Not reviewed here, as agreed. |

Other checks: no source file is over 300 lines (`jobs.rs` 287, `recaps.rs` 268). No snapshot changed.
The commit headers are within 72 characters and have no attribution lines. The commit messages
state each baseline change.

## New findings

| # | Location | Severity | Rule | Finding | Suggested fix |
| --- | --- | --- | --- | --- | --- |
| N1 | `src/core/recaps.rs:118` (guard), `src/core/jobs.rs:244` | Medium (older than #316; no regression) | WORK-9 | An ask for the recap of `a.md` while a **review**, **metadata** or **title** job of `a.md` runs gets the answer "the recap is on its way", and the ask is dropped: nothing is queued. That job ends in `reviews::Msg::Done`, `MetaAnswered` or `TitleAnswered`, never in a recap, so no recap comes. This breaks WORK-9 ("shall ask Claude for a recap of the open file"). The refactor keeps the old behavior exactly, as it should. But the new doc of `Recaps::update` ("`job`: the file of the job …: its recap is on its way") and the commit message ("any job of the agent") now present the behavior as intended. | Give the recaps the file only of a **recap** job: in `recap_msg`, filter on `!job.review && job.meta.is_none() && job.title.is_none() && job.name.is_none()` (or add a `RecapJob::is_recap()`). Then the ask waits in the queue and starts after the other job. Add a COMP-4 test with a review job of `a.md` that fails on the current code. Do this in a commit of its own that names the defect, or record it in the PR body or the handoff if it is deferred. |
| N2 | `src/core/jobs_tests.rs:338-357` | Low | Tests name what they check | `an_ask_for_the_recap_of_the_file_of_the_job_waits_for_it`: the ask does not wait. The test asserts `!j.recaps.waits("a.md")`, so the ask only gets the flash. The key `"(review) a.md"` belongs to a review, but `job("a.md")` is a plain recap job (`review: false`). So the test looks as if it pins N1 while it does not test a review. | Rename the test to "…is on its way". Use the key `"(recap) a.md"`, or a real review job once N1 is fixed, with the opposite assertion. |
| N3 | `src/core/jobs.rs:89` | Low | Code clarity | The doc of `Out::Waits` reads "A review or a file waits for its metadata", so it can say that a review waits for metadata. The old text meant "a review waits, or a file waits for its metadata". | "A review waits, or a file waits for its metadata: the agent has to run (COMP-3)." |

## Answers to the questions of the brief

- Is "an ask for the recap of the file of any job waits" the same as the old `in_work`? Yes, by the
  same predicate on the same state. The old `in_work` was true for review, metadata and title jobs
  too (N1).
- Do the jobs that pass `job` to the recaps break COMP-5? No. It is a fact of the parent, given as
  a parameter of `update` beside the time, with the precedent of `Background::update`. The parent
  does not inspect or rewrite the message of the child.
