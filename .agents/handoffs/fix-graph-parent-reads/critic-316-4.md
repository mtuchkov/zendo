# Critic review: #316, round 4 (269eb68a, 67de64a0)

Range: `0ab7b44d..67de64a0` on `refactor/jobs-decide-recaps`. This is a read-only review of the
diff against the round-3 report `critic-316-3.md`, of the code at `67de64a0`, and of the check log
`/tmp/s4-check-316d.log` (4963 tests run, 4963 passed, 16 skipped; doc tests ok; format-check with
and without `--base 08fd2589` ok). I did no build of my own.

## Verdict

**REJECT**, for one reason only: N7. The code of N4–N6 is right and its tests are good. But the fix
of N5 corrects a behavior that no requirement covers, and AGENTS.md (Failure requirements, last
rule) then asks for a requirement. That requirement needs the approval of the user. When N7 is
resolved, the round can be accepted without further code changes.

## Round-3 findings

| # | Outcome | Check |
| --- | --- | --- |
| N4 | fixed | 269eb68a made the comment say "a job of any kind". 67de64a0 then replaced the query and rewrote the comment again (`jobs_tests.rs:320-322`): "whether they write the recap of a file … none … during another job of the file (a review) … the file of a recap job while it runs, and none after it went". The final comment matches what the test asserts. |
| N5 | fixed in code; see N7, N8 | **Every place.** `works_on` is removed. `git grep` finds only two production readers of the new query: `ui/read_head.rs:31` (" · writing a new one…" and "RECAP · writing…") and `ui/tree.rs:52` (the worktree foot, `tree_head.rs:214/216`: " · writing a new one" and "RECAP · writing it"). Both meant "the recap of this file or worktree is being written", so the recap-only fact is right for both. **No "any job" meaning lost.** The other readers of the running job keep their own kind filter: `ui/review.rs:13-16` (`j.review && j.rel == rel`, "REVIEW · reading the file…"), `work_title.rs:186-193` (`j.title`), and `Jobs::recap_msg` (`is_recap()`, from round 3). No caller needed "any job of the file". **Worktree recap.** The job built in `app/worktree.rs:126-139` has `review: false`, `meta: None`, `name: None`, `title: None`, so `is_recap()` is true. Its `rel` is `wt.display()`, the same string `tree.rs` passes. The per-kind test pins it too (`worktree` case). **Test.** `the_jobs_tell_whether_they_write_the_recap_of_a_file` starts a review of `a.md` and asserts `!writes_recap_of("a.md")`. Under the old predicate (`job.rel == rel`) that is true, so the assertion fails. The recap case, the other file, and "the job went" are still covered. `agent_tests.rs:913` uses a plain recap job, so its rename keeps its meaning. **Commit.** `fix(ui): …` is a commit of its own. Its Motivation names the defect (the head said "writing a new one" during a review, a title and front matter, or a float title) and its cause (the mark read "a job of the file, of any kind", older than #316, the same as the kept ask). See N8 for an overstatement. |
| N6 | fixed | `an_ask_for_the_recap_during_another_job_of_the_file_is_kept` now asserts `candidates[..] == [("a.md", None)]`. It asserts that a second ask during the review gets the flash "the recap is on its way". It also asserts that a second `Next` gives no second `Input { auto: false }`. That last check has force because `Recaps::next` (`recaps.rs:195`) pops the queue whether or not an input is in flight, so a double queue would show. The new `src/core/app/jobs_tests.rs` checks `is_recap()` for six kinds: a recap of a file, a recap of a worktree, a review, metadata, a name, and a float title. It is declared with `#[cfg(test)] #[path = "jobs_tests.rs"]`, is not in `tests/unformatted-files.txt`, and the format check passed for the tree. It is a pinning test (`is_recap` came in 0ab7b44d and is unchanged), which is the coverage N6 asked for. |

Other checks:

- `.githooks/commit-msg` accepts both messages. Both headers are within 72 characters. 67de64a0
  has a Motivation, Modifications and Result body.
- The author is the user. Neither commit has a `Co-Authored-By` line or names an AI tool.
- There is no version change, as in the earlier rounds under ADR 0041.
- No snapshot changed and no key moved, as the commit says. The `tests/app-graph.md` hunks are only
  the renames `works_on` → `writes_recap_of`, plus the two names of N9.
- `src/core/app/jobs.rs` has 35 lines, and `writes_recap_of` is one expression.

## The graph entry (question of the brief)

`tests/app-graph.md` now lists `core::meta::Meta` and `core::titles::TitleJob` under `core/root` of
`tea_components_without_alone_test`, and the count stays 4. **This is honest.** The metric counts
components. `core/root` was already in the list with many foreign names, so the count cannot change.
The file is generated, and the graph test checks it against the code, so the list shows what the new
test really names. The growth is real, though, and the count hides it. N9 records it.

## New findings

| # | Location | Severity | Rule | Finding | Suggested fix |
| --- | --- | --- | --- | --- | --- |
| N7 | 67de64a0; `docs/zendo/work.md`; `src/core/jobs_tests.rs:320` | Medium | AGENTS.md, Failure requirements: "IF a fix corrects behavior that no requirement covers, THEN the agent shall add a requirement … to the specification of the feature" | The fix changes when the recap head shows "writing a new one…" / "RECAP · writing…" and when the worktree foot shows "writing it". No requirement states this. `git grep` finds no "writing" mark in `docs/zendo` or `docs/milestones`. WORK-9 is the ask for a recap. WORK-11 is the show/hide toggle. FILES-29 and NOTE-31 do not cover the mark either. The test cites WORK-9 and WORK-11, which do not state what it checks. Round 3 already noted "no requirement names the text", but did not apply the rule. | Propose a requirement in `work.md` (and say whether it also covers the worktree foot of `files-worktree-recap.md`), for example: "While Claude writes the recap of the open file, the system shall show in the head of its recap that a new recap is being written, and shall not show it during another job of that file." Get the user's approval for the text and ID. AGENTS.md (Defects) allows this as an open item with a default in the plan. Then let the test name the new ID in place of WORK-11. List it under `## Requirement changes` if the PR closes a Feature/Task. |
| N8 | Message of 67de64a0 | Low | Commits (the message names the defect accurately) | The message says the worktree head said "writing it" during a review, metadata, name or title job, and the note head did so during "a name … of the file". Neither case could happen. A review, metadata or float-title job has the `rel` of a note. A name job has `rel = ""` (`work_names.rs:155`, `..RecapJob::default()`). The worktree foot compares against `wt.display()`. Only the note head during a review, metadata or float-title job of the open file was wrong. The worktree change is for consistency, not a fix of a seen defect. | Do not rewrite the commit. State the correct scope in the PR body. Outcome: no change needed in code. |
| N9 | `tests/app-graph.md:4357`; `src/core/app/jobs_tests.rs:3-4` | Low | Tests / COMP-4 (a component's test names no other component); the counted gap of issue 187 | The new per-kind test is in `core/root` (`core::app`). It names `Meta` (core/meta) and `TitleJob` (core/titles), so the list of foreign names of `core/root` grows by two while the counted number stays 4. Any per-kind test of `RecapJob` must build these fields. Moving the test to `core/jobs` would only move the names. | No change needed. Mention the two added names in the PR body so that the work on issue 187 sees them. |

## Answers to the questions of the brief

- Does every place that drew the mark now use the recap-only fact? Yes, both `read_head.rs` and
  `tree.rs`. No place that meant "any job" is now wrong: the review mark and the title check filter
  their own kind, and nothing else read `works_on`.
- Does the worktree head's recap job count as a recap job? Yes. All four "not a recap" fields are
  empty in `worktree.rs`, and the per-kind test pins it.
- Does `the_jobs_tell_whether_they_write_the_recap_of_a_file` fail on the old code? Yes. With the
  old predicate, the review of `a.md` makes the second assertion fail.
- Does the commit name the defect and its cause? Yes, in a commit of its own. It overstates the
  scope (N8). It adds no requirement for the behavior it fixes (N7).
- Is the `app-graph.md` entry honest? Yes. See N9.
