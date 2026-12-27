---
name: zendo-boyscout
description: Use for each pull request of zendo, before it leaves draft and again after a change of a Rust file or of a file of docs/, or of a rule on main. Part I, TEA: an architect reviews the change against the core and the runtime (ADR 0028). Part II, requirements: a reviewer reviews it against the discipline of the requirements. Part III, performance: once for each stack, at its end, the perf tests compare main and the head. A critic agrees with parts I and II, and the pull request commits the evidence in .boyscout/pr-<number>.boyscout.
---

# Boyscout review

Each pull request leaves zendo cleaner than it found it: it keeps the core and the runtime
(part I), the discipline of the requirements (part II) and the time of the loop (part III) in
place, and records the evidence that the check `.githooks/boyscout.sh` reads in CI.

## Roles

- **Architect** (part I) and **reviewer** (part II): a person, or an agent with a new context, that
  did not write the change. It reads the rules and the diff, and lists the findings.
- **Critic**: a person, or an agent with a new context, that wrote neither the change nor its
  fixes. It checks each finding, each fix and each decision of its part, and agrees or rejects.

Give each of them the diff and the rules, not your conclusions.

## Scope

Fetch `main`. The change is `git diff origin/main...HEAD`. A pull request with no Rust file and no
file of `docs/` still runs both parts: the architect and the reviewer say so.

## Part I: TEA

The architect writes or checks the architecture note of the pull request: the section
`## Architecture` of its description, from the
[architecture note template](../../docs/guides/templates/architecture-note.md). Each row of the
note matches the diff: the crates, the pillars, the components, the new `pub` items and the new
dependencies; each answer against The Elm Architecture; the known limits of ADR 0050 that the
change uses or adds; and the verdict, with its follow-up for "erodes". A wrong or missing row is a
finding of part I.

The architect starts from the diff of `tests/app-graph.md` and `tests/graph-baseline.toml`
(`git diff origin/main...HEAD -- tests/app-graph.md tests/graph-baseline.toml`): each edge
between components that comes or goes, each item of a key `tea_*` that comes or goes, each change
of the component tree, and each number that changes. The pull request names each changed edge
between components; a number goes only down.

Then the architect reads `AGENTS.md` (section "Architecture: the core and the runtime"), ADR 0028
and `docs/zendo/internals/core-and-runtime.md`, and checks each changed file of `src/` and
`tests/` against each rule of them. In particular:

- CORE-1: the core makes no file, process, network, clock, thread, channel or terminal call, and
  does not use the asynchronous runtime (tokio). New IO lives in `crates/zendo-runtime/src/runtime`, or in a module that
  only the runtime calls, never in a module that holds a model, also where older code does so
  (`crates/zendo-runtime/src/docs`).
- CORE-2, CORE-3: the core holds all the state and makes each decision; an effect leaves it as a
  `Cmd`, and its result comes back as a `Msg`. The runtime decides nothing: it calls a service only
  for a command or a subscription of the core, and gives each result to the core.
- CORE-4, CORE-5: a test of the core gives values only, with no file, no agent and no wait; a
  service talks to the core only through the runtime.
- CORE-6, CORE-7: `init` gives the first model and commands with no IO; the first frame waits for
  nothing; the loop of the UI waits only for messages and for the timer of the frame.
- CORE-8: the core and its tests name no path of the runtime.
- MODEL-2, MODEL-3: the model is data only, with no channel, no file, no handle of a task, a thread
  or a process, and no lock, cell or atomic; only `update` changes it, as the response to a
  message.
- COMP-1, COMP-2: a new part with a state is a component with its own model, messages, `update`
  and view; it reads and changes no other model, and names no type of its parent or a sibling.
- COMP-3, COMP-7: a change in another component goes as an out-message; the nearest common parent
  decides which messages its children get.
- COMP-5: keys, clicks, pastes and answers reach a component as its own wrapped messages, not as
  calls into its model.
- COMP-6, TICKET-1: the runtime gives a result as a message of the component that asked, with its
  ticket or key; the core applies it only while the model waits for it.
- OVERLAY-1, OVERLAY-5, KEYMAP-5: one overlay stack with no fixed order of priority; no key in the
  core but `esc`: keys come from the actions of the keymap.
- COMP-4: a test of a component gives its model and a message, and checks its model, its commands
  and its out-messages, with no other component.
- The compiler holds the rules of the core where it can (ADR 0050): clippy and the type pins of the
  core pass, a change adds no text check of a rule of the core and keeps each compiler form (a
  private field, a restricted visibility, a pin, a ban of a clippy file), and a new known limit is
  in ADR 0050. `crates/zendo-checks/tests/governance/app_graph.rs` passes; the numbers of `tests/graph-baseline.toml` do not go up
  (`.githooks/baseline-check.sh --base <merge base>`), and a change that removes an old pattern
  lowers its number in the same commit.

Code of the pull requests merged since the core and the runtime came (issue #160) gets the same
review line by line, also where the change only touches it. IF a finding of part I cannot be fixed
within these rules, THEN stop and ask the user: a fix shall add no exception, no public field and no
door into a model.

## Part II: requirements

The reviewer reads `AGENTS.md` (sections "Project structure", "Documentation and requirement
authority", "No AI attribution", "Failure requirements", "Code", "Tests", "Book", "Commits" and
"Visual evidence") and `VERSION.md`, and checks the change against each rule of them. In particular:

- Project structure: each new file is where `project-structure.toml` says; no top-level folder, no
  folder of `docs/` and no entry of `project-structure.toml` changes without the approval of the
  user.
- Requirements: each new behavior has a requirement in the specification of its feature, in EARS,
  with an ID of that specification; no ID is new outside a specification that the user reviews; no
  retired ID comes back; a specification splits its requirements into architecturally significant
  ones with acceptance tests, and detailed ones, as the template says.
- Status: the `status` field holds one value of its enum; `approved` or a later status comes only
  after the user approved.
- Documents: decisions are records in `docs/architecture/decisions/` with no "Decision record"
  section; a document keeps to two pages and one level of detail, links its parent and children,
  and the tree of documents mirrors the folders, with no `README.md` as a node; temporary behavior
  is in a milestone, which names its acceptance tests.
- Failures: a specification has a failure requirement only where the behavior differs from the
  failure default; a feature that writes or deletes user data states what it does not change and
  what happens when the write is not completed; a fix of uncovered behavior adds a requirement to
  the failure default or to the specification of the feature; user data is written only with
  `zendo::atomic` (FAIL-2).
- Tests: the tests came first and fail without the change; each test names the requirements that
  it verifies (a test of a rule of `AGENTS.md` names its section); each test runs in parallel, in
  a folder of its own, starts with a step that removes what an earlier run left, and changes no
  environment variable and no current directory of the process; a test that cannot run in
  parallel is `#[serial]` or `#[file_serial]` with the reason; WHEN an architecturally significant
  requirement changes, the tests that it touches are checked again.
- Code: each exception of a governance check (`tests/*-baseline.toml`) has its reason and its
  issue or its date of approval; a new one, also a new program in `[external_programs]` or a new
  file in `[own_writes]` of `tests/lists-baseline.toml`, or a changed end comes only with its line
  `Exception approved: <table>.<name>` in the pull request (#229), and the critic confirms each such
  line against a message of the user; no utility that the user must install; unit tests in a
  `*_tests.rs` file, not inline;
  files of at most 300 lines and functions of at most 70, with fewer branches after a refactoring;
  iterators in place of nested loops; `actionlint` before a change of `.github/workflows/`.
- Checks: `crates/zendo-checks/tests/governance/traceability.rs` and `crates/zendo-checks/tests/governance/doc_limits.rs` pass; each number of their baselines
  is the exact count, and a change that closes a gap lowers it in the same commit.
- Commits: each message follows `.skills/git-commit/SKILL.md` and passes `.githooks/commit-msg`;
  only the commit of a release changes the version, by `VERSION.md`; a pull request that closes a
  Feature or a Task has the section `## Requirement changes`, with an item for each changed
  requirement: its ID, a summary and the specification file that holds the diff.
- No AI attribution: the user is the author of each commit; no commit message, pull request
  description, document or code names an AI agent, a model or an AI tool as its author or source,
  and none has a `Co-Authored-By` line or a link to an agent session.
- Where the change alters what the screen shows, the pull request has the pictures of Visual
  evidence, or, while the milestone of Visual evidence holds, the words in their place; a change of
  the book has the explicit permission of the user and its review.

## Part III: performance

`AGENTS.md`, section "Boyscout review", states the rule: when, the gate, and where the table goes.
The details:

- **When.** Once for each stack of pull requests, after the last change of code of the stack and
  before the stack leaves draft, on the head of its top pull request. A pull request without a
  stack gets its own run. A change of a Rust file after the run needs a new run. The lower pull
  requests of the stack leave draft only after the top one has its table: `.githooks/boyscout.sh`
  looks for it in the branches.
- **A quiet machine.** Post `cpu:perf-measurement` on the board, ask the other zendo sessions to
  pause their builds and tests, and check that no cargo runs (`ps`). Release the post at the end.
- **The run.** `.githooks/perf-compare.sh origin/main <head>`. It builds each revision in a copy
  of its own with a target of its own (some GB under `$TMPDIR`), runs the perf tests of
  `crates/zendo-runtime/src/runtime/terminal_perf_tests.rs` in a release build exactly three times
  (`ZENDO_PERF_RUNS=3`), and prints the part `[performance]`: for each step the reference, the
  gate, the longest cycle of `main` and of the head (the best of the three runs: the least longest
  cycle), the change, and the verdict of the head. Alone, without the variable, the test runs at
  most three times and passes at the first run within its gates. The script stops when `main` or
  the head gives no numbers. When `main` has no perf test, it gets the test of the checkout;
  where that test needs an API that `main` has not, `PERF_TEST_FROM=<rev>` names a revision whose
  test fits `main` and has the same table of references.
- **The gate.** The reference of a step is its longest cycle on `main`, the best of three runs on
  a quiet machine, rounded up to the next whole millisecond (the table of
  `crates/zendo-runtime/src/runtime/terminal_perf_reference_tests.rs`); the gate is the reference +20 %. The
  step `start`, the loop from its first commands up to its first frame after the data are loaded
  (for the transcript, after its events were applied), has no gate: the script prints its numbers
  apart, as information. The 8 ms of the budget and the 4 ms of a slow `update` are information
  too.
- **The verdicts.**
  - "within" passes; "lower the reference" (faster by a whole millisecond or more) passes and asks
    for a lower reference, measured again on a quiet machine.
  - "OVER its gate" blocks the stack: fix the code, not the reference.
  - "new step" (a step that `main` has not) passes; its gate comes from the table of the head, and
    above it the verdict is "OVER its gate".
  - "removed" (a step of `main` that the table of the head no longer lists) passes.
  - "no value" blocks: a step that the table of the head lists but that gave no number, or a step
    with no reference.
- **A change of the steps.** A step keeps its name while it does the same work. A renamed step
  shows as "new step" under its new name and as "removed" under its old one, but keeps the
  reference of `main`: the pull request copies the line of `main` under the new name, and the row
  "new step" shows it from the table of the head. A step whose work changes gets a new name, and
  its reference comes from the quiet run of the head: the column of the head of
  `.githooks/perf-compare.sh`, rounded up to the next whole millisecond, with the run named in the
  comment of the table. A removed step leaves the table. Part II of the review checks each new or
  changed line of the table against that run.
- **The check.** `.githooks/boyscout.sh` reads the run, the commit after `->` in the field
  `compared`, and the commit of `main` before it. It fails when the run is no ancestor of the head
  or a Rust file changed after it (a file that a merge brought from the base unchanged does not
  count); when the commit before `->` is no commit of `origin/main` or of `main` (not of the base,
  which for the top pull request of a stack is the branch below it); on a row whose verdict blocks,
  or whose number of the head is above its gate; on a step of the table of references of the head
  with no row, on a row "removed" whose step that table still lists, on a row of another verdict
  whose step it does not list, and on a row "new step" whose step the table of `main` lists; on a
  reference other than the one of the script (the table of the head for a "new step", the table of
  `main` for any other row, or the table of the head where `main` has none) and on a gate other than
  the reference +20 %. For `top = <n>`, it fails when no branch that contains the head holds
  `.boyscout/pr-<n>.boyscout` whose table passes these checks at the head of that branch, and it
  prints the fault of each branch that holds the file.

## Findings

Each finding has an ID (`B-1`, `B-2`, ...), its part (`tea` or `requirements`), its severity
(`high`, `medium` or `low`), the rule, the place as `path:line`, a summary and a suggested fix
(`fix`). Fix each one, or ask the user: only the user decides that a finding stays (`skipped`) or
needs no change (`no change needed`). Then give the critic of each part its findings, the diff of
the fixes and the decisions. IF the critic rejects a fix or a finding, THEN change it and ask a
critic again.

## Evidence

Write `.boyscout/pr-<number>.boyscout`, with the number of the pull request, and commit it:

```toml
pr = 162
reviewed = "<the full id of the commit that the reviews and the critics saw>"
date = "2026-12-11"

[tea]
rules = "AGENTS.md: Architecture: the core and the runtime; ADR 0028; core-and-runtime.md"
architect = "done"
critic = "agreed"

[requirements]
rules = "AGENTS.md: Project structure; Documentation and requirement authority; No AI attribution; Failure requirements; Code; Tests; Book; Commits; Visual evidence; VERSION.md"
reviewer = "done"
critic = "agreed"

[[finding]]
id = "B-1"
part = "tea"
severity = "medium"
rule = "COMP-5"
where = "crates/zendo-core/src/core/app/base_pick.rs:17"
summary = "Input reaches the window through a function, not a wrapped message."
fix = "Wrap the keys and the clicks of the window in its messages."
outcome = "fixed"
```

Part III goes after `[requirements]`: the top pull request of a stack, or a pull request without
a stack, pastes the output of `.githooks/perf-compare.sh`:

```toml
[performance]
compared = "origin/main 31f37065 -> HEAD 5b86915d"
table = """
| test | step | reference | gate | origin/main | HEAD | change | verdict |
|---|---|---|---|---|---|---|---|
| perf-tree | tree_open | 1.000 ms | 1.200 ms | 0.970 ms | 1.110 ms | +14.4 % | within |
"""
```

Each other pull request of the stack names the top pull request and its run:

```toml
[performance]
top = 190
compared = "origin/main 31f37065 -> HEAD 5b86915d"
```

`outcome` is `fixed`, `skipped` or `no change needed`. A review with no finding has no
`[[finding]]` table. The file names roles, not the agents or tools that had them. The file is the
report of this review: it takes the place of a report in "Code reviews".

## Last step: clean up

Delete each `.boyscout` file of `.boyscout/` that `origin/main` already holds
(`git ls-tree --name-only origin/main .boyscout/`), but not `.gitkeep`. Then commit and push with
the rules of `AGENTS.md`; CI runs `.githooks/boyscout.sh`.

WHEN the pull request changes a Rust file or a file of `docs/` after the reviewed commit, run the
skill again and set `reviewed` to the new commit. A file that a merge of `main` brings unchanged
does not count; a file of the pull request that the merge changes does.

WHEN a commit of `main` that the reviewed commit does not hold modifies or deletes `AGENTS.md`, or a
file of `docs/zendo/internals/` or `docs/architecture/decisions/` that existed at the reviewed
commit, run the skill again: the rules changed after the review. A new file does not count, and
neither does a change of a decision record only in its front matter
([ADR 0041](../../docs/architecture/decisions/0041-versions-on-release-tags-and-a-branch-up-to-date-with-main.md)).
