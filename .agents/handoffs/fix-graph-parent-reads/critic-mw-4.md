---
status: "draft"
date: "2026-12-23"
scope: "refactor/tea-middle-way, the fixes of round 3: 09843282 (against critic-mw-3.md)"
reviewer: "critic-mw-4, a critic with a new context that did not write the change or its fixes"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: round 4 of the middle way (ADR 0048), the fixes of M-1, M-2 and L-1 to L-4

The review checks that 09843282 fixes the findings M-1, M-2 and L-1 to L-4 of critic-mw-3. It
measures them against the plan of the user (`this-is-a-side-tingly-frog.md`) and the decisions of
the main session for round 3. All six findings are fixed. The new values 141 and 261 come out of
the code: I checked them with probes over the real graph and judged 13 and 12 items. The probes
found no miss and no double count. The change adds no false item beyond the co-occurrence limit
that the ADR states (`ChatView::round`). The tests pin both new rules; I checked this by mutation.
What remains is low: the skill still describes the old rule 2; the docs do not say that a read of
a `shared` struct of the state names no component; a wrapper enum makes a forward against the N-4
rule; the board's own `Msg` record makes false wrappers; and one ADR line is 147 columns wide.
Verdict: **ACCEPT**.

## Scope

Reviewed: `git show 09843282`; `critic-mw-3.md` (and `critic-mw-1.md`, `critic-mw-2.md` for
context); the plan; "Round 3 fixes" of `/tmp/s4-impl-mw-report.md`. In an archive of 09843282
(`/data0/tmp-s4/critic-mw-4`, since deleted) I read `decisions.rs`, `public_fields.rs`, both test
files, the changed test of `baseline_check.rs`, `failure.rs`, `graph-baseline.toml`, ADR 0048,
AGENTS.md, the skill, the diff of `tests/app-graph.md`, and the code of each sampled item in
`src/core`.

Not reviewed: the full suite, clippy and fmt (the caller runs its own check of the tree), and
`.githooks/baseline-check.sh` end to end. Its four expected failures are the implementer's report.

### The findings of round 3

| Finding | State | Evidence |
| ------- | ----- | -------- |
| M-1 shared structs of the state | fixed | `state` takes in `component(b) == Some("shared")` under the same `held` rule (`decisions.rs:108`). +51 items, all fields of `shared::state::State` (21), `tree::Tree` (16), `board::state::State` (5), `note::Note` (4), `tree::changes::Changes` (3) and `history::History` (2); 90 + 51 = 141. A probe over the graph lists every `shared` struct that is held: each one that a state struct holds is now state. `ToolInfo` and `CallItem` are held only by messages and enums and correctly stay out. `Note` (held by `Find`, `Peek`, `Library`) and `Latest` (13 holders) are counted once per field: the key has no owner, so there is no double count. ADR, AGENTS.md (unchanged, "the state that the model holds"), the skill, the baseline comment and both module docs agree. |
| M-2 a message of any component, or wrapped | fixed | `decisions` = gives a message, sink or wrapper, or builds one (`decisions.rs:143-146`); the per-X `builds` filter is gone. Exactly +8 items, none removed (diff of `app-graph.md`); they are the 8 that critic-mw-3 predicted. The new `a_message_wrapped_in_a_result_enum_is_a_decision` and the `other` case pin both parts. The ADR, the baseline comment and the module doc state the new rule. The skill does not (L-5). |
| L-1 "no debt" | fixed | No "no debt" is left in `src`, `tests`, `docs`, `.skills` or AGENTS.md. AGENTS.md:186 and the skill (`SKILL.md:186-187`) now name the parent exception, as ADR:92-93 does. |
| L-2 the key at 0 | fixed | The second case uses `repo_with` with `graph_z = 0` at the base, and the working copy moves it into `[information]`. It fails with "information.graph_z … is new" and passes with the approval line. |
| L-3 the message clause | fixed | The fixture holds `pending: Vec<GoCmd>`, and `GoCmd` has a private field. The implementer's mutation shows the test fails without `!message`. The fixture is sound: `GoCmd` is closed and ends with `Cmd`. |
| L-4 a co-occurrence item | fixed (as decided) | The key is not changed. The ADR (`:97-98`), the baseline comment and the module doc name "a message sent on each call before the read". |

## Findings

| ID  | Severity | Location | Finding | Requirement | Outcome |
| --- | -------- | -------- | ------- | ----------- | ------- |
| L-5 | low | `.skills/tea-component/SKILL.md:190` | Rule 2 of the skill still says "or as a message of X given to its `update`". The gate now counts a message of any component, and a message wrapped in a result enum, so the skill describes the round 2 rule, not the gate. | ADR 0048 rule 2 | |
| L-6 | low | `docs/architecture/decisions/0048-…md:77-86`; `SKILL.md:185-186`; `tests/graph-baseline.toml:68-78`; `decisions.rs:28-29` | The ADR and the skill say a `shared` struct that the state holds is state ("of its holder", in the skill). The main session's decision says the same. But rule 2 treats it as state of no component: a read of it names no X. Only the module doc says so. A probe finds no decision today that reads a `shared` state struct of another component's holder. The only hits are the board `State`'s own methods, which are false through L-8. So nothing is lost today, but the limit is unstated. | ADR 0048 rule 2 | |
| L-7 | low | `tests/governance/app_graph/decisions.rs:74-77,136` | `forwards` uses `gives`, so a function whose whole result is a wrapper enum is a forward, and calls of it are no read. A wrapper such as `Round { Done(bool), Asked(Out) }` is a flag beside a message. N-4 (`decision_parts.rs:78`, `one`) reads such a result as a query, not a forward. Today the forwards that come only from wrappers are `ChatView::round`, `Held::update` and ten `News::from` impls. None of them hides a foreign read (no item was removed), but the rule disagrees with N-4. | ADR 0048 rule 2 | |
| L-8 | low | `decisions.rs:56-62`; `src/core/shared/board/events.rs:62,115` | `wrappers` uses the name rule of `message`, so `shared::board::events::Event` counts as a wrapper: it wraps the board's own `Msg`, which is a record of a board post, not a TEA message. This makes `BoardLink::new_threads`, `BoardLink::leases`, `compact::channel_snapshot` and `compact::post_snapshot` decisions. No item comes from it today. The name rule was there before, but the wrapper rule spreads it. | ADR 0048 rule 2 | |
| L-9 | low | `docs/architecture/decisions/0048-opaque-modules-and-decisions-with-their-data.md:98` | The edited Limitations line is 147 columns wide, in prose (not a table row or the front matter). | - | |

### L-5: the skill's rule 2

Suggested fix: write "(also into `&mut Commands`, wrapped in a result enum of the module, or as a
message of any component given to an `update`)" in `SKILL.md:190`.

### L-6: a read of shared state names no component

Suggested fix: add one clause to the ADR Limitations, the skill and the baseline comment: "a read
of a struct of `shared` names no component X". Or attribute the read to the only component that
holds the struct, where there is one. A probe found 0 such items today, so the number stays 261.

### L-7: a wrapper as a forward

Suggested fix: in `forwards`, test `whole` with `message` only, and keep `gives` for `decides` and
for the builds. Add a case to `a_forward_gives_only_the_message`: a method of `b` that gives
`enum R { Done(bool), Asked(Out) }` and that a decision of the root calls counts as a read. Or
state in the ADR that a wrapper enum is a forward.

### L-8: the board's `Msg` makes false wrappers

Suggested fix: no change to the keys now. Name it next to the other limits of the name rule, or
skip `shared` enums in `wrappers` (a `shared` enum is in no component). Renaming the board record
is for a later ticket.

### L-9: line width

Suggested fix: break ADR line 98 at 100 columns.

## Samples

`graph_public_model_fields` (141): 13 of the 51 new items, checked in `src/core/shared`.

| Item | Judgement |
| ---- | --------- |
| `shared::state::State.theme`, `.threads`, `.tree`, `.history` | true: `App.state` holds it, with `&mut self` `set_session`, `take_session`, `forget_note`, `move_note` |
| `shared::tree::Tree.view`, `.sel`, `.find`, `.main_checkout` | true: `FileTree` holds it, with `&mut self` `next_view`, `made_by_the_scan` |
| `shared::board::state::State.msgs`, `.posts` (pub(super)) | true: `BoardLink` holds it, with private `by_id` and `claims`; `pub(super)` reaches outside the module |
| `shared::note::Note.path`, `.title` | true by the rule, borderline: private `body`, `hash`, `lines` guard an invariant, but `Note` is also a value that `library::msg::Msg` and `find::msg::News` carry. It is the same kind as `large::write::Op` in round 3 |
| `shared::history::History.common` | true: `shared::State` holds it, with `&mut self` `push`, `merge` |
| `shared::tree::changes::Changes.shown` (pub(super)) | true: `Tree` holds it, with `&mut self` `moved_here`, `set_own_moves` |

Probe of misses: every `shared` struct that is held, with its holders. `Matcher`, `FindRules`,
`Items`, `items::index::Index`, `Latest`, `Ticket`, `fold::Opened`, `Listing`, `Made`,
`listing::Node` and `shown::Inputs` are state now but have no open field, so they add no item.
`ToolInfo` and `CallItem` are held only by messages and enums. No struct is lost behind an enum
except `transcript::laid::RowPlace` under `settle::Then`, which belongs to another component and
is no state of the root anyway.

`graph_decisions_outside_owner` (261): all 8 new items and 4 older ones.

| Item | Judgement |
| ---- | --------- |
| `conflict::backup_failed → docs` (new) | true: `Docs.texts_in_no_file` and `Docs.writes` choose `status::Msg::Append` |
| `conflict::backup_failed → writes` (new) | true: `Writes.stopped_for` chooses the same message |
| `ChatView::round → transcript` (new) | false positive, inside the stated co-occurrence limit: `Threads.get` gives `moves`, which goes into `self.asked`. `Out::Settle` and the early returns depend only on `freeze` |
| `fit::chat::settle_tail → agent` (new) | true: `Agent.threads()` gives the laid rows that fill `TranscriptMsg::Settle` and end the loop |
| `fit::chat::settle_window → agent` (new) | true: `Agent.threads`, `Agent.view` give `start_rows`, which fill `Settle` |
| `CodeNav::hover → lsp` (new) | true: `Lsp.ready` gates `nav::Msg::Hover` |
| `Docs::give_tree → library` (new) | true: `notes_rev`, `notes_of_folder`, `today` choose and fill `tree::Msg::Notes` |
| `docs::loads::seen_failed → library` (new) | true: `Library.waiting_load` gates the `WritesMsg::Seen` messages |
| `agent::Agent::name_tick → transcript` | true: the threads fill `names::Msg::Check` |
| `app::info::scan_tree → docs` | true: `library_view().in_repo` and `worktree_of` choose the scan |
| `app::questions::question_key → agent` | true: `input_empty` and `threads().asking` choose the `Choice` |
| `app::work::review::review_now → docs` | true: `writing` and `edit_dirty` choose the save (commands into `cmds`) before the review message |

The forwards and decisions that come only from wrappers (probe): no item comes from them. The
+8 all come from "a message of any component".

## Checks of the brief

- ADR 0048: 997 words after the front matter. It has the sections of the template (Context,
  Options, Decision, Consequences, Verification), `status: "draft"`, no `approved` field, no
  Decision record section and no AI attribution. One prose line is wide (L-9).
- AGENTS.md, the skill, the baseline comments, `failure.rs` and the gates agree, except for L-5
  (skill rule 2) and L-6 (the shared limit is unstated outside the module doc).
- New tests fail without their rule (mutations in the archive):
  - Without the `shared` clause, `a_public_field_of_the_state_that_a_model_holds_counts` fails.
  - Without wrappers in `gives`, `a_message_wrapped_in_a_result_enum_is_a_decision` fails.
  - The `other` case builds `core::a::Msg` (probe), so the old per-X `builds` would drop it.
  - L-2 and L-3 pin their cases, as above.
  - Not separately pinned: wrappers in the builds clause. It is covered by `decides` in the same
    test.
- The commit message passes `.githooks/commit-msg`. The version stays 0.165.118, as in the rest of
  the stack (noted in earlier rounds).

## Checks run

In `/data0/tmp-s4/critic-mw-4` (archive of 09843282, its own `CARGO_TARGET_DIR`,
`CARGO_INCREMENTAL=0`), since deleted:

- `cargo test --test governance -- decision public_field information the_numbers_of_the_graph
  forward skill`: 21 passed.
- Temporary probe tests (not part of the change): the wrapper enums; every held `shared` struct
  with its holders and state flag; the decisions and forwards that come only from wrappers; the
  structs behind an enum of the state; the decisions that read a `shared` state struct of another
  holder's component.
- Mutations: drop the `shared` clause, and drop the wrappers from `gives`. Each fails its test.

## Verdict

ACCEPT. M-1, M-2 and L-1 to L-4 are fixed. The values 141 and 261 match the code, and the probes
found no miss or double count. L-5 to L-9 are low.
