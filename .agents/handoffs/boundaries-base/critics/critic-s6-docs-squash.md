# Critic: S6 documents pillar squashed onto the agent pillar

Commit: `6fa8b766` on `d9685477` (branch `s6-docs-squash`, clone `/data0/tmp-s4/s6/docs-rb`),
tree `33628964`. Source: `s6-docs7-orig` = `280f6ab7..35847d5d` (54 commits).
The author's report names `6de661ee`. `6fa8b766` is its amend: the tree is the same and the
message is the same. Only the author address changed, to the gmail address of `d9685477`.

## Verdict

**Accepted.** The merge loses nothing and changes nothing on either side. All findings are low
and none is a merge defect.

## How it was checked

1. Merge integrity. I ran `git merge-tree --write-tree d9685477 35847d5d` again (tree `b33e41e7`,
   with markers). It gives the same 50 conflict files as the report: 49 content conflicts plus
   modify/delete `ui/thread.rs`. Outside these 50, the tip differs from the clean auto-merge in
   only 5 files, each one explained:
   - `s6-state.md` (the record);
   - `chat_draw_tests.rs` and `chat_draw_buttons_tests.rs`: `editor::Pass` becomes
     `read_place::Pass`, a path change only;
   - `geometry_column.rs` and `geometry_lines.rs`: `row_lines` becomes `row_texts`, an import
     only.

   The files that only the documents side changed equal `35847d5d`, except these two imports and
   the dropped `row_lines.rs`. The files that only the agent side changed equal `d9685477`, except
   the record and the agent `chat_draw_*` tests (path changes plus one rustfmt reflow in
   `chat_draw_probe_tests.rs`). The diffstat of `d9685477..tip` (527 files, +16432/-8545) matches
   the diffstat of `280f6ab7..35847d5d` (529 files, +16423/-8555), not counting the graph files.
2. Resolutions. I read each of the 49 content hunks against its three versions.
   - The row map: `row_map.rs` and `row_texts.rs` equal the agent side. The documents side
     `row_lines.rs` had the same code as `row_texts.rs`; only the doc comment differed.
   - `ui/thread.rs` stays deleted. The documents side changed only one `Pass` import in it.
   - `cmd.rs` and `cmd_order.rs`: the documents side moved the `LinkOpen` arms to
     `Cmd::Docs(docs::Cmd::Link(_)) => cmd.link_in_order()`, and that arm is present at the tip.
     The agent `Stop | Log` arm is kept.
   - `link_open.rs`: both constructors are used.
   - `driver.rs`: the agent `light` check is kept with `backup_io::Cmd::Explain`.
   - `perform.rs`, `perform_tests.rs`, `sink*.rs`, `sources*.rs` and
     `terminal_scenario_tests.rs`: the agent lines are kept with the base `*_io` paths.
   - `help_keys.rs` and `pane_click.rs`: the documents constructor or fact is joined with the
     agent constructor or fact.
   - `services.rs`: `find_io::{self, WorkerCmd}`, and `wait` binds `finder` first. The behaviour
     is the same.

   No resolution changes behaviour. The import unions are checked by clippy `-D warnings`.
3. `pillars.md`. Every statement of both group paragraphs is kept in the joined paragraph:
   - each group is a component in its own folder, names no sibling, and is held and routed by
     its pillar group (COMP-2, COMP-7);
   - the documents groups take facts in their messages and ask for the rest in their outs;
   - `Agent` holds the repository root.

   The requirement tables and the Retired lines (their IDs and reasons) are the same. EARS form is
   kept, and the paragraphs hold no requirements. The status stays `draft`, and the note of
   revision 6 records the join. I checked "naming no sibling", which is now stated for the
   documents groups too: no group file names a sibling group.
4. Baselines.
   - `.githooks/baseline-check.sh --base d9685477`: 0. No number rose.
   - Each drop is the sum of the drops of both sides from `280f6ab7`. The cross edges, split
     structs, public fields, decisions, platform, fan-out, shape and root edges match exactly.
     `graph_core_cross_edges` is 293 against a sum of 292; the graph is recomputed, not added up.
     `graph_component_cycle_cut` is 5, the agent value; the documents side did not change it.
   - `ZENDO_UPDATE_GRAPH=1 cargo nextest run -p zendo-checks app_graph`: 160 passed, and
     `git status` is clean afterwards. So the graph files match a regeneration.
5. Snapshots: `git diff d9685477 6fa8b766 -- tests/snapshots` is empty. No version bump, no
   change of `docs/book`, and no AI attribution in the diff or the message. The message passes
   `.githooks/commit-msg`.
6. Handoff records. The ranges and counts are right: pass 7 is `18eb7cb4..35847d5d` with 12
   commits, and the chain has 54. The baseline table matches the toml. The 17 names (16
   re-exported names plus `Docs`) are right, and `docs/mod.rs` equals `35847d5d`. One statement is
   not exact; see F1.
7. Full check log (`docs-rb-check.log`): the index tree is `33628964`, the same as the commit tree.
   - clippy 0;
   - nextest 5635 passed, 14 skipped, 0 failed;
   - doc tests 0;
   - fmt 0;
   - baseline 0;
   - snapshots 0.

   Run 1 failed only `doc_limits` (pillars.md) and `code_size` (services.rs), both fixed in the
   tip. No crash, and nothing was rerun to pass.

## Findings

| ID | Location | Severity | Rule | Suggested fix |
|---|---|---|---|---|
| F1 | `.agents/handoffs/boundaries-base/architecture-boundaries-plan.md` (S6 line) and `s6-state.md` ("State after pass 7"); also the "Left:" line of the commit message | low | Handoffs: a handoff states what is done, truthfully; S6: "the parent names nothing below a group" | The records say that the non-test code of the docs group names nothing below the groups, apart from `TreeView`, `conflicts_window` and `LogsMsg`. That is not quite true. `docs/msgs/find.rs` (non-test) imports `docs::navigation::find::FromCode`, which re-exports base `shared::find_io::FromCode`. `docs/plain.rs` and `docs/mod.rs` name `editing::plain::*` and `navigation::plain::*`: `EditorPlain`, `WorkPlain`, `FindPlain`, `LibraryPlain`, `TreePlain`. Fix one way or the other: import `FromCode` from `shared::find_io` and state that the `plain` modules are the faces of the groups, or list these names under "Left". |
| F2 | `docs/zendo/internals/pillars.md`, the "Retired in revision 2" line | low | Specification format ([template](docs/guides/templates/specification.md) line 74: "Retired identifiers are never reused.") | The sentence was dropped to stay under 1,000 words. AGENTS.md still holds the rule, so no requirement is lost, but the line no longer follows the template. Put the sentence back and cut 5 words elsewhere, for example "(decision D1, 2026-12-23)" to "(D1, 2026-12-23)", or "reword after the user's review" in the open point. |
| F3 | Commit message `6fa8b766`, the Modifications item "Groups" | low | Commits: the message is true and readable | "the docs group routes between them names each out of a group that the root does not take" is missing a conjunction. Change it to "the docs group routes between them and names each out of a group that the root does not take". |
| F4 | `/data0/tmp-s4/s6/docs-rb-report.txt` | info | none | The report names head `6de661ee` with the oracle address. The branch now holds the amend `6fa8b766`, which has the same tree and the gmail address. Update the report so that the next reader does not look for `6de661ee`. |

Out of scope (for the critic of pass 7): `cfg(any(test, feature = "testing"))` gates in
`core/docs` went from 8 to 25 in the chain, for the facts that only the tests read. The merge
keeps them exactly as they were. Whether they count as a `testing` hook under the S6 rules is a
question about the design of the pass, not about the merge.
