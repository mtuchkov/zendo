# Critic review: #287, round 1 (commits 2e3c7e04..944085c7)

Range: `9521b4ba..944085c7` on `refactor/work-caches-in-docs`, in four commits. `2e3c7e04` moves the
diff of the delta pane. `a5295f02` moves the base of the delta and the tree base names. `785f5c75`
adds `LayRecaps`. `944085c7` moves the recap rows and puts `Docs::work()` under `#[cfg(test)]`.

## Verdict: ACCEPT

Behavior stays the same in every path that a user can see. The new methods of the work, the tree
and the docs group take `&self` and facts and give facts, with one exception: `recap_rows`. That
exception is counted honestly and the commit message states it. I found no disguised read. Five
findings remain, none of which blocks. Finding 1 needs the user, because a number of the graph
goes up.

## Findings

| # | Location | Severity | Rule | Finding | Suggested fix | Outcome |
|---|---|---|---|---|---|---|
| 1 | `tests/graph-baseline.toml` (`graph_cross_edges` 1055 -> 1056), `src/core/docs/work_queries.rs:38` | medium | `AGENTS.md`, rule #229 of `.skills/tea-component/SKILL.md` ("no number goes up"); #287 ("no key going up") | The new pair `core::docs::Docs -> text::ink::Row (uses)` is real, because the group now names the type of the rows in its signature. But it raises a key, and no decision of the user covers it. The decisions of 2026-12-18 approve only the named rises. | Name the pair and the rise in the PR body, so that the user approves or rejects it, as the coordinator plans. The other choice is to leave the read of the rows through `Docs::work()` for a later design. That keeps 1055, and `tea_edges_past_the_parent` stays at 464. | open: needs the user |
| 2 | `src/core/docs/work_queries.rs:36-39`, `src/core/ui/read.rs:84` | low | skill step 4 ("a call that gives a part of it ... the view of a grandchild that the child forwards ... still count"); Elm guide, pattern 4 ("Not: a reference to the whole model under another name") | `Docs::recap_rows` forwards `Work::recap_rows` one to one and gives a borrow, `&[ink::Row]`, of the cache of the work. Two keys are honest: in `graph_core_cross_edges` and `graph_foreign_reads`, `Docs -> Work (reads)` takes the place of `ui::read::fn -> Work (reads)` (898 and 732 stay). The -1 of `tea_edges_past_the_parent` (464 -> 463) is honest only by name. The root still takes a part of the work's model, now through the group. The graph counts that as `ui::read::fn -> core::docs::Docs (reads)`, but other non-fact reads of `ui::read` already hold that pair, so it adds nothing that shows. | Say this in the PR body: "the read of the recap rows remains; it moved from past the parent to the parent". A real fix needs a design that gives the head of a note its rows as data of the group, which is out of scope here. | no change needed in the code; PR note |
| 3 | `src/core/docs/work_queries.rs:1-2` | low | Documentation accuracy | The module doc says that the file holds "plain answers, so that the root names no field of the view of the work". It now also holds `recap_rows`, which is no fact by its own doc comment, and `recaps_laid`, which only a test reads. | Change the module doc, for example: "... plain answers, except the rows of a recap, which the head of a note draws (`recap_rows`)". | open |
| 4 | `src/core/work/msg.rs:249-251`, `src/core/work.rs:115-126` | low | Behavior unchanged (task); AGENTS.md "Defects that the agent finds" | (a) Behavior moves a little. Suppose the cache of 8 recaps is full and a new recap of the batch evicts a recap that the batch names later. `LayRecaps` now lays that later recap again in the same fit. The old root filtered once before any lay, so the recap waited for the next fit. This is better, and no snapshot changes, but no commit message says it. (b) A latent gap is older than this change: a recap that comes earlier in the batch and is already laid can still be evicted by a later one. Its head then draws with no recap rows until the next fit. | Now that the work gets the whole batch (at most 5 keys, `RECAPS` = 8), let `LayRecaps` evict only keys that the batch does not name. Add a test with a full cache in COMP-4 shape: give the model and the message, and check `recap_rows` for each key of the batch. Mention (a) in the PR body. | open (b: handoff plan or the PR, no new ticket) |
| 5 | `src/core/app/work.rs:131-153` | low | Code (simplicity) | `delta_label` and `delta_base_of` repeat the same steps: path, `rel`, `last_visit` and `worktree_base`. Both facts are now built eagerly, so each call of `diff_key` formats the date of the visit even when the base is not `LastVisit`. This costs little, and `diff_key` runs only while the pane shows. | Optional: one helper that gives `(rel, visit, worktree)` and is used by both functions. | no change needed |

## Checks

- **Delta pane (2e3c7e04).** `Work::diff_of` gives `(d.key, d.rows)` of the same `diffed(path)`,
  and `delta_plan` maps it to the same `key` and `rows`. `Work::diffed` is now private, and its only
  callers are inside the work. The pane draws the same output.
- **Base of the delta (a5295f02).** Label, text and identity are the same in every path.
  - `LastVisit` with a visit: `(label, Some(text), stamp(&seen.hash))`.
  - `LastVisit` with no visit: "vs git HEAD (no visit saved yet)", 0.
  - Other bases: `said.base` or else the worktree name, through the same `base_text`.
  - No note: `("no note", Some(""), 0)` is split into `("no note", 0)` and
    `("no note", Some(String::new()))`.
  - `base_with_text` copies the text once, where the old caller did `str::to_string`.
  - The callbacks are gone. `Work::base_label` and `base_with_text` take `&self`, `rel`, an option
    of a tuple of facts, and an option of a text, and give a tuple of facts. They are real queries.
    `type BaseOf` is now private.
- **Base names.** `Tree::base_name(dir)` gives `Some` only for a `dir` in `git.bases` or
  `git.known`. Those are the keys of the old map `base_names`. So `docs.base_name(&dir)` is the
  same as `base_names.get(&dir)`, and it costs one lookup in place of a map built on each
  `view()`. No code, test or document names `View.base_names`, `Tree::base_names`, `LayRecap` or
  `delta_base_of` with its old type any more. The compile and the full suite pass.
- **Recaps laid (785f5c75).** `lay_recap` already skipped a laid key. So the root filter was a read
  of the model that repeated a decision of the work. The work now takes that decision on a batch
  that the root names, and `LayRecaps` is no one-to-one message. On each fit with a recap shown,
  the root sends one message where it often sent none before.
  - The message has no side effect: `Docs::update` passes it to `Work::update`, which gives no
    out.
  - The text was copied before too.
  - Which recaps are laid and when stays the same, except finding 4(a).
  - `tests/editor/document_text.rs` still checks that a key lays no recap (BUDGET-1), now through
    `Docs::recaps_laid`.
- **Recap rows (944085c7).** The rows that are drawn are the same: `recap_rows(text, width)` of the
  same work, one call deeper. No caller outside the tests uses `Docs::work()`; the tests that use
  it are `src/core/app/files_apply_tests.rs:254` and `src/core/app/base_pick_tests.rs:9`, which
  read the grandchild. That pattern is older than this change.
- **Pairs that left.** Each is real: the root function no longer names the type.
  - `ui::delta_pane::fn -> Work`
  - `app::work::fn -> tree::view::View`: the field read is gone.
  - `app::work::fn -> Work`: the `.work()` calls in `delta_base_of` and `lay_recaps` are gone.
  - `ui::read::fn -> Work`
  - `Docs -> Work (uses)` left with the getter.
  - No read hides behind a pattern, a closure or an untyped call. The arguments of the new queries
    are plain values that the root builds from its own state.
  - The counts per commit match the commit messages.
- **Tests.**
  - New and changed tests name their requirements: WORK-4/6/15, VIEW-4 (S81-121), VIEW-7, BUDGET-1,
    COMP-2/3/4, FILES-96/97.
  - Each gives a model (`Work`, `Docs` or `FileTree`) and messages, and checks queries of that
    model only (COMP-4).
  - Each test would fail to compile on the old code, because it uses `diff_of`, `base_label`,
    `LayRecaps` or `Docs::recap_rows`.
  - The test of the work's decision asserts that only the recap with no rows is laid
    (`recaps_laid` 2).
  - The tests need no clock, file or shared state.
- **Snapshots.** No file of `tests/snapshots` changed.
- **Sizes.** The raw line counts are `app/work.rs` 373, `work.rs` 369 and `docs.rs` 482.
  `tests/governance/code_size.rs` counts lines of code and passes in the log. No function grew near
  70 lines.
- **Commits.**
  - All four messages pass `.githooks/commit-msg`.
  - The author is the user.
  - No message has a `Co-Authored-By` line or names an AI tool.
  - `Cargo.toml` is unchanged, which is right under ADR 0041: a release bumps the version, not each
    commit.
- **Check log.** `/tmp/s4-check-287a.log` was written at 10:20, after the commit at 10:16. It shows
  clippy, 4955/4955 tests (16 skipped), the doc tests, and the format check with and without
  `--base 9521b4ba` passing, with `EXIT-CORE 0`.
