# S6 at the handoff of session 4 (2026-12-25, R1 and the end of the graph on 2026-12-26)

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

Passes 1–13 are on `boundaries/base`. Passes 6–11 were rebased from the chain of the clones onto
`20f5f185` (first integration, 2026-12-25); the code of each commit is equal to the code of its
original commit, and only the plan records under `.agents/handoffs/` differ. Passes 12–13 are one
squashed commit, `26ed714d`, on the documents squash `36bcd19a` (second integration, 2026-12-25):
one three-way merge of `d9685477..25c36bc5` (10 commits), checked only at its tip. The old and new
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
| 11 | `s6-agent11` | `8895b4b6..92d2e770` (9) | `43ef7840` | `wip/s6-agent11` | `/data0/tmp-s4/s6/critic-s6-agent11.md`, accepted |
| 12 | `s6-agent12` | in `26ed714d`, from `d9685477..1750febf` (6) | `1750febf` | `wip/s6-agent12` | [critic-s6-agent12.md](critics/critic-s6-agent12.md), accepted |
| 13 | `s6-agent12` | in `26ed714d`, from `1750febf..25c36bc5` (4) | `25c36bc5` | `wip/s6-agent12` | [critic-s6-agent13.md](critics/critic-s6-agent13.md), accepted |

The reports of the implementers of passes 8, 9 and 11: [agent8-report.txt](critics/agent8-report.txt),
[agent9-report.txt](critics/agent9-report.txt), [agent11-report.txt](critics/agent11-report.txt).
The reports of passes 12 and 13: `/data0/tmp-s4/s6/agent12-report.txt` and
`/data0/tmp-s4/s6/agent13-report.txt`.

State after pass 13:

- 22 names in `agent/mod.rs`, as after pass 12.
- Fixed: L1 to L4 and N1 to N4 of the critic of pass 12. Tests pin the review of a recap
  (WORK-13), the throwaway title turn (FLOAT-19) and the cursor move of `edit_move` (TEXT-1,
  HISTORY-5); the mutations m1, m3 and m6 fail by an assert.
- Gone: the facts `has_no_job` and `auto_recaps`, which only tests read, with the chain below them
  (`BackgroundWork::auto_recaps`, `Jobs::auto_recaps`, `Recaps::auto_on`).
- `CONTINUE` is a private constant of the root, in `app/events_said.rs`, its only reader; base no
  longer holds it.
- `JobsOut` in base has no `Ended`, `Prompt` or `Do`, and `JobsCmd` is gone: `jobs::Out` and
  `jobs::Cmd` are types of the jobs again (`jobs/said.rs`), and `Up(JobsOut)` carries only what
  goes on to the root. The end of a job no longer reaches the root as an out that it ignored.
- N5 is kept: `ComposerMsg` and `EditMsg` stay for the key of the date selector and the typed
  char. The dates in `core::shared` gave `graph_cross_edges` 1195 -> 1191 but
  `graph_top_cycle_cut` 23 -> 28 (`text` would name `core` while `core` names `text`); the dates
  in `text` give +2 `graph_cross_edges`. The patch is kept in
  `/data0/tmp-s4/s6/agent13c-n5-dropped.patch`.
- Pass 12 is reviewed (critic of pass 12, accepted with low findings, all fixed in pass 13). The
  critic of pass 13 accepted it with one low finding, H1 (this record).
- Left: as after pass 12, without `has_no_job` and `auto_recaps`.

State after pass 12 (before pass 13):

- 22 names in `agent/mod.rs`: 19 `pub use`, plus `Agent`, `Msg` and `lay`.
- Fixed: L1, L2, N-a, N-b and N-c of the critic of pass 11, and N4 of the critic of pass 10.
  `TermKey` (L1) carries the key of a slot as `Mouse` carries a click; the sessions name no type
  of keys through it, but the terminals still depend on `keys`, so it removes no dependency.
- `agent/out.rs` named `background_work::{jobs, titles}` for `Out::Jobs` and `Out::Titles` (F1a
  of the integration critic): `695c161b` made these outs base types, and the site is gone.
- Gone from the interface: `JobsOut`, `TitlesOut`, `ProcessesOut`, `Review`, `Reviews`,
  `AT_ROWS`, `shown_chip`, `CONTINUE` and `Agent::jobs`. The root builds the messages of the chat
  input through 29 constructors of the agent `Msg` (`agent/input_msgs.rs`).
- In non-test code the agent level names nothing below a group but the four functions of
  `conversation::lay`.
- Left:
  - the board facts that `tests/chat/board.rs` waits on (`board_posts`, `board_history`,
    `board_has`, `board_taken`): the board tells no out for a post, and no out, command or view
    gives the same thing;
  - `transcript_rows`, `transcript_row` and `transcript_selection` (about 38 sites) and the 15
    `view_in_test` reads: they read the rows of the last fit and the internals of the chat view,
    which no view function gives;
  - `ComposerMsg` and `EditMsg` for the key of the date selector and the typed char: a
    constructor would name `DateKey` and `DateFormat` of `text` in the agent `Msg`, two new pairs
    of `graph_cross_edges`;
  - `Thread`, `Threads` and `lay`, through which the root reads the threads and lays the rows;
  - `has_no_job` and `auto_recaps`, facts that only tests read;
  - the reads of the agent group into the other groups (`Threads`, `Shown`, `BackgroundWork`,
    `Conversation`), the grandchild messages of `wrap_tests`, and `agent/out.rs:4`, which names
    `app::Outgoing` of the root.

State after pass 11 (before pass 12):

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
    and `background_work::titles::Out` (as `TitlesOut`), `agent/reads.rs` reads
    `background_work::jobs::Jobs`, and `agent/out.rs` names `background_work::{jobs, titles}`
    for `Out::Jobs` and `Out::Titles` (F1a of the integration critic);
  - the reads of the agent group into the other groups (`Threads`, `Shown`, `Jobs`,
    `BackgroundWork`, `Conversation`);
  - `ComposerMsg` and `EditMsg`, child messages that the root names;
  - the grandchild messages that the agent tests name (`wrap_tests`), listed in the `core/agent`
    entry of `tea_components_without_alone_test` (the count is unchanged);
  - the visibility of the constructor modules (N4 of the critic of pass 10).
- The findings of the critic of pass 11 go to a pass 12, which a second integration adds.

Baselines of the agent passes alone, against `dae773e9`; no number rose. Pass 13 changes no
number:

| Number | Before | After pass 11 | After pass 12 | After pass 13 |
|---|---|---|---|---|
| `graph_cross_edges` | 1196 | 1195 | 1195 | 1195 |
| `graph_core_cross_edges` | 527 | 453 | 422 | 422 |
| `graph_split_structs` | 55 | 53 | 53 | 53 |
| `graph_decisions_outside_owner` | 226 | 219 | 219 | 219 |
| `graph_platform_to_pillar` | 146 | 127 | 126 | 126 |
| `graph_root_fan_out` | 40 | 36 | 32 | 32 |

On `boundaries/base` the squash of passes 12–13 sits on the documents squash. Against
`36bcd19a`: `graph_core_cross_edges` 293 -> 262, `graph_platform_to_pillar` 93 -> 92,
`graph_root_fan_out` 28 -> 24; the falls equal those of the two passes on `d9685477`.

## Documents pillar

Passes 1–7 are on `boundaries/base` as one squashed commit on `d9685477` (the user's decision of
2026-12-25): one three-way merge of the chain (base `280f6ab7`, head `35847d5d`, 54 commits) onto
the agent passes 1–11, checked only at its tip. The original commits stay in the clones and in
the `wip/` branches. Each pass is stacked on the one before it. The critic of the squash accepted
it ([critic-s6-docs-squash.md](critics/critic-s6-docs-squash.md)); the squash was made again only
for one word of its message, as `36bcd19a` (the same tree as `6fa8b766`). Passes 8–10 are on
`boundaries/base` as one squashed commit, `3e16bfcc` on the S6 removal `3b1fde36` (the second
integration, 2026-12-25): one three-way merge of `36bcd19a..ea39b20c` (14 commits), checked only
at the tip.

| Pass | Clone branch | Clone | Range (commits) | Head | Saved as | Critic report |
|---|---|---|---|---|---|---|
| 1 | `s6-docs` | `docs` | `280f6ab7..dc61c5bf` (6) | `dc61c5bf` | `wip/s6-docs` | [critic-s6-docs.md](critics/critic-s6-docs.md), accepted |
| 2 | `s6-docs2` | `docs2` | `dc61c5bf..a8175117` (5) | `a8175117` | `wip/s6-docs2` | [critic-s6-docs2.md](critics/critic-s6-docs2.md), accepted |
| 3 | `s6-docs3` | `docs3` | `a8175117..1fef107a` (11) | `1fef107a` | `wip/s6-docs3` | [critic-s6-docs3.md](critics/critic-s6-docs3.md), accepted |
| 4 | `s6-docs4` | `docs4` | `1fef107a..d4e8cac6` (7) | `d4e8cac6` | `wip/s6-docs4` | [critic-s6-docs4.md](critics/critic-s6-docs4.md), accepted |
| 5 | `s6-docs5` | `docs5` | `d4e8cac6..14b11806` (6) | `14b11806` | `wip/s6-docs5` | [critic-s6-docs5.md](critics/critic-s6-docs5.md), accepted |
| 6 | `s6-docs6` | `docs6` | `14b11806..18eb7cb4` (7) | `18eb7cb4` | `wip/s6-docs6` | [critic-s6-docs6.md](critics/critic-s6-docs6.md), accepted |
| 7 | `s6-docs7` | `docs7` | `18eb7cb4..35847d5d` (12) | `35847d5d` | `wip/s6-docs7` | [critic-s6-docs7.md](critics/critic-s6-docs7.md), accepted |
| 8 | `s6-docs8` | `docs8` | in `3e16bfcc`, from `36bcd19a..aecc1967` (10) | `aecc1967` | `wip/s6-docs8b` | [critic-s6-docs8.md](critics/critic-s6-docs8.md), accepted |
| 9 | `s6-docs8` | `docs8` | in `3e16bfcc`, from `aecc1967..0aa2bc67` (3) | `0aa2bc67` | `wip/s6-docs9` | [critic-s6-docs9.md](critics/critic-s6-docs9.md), accepted |
| 10 | `s6-docs8` | `docs8` | in `3e16bfcc`, from `0aa2bc67..ea39b20c` (1) | `ea39b20c` | `wip/s6-docs9` | none of its own: it fixes N1 and N2 of the critic of pass 9 |

State after pass 7, as the squash recorded it: 17 names in `docs/mod.rs`; the non-test code of
the docs group names nothing below the groups but `TreeView`, `conflicts_window` and `LogsMsg`.
That held for editing only: the docs group also named `navigation::find::FromCode`, the `plain`
modules of two groups, `navigation::{find, library}` and `storage::logs` (critic of pass 7, I2;
critic of the squash, F1).

State after pass 8:

- 15 names in `docs/mod.rs`: 14 `pub use`, plus `Docs`; none under `cfg(test)`. Gone:
  `TreeView` (the view of the tree is base data, `tree_view::TreeView`) and `conflicts_window`
  (`backup::window` in base).
- The non-test code of the docs group names below the groups only `storage::logs` (for
  `LogsMsg`) and `navigation::{find, library}` (the types of `library_view` and `find_view`).
  Each group gives its plain messages as its own faces.
- No test outside the editing group reads a model of its children; the accessors `writer`,
  `work`, `large`, `large_shown` of `Editing` and `writer`, `work`, `large`, `large_view` of
  `Docs` are gone.
- The `testing` feature builds 20 places of the pillar (8 before pass 1, 25 at the squash); 7
  after pass 9.
- Left:
  - `LogsMsg`: a constructor would name `Loglets` in the messages of the docs and the storage
    groups (+2 `graph_cross_edges`, a trade for the user);
  - `Geometry`: its move puts the thread-local split counter of its tests in base (a model cell)
    or adds an edge to the counts;
  - `library::View` and `find::View`: they borrow the models and hold core types (`FilePrompt`,
    `FindMode`), so they are no base data yet;
  - 22 facts of the editor in front, `recaps_laid` and `with_large_margin` under `testing`: the
    flow tests of the root and of the runtime read them, and no message, out or fact of the
    program gives them. A plain fact raises `graph_cross_edges` only where it names `Kept` or
    `Geometry` (critic of pass 8, D1).

State after pass 9:

- 18 facts of the editor in front and `recaps_laid` are plain pillar facts; the gates of the leaf
  methods under them are gone.
- The `testing` feature builds 7 places of the pillar: `with_large_margin` (4) and the modules
  of `read_rows`, `document_rows`, `document_kept` and `written_kept_in` (3).
- The core test of the group's routing of the room asserts again that the editor took it
  (`cfg(test)` fact `spare_wanted`).
- Left, a trade for the user: the four facts that name `Kept` or `Geometry` stay under
  `testing`. As plain facts they add `Docs -> Kept`, `Docs -> Geometry`, `Editing -> Kept` and
  `Editing -> Geometry` (+2 `graph_cross_edges`, +2 `graph_core_cross_edges`); plain answers in
  their place change more than the paths of the flow tests, which read the blocks and the rows
  whole.

State after pass 10:

- The core test of the group's routing asserts the room that the editor wants before the news
  (`spare_wanted() == Some(bytes)`, N1) and none after it; `Docs::spare_wanted` is
  `pub(in crate::core::docs)`, the narrowest visibility that compiles (N2). No number changes.
- For the review of the user (D1 of the critic of pass 8): the four facts `read_rows`,
  `document_rows`, `document_kept` and `written_kept_in` stay under `testing`, each in a module of
  its own. The choices: keep the gates; make them plain facts (+2 `graph_cross_edges`, +2
  `graph_core_cross_edges`); or give plain answers and rewrite the flow tests that read the blocks
  and the rows whole. The critic of pass 9 accepted the gates as this recorded trade.

Baselines of the squash, against `d9685477`; no number rose (pass 8, against `36bcd19a`:
`graph_core_cross_edges` 293 -> 281, `graph_root_fan_out` 28 -> 26):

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

The squash of passes 8–10 (`3e16bfcc`), against `232afa14`: `graph_core_cross_edges` 262 -> 250,
`graph_root_fan_out` 24 -> 22, measured on the merged code; no other number changed, none rose.

## The S6 removal

Branch `s6-removal` in the clone `s6rm`, on `36bcd19a` (D-S6-3, D-S6-4), saved as `wip/s6-removal`
(`780b1ed2`). On `boundaries/base` as one squashed commit, `3b1fde36` on `232afa14`: one three-way
merge of `36bcd19a..780b1ed2` (7 commits), checked at the tip of the second integration. The
reports: `/data0/tmp-s4/s6/s6rm-report.txt`, `s6rm2-report.txt`, `s6rm3-report.txt`.

- `dfa41362`: `graph_core_to_io` leaves `app_graph` and `tests/graph-baseline.toml` (it was 0),
  with 28 planted paths into the modules of IO that fail the build.
- The CORE-8 and CORE-1 checks of `core_source` and the spec line had gone in C6; a plant on
  `36bcd19a` confirms the guards. No number of a baseline changed.
- The fixes of its critic ([critic-s6-removal.md](critics/critic-s6-removal.md)): `69b268ef` bans the channels
  in base and the core, the terminal queries of crossterm in the core and the disk reads of
  syntect in base; `4009bdac` makes ADR 0047 and the milestone `legacy-io-and-seam.md` name the
  build in place of the key and drops CORE-1 from three test comments.
- The fixes of the critic of the fixes ([critic-s6rm-fix.md](critics/critic-s6rm-fix.md), N1–N4):
  `e620efe2` bans three syntect reads of the disk in base (`find_syntax_for_file`,
  `discover_theme_paths`, `HighlightFile::new`) and three crossterm reads of the environment in
  the core (`available_color_count`, `Colored::ansi_color_disabled` and its memoized form), each
  with a plant, and gives the entries a reason that fits. Known gap: the `Display` of `Colored`
  reads `NO_COLOR`, which no ban of a method covers; `std::sync::mpmc` is unstable, so the build
  fails it.
- N5 of the third critic ([critic-s6rm3.md](critics/critic-s6rm3.md)): `780b1ed2` bans
  `syntect::dumps::dump_to_file` and `dump_to_uncompressed_file` in base, which the feature
  `parsing` builds through `dump-create`, with a plant (`SYNTECT_BANS` 7 -> 9). This fix has no
  critic of its own; the critic of the integration reviews it.
- Baselines of the squash, against `232afa14`: only the line of `graph_core_to_io` (0) left.
- Left for R1: the large removal (`app_graph`, `core_update`, the rest of `core_source`,
  `pillars`, `graph_changes`).

## P1, the platform crate

Branch `p1-platform` in the clone `p1`, on `36bcd19a`, plan revision 3
([critics/p1-plan.md](critics/p1-plan.md)), saved as `wip/p1-platform-3` (`e32a71fa`). On
`boundaries/base` as one squashed commit, `5b5286b8` on `f9f299dd` (the third integration,
2026-12-26): one three-way merge of `36bcd19a..e32a71fa` (33 commits), checked only at the tip.
The reports: `/data0/tmp-s4/s6/p1a-report.txt` to `p1f-report.txt` and
`integrate-p1-report.txt`.

| Part | Plan commits | Critic report |
|---|---|---|
| A | 0–5 | [critic-p1a.md](critics/critic-p1a.md), accepted (F1–F4 fixed in part B) |
| B | 6–10 | [critic-p1b.md](critics/critic-p1b.md), accepted (P1 fixed in part D) |
| C | 11–15 | [critic-p1c.md](critics/critic-p1c.md), accepted (F1, F3 fixed in part D; F2, the `DerefMut` of the engine, dropped in `a78a3cf7`) |
| D | 16–21 | [critic-p1d.md](critics/critic-p1d.md), changes requested (F1–F7, fixed) |
| D fixes | F1–F7 | [critic-p1f.md](critics/critic-p1f.md), changes requested (N1, N2, fixed) |
| D fixes 2 | N1, N2 | [critic-p1g.md](critics/critic-p1g.md), accepted, L1 and L2 low (to the review of the user) |

State after P1:

- The crate `crates/zendo-platform` depends on `zendo-base` only (`MAY_USE`) and holds
  `runtime::platform` and `atomic`, which the runtime re-exports by name. Its groups:
  `event_loop`, `inbound`, `outbound`, `files`. PILLAR-18 (new, pillars.md revision 7, draft)
  and its test hold the rule; a planted path into the core or a pillar fails with E0433.
- The runtime root holds the driver, the router (`perform` and its keys), the services, the sink
  behind the platform `Outlet`, the starter of the sources and the binding: `Engine` owns the
  `App`, implements `Program` and keeps `Deref` only.
- The loop, the executor, the lane, the writer and the gate are generic over `Route`; the sources
  over `Start` and `Knows`. `tree_git`, `disk_look` and the other document helpers are in
  `runtime/docs`, `terminal_sound` in `runtime/media`; `line_scan` is deleted.
- Platform -> `core::app`/`ui` 0, -> the runtime root 0, -> libraries 18 (base 14, `atomic` 4).
- Decisions D-A1..D-A5, D-B1..D-B5, D-C1..D-C19 and D-D1..D-D10 of the reports, auto-approved for
  the final review of the user; the open items are in
  [review-of-the-user.md](review-of-the-user.md).
- The squash keeps both sides: `exit_tests` reads the mode as the documents passes do
  (`writing()`) with the `run` helper of P1; pillars.md keeps "Retired identifiers are never
  reused." of the documents passes, the open point on `screen`, `machine` and `media` drops five
  words that said the same thing again, so the document stays at 1,000 words, and the retired
  line holds each range on one line.

Baselines of the squash, against `f9f299dd`; no number rose:

| Number | `f9f299dd` | `5b5286b8` |
|---|---|---|
| `graph_platform_to_pillar` | 92 | 0 (strict line kept, D-S6-3) |
| `graph_cross_edges` | 1189 | 1179 |
| `graph_top_cycle_cut` | 23 | 22 |
| `governance_exceptions` | 85 | 84 |

## R1, the ratchets to zero

Plan revision 4 ([critics/r1-plan.md](critics/r1-plan.md); plan critics
[critic-r1-plan.md](critics/critic-r1-plan.md), [-2](critics/critic-r1-plan2.md),
[-3](critics/critic-r1-plan3.md)). On `boundaries/base` as five code commits on `172b1108` (the
fourth integration, 2026-12-26), checked only at the tip:

| Commit | Parts | Source |
|---|---|---|
| `a62dcbb4` | A–F: parts 1, 3.1, 3.2, 4–10 and the fixes of their reviews | `r1j` (squash of `r1comb`: parts A–D, F with their fix chains) |
| `55ea7219` | E: parts 2.1–2.5, 3.3, 3.4 | `r1j` (squash of `r1e`) |
| `38d586b7` | G: parts 0, 11.1, 11.2 | `r1j` (squash of `r1g`) |
| `ca832bf6` | H: 11.3, the compiler forms, the text checks of the core dropped, ADR 0050 | squash of `r1j-h3` `38d586b7..aac5b3e1` (15 commits) |
| `0a319e26` | K: the debt items moved to their owners (the Elm debt test) | squash of `r1k` `938dd936..ce296c2d` (10 commits), graph regenerated |

The critics of each part:

| Part | Critic reports |
|---|---|
| A (part 1) | [critic-r1a](critics/critic-r1a.md), fixes [r1afix](critics/critic-r1afix.md), [2](critics/critic-r1afix2.md), [3](critics/critic-r1afix3.md), [4](critics/critic-r1afix4.md), wrap-up [5](critics/critic-r1afix5.md) (approved) |
| B (part 4) | [critic-r1b](critics/critic-r1b.md), [r1bfix](critics/critic-r1bfix.md) (accepted) |
| C (part 5) | [critic-r1c](critics/critic-r1c.md), [cfix](critics/critic-r1cfix.md), [cfix2](critics/critic-r1cfix2.md), [cfix3](critics/critic-r1cfix3.md) (approved) |
| D (parts 6–7) | [critic-r1d](critics/critic-r1d.md); its fixes reviewed with part F |
| E (parts 2, 3.3, 3.4) | [critic-r1e](critics/critic-r1e.md), [e2](critics/critic-r1e2.md), [e3](critics/critic-r1e3.md) (approved) |
| F (parts 8–10) | [critic-r1f](critics/critic-r1f.md), [f2](critics/critic-r1f2.md), [f3](critics/critic-r1f3.md), [f4](critics/critic-r1f4.md), wrap-up [f5](critics/critic-r1f5.md) (its findings carried into part H) |
| G (parts 0, 11.1, 11.2, the gate draft) | [critic-r1g](critics/critic-r1g.md), [g2](critics/critic-r1g2.md), [g3](critics/critic-r1g3.md), [g4](critics/critic-r1g4.md) (approved) |
| The join of A–G | [critic-r1j](critics/critic-r1j.md) (approved, #1 low) |
| H (11.3, 12a, H3) | [critic-r1h1](critics/critic-r1h1.md), [h2](critics/critic-r1h2.md), [h2b](critics/critic-r1h2b.md), [h3](critics/critic-r1h3.md), [h4](critics/critic-r1h4.md), H3 [h6](critics/critic-r1h6.md) (accepted, four low findings) |
| K (the debt moves) | [critic-r1k](critics/critic-r1k.md) (round 1: M1 medium, L2–L4, fixed in round 2), [critic-r1k2](critics/critic-r1k2.md) (round 2: accepted, four low, fixed in round 3), [critic-r1k3](critics/critic-r1k3.md) (round 3, the fixes only, D-O8: accepted, no finding; part K closed at `ce296c2d`) |
| The integration | [critic-int-r1](critics/critic-int-r1.md) (accepted; F1 medium and F2–F4 low, fixed in the rebuilt docs commit) |

Numbers against `172b1108` (no number rose):

| Number | `172b1108` | R1 tip |
|---|---|---|
| `graph_decisions_outside_owner` | 217 | 114: debt 0, coordination 114 (the Elm debt test, [critics/r1k-classes.md](critics/r1k-classes.md)) |
| `tea_components_without_shape` | 22 | 8 (D-RB1: no draw reads them) |
| `parent_doors` | 24 | 0, strict |
| `model_cells` | 2 | 0, strict |
| `frame_reads` | 3 | 0, strict |
| `graph_cross_edges` | 1179 | 1167 |
| `graph_core_cross_edges` | 250 | 241 |
| `graph_public_model_fields` | 130 | 129 |
| `governance_exceptions` | 84 | 81 |

State after R1:

- The steering of the user of 2026-12-26: the compiler holds the rules of the core (visibility, the
  crates, the clippy files, the type pins), the graph of the app and review hold the rest, and no
  text check of a rule of the core is written. ADR 0050 "The compiler holds the rules of the core"
  (draft) gives each rule its class, its compiler form and its known limits (L1–L27 of
  [critics/r1h-user-items.txt](critics/r1h-user-items.txt)). About 6,000 lines of text checks
  went in part H.
- `graph_decisions_outside_owner` does not reach 0 and stays a full count (D-O2): its 114 items are
  coordination of the root by the Elm debt test of the user; the debt count is 0.
- *Superseded by part B (`01dc207a`, D-O10), see "A, C and B" below:* the removal of 12a.3
  (`core_source`, `core_update`, `tests/core-baseline.toml`, about 2,300 lines) is a stacked branch, `r1-12a-removal`, on the docs commit of R1 (D-O1): against the R1
  base, `baseline-check.sh` reports "a key leaves at 0" for `frame_reads`, `parent_doors` and
  `model_cells`, so it goes in a pull request of its own. Source: `r1j-h3-removal` `fb847a7c`.
- *Superseded by part B (D-O10):* the gate pull request of 11.4 is a draft patch,
  [critics/r1g-gate-pr.patch](critics/r1g-gate-pr.patch) with its body
  [critics/r1g-gate-pr-body.md](critics/r1g-gate-pr-body.md). It was made on `r1g` and does not
  apply to the R1 tip (`app_graph.rs`, `tests/app-graph.md` and `tests/graph-baseline.toml`
  conflict; the graph regenerates): rebase it when the gate PR opens. The patch still moves nine
  keys; the rebase drops `graph_cross_edges`, which the user removed on 2026-12-26 (commit
  `892334f6`), so the gate PR moves eight keys: `INFORMATION` 2 -> 10, `failure_tests.rs` names
  eight keys, and `governance_exceptions` goes 80 -> 72. The body already lists eight. Its eight
  `Exception approved:` lines were G1. Superseded: part B removed 12b (D-O10), and the user
  resolved G1 on 2026-12-26 (below, "A, C and B").
- The open items and decisions are in [review-of-the-user.md](review-of-the-user.md), "From R1".

Perf of P1 on a quiet machine (`/data0/tmp-s4/s6/perf-p1-report.txt`, 2026-12-26 01:52):
`36bcd19a` against `172b1108`, every step within its gate, no failure. Largest rises, all within
the gate: `perf-tree tree_rows` 0.558 → 0.791 ms (+41.8 %, gate 1.200 ms), `perf-document-10-mb
read_wheel` +16.5 %, `perf-transcript transcript_wheel` +12.2 %, `perf-tree tree_scan` +11.6 %;
`perf-tree tree_expand` is a whole ms below its reference (information). The row over its gate on
the busy run (`transcript_on` 4.828 ms) is 3.992 ms on the quiet one.

## A, C and B: the end of the graph (2026-12-26, evening)

The steering of the user of 2026-12-26 (evening): fix `graph_component_cycle_cut`, then drop the
graph machinery and rely on AGENTS.md and the architecture documents; each pull request publishes
an architecture note. Three parts, each squashed onto `boundaries/base` as one commit whose tree
equals its source, checked at the tip:

| Commit | Part | Source | Critic |
|---|---|---|---|
| `678a7b9b` | A: `Task` to `zendo-base`, `docs::Out::HeldWrite` and `Out::Move` in place of `Out::Cmd(app::Cmd)`; the cycle between `docs` and `app` is cut | clone `cyc`, `part-a`, `229dfba5..d708af53` (2 commits) | [critic-a](critics/critic-a.md) (accepted, #1 low) |
| `1a87459c` | C: the template of the architecture note, the hook `pr-requirements.sh` checks `## Architecture`, AGENTS.md Architecture on the compiler and review, the draft note of the boundaries PR | clone `archnote`, `part-c`, `229dfba5..94298069` (4 commits) | [critic-c](critics/critic-c.md) (accepted, #1 low, a known limit) |
| `01dc207a` | B: `app_graph`, `core_source`, `core_update`, `graph_changes`, the graph and core baselines and the workflow Graph changes go; ADR 0051 (draft) | clone `rmg`, `part-b`, `ec2fdbd0..5d4d9da7` (7 commits; START = A + C cherry-picked, D-O9) | [critic-b](critics/critic-b.md) (round 1: F1–F4 fixed in the part), [critic-b2](critics/critic-b2.md) (round 2: accepted, N1 and N2 low, to the handoff) |

The integration critic, [critic-int-abc](critics/critic-int-abc.md), found the trees, the squash
messages, the gate lines and the note sound; its M1 (the decisions D-C1 to D-C8), M2 (the limit of
`baseline-check.sh` against `main`) and L1–L3 are fixed in the docs commit that completes the
records.

Numbers: A brought `graph_component_cycle_cut` 5 -> 0, `graph_core_cross_edges` 241 -> 236 and
`governance_exceptions` 80 -> 79; B removed the graph baseline and the core baseline with every key
in them, and `governance_exceptions` moved to `tests/lists-baseline.toml` at 70 (D-B1). Part A
changes 19 files (+275, -145), part C 11 files (+517, -61), part B 118 files (+358, -36,717). The
test functions in `crates/` go from 4,328 to 4,106 (critic-b). No snapshot changes.

State after the three parts:

- No graph, no baseline of its numbers and no text check of the core. The compiler holds the rules
  of the core where it can (crates, `pub(in …)` visibility, the clippy bans, the type pins; ADR
  0049, ADR 0050), review holds the rest with the architecture note of each pull request (ADR
  0051, draft; AGENTS.md, Architecture).
- The removal of 12a.3 and 12b is done by part B: the stacked branch `r1-12a-removal`
  (`c5c48419`, also `wip/r1-12a-removal-2`) and the gate pull request of 11.4 are superseded
  (D-O10).
- G1 resolved by decision of the user, 2026-12-26: the checks relying on the graph are removed; baseline-check skips the retired core and graph baselines; no Exception approved line is needed. Before the decision, `baseline-check.sh` against a
  base that holds a deleted baseline failed by the keys that leave above 0 (D-O10), with its exact
  lines in [review-of-the-user.md](review-of-the-user.md), "From the steering of 2026-12-26
  (evening)".
- Row 17 (S6) is done: the three pillars are closed to the compiler and the large removal of
  D-S6-3 is on `boundaries/base`.

## The saved branches

On 2026-12-25 the head of each clone was pushed to origin, without force, as `wip/s6-<clone>`. The
heads are in the columns "Head" and "Head in the clone" of the tables above; `wip/s6-agent11` was
later updated to `43ef7840`, and `wip/s6-agent12` is `25c36bc5`, the head of pass 13. `wip/s6-docs8b` is `aecc1967` (pass 8),
`wip/s6-docs9` is `ea39b20c` (pass 10), `wip/s6-removal` is `780b1ed2` and `wip/p1-platform-3`
is `e32a71fa` (P1); the branches of R1 are in the table of
[boundaries-base.md](../boundaries-base.md), §3; `wip/s6-docs8`
(`98006acd`) is an earlier head of the clone `docs8`. Agents still
ran in `agent11` and `docs7`, so a clone can hold newer commits than its `wip/` branch. Before you
use a branch, compare it with `git -C /data0/tmp-s4/s6/<clone> log -1`. IF the scratch disk is gone,
THEN the `wip/` branches are the only copy, and the work after their heads is lost.

## The open doc fixes of the integration

From [critics/pending-doc-fixes.md](critics/pending-doc-fixes.md). F1, N2 and F6 are done on
`boundaries/base`. The integration of agent passes 6–11 reworded the bodies of `b859fe8b` and
`0a7f0222` (agent pass 7 F2), `d1cd51e6` (agent pass 8 F1) and `c4d3966a` (agent pass 9 F1), now
`85c93333`, `de74bc83`, `b801715d` and `ecce1130`, and wrote the state of the agent pillar after
pass 11 into the S6 line of the plan. The critic of the integration,
[critic-s6-integrate-agent.md](critics/critic-s6-integrate-agent.md), also reviewed the doc
commits `cc3397a5` and `dae773e9`; its findings are fixed in the same integration. Still to do:

- Nothing. The squash of the documents passes closes the doc items: its body claims neither the
  debug text test of `9bbaa479` nor the unchanged graph of `a8175117`, and `1fef107a` is inside it.
  The S6 line of the plan holds the state of the documents pillar and of the agent pillar after
  pass 13. The integration of passes 12–13 fixes H1 of the critic of pass 13: this file and the
  plan record pass 13. The second integration records the S6 removal and documents passes 8–10
  here and in the plan. The third integration records P1 here and in the plan. The fourth integration records R1
  here and in the plan. The fifth integration records parts A, C and B here and in the plan.
