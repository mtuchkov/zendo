---
status: "draft"
date: "2026-12-23"
scope: "refactor/editor-draws..refactor/tea-middle-way (d4738f8c, 7327cb3e, c76fe05b)"
reviewer: "critic-mw-1, a critic with a new context that did not write the change"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: the middle way for the TEA rules (ADR 0048 and its checks)

The review checks the three commits against the plan of the user
(`this-is-a-side-tingly-frog.md`): ADR 0048, the two new keys of the app graph, the information
mechanism of `baseline-check.sh`, the removal of `tea_flat_messages`, and the text of AGENTS.md
and the skill. The ADR, the removal of `tea_flat_messages` and the shell diff are sound. The new key
`graph_decisions_outside_owner` is not ready for its approval line. It counts a function that
only calls the decision of the owner, which is the fix that the key itself prescribes. It also
misses the main way that the root gives commands (`&mut Commands`). So the start value 34 is
neither precise nor complete. Verdict: **REJECT**.

## Scope

Reviewed: `git log -p refactor/editor-draws..refactor/tea-middle-way`; the plan; the report of the
implementer; `tests/governance/app_graph/{decisions,public_fields,failure,edges,report,tea}.rs`
and their tests; `tests/graph-baseline.toml`; `tests/app-graph.md` (a sample of 12 of the 34
decision items and all 16 public-field items, checked against `src/core`);
`.githooks/baseline-check.sh` (the full diff, plus the functions that it touches);
`tests/governance/exceptions.rs`; ADR 0048, ADR 0028, `docs/zendo/internals/components.md`,
AGENTS.md, `.skills/tea-component/SKILL.md`.

Not reviewed: no build and no test run (the tree of worktree 4 is in use; the implementer reports
5271 tests green and the baseline-check result). The ADR template that the brief names,
`.skills/adr/templates/0000-template.md`, does not exist in this repository. The ADR was checked
against `docs/guides/templates/adr-template.md`, the template that `project-structure.toml` names
for `docs/architecture/decisions`.

Checked with no finding:

- ADR 0048 follows the template: front matter (`status: "draft"`, no `approved`, `note`,
  `sources`), Context, Options, Decision with "shall" sentences, Consequences, Verification. It has
  946 words and no "Decision record" section. The `note` says "auto-approved for the final
  review", as for ADR 0047. It has no AI attribution. It states the parts of COMP-2, COMP-3 and
  COMP-5 that it supersedes, word by word. ADR 0028 changed only in its `note`. The only change to
  `components.md` is the reference line, and the COMP rows are unchanged.
- `tea_flat_messages`: the removal is complete. `tea_flat.rs`, `Graph.kept`, `KEPT`,
  `kept_problems`, the RULES and SENTENCES entries and the tests are gone, and no source or skill
  names the key. The remaining references are history (ADR 0042, handoffs) and fixture text
  (`graph_changes.rs`). The line `= 0` and the empty `[tea_flat_messages_kept]` are needed:
  `check_gone` fails a key of the base above 0 that leaves, and `check_tables` fails a table of the
  base that leaves with no header. `failure::RETIRED` allows them only at 0 or empty, and a test
  covers this.
- `baseline-check.sh`: `unread` still uses `FUNCS`, not `ITEM`, so the format check still covers
  `[information]`. Key comparison, new exceptions, ends, programs, reasons, tables and closes are
  unchanged. Only `check_gone` and the item rule changed. `exceptions.rs` excludes
  `[information]` from the count, and 101 − 18 + 2 = 85 holds.
- The graph test still checks that the report items of the information keys are current.
  `failure::check` rejects a stray, missing or numbered information key. The two small-source
  tests cover what the plan asks for: a public field of each visibility; a decision through a
  query, a field, a held part and a parameter, and through `&mut Vec<Cmd>`; a read for the view;
  a query that gives no message; a call of `update`; and a decision from its own state.
- Sampled public fields: `App.agent`, `App.keys` (`src/core/app/mod.rs:190,192`) and
  `BoardLink.turns` (`src/core/board_link.rs:49`) are real `pub` fields of models. The 13 others
  are real too, but see R-6.
- Sampled decisions that are real decisions outside their owner: `Agent::job_tick`
  (`jobs.takes_job()` guards the jobs messages), `Agent::name_tick` (reads `Thread.items/busy`
  into a `names::Msg`), and `ChatView::settled`.

## Findings

| ID   | Severity | Location | Finding | Requirement | Outcome |
| ---- | -------- | -------- | ------- | ----------- | ------- |
| R-1  | high     | `tests/governance/app_graph/decisions.rs:129` | A function that only calls the decision of the owner and returns its message counts as a decision outside the owner. Only `update` is excluded. `Docs::written_moved_in`, `Docs::text_place_in` and `Docs::read_places_moved_in` (`src/core/docs/editor_fit_queries.rs:59-84`) are one-line forwarders to `Writer::*`, which already gives the `read::Msg`. All three are items. So the fix that the key prescribes ("a function of `core/X` gives the message, and the caller calls it") does not lower the key. No test covers the case. | ADR 0048 rule 2 | |
| R-2  | high     | `tests/governance/app_graph/decisions.rs:72` | A decision is recognised only by a type whose name ends with `Cmd`, `Msg` or `Out`. The root gives its commands through `cmds: &mut Commands` (`src/core/app/commands.rs:9`, a struct of `Vec<Cmd>`). About 495 functions of `src/core` take `&mut Commands` and return no message, and none of them can be an item. Example: `core::app::code_search::open_query` reads `app.docs.library_view()` and pushes commands, and it is not listed. The value 34 leaves out the largest class of root decisions. | ADR 0048 rule 2 | |
| R-3  | medium   | `docs/architecture/decisions/0048-opaque-modules-and-decisions-with-their-data.md:47,63`; `AGENTS.md:185` | Rule 1 says "any module may call" the `pub fn`s. The COMP-2 supersession says that a component "may name the type that it calls" (a sibling). Gating checks still count both. `graph_core_cross_edges` (597) counts a query read by a non-parent, and a parent read through a method that returns a reference to a child type (`Threads.get` → `&Thread`). `component_neighbors` of `tests/core-baseline.toml` (`a_component_names_no_neighbor`) counts the naming of a sibling. COMP-7 ("links only in the nearest common parent") is not discussed, but its key `tea_edges_past_the_parent` leaves the gate. The Consequences section names none of this. | COMP-2, COMP-7 | |
| R-4  | medium   | `.githooks/baseline-check.sh:123,259,287` | Moving a key out of the gate needs no approval. Any key named in an `[information]` table of any baseline passes `check_gone`, also above 0 at the base, and needs no `Exception approved:` line. Only the graph test checks the content of the table, and only in `graph-baseline.toml`, against a constant that a commit can extend. Before this change, a key above 0 could not leave. The plan takes exactly two keys out of the gate. Taking out a further key is a decision of the user (#229). | #229 | |
| R-5  | medium   | `tests/governance/app_graph/public_fields.rs:58` | `graph_public_model_fields` counts only the struct with the `update`. It does not count the state types that the model holds, which `decisions.rs::state` does count as state. `transcript::Thread` has 12 `pub` fields, and `Threads::get` hands it out. `jobs::RecapJob` has 9, and `large::Large` has 15 `pub(super)` fields. The key can reach 0 while the model is still not opaque. | ADR 0048 rule 1 | |
| R-6  | low      | `tests/governance/app_graph/public_fields.rs:17`; `tests/app-graph.md:3410-3422` | 13 of the 16 items are `pub(super)` or `pub(in crate::core::<own component>)`, so they are visible only inside the component that owns them. The definition uses the Rust module, which is precise, but rule 1 is about the owner. The ADR does not say whether such a field is debt. | ADR 0048 rule 1 | |
| R-7  | low      | `tests/governance/app_graph/decisions.rs:1-20` | The key counts a function that both gives a message and reads X, with no data flow between the two. `Docs::writes_update` returns the outs of `writes.update`, and its read of `writes.runs` decides only the state of Docs (`load_before`). `Docs::logs_said` packs `Logs.view()` into an `Out`. Both count. | ADR 0048 rule 2 | |
| R-8  | low      | `AGENTS.md:189`; ADR 0048 `:50`; `.skills/tea-component/SKILL.md:186` | Rule 2 says "module X", but the key measures the component (`core::<name>`, through `component`/`owner`). For example, `core::docs::loads` reading `core::docs` is not an item. | ADR 0048 rule 2 | |
| R-9  | low      | `AGENTS.md:190-200` | AGENTS.md cites "(COMP-2)" and "(COMP-5)" for reworded text that differs from the approved rows of `components.md`, which keep "shall not read" and "each child" until the review. | COMP-2, COMP-5 | |
| R-10 | low      | `.githooks/baseline-check.sh:10`; `.skills/tea-component/SKILL.md:60` | The change adds lines of 128 and 149 columns to files that wrap at 100. "but in the table `[information]`" reads as "also in" more easily than as "except in". | - | |
| R-11 | low      | `tests/governance/app_graph/failure.rs:62,97` | RULES keeps fix texts for the two information keys that prescribe an out-message (COMP-3) for a read. This goes against rule 1. The texts are no longer printed, but they are the stated fix of the key. | ADR 0048 rule 1 | |

### R-1: a forwarder to the owner's decision counts

Suggested fix: exclude a `reads` edge into a method of X whose own signature gives a message, as
`update` is excluded: the call is a delegation to the decision of X. Add a small-source test: the
root calls `self.b.next()` (which gives `Vec<Out>`) and returns its result, and has no item.
Measure again, and correct the value in ADR 0048, the baseline and the commit text.

### R-2: decisions through `&mut Commands` are not seen

Suggested fix: treat a parameter `&mut T`, or a result, where T is a struct that holds a message
in a field (a `has` edge into a `Cmd`/`Msg`/`Out` type, such as `Commands`), as a message. Add a
small-source test with `cmds: &mut Commands` that reads `b.ready()`. Measure again before the user
gets the approval line for `numbers.graph_decisions_outside_owner`.

### R-3: rule 1 against the gates that still count reads and sibling names

Suggested fix: in the Consequences of ADR 0048, state which gating checks still count a read
through a `pub fn` of a non-child or the naming of a sibling type: `graph_core_cross_edges`,
`component_neighbors`, and the cycle cuts. Also state what happens to COMP-7. Either narrow rule
1 and the COMP-2 supersession to what the checks allow, or list the change of those checks as an
open point for the review of the user.

### R-4: leaving the gate needs no approval

Suggested fix: in `baseline-check.sh`, treat a new item of `[information]` (one that the base did
not have) as a named exception that needs `Exception approved: information.<key>`, and read
`[information]` only in `tests/graph-baseline.toml`. This pull request then carries two more
approval lines for the two keys of the plan. Add a case to
`a_key_of_the_base_above_0_leaves_the_gate_into_the_table_of_information`.

### R-5: held state with public fields is not counted

Suggested fix: count the fields of each type of the state set that `decisions.rs::state` builds,
not only those of the models. Or state in ADR 0048 and in the module doc that held types are not
counted, and why.

### R-6: fields visible only inside their own component

Suggested fix: state in ADR 0048 that a field visible beyond its declaring Rust module counts,
also inside its component. Or count only a visibility that reaches beyond the component.

### R-7: co-occurrence, not data flow

Suggested fix: state the over-approximation in the module doc and in the Limitation bullet of the
ADR ("a function that gives a message and reads X, whether or not the message depends on the
read").

### R-8: module or component

Suggested fix: write "the component X" (or "the module of the component X") in the three texts,
as the Consequences section of the ADR already does.

### R-9: COMP IDs cited for reworded text

Suggested fix: cite "COMP-2 as ADR 0048 narrows it" and "COMP-5 as ADR 0048 narrows it" until the
rows change.

### R-10: line width and wording

Suggested fix: wrap the two lines at 100 columns and write "except in the table `[information]`".

### R-11: stale fix texts of the information keys

Suggested fix: give the two RULES entries a fix in line with ADR 0048, such as "read through a
`pub fn` of the owner; move a decision into the owner (rule 2)".

## Checks run

Read-only git commands and source reads only. I ran no build and no test: the worktree build of
the caller runs there, and the findings rest on the source and on the committed report.

## Verdict

REJECT: R-1 and R-2 change the start value of a new number before the user approves it. R-3 and
R-4 are gaps between the plan and the gates.
