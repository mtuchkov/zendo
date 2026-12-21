# Critic review: #316, round 3 (291bcb94, 0ab7b44d)

Range: `97485fc0..0ab7b44d` on `refactor/jobs-decide-recaps`. This is a read-only review of the
diff against the round-2 report `critic-316-2.md`, of the code at `0ab7b44d`, and of the check log
`/tmp/s4-check-316c.log` (4962 tests run, 4962 passed, 16 skipped; doc tests ok). I did no build of
my own.

## Verdict

**ACCEPT.** N1, N2 and N3 are fixed, and the fixes are right. The new findings are all low. Two
are comments and test detail. The third (N5) is older than #316 and has the same cause as N1, in
the recap head.

## Round-2 findings

| # | Outcome | Check |
| --- | --- | --- |
| N1 | fixed | **Kinds.** `RecapJob` has five kinds: a recap of a file (`work_recap.rs:147`), a recap of a worktree (`worktree.rs:128`), a review (`work_review.rs:121`, `review: true`), metadata (`work_meta.rs:86`, `meta`), a name (`work_names.rs:155`, `name`) and a float title (`work_title.rs:172`, `title`). No other `RecapJob {` is built in `src`. `is_recap() = !review && meta.is_none() && name.is_none() && title.is_none()` is the complement of the dispatch in `Jobs::answered`/`answered_here`: meta goes to `MetaAnswered`, title to `TitleAnswered`, name to `NameAnswered`, review to `reviews::Msg::Done`, and everything else to `recaps::Msg::Done`. So `is_recap()` is exactly "the job ends in a recap". The worktree recap is a recap too. Its `rel` is a worktree, so it never equals the `rel` of a file ask, and nothing changes there. **Kept and run.** During a review, metadata, name or title job of `a.md`, `recap_msg` now passes `job = None`. The ask goes to `queue` (`Out::Asked` → `RecapAsked`). A second ask finds `waits("a.md")` and gets the flash, so the ask is queued only once. When the job ends, `recap_tick` (on `takes_job()`) gives the reviews and the metadata their turn first, then titles and names, then `recaps::Msg::Next`. `next()` pops the ask into `input`, `Read { free }` starts it, and a `Read` with `!free` pushes it back to the front, so the ask is not lost. **Test.** `an_ask_for_the_recap_during_another_job_of_the_file_is_kept` uses the real key `(recap) review a.md` and a review job. On the old code, `job == Some("a.md")` gives `[RecapFlash("the recap is on its way")]`, so `matches!(.., [Out::RecapAsked])` fails. The test names WORK-9 and COMP-4. **Commit.** `fix(jobs): …` is a commit of its own. It names the defect (the dropped ask, against WORK-9) and its cause (`in_work` took the file of any job, and only a recap job ends in a recap, older than #316). WORK-9 covers the behavior, so no new requirement is needed. **Docs.** The doc of `Recaps::update` ("`job`: the file of the recap that the agent writes now … an ask for it is on its way") and the doc of `Jobs::recap_msg` are now true. |
| N2 | fixed | The test is renamed to `an_ask_for_the_recap_of_the_file_of_the_job_is_on_its_way`. It uses the key `(recap) a.md` with a plain recap job, and the comment says what the test asserts (the flash, with no wait). The opposite case (a real review) is the new N1 test. |
| N3 | fixed | `Out::Waits`: "A review waits, or a file waits for its metadata: the agent has to run (COMP-3)." |

Other checks:

- Source sizes are within the limit: `jobs.rs` has 289 lines, `app/jobs.rs` 31 and `recaps.rs`
  268. `is_recap` is a single expression.
- Both commit messages pass `.githooks/commit-msg`. The headers are within 72 characters.
- The author is the user. The commits have no attribution lines.
- The large change has a Motivation, Modifications and Result body.
- There is no version change. That is correct under ADR 0041 (AGENTS.md, Commits).
- No snapshot changed, and no graph key moved, which matches the commit message.

## New findings

| # | Location | Severity | Rule | Finding | Suggested fix |
| --- | --- | --- | --- | --- | --- |
| N4 | `src/core/jobs_tests.rs:320-323` (comment of `the_jobs_tell_whether_their_job_is_of_a_file`, from 945db4c8) | Low | Tests name what they check | The comment says: "the jobs tell whether their job is the recap of a file, so a second ask for it waits for that answer". `Jobs::works_on` is true for a job of **any** kind on the file, not only a recap. Since 0ab7b44d, the second ask no longer reads it; `recap_msg` with `is_recap()` decides that. Today only the heads (`read_head.rs`, `tree.rs`) call `works_on`. | Change the comment to "the jobs tell whether their job is of a file, which the heads show", or name what the test checks without the second ask. |
| N5 | `src/core/ui/read_head.rs:31` (`works_on(rel)` → " · writing a new one…") | Low (older than #316; no requirement names the text) | Same cause as N1 | During a review, metadata or title job of the open file, the recap head says "writing a new one…", but that job writes no recap. When no ask is queued, no recap follows. The predicate is the same "any job of the file" that N1 removed from the ask path. | Give the head a recap-only query, such as `Jobs::writes_recap_of(rel)` on `is_recap()`. Optionally add "or a recap of `rel` waits". Check whether a snapshot shows the head during a review. Or record it in the PR body as follow-up work. |
| N6 | `src/core/jobs_tests.rs:363-389` | Low | Test coverage | The N1 test checks `Input { auto: false, .. }` but not that the candidate is `a.md`. It covers only the review kind, although the comment names "a title and front matter" too. It does not show the "only once" (a second ask during the review). The dispatch of `answered` and the symmetry of `is_recap` make the other kinds safe today, but nothing pins `is_recap` per kind. | Assert `candidates == [("a.md", None)]`. Add a second ask during the review that gets the flash. Add a short COMP-4 test of `is_recap()` for each of the five kinds, or a metadata job in the same test. |

## Answers to the questions of the brief

- Is `is_recap()` exactly "a job that ends in a recap"? Yes. There are five kinds (a recap of a
  file or of a worktree, a review, metadata, a name, a float title) and no other. `is_recap()` is
  the complement of the four kinds that `answered` routes away from `recaps::Msg::Done`.
- Is the kept ask run when the agent is free, and only once? Yes. It waits in `queue`, a second ask
  gets the flash through `waits`, `recap_tick` sends `Next` after the review and metadata turns,
  and an ask that does not fit is pushed back to the front.
- Does the test fail on the old code, and does it name WORK-9? Yes to both.
- Does the commit name the defect and its cause? Yes. It is a commit of its own, and it says the
  cause is older than #316.
- Are the docs of `Recaps::update` true now? Yes.
