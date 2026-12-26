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
- **Gate G1** (plan of R1, `/data0/tmp-s4/s6/r1-plan.md` §6): the nine numbers of the graph and
  TEA baselines that stay above 0 after R1 (`graph_cross_edges`, `graph_core_cross_edges`,
  `graph_split_structs`, `graph_public_model_fields`, `graph_root_fan_out`,
  `graph_component_cycle_cut`, `graph_top_cycle_cut`, `tea_components_without_alone_test` and
  `tea_edges_through_the_root`) become information in a gate PR (step 11.4), as the offer above
  says. That PR needs nine `Exception approved: information.<key>` lines in its body. Only the
  user writes them; no agent does. G1 blocks only part 12b of R1 (the graph removal) and the
  merge of the gate PR; the rest of R1 goes on without it.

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

