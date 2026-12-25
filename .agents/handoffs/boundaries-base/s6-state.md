# S6 at the handoff of session 4 (2026-12-25)

Parent: [boundaries-base.md](../boundaries-base.md). The S6 plan with D-S6-1 to D-S6-4:
[critics/plan.md](critics/plan.md). The critic reports of S6: [critics/](critics/).

## Rules of S6 (the user's word of 2026-12-25)

All three pillars are closed to the compiler: each inner module is `pub(in crate::core::<pillar>)`.
The work that is left narrows each interface and groups each pillar by domain.

- Outside code (the root, the runtime, `ui`) names only types of the pillar level: the pillar,
  `Msg`, `Cmd`, `News`, `Out`, facts and view functions.
- Each pillar is grouped by functional domain. Each group is a component (COMP-1, COMP-2,
  COMP-3). The parent routes between the groups and names nothing below a group.
  - Agent: connection (`link`, `log`); conversation (inputs, hold, images, threads, chat view);
    background work (jobs, titles, processes); sessions (`cli`, `sides`, `names`, `board`).
  - Documents: navigation (library, tree, `notes_given`, find, `base_pick`, `link_open`); editing
    (writer, tabs, large, work); storage (writes, loads, moves, logs, conflicts).
- The old goal of about 30 names is dropped. The count of names is recorded as a fact only.
- No baseline number may rise. Never add a door, a `testing` hook or a `cfg(test)` re-export.
- ADR 0043 addendum: each effect has its own answer type.

## Code navigation

Done, on `boundaries/base` (`c19554fc`..`53a8797e`), 13 names.

## Agent pillar

Passes 1–11 are on `boundaries/base`. Passes 6–11 were rebased from the chain of the clones onto
`20f5f185` (first integration, 2026-12-25); the code of each commit is equal to the code of its
original commit, and only the plan records under `.agents/handoffs/` differ. The old and new
hashes are in [integrate-agent-map.txt](critics/integrate-agent-map.txt). Each pass is
stacked on the one before it, and each pass fixes the findings of the critic of the pass before
it. The clones are under `/data0/tmp-s4/s6/`.

| Pass | Clone branch | Range on `boundaries/base` (commits) | Head in the clone | Saved as | Critic report |
|---|---|---|---|---|---|
| 6 | `s6-agent6` | `20f5f185..6a6de15b` (7) | `6c1e8dad` | `wip/s6-agent6` | [critic-s6-agent6.md](critics/critic-s6-agent6.md), accepted |
| 7 | `s6-agent7` | `6a6de15b..ce31b99d` (6) | `34843b33` | `wip/s6-agent7` | [critic-s6-agent7.md](critics/critic-s6-agent7.md), accepted |
| 8 | `s6-agent8` | `ce31b99d..b801715d` (10) | `d1cd51e6` | `wip/s6-agent8` | [critic-s6-agent8.md](critics/critic-s6-agent8.md), accepted |
| 9 | `s6-agent9` | `b801715d..94b4b3ae` (6) | `2fd1c77e` | `wip/s6-agent9` | [critic-s6-agent9.md](critics/critic-s6-agent9.md), accepted |
| 10 | `s6-agent10` | `94b4b3ae..8895b4b6` (8) | `018a2a69` | `wip/s6-agent10` | [critic-s6-agent10.md](critics/critic-s6-agent10.md), accepted |
| 11 | `s6-agent11` | `8895b4b6..92d2e770` (9) | `43ef7840` | `wip/s6-agent11` | under review by its critic at this integration |

The reports of the implementers of passes 8, 9 and 11: [agent8-report.txt](critics/agent8-report.txt),
[agent9-report.txt](critics/agent9-report.txt), [agent11-report.txt](critics/agent11-report.txt).

State after pass 11:

- 30 names in `agent/mod.rs`: 27 `pub use`, plus `Agent`, `Msg` and `lay`.
- Four of four groups are landed: connection, conversation, background work and sessions. The
  agent level names nothing below the sessions group in non-test code. It still names children of
  `background_work` (below); the report of pass 11 says "nothing below a group", which overstates
  it, so the critic of pass 11 should check it.
- Left:
  - the board facts that the integration tests of `tests/chat/board.rs` wait on (`board_posts`,
    `board_history`, `board_has`, `board_taken`): the board tells no out when a post comes;
  - `transcript_rows`, `transcript_row` and `transcript_selection`, which only tests read (about
    38 sites), and the 15 `view_in_test` reads through `support::chat_view`;
  - the names below the background work group: `agent/mod.rs` re-exports
    `background_work::jobs::Out` (as `JobsOut`), `background_work::reviews::{Review, Reviews}`
    and `background_work::titles::Out` (as `TitlesOut`), and `agent/reads.rs` reads
    `background_work::jobs::Jobs`;
  - the reads of the agent group into the other groups (`Threads`, `Shown`, `Jobs`,
    `BackgroundWork`, `Conversation`);
  - `ComposerMsg` and `EditMsg`, child messages that the root names;
  - the grandchild messages that the agent tests name (`wrap_tests`), listed in the `core/agent`
    entry of `tea_components_without_alone_test` (the count is unchanged);
  - the visibility of the constructor modules (N4 of the critic of pass 10).
- The findings of the critic of pass 11 go to a pass 12, which a second integration adds.

Baselines after pass 11, against `dae773e9`; no number rose:

| Number | Before | After pass 11 |
|---|---|---|
| `graph_cross_edges` | 1196 | 1195 |
| `graph_core_cross_edges` | 527 | 453 |
| `graph_split_structs` | 55 | 53 |
| `graph_decisions_outside_owner` | 226 | 219 |
| `graph_platform_to_pillar` | 146 | 127 |
| `graph_root_fan_out` | 40 | 36 |

## Documents pillar

Passes 1–7 are on `boundaries/base` as one squashed commit on `d9685477` (the user's decision of
2026-12-25): one three-way merge of the chain (base `280f6ab7`, head `35847d5d`, 54 commits) onto
the agent passes 1–11, checked only at its tip. The original commits stay in the clones and in
the `wip/` branches. Each pass is stacked on the one before it.

| Pass | Clone branch | Clone | Range (commits) | Head | Saved as | Critic report |
|---|---|---|---|---|---|---|
| 1 | `s6-docs` | `docs` | `280f6ab7..dc61c5bf` (6) | `dc61c5bf` | `wip/s6-docs` | [critic-s6-docs.md](critics/critic-s6-docs.md), accepted |
| 2 | `s6-docs2` | `docs2` | `dc61c5bf..a8175117` (5) | `a8175117` | `wip/s6-docs2` | [critic-s6-docs2.md](critics/critic-s6-docs2.md), accepted |
| 3 | `s6-docs3` | `docs3` | `a8175117..1fef107a` (11) | `1fef107a` | `wip/s6-docs3` | [critic-s6-docs3.md](critics/critic-s6-docs3.md), accepted |
| 4 | `s6-docs4` | `docs4` | `1fef107a..d4e8cac6` (7) | `d4e8cac6` | `wip/s6-docs4` | [critic-s6-docs4.md](critics/critic-s6-docs4.md), accepted |
| 5 | `s6-docs5` | `docs5` | `d4e8cac6..14b11806` (6) | `14b11806` | `wip/s6-docs5` | [critic-s6-docs5.md](critics/critic-s6-docs5.md), accepted |
| 6 | `s6-docs6` | `docs6` | `14b11806..18eb7cb4` (7) | `18eb7cb4` | `wip/s6-docs6` | [critic-s6-docs6.md](critics/critic-s6-docs6.md), accepted |
| 7 | `s6-docs7` | `docs7` | `18eb7cb4..35847d5d` (12) | `35847d5d` | `wip/s6-docs7` | none in the clone at the squash |

State after pass 7:

- 17 names in `docs/mod.rs`: 16 `pub use`, plus `Docs`; none under `cfg(test)`.
- Three of three groups are landed: navigation, editing and storage. The non-test code of the
  docs group names nothing below the groups, but `docs/mod.rs` still re-exports `TreeView`,
  `conflicts_window` and `LogsMsg` from inside them.
- Left:
  - `LogsMsg`: a constructor would name `Loglets` in the messages of the docs and the storage
    groups (+2 `graph_cross_edges`);
  - `Geometry`: its column counts the rows that a split moves for the tests of the editor; in
    base that count is a model cell or a cross edge to the counts;
  - the `cfg(test)` accessors of `Editing` (`writer`, `work`, `large`, `large_shown`), which
    moved down one level from `Docs`.

Baselines of the squash, against `d9685477`; no number rose:

| Number | `d9685477` | Squash |
|---|---|---|
| `graph_cross_edges` | 1195 | 1189 |
| `graph_core_cross_edges` | 453 | 293 |
| `graph_split_structs` | 53 | 52 |
| `graph_public_model_fields` | 137 | 130 |
| `graph_decisions_outside_owner` | 219 | 217 |
| `graph_platform_to_pillar` | 127 | 93 |
| `graph_root_fan_out` | 36 | 28 |
| `tea_components_without_shape` | 23 | 22 |
| `tea_edges_through_the_root` | 58 | 48 |

## The S6 removal

Branch `s6-removal` in the clone `s6rm`, on `36bcd19a` (D-S6-3, D-S6-4). The report:
`/data0/tmp-s4/s6/s6rm-report.txt`.

- `dfa41362`: `graph_core_to_io` leaves `app_graph` and `tests/graph-baseline.toml` (it was 0),
  with 28 planted paths into the modules of IO that fail the build.
- The CORE-8 and CORE-1 checks of `core_source` and the spec line had gone in C6; a plant on
  `36bcd19a` confirms the guards. No number of a baseline changed.
- The fixes of its critic (`/data0/tmp-s4/critic-s6-removal.md`): `69b268ef` bans the channels
  in base and the core, the terminal queries of crossterm in the core and the disk reads of
  syntect in base; `4009bdac` makes ADR 0047 and the milestone `legacy-io-and-seam.md` name the
  build in place of the key and drops CORE-1 from three test comments.
- Left for R1: the large removal (`app_graph`, `core_update`, the rest of `core_source`,
  `pillars`, `graph_changes`).

## The saved branches

On 2026-12-25 the head of each clone was pushed to origin, without force, as `wip/s6-<clone>`.
The heads are in the columns "Head" and "Head in the clone" of the tables above; `wip/s6-agent11`
was later updated to `43ef7840`. Agents still ran in `agent11` and `docs7`, so a clone can hold
newer commits than its `wip/` branch. Before you
use a branch, compare it with `git -C /data0/tmp-s4/s6/<clone> log -1`. IF the scratch disk is
gone, THEN the `wip/` branches are the only copy, and the work after their heads is lost.

## The open doc fixes of the integration

From [critics/pending-doc-fixes.md](critics/pending-doc-fixes.md). F1, N2 and F6 are done on
`boundaries/base`. The integration of agent passes 6–11 reworded the bodies of `b859fe8b` and
`0a7f0222` (agent pass 7 F2), `d1cd51e6` (agent pass 8 F1) and `c4d3966a` (agent pass 9 F1), now
`85c93333`, `de74bc83`, `b801715d` and `ecce1130`, and wrote the state of the agent pillar after
pass 11 into the S6 line of the plan. The critic of the integration,
[critic-s6-integrate-agent.md](critics/critic-s6-integrate-agent.md), also reviewed the doc
commits `cc3397a5` and `dae773e9`; its findings are fixed in the same integration. Still to do:

- The S6 line of the plan: the agent pillar after pass 12.

The squash of the documents passes closes the other items: its body claims neither the debug text
test of `9bbaa479` nor the unchanged graph of `a8175117`, and `1fef107a` is inside it. The S6
line of the plan holds the state of the documents pillar.
