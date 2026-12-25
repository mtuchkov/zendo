# Critic review: S6 documents pillar, pass 1 (branch s6-docs, 280f6ab7..dc61c5bf)

Clone: `/data0/tmp-s4/critic-s6-docs/src` (clean after the review; target deleted). Logs in
`/data0/tmp-s4/critic-s6-docs/`.

## Checks

| Check | Result |
|---|---|
| `cargo clippy --workspace --all-targets -- -D warnings` | pass |
| `cargo nextest run --workspace` | pass: 5526 passed, 14 skipped |
| `cargo test --doc --workspace` | pass |
| `.githooks/baseline-check.sh --base 280f6ab7` | pass. The graph baseline goes down: core_cross_edges 563→461, platform_to_pillar 151→146, root_fan_out 42→41. `graph_cross_edges` stays at 1202 |
| `.githooks/commit-msg` on all 6 messages | pass. No AI attribution, and the user is the author |
| New files: size, and unit tests only in `*_tests.rs` | pass. The largest new file is 281 lines, there are no inline tests, and `code_size` is green |
| Test changes | 0 tests added or removed. The only changed asserts are 125/125 in commit 2 and 2/2 in commit 5. Each one only switches from `writer().reader().x` to a group fact, or changes a path. No assert is weaker |
| `cfg(test)` re-exports at HEAD | none. The only `cfg(test)` items are accessors inside the pillar, used by the pillar's unit tests |
| Interface count | 81 names, confirmed by count |

## Moved values (claim 1)
These moves are verbatim apart from imports and module docs:
- `large_read`, `large_draft` (+ its tests), `backup`, `read_place` and `edit_mode`, compared line by line against the removed code.
- `editor_feed.rs` (moved out of `mod.rs`), where only the visibility goes to `pub(super)`.

No logic is lost.

## Constructors (claim 2)
- The constructors cover 11 children.
- Every constructor body uses shorthand fields, so no field can be swapped inside.
- At the call sites with arguments of the same type, the order matches the old struct literals. Checked: `editor_cursor`, `read_place`, `logs_rename`, `library_loaded`, `tree_scan`, `find_open`, `work_want_diff`, `tree_fit`.
- `PlainMsg: TryFrom<docs::Msg>` round-trips the same way the old driver did.
- `in_pass` is the old `editor_msg`/`read` wrap logic, unchanged.

## Facts (claim 3)
- The 26 facts in `editor_doc_queries.rs` and `writer_doc_facts.rs` are pure reads that pass straight through.
- `read_place_in` keeps the old order (scroll, cursor).
- `read_selection_in` passes `&[]`, as the old test did.
- `read_table_cols` uses the same rows as `common::shown`.

## Mutations: 10 planted, 8 killed

| # | Mutation | Result |
|---|---|---|
| M1 | backup `Version::valid` also accepts Bytes | killed (write_conflicts) |
| M2 | `Failure::words` of Changed returns "" | killed (large tests) |
| M3 | draft `is_over` without the sums check | killed (large_draft test) |
| M4 | `TextPlace::at` anchor Some | killed (snapshot tab_colors) |
| M5 | `tree_fit` with rows and height swapped | killed (tree_scroll) |
| M6 | fact `read_place_in` scroll 0 | killed (float) |
| M7 | `in_pass` Screen does not wrap an editor msg | **survived** |
| M8 | `Docs::mode` always Read | killed (say_flow) |
| M9 | `backup_keep` inverts `chosen` | **survived** |
| M10 | `Mode` default Write | killed (agent_env) |

Why the two survived:
- **M7:** the logic is the same as the old `fit_model::editor_msg`. No test covers sending `Written` to the note pane behind a float (FLOAT-8). This test gap existed before the branch.
- **M9:** only one unit test of the root calls `backup_keep`, with `chosen=false`. The production path of `chosen` is inside the pillar.

## Visibility plants: 3 of 3 give E0603
- `crate::core::docs::writes::Writes` in `core/ui/frame.rs`
- `zendo_core::core::docs::tabs::history::History` in `runtime/platform/exit_words.rs`
- `zendo::core::docs::large::LargeDocs` in `tests/write_mode_copies.rs`

## Findings

| # | Location | Severity | Rule | Finding | Suggested fix |
|---|---|---|---|---|---|
| F1 | `docs/views.rs:33` `Docs::writes()`. Callers: `app/cli.rs:229`, `app/conflict.rs:73`, `runtime/platform/exit_words.rs:21,116` | medium | MODEL-2/COMP-2, PILLAR-4 | A public method gives out the `Writes` model, whose type cannot be named. Production code in the root and the runtime calls model methods on it: `none_runs`, `view`, `unsaved`. This is a door into a model, and the stated pass-2 gaps do not list it. `-W unnameable_types` shows 34 more types that are reachable but cannot be named, outside the 81 names. Among them are the models `Writes`, `Peek`, `tabs::History`, `WorktreeUi` and `logs::Kept`, and the child Msgs `conflicts`/`read`/`find`/`tabs`/`writes`. Only the views and the child Msgs are named as gaps. | Give facts: `writes_none_run`, `writes_view`, `unsaved`. Add `Writes`, `Peek`, `History` and `WorktreeUi` to the pass-2 list, and record the `unnameable_types` count next to the 81. |
| F2 | `app/testing.rs`, with `Docs::large/large_view/files` and `LargeDocs::with_margin` (`pub(in crate::core)` + `cfg(feature="testing")`), used by `runtime/docs/range_read_tests.rs` | medium | plan rule "Never use a `testing` feature to reach past the interface" | Yes, `app::testing` reaches past the interface. It lifts accessors that are not in the interface out to the runtime crate, and the runtime tests drive `LargeDocs::update` directly. The gap is stated for pass 2, but the details are wrong: (a) nothing outside the pillar reaches `FileTree`, and its re-export is unused, so the interface could have 80 names; (b) the root's production code reaches `Tabs` (`Docs::tabs`, `note_tabs::tabs`: `active`, `view`, `history`), not tests through `app::testing`; (c) only `testing::notes` reaches `Library`. | Correct the gap text. Drop the `FileTree` re-export, or explain why it stays. In pass 2, replace the model accessors with docs messages and facts. |
| F3 | message of commit 9bbaa479 | low | commit-message accuracy | The message says "one test compares the debug text of the wrap in place of a pattern on the news of a child". No commit makes such a change. | Fix the message, or point to the test. |
| F4 | `msgs/read.rs:16`, `msgs/backup.rs` | low | (tests) | M7 and M9 survive (see above). FLOAT-8 has no test for write mode behind a float, a gap from before the branch. `backup_keep` is a constructor in the interface that only a test uses. | Add a FLOAT-8 test for `Written` behind a float. Leave `backup_keep` to pass 2. |

Info, not findings:
- None of the 6 commits bumps the version in `Cargo.toml`. The rest of the stack does the same.
- The root helpers `tree`, `answer`, `send`, `work_msg`, ... now take `docs::Msg` in place of the child message. They no longer narrow the type, but the behaviour is the same.

## Verdict per commit

| Commit | Verdict |
|---|---|
| 864a1e15: plain values to base | accept |
| 64bd48ac: facts of the editor | accept |
| 9bbaa479: seven children by constructors | accept, but fix the message (F3) |
| 1aedc024: editor, tree and library constructors | accept |
| 1ec72821: the interface | accept. The count is right; correct the gap text (F2) |
| dc61c5bf: close the pillar | accept. The E0603 holds; the `Writes` door (F1) goes into the pass-2 list |

Overall: behaviour is unchanged on every path the branch touches. The two medium findings are about how honestly the gaps are stated, not about regressions.
