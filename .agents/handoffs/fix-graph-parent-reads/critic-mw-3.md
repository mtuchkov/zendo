---
status: "draft"
date: "2026-12-23"
scope: "refactor/tea-middle-way, the fixes of round 2: 2449388f (against critic-mw-2.md)"
reviewer: "critic-mw-3, a critic with a new context that did not write the change or its fixes"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: round 3 of the middle way (ADR 0048), the fixes of N-1 to N-7

The review checks that 2449388f fixes the findings N-1 to N-7 of critic-mw-2. It measures the
fixes against the plan of the user (`this-is-a-side-tingly-frog.md`) and the decisions of the main
session for round 2. N-1, N-2, N-3, N-4, N-6 and N-7 are fixed for what they asked. N-5 is fixed
only in part. The ADR, AGENTS.md and the skill no longer promise what a gate forbids. Two misses
of the same kind as N-2 remain, and no limitation states them. (1) A struct of `shared` that a
model holds is never state: `shared::State`, which `App` holds with 21 open fields, and
`shared::tree::Tree`, which holds 16. (2) A decision that reads X and sends a message of another
component goes unseen: `conflict::backup_failed`, `CodeNav::hover`, `Docs::give_tree`. Both change
a start value that the user approves (90, 253), or need a sentence in the ADR. Verdict:
**REJECT**, on M-1 and M-2. The other findings are low.

## Scope

Reviewed: `git show 2449388f`; `critic-mw-2.md`, `critic-mw-1.md`; the plan; the "Round 2 fixes"
part of `/tmp/s4-impl-mw-report.md`. At 2449388f (an archive in `/data0/tmp-s4/critic-mw-3`) I
read `decisions.rs`, `decision_parts.rs`, `public_fields.rs`, both test files, the new tests of
`baseline_check.rs`, `baseline-check.sh` (check_information, check_file), `graph-baseline.toml`,
ADR 0048, the diffs of AGENTS.md and the skill, and the sampled code in `src/core`.

Not reviewed: the full suite, clippy and fmt. The implementer reports 5278 tests green, and the
caller runs its own check of the tree.

### N-1 to N-7

| Finding | State | Evidence |
| ------- | ----- | -------- |
| N-1 messages and records in the state | fixed | `held` (`decisions.rs:80-85`) takes only a struct that is no message and that has a `&mut self` method or a private field. The closure follows only struct → struct `has` edges of one component. `Pointed`, `Under`, `Key`, `Stamp`, `PathMatch` and the other records are gone. 249 → 90. The message clause is not pinned (L-3). |
| N-2 decisions sent to `update` | fixed in its decided scope | `builds` (`decisions.rs:63-67`, `Built` in `decision_parts.rs:300-330`, patterns and types skipped, `matches!` read as a pattern). The test `a_message_of_the_owner_built_from_its_state_and_sent_is_a_decision` covers both the direct case and the helper. Items +4, none removed (diff of `app-graph.md`). The "read moved into a helper" case is in the module doc, the baseline comment and ADR `:98-100`. The case of a message of another component is not stated (M-2). |
| N-3 ADR against the gates | fixed (ADR, AGENTS.md) | ADR `:45-46` "a read through them is no decision"; COMP-2 supersession `:62-64` keeps "or of a sibling" forbidden; `:91-93` names both gates with their files. AGENTS.md `:184-186,195`. Old text remains in the baseline and `failure.rs` (L-1). |
| N-4 forward with a non-message result | fixed | `forwards` (`decisions.rs:58-61`) with `one` (`decision_parts.rs:244-271`). The test `a_forward_gives_only_the_message` covers the tuple, the flag with a sink, and unit with a sink. |
| N-5 untested information cases | partly fixed | (b) fixed: the new `elif` in `check_file` (`baseline-check.sh:617-618`) and its test. (a) The test claims "a key at 0" but the base never holds `graph_z` (L-2). |
| N-6 held state through an enum | fixed | The fixture has `Mode::On(Inner)`, the queue `Vec<(Msg, u8)>` with its payload, a record `Stamp`, a `&mut self` struct `Tool`, a chain `Part → Deep`, and a type of `a`. |
| N-7 line width | fixed | `SKILL.md` §4 is ≤ 100 columns (the one 101-column line, 249, comes from before this commit). The `echo` is split with `printf`. |

## Findings

| ID  | Severity | Location | Finding | Requirement | Outcome |
| --- | -------- | -------- | ------- | ----------- | ------- |
| M-1 | medium | `tests/governance/app_graph/decisions.rs:97`; `src/core/shared/state.rs:13`; `src/core/shared/tree/mod.rs:96`; `AGENTS.md:184-185` | The state never takes in a struct of `shared`, because `owner` is `None` for `shared` and the closure needs the owners of both ends to be equal. So `shared::state::State` is not counted: `App.state` holds it, it has 21 open fields and `&mut self` methods, and the root writes `app.state.*` in about 20 places. Also uncounted: `shared::tree::Tree` (16 open fields, held by the model `FileTree`), `shared::board::state::State` (5, held by `BoardLink`) and `shared::note::Note` (4, held by `Library`, `Find`, `Peek`). That is about 46 fields. AGENTS.md says "the state that the model holds" with no limit, and the ADR says "the structs of its component" without saying that `shared` never counts. | ADR 0048 rule 1 | |
| M-2 | medium | `tests/governance/app_graph/decisions.rs:63-67,140`; `decisions_tests.rs:300-303`; ADR `:98-100` | A function that reads the state of X and builds a message of another component Y, sent to Y's `update` with no message in its signature, counts nowhere. A result that wraps the message in a local enum is not seen either. Examples: `app/conflict.rs:16` `backup_failed`, which reads `Writes.stopped_for` and `Docs.texts_in_no_file` and sends `status::Msg::Append`; `codenav.rs:197` `hover`, which reads `Lsp.ready` and sends `nav::Msg::Hover`; `docs/tree_feed.rs:91` `give_tree`, which reads `Library.notes_rev` and `notes_of_folder` and sends `tree::Msg::Notes`; `app/chat_settle.rs:54` `ChatView::round`, which reads the laid rows of `Threads` and returns `Round::Asked(Out)`. Plan rule 2 counts "a `Msg` from the state of X" whatever its target. The test states the gap ("no decision about `b` by this rule"), but the ADR Limitations, the module doc and the baseline comment do not. | ADR 0048 rule 2 | |
| L-1 | low | `tests/graph-baseline.toml:176,187,207`; `tests/governance/app_graph/failure.rs:214`; `AGENTS.md:185-186`; `.skills/tea-component/SKILL.md` §ADR 0048 rule 1 | The baseline comment, both `[information]` reasons and the doc of `INFORMATION` still say "a read through a function is no debt (ADR 0048)". The ADR dropped that text in N-3, and `graph_core_cross_edges` still counts such a read. AGENTS.md and the skill say that `graph_core_cross_edges` "counts it across components", but the ADR (`:92-93`) and the key exclude the read of a parent through its child's query. | - | |
| L-2 | low | `tests/governance/baseline_check.rs:1404-1427` | `a_new_key_or_a_key_at_0_enters_the_table_of_information_only_approved` never sets up a key at 0 at the base. The base is `GRAPH_229`, which has no `graph_z`, so both rounds of the loop test an absent key. The script treats both cases the same way today, so the logic is right, but the name claims a case that the test does not cover. | #229 | |
| L-3 | low | `tests/governance/app_graph/decisions.rs:83`; `public_fields_tests.rs:161-182` | No test pins the clause `!message(graph, n)` of `held`. I removed it and ran the tests: all public-field and decision tests pass, and so does `the_numbers_of_the_graph_of_the_app_only_go_down`. The queue of the fixture holds the enum `Msg`, which the `Kind::Struct` check already drops. | ADR 0048 rule 1 | |
| L-4 | low | `src/core/app/selection.rs:86` | One of the four new N-2 items is a false positive. `transcript_text → core/agent` sends `agent::Msg::View(SettleSelection)` on every call, before it reads, and then reads the text. The message does not depend on the read. The stated co-occurrence limitation covers it. | ADR 0048 rule 2 | |

### M-1: structs of `shared` that a model holds

Suggested fix: let the closure take in a struct of `shared` that a struct of the state holds, as
state of the holder: `owner(b) == owner(a) || component(b) == Some("shared")`. Then measure again,
and correct 90 in the baseline, the ADR and the commit before the approval line. Or write the
exclusion into ADR 0048 (rule 1 or Limitations), AGENTS.md, the skill and the module doc, and
name `shared::State` in the PR body as an open point for the user.

### M-2: a decision whose message goes to another component

Suggested fix: count `builds` of a message of any component when the function reads the state of
X, not only a message of X. With my probe this adds about 8 items: `backup_failed` (docs and
writes), `round` (transcript), `settle_tail` and `settle_window` (agent), `hover` (lsp),
`give_tree` and `seen_failed` (library). Measure again and correct 253. Or name both cases in the
Limitations of the ADR, in the module doc and in the baseline comment: a message for another
component, and a message inside a result enum of the module. Then flip the test comment from "by
this rule" to "a stated limitation".

### L-1: "no debt" left in the baseline

Suggested fix: write "is no decision of rule 2 (ADR 0048)" in `graph-baseline.toml:176,187,207`
and `failure.rs:214`. In AGENTS.md and the skill, write "counts it across components, but for a
parent through the query of its child", as the ADR does.

### L-2: the key at 0

Suggested fix: make a base whose `GRAPH_229` has `graph_z = 0` (`repo_with`) for the second
round, or rename the test to "a new key".

### L-3: the message clause of the state

Suggested fix: add to the fixture of `a_public_field_of_the_state_that_a_model_holds_counts` a
field `pending: Vec<GoCmd>` with `pub struct GoCmd { pub p: u8, q: u8 }`, which must not count.

### L-4: a co-occurrence item

Suggested fix: no change in the key. Name the item in the PR body as an example of the stated
limit. Later (#363), `agent` can give the selected text after its own settle.

## Samples

`graph_public_model_fields` (90), 14 structs checked in `src/core`. All are true: each is a model,
or a struct of the same component that the state holds and that has a `&mut self` method or a
private field.

| Item | Judgement |
| ---- | --------- |
| `App.agent`, `App.keys` | true: the root model |
| `chat_view::frozen::Freeze.rows` | true: private `last`, `again`; `&mut self` `refreeze` |
| `wake::Wakes.large_edited` | true: other fields private |
| `base_pick::window::Window.*` | true: held by the base picker's model |
| `BoardLink.turns` | true: the model, private fields |
| `ChipView.*` (6) | true: private `starts`; held as `Composer.view` |
| `Composer.view`, `.tools` | true: the model of `update(composer, ..)` |
| `docs::moves::Moves.0..3` | true: `&mut self` `asked`, `answered`, `release`; held as `Docs.moving` |
| `editor::reader::Reader.*` | true: private `stop`, `cursor_y`, `keep_y` |
| `large::owner::Large.*` | true |
| `large::write::Op.*` | true by the rule (`fn merge(&mut self)`), but borderline: a value of the undo log with one private in-place helper |
| `laid::memory::Memory.*` | true: private `recent`, `dropping` |
| `transcript::thread::Thread.*` | true |
| `terms_io::terminals::Terminals.*` | true |

Misses found with a probe over the graph (structs with an open field and a `&mut self` method or a
private field that are not state): only the `shared` structs of M-1 are held by a state struct.
`shared::agent::tool::ToolInfo`, `shared::history::History`, `app::shown::Local`,
`shared::tree::changes::Changes`, `items::index::Facts` and `ui::frame::Frame` are held by no
state struct, or by none at all. No struct of a component is lost behind an enum today.

`graph_decisions_outside_owner` (253), 16 items checked:

| Item | Judgement |
| ---- | --------- |
| `agent::settle::settle → link` | true: `AgentLink.api_ready` chooses the title tick |
| `app::background::place → transcript` | true: the runs of a thread choose the threads for `leaving` |
| `app::chat_keys::back → agent` | true: `busy` of the thread chooses stop |
| `app::find::track_recent → look` | true: `Look.open` gates `FindMsg::Seen` |
| `app::side_chat::side_refused → side_chats` | true: `session_of` chooses the early return |
| `app::steps::toggle_step → agent` | true: the item kind chooses the `Step` message |
| `app::cli::send_to_cli → docs` | true: `library_view().absent` fills the message text |
| `app::work::recap::recap_now → docs` | true: the current file chooses and fills `Recaps::Ask` |
| `app::read::read_action → agent` | true: `view().shown()` chooses `Hide` |
| `docs::Docs::conflict_said → writes` | true: `Writes.text_of` chooses `NotWritten` |
| `docs::Docs::outside → library` | false positive (co-occurrence, stated): `waiting_load` goes into `load_before`, not into the messages |
| `fit::chat::settle_tail → transcript` (new) | true: loops on `laid().moves()` and sends `Settle` |
| `fit::chat::settle_window → transcript` (new) | true: same |
| `docs::loads::seen_failed → writes` (new) | true: `Writes.unsaved` chooses each `Seen` |
| `selection::transcript_text → agent` (new) | false positive (L-4) |

The diff of the items from ce505f3b holds exactly the four new items and removes none. This agrees
with the report that N-1 and N-4 did not change this key.

## Checks of the brief

- ADR 0048: 984 words after the front matter (`awk` + `wc -w`). It has the sections of
  `docs/guides/templates/adr-template.md` (Context, Options, Decision, Consequences,
  Verification), `status: "draft"`, no `approved` field, no Decision record section and no AI
  attribution. Lines over 100 columns are only the front matter and the table rows.
- AGENTS.md and the skill agree with the gates, except for the wording of L-1 and the scope of the
  state in M-1.
- Do the new tests pin the rules? `builds`: removing it fails `settle` and `tail`, and widening it
  fails `other`. `forwards`: the old rule fails `p` and `f`, and dropping the unit clause fails `q`.
  The return message: the old path prints "strict at 0" or nothing, so the test fails. The enum,
  owner, chain and record clauses of the state are pinned. The message clause is not (L-3, checked
  by mutation).
- The return from `[information]` passes `baseline-check` with only a ✓ line. A probe shows that a
  return above 0 with no `[numbers]` item passes the script. `tests/governance/exceptions.rs:197`
  fails it in `cargo test`, though, and a new `[numbers]` item needs `Exception approved:` in the
  script. So the return stays gated. No finding.
- Commit message: `.githooks/commit-msg` passes. The version stays 0.165.118, the same as the
  parent, as in the rest of the stack (critic-mw-2 noted it).

## Checks run

In the archive `/data0/tmp-s4/critic-mw-3` of 2449388f (`CARGO_TARGET_DIR` in it,
`CARGO_INCREMENTAL=0`), since deleted:

- `cargo test --test governance -- decision public_field information the_numbers_of_the_graph
  forward`: 16 passed.
- A temporary probe test (not part of the change): structs with an open field and behaviour or a
  private field outside the state, and functions that read a foreign state, build a message and
  have no message in their signature. Its output is the source of M-1, M-2 and the misses above.
- A mutation: without `!message(graph, n)` in `held`, the same tests still pass (L-3).
- A probe of `baseline-check.sh` for a return from `[information]` with and without a `[numbers]`
  item.

## Verdict

REJECT. M-1 and M-2 are unstated misses of the same kind as N-2. Each changes a start value that
the user approves (90, 253), or needs a sentence in ADR 0048 before the approval lines. L-1 to L-4
are low.
