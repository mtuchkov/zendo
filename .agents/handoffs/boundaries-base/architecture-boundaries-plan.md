# Plan: real boundaries for zendo

Status: draft, waits for the decisions D1 to D6 below. Measured on 2026-12-23 on `318b8779`
(`refactor/pillars-guards`, the tip of the #177 chain) against `main` at `31f37065`.

**No merge.** Nothing in this plan merges into `main` or waits for a merge. All work is stacked on the
tip of the chain. The user alone decides if and when anything goes to `main`.

**Goal.** The compiler, not a test that reads source text, holds the boundaries of zendo; and each
place where two subsystems meet has one owner and one description.

| Part | Result | Starts when |
| ---- | ------ | ----------- |
| 1. A firm base | The tip of the #177 chain is frozen; the CI and tests of the seven flows pass | D1 is decided |
| 2. Crates | Five product crates and the checks in a crate of their own; a wrong dependency does not build | Part 1 is done; stacked on the tip |
| 3. Seams | Seven flows between subsystems, each with one owner | The descriptions: any time. The code: after step C5 |
| 4. Test by hand | The user walks the seven flows, once | All refactoring of parts 2 and 3 is done |

## Target principles

The user approved these principles on 2026-12-24. Each step of the plan moves the code toward them.

1. **The core decides, the runtime does** (ADR 0028). The core holds the model, `update` and the
   view, and does no IO. It asks for an effect with a `Cmd`. The runtime returns the result as a
   `Msg` with a ticket, and the core applies it only while the model waits for it (TICKET-1).
2. **Dependencies point down** (ADR 0049): `root → runtime → core → base` and
   `runtime → platform → base`. The compiler, not a test that reads source text, catches a wrong
   dependency. The root assembles the app: `main`, the mocks, doctor, the build values.
3. **Pure shared code lies at the bottom.** Base holds what several layers need, and touches no
   disk, network or process: the vocabulary of types, the text algorithms, the keys. A module that
   does both is split, as the clipboard was.
4. **Layers talk through a narrow interface.** The runtime sees the messages, the commands, the
   value types, the read-only queries and `init` of the core. The model is closed (ADR 0048). All
   other items of the core are visible only inside the core crate.
5. **A decision lives with its data** (ADR 0048). A component reads the data of another component
   through a `pub fn`, but does not decide for it. The root passes messages on and decides nothing.
6. **The core is built of TEA components.** Each component has its own model, messages, `update`
   and view. A component does not name its parent or a sibling. When it needs a change in a
   sibling, it returns an out-message, and the common parent decides which child gets it.
7. **Pillars change without knowing each other.** Three pillars, documents, agent and code
   navigation, stand on the screen. Machine setup and media are plain modules. A pillar names no
   other pillar.
8. **The owner of the data decides; pillars meet through messages.** A pillar decides on its own
   data, with facts of the ground and the messages of the other pillars. When its action needs a
   change in another pillar, it returns an out-message, and the root passes it on. The core has no
   module of `seams/`. Where one decision needs the data of two pillars, the nearest common parent
   decides it: the root (COMP-3), and the graph counts it (S5, 2026-12-24, auto-approved for the
   final review of the user). Each decision of the seven flows has one owner. A pillar gives out
   messages, events, facts and a view function.
9. **The runtime of a pillar translates, the platform executes.** The platform reads and writes
   files, starts processes, and runs the terminal and the event loop. The runtime of a pillar knows
   what a command of the core means and translates it into calls of the platform. The platform
   names neither the core nor a pillar; where it needs code above it, it declares a trait that the
   pillar implements.

Steps K1 and R1 come from the user's word of 2026-12-24, so that these principles hold with no
exception.

## Decisions for the user

D1 and D2 are enough to start. D7 is needed before S2.

| ID | Question | Default |
| -- | -------- | ------- |
| D1 | Stop #363 after the guards that are already written? | Yes, with one part kept: the narrow interface of a pillar moves to step S6. Dropped: PILLAR-5 to 0, the charters and their skill |
| D2 | Open one draft pull request from the tip to `main`, only to run the full CI? | Yes. The full CI runs only for pull requests to `main`. The draft says "for CI, do not merge" |
| D3 | Add a crate below the core for text and shared types? | Yes. It removes most of the cycle. It changes #191, which keeps text and core in one crate, and adds a layer to ADR 0045 |
| D4 | Create the top-level folder `crates/`? | Yes. This is a project structure change; the diff is shown in step C2 |
| D5 | Delete a source check once the compiler or clippy catches the same mistake? | Yes, one by one, each with a proof (step C6) |
| D6 | Which seam goes first? | "The agent changes the open document": it joins the two largest subsystems |
| D7 | Three pillars or six? | Three: documents, agent, code navigation. This changes ADR 0045, which the user approved, so only the user decides |

## Part 1. Prerequisite: a firm base

The base of parts 2 and 3 is one commit: the tip of the chain, frozen. It stays off `main`.

1. **Freeze.** Session 4 finishes the commit in progress and starts nothing new. The saved patch
   `363-door-parents.patch` is not applied. Record in a comment on #363 what stays undone and
   that the interface of a pillar moves to step S6.
2. **Remove the promises that D1 drops.** Six entries of `project-structure.toml` say "Its charter
   is the AGENTS.md of the folder", and no such file exists. Reword them. In `pillars.md`, mark
   PILLAR-5 and the requirements about charters (PILLAR-8 to -10 and -14 to -16) as not planned.
   Show both diffs to the user.
3. **Run the full CI once** on the whole chain, Linux and macOS, through the draft pull request of
   D2. Fix what it finds on the tip.
4. **Fix the real rise.** Compared with `main`, `component_neighbors` went from 0 to 8: fix the
   eight names. The other 8 items that `baseline-check.sh` reports are keys that became information
   only; they need a line from the user only if the chain ever goes to `main`.
5. **Speed.** Run `perf-compare.sh origin/main <tip>` on a quiet machine. The last run (#423) is
   older than the editor that draws itself and all the moves.
6. **Pin the seven flows of part 3 with tests** that drive the real app from the outside, before
   anything moves. List which flows have such a test today, and write the missing ones. They must
   pass, unchanged, after every step of parts 2 and 3. They stand in for the test by hand, which
   comes only in part 4.
7. **Mark the base** with a branch name that does not move. Parts 2 and 3 start from it.
8. **Decide the 17 open pull requests outside the tip** (it holds the other 168): #126, #127, #130
   to #138, #140, #141, #199, #200, #308 and #366. Part 2 moves almost every file, so take the ones
   that still matter into the tip now. The branches of other sessions need the same decision.

**Done when** the CI of the base is green and each of the seven flows has a test.

## Part 2. Crates

### What the code looks like today

One crate. 15 of its top modules form one dependency cycle, so nothing can be built, tested or
understood alone. The cycle is shallow: libraries such as `lsp`, `session`, `board` and `agent`
mostly point at `core` only for the plain types of `core::shared`.

### Target

```text
zendo (root)       main, the mocks, doctor, re-exports          5 %
  └─ zendo-runtime   files, processes, network, terminal, config 25 %
       └─ zendo-core   state, update, view                       49 %
            └─ zendo-base   shared types, text, keys             18 %
zendo-tea-demo     the demo, depends on no zendo crate            3 %

zendo-checks       the checks of the repository (tests/governance); not shipped
zendo-test-support the temporary folders and shared helpers of tests; not shipped (ADR 0049)
```

Percentages are of non-test code. An arrow points at what a crate may use; nothing points up.
`zendo-runtime` takes `runtime`, `agent`, `atomic`, `board`, `docs`, `lsp`, `mcp`, `procs`, `repo`,
`session`, `telemetry` and the parts of `setup` that a running zendo needs (config, state, sync,
fonts, answers, logs). `setup::doctor` stays in the root, above the runtime that it checks.

**Not chosen: one crate for each pillar.** 56 of the 139 files of `core/app` touch at least two of
documents, agent and code navigation. Until part 3 is done, such crates would need a large shared
crate or a cycle. Decide again after part 3.

### The dependencies to cut

| From → to | Places | Cut |
| --------- | -----: | --- |
| base → core | 7 | Move the cache of the view (`core::ui::memo`: `Fast`, the stamps) down to base |
| base → setup | 1 | The IO of `text::clipboard` moves to the runtime; base keeps `base64` and `osc52` (ADR 0049) |
| core → outside | 0 | None left: no core file names `docs::delta` now; it stays in `docs` (ADR 0049) |
| config → core | 1 | Move the type `Setting` down to base |
| runtime → doctor | 2 | Move the called parts down, or pass them in from `main` |
| `testing` ↔ others | few | The shared helpers move to the dev-only crate `zendo-test-support` (ADR 0049) |

The runtime also uses the core in 335 places. That direction is allowed, but 786 lines of the core
say `pub(crate)`, and the ones that the runtime needs become a small public interface (C4).

### Steps

Each step is one pull request, stacked on the one before, that leaves zendo working. "Guard" is what fails first.

- **C0. Measure and decide.** Record the time of `cargo check` and of the test build after a
  one-line edit in text, core and runtime. Write ADR 0049: layers, visibility, where tests live.
  Update #191. *Done when* the user approves ADR 0049 and D3.
- **C1. Cut the dependencies above**, still in one crate. *Guard:* a temporary test with the layer
  of each top module that fails on an upward `use`. *Done when* it reports 0.
- **C2. Create the workspace with the checks.** The first crate holds what no user gets, so the
  layout, CI and the cache are tried where a mistake is cheap.
  - `git mv tests/governance` to `crates/zendo-checks`; it keeps its test names. It must not depend
    on `zendo`: a change of a document or a rule then runs the checks without building the app.
  - `src/test_folder.rs` and the shared helpers of `testing` move to `crates/zendo-test-support`,
    a dev-dependency only ([c0-details.md](c0-details.md)). `test_folder` is a public module of the
    product today.
  - The one test of `core_source` that names types of the core
    (`a_message_and_a_command_hold_data_only`) moves next to the core.
  - The checks find the repository root from one function, not from `CARGO_MANIFEST_DIR` in 18
    files, and read `crates/*/src` as well as `src`.
  - `cargo test` in the root must still run them (`default-members`). Change every caller of
    `--test governance` and every mention of `tests/governance` in the same pull request: `AGENTS.md`,
    five scripts of `.githooks`, `rust.yml` and three skills.
  - The mocks stay in the root: 33 uses find them through `CARGO_BIN_EXE_*`, which works in one
    package only, and `zendo --mock` ships the mock agent. `Driver` stays in the runtime.
  - *Guard:* `zendo-checks` has no dependency on `zendo`. *Done when* the same number of tests runs
    as before, and a planted mistake still fails the hook and CI.
- **C2b. The demo crate.** `src/tea_demo` moves out. Build values (`option_env!`, 5) are read in the
  root only; the paths of `include_str!` (about 20) work from a member crate. *Done when* a release
  build installs and `zendo doctor` shows the right version.
- **C3. `zendo-base`.** Pure `git mv`. `core` re-exports `shared`, so its paths stay. Base has
  about 45 `pub(crate)` items: make public only the ones that the core uses.
  *Guard:* base has no dependency on tokio, notify, portable-pty, rustix or cpal.
- **C4. The interface of the core**, still beside the runtime. List what the runtime calls; make
  that public and nothing else; tests of the runtime build the app through it. *Done when* no path
  from the runtime reaches a `pub(crate)` item.
  *Follow-up from C3:* base takes crossterm through ratatui for its key types, and with it rustix,
  libc and mio (its clippy file forbids their calls); key and mouse types of zendo in base, converted
  in the runtime at `Msg::Key`, and `ratatui-core` would drop them. Step K1 does it.
- **C5. `zendo-core` and `zendo-runtime`.** Pure `git mv`, in two pull requests. The root re-exports
  the old names, so the tests in `tests/` (630 uses of `zendo::core`) do not change.
  *Done when* the full CI, the install script and the performance check pass.
  *Follow-up from C5:* the unit tests of the runtime that start `git` or `sh` move to the root
  `tests/`, as ADR 0049 (Tests) says; C5 left them beside their code.
- **K1. Own key types in base** (after C5; it may run with C6). *Done (2026-12-24).* Base defines
  plain key, modifier and mouse types of zendo, with no dependency. The conversion from the events
  of crossterm moves into the runtime: one seam function where the terminal is read. The keymap and
  the input of the core use the own types. crossterm, and any type of ratatui that pulls it in,
  leaves the dependencies of base. The dependency guard of base checks the transitive crates too:
  no rustix, mio or signal-hook; `libc`, which `sha2` brings on aarch64, is no terminal. *Done
  when* base builds with no crossterm in its dependency tree.
- **C6. Remove the checks of the layers.** *Done (2026-12-24).* For each source check: write the mistake that it catches,
  see whether the build or clippy fails without the check, and only then delete it. Crates replace
  only the checks between layers: a part of `core_source` and of `tea_demo_source`, about 1,500 to
  2,000 of the 31,000 lines. The graph of the app (12,600 lines) checks links *inside* the core,
  which crates do not see. Offer the user to make its numbers a report that blocks nothing from here on.
- **C7. Measure again** with the method of C0 and record both results in ADR 0049. *Done
  (2026-12-24).*

**What crates do not give.** The standard library stays reachable: a core crate can still call
`std::fs`, start a thread or read the clock. A `clippy.toml` of its own with `disallowed-methods`
closes that gap for base and core; C2b proves on the demo that a crate gets its own file. Crates
also do not make the core smaller or its decisions better. That is part 3.

**Stop and ask** if C1 finds a cycle that needs a redesign, or if C4 would make more than about a
quarter of the 786 items public: then the core and the runtime are not two parts yet.

## Part 3. Seams

A **seam** is a flow that needs two or more subsystems. The value of zendo is in its seams, but no
document lists them, and their logic is spread over the 56 files named above. The groups report to
the root with 61 kinds of outcome (agent), 18 (documents) and 14 (code navigation), and the root turns each
into calls, one by one.

### Target: what a pillar is

A pillar is a subsystem that a person can change without knowing the inside of another one.

```text
zendo-core
  docs/  agent/  codenav/    the pillars: state, decisions, own view
  screen/                    focus, layout, overlays, keys: the ground that all stand on
  app/                       a thin root: passes messages on, decides a choice of two pillars,
                             puts the frame together
zendo-runtime
  docs/  agent/  codenav/    the IO of each pillar
  platform/                  the engine
```

**What others see of a pillar:** the messages it takes; the events it reports ("a turn ended", "a
file changed on the disk"); a few facts ("this file is open", "it has unsaved text"); a function that
draws its part of the screen. The model, the inner components and their types stay inside.

**Three rules**

1. A pillar does not know another pillar. Documents do not know that an agent exists.
2. A decision lives with its data (ADR 0048). When it needs the data of two pillars, the nearest
   common parent, the root, decides (COMP-3).
3. The root decides nothing else. It passes on.

**Three, not six (D7).** Documents, agent and code navigation have a state, a logic and IO of their
own. Screen is the ground under all of them, so rule 1 cannot hold for it. Machine setup and Media
are small features: they stay in their folders as ordinary modules, with no rules of a pillar.

**What is new against #363.** The pillar itself is nearly the same as in ADR 0045. New are the
cards of the seams and their owners, the number of pillars, and that Rust guards the interface
instead of one more check of the source text.

**How to tell that it works:** a feature inside the agent needs no file of `docs/` or `codenav/`; a
pillar has tests that run without the app; "who decides this?" has one answer, a file of a pillar
or, for a choice of two pillars, the root.

### The seven seams

The files are a first reading of the code. S1 confirms or corrects them.

| # | Seam | Subsystems | Where it is decided today |
| - | ---- | ---------- | ------------------------- |
| 1 | The user asks the agent about the text in front of them | documents → agent | `say`, `chat_prompt`, `chat` |
| 2 | The agent changes a file that is open, maybe with unsaved text | agent → documents | `events_said`, `files_news`, `work`, `conflict` |
| 3 | The agent works on a note: review, recap, title, names | both ways | `work_review`, `work_recap`, `work_title`, `work_meta` |
| 4 | The user follows a link or a name to a file, a line or a session | all three | `link_open`, `files_open`, `code_nav`, `jumps` |
| 5 | Something needs an answer while the user types elsewhere | all → screen | `questions`, `overlays`, `input`, `attention` |
| 6 | A message or a fork moves work between sessions and worktrees | agent, documents | `board_deliver`, `forks`, `cli`, `worktree` |
| 7 | The user quits with unsaved text, a busy agent or open terminals | all | `leaving`, `ending`, `conflict`, `cli` |

### The shape of a seam in code

Decided in S4 (option 1, 2026-12-24): the owner of the data decides, and the root passes messages.

- A pillar decides on its own data, with facts of the ground and the messages of the other
  pillars. When its action needs a change in another pillar, it returns an out-message, and the
  root passes it on (ADR 0048, rule 2).
- Decided in S5 (2026-12-24, auto-approved for the final review of the user): the core has no
  module of `seams/`, also not for `say` and `quit`. Where one decision needs the data of two
  pillars, the nearest common parent, the root, decides it (COMP-3), and the graph counts it. A
  module of `seams/` would be one more component of the app graph with no TEA shape.
- Each seam is a flow with a card in `seams.md`: each decision has its owner, a pillar or the root.

### Steps

- **S1. Trace.** For each seam, one card: trigger, steps in order, who decides each step, what
  happens on a failure or a late answer, requirement IDs, existing tests. Read the code; do not
  trust the table above. *Done when* a reader finds each step of the code from the card.
- **S2. Choose the owners** with the user: for each decision, one side or the seam. Update
  `pillars.md` and ADR 0045 for D7 and for the seams. Record the
  cards as one child document of `docs/zendo/internals/`, at most two pages. A step that no
  requirement covers gets a proposed requirement for the user's review.
- **S3. Pilot: seam 2.** *Done (2026-12-24).* Test first: one test for each row of its card,
  through the real app, before any move. Then move the decisions to their owner. Cases that
  must be in the card: unsaved text, a deleted or renamed file, a large file, two sessions, an
  answer that comes late.
- **S4. Judge the pilot** with the user. Compare before and after: files that a reader must open to
  follow the flow, functions that take `&mut App`, lines. *If the flow is not easier to follow, stop
  the seam modules here and keep the cards; ask the user whether S6 still makes sense.* *Done
  (2026-12-24): option 1, the owners decide, seams are rare. Seam 2 has no seam module: each
  decision moved to the documents. `graph_decisions_outside_owner` 262 → 258.*
- **S5. The other seams**, one pull request each, with the rule of S4 (the owner decides), in the
  order 1, 4, 3, 5, 7, 6. Seams 5 and 7 touch every subsystem, so they come after the simple ones
  have settled the shape. *Done (2026-12-24), in the order 7, 5, 6, 3, 1, 4: no module of `seams/`
  (see "The shape of a seam in code"). `graph_decisions_outside_owner` 258 → 238,
  `tea_edges_through_the_root` 60 → 59, `graph_core_cross_edges` 631 → 629.* What stayed in the
  root, and why:
  - Seam 1: the prompt (`prompt_text`) and the ordered choice of `chat_keys::back`, each a choice
    of two pillars; `read_action`, `saved_for_question`, `question_not_sent` and `send_input`.
    The place and the chip of say it here moved to the documents.
  - Seam 3: the meta, title, recap and names jobs, `visit_ended` and `drop_old_review`; the real
    fix moves `meta::needs` and `with_title` into the documents.
  - Seam 4: `ask_link`, `open_link_at_transcript`, the asks of `code_nav`, `jumps`, and
    `files_open::to_line` and `to_name`. A move of `open_link_at_editor` raised
    `tea_edges_through_the_root` and `graph_core_cross_edges`: `link_open` must move under the
    documents first (D-S6-1).
  - Seam 5: `question_key`, for the scroll keep of the view.
  - Seam 6: `board_send`, whose choice needs the agent, the documents and the transcript; of
    `version`, `follow_session` (it needs the last document of a session and its place, data of the
    root), `track_session_doc` and `rename_session_docs` (they change `session_docs`, data of the
    root, so the owner already decides).
  - Seam 7: none. The order of the questions is the order in which the root passes the quit on,
    the documents then the agent.
- **S6. Close the three pillars**, one pull request each, in the order code navigation, agent,
  documents. Every inner module becomes `pub(in crate::core::<pillar>)`; a module that is private
  today stays private (narrower than the pillar). The `mod.rs` of the pillar gives out only the
  interface above. The build then fails on a look inside from the outside. A use that is left gets
  a fact, an event or a decision of its owner, never a wider visibility. The count of the names of
  a pillar is a fact, not a goal (the user's word of 2026-12-25).
  *Code navigation done (2026-12-24): 13 names.*
  *Agent closed (2026-12-25, passes 1–13 on `boundaries/base`, passes 12–13 as one squashed commit
  on the documents squash): `agent/mod.rs` gives out 22 names (19 `pub use`, plus `Agent`, `Msg` and
  `lay`), none under `cfg(test)`. Four of four groups landed: connection, conversation, background
  work and sessions. In non-test code the agent level names nothing below a group but the four
  functions of `conversation::lay` (the `lay` module). Baselines against `dae773e9`:
  `graph_cross_edges` 1196 -> 1195, `graph_core_cross_edges` 527 -> 422, `graph_split_structs`
  55 -> 53, `graph_decisions_outside_owner` 226 -> 219, `graph_platform_to_pillar` 146 -> 126,
  `graph_root_fan_out` 40 -> 32; no number rose. Left: the board facts that the integration tests
  wait on (`board_posts`, `board_history`, `board_has`, `board_taken`: the board tells no out for a
  post, and no out, command or view gives the same thing); `transcript_rows`, `transcript_row` and
  `transcript_selection`, which only tests read (about 38 sites), and the 15 `view_in_test` reads
  through `support::chat_view`: they read the rows of the last fit and the internals of the chat
  view (`guesses`, `place_of`, `held`), which no view function gives; `ComposerMsg` and `EditMsg`,
  which the root still builds for the key of the date selector and the typed char (a constructor
  would name `DateKey` and `DateFormat` of `text` in the agent `Msg`, two new pairs of
  `graph_cross_edges`); `Thread`, `Threads` and `lay`, through which the root reads the threads and
  lays the rows (`core/root -> core/transcript`); the reads of the agent group into the other groups
  (`Threads`, `Shown`, `BackgroundWork`, `Conversation`); the grandchild messages that the agent
  tests name (`wrap_tests`); `agent/out.rs:4`, which names `app::Outgoing` of the root. Passes 12
  and 13 are reviewed by their critics and accepted.*
  *The groups of the agent (`pillars.md`): connection and background work landed in passes 6–7.
  Pass 8: the conversation holds the chat inputs, the session view that waits and the image
  names. Pass 9: the tests set up the threads by messages (`agent/support_tests.rs`), and the
  threads and the chat view moved into the conversation; the sessions group, the services of the
  board, the forks and the terminals, and the `transcript_*` facts are left. Pass 10: the root
  builds the messages of the terminals and the side chats through constructors of the group, and
  the commands of the board, the forks and the terminals are base types. The move of the four
  children into `sessions` raised `graph_core_cross_edges` by 28: the agent group names their
  messages, outs and carried types, so the group needs its own constructors and outs, and
  `Told`, `TermNews`, `BoardWatch` and `Permission` need base types first. Pass 11: the
  answers of the services (`ForkTold`, `TermNews`, `BoardNews`, `BoardWatch`), the outs of the
  four children and the request and tab constants are base types, and `sessions` is the fourth
  group: it owns the refusal of a tab, the route of an answer of the user and the slots on the
  board, builds the messages of its children, and the agent group names nothing below it. The
  pillar has 30 names; `graph_core_cross_edges` 463 -> 453, `graph_platform_to_pillar`
  134 -> 127, `graph_root_fan_out` 38 -> 36. Left: the board facts that the integration tests
  wait on (`board_posts`, `board_history`, `board_has`, `board_taken`: the board tells no out for
  a post), `transcript_rows`, `transcript_row`, `transcript_selection` and the `view_in_test`
  reads, the child messages `ComposerMsg` and `EditMsg`, the reads of the agent group into the
  other groups, and the visibility of the constructor modules (critic N4 of pass 10). Pass 12:
  the findings of the critic of pass 11 (L2: alone tests of the sessions for the board slots and
  the board branch of an answer; L1: `TermKey` carries the key of a slot as `Mouse` carries a
  click, and the sessions name no type of keys through it, while the terminals still depend on
  `keys`: it does not remove that dependency, and its doc says so) and N4 of pass 10 (the
  constructor modules are `pub(in crate::core::agent)`) are fixed. The outs of the jobs, the
  titles and the processes, the review of a file (`Review`) and the prompt after a stop
  (`CONTINUE`) are base types, `AT_ROWS` and `shown_chip` move to `shared`, `Agent::jobs` gives
  way to four facts, and the root builds the messages of the chat input through 29 constructors
  of the agent `Msg` (`agent/input_msgs.rs`). `agent/out.rs` no longer names `jobs` and
  `titles` (F1a of the integration critic). The pillar has 22 names; `graph_core_cross_edges`
  453 -> 422, `graph_platform_to_pillar` 127 -> 126, `graph_root_fan_out` 36 -> 32. Pass 13:
  L1 to L4 and N1 to N4 of the critic of pass 12 are fixed. The facts `has_no_job` and
  `auto_recaps`, which only tests read, are gone; `CONTINUE` is a private constant of the root
  (`app/events_said.rs`), no longer a base type; `JobsOut` in base has no `Ended`, `Prompt` or
  `Do` (they stay in `jobs::Out` of the pillar), and `JobsCmd` is gone. N5 is kept: moving the
  dates of the chat input to `core::shared` gave `graph_cross_edges` 1195 -> 1191 but
  `graph_top_cycle_cut` 23 -> 28, and to `text` +2 `graph_cross_edges`, so `ComposerMsg` and
  `EditMsg` stay. No number changes. Passes 12–13 are one squashed commit on `36bcd19a`:
  `graph_core_cross_edges` 293 -> 262, `graph_platform_to_pillar` 93 -> 92,
  `graph_root_fan_out` 28 -> 24.*
  *Documents closed (2026-12-25, passes 1–7, one squashed commit on the agent passes 1–11):
  `docs/mod.rs` gives out 17 names (16 `pub use`, plus `Docs`; 20 after pass 6), none under
  `cfg(test)`. Three of three groups landed: navigation, editing and storage, each a component that
  the docs group routes. The record of the squash said that the non-test code of the docs group
  names nothing below the groups but `TreeView`, `conflicts_window` and `LogsMsg`; that held for
  editing only (critic of pass 7, I2; critic of the squash, F1): the docs group also named
  `navigation::find::FromCode`, the `plain` modules of two groups, `navigation::{find, library}`
  and `storage::logs`. `base_pick` and `link_open` moved from the root into navigation (D-S6-1). The commands,
  the news and the outs of the children, and the plain values of their views, are base types.
  Baselines against `d9685477` (both pillars together): `graph_cross_edges` 1195 -> 1189,
  `graph_core_cross_edges` 453 -> 293, `graph_split_structs` 53 -> 52,
  `graph_public_model_fields` 137 -> 130, `graph_decisions_outside_owner` 219 -> 217,
  `graph_platform_to_pillar` 127 -> 93, `graph_root_fan_out` 36 -> 28,
  `tea_components_without_shape` 23 -> 22, `tea_edges_through_the_root` 58 -> 48; no number
  rose. Left: `LogsMsg`, whose constructor would name `Loglets` in the messages of the docs and the
  storage groups (+2 `graph_cross_edges`); `Geometry`, whose column counts the rows that a split
  moves for the tests of the editor (in base a model cell, or a cross edge to the counts); the
  `cfg(test)` accessors of `Editing` (`writer`, `work`, `large`, `large_shown`), which moved down
  one level from `Docs`. The critic of pass 7 accepted it
  ([critic-s6-docs7.md](critics/critic-s6-docs7.md)), and so did the critic of the squash
  ([critic-s6-docs-squash.md](critics/critic-s6-docs-squash.md)).*
  *Documents pass 8 (2026-12-25, clone `docs8`, branch `s6-docs8` on `36bcd19a`): the findings of
  both critics. The tests read the editing group through its facts, not its models: the four
  `cfg(test)` accessors of `Editing` and the four of `Docs` are gone (L1); a test types `//` and a
  list item in a new note before its save, and kills the mutation of the prose rule of the root
  (L3); the doc comments are wrapped to 100 columns (I1, I3); `pillars.md` says again that retired
  identifiers are never reused (F2). The `graph_cross_edges` net of pass 7 includes `wrap::prose`,
  a one-line alias of `!code::is_code` that the root and the say read: it removed two edges and
  decouples nothing (L2). The view of the file tree is base data (`tree_view::TreeView`), the
  window of a backup list is counted in base (`backup::window`), and each group gives its plain
  messages as its own faces; `FromCode` comes from base (F1). `docs/mod.rs` gives out 15 names
  (14 `pub use`, plus `Docs`). The `testing` feature builds 20 places of the pillar (25 at the
  squash, 8 before pass 1): the flow tests read write mode, the float and the selection through
  the facts of the program (`writing`, `writes_in`, `float_rect_in`, `edit_selection`,
  `edit_path`). Baselines against `36bcd19a`: `graph_core_cross_edges` 293 -> 281,
  `graph_root_fan_out` 28 -> 26; no number rose. Left: `LogsMsg`, whose constructor would name
  `Loglets` in the messages of the docs and storage groups (+2 `graph_cross_edges`, -2
  `graph_core_cross_edges`, -1 `graph_root_fan_out`, measured in pass 7: a trade for the user);
  `Geometry`, whose move puts the thread-local split counter of its tests in base (a model cell)
  or adds an edge to the counts; the docs group still names `storage::logs` (for `LogsMsg`) and
  `navigation::{find, library}` (the types of `library_view` and `find_view`, views that borrow
  the models of the library and the find panel and hold core types such as `FilePrompt` and
  `FindMode`); 22 facts of the editor in front (the render and geometry counts of MODEL-7 and
  DOC-7, the anchors, the blocks and rows of the document, the float number, the read place of a
  pass), `recaps_laid` and `with_large_margin` stay under `testing`, because the flow tests of the
  root and of the runtime read them and no message, out or fact of the program gives them. The
  record said that a plain `pub` fact raises `graph_cross_edges`; that holds only for the facts
  that name `Kept` or `Geometry` (critic of pass 8, D1, measured).*
  *Documents pass 9 (2026-12-25, clone `docs8`, branch `s6-docs8` on `aecc1967`): the findings of
  the critic of pass 8 ([critic-s6-docs8.md](critics/critic-s6-docs8.md)). 18 facts of the editor
  in front and `recaps_laid` are plain pillar facts again, and the leaf methods under them lose
  their gates (D1). Four facts stay under `testing`: `read_rows`, `document_rows`, `document_kept`
  and `written_kept_in`. Each names `Geometry` or `Kept`, a type below the group; as plain facts
  they make the pairs `Docs -> Kept`, `Docs -> Geometry`, `Editing -> Kept` and
  `Editing -> Geometry` (+2 `graph_cross_edges`, +2 `graph_core_cross_edges`, measured: the
  critic named `document_kept` and `read_rows`, and `document_rows` and `written_kept_in` make the
  same pairs alone). The flow tests read the blocks and the rows whole (about 150 reads of
  `shown`, and the methods of `Kept`), so a plain answer changes more than their paths: a trade
  for the user, as `LogsMsg`. The core test of the group's routing of the room asserts again that
  the editor took it, through the `cfg(test)` fact `spare_wanted` (D2). The `testing` feature
  builds 7 places of the pillar (20 in pass 8): `with_large_margin` (4) and the modules of the
  four facts (3). No baseline number rose against `36bcd19a`.*
  *Documents pass 10 (2026-12-25, `ea39b20c`): N1 and N2 of the critic of pass 9
  ([critic-s6-docs9.md](critics/critic-s6-docs9.md)). The routing test asserts the room that the
  editor wants before the news, and `Docs::spare_wanted` is visible in the docs group only.
  Passes 8–10 are one squashed commit, `3e16bfcc` on the S6 removal: `graph_core_cross_edges`
  262 -> 250, `graph_root_fan_out` 24 -> 22. For the final review of the user (D1): the four
  facts that name `Kept` or `Geometry` stay under `testing`, a trade that the critic of pass 9
  accepted as recorded.*
  Decisions of the user (the user's word of 2026-12-25):
  - Outside code names only pillar-level types, not the types of a child of the pillar.
  - The pillars are grouped by functional domain.
  - The goal of about 30 names is dropped: the count of a pillar is recorded only as a fact.
  Decisions of S6, each auto-approved for the final review of the user:
  - D-S6-1: the models that the root keeps move into their pillar: `base_pick` and `link_open` to
    the documents, `background` and `agent_log` to the agent (ADR 0048); `pillars.md` follows.
  - D-S6-2: the documents close with the seam work that they still need: constructors, so that the
    root builds no child messages (COMP-5); value types in base; views in the pillar. Record the
    count of the names of the interface for the final review, and go on.
  - D-S6-3: the large removal moves after R1, since `baseline-check.sh` fails a counted key that
    leaves while it is above 0, and P1 and R1 need those numbers.
  - D-S6-4: the line of `core-and-runtime.md` that names `core_source.rs` names the test that
    replaces it; the acceptance test names stay, as metadata tests in `workspace.rs`.

  *Done when* the three `mod.rs` files read as the list of what a pillar offers, and the parts that
  the compiler now holds are gone, each with a planted proof: the CORE-8 runtime path check and the
  CORE-1 IO and clock checks of `core_source` (about 450 lines), and the `graph_core_to_io` part of
  `app_graph` (D-S6-3).
  *S6 removal (2026-12-25, `dfa41362` on `36bcd19a`):* the CORE-8 runtime path check and the
  CORE-1 IO and clock checks of `core_source` had gone in C6 (`107ac27f`, `448c4597`), each with
  its plant, and the line of `core-and-runtime.md` with them (D-S6-4): the acceptance tests of
  CORE-1 and CORE-8 read the clippy files (`clippy_files.rs`) and `cargo metadata`
  (`workspace.rs`). Plants on `36bcd19a` confirm that the guards hold: `zendo_runtime::` and
  `crate::docs::` in the core fail with E0433; `std::fs::read_to_string`, `Instant::now`,
  `thread::spawn`, `Command::new` and `env::var` fail clippy (`disallowed_methods`,
  `disallowed_types`). A channel passed clippy, and the checks of `core_source` see it only in
  `core/`. Since `69b268ef`, both clippy files ban the channels; the file of the core bans the
  terminal queries of crossterm and the file of base the disk reads of syntect, each with its
  plant (critic of the removal). `graph_core_to_io` went: 26 planted paths from the core and 2
  from base into the 12 modules of IO fail the build (E0433, E0432); its line at 0 left the
  baseline. Kept:
  `the_models_outside_the_core_are_pure` and its tests of the marks of IO (the runtime has no
  clippy file of IO), and `does_io` for the weight and the top cycles of ADR 0047. The critic of
  the fixes found three syntect reads of the disk and three crossterm reads of the environment
  that no ban covered (N1–N4, `e620efe2`), and the third critic the two syntect dumps that write
  the disk (N5, `780b1ed2`); each is banned, with a plant. The `Display` of `Colored` reads
  `NO_COLOR`, which no ban of a method covers: a known gap. The removal is one squashed commit,
  `3b1fde36` on `232afa14`; no number changed but the line of the key.
- **P1. The platform crate** (after S6, with S8). Count the pairs of `graph_platform_to_pillar` that
  are left after the seams. The modules that name a pillar today (`perform`, `services`, `sink`,
  `sources`, `exit`, `terminal`, `writer`, `tree_watch`) stay in the platform as generic
  mechanisms: the naming moves to the pillar, and the platform keeps only a trait or a plain type
  that the pillar implements or fills. For example, `perform` dispatches a command through a trait
  that the runtime of each pillar implements, and names no pillar. The modules that know the
  domain move to their pillar or to the root (★ in the target layout below). Then move the platform
  into its own crate `zendo-platform`, below the runtime pillars, so that the compiler holds the
  rule. *Done when* the platform crate builds with no dependency on a pillar. P1 restores the goal
  of 0 for
  `graph_platform_to_pillar` that D1 dropped (the user's word of 2026-12-24).
  - **The writer.** The writer becomes a service of the platform: one queue for each path, one
    write at a time, the last request wins (WRITE-1, WRITE-2). The wait of a read for the last write
    of its path (COMMAND-7) is a request to the writer, which answers when that write ends; the
    executor no longer asks the writer synchronously. What a write of a document or a backup is
    stays with the documents pillar. *Done when* the writer names no pillar and the executor asks
    the writer nothing synchronously (the user's word of 2026-12-24).
  - **Target layout of the platform** (the user's word of 2026-12-24). Each name is a module of
    `src/runtime/platform` today (C5 may move them under `crates/zendo-runtime`); where the target
    name differs, the current name is in parentheses.

    ```text
    platform/
      loop/                 the loop: input, frames, exit
        terminal            the terminal loop (run)
        terminal_start      start: the input thread, the first state
        terminal_modes      modes: paste, mouse, focus, kitty
        terminal_caret      the cursor shape that the core chose
        terminal_effects    commands that the loop performs itself (they write to the terminal)
        terminal_frame      one frame: cells and elements
        frames              the recording of frames
        tty                 the terminal that frames and the shell exit share
        clock               the only place that reads the time for the core
        budget, digest      the time budget of update, the time to write frames
        exit/
          exit, exit_words  exit: waits for the writes, tells what is left
          late              late commands of the exit         (from executor_late)
          stop              stop on a panic                   (from executor_stop)
          panic, crash      end by a panic, and its message   (terminal_panic, terminal_crash)
      inbound/              all that comes into the queue of the loop
        sink                typed input, by owner
        news                news from the services            (from executor_news)
        subscriptions       event streams from the list of the model  (sources)
        polled              subscriptions polled by the clock (sources_polled)
        due                 timed work of the services        (executor_due)
        services            workers: search, agent, board log
        writer              the write service: one queue for each path
      outbound/             all that leaves the core
        executor            command → off the loop → result as a message
        lane                commands in order on one thread
        abort               cancellation of tasks by ticket (TICKET-8)
        perform             a thin dispatcher of a command to its owner
      files/                shared mechanisms of files
        folder_watch, given_paths              folder watching, paths of events
        walk, watcher, watching, watch_hooks   walk and watch (tree_walk, tree_watcher,
                                               tree_watching, tree_watch_hooks)
        git, git_submodule                     git off the loop (tree_git, tree_git_submodule)
      testing/              the test driver
        driver, driver_msgs, driver_screen, driver_sources, driver_steps, test_app

    ★ to the pillars (they know the domain):
      disk_look, placed, write_locked, line_scan, block_sum   → documents
      syntax_load                                              → highlighting (screen / code)
      terminal_sound                                           → media
      clipboard (IO)                                           → root or screen
      the document knowledge in writer, exit, tree_watch       → documents (the mechanism stays)
    ```
  - **Done** (2026-12-26): one squashed commit, `5b5286b8` on `f9f299dd`, from `36bcd19a..e32a71fa`
    (33 commits, plan revision 3, six critics). The crate `zendo-platform` depends on base only
    and holds `runtime::platform` (groups `event_loop`, `inbound`, `outbound`, `files`) and
    `atomic`; PILLAR-18 is new (draft). The driver, the router, the services, the sink, the
    starter and the binding (`Engine`) went to the runtime root; the loop, the executor, the
    writer and the sources are generic. `graph_platform_to_pillar` 92 -> 0 (strict),
    `graph_cross_edges` 1189 -> 1179, `graph_top_cycle_cut` 23 -> 22, `governance_exceptions`
    85 -> 84. Departures from this layout (app assembly at the runtime root, `event_loop`, the
    writer in `inbound`, `tree_git` in the documents) and the decisions D-A1..D-D10 wait for the
    final review of the user ([s6-state.md](s6-state.md),
    [review-of-the-user.md](review-of-the-user.md)).
- **R1. Ratchets to zero** (after P1). Bring `graph_decisions_outside_owner`,
  `tea_components_without_shape` and `parent_doors` to 0. Each fix is a real change: a decision
  moves to its data, a component gets its full shape, a door closes through a message or a query.
  Then the three keys leave the baselines, and their checks are strict. *Done when* the three keys
  are 0 and strict.
  *Follow-ups from C6* (the handoff): the check of the doc tests reads the four forms that it
  misses; `code_only` reads every `br"…"` and `cr"…"` as a raw string again; a test covers a
  `#[path]` or `include!` of a file outside `src`. *From S6:* judge whether the fact
  `CodeNav::state`, which only tests call, earns its place.
  *Then the large removal* (D-S6-3): after each key is 0, `app_graph`, `core_update`, the rest of
  `core_source`, `pillars` and `graph_changes` go, about 19,000 lines, each with the proof of C6 or
  by a decision that its number helps nobody. `wrappers` stays.
  - **Done** (2026-12-26): five code commits on `172b1108`, `a62dcbb4`..`0a319e26` (plan
    revision 4, [critics/r1-plan.md](critics/r1-plan.md); parts A–K with their critics,
    [s6-state.md](s6-state.md)). `graph_decisions_outside_owner` 217 -> 114: it does not reach 0
    and stays a full count (D-O2); by the Elm debt test of the user the debt is 0 and the 114
    items are coordination of the root ([critics/r1k-classes.md](critics/r1k-classes.md)).
    `tea_components_without_shape` 22 -> 8 (no draw reads the eight), `parent_doors` 24 -> 0,
    `model_cells` 2 -> 0 and `frame_reads` 3 -> 0, each strict. The follow-ups of C6 and S6 are
    done: the doc test forms, `br"…"`/`cr"…"`, `include!` and `#[path]` outside `src` (part 1),
    `CodeNav::state` gone (2.1), and the runtime tests that start programs moved to the root
    `tests/` but about 63: 28 with a start of their own and about 35 through the git of the
    crate (part 2). The steering of the user of 2026-12-26 replaced the kept syntax
    checks: the compiler holds the rules of the core, ADR 0050 (draft) names each known limit,
    and about 6,000 lines of text checks went. *The large removal:* 12a.3 (`core_source`,
    `core_update`, `tests/core-baseline.toml`) is the stacked branch `r1-12a-removal` (D-O1);
    12b (the graph) waits for G1, the eight `Exception approved:` lines of the gate PR (11.4,
    a draft patch), which only the user writes; the user removed `graph_cross_edges` on
    2026-12-26.
  - **The end of the graph** (2026-12-26, evening; the steering of the user: fix
    `graph_component_cycle_cut`, drop the graph machinery, rely on AGENTS.md and the architecture
    documents, an architecture note in every pull request): three squashed commits on
    `229dfba5`. `678a7b9b` (part A) cuts the cycle between `docs` and `app`
    (`graph_component_cycle_cut` 5 -> 0); `1a87459c` (part C) adds the template of the
    architecture note and its check in `.githooks/pr-requirements.sh`; `01dc207a` (part B) removes
    12a.3 and 12b: `app_graph`, `core_source`, `core_update`, `graph_changes`, the graph and core
    baselines and the workflow Graph changes, about 36,700 lines, with ADR 0051 (draft). The
    stacked branch `r1-12a-removal` and the gate PR of 11.4 are superseded (D-O10); gate G1 is the
    keys that leave above 0 ([review-of-the-user.md](review-of-the-user.md)). S6 (row 17) is done.
- **S7. Prove it on a real feature.** Build one feature that the user wants and that crosses the
  agent and a document. Record the files and crates that it touched. Compare with one feature of
  the same kind from the history of `main`.
- **S8. Decide on pillar crates.** With the pillars closed, count the remaining
  direct links between documents, agent and code navigation, and decide from that number.

## Part 4. Test by hand

Once, by the user, after C7, K1, S6, P1 and R1: no refactoring is left. In a release build, the user walks the
seven flows, plus: start with an old config and state file, a 50 MB file, a repository with
worktrees, macOS. Prepare a short script for each flow: what to press and what must happen. A defect
gets a test and a fix on the tip; `git bisect` over the chain finds the step that caused it, so each
step must build and pass its tests.

**Done when** the user has walked all flows on the final tip. S7 and S8 come after.

## Order

```text
Part 1 ──► C0 ► C1 ► C2 ► C2b ► C3 ► C4 ► C5 ► C6 ► C7 ──────────────────┐
   │                                    ├──► K1 ───────────────────────────┤
   │                                    └──► S3 ► S4 ► S5 ► S6 ► P1 ► R1 ──┴─► Part 4 ► S7 ► S8
   └─ S1 ► S2 (documents only, no conflict with the moves)
```

S3 waits for C5 because both change the same files of the core. C6, K1 and S3 can run side by side.
P1 comes after S6, when the pillars are closed; it belongs with S8, which decides on the crates of
the pillars. R1 comes after P1 and before part 4 (the user's word of 2026-12-24).

## Risks

| Risk | Answer |
| ---- | ------ |
| The distance to `main` grows, and a fix made on `main` is harder to bring over | Merge `main` into the tip after each change of `main`, never the other way; do it before C3 and C5 |
| Defects that only a person notices stay hidden until part 4, under many later changes | The tests of the flows, the snapshots and the performance check run at each step; `git bisect` in part 4 |
| Part 1 grows because CI finds many defects | Fix only defects; no refactoring on the tip |
| Moves collide with work of other sessions | Part 1, step 8; announce C3 and C5 on the board; the other sessions take the new tip right after |
| Build time does not improve, because an edit in base rebuilds everything above it | Expected. C0 and C7 measure it; the goal is the boundary, not speed |
| Seam modules become a second layer of pass-through code | S4 is a real stop |
| The checks in a crate of their own are easy to forget and easy to grow | They run in the root `cargo test`, in the hook and in CI; the rule of the next row |
| A new wave of checks replaces the old one | No new source check without a defect that it would have caught |

## Not verified

- The numbers of dependencies come from a script that reads `use` lines and `crate::` paths. C1
  repeats them with the compiler. Uses hidden in macros can add a few.
- Nobody has walked the seven flows on the tip by hand, and nobody will before part 4.
- Which of the seven flows have a test from the outside today: part 1, step 6 finds out.
- Whether crates make builds faster, and whether seams make features cheaper: C7 and S7 answer that.
