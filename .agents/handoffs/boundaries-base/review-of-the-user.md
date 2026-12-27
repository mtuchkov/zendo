# Gates, drafts and notes for the review of the user

Parent: [boundaries-base.md](../boundaries-base.md). Moved here from the handoff of session 4 on
2026-12-25, unchanged. Each gate and decision below is auto-approved for the final review of the
user; the documents stay `status: draft`.

## From the chain

- The two patches of the chain are applied: `255bee01` + `ab049502`, and the door check fix
  `a278fc41` (it removed false positives of a struct with the same name in a sibling). No exception
  is written; the rises are gates.
- Still the user's at the merge review: the gates of the chain (`Exception approved:` lines) and
  the drafts (ADR 0047, ADR 0048, the pillars spec and its open points, the COMP rows after ADR
  0048), listed in the PR bodies #405–#435 and in `fix-graph-parent-reads.md`.

## For the review of the user

- **Gates** (`.githooks/baseline-check.sh --base 99866ad5`): `parent_doors` 3 → 26,
  `graph_cross_edges` 1054 → 1084, and the new item
  `system_calls.crates/zendo-test-support/src/testing/waits.rs`: git sees the move 87 % alike, below
  the 90 % of the auto approve, and no honest change reaches 90 % in one range (two merges would
  avoid it).
- **The `crates/` entry of `project-structure.toml`** (D4): the exact text is in `cb2bcc22` and in
  the current file.
- **The D6 check pins `macos-15`** in place of `macos-latest`.
- **Release builds run in parallel again:** the earlier serialization was dropped.
- **Decisions of C3:** the counters are always on; the `testing` feature; no enum variant only for
  tests; the test helpers of base live in test-support.
- **The K1 gate** (`.githooks/baseline-check.sh --base e9939b58`): `graph_cross_edges` 1084 → 1203,
  auto-approved for the final review of the user. The rise is honest: the key and mouse types of
  crossterm were outside the repository and no edge; the same uses now count as edges into base
  `keys`. Base has no crossterm, rustix, mio or signal-hook in its tree on any target, and
  `graph_decisions_outside_owner` stays at 258.
- **C4 defect fix `37f2d9e6`**, proposed requirement: "When the core asks for a look at the disk
  under a number, the system shall ask under that number the same branches as the source of the
  disk, so that each number has one answer for them."
- **`main` has no required status checks;** only the owner can change that.
- **Requirement texts taken as the old PRs word them:** TERM-7 in
  `docs/zendo/terminal/shell-blocks.md`, CLAUDE-28 in `docs/zendo/chat.md`, FAIL-4 in
  `docs/zendo/failures.md`. FAIL-4 mixes an Event clause and a State clause.
- **#366 rule:** a changed date of approval must be strictly after the date that it replaces, so a
  re-approval on the same day needs the next day. It changed one AGENTS.md sentence: the window of
  a date of approval is now "the window that the header of `.githooks/baseline-check.sh` states"
  in place of "a date before the date of the base or more than one day after the day of the head
  commit, in UTC".
- **#200 / issue 193 left:** it conflicts with ADR 0044 (recovery of a poisoned lock). The user
  decides the issue.
- **ADR 0044 is approved**, so this sentence (from `247c7da9`) waits for the user: "the time limit
  of the end is 5 seconds from the report; the trace and the report have their own limit of 30
  seconds; an end at either limit prints no message".
- **TOOLS-16:** the proposed requirement that write mode follows an outside rename; its text is in
  the message of `1e1bb1de`.
- **ADR 0049** (draft).
- **The acceptance steps of CORE-1 and CORE-8** (step C6), auto-approved for the final review of
  the user: `the_core_uses_no_io` reads the clippy files and the `lib.rs` of base and the core, and
  `the_core_does_not_name_the_runtime` reads the dependencies in `cargo metadata`, not the source
  (`docs/zendo/internals/core-and-runtime.md`). The requirements did not change.
- **Offer: the numbers of the app graph block nothing** (plan, step C6). Default, auto-approved
  for the final review of the user: yes for the numbers of `tests/graph-baseline.toml`, which
  become a report; no for the rule checks (`core_source`, `core_update`, `pillars`, `wrappers` and
  the keys of `tests/core-baseline.toml`), which keep failing.
- **seams.md:** the owners of the seams, its proposed requirements, and the proposed revisions of
  NOTE-27 and COMMAND-7.
- **pillars.md revision 4:** three pillars; the texts of PILLAR-1, -4, -11 and -12.
- **ADR 0045:** the needed changes listed at the end of seams.md.
- **#191:** the base takes text, keys and shared; the clipboard IO goes to the runtime;
  test-folder becomes test-support; ADR 0049 is its "ADR 0047"; C0–C7 replace P1–W4.
- **The clipboard IO moved to the runtime** (C1).
- **UX question:** the order of the three quits with a background process and a busy terminal.
- **The decision of S4** (2026-12-24), auto-approved for the final review of the user: option 1.
  The owner of the data decides, and the root passes messages; seams are rare. Principle 8 of the
  plan is rewritten to this rule. Where one decision needs the data of two pillars, the decision
  of S5 below applies.
- **The decision of S5** (2026-12-24), auto-approved for the final review of the user: no module of
  `seams/`, also not for `say` and `quit`. Where one decision needs the data of two pillars, the
  nearest common parent, the root, decides (COMP-3), and the graph counts it. It replaces the seam
  modules of the decision of S4; seams.md revision 4 and principle 8 of the plan say so.
- **D-S6-1** (the plan of S6), auto-approved for the final review of the user: the models that the
  root keeps move into their pillar: `base_pick` and `link_open` to the documents, `background`
  and `agent_log` to the agent (ADR 0048); `pillars.md` follows.
- **D-S6-2**, auto-approved for the final review of the user: the documents close with the seam
  work that they still need (constructors, so that the root builds no child messages; value types
  in base; views in the pillar). An interface above about 30 names is recorded with its count and
  cause, and the work goes on.
- **D-S6-3**, auto-approved for the final review of the user: the large removal moves after R1. In
  S6 only the parts that the compiler now holds go, each with a planted proof: the CORE-8 runtime
  path check and the CORE-1 IO and clock checks of `core_source`, and the `graph_core_to_io` part
  of `app_graph`. After R1 the rest goes; `wrappers` stays.
- **D-S6-4**, auto-approved for the final review of the user: the line of `core-and-runtime.md`
  that names `core_source.rs` names the test that replaces it; the acceptance test names stay, as
  metadata tests in `workspace.rs`.
- **Gate G1** (plan of R1, `/data0/tmp-s4/s6/r1-plan.md` §6): the eight numbers of the graph and
  TEA baselines that stay above 0 after R1 (`graph_core_cross_edges`, `graph_split_structs`,
  `graph_public_model_fields`, `graph_root_fan_out`, `graph_component_cycle_cut`,
  `graph_top_cycle_cut`, `tea_components_without_alone_test` and `tea_edges_through_the_root`)
  become information in a gate PR (step 11.4), as the offer above says. That PR needs eight
  `Exception approved: information.<key>` lines in its body. Only the user writes them; no agent
  does. `graph_cross_edges` was the ninth; the user removed it on 2026-12-26 (G1 below). G1
  blocks only part 12b of R1 (the graph removal) and the merge of the gate PR; the rest of R1 goes
  on without it.

## From P1 (the platform crate)

Each item is auto-approved for the final review of the user.

- **The rule changes of the user of 2026-12-25, evening**, recorded as the user's decision for
  this work, auto-approved for the final review of the user (AGENTS.md still says five rounds):
  (1) inside a part, only the tip of the part gets the full check; a middle commit gets `cargo
  check`, fmt, the tests of the touched crates, `zendo-checks` and the baseline check; (2) R1
  parts 6–10 are two parts, never more than two merged into one, each with one critic; (3) from
  critic round 4 on, low findings go to the handoff, and medium or high findings get a round, up
  to round 5; a check that misses a planted violation is at least medium.
- **`project-structure.toml`**, not applied, auto-approved for the final review of the user: the
  entry of `crates/zendo-runtime/src/runtime/platform` moves to the crate
  (`/data0/tmp-s4/s6/p1-project-structure.diff`). Critic-p1d I3: the path should be
  `crates/zendo-platform`, and the `about` should add "and the writes of user data", because
  `atomic` (FAIL-2) lives in the crate outside `src/runtime/platform`.
- **The writer service sits in `inbound`** (critic-p1d I4), auto-approved for the final review of
  the user: its answers come through the queue of the loop, but it does the write commands that
  leave the core.
- **The hooks of the tests at the crate boundary** (critic-p1d I1), auto-approved for the final
  review of the user: existing hooks whose form changed, std only, behind `testing`:
  `atomic::pause_by`, `budget::without_stalls`, `platform::testing::{Watch, watch}`,
  `Sources::hold_looks` and `set_look`, `Executor::idle` and `drain`, `Writer::idle` and
  `waiting`, `Lane::idle`, `on_way`, `on_first_pause`, `pauses`. The forms of `p1f-report.txt`:
  F2, the executor takes the services of a test at the start through the ungated
  `#[doc(hidden)] pub fn Executor::start_serving`, which the program also goes through, and no
  accessor hands out the services or the sources; F3, `tree_watch_hooks` is a `pub(crate)` module
  behind `testing`, and `tree_watch` gives the runtime only `hold`.
- **Critic-p1g L1**, low, auto-approved for the final review of the user: no check keeps
  `start_serving` on the production path; an ungated `pub` item that only tests call is not
  checked.
- **Critic-p1g L2**, low and older than P1, auto-approved for the final review of the user: the
  S81-31 and CORE-3 tests do not observe the slow walk that they inject.
- **The documents and decisions of P1** (critic-int-p1 L2), auto-approved for the final review of
  the user: the new requirement PILLAR-18 in `pillars.md` revision 7 (draft); the IO line of
  `AGENTS.md` (Architecture) that adds "or `crates/zendo-platform/src`"; the `zendo-platform` row
  and the planted-path note of ADR 0049; the decisions D-A1..D-A5, D-B1..D-B5, D-C1..D-C19 and
  D-D1..D-D10 (reports `p1a`..`p1f`, `/data0/tmp-s4/s6/p1<x>-report.txt`); and the departures from
  the layout of the plan: the assembly of the app at the runtime root, `event_loop`, and
  `tree_git` in the documents.

## Pending records of R1

Each item is auto-approved for the final review of the user.

- **N13 of critic-r1afix4**, low: the check of `rule_statements` takes any form as `passed`.
- **L1 of critic-r1afix5**, low: ADR 0049 Limitations and `c0-details.md` say "a separator of
  several tokens"; the words should be "a separator whose end the check cannot read".
- **R1 part 4:** 8 shapes are kept, because no draw reads them.
- **R1 part 5:** 11 decision items stay (D-RC3, D-RC4, D-RC6); the count is 198, where the plan
  said 187.
- **N1 of critic-r1bfix:** `side_shown` builds the whole `SidesView`, a note on performance.
- **The k1 gap:** the badge in another pane has no flow test; the gap is older than R1.

## From R1 (the ratchets to zero)

Each item is auto-approved for the final review of the user. The full texts are in the copied
files of [critics/](critics/): the plan [r1-plan.md](critics/r1-plan.md), the user items of the
parts ([r1e](critics/r1e-user-items.txt), [r1f](critics/r1f-user-items.txt),
[r1g](critics/r1g-user-items.txt), [r1h](critics/r1h-user-items.txt)) and the classes of part K
([r1k-classes.md](critics/r1k-classes.md)).

### The decisions of the user for this work

- **The steering of 2026-12-26:** the compiler holds the rules of the core; the critics check
  only that the compiler holds what is claimed; a bypass form that the compiler lets through is a
  known limit, named in ADR 0050, not a reason for a text check. Recorded as the user's decision
  for this work.
- **The Elm debt test:** an item of `graph_decisions_outside_owner` is debt when its decision
  needs only the state of one component and the event, and its results are acts of that
  component; else it is coordination of the root. Debt 13 -> 0 (11 in round 1 of part K, rows 12
  and 102 added in round 2); the 114 items of coordination are excluded from the debt count and
  stay in the key (D-O2). Each row and its reason: [critics/r1k-classes.md](critics/r1k-classes.md).

### G1, open: only the user writes it

*Superseded on 2026-12-26 (evening) by D-O10: part B removes the graph with no gate pull
request; G1 is now the keys that leave above 0, in "From the steering of 2026-12-26
(evening)". G1 resolved by decision of the user, 2026-12-26: the checks relying on the graph are removed; baseline-check skips the retired core and graph baselines; no Exception approved line is needed.*

- **G1:** the body of the gate PR (11.4) needs eight `Exception approved: information.<key>` lines
  (`graph_core_cross_edges`, `graph_split_structs`, `graph_public_model_fields`,
  `graph_root_fan_out`, `graph_component_cycle_cut`, `graph_top_cycle_cut`,
  `tea_components_without_alone_test`, `tea_edges_through_the_root`). Only the user writes them.
  Part 12b (the removal of the graph) waits for them. The draft:
  [critics/r1g-gate-pr.patch](critics/r1g-gate-pr.patch) and
  [critics/r1g-gate-pr-body.md](critics/r1g-gate-pr-body.md); the patch needs a rebase onto the R1
  tip, which drops `graph_cross_edges` from it ([s6-state.md](s6-state.md), R1).
- **graph_cross_edges removed by decision of the user, 2026-12-26 (it counts legitimate
  references; no TEA rule).** Commit `892334f6` removes the key, its number 1167, its item of
  `[numbers]` and its computation (the door of `core::app::query` that only it used);
  `governance_exceptions` 81 -> 80. The line that the user must write in the pull request to
  `main` for it: none. `main` has no `tests/graph-baseline.toml`, so
  `.githooks/baseline-check.sh` against the merge base `31f37065` never sees the key (its output
  is the same before and after the removal). Against a base that holds the key (`973b7437`), the
  check reports "a key leaves at 0", and no `Exception approved:` line passes that check; CI runs
  it only for pull requests to `main`. Two documents still name the key, and their text is not
  reference-only: the acceptance item "`graph_cross_edges` is not above 1230" of
  `docs/milestones/legacy-io-and-seam.md` (draft; the user decides whether it goes) and the list
  of keys in ADR 0040 (completed; a record of its time, which also lists the retired
  `graph_core_to_io`). Low finding of its critic, open: the `query &&` part of the model filter
  of `signature_types` (`app_graph/tea_paths.rs`) has no test of its own (a model that `init`
  gives stays a type of the seam); the new assertion of `a_read_through_a_query_of_the_root_counts`
  could also call the query and pin the whole list of `tea_runtime_past_update`.

### The orchestrator decisions

- **D-O1:** the removal of 12a.3 stays a stacked branch (`r1-12a-removal`, its own PR), because
  `baseline-check.sh` against the R1 base reports "a key leaves at 0" for `frame_reads`,
  `parent_doors` and `model_cells`.
- **D-O2:** `graph_decisions_outside_owner` stays a full count, with no allow-list; the debt count
  of the Elm debt test is the reported fact.
- **D-O3:** not assigned (the number was skipped).
- **D-O4:** the scope of the text checks deleted in part H (the rules of the core; the other
  checks are later candidates, with their class in r1h "Rules and their class").
- **D-O5:** a compiler form may be an existing clippy lint or a key of `clippy.toml`.
- **D-O6:** a debt move that would raise another key is saved as a patch, and its row is
  "blocked (gate)". None was blocked.
- **D-O7:** `chat::toggle_chat` is debt (it replaces D-RK4): the agent decides hide or show by its
  own chat; the root does its own effects on the out of the agent.
- **D-O8:** the critic of round 3 of part K checks the fixes of round 2; its new low findings go
  to this handoff, with no further round.

### Part E (parts 2, 3.3, 3.4)

- **The runtime outside the guard** `no_unit_test_below_the_runtime_starts_a_program`: about 63
  unit tests of the runtime start a program, 28 with a start of their own (each needs an item
  that only the crate reaches) and about 35 through the git of the crate. ADR 0049 names the gap.

### Part F (parts 8–10)

- `chat::toggle_chat` and `syntax_question::ask_agent` stayed in the root against the verdicts of
  plan §2; part K moved `toggle_chat` (D-O7), `ask_agent` stays.
- D-RF1 to D-RF7: the items that stay (the fit loops, the tabs and versions, the jobs of the
  agent, the links and specs, the agent items that compose root state, part 10 but
  `title_on_close`); the `docs::Ask` form was dropped.
- The raw acts kept public for the tests: `editor_hold`, `editor_document`, `editor_close_float`,
  `editor_anchor`, `tree_scan`.
- The copy of the routing facts (D-R1-2) was first guarded by a text check; part H made it a
  compiler form (`shown::Kept<T>`).

### Part G (parts 0, 11.1, 11.2, the gate draft)

- `pillars.md` revision 8 (PILLAR-11 changed, PILLAR-6 kept, PILLAR-7 proposed retired at 12b) and
  `seams.md` revision 5 (D-R1-1 replaces the decision of S5), both draft.
- Items 2–17 of [r1g-user-items.txt](critics/r1g-user-items.txt): the need of the gate PR; the
  lines that may join G1 only if unavoidable (default none); the stops rule; G4 (the checks that
  ADR 0050 drops by decision); D-R1-1; PILLAR-6/PILLAR-7; the parent-search fix; the components
  whose view finds nothing to draw; AGENTS.md and the two skills; ADR 0050; ADR 0040 and ADR 0045
  unchanged; PILLAR-1 still names `seams`; D-RG1 to D-RG6; seam 1 of `seams.md`; the gate PR makes
  `graph_root_fan_out` information before PILLAR-7 retires; the header of
  `.githooks/graph-changes.sh`.
- **D-RG2, a loss:** the deterministic guard against a walk of all items on each event or draw is
  gone; only the moves of `insert` count. Choice: (a) keep the loss (default), (b) a counted walk
  on `&mut self` with about 70 test reads changed, or (c) a cell, which MODEL-3 forbids.

### Part H (11.3, 12a, H3)

- U1–U14 of [r1h-user-items.txt](critics/r1h-user-items.txt): the AGENTS.md item on the checks of
  the core (U1), ADR 0050 rewritten (U2), G4 (U3), the two skills (U4), approved documents that
  still name retired files (U5), reference-only edits of `model.md` and `components.md` (U6), no
  change of `project-structure.toml` (U7), the handlers narrowed and the public rest (U8),
  `keep_pillar` the one constructor (U9), the decisions through a generic parameter (U10, now
  L17), syntax checks cannot be complete (U11, superseded), an `Arc` in place of the `Rc` of the
  docs and the agent as a later candidate (U12), the new clippy bans not in `clippy_files.rs`
  (U13), `tea-demo-rules.md` unchanged (U14).
- **Known limits** L1–L25 (section "Known limits") and, from
  [critic-r1h6](critics/critic-r1h6.md), L26 (`CallItem` derives `Debug`, so `format!("{item:?}")`
  gives the JSON text past the bans) and L27 (a variant under `#[cfg]` with its arm may be missing
  in one build).
- **Rules and their class** (section of that name): 21 rules, (a) 5, (b) 10, (c) 6, and the later
  candidates out of scope with their class.
- Open doc fixes of critic-r1h6: H6-3 (CORE-4 should read class (b) in ADR 0050, as it names L6);
  L26 (the row of MODEL-2, the item of a call, should read class (b) with L26, not (a) with no
  limit); L27 (add it to L18 and to the one-arm row of ADR 0050); and H6-4 (reword the "COMP-1:"
  comment of `each_child_of_a_pillar_has_a_name_of_its_own`; it goes with the graph in 12b).

### Part K (the debt moves)

- D-RK1: an item of a child of a pillar (`core/transcript`) is debt of the pillar when the pillar
  decides it with its own queries.
- D-RK2: a notice that X tells by its own `Out::Flash` is a result of X.
- D-RK3: a command of the own act of X that X gives by its out is a result of X.
- D-RK4: replaced by D-O7.
- D-RK5: the slot of an input, the active session as the fallback slot, the words of the status
  bar and the names of the terminal slots that the root builds are data of the event.
- critic-r1k (round 1): M1 (row 102, `insert_output`, is debt) and L2–L4 fixed in round 2.
- [critic-r1k2](critics/critic-r1k2.md) (round 2): accepted with four low findings, each fixed
  in round 3 (`ce296c2d`): the chat-key test pins the chat before the hide, so the unpin is held;
  a component test picks the next terminal with a result (TERM-28, TERM-31); one command route
  (`agent_update` gives each command out to `asks_said`); a show asks the root by
  `Out::OpenPanel`, and `Told::ChatWantsShow` goes.
- [critic-r1k3](critics/critic-r1k3.md) (round 3, the fixes only, D-O8): accepted, no finding;
  part K is closed at `ce296c2d`. Information, no change: `agent_said` lists the four command arms
  by name; the match is exhaustive, and `asks_said` has a `debug_assert`.

### Other records of R1

- **O1 of critic-r1cfix3**, low: no test has two `LoadWaits` changes in one navigation update; a
  reversed order (mutation M2) passes; unreachable today.
- **The old wart** (critic-r1cfix2): a reload while `Backups` is routed would send the `Load` of
  the replacing load before the load that it replaces; not caused by R1, not reachable today.
- **The N1 open item of part C:** `Navigation::update` reads `Library::shared_body_of` for the base
  of a save (counted in the key); the out would add `library_io::Out -> text::shared::Shared`
  (`graph_cross_edges` +1).
- **The MC gap** (critic-r1f3): forcing the save on the close of a float with the notes off fails
  no test; older than R1, likely an equivalent mutation.
- **critic-r1j #1**, low: the message of `a62dcbb4` names only D-R1-1; D-R1-2 and D-R1-3 are in
  plan §11.
- **critic-r1cfix observations:** `Docs::waiting_load` is public only for a flow test (older than
  R1); `ChatPane::set_commands` without the tabs is not caught by the tests of `zendo-core`.
- **The join observation:** `Attention::sound()` is read only by the runtime `perform_tests.rs`,
  which could use `view().sound` (part B).
- **The perf of P1 on a quiet machine:** every step within its gate (the table in
  [s6-state.md](s6-state.md), R1; `/data0/tmp-s4/s6/perf-p1-report.txt`).

## From the steering of 2026-12-26 (evening)

Parts A, C and B are on `boundaries/base`: `678a7b9b` (A, the cycle into `app` cut), `1a87459c`
(C, the architecture note in every pull request) and `01dc207a` (B, the graph and its checks
dropped). Their critics: [critic-a](critics/critic-a.md), [critic-c](critics/critic-c.md)
and [critic-b](critics/critic-b.md) (round 1: F1, F2 medium and F3, F4 low, each fixed in the
part) with [critic-b2](critics/critic-b2.md) (round 2: accepted, N1 and N2 low); the integration critic
[critic-int-abc](critics/critic-int-abc.md) (M1, M2, L1–L3, fixed here). Each item is auto-approved for the final review of the user, but the gates, which only the
user decides.

### The decisions of the user

- **The graph goes** (verbatim): "fix graph_component_cycle_cut and drop the graph machinery after
  that, we will rely on CLAUDE.md with instructions and arch documents instead."
- The rules of the architecture rest on AGENTS.md and the architecture documents (ADR 0051,
  draft); the compiler holds what it can (crates, visibility, clippy bans, type pins).
- Each pull request publishes an architecture note on how it stands against the rot of the
  architecture (verbatim: "make the rules to publish arch notes in every PR. like how it stands
  against the architecture rot."). How part C holds it is in D-C1 to D-C8 below.
- The critics check only that the compiler or the hook holds what a change claims; a bypass form
  that they let through is a known limit, not a finding.

### Decisions of the parts

- **D-A1:** `Task`, the key of `SafeCmd::Cancel(Task, Ticket)` that the runtime cancels by, moves
  to `zendo-base` `core::shared::task`; `app` re-exports it, so `app::Task` keeps its path.
- **D-A2:** the docs group gives `Out::HeldWrite(docs::Cmd)` and `Out::Move(FileOp)` in place of
  `Out::Cmd(app::Cmd)`; the root maps them in `files_apply::docs_said`
  (`pub(in crate::core::app)`). `graph_component_cycle_cut` 5 -> 0, `graph_core_cross_edges`
  241 -> 236, `governance_exceptions` 80 -> 79, `tea_edges_past_the_parent` (information) 85 -> 80.
- **D-B1:** `governance_exceptions` moves to the head of `tests/lists-baseline.toml`, 79 -> 70:
  the nine items of `[numbers]` of the graph baseline leave with it; `exceptions.rs` still
  asserts that the number equals the real count.
- **D-B2:** `baseline-check.sh` drops the `[information]` mechanism (its approval line and its
  return to the gate); a table `[information]` is a table of named exceptions as any other
  (stricter). `a_table_of_information_holds_named_exceptions_as_any_table` replaces its three
  tests.
- **D-B3:** `the_check_reads_each_baseline_file_of_tests` finds three baselines, not four;
  `the_script_reads_the_issues_of_the_check` accepts empty lists, as no exception names an issue
  now.
- **D-B4:** the fixtures of `baseline_check.rs` and `test_binaries.rs` name no removed file: they
  are renamed from `graph-baseline.toml`, `core-baseline.toml` and `core_source/` to
  `keys-baseline.toml`, `counts-baseline.toml` and `code_size/`.
- **D-B5:** ADR 0051 (new, draft: the compiler, AGENTS.md and review hold the architecture), with
  reference edits in the drafts ADR 0047 (note), 0048, 0049, 0050, `pillars.md` revision 9 and
  `pillars-move.md`.
- **D-B6:** 27 code comments "the graph of the app sees" read "the search of the code sees"; the
  comments of `driver_tests.rs`, `session.rs` and `Cargo.toml` give their reason without the
  graph; F3 added `picks.rs` and `view_msgs.rs`.
- **D-B7:** `.boyscout/pr-176.boyscout` stays unchanged: evidence of an old review that no test
  reads.
- **D-C1 to D-C8** (part C; the text of the handback of impl-c, each auto-approved for the final
  review of the user). The hook rule: each pull request to `main` has the section
  `## Architecture` from `docs/guides/templates/architecture-note.md` with text other than an HTML
  comment, and `.githooks/pr-requirements.sh` fails the job `description` without it.
  - **D-C1:** the hook checks the section `## Architecture` on every pull request to `main`, not
    only on a Feature or a Task, drafts included, as the job of the requirement changes already
    runs on drafts.
  - **D-C2:** the offline mode `--body <file> [--closes <text>] [--changed <file>]` mirrors the
    `--body <file>` convention of `.githooks/baseline-check.sh`; the `gh` path is tested through a
    `gh` of the test on the PATH of the child process, with no change of the environment of the
    test process.
  - **D-C3, a stricter existing check:** HTML comments are removed from the whole description
    before either section is read. Since `1a87459c`, an item of `## Requirement changes` inside an
    HTML comment no longer counts (the commented example item of the template, FILES-13; test
    `a_requirement_item_in_a_comment_is_no_item`), and a heading inside a comment is no section.
  - **D-C4:** the parts of the architecture note are headings `###` under `## Architecture`,
    because a heading `##` ends the section; the template says so and a test covers it.
  - **D-C5:** the Elm debt test is stated in AGENTS.md, because it lived only in the handoff, which
    `main` deletes; CORE-1 stands in the list of the rules that review holds, and the introduction
    says that the clippy files hold its form.
  - **D-C6:** the bullet of `.githooks/baseline-check.sh` and the pointer to the skill
    tea-component stay in the section: other baselines remain after part B, and part B rewrites
    the skill.
  - **D-C7:** the name of the workflow and of its job `description` stay unchanged, because they
    may be required checks; only the name of the step changes.
  - **D-C8:** the prompt of `.github/workflows/investigate.yml` names the section
    `## Architecture`, so that the automatic pull requests pass the check.
- The two project-structure diffs of part C are gates (below).

### The orchestrator decisions

- **D-O9:** part B started on the tip of A with C cherry-picked (`ec2fdbd0`) before A was
  integrated, to save time; its tree equals `boundaries/base` after A and C (`1a87459c`).
- **D-O10:** `baseline-check.sh` that fails only because the keys of a deleted baseline leave
  above 0 is gate G1 for the user. No `Exception approved:` line is written (none passes a key
  that leaves above 0), and `baseline-check.sh` is not changed to pass it. This replaces the
  eight lines of the gate pull request of 11.4 (below, "G1, open"): that pull request and the
  stacked branch `r1-12a-removal` are not needed, as part B removes 12a.3 and 12b. The user
  then decided G1 (2026-12-26): `baseline-check.sh` skips the retired core and graph baselines
  (Gates, G1 resolved).
- **D-O11:** the body of the CI pull request #436 got a section `## Architecture` that points to
  the draft note of the handoff, since the hook of part C needs it.
- The integration: one commit per part, each tree equal to its source; no conflict.

### Gates (only the user decides)

- **G1, resolved.** G1 resolved by decision of the user, 2026-12-26: the checks relying on the graph are removed; baseline-check skips the retired core and graph baselines; no Exception approved line is needed. The script names `tests/core-baseline.toml` and
  `tests/graph-baseline.toml` in one list (`retired`) and reads them on neither side; the
  baselines `doc-limits`, `lists` and `traceability` keep their full check. The two items below
  record the state before the decision.
- **G1, the keys that leave above 0** (D-O10). `.githooks/baseline-check.sh --base 1a87459c`
  (A and C, the tree of the start of B) exits 1 by eleven lines of `tests/graph-baseline.toml`:
  `graph_core_cross_edges` 236, `graph_split_structs` 52, `graph_public_model_fields` 129,
  `graph_decisions_outside_owner` 114, `graph_root_fan_out` 22, `graph_top_cycle_cut` 22,
  `tea_components_without_shape` 8, `tea_components_without_alone_test` 3,
  `tea_edges_through_the_root` 48, and the tables `[information]` and `[numbers]`. CI runs the
  check only for pull requests to `main`.
- **G1 against `main`.** `.githooks/baseline-check.sh --base 31f37065` (the merge base with
  `main`) exits 1 by five lines of `tests/core-baseline.toml`: `frame_reads` 3, `test_arrange` 2,
  `model_changers` 1, `parent_doors` 26, `model_cells` 2. `main` has no graph baseline, so the
  graph keys do not show there. No approval line can pass a key that leaves above 0: the pull
  request to `main` failed the job `baselines` by these five lines until the user decided
  (G1 resolved, above). Against
  this base the check also lets two rises through (critic-b, "Known limits" below): a new named
  exception in `tests/lists-baseline.toml`, and `documents_over_limit` up to 16.
- **Traceability:** `tests/traceability-baseline.toml` is unchanged and the traceability test
  passes. `pillars.md` (draft) retires PILLAR-7 and names
  `the_checks_and_the_test_support_depend_on_no_crate_of_zendo` as the acceptance test of
  PILLAR-18 (F1).
- **G-C1, the missing `CLAUDE.md`.** The words of the user name `CLAUDE.md`; the repository has
  none. The proposal, not applied (it changes the
  project structure): a new file `CLAUDE.md` with the one line `@AGENTS.md`, and an entry of
  `project-structure.toml` (about "The entry file of Claude Code: one line, @AGENTS.md, that
  loads the rules for agents.", claude "Keep the one line @AGENTS.md; write each rule in
  AGENTS.md."). The diff: `/data0/tmp-s4/s6/c-logs/gates.diff`.
- **G-C2, the Templates entry.** Its about names the kinds of templates, and the new architecture
  note is not among them. The proposal, not applied: "Templates of the documents and the reports
  of the project, and of the architecture note of a pull request."
- **Status changes of documents, none applied:**
  1. ADR 0047 (draft) -> `superseded` by ADR 0051.
  2. ADR 0045 (approved 2026-12-16): guards 2 to 4 (the keys of `tests/graph-baseline.toml`, the
     fan-out of the root, LCOM4 of each pillar) and the consequence "no number of
     `tests/graph-baseline.toml` rises" name checks that are gone; ADR 0051 replaces them. The user
     decides a revision or a note.
  3. ADR 0040 (completed 2026-12-13): its decision and verification on the graph (`app_graph.rs`,
     the graph baseline, `ZENDO_UPDATE_GRAPH`, `app-graph.md`/`.dot`) are superseded by ADR 0051.
  4. `structural-refactor.md` (approved 2026-12-12), lines 38–39 (the counts of phase 3 in the
     graph and core baselines) and 86 (the row of the graph baseline and `app-graph.md`) name
     removed files.
  5. PILLAR-7 is retired in `pillars.md` (draft) revision 9 by the default of its open point; its
     source was "User, 2026-12-16". PILLAR-6 acceptance is a build check (E0433) plus review.
  6. ADR 0051 (new) and `pillars.md` revision 9 wait for review.
  7. Acceptance items that changed meaning (drafts): in `legacy-io-and-seam.md`, the keys "have
     left the graph baseline and their checks are strict" -> "reached 0; the build holds the
     seam"; "`parent_doors` is 3" -> "at most 3 doors of a parent stay"; "`governance_exceptions`
     has gone down by the items of the three keys" -> "has gone down"; the item
     "`graph_cross_edges` is not above 1230" is removed. In `pillars-move.md`, Temporary behavior:
     "No move raises a number of `tests/graph-baseline.toml`" and "`graph_platform_to_pillar` does
     not rise" -> "No move raises a number of a baseline of `tests/`; the dependencies of
     `zendo-platform` hold PILLAR-18".

### Known limits

- **LA-1** (critic-a): in one crate a sibling of `app` can name any `pub` item of `app`
  (`app::Cmd`, which the runtime and `ui` need); no visibility form refuses it. With the graph
  gone, review holds it; a crate of its own for the pillar (row 21, S8) would close it.
- **LA-2** (critic-a): `app` re-exports `Task` for the runtime and the root tests, so `docs` can
  still write `crate::core::app::Task`; it is the shared type, so no COMP-2 rule breaks.
- **critic-c, the known limits of the hook:** a note with meaningless text passes (also the
  template pasted as is, or one "x"); a section of only U+00A0 passes; a literal `<!--` in a code
  fence starts a comment; a heading variant (`## Architecture ##`, leading spaces, other case)
  fails, a safe error.
- **critic-b, KL1–KL3:** a `Mutex` or an atomic field in a pinned model passes (ADR 0050 names
  it); a group that names a type of its sibling or its parent compiles (ADR 0050). Review holds
  COMP-1, COMP-4, COMP-7, COMP-8, CORE-3, ADR 0048 rules 2 and 3, KEYMAP-5, TICKET-1, TICKET-2,
  MSG-3, MODEL-7, and the public `step::update` and the testing hooks (MSG-2 row).
- **critic-b, against `main`** (a bypass of a guarded rule; verbatim): "Not part B, recorded only:
  against main (`31f37065`), P8b and P10 pass. Main has no `lists-baseline.toml`, so its tables
  are new (the documented rule of a new table), and main's `documents_over_limit` is 16." P8b is a
  new item in `[external_programs]` of `tests/lists-baseline.toml` with `governance_exceptions`
  raised to match; P10 is `documents_over_limit` 0 -> 1. So `baseline-check.sh` against the merge
  base with `main` lets through a new named exception and a rise of `documents_over_limit` up to
  16; against `boundaries/base` both fail. `exceptions.rs` still asserts the real count of the
  exceptions, and `doc_limits.rs` the real count of the documents over the limit. Against a base before B, `baseline-check.sh` compares `governance_exceptions`
  of `lists-baseline.toml` with 79 of the graph baseline; `exceptions.rs` still asserts the real
  count, so it is no bypass.

### Low findings of the critics

- **critic-retire F1 (G1 resolved):** `baseline-check.sh` also ignores a retired baseline in the
  checkout, so a table of `tests/lists-baseline.toml` with a new item moved into a new
  `tests/core-baseline.toml` passes the job `baselines`. CI still stops it: the test
  `the_check_reads_each_baseline_file_of_tests` and the governance tests fail while a retired file
  exists. Fix when wanted: skip a retired file only at the base (`base_files`), fail in the checkout
  with "a retired baseline: delete it", and add a test with a new item in such a file.
- **critic-a #1:** the report of A recorded no known limit; LA-1 and LA-2 above record them.
- **critic-c #1:** a section `## Architecture` that holds only `###` headings passes the hook. Fix
  when wanted: drop the lines `^#{3,} ` before the emptiness test, with one case in
  `an_empty_architecture_section_fails`. Kept as a known limit.
- **critic-b F3, F4** (low) and **F1, F2** (medium): fixed in part B (`400051884`, `5d4d9da7a` of
  the clone `rmg`).
- **critic-b2 N1**, low, open: `docs/milestones/legacy-io-and-seam.md` lines 66–69 (Temporary
  behavior, draft) still describe the deleted baselines as live: "The keys above 0 are exceptions
  with an item in the table `[numbers]` of their baseline (#229). A key at 0 keeps its line at 0
  until the merge" and "The item of `parent_doors` ends at 3 (decision D2)". Fix: the past tense,
  or "The keys and their items went with ADR 0051"; the doors rule is already in Acceptance. No
  file is left to edit, so no agent can act on it.
- **critic-b2 N2**, low, closed in the integration: the message of `5d4d9da7a` (clone `rmg`) named
  acceptance items that the trimmed text of `legacy-io-and-seam.md` does not have; the squash
  `01dc207a` says what the diff does and drops the claim "No live text of a document names a
  removed check".
- **critic-b, observation:** `exceptions::the_script_reads_the_issues_of_the_check` lost
  `assert!(!listed.is_empty())`; the equality check stays and
  `a_closed_issue_of_an_exception_fails_in_ci` covers the reading of an issue.

### The CI fact

CI of `ci/chain-tip` `d0b2b75a` (on `1a87459c`) passed every job, also macOS and `description`;
`baselines` failed only by the eight known `information.*` gates of the graph baseline.

## The CLAUDE.md files of the crates and the row 20 kit (2026-12-26)

The decisions of the user of 2026-12-26: a `CLAUDE.md` with the bar of each crate (`33cd192b`),
and a self-contained kit for the manual pass, `row20/` (`9edb7db8`). The critic of the files,
[critic-claude-md](critics/critic-claude-md.md), accepted them with seven low findings, each
open here by the rule that a low finding goes to the handoff:

1. `AGENTS.md`: "Each crate has a `CLAUDE.md`" — the root package has none; read "each crate of
   `crates/`".
2. `crates/zendo-tea-demo/CLAUDE.md`: the root depends on the demo; `MAY_USE` has no row for the
   root, and `the_demo_uses_no_zendo_code` holds "only `main` names it".
3. `crates/zendo-platform/CLAUDE.md`: the hooks of `testing` are not "std only"
   (`platform/testing.rs` uses `tokio::time::Instant`; its own doc comment says the same wrong
   thing).
4. `crates/zendo-core/CLAUDE.md` and `crates/zendo-test-support/CLAUDE.md`: the limit "a wait
   helper under a name that `clippy.toml` does not list" applies today:
   `testing::host::{spawn, sleep, channel, recv_timeout}` are not banned for the core.
5. `crates/zendo-core/CLAUDE.md`: "no crate of IO" means no direct dependency; crossterm comes
   through ratatui, and `clippy.toml` bans its calls.
6. `crates/zendo-base/CLAUDE.md`: a test of base may print and use `dbg!`
   (`allow-print-in-tests`, `allow-dbg-in-tests`).
7. `crates/zendo-runtime/CLAUDE.md`: A6W-8 is a row of ADR 0050, not a requirement of a
   specification.

The kit was tested into `/data0/tmp-s4/manual-pass-kittest` (setup twice, the second a removal
and rebuild; a process guard and a refused path; every check ran with the expected FAILs), then
deleted. No `CLAUDE.md` was added at the runtime pillars: the crate file holds their bar.

## For the plan (no new tickets)

- The chip column layout chooses by the shape of the text (rows with different leading empty
  cells, code with one tab inside a line). A cleaner rule needs a mark on the chip of where it
  came from.
- One point of the drop of `tea_components_without_shape` comes from the layout: `composer` has no
  folder.
- After a key typed ahead, a prompt that changed since the last command stays in the typed
  command.
- Typing ahead faster than the shell echoes can lose the last characters of a command.
- An outside-in test with the mock agent of esc that cancels a waiting permission request:
  `Conn::cancel` has no test.
- A new thread that drops its queue, or a removed thread, gives no `Withdrawn`: the say arrow stays
  until esc or the exit of the agent.
- Between esc and the end of the turn, a pick on the open question is dropped.
- C5: the runtime tests that use `core::times` need a home (C2 or C3 decides).
- `c0-details.md` names `core::ui::memo`, which C1 moved to `text::memo`.
- The GitHub macOS runners drop jobs for capacity ("not acquired"), on `macos-latest` and on
  `macos-15`: a part may need a manual rerun.
- `move_as_title` should become a real message.
- Under one look number, an older fact can arrive after a newer one; the next look heals it.
- The perf slowdowns of step 5 (document-50-mb writes +34 %).
- S5: the two probe tests that timed out at 30 s on the base are not defects: each probe had a
  wrong setup. The heading link in a new note: the typed lines start on row 2 after `# ` and an
  empty line (FLOAT-17), so the cursor on row 2 sat on the title; with the cursor on the link, on
  row 4, the jump works. The ctrl-click after a new line: the mock language server answered only
  at the old position (LSP-17); zendo sent the right position, and NAV-8 shows "no definition".
  Evidence: `/data0/tmp-s4/probe-defects/0001-*.patch`.

