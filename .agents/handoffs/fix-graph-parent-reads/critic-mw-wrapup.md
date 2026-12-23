---
status: "completed"
date: "2026-12-23"
scope: "refactor/tea-middle-way, PR #427, refactor/editor-draws..7affb63c: the wrap-up of the critic rounds 1 to 5 of ADR 0048 and the check of 7affb63c"
reviewer: "critic-mw-wrapup, a critic with a new context that did not write the change or its fixes"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: wrap-up of the middle way (ADR 0048), rounds 1 to 5 and 7affb63c

The review checks that each finding of critic rounds 1 to 5 is fixed or handled, checks the round 5
fix 7affb63c (P-1 to P-4), and compares the description of PR #427 with the code. Of the 34 findings
of rounds 1 to 5, 32 are fixed in code or text. L-4 was closed by a decision of the main session:
the key stays as it is and the limitation is stated. P-5, a text fix of the PR, is fixed in part,
and its rest becomes W-1. 7affb63c
is correct. Both message rules are pinned by tests, and each test fails when its rule is reverted.
The graph and the numbers 141 and 261 do not move. One new low finding: the PR has not received
7affb63c and 062ca804, and its text does not state the new message rule. Verdict: **ACCEPT**.

## Scope

Reviewed: `critic-mw-1.md` to `critic-mw-5.md`; the plan `this-is-a-side-tingly-frog.md`;
`git show 7affb63c` (the skill, ADR 0048, `decisions.rs`, `decisions_tests.rs`,
`graph-baseline.toml`); `git diff 7affb63c 062ca804` (only `critic-mw-5.md`); `gh pr view 427`;
the types in `src/core/shared` whose names end with `Cmd`, `Msg` or `Out`.

Not reviewed: the design (as the brief asks); the full suite and clippy (the caller runs its own
check of the tree); `baseline-check.sh` end to end. 7affb63c changes only comment lines of
`graph-baseline.toml`, so the four failures that round 5 measured stay the same.

## Findings of rounds 1 to 5

| Round | ID | Severity | Verified outcome | Evidence |
| ----- | -- | -------- | ---------------- | -------- |
| 1 | R-1 forwarder counts | high | fixed | round 1 fix (3a924925); `forwards`, test `a_forward_to_the_decision_of_the_owner_is_no_decision`; confirmed by round 2 |
| 1 | R-2 `&mut Commands` missed | high | fixed | `MESSAGES` has `Cmds`, `Commands`; test `a_decision_through_a_sink_of_commands_counts`; round 2 |
| 1 | R-3 rule 1 against coupling gates | medium | fixed | partly fixed in round 1; the rest (N-3) fixed in 2449388f; round 3 |
| 1 | R-4 leaving the gate without approval | medium | fixed | `check_information`, `Exception approved: information.<key>`; round 2 |
| 1 | R-5 held state not counted | medium | fixed | `decisions::state`; round 2. Its side effect N-1 was fixed in round 3 |
| 1 | R-6 a field inside its own component | low | fixed | ADR rule 1, module doc; round 2 |
| 1 | R-7 co-occurrence | low | fixed | the limitation is stated in the ADR, the module doc and the baseline; round 2 |
| 1 | R-8 module or component | low | fixed | rule 2 names the component; round 2 |
| 1 | R-9 COMP IDs for reworded text | low | fixed | AGENTS.md cites ADR 0048; round 2 |
| 1 | R-10 line width, wording | low | fixed | the rest of the fix came as N-7 in 2449388f; round 3 |
| 1 | R-11 stale fix texts | low | fixed | `failure.rs`; round 2 |
| 2 | N-1 messages and records in the state | medium | fixed | `held`, 249 → 90 (2449388f); round 3 |
| 2 | N-2 decisions sent to `update` | medium | fixed | `builds`, later widened by M-2; rounds 3 and 4 |
| 2 | N-3 the ADR allows what a gate forbids | medium | fixed | ADR, AGENTS.md; the skill text (P-2) fixed in 7affb63c |
| 2 | N-4 a forward with a non-message result | low | fixed | `one`, test `a_forward_gives_only_the_message`; round 3 |
| 2 | N-5 untested information cases | low | fixed | (b) in 2449388f; (a) through L-2 in 09843282; round 4 |
| 2 | N-6 held state through an enum | low | fixed | fixture `Mode::On(Inner)` and the others; round 3 |
| 2 | N-7 line width | low | fixed | round 3 |
| 3 | M-1 `shared` structs of the state | medium | fixed | 09843282, 90 → 141; round 4 probes |
| 3 | M-2 a message of another component, or wrapped | medium | fixed | 09843282, 253 → 261; round 4 |
| 3 | L-1 "no debt" left in texts | low | fixed | round 4 |
| 3 | L-2 the key at 0 | low | fixed | `repo_with` with `graph_z = 0`; round 4 |
| 3 | L-3 the message clause of `held` | low | fixed | `GoCmd` fixture; round 4 |
| 3 | L-4 a co-occurrence item | low | no change needed | the main session decided to keep the key as it is. The ADR, the module doc, the baseline and the PR text ("a message sent on every call counts too") state the limitation |
| 4 | L-5 the skill's rule 2 | low | fixed | 6a7dece2; round 5 |
| 4 | L-6 a read of `shared` names no component | low | fixed | 6a7dece2; round 5 |
| 4 | L-7 a wrapper as a forward | low | fixed | 6a7dece2, case `w`; round 5 mutation |
| 4 | L-8 the board's `Msg` makes false wrappers | low | fixed | 6a7dece2 dropped all of `shared`. 7affb63c (P-1) narrowed this to the record structs, and the record test still pins it (mutation B below) |
| 4 | L-9 line width | low | fixed | round 5 |
| 5 | P-1 the `shared` exclusion is too wide | low | fixed | 7affb63c: `message` = a name ending with `Cmd`, `Msg`, `Out`, `Cmds` or `Commands`, on a struct or enum of a component or an enum of `shared`. `shared::agent::Cmd`, `lsp::client::Cmd` and `find_grep::Out` are messages again; `board::events::Msg` (a struct) is not. Both tests fail under their mutation (below). The ADR Limitations, the skill rule 2, the module doc and the baseline comment state the rule. The claim "`shared` holds no decision" is gone |
| 5 | P-2 the skill forgets the sibling | low | fixed | `SKILL.md:52` "names no type of its parent, a sibling or the root" |
| 5 | P-3 the broken doc line | low | fixed | `decisions.rs:26-33` rewrapped. Lines 2 and 178 are over 100 columns (a link and a string), but they are older than this commit |
| 5 | P-4 the ADR Verification | low | fixed | "a decision outside its owner through a query", "a read for the view" and "an enum payload" are back. 1,000 words after the front matter (`wc -w`), within the limit |
| 5 | P-5 the PR description | low | fixed in part | (a) "or builds one" and (c) "the rules section, §4, §7, §8, §10" are fixed. (b) the `shared` read limitation is fixed. The message rule of 7affb63c and (d) the push are still open: see W-1 |

## New findings

| ID  | Severity | Location | Finding | Requirement | Outcome |
| --- | -------- | -------- | ------- | ----------- | ------- |
| W-1 | low | PR #427 description and head | The head of the PR is 95dd2b8d, so GitHub and CI have not seen 7affb63c and 062ca804. The key bullet says that a decision gives "a command, a message or an out-message of any component" and does not state the message rule of 7affb63c: an enum of `shared` named `…Cmd`/`…Msg`/`…Out` is a message, and a record struct of `shared` is not. Everything else matches the code: 141, 261, the four gates, the kept coupling gates, the `[information]` mechanism, the `tea_flat_messages` removal and the skill sections. | - | |

### W-1: the PR text and head lag 7affb63c

Suggested fix: push 7affb63c and 062ca804. Add the message rule to the limitations of the decision
key in the PR body, for example "a message is a type named `…Cmd`, `…Msg` or `…Out` of a component,
or such an enum of `shared` (`shared::agent::Cmd`); a record struct of `shared` (the board post) is
none". After the push, run the full check of the new head and watch CI.

## Checks run

In `/data0/tmp-s4/critic-mw-w`, an archive of 7affb63c with its own `CARGO_TARGET_DIR` and
`CARGO_INCREMENTAL=0`, since deleted:

- `cargo test --test governance -- app_graph`: 144 passed, including
  `a_command_enum_of_shared_is_a_message`, `a_record_of_shared_named_like_a_message_is_no_message`
  and `the_numbers_of_the_graph_of_the_app_only_go_down`.
- Mutation A, the `shared` enum clause turned off, with `ZENDO_UPDATE_GRAPH=1`: only
  `a_command_enum_of_shared_is_a_message` fails (`decisions_tests.rs:214`). `tests/app-graph.md`
  stays the same.
- Mutation B, the `shared` clause widened to structs, with `ZENDO_UPDATE_GRAPH=1`: only
  `a_record_of_shared_named_like_a_message_is_no_message` fails (`decisions_tests.rs:197`).
  `tests/app-graph.md` stays the same. So 141 and 261 hold under both rules.
- `cargo fmt --all -- --check`: clean. `cargo test --test governance -- doc_limits code_size skill
  traceability`: 14 passed. `decisions.rs` has 183 lines.
- `.githooks/commit-msg` on the message of 7affb63c: passes. `graph-baseline.toml` changes only
  in comment lines.

Version: no commit of the PR raises `Cargo.toml` (0.165.118, as at the base). Rounds 2 to 5 noted
this as the practice of the stack, with the bump at merge time, so it is not a finding here.

## Verdict

ACCEPT. Every finding of rounds 1 to 5 is fixed or closed by a recorded decision. 7affb63c is
correct and pinned by tests in both directions. W-1 is low: a push and one sentence in the PR body.
