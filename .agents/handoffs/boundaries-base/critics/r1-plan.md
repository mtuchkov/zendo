# R1: ratchets to zero, the follow-ups and the large removal (plan, revision 4, at `232afa14`)

Status: draft; each default is auto-approved for the final review of the user. Revisions 1–3:
`r1-plan-rev1.md`, `r1-plan-rev2.md`, `r1-plan-rev3.md`; critics: `critic-r1-plan.md` (answers in
§8), `critic-r1-plan2.md` (§9), `critic-r1-plan3.md` (§10). Parts 0 and 1 are unchanged from
revision 3: no finding of round 3 touches them. The commit of each of the 217 decisions:
`r1-plan-items-232afa14.txt`.

## 1. Base and scope

- Measured at `232afa14` (boundaries/base with agent passes 12–13; clone `/data0/tmp-s4/s6/r1plan`):
  `graph_decisions_outside_owner` 217, `tea_components_without_shape` 22, `parent_doors` 24. The
  217 members equal those of `36bcd19a` line for line. The documents passes 8–9, the S6 removal and
  P1 change no count of the three keys. The first commit of each part measures again at its base
  and updates `r1-plan-items-232afa14.txt`.
- The nine numbers that stay above 0 (11.4): `graph_cross_edges` 1189, `graph_core_cross_edges`
  262, `graph_split_structs` 52, `graph_public_model_fields` 130, `graph_root_fan_out` 24,
  `graph_component_cycle_cut` 5, `graph_top_cycle_cut` 23, `tea_components_without_alone_test` 3,
  `tea_edges_through_the_root` 48. Each commit message of R1 records them; none may rise.
- **No number may rise.** `baseline-check.sh` has no approval for a rise, so a step that would raise
  a number is reordered or dropped, and its item stays open (§6).
- **A key that does not reach 0** (D6 of the orchestrator): it gets no strict switch; its
  remainder, item by item, goes to the plan line and to the user's final review. The gate PR gets
  no extra line for it unless 12a or 12b cannot go without one; then the line is named in §6.
- PRs, stacked: **R1** (parts 0–11.3) on the S6 tip, beside P1 → **12a** on R1 after P1 → **gate**
  (11.4), prepared as a draft at the start of R1 and rebased before 12b → **12b** on the gate PR.

## 2. The members

### `parent_doors` 24 (probes: rev 1 and `crit-r1plan2-door.log`)

| Doors | Parent | What they are | Fix |
| -- | -- | -- | -- |
| 20: `library/disk.rs` 7, `ops.rs` 7, `new.rs` 4, `field.rs` 2 | `Library` (holds `Peek`) | `pub(super)` methods of `Library`; they count only because `library.rs:324-331` declares the four modules `pub(in crate::core::docs)` | the four modules become private (3.1; measured 24 → 4, the check unchanged) |
| 3: `editor/geometry_notes.rs` `reserve`, `annotate`, `comment` | `Document` | `Document` counts as a parent only because it holds base `text::markdown::kept::Kept`, which has `fn update` and so counts as a model; `Kept` is no model of a component | the parent search follows its rule (3.2) |
| 1: field `keys` of `App` | `App` | `core::ui` reads it in 14 files, 20 calls of 5 methods; 3 test writers | private (3.3) |

**The four modules are no components** (ADR 0048; `pillars.rs` `kids_of`: a declared module is a
child component only when it defines a model, a type with `update`). Evidence at `232afa14`:

| Module | Lines | Its items | `struct`/`enum`/`fn update`/`fn view`/`Msg` |
| -- | -- | -- | -- |
| `disk` | 277 | `impl Library` (24 methods, e.g. `structure_warning`, `worktree_of`, `is_there`, `prompt_text`); `struct Watch` (3 private fields) with `impl Watch` (`seen`, 3 more) | 1 hit: `pub(in crate::core) struct Watch` at 239, a plain record with no `update`, no `Msg`, no view; only `library.rs:81` names it (`disk: disk::Watch`) |
| `field` | 19 | `impl Library` (2 methods) | 0 |
| `new` | 85 | `impl Library` (4 methods); free `inside`, `title_of_name` | 0 |
| `ops` | 290 | two `impl Library` (15 methods: 12 + 3); free `parent_and_part`, `complete_folder`, `rename_target`; `type Folders = HashMap<…>`; `mod tests` | 0; only `library.rs:46` names `ops::Folders` |

No file outside `library` names a path through the four (`grep` of `library::{disk,field,new,ops}`
in `crates/`, `src/`, `tests/`: none). The component tree shows `peek` as the only child of
`library`, before and after. So `mod disk;` hides no component and drops no number falsely.

### `tea_components_without_shape` 22, all "no view"

| Pillar or root | Components |
| -- | -- |
| codenav (nav) | `comments`, `hover`, `occ` |
| docs | `peek`, `link_open`, `whose` |
| agent conversation | `chat_input`, `composer`, `hold`, `images` |
| agent background work | `jobs`, `meta`, `recaps`, `reviews`, `titles` |
| agent sessions | `board_link`, `names`, `side_chats` |
| children of the root | `attention` (media), `codex_trust` (machine), `key_seq`, `tips` (screen) |

### `graph_decisions_outside_owner` 217

- In the pillars, 30: agent 8, docs 21, codenav 1. In the root, 187 items in 155 functions: 135
  read one pillar, 20 read two or three.
- **Routing facts** (D-R1-2): 37 root items read only facts that choose a receiver. Each was read
  in its code and judged by the one-pillar test (D4): 23 only pick a receiver, keep the root's own
  focus or tell where the screen is, and the copy clears them; 14 build a message of a pillar from
  that pillar's own facts and move into the pillar.

| Verdict | Items |
| -- | -- |
| copy (23) | `chat::attach_tree_file` (focus back after the panel opens), `chat::paste_in` (2: the receiver of a paste), `code_nav::hover::moved` (focus), `count::count_selection` (the pane that a count of the root names), `find::find_said`, `find::open_find_with` → agent (the root keeps the full-screen session for the way back), `find::track_recent` (2: whether the note shows), `input::key_screen`, `jumps::click_back`, `note_tabs::click_tab` (a float takes the press), `mouse::mouse_in` (2), `mouse::press`, `mouse::wheel` (2), `read::read_action` → agent (the back key goes to the chat), `selection::add_line_to_chat` → agent, `selection::add_to_chat`, `selection::mouse_to_chat` → agent (focus back), `terminal_mouse::press_in_session` (2) |
| agent pillar (5) | `chat::toggle_chat` (`agent::Msg` toggle: hide and unpin, or show; the root keeps only its focus from `Shown`), `cli::forks::fork_slot` (the agent reads its own hold), `info::split_document` → agent, `spec::send_to_spec` → agent, `syntax_question::ask_agent` (the agent takes the question or answers that its chat does not open; the root flashes the answer) |
| docs pillar (9) | `delta::key` (docs ignores a start of write mode while writing), `field_keys::clipboard` (docs drops a paste with no editor), `files::start_write` (docs chooses held text or a copy), `files_open::place_when_open`, `files_open::shown`, `find::open_find_with` → docs (docs saves on leaving), `fit::fit` (the root always gives the float rect; docs uses it only with a float), `float::open_float`, `terminal::open_terminal` (docs keeps write mode; the look closes by the copy) |

## 3. How a decision moves, and what is forbidden

- **One pillar:** the pillar gets the message and decides in its `update`, or gives the message
  from a method of its own (ADR 0048 rule 2); the root forwards. This holds for every pillar.
- **Two pillars (D-R1-1):** the pillar whose state changes decides. The facts of the other pillar
  reach it in its message, which the root builds from an out-message of the other pillar, never
  from a query. The root decides only on its own data.
- **Routing facts (D-R1-2):** only the facts that choose a receiver: which pane is shown or in front
  (`chat_shown`, `full_screen`, `pane_slot`, `hold`), write mode, an open float, an open look
  overlay, the focus of the terminal. Each pillar tells them by `Out::Shown(<base record>)` after
  an `update` that changed them; the root keeps them in `app::shown`. A root function that reads
  the copy only picks the receiver, keeps its own focus or names its own count; a test of each item
  pins it. No path, no text, no document key in the copy.
- **Forbidden** (each critic checks every item that leaves): a read moved into a root helper that
  gives no message; an owner method that only packs a fact into a type named `…Msg`/`…Out`; a
  rename that only dodges a suffix or a key; state moved into `shared`; a component removed, folded
  into its parent or hidden by a bare `mod`; a change of a check that only lowers its number; a
  `view` that no parent view and no draw calls; a new non-private method that takes `&mut` of a
  parent or of a child model.
- **Tests first:** a unit test of the owner (COMP-4) that fails before the move. Flow tests change
  only paths; the 20 snapshots stay byte-equal.

## 4. Commits

Each commit passes the full check alone, regenerates `tests/app-graph.*` and raises no number.
The decision count after each commit comes from `r1-plan-items-232afa14.txt`.

**Part 0. Documents** (drafts): `pillars.md`, the revision after P1's rev 7: PILLAR-11 (the
receiver decides with the facts in its message), PILLAR-6 kept, PILLAR-7 proposed retired at 12b;
`seams.md` revision 5 replaces the decision of S5 (D-R1-1); `review-of-the-user.md` gets each item
of §6, and the need of the gate PR.

**Part 1. Follow-ups (a)–(c)** (checks only, no graph change)

1. (b) `code_only` reads `br"…"` and `cr"…"` as raw strings. Tests first: `br"\"`, `cr"\"`; the
   plant `lib_brplant.rs` in base fails `the_core_uses_no_io`.
2. (a) L: doc lines of an item join across lines that hold only an attribute, as in rustdoc.
3. (a) M, N2: a fence after `>` or after a list marker counts; an open fence fails.
4. (a) P: a metavariable in attribute position fails, but `$(#[$x:meta])*` passed on from the
   matcher (`keys/act.rs`), whose lines the check reads at the call site.
5. (c) `include!` and a `#[path]` that leaves `src`, in base or the core, fail; each planted.
   `include_str!` and `include_bytes!` stay: they carry data, no tokens (7 uses: keymaps, syntaxes,
   prompts). ADR 0049 Limitations says so and loses the five items.

**Part 2. Follow-ups (d), (e)**

1. (d) `tests/code_nav/language_servers.rs` and `tests/tree_worktrees/forks.rs` wait for the
   status that NAV-4 shows or for the request that the runtime gets; then `CodeNav::state` and
   `pub use … State` go (13 → 12 names). A state that no screen shows keeps the fact, named.
2. (e, after P1) `docs/disk_tests.rs`, `runtime/docs/tree_git_base_tests.rs`, `disk_look_tests.rs`
   (★ after P1 commit 14) → root `tests/`.
3. (e) `agent/api/cli_tests.rs`, `session/mod_tests.rs`, `procs/procs_tests.rs`.
4. (e) `setup/config/agent_env_tests.rs`, `setup/sync/{git,mod,land}_tests.rs`, `perform_tests.rs`
   (where P1 left it), `terminal_tests.rs`.
5. (e) Guard, test first: `external_programs.rs` fails on `Command::new` in a unit test under
   `crates/` (ADR 0049, Tests); a planted one fails it.

Each moved test drives the runtime through its effects and answers. No item is widened for a test:
where a test cannot move without a wider item, it stays where it is, and the commit and the plan line
record it.

**Part 3. `parent_doors` 24 → 0** (the door check and its fixtures stay unchanged)

1. Test first: the baseline set to 4 fails. `disk`, `field`, `new`, `ops` become private modules of
   `library.rs` (S6 narrowing; `Watch` and `Folders` stay reachable to `library.rs`). 24 → 4. The
   message quotes the evidence of §2 that none of the four is a component.
2. The parent search follows its rule, "each model that holds a model of another component"
   (`core-baseline.toml`): `parent_models` (`app_graph.rs:217`) takes as a child only a model that a
   component of the core owns (`tea::owner`), so a base type with `fn update` makes no parent. Test
   first in `the_parents_are_the_models_that_hold_a_child`, both sides planted: a core model that
   holds a base type with `fn update` is no parent; a core model that holds a core model of another
   component is. Only the door check reads `parent_models`. 4 → 1. If a critic finds that the rule
   does count `Kept` as a model of a component, the step is replaced by the rename `Kept::update` →
   `remake`, with its argument: `Kept` has no message and no view, and the view preparation calls it.
3. `App.keys` private. Root functions give the view the labels and hints it draws (facts, no
   `&Keymap` leaves `core::app`), in an existing root module whose free code already holds each
   `keys::` pair of the moved code (`keys::Keymap`, and any of `keys::seq`, `keys::actions::fn` or
   `KeyCode` that it names), so no pair is new and the 14 `core::ui::*::fn → keys::Keymap` pairs go.
   Where no root module holds a pair, that computation stays in `ui` and gets only the labels. Writers:
   `rekey.rs` stays; the tests (`after_tests.rs:59`, `files_apply_tests.rs:1950`,
   `exit_tests.rs:845,953`) set the keymap by the rekey message or the config of the test. 1 → 0.
4. Strict: `parent_doors = 0` stays, its `[numbers]` item goes; `governance_exceptions` −1.

**Part 4. `tea_components_without_shape` 22 → 0** (D-R1-3). Each view gives a base record of what
the draws read of the component today; the parent's view composes it in place of those queries;
test first per component. A component whose facts reach no draw keeps its item (§1, a key that
does not reach 0); none is folded.

1. codenav: `comments`, `hover`, `occ`. 22 → 19.
2. docs: `peek`, `link_open`, `whose`. 19 → 16.
3. agent conversation: `chat_input`, `composer`, `hold`, `images`. 16 → 12.
4. agent background work: `jobs`, `meta`, `recaps`, `reviews`, `titles`. 12 → 7.
5. agent sessions: `board_link`, `names`, `side_chats`. 7 → 4.
6. root children: `attention`, `codex_trust`, `key_seq`, `tips`. 4 → 0; strict, item goes,
   `governance_exceptions` −1.

**Part 5. Decisions in the pillars** (the child decides; the parent gets facts by outs)

1. codenav `CodeNav::hover → lsp`. 217 → 216.
2. agent: `sessions_update`, `asks::unasked`, `said::conversation_said`, `settle::settle`,
   `job_tick`, `name_question`, `name_tick`, `ChatPane::label_image`. → 208.
3. docs storage (9). → 199.
4. docs navigation and loads, with `Library::peek_said` (6). → 193.
5. docs group: `keep_both`, `library_news`, `load`, `loaded_into_editors` (2), `storage_said`.
   → 187.

**Part 6. Routing facts** (D-R1-2), tests first: each pillar tells `Shown` once per change and not
when nothing changed; the root routes a key by the copy.

1. docs tells write mode and the open float; agent the pane facts; media the focus; look its
   overlay. The root keeps them.
2. The 23 "copy" items of §2, each pinned. 187 → 164.

**Part 7. Root → docs, editor and reader** (with 7 of the 9 docs items of §2; `fit::fit` is in 8.1,
`find::open_find_with` → docs in 10.4)

1. `write`, `write_rows`, `write_large`, `wake`, `undo`, `delta`, `field_keys`, `files`, `float`,
   `terminal::open_terminal` (15). → 149.
2. `read::*`, `cursor_map`, `tasks`, `jumps` (10). → 139.
3. `files_apply`, `files_open`, `conflict`, `tree`, `new::start_step` (12).
   → 127.

**Part 8. Root → docs, layout and the asks of the agent jobs**

1. `fit::*` (12). → 115.
2. `note_tabs` (6; `click_tab` is a copy item), `version` (3). → 106.
3. `work::meta`, `work::title` (docs decides the need and gives an out; the root forwards). → 97.
4. `work::recap`, `work::review`, `ask_about_delta`, `ask_delta_head`, `lay_recaps`, `visit_ended`.
   → 89.
5. `info::scan_tree`, `worktree::key_confirm`, `link_open::{ask_link, open_link_at_editor}`,
   `cli::send_to_cli`, `spec::{float_to_spec, note_to_spec}` (7). → 82.

**Part 9. Root → agent and codenav** (with 3 of the 5 agent items of §2; `split_document` and `send_to_spec` are in part 10)

1. `side_chat` (9), `cli` (5). → 68.
2. `chat_keys` (one pillar), `events`, `questions`, `background::place` (12). → 56.
3. `terminal`, `steps`, `transcript_mouse`, `watch_limit`, `worktree`, the one-pillar `selection`
   and `find` items, `link_open::open_link_at_transcript`, `spec::spec_into_input`,
   `syntax_question::ask_agent` (13). → 43.
4. `code_nav::*` that read docs: docs gives the ask by an out, codenav decides (9). → 34.
5. `chat::toggle_chat`, `attach_pasted_image`, `saved_for_question`, `mouse::place_reader` (4).
   → 30.

**Part 10. Two pillars** (D-R1-1), on pairs that `tea_edges_through_the_root` holds today
(docs ↔ agent, docs ↔ codenav, codenav → agent); a step that needs a new pair is dropped and its
items stay (§1).

1. `prompt_text` (3), `send_input` (2), `chat_keys::back` (3), `send_to_spec` (2). → 20.
2. `split_document` (2), `read_action`, `add_line_to_chat`, `mouse_to_chat` (docs items),
   `title_on_close` (2). → 13.
3. `code_nav::comments::seen` (2), `lsp::seen` (2), `decor_ask::ask` (2). → 7.
4. `board_send` (3), `open_find_with` and `track_recent` (docs items), `key_panes` (2). → 0.
5. Strict: line at 0, item goes, `governance_exceptions` −1.

**Part 11. Before the removal**

1. `model_cells` 2 → 0: `WALKED` (`items_index.rs`) becomes a count that the walk gives; `Wanted`
   (`find/list.rs`) an explicit set passed down. Strict: line at 0, item goes. No clippy ban.
2. `Driver::arrange` goes (only `driver_tests.rs` calls it; after P1 commit 1).
3. (after P1) `frame_reads` 3 → 0: `fit::draw` moves into `core::ui`, with the view (MOUSE-2).
   Strict, item goes.
4. **Gate PR**, prepared as a draft at the start of R1, rebased before 12b (D-R1-12): test first,
   `app_graph/failure.rs` (`INFORMATION`, `ungated_problems`) reports the nine keys as information;
   the nine move to `[information]` and lose their `[numbers]` items (−9); `governance_exceptions`
   moves to the head of `tests/lists-baseline.toml`, and `exceptions.rs` reads it there. Its body
   lists the nine `Exception approved: information.<key>` lines as the user's to write (G1).

**Part 12a. The removal that needs no line** (own PR on R1, after P1; it waits until
`parent_doors`, `frame_reads` and `model_cells` are 0, since it deletes `core-baseline.toml`)

1. The kept checks and the helpers that they and `app_graph` share move to
   `crates/zendo-checks/tests/governance/tea_rules.rs` and its children: `sources`, `paths`,
   `members`, the group scan of `pillars.rs`, `Models`, `of_tests`, `type_name`, `cells`;
   `app_graph` and `doc_tests.rs` import them from there. Each kept check becomes strict (asserts
   no item; its key name stays in its test); `long_queues` (empty) becomes a strict check. The S6
   guard `a_pillar_declares_each_component_visibly` (`hidden_components`, with its fixtures
   `a_private_module_with_a_model_*_fails_the_guard`) and `the_shared_types_name_no_component` move
   too: the graph runs until 12b, so a bare `mod` must still fail. The doc comments that name
   `core_source.rs`, `core_update.rs` or `core-baseline.toml` (`zendo-test-support/src/testing.rs`,
   `testing/waits.rs`, `zendo-base/…/latest_tests.rs`) name `tea_rules.rs`. New,
   test first: `shared_holds_no_model` ports both halves of `graph_shared_models_and_decisions`
   for the non-test files of base `core/shared`: no `fn update`, and no function that gives or
   builds an enum named `…Cmd`, `…Msg`, `…Out`, `…Cmds`, `…Commands`; a planted `fn update` and a
   planted builder each fail it. About 3,400 lines, measured in the commit.
2. ADR 0050 (draft, number checked above `origin/main` and open PRs): the compiler and the kept
   checks hold the rules of the core; the numbers of `core-baseline.toml` retire. `model.md` and
   `components.md` keep their acceptance names and name `tea_rules.rs`; `core-and-runtime.md`
   references. AGENTS.md: the lines on `core_source.rs`, `core_update.rs` and
   `tests/core-baseline.toml` (226–227) name `tea_rules.rs` and its strict checks, and the example
   of a baseline (398) names another baseline; `.skills/tea-component` and `.skills/zendo-boyscout`
   change their lines on the core checks. The graph lines wait for 12b.3. The AGENTS.md change is a
   user item (§6), done in the branch.
3. `core_source`, `core_update`, `pillars` and `tests/core-baseline.toml` go (about 2,600 lines);
   each row of §5 with its proof in the message.
4. Type pins in a unit test of the core name VIEW-1, one per view entry:
   `let _: for<'a, 'b, 'd> fn(&'a mut Frame, &'b App, At, Pass, &'d Decor) -> Cache<'d> = ui::draw;`,
   the same for `ui::draw_over` (`fn(&mut Frame, &App, Cache<'d>) -> Cache<'d>`) and for
   `fit::draw` after 11.3. A planted `&mut App` in each fails its pin.

**Part 12b. The graph removal** (own PR on the gate PR; waits for G1)

1. ADR 0050 gains the graph; `pillars.md` PILLAR-7 retired (user item).
2. `app_graph` (13,005 lines), `graph_changes`, `.githooks/graph-changes.sh`,
   `.github/workflows/graph-changes.yml` (actionlint), `tests/app-graph.md`, `.dot`, `-top.dot`
   and `tests/graph-baseline.toml` go (about 21,000 lines); the information branch of
   `baseline-check.sh` and its tests go.
3. AGENTS.md (the graph lines of Architecture), `.skills/tea-component` and `.skills/zendo-boyscout`
   part I (the architect starts from the diff of the pillar `mod.rs` files), the common rules of the
   briefs. `tea_rules.rs` drops `a_pillar_declares_each_component_visibly` with the graph (G4).

Rejected: deleting the graph check while `graph-baseline.toml` keeps nine frozen numbers. No test
checks that a key is still computed, so it would pass CI, but it is a way around #229.

## 5. What holds each removed check

| Check or key | After | Proof (planted, reverted) |
| -- | -- | -- |
| MODEL-2 handles (`the_model_holds_no_handle`, acceptance of `model.md`) | kept, `tea_rules.rs`, same name | a `Sender` field in a core model fails it |
| MODEL-2, COMMAND-6 commands (`the_model_holds_no_command`) | kept, same name | a `Vec<Cmd>` field in a core model fails it |
| MODEL-2 cells (`model_cells` at 0) | kept, strict | a `Cell` field fails it |
| CORE-4 (`the_tests_of_the_core_wait_for_nothing`) | kept | a `waits::Signal` in a core test fails it |
| A6W-8 (`the_models_outside_the_core_are_pure`, with the five runtime files) | kept | IO in the windows model fails it |
| COMP-2 `a_component_names_no_neighbor` (acceptance, `components.md`), MODEL-3 `only_update_changes_the_model` (acceptance, `model.md`), KEYMAP-5 key literals, TICKET-1 `each_answer_of_the_runtime_has_a_ticket_or_a_reason` | kept, strict | their own tests move with them |
| PILLAR-6, `graph_shared_models_and_decisions`; COMP-2 `the_shared_types_name_no_component` | base below the core; new `shared_holds_no_model`, both halves (12a.1); `the_shared_types_name_no_component` kept until 12b, then the compiler | a core path in base: E0433; a planted `fn update` and a planted message builder in `shared` fail the check |
| The S6 guard `a_pillar_declares_each_component_visibly` | kept in `tea_rules.rs`, strict, until 12b; then dropped with the graph (G4) | a private module with a model in a pillar fails it (its fixtures) |
| CORE-1 `graph_core_to_io` (at 0; gone already if the S6 removal took it) | the compiler: zendo-core does not depend on zendo-runtime | a planted `crate::runtime` path in the core: E0433 |
| VIEW-1 (`view_takes_mut_app`) | the compiler, with the pins of 12a.4 | a `&mut App` in a view entry fails its pin; a helper with `&mut App`: unused fails `dead_code`, called from a view entry fails E0308 |
| MSG-2, `tea_runtime_past_update`, `tea_tests_past_update` | the narrow interface of the core (C4) | a runtime call and a `tests/` call of a core handler: E0603 |
| MODEL-3 `test_arrange` | `arrange` is gone (11.2) | a planted `arrange` call: E0599 |
| The children of a pillar are components | S6 visibility; the group scan stays in `tea_rules.rs` | a path into a pillar module from outside: E0603 |
| `graph_platform_to_pillar` | the platform crate (P1) | a pillar path in the platform: E0433 |
| PILLAR-1, PILLAR-4, PILLAR-11, PILLAR-17 | no check today (PILLAR-4: unit tests in `agent/wrap_tests.rs`, S6 visibility) | review only (G4) |
| `frame_reads`, `app_methods`, VIEW-4, S13B-3, `each_answer_of_a_command_goes_into_a_latest` | decision: dropped | none: G4 |
| `parent_doors`, `graph_decisions_outside_owner`, `tea_components_without_shape` at 0, PILLAR-7 | decision: dropped | none: G4 |
| the nine numbers of 11.4 | information, then dropped in 12b | G1 |

## 6. Stops, gates and user items (none done by an agent)

- **G1:** the nine `Exception approved: information.<key>` lines in the body of the gate PR. Only
  the user writes them; the need goes to `review-of-the-user.md` in part 0, to be asked in the
  review where the user approves the merges into `main`. G1 blocks only 12b.
- **Lines that may join G1, only if unavoidable:** a key of R1 that stays above 0 when 12b deletes
  the graph (`graph_decisions_outside_owner`, `tea_components_without_shape`) needs its own
  `information.<key>` line; `parent_doors` above 0 at 12a.3 needs `information.parent_doors` (12a
  then waits for the gate PR). Each is named here when it happens; the default is to reach 0.
- **Stops:** a rise of `tea_edges_through_the_root` (part 10 keeps to the pairs of today) or of
  `graph_cross_edges` (3.3 places the label functions where a pair exists). Such a step is dropped,
  and its items stay, named for the user.
- **G4 (final review):** dropping the checks marked "decision" in §5.
- **User items:** D-R1-1 (replaces the decision of S5 in `seams.md`); PILLAR-6 kept, PILLAR-7
  retired (both from the user, 2026-12-16); the parent-search fix (3.2); any component whose view
  finds nothing to draw; AGENTS.md and the two skills, the core lines in 12a.2 and the graph lines
  in 12b.3; ADR 0050.
- No `project-structure.toml` change; no book change. ADR 0040 (completed) and ADR 0045 (approved)
  stay unchanged; their revision goes to the user.

## 7. Where R1 touches P1

| Place | P1 | R1 |
| -- | -- | -- |
| `tests/app-graph.*`, `graph-baseline.toml` | every commit | every commit: rebase by regenerating; squash, full check on the tip |
| `governance_exceptions` | 85 → 84 (commit 14) | −5 strict items; −9 in the gate PR; the later one counts again |
| `pillars.md` | rev 7 (commit 0) | the next revision (part 0) |
| ADR 0049 | layer row | Limitations (part 1) |
| AGENTS.md | IO line (commit 20) | core-check lines (12a.2), graph lines (12b.3) |
| `core_source.rs:689`, `wrappers.rs` | checklists of commits 13, 21 | `core_source` goes in 12a, after P1 |
| `exit_tests.rs:845,953` (`app.keys = …`) | the file moves (P1 commit 18) | 3.3 rewrites the writers; whoever lands second follows the file |
| runtime tests that start programs | `tree_git*` (commit 19), ★ `disk_look` (commit 14) | the rest (part 2) |
| `Driver`, `fit::draw` (the seam) | driver to the root (1), binding to the root (13) | 11.2, 11.3, 12a.4 after P1 |
| `graph_platform_to_pillar` | to 0, strict (commit 14) | its line leaves in 12b, base at 0 |

Parts 0, 1, 3–10 and 11.1 touch only the core, base and the checks: they run beside P1.

## 8. Answers to the critic (round 1)

| ID | Answer |
| -- | -- |
| F1 | Option (b): no clippy ban; `model_cells` to 0 by two real fixes, then a strict kept check |
| F2 | `the_model_holds_no_handle` kept with its name and `HANDLES` |
| F3 | `the_tests_of_the_core_wait_for_nothing` kept |
| F4 | The pure-model check kept with its five runtime files |
| F5 | The copy holds only routing facts; round 2 extended the test to every pillar (§9 D4) |
| F6 | G2 and G3 are stops; the gate PR is prepared at the start; the nine numbers go into each commit message |
| F7 | 12a.1 makes each kept check strict, `long_queues` too |
| F8 | 12a.1 moves the shared helpers first |
| F9 | Superseded in round 2: the four modules become private (§9 D1) |
| F10 | Superseded in round 2: the parent search is fixed; the rename is the fallback (§9 D2) |
| F11 | 3.3 and §7 list the writers; no setter |
| F12 | Superseded in round 2: higher-ranked pins (§9 D8) |
| F13 | 11.4 changes `failure.rs`, test first |
| F14 | No fold |
| F15 | The PILLAR rows are in §5, the user items in §6 |
| F16 | 14 files, 20 calls of 5 methods |
| F17 | The claim is gone |
| F18 | Part 2 names the fallback |
| Gate G1 | 12a with no line; 12b on the gate PR; the frozen-file loophole rejected |

## 9. Answers to critic 2

| ID | Answer |
| -- | -- |
| D1 | Taken (decision of the orchestrator): 3.1 makes `disk`, `field`, `new`, `ops` private modules of `library.rs` (measured 24 → 4); the door check and the fixtures `only_a_private_part_of_the_group_is_home` and `a_type_of_the_same_name_in_a_sibling_is_no_door` of #363 stay unchanged; D-R1-4 and its Peek fallback are gone. §2 quotes, module by module, that none of the four is a component (no model, no `Msg`, no `update`, no view; `kids_of` takes a module as a child only when it defines a model), so the bare `mod` hides nothing |
| D2 | Taken: 3.2 fixes `parent_models` to its rule ("a model of another component"), test first with both sides planted; only the door check reads it. Fallback if the rule counts `Kept`: the rename with its argument |
| D3 | Taken: only `include!` and a `#[path]` out of `src` are refused; `include_str!`/`include_bytes!` stay, and ADR 0049 says they carry data |
| D4 | Taken: the one-pillar test is applied to all 37 routing items, both pillars; §2 lists each verdict (23 copy, 5 agent, 9 docs). `toggle_chat` becomes an agent message; `fork_slot`, `ask_agent`, `split_document`, `send_to_spec` move to the agent. `count_selection` is now "copy": its count is data of the root, and write mode only picks the pane it names |
| D5 | Taken: `r1-plan-items-232afa14.txt` gives each of the 217 items its commit; every count of §4 comes from it (5: 30, 6: 23, 7: 37, 8: 45, 9: 52, 10: 30). Part 10 no longer names `paste_in`, `mouse_in`, `wheel`, nor the agent items of `open_find_with` and `track_recent` |
| D6 | Taken (decision of the orchestrator): §1 states the fallback (no strict switch, the remainder to the user's final review); §6 names the lines that would join G1 only if unavoidable; 12a waits for `parent_doors` 0 |
| D7 | Taken: 12a.1 writes `shared_holds_no_model`, test first, with both halves ported and both planted |
| D8 | Taken: 12a.4 pins higher-ranked types for `ui::draw`, `ui::draw_over` and `fit::draw` |
| D9 | Taken: `the_model_holds_no_command` is kept with its name |

## 10. Answers to critic 3

| ID | Answer |
| -- | -- |
| N1 | Taken: 12a.1 keeps `a_pillar_declares_each_component_visibly` with its fixtures and `the_shared_types_name_no_component` in `tea_rules.rs`, strict, until 12b; §5 has both rows; 12b.3 drops the guard with the graph (G4) |
| N2 | Taken: the AGENTS.md lines on the core checks (226–227, 398), the lines of the two skills on the core checks, `model.md`, `components.md` and the doc comments of `testing.rs`, `testing/waits.rs` and `latest_tests.rs` change in 12a (12a.1, 12a.2); the AGENTS.md change is a user item in §6, done in the branch; the graph lines stay in 12b.3 |
| N3 | Taken: Part 7 holds 7 of the 9 docs items; `fit::fit` is in 8.1, `find::open_find_with` in 10.4 |
| N4 | Taken: `disk` has 24 methods on `Library`, `ops` 15 (12 + 3) |
| N5 | Taken: §5 has a row for `graph_core_to_io`, held by the compiler (planted `crate::runtime` path: E0433) |
| N6 | Taken: 3.3 requires the host module to hold each `keys::` pair of the moved code, else that computation stays in `ui` and gets only the labels |
| N7 | Taken: part 2 widens nothing for a test; a test that cannot move stays, recorded |

Parts 0 and 1 did not change in this revision.

## 11. Risks

- **Size:** about 56 commits; parts 6–10 change the root broadly. Each part gets a fresh critic.
- **A stale copy** routes a key wrong: `Shown` comes from one function after each `update` of the
  pillar; flow tests and snapshots run each commit.
- **Numbers that can rise:** `tea_edges_through_the_root`, `graph_cross_edges` (stops),
  `graph_core_cross_edges` (view records live in base), `tea_components_without_alone_test`,
  `model_changers`.
- **The parent-search fix** (3.2) lowers a key by a change of a check: it follows the written
  definition, has both sides planted, and a critic reviews it alone; the rename is its fallback.
- **Perf:** one compare of `Shown` per update; `perf-compare.sh` once on the top of the stack.

## 12. Open points (auto-approved for the final review of the user)

1. D-R1-1: the receiver decides with the facts in its message; replaces the decision of S5.
2. D-R1-2: the root keeps a copy of the facts that choose a receiver, nothing else; every pillar
   decision on its own facts moves into it.
3. D-R1-3: each component gets a view of what the draws read of it; none is folded.
4. D-R1-4: the four library modules private; the door check unchanged.
5. D-R1-5: the parent search follows its rule; the rename of `Kept::update` is the fallback.
6. D-R1-6: `keys` private, labels as facts from an existing root module.
7. D-R1-7: `CodeNav::state` goes unless a test needs it.
8. D-R1-8: the four doc forms are checked more strictly than rustdoc does; `include!` and `#[path]`
   out of `src` refused; `include_str!`/`include_bytes!` stay.
9. D-R1-9: tests that start a program live in the root `tests/`, guarded.
10. D-R1-10, D-R1-11: `model_cells` and `frame_reads` to 0 by real changes.
11. D-R1-12: the graph numbers become information in a gate PR, then go in 12b.
12. D-R1-13: §5: the handle, command, cell, wait, pure-model, neighbor, changer, key and ticket
    checks stay as strict syntax checks; the rest go by proof or by decision.
13. D-R1-14: a key that does not reach 0 gets no strict switch; its remainder goes to the user.
