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

Passes 1–5 are on `boundaries/base` (up to `817700f9`). Passes 6–11 are not integrated. Each pass
is stacked on the one before it, and each pass fixes the findings of the critic of the pass before
it. The clones are under `/data0/tmp-s4/s6/`.

| Pass | Clone branch | Clone | Range (commits) | Head | Saved as | Critic report |
|---|---|---|---|---|---|---|
| 6 | `s6-agent6` | `agent6` | `817700f9..6c1e8dad` (7) | `6c1e8dad` | `wip/s6-agent6` | [critic-s6-agent6.md](critics/critic-s6-agent6.md), accepted |
| 7 | `s6-agent7` | `agent7` | `6c1e8dad..34843b33` (6) | `34843b33` | `wip/s6-agent7` | [critic-s6-agent7.md](critics/critic-s6-agent7.md), accepted |
| 8 | `s6-agent8` | `agent8` | `34843b33..d1cd51e6` (10) | `d1cd51e6` | `wip/s6-agent8` | [critic-s6-agent8.md](critics/critic-s6-agent8.md), accepted |
| 9 | `s6-agent9` | `agent9` | `d1cd51e6..2fd1c77e` (6) | `2fd1c77e` | `wip/s6-agent9` | [critic-s6-agent9.md](critics/critic-s6-agent9.md), accepted |
| 10 | `s6-agent10` | `agent10` | `2fd1c77e..018a2a69` (8) | `018a2a69` | `wip/s6-agent10` | `/data0/tmp-s4/critic-s6-agent10.md`, critic running at the handoff |
| 11 | `s6-agent11` | `agent11` | from `018a2a69` | `018a2a69` (no commit yet) | `wip/s6-agent11` | none, implementer running at the handoff |

The reports of the implementers of passes 8 and 9: [agent8-report.txt](critics/agent8-report.txt),
[agent9-report.txt](critics/agent9-report.txt).

State after pass 10:

- 37 names: 34 `pub use`, plus `Agent`, `Msg` and `lay`.
- Three of the four groups are landed. The sessions group is not: it raised
  `graph_core_cross_edges` by 28. The attempt is `/data0/tmp-s4/s6/agent10-sessions-wip.patch`.
- Left: the board, forks and terminal services; the board facts that only tests read; the
  `transcript_*` facts and the `view_in_test` reads.
- The goals of pass 11: land the sessions group, the three services, the board facts and the
  `transcript_*` facts.

Baselines after pass 10, against `dae773e9`:

| Number | Before | After pass 10 |
|---|---|---|
| `graph_cross_edges` | 1196 | 1195 |
| `graph_core_cross_edges` | 527 | 463 |
| `graph_platform_to_pillar` | 146 | 134 |

## Documents pillar

Nothing of it is on `boundaries/base`. The chain starts at `280f6ab7`, an older base. Each pass is
stacked on the one before it.

| Pass | Clone branch | Clone | Range (commits) | Head | Saved as | Critic report |
|---|---|---|---|---|---|---|
| 1 | `s6-docs` | `docs` | `280f6ab7..dc61c5bf` (6) | `dc61c5bf` | `wip/s6-docs` | [critic-s6-docs.md](critics/critic-s6-docs.md), accepted |
| 2 | `s6-docs2` | `docs2` | `dc61c5bf..a8175117` (5) | `a8175117` | `wip/s6-docs2` | [critic-s6-docs2.md](critics/critic-s6-docs2.md), accepted |
| 3 | `s6-docs3` | `docs3` | `a8175117..1fef107a` (11) | `1fef107a` | `wip/s6-docs3` | [critic-s6-docs3.md](critics/critic-s6-docs3.md), accepted |
| 4 | `s6-docs4` | `docs4` | `1fef107a..d4e8cac6` (7) | `d4e8cac6` | `wip/s6-docs4` | [critic-s6-docs4.md](critics/critic-s6-docs4.md), accepted |
| 5 | `s6-docs5` | `docs5` | `d4e8cac6..14b11806` (6) | `14b11806` | `wip/s6-docs5` | [critic-s6-docs5.md](critics/critic-s6-docs5.md), accepted |
| 6 | `s6-docs6` | `docs6` | `14b11806..18eb7cb4` (7) | `18eb7cb4` | `wip/s6-docs6` | [critic-s6-docs6.md](critics/critic-s6-docs6.md), accepted |
| 7 | `s6-docs7` | `docs7` | `18eb7cb4..586c4ce4` (6 so far) | `586c4ce4` | `wip/s6-docs7` | none, implementer running at the handoff |

State after pass 6:

- 20 names.
- Storage and navigation are groups. Editing is not: the editor queries name `Kept`, `Decor`,
  `Ask`, `ink::Row`, `Geometry` and `work::View` twice.
- The goals of pass 7: move that plain data to base, then form the editing group, then handle
  `EditorOut`, `EditorMsg` and `LogsMsg`.

## The saved branches

On 2026-12-25 the head of each clone was pushed to origin, without force, as `wip/s6-<clone>`.
The heads are in the column "Head" of the tables above. Agents still ran in `agent11`, `docs7`
and the critic of `agent10`, so a clone can hold newer commits than its `wip/` branch. Before you
use a branch, compare it with `git -C /data0/tmp-s4/s6/<clone> log -1`. IF the scratch disk is
gone, THEN the `wip/` branches are the only copy, and the work after their heads is lost.

## The open doc fixes of the integration

From [critics/pending-doc-fixes.md](critics/pending-doc-fixes.md). F1, N2 and F6 are done on
`boundaries/base`. Still to do:

- Reword the bodies of `9bbaa479` (docs F3), `a8175117` (docs pass 2 L2), `b859fe8b` and
  `0a7f0222` (agent pass 7 F2), `d1cd51e6` (agent pass 8 F1) and `c4d3966a` (agent pass 9 F1), so
  that each claims only what its commit does.
- Fold `1fef107a` into `3ceb6216` and `63d8ae97`, so that each commit passes the doc tests.
- The S6 line of the plan: the state of the agent pillar after passes 6–11 and of the documents
  pillar (closed, its count of names, what is left).
- A critic for the doc commits `cc3397a5` and `dae773e9` of `boundaries/base`, in the integration
  critic.
