# Critic review: #287, round 2 (commits e1541cb6, 77c2e26e)

Range: `944085c7..77c2e26e` on `refactor/work-caches-in-docs`. The range has two commits and
changes four files: `src/core/docs/work_queries.rs`, `src/core/work.rs`, `src/core/work/msg.rs`
and `src/core/work_tests.rs`. No snapshot changed, and no graph or baseline file changed.

## Verdict: ACCEPT

Both findings of round 1 are fixed. Finding 3 is fixed in the code. Finding 4(b) is fixed in the
code, and a test fails on the old code. I found no new defect. Two new findings are low, and
neither needs a change.

## Findings of round 1

| # | Outcome | Why |
|---|---|---|
| 3 | fixed | The module doc of `src/core/docs/work_queries.rs:1-4` is now true. The file holds plain answers: `delta_open`, `visit_counts`, `delta_base_label`, `delta_base_text` and `delta_diff`. It also holds `recap_rows`, which gives rows that are no fact and that the head of a note draws. Its last item is `recaps_laid`, which only tests read: `work_tests.rs`, `work_queries_tests.rs` and `tests/editor/document_text.rs`. "The root reads the work only through the group" holds outside the tests, because `Docs::work()` is `#[cfg(test)]` since `944085c7`. |
| 4(b) | fixed | `Work::lay_recaps` (`src/core/work.rs:127-141`) first lays each recap of the batch that has no rows. Then it drops the oldest rows past `RECAPS`, but never the rows of a key of the batch. The checks are below. |
| 4(a) | no code needed | The new code lays every recap of the batch before it drops any rows, so a recap of the batch is never laid twice in one fit. The note about the change of behavior still belongs in the PR body, as round 1 said. |

### Checks of 4(b)

- **Order of eviction outside the batch.** New rows are pushed at the end. `Vec::retain` visits
  the elements once, in order, so the closure drops the first `over` keys that are not in the
  batch. These are the oldest. The old code dropped `remove(0)` once after each push, which was
  also oldest first. For keys outside the batch the order is the same. The only change is that a
  key of the batch is skipped, so the next older key outside the batch goes in its place. The
  existing test `the_model_lays_the_rows_of_a_recap` still passes for that reason: a batch of 8 new
  keys drops `- one@40` and `- one@30`.
- **Bound.** After a call, the length is at most `max(RECAPS, number of distinct keys in the
  batch)`. The cache cannot grow over time, because the next batch trims everything that is
  neither its own key nor among the newest `RECAPS`. The only producer of a batch is
  `app::work::lay_recaps` (`src/core/app/work.rs:268-305`). It sends at most 5 keys: 2 passes
  times 2 widths, plus 1 preview. That is below 8, so in practice the bound stays `RECAPS`. See
  new finding 1.
- **Underflow.** `goes` is true only while `over > 0`, so `over -= usize::from(goes)` cannot wrap.
- **Duplicate keys in the batch.** If the read width equals the write width, the batch holds the
  same key twice. `lay_recap` skips the second copy, and `shown.contains` protects it either way.
- **Other callers of `lay_recap`.** It has none. `lay_recap` is private, and its only caller is
  `lay_recaps`, whose only caller is `Msg::LayRecaps` (`src/core/work/msg.rs:249`). The tests
  (`work_tests.rs`, `work_queries_tests.rs`, `read_plan_tests.rs`, `tests/editor`) go through
  that message too. No path loses its eviction.
- **The new test `a_batch_keeps_the_rows_of_each_of_its_recaps`** (`src/core/work_tests.rs:236-255`):
  - It fails on the old code (`e1541cb6`), where `LayRecaps` already existed and evicted after
    each lay. The cache holds `- 0`..`- 7`. The batch `[- 0, - new]` skips `- 0`, which is already
    laid. It then lays `- new`, and `remove(0)` drops `- 0`. The first assert therefore fails.
  - It passes on the new code: `- 0` is protected, and `- 1` is the oldest key outside the batch.
    The log shows it passing (line 1420).
  - It names VIEW-4 (S81-121) and COMP-4. It gives a model and messages and reads only queries of
    that model, which is COMP-4 shape. It uses no clock, file or shared state.
- **Commit message of `77c2e26e`.** It is a commit of its own. It names the defect: a recap that a
  head shows could be pushed out by a later recap of the same batch, and the head then shows no
  rows until the next fit. It names the cause: the work pushed out the oldest rows after each
  recap that it laid. It also says that the hole was on `main` before this change. Both messages
  pass `.githooks/commit-msg`. The author is the user, and neither message has a `Co-Authored-By`
  line or names an AI tool. `Cargo.toml` did not change, which is right under ADR 0041, as round 1
  found.
- **Requirement.** A requirement already covers the behavior that the fix restores: the head shows
  the recap (WORK-11, NOTE-31), from the cache of the work (VIEW-4). No new requirement is needed.
- **Code rules.** The new function has 15 lines, uses iterators and has no nested loop. `work.rs`
  has 384 raw lines. `tests/governance/code_size.rs` counts lines of code, and it passes in the
  log.
- **Check log.** `/tmp/s4-check-287b.log` was written at 10:39, after the commit at 10:35. HEAD is
  `77c2e26e`, and the worktree is clean apart from the report file of round 1, which is not
  tracked. The log shows 4956/4956 tests passed (16 skipped), the doc tests passing, both format
  checks passing (with and without `--base 9521b4ba`), and `EXIT-CORE 0`. Its first lines show
  only "Compiling ... Finished `dev`", with no clippy line by name. I take the clippy pass from
  the brief.

## New findings

| # | Location | Severity | Rule | Finding | Suggested fix | Outcome |
|---|---|---|---|---|---|---|
| 1 | `src/core/work.rs:81-82`, `:125-127` | low | Documentation accuracy | The doc of `RECAPS` says it is the number of recaps that the model keeps. A batch with more than `RECAPS` distinct keys now keeps all of them until the next batch. No caller sends one: the most is 5. Nothing ties that limit of 5 to `RECAPS`. | Optional: add to the doc of `lay_recaps` that the batch keeps all its rows, also when it has more than `RECAPS` keys. | no change needed |
| 2 | `src/core/work_tests.rs:236-237` | low | Tests name the requirements that they verify | The test names VIEW-4 (the cache) and COMP-4. The defect that the user sees is a head with no recap rows, which is WORK-11 and NOTE-31. Naming VIEW-4 is correct for a test of the model's cache, and the tests next to it name VIEW-4 in the same way. | Optional: add WORK-11 to the comment. | no change needed |
