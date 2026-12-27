# Rules for agents

## Project structure

The project structure is the set of top-level folders, the folders of `docs/`, and the file
`project-structure.toml`. Code modules are not part of it: a change of code does not change
`project-structure.toml`.

- The agent shall not change the project structure unless the user asks for that change directly.
- WHEN the user asks for a change to the project structure, the agent shall show the change and get
  the approval of the user before it makes the change.
- IF a task needs a change to the project structure that the user did not ask for, THEN the agent
  shall stop and ask the user. The agent shall not make the change as part of the task.
- `tests/project_structure.rs` checks `project-structure.toml` with the checks of `zendo doctor`
  in `cargo test`: unknown keys, paths, templates, and unique labels. The `.githooks/pre-commit`
  hook runs this test when a commit changes `project-structure.toml` or deletes or renames a file.

## Documentation and requirement authority

- The agent shall use standard technical english for project documentation and easy approach to requirements syntax: “The system shall…”, “When…, the system shall…”,
  “While…, the system shall…”, “Where…, the system shall…”, and “If…, then the system shall…”.
- Each specification shall split its requirements into architecturally significant requirements,
  with acceptance tests in the same document, and detailed requirements. The
  [specification template](docs/guides/templates/specification.md) defines the format.
- Each specification shall state only requirements that stay valid in every milestone. Temporary
  behavior shall go to the milestone document in `docs/milestones/`, which
  also names the acceptance tests that the milestone must pass.
- The agent shall record architecture decisions as
  decision records in `docs/architecture/decisions/`, not in specifications.
- A decision record shall have no "Decision record" section at its end. The `status` and `approved`
  fields of its front matter hold that information.
- Each new independently testable requirement shall receive a unique, stable, subject-specific
  identifier in its authoritative specification. Plans, code, tests, and translations shall reuse
  that identifier rather than define a competing requirement.
- The agent shall assign new requirement identifiers only in a user-reviewed high-level
  specification. Retired identifiers shall not be reused.
- Drafts and templates shall remain non-authoritative until reviewed.
- WHERE entities are identical, such as an agent session and a fork, a specification shall state
  their shared behavior once and for each entity only its difference
  ([ADR 0046](docs/architecture/decisions/0046-identical-entities-share-their-behavior.md)).
- The `status` field of a document's YAML front matter shall hold one value of this enum: `draft` (not reviewed by the user, including
  transcriptions and translations), `approved`, `implemented` (the code implements the document, and
  its acceptance is incomplete), `completed` (acceptance evidence is recorded), `rejected`, or
  `superseded`. The `approved` field shall hold the date of the user approval, and the `note` field
  shall hold any explanation.
- The agent shall set `approved` or a later status only after the user approves the document.

- The agent shall limit each architecture or design document that it writes or revises to two pages,
  about 1,000 words.
- `crates/zendo-checks/tests/governance/doc_limits.rs` checks in `cargo test` the documents of
  `docs/zendo` and `docs/milestones`: at most 1,000 words after the front matter, and each
  requirement starts with the word of its pattern. The gaps that exist are counted in
  `tests/doc-limits-baseline.toml`; WHEN the agent closes a gap, the agent shall lower the number in
  the same commit.
- The agent may split a document by topic into sibling documents. If a document does not fit into
  two pages, then the agent shall keep in it only content of one level of detail and shall move more
  detailed content into child documents (the Keep the Altitude rule).
- Each split document shall link to its parent and to its children.
- The agent shall mirror the document tree in the directory structure. A document with children
  shall be the file `<name>/<name>.md`, in a directory of the same name that holds its children. A
  document without children shall be a file in the directory of its parent and shall get no
  directory of its own. The agent shall not use `README.md` files as tree nodes.

## No AI attribution

The project has a policy of zero AI attribution.

- No document, code file, comment, commit message or pull request shall name an AI agent, a model
  or an AI tool as its author, its co-author or its source.
- The agent shall not write a phrase such as "agent draft", "drafted by the agent", "written by the
  agent", "proposed by the agent" or "generated with" in a document or in code.
- The author of each commit shall be the user. A commit message and a pull request description
  shall have no `Co-Authored-By` line, no link to an agent session, and no line that names an AI
  tool.
- A document that the user did not review has the status `draft`. The status tells it; no other
  text shall tell who wrote the document.
- This policy does not apply to text about what zendo does: the agent that zendo talks to is a part
  of the product.

## Failure requirements

Terms:

- A dependency is a file, a program or a service that the system reads or calls.
- A dependency fails when it is missing, is not valid, changes during use, or gives no answer.
- User data is a file that the user can edit: a note, the config, a file of the repository.

Rules:

- The [failure default](docs/zendo/failures.md), a child of the root specification, shall define
  what the system does when a dependency fails.
- A specification shall contain a failure requirement only for behavior that is different from the
  failure default.
- WHEN a feature writes or deletes user data, the specification shall state:
  - the content that the feature does not change;
  - the behavior of the system when the write is not completed.
- IF a fix corrects behavior that no requirement covers, THEN the agent shall add a requirement:
  - to the failure default, when the behavior applies to all features;
  - to the specification of the feature, in all other cases.

## Code

- A source file shall have at most 300 lines of code, and a function at most 70. A line of code has
  code outside comments, as clippy `too_many_lines` counts it: a `/*`, also in a string, opens a
  comment up to `*/`. A function counts its body without its braces
  ([ADR 0040](docs/architecture/decisions/0040-code-size-the-files-of-a-folder-and-formatting.md)).
- Unit tests shall live in a `*_tests.rs` file beside the code that they test, not inline. A test
  file can be longer than 300 lines.
- `crates/zendo-checks/tests/governance/code_size.rs` checks these limits in `cargo test`. Clippy
  checks the length and the cognitive complexity of each function (`clippy.toml`); CI runs
  `cargo clippy --all-targets -- -D warnings`.
- The code shall have the default format of `rustfmt` of Rust 1.100.1, width 100, with no
  `rustfmt.toml`. The agent shall format the code with `cargo +1.100.1 fmt`.
- `cargo +1.100.1 fmt --all -- --check` checks the format in CI (job `format`), not in
  `cargo test`. The agent shall run it before a push. It needs
  `rustup toolchain install 1.100.1 --profile minimal -c rustfmt`.
- WHEN the agent refactors code to fit the limits, the agent shall reduce the cyclomatic complexity:
  fewer branches and less nesting in each function, not only shorter functions.
- The agent shall prefer iterators, from the standard library or its own, to nested loops.
- The agent shall write user data only with `zendo::atomic` (FAIL-2).
  `crates/zendo-checks/tests/governance/user_data_writes.rs` checks it in `cargo test`; a file of
  `src` that writes a file of zendo itself is in its list `[own_writes]` of
  `tests/lists-baseline.toml`, with the reason. A new file in the list is a new exception: it needs
  the approval of the user and its line `Exception approved:` in the pull request.
- zendo shall need no utility: a program that the user must install for a feature of zendo to
  work. zendo shall do its work in its own code: for example, it shall read and parse a file
  itself, not through a program.
- WHEN a change makes a file of `src` start a program that the entry of the file in
  `[external_programs]` of `tests/lists-baseline.toml` does not name, or the file has no entry
  there, the agent shall get the approval of the user for that program first (see Auto approve for a
  rename or a move). `crates/zendo-checks/tests/governance/external_programs.rs` checks it in
  `cargo test`: a file of `src` that starts a program is in the list, with the programs that it
  names and the reason.
- An exception to a check of `crates/zendo-checks/tests/governance/` is a named item with its reason
  and one of: the issue that removes it, or the words "by design" with the date of the approval of
  the user. Each exception is an item of a table of a baseline file `tests/*-baseline.toml`, one
  inline table: `"<name>" = { <data of the check>, reason = "...", issue = <number> }`, or with
  `by_design = "YYYY-MM-DD"` in place of the issue. Each number of a baseline above 0 has such an
  item in the table `[numbers]` of its file; the lists of the checks are in
  `tests/lists-baseline.toml`.
- The agent shall not add an exception, raise a number, or widen a list of a governance check to
  make the check pass. IF a change cannot pass a check, THEN the agent shall stop and ask the user.
  WHERE the user asked directly in the session to work autonomously, the agent shall not stop to
  ask: it shall change the code so that the check passes, and IF that does not fit in the task,
  THEN it shall create an issue for the rest (type, priority, sub-issue of the epic), leave the
  check as it is, and go on with the plan.
- WHEN the user approves a new exception, the agent shall record the date and the reason at the
  item, and shall create the issue that removes it unless the user said "by design". The body of
  the pull request shall have the line `Exception approved: <table>.<name>` for each new exception,
  for each exception whose end changes or that names a program or a call that the base did not
  name (each with a new end), and for each exception whose reason or other fields change (its end
  stays). An item of `[numbers]` changes the text of its reason with no line, as its number does
  not rise; the place of its reason, its removal, a new field or a new end need the line. The
  lists `programs` and `calls` are sets, not among the other fields: an empty list that comes, a
  whole list that leaves, another place of the list in the item, and another order or quote form
  of its names need no line; only a name that the base did not name needs it.
- The number of exceptions of each check shall only go down.
  `crates/zendo-checks/tests/governance/exceptions.rs` checks the form of each item in `cargo test`,
  and `governance_exceptions` of `tests/lists-baseline.toml` counts the items. In CI,
  `.githooks/baseline-check.sh --base` fails on a new exception, a changed end or field, a changed
  reason (but the text of the reason of an item of `[numbers]`), or a new program or call without
  its line, on an end that is not new where the end has to be new (an issue that an exception of the
  base names, or a date of approval outside the window that the header of
  `.githooks/baseline-check.sh` states), and on a pull request that closes an issue that an
  exception still names. `.githooks/exception-issues.sh` fails while an exception names a closed
  issue.
- CI checks the GitHub workflows with `actionlint`. The agent shall run `actionlint` before it
  commits a change of `.github/workflows/`.

## Auto approve

WHEN a change is one of these, the agent shall make it with no question to the user:

- a rename or a move of a file that an item of a baseline list names (`tests/*-baseline.toml`),
  which git sees at least 90 % alike, when the item stays in its list with the rest of its fields
  as written (the same reason, the same end, the same order and form of the fields but the lists
  `programs` and `calls`, which are sets, as the rules of the exceptions in Code say), names no
  program and no call that the old item did not name, and no item is left at the old path: its key
  in the list follows the file; an item that names a folder follows the folder so, when each file
  of the folder moves to the same place in the new folder and the new folder holds no other file;
- a change of a specification that only adds or corrects a reference: a link, an entry of
  `sources` in the front matter, the path or the name of a test. The Source cell of a requirement
  is not a reference.

## Architecture: the core and the runtime

zendo is built as a core that decides and a runtime that does
([ADR 0028](docs/architecture/decisions/0028-a-core-that-decides-and-a-runtime-that-does.md),
[Core and runtime](docs/zendo/internals/core-and-runtime.md)). Each change of code shall keep it.
WHERE a decision needs the state of several components, the agent shall use a pattern of
[Refactoring toward The Elm Architecture](docs/guides/elm-refactoring.md).

The compiler holds the rules of the core where it can: the crates and their dependencies
([ADR 0049](docs/architecture/decisions/0049-crates-by-layer-with-a-base-below-the-core.md)), the
visibility `pub(in …)` of the pillars and the private fields of each model, the bans of
`clippy.toml` and of the clippy file of each crate, and the type pins of the core
([ADR 0050](docs/architecture/decisions/0050-the-compiler-holds-the-rules-of-the-core.md)). Review
holds the rest: the architecture note of each pull request, part I of the boyscout review, and the
critics. ADR 0050 names each known limit, a break that the compiler lets through, and review looks
for it. The agent shall write no check that reads the source to hold a rule of the core: it shall
hold a new rule with a compiler form where one exists, and shall record the rest as a known limit
in ADR 0050.

The compiler holds the form of these rules, and review the rest:

- New code that does IO shall live in `crates/zendo-runtime/src/runtime` or
  `crates/zendo-platform/src`, or in a module that only the runtime calls. It shall not live in a
  module that holds a model, also where older code does so (`crates/zendo-runtime/src/docs`).
- The model shall be data only (MODEL-2), and only `update` shall change it, as the response to a
  message (MODEL-3). The model shall hold no handle, lock, cell or atomic.
- A module that owns state shall keep the fields of its model, and of the state that the model
  holds, private, and shall expose `pub fn`s; a read through them is no decision
  ([ADR 0048](docs/architecture/decisions/0048-opaque-modules-and-decisions-with-their-data.md),
  rule 1). A component shall not name a type of its parent or of a sibling (COMP-2).

Review holds these semantic rules, which have no compiler form or only a part of one:

- A decision shall live with its data: a function that gives a `Cmd`, a `Msg` or an out-message
  from the state of a component shall live in that component (ADR 0048, rule 2). A decision that
  needs only the state of one component and the event, and whose results are acts of that
  component, is debt in any other place; a decision that needs the state of several components is
  coordination, and their nearest common parent makes it.
- A component shall not change the model of another component, also through a `pub fn` of that
  model (MODEL-3, COMP-2).
- The core shall do no IO (CORE-1): no file, process, network, clock, thread, channel or terminal
  call. An effect is a `Cmd` that the runtime performs; its result comes back as a `Msg`, and the
  runtime makes no decision of its own (CORE-3).
- WHEN an action of a component needs a change in another component, the component shall return
  an out-message, and the nearest common parent shall decide which messages its children get
  (COMP-3, COMP-7).
- The message of a parent shall wrap the message of each child component: keys, clicks, pastes
  and answers reach a component as its own messages, not as calls into its model. A group may have
  messages of its own (ADR 0048).
- WHERE a part has truly local state, such as a picker, a dropdown or a terminal, it shall be a
  component with its own model, messages, `update`, view and out-messages. Other parts shall be
  modules called from one `update`. The existing groups stay, and new code shall not add a group
  only for the rules (ADR 0048, rule 3).
- The runtime shall give the result of a command as a message of the component that asked, with
  its ticket or key, and the core shall apply it only while the model still waits for it
  (COMP-6, TICKET-1).
- The overlays shall be one stack, with no fixed order of priority (OVERLAY-1, OVERLAY-5). The
  core shall name no key but `esc`: keys come from the actions of the keymap (KEYMAP-5).
- A test of a component shall give its model and a message, and check its model, its commands and
  its out-messages, with no other component (COMP-4).

Process:

- Each crate has a `CLAUDE.md` with the bar of that place: what it may depend on, what the
  compiler holds there and the known limits that review looks for
  (`crates/zendo-core/src/core/CLAUDE.md` adds the rules of the components); a change that moves
  that bar updates the file.
- The description of each pull request to `main` shall have a section `## Architecture`, the
  architecture note, written from the [architecture note template](docs/guides/templates/architecture-note.md): what
  the change touches, how it stands against these rules, the known limits that it uses or adds, and
  the verdict "keeps", "improves" or "erodes" with its reason and, for "erodes", its follow-up.
  `.githooks/pr-requirements.sh` checks in CI that the section has text.
- WHEN the agent adds or moves a component, the agent shall follow the skill
  [.skills/tea-component/SKILL.md](.skills/tea-component/SKILL.md).
- CI runs `.githooks/baseline-check.sh --base <rev>` (job `baselines`): a number of a baseline
  of `tests/` (each file `tests/*-baseline.toml`) above its value at the base, a key of the base
  above 0 that no baseline holds, or a named exception that the base does not have, fails; a new
  exception that the user approved passes with its line in the pull request (section Code). The
  baselines of the removed checks, `tests/core-baseline.toml` and `tests/graph-baseline.toml`, are
  retired: the check reads them no more.
- IF a change cannot keep these rules, THEN the agent shall stop and ask the user, and shall not
  add an exception, a public field or a door into a model. WHERE the user asked directly in the
  session to work autonomously, the agent shall not stop to ask: it shall change the code so that
  it keeps the rules, and IF that does not fit in the task, THEN it shall create an issue for the
  rest (type, priority, sub-issue of the epic) and go on with the plan (changed by the user on
  2026-12-13).

## Boyscout review

- Before a pull request leaves draft, the agent shall commit `.boyscout/pr-<number>.boyscout`,
  written with the skill [.skills/zendo-boyscout/SKILL.md](.skills/zendo-boyscout/SKILL.md): the
  evidence that an architect reviewed the change against the core and the runtime (part I), that a
  reviewer reviewed it against the discipline of the requirements (part II), that a critic agreed
  with each of these parts, and the comparison of the perf tests with `main` (part III). The file
  is the report of this review, in place of a report in "Code reviews".
- The architect, the reviewer and the critics shall be persons, or agents with a new context, that
  did not write the change; a critic shall not have written its fixes either.
- WHEN the pull request changes a Rust file or a file of `docs/` after the reviewed commit, the
  agent shall run the skill again.
- WHEN a commit of `main` that the reviewed commit does not hold modifies or deletes `AGENTS.md`,
  or a file of `docs/zendo/internals/` or `docs/architecture/decisions/` that existed at the
  reviewed commit, the agent shall run the skill again. A new file does not count, and neither does
  a change of a decision record only in its front matter
  ([ADR 0041](docs/architecture/decisions/0041-versions-on-release-tags-and-a-branch-up-to-date-with-main.md)).
- The last commit of the skill shall delete each `.boyscout` file that `main` already holds.
- Part III, performance: once for each stack of pull requests, before it leaves draft, the agent
  shall run `.githooks/perf-compare.sh origin/main <head>` on the head of its top pull request (a
  pull request without a stack: on its own head) on a quiet machine, and shall put its table into
  the `.boyscout` file of that pull request; the file of each other pull request of the stack
  names it. The reference of each step is its longest cycle on `main`, the best of three runs on a
  quiet machine, rounded up to the next whole millisecond; its gate is the reference +20 %. IF a
  step is over its gate, THEN the stack shall not leave draft. The skill gives the details. No job
  of CI runs the perf tests.
- `.githooks/boyscout.sh` checks it in CI (`.github/workflows/pr-requirements.yml`) for each pull
  request that is not a draft.

## Tests

- The agent shall use test-driven development: first a test that fails, then the code that makes
  it pass.
- WHEN an architecturally significant requirement changes or a new one comes, the agent shall
  check again what each affected test means and whether it still makes sense, and change, add or
  remove tests until the tests and the requirements agree.
- Tests shall name the requirements that they verify.
- Each test shall be able to run in parallel with every other test. A test shall not change state
  that tests share: the environment variables of the process, the current directory, or a path
  that another test uses. A test shall keep its files in a folder of its own.
- A test shall not depend on time: it shall pass or fail the same way on an idle and on a busy
  machine.
  - A test shall not sleep to let another thread or process get somewhere before it acts or
    asserts. It shall wait for a signal from that point: a channel, a barrier, or a test hook
    where the other side waits, such as `atomic::on_first_pause`.
  - A test shall not sleep before it asserts that something did not happen yet. It shall assert
    the state that holds the thing back, such as a held lock or a thread that waits at a known
    point, or count the steps.
  - IF a test polls a condition with a short sleep between tries, THEN its deadline shall be far
    above the normal time of the condition (30 s, `WITHIN` of
    `crates/zendo-test-support/src/testing/waits.rs` and `tests/common/waits.rs`), and its failure
    shall name what it waited for.
  - WHERE a test checks a bound on the time of a run, the test shall run the timed work at most
    three times, one after the other, and shall pass at the first run within the bound.
- The agent shall verify each change with `cargo clippy --all-targets -- -D warnings && cargo nextest run && cargo test --doc`.
- The `dev` and `test` builds keep only the line tables of the debug information
  (`debug = "line-tables-only"` in `[profile.dev]` of `Cargo.toml`): the trace of a failed test
  has its line numbers, and the build folder of a clean full check is about 3 GB. IF the agent
  needs the full debug information of a test, such as for a debugger, THEN the agent shall build
  that test again with `CARGO_PROFILE_DEV_DEBUG=2` in the environment, and shall not change the
  profile.
- IF a test cannot run in parallel, THEN the agent shall mark it with `#[serial]` of the crate
  `serial_test`, so that it runs sequentially, and shall state the reason in a comment at the test.
  IF it shares state outside its process (a file, a port, the processes of the system), THEN the
  agent shall use `#[file_serial]` (feature `file_locks`): nextest runs each test in a process of
  its own, where `#[serial]` has no effect.
- Each test that writes files or changes shared state, parallel or sequential, shall start with a
  setup step that removes what an interrupted earlier run of the test left behind.
- `crates/zendo-checks/tests/governance/traceability.rs` checks the links between the specifications
  in `docs/zendo` and the tests, in `cargo test`:
  - Each architecturally significant requirement of a specification with the status `implemented`
    or `completed` shall be named in at least one test.
  - Each requirement ID in a test or in the code shall be in a requirement table, or in a `Retired`
    or `Not used` line.
  - Each acceptance test that such a specification names shall be a test function. A terminal
    check, a browser check and a test with real Claude are not checked.
  - WHEN a test names a requirement of a specification with the status `draft`, the check shall
    list the specification as "waits for the review of the user".
    `cargo test -p zendo-checks --test governance traceability -- --nocapture` shows the list.
  - The number of gaps of each kind shall be equal to its number in
    `tests/traceability-baseline.toml`. WHEN the agent closes a gap, the agent shall lower the
    number in the same commit.

## Code review

- WHEN the agent reviews code, the agent shall write a report in "Code reviews" of
  `project-structure.toml`, from the [code review template](docs/guides/templates/code-review.md).
- IF the review finds no problem, THEN the agent shall still write the report, with an empty
  findings table.
- Each finding shall state the location, the severity, the requirement that it breaks (if there is
  one), a suggested fix, and the outcome: `fixed`, `skipped`, or `no change needed`.
- Before the agent sets the outcome `fixed`, at least one critic shall review the fix. A critic is
  a person or an agent with a new context that did not write the fix.
- IF a critic rejects a fix, THEN the agent shall change the fix and get a new critic review.
- WHEN a change has had five critic rounds, each later critic shall only check the fixes of the
  findings of the earlier rounds: whether each fix is right, and whether each finding was valid.
  It shall not build the whole project, run the full tests, or search the change for new
  findings; the agent shall give it the log of its full check of the same tree.
- IF such a later critic finds a regression that a fix brought, or a finding of high severity,
  THEN the agent shall fix it in the change. The agent shall file each other new finding as an
  issue (section Issues) and set its outcome to `skipped` with the number of the issue.
- WHEN every finding has an outcome, the agent shall set the status of the report to `completed`.

## Handoffs

- WHEN the agent hands unfinished work over to another agent, the agent shall write the handoff
  in "Handoffs" of `project-structure.toml`, in files named after the work branch, with the notes
  that the next agent needs in a folder of that name, and shall commit them on the work branch.
- A handoff shall state what is done, what is next, and what the next agent has to watch.
- The last commit of the work shall delete the handoff and the notes of its branch: `main` shall
  hold no handoff.
- `crates/zendo-checks/tests/governance/handoffs.rs` checks in `cargo test` that the folder is empty
  on `main` and in a pull request to `main`.

## Book

`docs/book` holds the zendo book: the architecture of the TUI, explained one chapter at a time.

- The book has its own rules in [docs/book/AGENTS.md](docs/book/AGENTS.md). The style rules of this
  file do not apply to the book: EARS, the two-page limit, the Keep the Altitude rule, and the
  `status` field of the front matter.
- Only the user starts a change of the book. The agent shall change a file of the book only with
  the explicit permission of the user for that change.
- WHEN the agent changes a file of the book, a reviewer shall review the change with the skill
  [.skills/zendo-book-reviewer/SKILL.md](.skills/zendo-book-reviewer/SKILL.md), at least one pass.
  A reviewer is a person or an agent with a new context that did not write the change.
- The reviewer shall record the review in the front matter of the file: the date, the
  number of passes, the result, and the hash of the whole file with an empty `hash` field.
- `crates/zendo-checks/tests/governance/book_review.rs` checks in `cargo test` that the hash in each
  review is the hash of the current file. An edit after the review, also an edit of the review data,
  fails the test.

## Defects that the agent finds

Terms:

- A defect is a test that fails or passes only by chance, a check of CI that fails, or code or a
  document that breaks a rule of this file. A failure is not a defect when the agent shows its
  cause outside the files of zendo, such as an outage of a service or a fault of the machine. A
  gap that a baseline of a check counts, such as `tests/traceability-baseline.toml`, is not a
  defect in this sense: the rules of that check apply to it.
- The change of the task is the set of files that the task changes.

Rules:

- WHEN the agent finds a defect, the agent shall fix it, also when its task did not cause the
  defect.
- IF a test fails and passes on a new run, THEN the agent shall not take the new run as the fix:
  the test passes only by chance.
- IF the defect is outside the change of the task, THEN the agent shall fix it in the pull request
  of the task, in a commit of its own that names the defect and its cause.
- IF the fix needs a decision or an approval of the user that a rule of this file or of the zendo
  session names, THEN the agent shall ask the user before it makes the fix.
- IF the user defers the fix, or the agent cannot find the cause of the defect, THEN the agent shall
  create an issue of the type `Bug` for the defect (section Issues) and shall tell the user.
- IF the user decides that a defect needs no change, THEN the agent shall not fix it.

## Issues

- WHEN the agent creates an issue, the agent shall give it its type (`Bug`, `Task` or `Feature`)
  and one label `priority: P0` to `priority: P3` in the same call, with the rules of the
  workflow Triage (`.github/workflows/triage.yml`):
  `gh api repos/{owner}/{repo}/issues -f title=<title> -F body=@<file> -f type=<type> -f "labels[]=priority: <P>"`.
- Triage runs once on each new issue. It skips an issue that has a type and a priority label at
  its first step. For any other issue its model chooses the type and the priority, and, when the
  model answers, Triage sets that type over the type of the agent and adds its own priority label
  and the label `triage: auto`.
- Triage gives each issue of the owner the label `queued`, also an issue that it skips, so the
  investigation queue (`.github/workflows/investigate-queue.yml`) takes each issue that the agent
  creates with the token of the owner.
- WHEN Triage has run on an issue that the agent created, the agent shall check its type and its
  priority labels. IF either differs from the choice of the agent, THEN the agent shall set it
  again and tell the user.

## Commits

- Each commit message shall follow [.skills/git-commit/SKILL.md](.skills/git-commit/SKILL.md): a
  Conventional Commit header (`type(scope)!: summary`, at most 72 characters, no period at the end),
  and for a large change a body with `Motivation:`, `Modifications:` and `Result:`.
- The agent shall check each message with `.githooks/commit-msg` before it commits. In a clone, turn
  the check on with `git config core.hooksPath .githooks`; CI checks every commit of a push and of a
  pull request, and the title of a pull request.
- zendo has a version for each release tag, not for each commit (ADR 0041). The agent shall change
  the package version in `Cargo.toml` and `Cargo.lock` only in the commit of a release that the
  user asks for, with the rules of [VERSION.md](VERSION.md).
- Before the agent merges a pull request, the agent shall fetch `main`.
- IF `main` changed since the last checks of the pull request, THEN the agent shall merge `main`
  into the branch and merge the pull request only after its checks pass again. The ruleset of
  `main` shall require the checks of each pull request, run on a branch that holds the head of
  `main` (ADR 0041).
- WHEN a pull request closes an issue of the type Feature or Task, its description shall have a
  section `## Requirement changes` with an item for each changed requirement: its ID, a summary of
  the change, and the specification file that holds the diff. `.githooks/pr-requirements.sh`
  checks it in CI.

## Visual evidence

- Each screen scenario shall have a snapshot in git, `tests/snapshots/<scenario>.frames`: one
  scenario for each panel and one for each main edge case of a panel. The test of the scenario
  gives keys and events to the core as messages and compares the frames that the view draws with
  the snapshot as text
  ([Visual evidence](docs/zendo/visual-evidence.md)). A new scenario goes into
  `tests/evidence/snapshots.rs` and its list `SCENARIOS`.
- WHEN a change alters what the screen shows on purpose, the agent shall update the snapshots of
  that change with `ZENDO_UPDATE_SNAPSHOTS=1` and shall commit them. The agent shall not update a
  snapshot that the change does not explain: a failing snapshot test then shows a defect.
- WHEN a change alters what the user perceives over time (an animation, a short state, a blink),
  the agent shall add a perception test, whose snapshot keeps the time between its frames
  ([Perception](docs/zendo/visual-evidence-perception.md)).
- The workflow of the pull request shows each changed snapshot as a picture before (the snapshot
  at the merge base with `main`) and after, at most 20; the agent does not make or post these
  pictures. To attach pictures by hand, the agent uses
  `.githooks/evidence-comment.sh <folder> pr <number>`, which needs `gh` 2.99.0 or newer.
- The timing values of the screen start from the
  [timing skill](.skills/ui-timing/SKILL.md). WHEN the agent sets a practice value that
  differs from a value of research or derived from it, the agent shall show both as an A/B pair of
  GIFs in a comment of the draft pull request with `.githooks/evidence-comment.sh`, so that the
  user chooses.
- WHEN a critic reviews a change that changes snapshots, the critic shall check that each changed
  snapshot follows from the change of the code.
- The snapshots and the pictures shall come only from test data, never from the files of the user.
- The [milestone of the snapshots](docs/milestones/visual-evidence-snapshots.md) states what
  applies until the perception tests are in the code.

<!-- zendo -->
## Project structure

`project-structure.toml` at the root of the repository says what lives where: for each folder or
key file, what it is (`about`) and the rules for agents (`claude`). The format is in the zendo
documentation of `project-structure.toml`.

- Before you create, move or rename a file, read `project-structure.toml` and put the file where it
  says.
- Follow the `claude` rules of the project and of each entry that covers the files that you change.
- Do not change `project-structure.toml` unless the user asks for it.

`zendo init` writes this section and replaces it when zendo changes. Write your own text outside it.
<!-- /zendo -->
