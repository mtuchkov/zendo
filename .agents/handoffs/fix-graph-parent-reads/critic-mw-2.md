---
status: "draft"
date: "2026-12-23"
scope: "refactor/tea-middle-way, the fixes of round 1: 17560ef5 and c8e47e40 (against critic-mw-1.md)"
reviewer: "critic-mw-2, a critic with a new context that did not write the change or its fixes"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: round 2 of the middle way (ADR 0048), the fixes of R-1 to R-11

The review checks that 17560ef5 and c8e47e40 fix the findings R-1 to R-11 of critic-mw-1. It
measures the fixes against the plan of the user (`this-is-a-side-tingly-frog.md`) and against the
decisions of the main session for this round. Ten findings are fixed. R-3 is fixed only in part,
and R-10 in part. The new `&mut` sink and held-state rules work as intended for the decision key.
The state set now closes over the messages of the root, though, so the field key counts the
payloads of `app::Msg` that the runtime builds. Both keys still miss a known class of decisions.
None of this changes a number that the user approves blind, except N-1. That one changes the
start value 249 of `graph_public_model_fields`. Verdict: **REJECT**, on N-1 and N-2. The other
findings are low or can go into the ADR text.

## Scope

Reviewed: `git show 17560ef5`, `git show c8e47e40`; `critic-mw-1.md`; the plan; the round-1 part
of `/tmp/s4-impl-mw-report.md`. At c8e47e40 I read `decisions.rs`, `public_fields.rs`,
`edges.rs` (`fields`), `baseline-check.sh` (gather, check_gone, check_information,
check_file, known/starts, the approved lines), `exceptions.rs`, `baseline_check.rs` (the
information test), `graph-baseline.toml`, `core-baseline.toml` (`component_neighbors`), ADR 0048,
`components.md` (the COMP rows), AGENTS.md and the skill.

Sampled from `tests/app-graph.md` at c8e47e40:

- Decisions, 16 items, each checked in `src/core`: `chat::paste_in` (agent, docs),
  `cli::forks::fork_slot`, `conflict::quit` (docs, writes), `files_open::place_when_open`,
  `files_open::when_open`, `files_open::shown`, `attention::fork_turn_ended`, `code_nav::ask`,
  `decor_ask::ask` (agent, docs), `fit::model::send`, `steps::step_to_chat`, `version::peek_at`,
  `side_chat::keys::close_children_of`, `work::title::titled`. Each is a true item by the
  definition of the key: the function gives a message or takes `&mut Commands`, and it reads the
  state of X to choose or to fill the message. I found no false positive caused by the name of a
  message type: every type ending with `Msg`, `Out`, `Cmd`, `Cmds` or `Commands` in `src/core` is a
  message, a command or a sink. The diff of the items from 7327cb3e shows that R-1 removed exactly
  the three `Docs::*_in` forwarders and changed no other detail.
- Public fields, 10 structs, each checked: `Large`, `Thread`, `RecapJob`, `app_config::Config`
  and `app::new::Facts` are real held state. `app::target::Pointed` and `Under` are the payload of
  `app::Msg::Pointer`, which `src/runtime/pointer.rs:45` builds (N-1). `lsp::Key`,
  `large::Stamp`, `rekey::KeyTarget`, `find::rank::PathMatch`, `fonts::Font`, `nav::Landed` and
  `editor::kinds::Say` are plain value records that a model holds (N-1, the second half).

Not reviewed: I ran no build and no test. The implementer reports 5274 tests green, and the
caller runs its own check. Note for the caller: during this review the checkout of
`.worktrees/4` changed to `refactor/editor-draws` (HEAD 022c9f74). I did not cause it. The
first reads (the ADR, `app-graph.md`, the script) came from the tea-middle-way tree. Every later
read used `git show c8e47e40:<path>`. These commits do not change `src/`.

### R-1 to R-11

| Finding | State | Evidence |
| ------- | ----- | -------- |
| R-1 forwarder counts | fixed | `decisions.rs:131` excludes a read `(type, method)` of a decision method. Test `a_forward_to_the_decision_of_the_owner_is_no_decision`. Items 34 → 31, only the three `*_in` forwarders gone. See N-4 for an abuse path that no code uses today. |
| R-2 `&mut Commands` missed | fixed | `MESSAGES` adds `Cmds` and `Commands`. Test `a_decision_through_a_sink_of_commands_counts` (also `&mut Vec<Msg>`, and a `&mut usize` that does not count). 31 → 249. A class of misses remains (N-2). |
| R-3 rule 1 against coupling gates | partly fixed | COMP-7 stays, and the Consequences name both gates. The COMP-2 supersession still allows what `component_neighbors = 0` forbids (N-3). |
| R-4 leaving the gate unapproved | fixed | `check_information` and `GRAPH`; `exceptions.rs` skips the table only in the graph baseline. The test covers no line, the line, base has it, leaves with no item, and another baseline. Two cases are untested (N-5). |
| R-5 held state not counted | fixed, with a new defect | `public_fields.rs` uses `decisions::state`. Test `a_public_field_of_the_state_that_a_model_holds_counts`. The state set also takes in message payloads (N-1). |
| R-6 field inside its component | fixed | The ADR (rule 1, `:46`), the module doc and the baseline comment say that the field counts. |
| R-7 co-occurrence | fixed | The module doc, the baseline comment and ADR `:97` state it. |
| R-8 module or component | fixed | Rule 2 names the component in the ADR, AGENTS.md and the skill. Rule 1 names the module. |
| R-9 COMP IDs for reworded text | fixed | AGENTS.md cites ADR 0048 for the reworded bullets. |
| R-10 line width, wording | partly fixed | "except in the table" is fixed, and so is the script comment. `SKILL.md:61` is still 154 columns: the re-wrap moved the overflow down one line (N-7). |
| R-11 stale fix texts | fixed | `failure.rs:64,99`. |

## Findings

| ID  | Severity | Location | Finding | Requirement | Outcome |
| --- | -------- | -------- | ------- | ----------- | ------- |
| N-1 | medium | `tests/governance/app_graph/decisions.rs:92-112`; `src/core/app/held_model.rs:16` | The state set follows `has` edges through enums, also through message types. `Held` holds `Vec<(Msg, At)>`, so `app::Msg` and every payload of it count as state of the root. `graph_public_model_fields` therefore counts `Pointed` (4) and `Under` (5), the payload that `src/runtime/pointer.rs:45` builds as a literal. It also counts plain value records that a model holds: map keys, file stamps, rank results. The module doc says that a message is no state, but the code does not exclude it. | ADR 0048 rule 1 | |
| N-2 | medium | `tests/governance/app_graph/decisions.rs:3-25`; `src/core/app/fit_chat.rs:125,153` | A decision that hands its message to the child's `update` directly, or through a root helper, has no message or sink in its signature and is not seen. One example is `fit_chat::settle_tail`, which loops on `app.agent.threads().get(key).laid().moves()` and sends `TranscriptMsg::Settle`. A read moved into a root helper that gives no message also goes unseen: `place_when_open` reads `info::note_facts(app)` and `large::lines(app)`. This lowers the key with no move into the owner. The Limitations bullet names neither case. | ADR 0048 rule 2 | |
| N-3 | medium | `docs/architecture/decisions/0048-opaque-modules-and-decisions-with-their-data.md:63,89-91`; `AGENTS.md:186` | The COMP-2 supersession says a component "may name the type that it calls", but `component_neighbors` (strict at 0) still fails each line that names a sibling. Rule 1 says "a read through a function is no debt", and the Consequences say "a call through a `pub fn` is no debt". Yet `graph_core_cross_edges` (597, gating) counts a read through a query by any component other than the parent, not only the name of a type. Also, `graph_core_cross_edges` is in `tests/graph-baseline.toml`, not in `core-baseline.toml` as `:89` reads. | COMP-2 | |
| N-4 | low | `tests/governance/app_graph/decisions.rs:131-140` | A method of X is a forward whole as soon as its signature names a message or a sink, whatever else it returns. A caller can read the non-message part, such as the `bool` of `fn f(&self, out: &mut Vec<Out>) -> bool` or the data of a `(T, Vec<Out>)`, and decide on it with no item. No such public method exists today, and no test pins the rule. | ADR 0048 rule 2 | |
| N-5 | low | `tests/governance/baseline_check.rs:1365-1401` | Two cases of `check_information` are untested. (a) A key at 0, or absent at the base, that enters `[information]`: it needs approval, which is right. (b) A key of the base's `[information]` that goes back to the gate: `check_file` then fails it with "it was strict at 0" whenever its value is above 0, a message that does not fit that case. | #229 | |
| N-6 | low | `tests/governance/app_graph/public_fields_tests.rs:56-75` | The R-5 test covers a chain of structs only. It does not cover a type reached through an enum variant or through a message, the path that brings in N-1. | ADR 0048 rule 1 | |
| N-7 | low | `.skills/tea-component/SKILL.md:61`; `.githooks/baseline-check.sh:322` | `SKILL.md:61` is still 154 columns, from the same sentence as before (R-10). The new `echo` line of `check_information` is 204 columns. Other `echo` lines of the script are long too, so this one is only noted. | - | |

### N-1: messages and value records in the state set

Suggested fix: stop the closure of `state` at a node for which `message()` is true. Then a
message and the types that only a message reaches are not state. Measure again. Next, decide
whether a plain value record held by a model counts. One option is to skip a type that the graph
already treats as a fact. The other is to state in ADR 0048 that each such record counts toward
goal 0. Put that choice in the PR body as an open point. Correct 249 in the baseline, the ADR and
the commit text before the approval line.

### N-2: decisions with no message in the signature

Suggested fix: count a function that calls the `update` of another component's model (the graph
already has the `reads` edge with `via == "update"`), or whose body builds a value of a message
type, as giving a message. Or state both misses in the Limitations bullet of ADR 0048 and in the
module doc: a direct `update` call, and a read moved into a helper that gives no message.

### N-3: the supersession allows what a gate forbids

Suggested fix: drop "and may name the type that it calls" from the COMP-2 supersession, or add
"within the gates `component_neighbors` and `graph_core_cross_edges`". In the Consequences, write
that `graph_core_cross_edges` counts a read through a query by a component other than the parent,
so such a read is no debt under rule 1 and still raises the gate. Name the file of each key.

### N-4: forward of a method with a non-message result

Suggested fix: take into `forwards` only a method whose result names nothing but messages (or
unit with a `&mut` sink). Add a test case of a method that returns `(bool, Vec<Out>)`.

### N-5: untested cases of the information gate

Suggested fix: add both cases to
`a_key_of_the_base_above_0_leaves_the_gate_into_the_table_of_information`. For case (b), give a
message that names the return from `[information]`.

### N-6: test of the held state through an enum

Suggested fix: add a model that holds an enum whose variant carries a struct with a `pub` field.
With N-1, also add a model that holds a queue of its own `Msg`, whose payload does not count.

### N-7: line width

Suggested fix: wrap `SKILL.md:61` at 100 columns. Optionally split the `echo` of
`check_information` over two `printf` arguments.

## Checks of the questions of the brief

- Can the R-1 "forward" rule hide a decision? If F calls a decision of X and then decides on its
  result, F handles the out-messages of X. That is the TEA path (COMP-3) and is no defect. The one
  gap is N-4: a decision method that also returns data.
- The R-4 script logic: if the base names the key in the table, it passes with no line. If the
  base does not name it, or the base has no graph baseline, the key needs
  `Exception approved: information.<key>`. A key above 0 at the base passes `check_gone` only
  through the graph table, and needs the line too. A key at 0 or a new key needs the line (N-5a,
  untested). Another baseline with the table fails. `$work/base` is reused only as a temp file.
  The approval does not enter `admitted`, so `governance_exceptions` is not affected. The logic is
  right. N-5 lists the gaps in the tests.
- The ADR has 997 words after the front matter (`wc -w`, table rules included). It follows the
  template `docs/guides/templates/adr-template.md`, has `status: "draft"`, has no Decision record
  section and has no AI attribution. The text issue is N-3.
- AGENTS.md and the skill agree with the keys, except where N-3 applies.
- Outside the findings: none of the five commits of the branch raises the version in `Cargo.toml`
  (all 0.165.118, the same as the base). This follows the practice of the stack, and the version
  bump at merge time covers it.

## Checks run

Read-only git commands (`git show`, `git grep`, `git log`, `git diff`) and source reads only, with
no build and no test, as the brief asks.

## Verdict

REJECT. N-1 changes the start value of `graph_public_model_fields` before the user approves it.
N-2 and N-3 are gaps between the rules and what the keys and the gates do: fix them in the code or
state them in the ADR. N-4 to N-7 are low.
