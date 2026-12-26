# Critic review: S6 documents pillar, pass 9 (branch s6-docs8, aecc1967..0aa2bc67)

My clone is `/data0/tmp-s4/s6/crit-docs9`. It was at 0aa2bc67 and clean at the end. My logs are in
`/data0/tmp-s4/s6/crit-docs9-logs/`:

- the full check: `full.log`, `clippy.log`, `nextest.log`, `doc.log`, `fmt.log`, `baseline.log`,
  `head.txt` and `status-after.txt`;
- the gate experiment: `gate-expB.log`;
- the mutations: `M1.log`, `M2.log` and `M34.log`.

I did not change the implementer's clone.

## Verdict

**Accept.** D1 and D2 are fixed honestly.

- The trade of D1 holds. I reproduced the measurement: `document_rows` and `written_kept_in` alone
  make the same 2+2 edges.
- The 4 facts that keep the gate read types below the group. The flow tests read those types whole.
- The plan and `s6-state` record the trade for the user, and they correct the old reason.
- No baseline number rose. The pass adds no door, no `testing` hook and no `cfg(test)`
  re-export.
- I found two nits, and neither one blocks.

## Gates

| Check | Result |
|---|---|
| Full check of common.md on 0aa2bc67 | clippy=0. nextest=0: 5636 run, 5636 passed, 14 skipped. doc=0. fmt (1.100.1)=0. The tree was clean before and after |
| `.githooks/baseline-check.sh --base 36bcd19a` | 0. No number of the 5 baselines is above the base, and no named exception is new. Pass 9 does not change any `tests/*-baseline.toml` |
| Snapshots, `docs/book`, `Cargo.toml` | not changed |
| Commit messages (3) | all pass `.githooks/commit-msg`. The author is the user. There is no AI attribution and no Co-Authored-By line |
| Copy of `critics/critic-s6-docs8.md` | byte-equal to `/data0/tmp-s4/s6/critic-s6-docs8.md` |
| Graph regeneration | in 40e44c5d. The new edges go only to `shared`: `Writer -> latest::Ticket` and `Editing -> edit_mode::Say`. These are the types of the facts that are now plain. They are not cross edges |

## D1 and D2

- **D1: fixed, with a trade recorded.**
  - `docs/editor_doc_queries.rs` now holds 18 plain `pub fn` facts. It is no longer gated.
  - `Docs::recaps_laid` and `Editing::recaps_laid` are plain again, as `Docs::recaps_laid` was at
    280f6ab7.
  - The leaf gates under these facts are gone: `Document::renders/live_renders`,
    `Writer::renders/geometries/float_number/live_renders/annotations_asked`,
    `Seen::float_number`, `Reader::cursor_y/table_cols`, `Work::recaps_laid` and the writer's
    `doc_facts` module.
  - 4 facts stay gated: `read_rows`, `document_rows`, `document_kept` and `written_kept_in`
    (18 + 4 = the 22 facts of pass 8). Each level has one gated module: `docs/editor_doc_rows.rs`,
    `editing/editor_doc_rows.rs` and `editing/editor/writer_doc_rows.rs`. The bodies moved
    verbatim.
- **D2: fixed.**
  - `assert_eq!(d.spare_wanted(), None, "the editor took the room")` is back.
  - Critic 8's M1 now fails the core test of the group (my M1).

### Reproduced measurement (trade of D1)

The experiment keeps only `read_rows` and `document_kept` gated, at every level, and removes the
3 module gates.

- `the_numbers_of_the_graph_of_the_app_only_go_down` fails with `graph_cross_edges` 1189→1191
  and `graph_core_cross_edges` 281→283.
- The new edges are these:
  - `editing/editor_doc_rows.rs:29` `Editing → text::markdown::kept::Kept`;
  - `editor_doc_rows.rs:30` `Docs → Kept`;
  - `editing/editor_doc_rows.rs:23` `Editing → editor::geometry::Geometry`;
  - `editor_doc_rows.rs:24` `Docs → Geometry`.
- Lines 23/24 are `document_rows`, and lines 29/30 are `written_kept_in`.
- This is the same +2/+2 that critic 8 saw with all gates removed. The graph counts each pair
  once, so the gate is needed on all 4 facts, not on 2. The implementer's claim is correct.

### Whether plain answers would work

- `read_rows` has 2 readers in `tests/common/mod.rs`. One is `shown()`, which returns
  `Rc<docs::Geometry>`. `shown(` has 152 call sites under `tests/`.
- `document_kept` has 18 reads in 6 files, and they call methods of `Kept`.
- A plain answer would rewrite those assertions, not only their paths. So the reason is honest.
- The cost of the trade: the gate also hides 4 real reads of child types from the graph, because
  the graph check skips `any(test, feature = "testing")` items. The plan says this is a trade
  for the user, as `LogsMsg` is.

## The `testing` gates in `core/docs`

`git grep -c 'cfg(any(test, feature = "testing"))'` gives these counts:

| Revision | Count | Claimed |
|---|---|---|
| 280f6ab7 | 8 | 8 |
| 36bcd19a | 25 | none (critic 8 said 25) |
| aecc1967 | 20 | 20 |
| 0aa2bc67 | 7 | 7 |

My judgement of each of the 7 gates at 0aa2bc67:

| Place | Judgement |
|---|---|
| `views.rs:3` (the gated `use` of `Editing`), `views.rs:64` `Docs::with_large_margin`, `editing.rs:55` `Editing::with_large_margin`, `large/registry.rs:101` `LargeDocs::with_margin` | Not new. At 280f6ab7 it was the same constructor chain (`registry.rs:101`, `views.rs:4/6/15`). Each item is `pub(in crate::core)`, so nothing is visible outside the crate. The runtime reaches it through the existing `app::testing::docs_with_large_margin` |
| `docs/mod.rs:118` (`mod editor_doc_rows`), `editing.rs:18` (`mod editor_doc_rows`), `editor/writer_read_facts.rs:104` (`mod doc_rows`) | These are the 4 facts that read `Kept`/`Geometry`. They existed before pass 1 as reads through the plain `Docs::writer()`. Here they are test-only facts that outside code can see, which is the S6 `testing` hook. The gate is the measured trade above, and the plan records it for the user's final review. They are not new in pass 9: pass 9 narrows the 20 gates of pass 8 to these 3. I accept them as the recorded trade |

## `spare_wanted` (new `cfg(test)` facts)

- `Editing::spare_wanted` is `pub(in crate::core::docs)`, and `Docs::spare_wanted` is
  `pub(in crate::core)`. Each sits in a `#[cfg(test)] impl` block.
- Only the core can see them. Their one reader is `docs/mod_tests.rs:1677`.
- They are not a door. They return a plain `Option<usize>` from `Editor::spare_wanted`, which is
  an existing plain method of `zendo-base`. They are not a re-export, and they raise no baseline.
  The graph check skips `cfg(test)`.

## Findings

| Id | Location | Severity | Rule | What | Fix |
|---|---|---|---|---|---|
| N1 | `crates/zendo-core/src/core/docs/mod_tests.rs:1677` | nit | test strength | The restored assert has no precondition. If `spare_wanted` always returned `None`, the test would still pass (my M2 survives). The routing is covered (M1 is killed), and the `Cmd::Spare` out shows that the editor wanted room. Only the fact itself is unchecked | Before the news, add `assert!(d.spare_wanted().is_some(), "the editor wants room")` |
| N2 | `crates/zendo-core/src/core/docs/editor_queries.rs:206` | nit | narrowest visibility | `Docs::spare_wanted` is `pub(in crate::core)`, but only the docs unit tests read it. The `large_*` facts need `crate::core` because the root `app/` tests read them. This fact does not | Use `pub(in crate::core::docs)` |

## Mutations (4 planted, 3 killed, 1 survived)

Each mutation was reverted with `git checkout HEAD -- <literal path>`. `git status --short` was
empty at the end.

| # | Mutation | Filter | Result |
|---|---|---|---|
| M1 | `docs/mod.rs` `news`: `News::Editor(editing::editor::News::Spare(_)) => Vec::new()` (critic 8's M1) | zendo-core: go_through_the_group, spare, room | killed by `core::docs::tests::the_commands_and_the_news_of_the_editor_go_through_the_group` ("the editor took the room") |
| M2 | `editing/editor_queries.rs:227` `Editing::spare_wanted` → `None` | same | **survived** (5 passed): N1 |
| M3 | `editor/writer_doc_rows.rs` `written_kept_in`: `.filter(\|_\| false)` (a moved gated fact) | zendo: annotations, decoration | killed (2): `decoration::the_highlight_moves_nothing`, `annotations::write_mode_shows_no_annotation` |
| M4 | `editor/writer_doc_facts.rs` `read_cursor_y` → `self.reader().scroll()` (a fact that is now plain) | zendo: the_cursor_row_keeps_its_words | killed: `write_keys::the_cursor_row_keeps_its_words` ("down goes to the next row of the paragraph") |

M3 and M4 ran in one build. Their readers do not overlap (`git grep`): `written_kept_in` is read
only in `annotations.rs`/`decoration.rs`, and `read_cursor_y` only in `write_keys.rs`. So each
kill belongs to one mutation.

## Evidence

- Full check: `crit-docs9-logs/full.log` (all 0) and `nextest.log` (Summary 5636 passed).
- Gate experiment: `crit-docs9-logs/gate-expB.log`, lines 230-256 (panic text with the 4 new
  edges).
- Fact counts: `docs/editor_doc_queries.rs` 18 `pub fn` and `docs/editor_doc_rows.rs` 4, against
  22 at aecc1967.
- Readers: `git grep '\.read_rows(\|\.document_rows(\|\.written_kept_in('` and
  `git grep -c '\.document_kept('` over `tests src crates/zendo-runtime crates/zendo-test-support`.
- No test failed in the full check. I saw no SIGSEGV and no rustc crash.
- I deleted the target dir `/data0/tmp-s4/s6/crit-docs9-target` at the end.
