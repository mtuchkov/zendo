# Critic of R1 part H, round 6 (H3): does the compiler hold what is claimed

Heads: H3 tip `r1j-h3` = aac5b3e1 (4 commits on 938dd936), removal tip `r1j-h3-removal` = fb847a7c.
Clone `/data0/tmp-s4/s6/crit-r1h6`, target `/data0/tmp-s4/s6/crit-r1h6-target` (deleted at the end).
Logs `/data0/tmp-s4/s6/crit-r1h6-logs/` (plants in `plants/<label>.log`), tools `/data0/tmp-s4/s6/crit-r1h6-tools/`.
Nothing committed, nothing pushed.

## Verdict

**Accept.** Every claim of the report, ADR 0050, AGENTS.md, model.md, components.md and the doc comments that
the compiler holds a rule held under my own plants (34 plants, each reverted, tree clean after each). No medium or
high finding. Four low findings: two bypass forms that are not in "Known limits", one inconsistent class, and one
test comment that reads as a COMP-1 rule check.

## Findings

| # | Location | Severity | Requirement | Finding | Suggested fix | Outcome |
| -- | -- | -- | -- | -- | -- | -- |
| 1 | ADR 0050 table row "MODEL-2, the item of a call" (class a, limit "—"); r1h-user-items "Rules and their class" | low | MODEL-2 | `CallItem` derives `Debug`, so `format!("{item:?}")` in the core gives the JSON text past the bans of `new` and `json_text`. The compiler lets it through, and it is not in "Known limits". | Record it as a known limit (class b), or drop `Debug` from `CallItem` if nothing needs it. | open |
| 2 | ADR 0050 row "One arm for each message and command (#186)"; L18 | low | #186 | The old `one_arm.rs` refused `#[cfg]` on a variant of `Msg`/`Cmd`. Exhaustiveness holds only for each configuration, so a variant with `#[cfg]` and its arm can be missing in one build. Not recorded. | Add it to L18 and to the ADR row. | open |
| 3 | ADR 0050 row CORE-4 (class a, limit "a helper that waits under another name"); user items "CORE-4 … (a) … L6" | low | CORE-4 | Class (a) means the compiler holds all of the rule, but the row names a known limit (L6). | Change the class to (b), or keep (a) and say the limit is outside the rule. | open |
| 4 | `crates/zendo-checks/tests/governance/app_graph/pillars_tests.rs` `each_child_of_a_pillar_has_a_name_of_its_own` | low | COMP-1 | It reads the real core and asserts a naming property under a "COMP-1:" comment, so it reads as a text check of a rule of the core that stayed (D-H3-7). It is needed for the graph to be correct: the graph names a child by its module alone, and `of_the_core` already fails on two groups with one name. | Reword the comment as a precondition of the graph, not a COMP-1 rule, and name it with the graph in D-H3-7 / U-items. Or move it into the graph's failure path. | open |

## Plants (all on the H3 tip, `cargo clippy -p <crate> --all-targets -- -D warnings`, reverted)

Some logs also show noise: an `absolute_paths` error for a long path that I wrote, or `dead_code` for a planted
item. I checked that the expected error is in each log.

| Claim | Plant | Result |
| -- | -- | -- |
| CORE-1: clippy bans IO in the core | `std::fs::read` in `app/fit.rs` | refused: disallowed method (c1-io) |
| CORE-1: the core depends on base only | `zendo::VERSION` in `fit.rs` | E0433 (c1-root) |
| CORE-4: sleeps | `thread::sleep` in `key_seq_tests.rs` | refused: disallowed method (c4-sleep) |
| CORE-4: channels | `mpsc::channel` in a core test | refused (c4-channel) |
| CORE-4: the waits of test-support | `waits::wait_until`; `waits::stepped` + `step`/`end` | refused, both (c4-wait, c4-stepped) |
| CORE-4: `Signal` type, also in an expression | `waits::Signal::new()` in a core test | refused: disallowed type (c4-signal-expr) |
| MODEL-2 pin, a part other than the one the implementer used | `Cell<u8>` / `OnceCell<u8>` / `Rc<u8>` field in `KeySeq` | E0277 at `app/mod_tests.rs:30` (the pin), lib builds (m2-cell, m2-oncecell, m2-rc) |
| MODEL-2: clippy bans `Sender`, `Child` | a field of each in a struct of `screen/key_seq.rs` | refused: disallowed type (m2-sender, m2-child) |
| MODEL-2: `Receiver` banned also in the docs pillar (no pin there) | `Receiver<u8>` field in `docs/storage.rs` | refused (m2-receiver-docs) |
| MODEL-2: `CallItem::new`, `json_text` | each in `codenav/nav.rs` | refused, both (m2-callitem-text, m2-callitem-new) |
| The forbid of the bans: no `allow` turns them off | `#[allow(clippy::disallowed_types)]` + `Sender` | E0453 (ban-allow) |
| MODEL-3: private fields | `app.tips.open = true`; `app.overlays.0.clear()` in `fit.rs` | E0616, both (m3-tips-field, m3-overlays-field) |
| COMP-2: a child of a pillar is private | `pub use crate::core::agent::sessions` in `docs/storage.rs` | E0603 (comp2-other-pillar) |
| COMP-2 shared / PILLAR-6: base below the core | `crate::core::docs::Docs` and `zendo_core::…` in base `backup_io.rs` | E0433, both (shared-core, shared-core-crate) |
| A6W-8: base forbids IO in `text/windows` | `std::fs::read` in `windows/ring.rs` | refused (a6w8-io) |
| D-R1-2: one constructor | `shown::Kept(1u8)` in `fit.rs` | E0423 (kept-build) |
| D-R1-2: no `DerefMut` | `&mut *app.docs` | E0596 (kept-mut) |
| D-R1-2: no unsafe code | pointer cast in `unsafe {}` | refused: `unsafe_code` forbid (kept-unsafe) |
| VIEW-1: the pins of the view | `draw_over(app: &mut App)` | E0308 at the pin (and the callers) (view-mut) |
| #186: no arm that takes the rest, `on_msg` | `_ => {}` for one variant; `other => drop(other)` for two | refused by `match_wildcard_for_single_variants` and by `wildcard_enum_match_arm` (arm-rest1, arm-bind2) |
| #186: the forbid cannot be relaxed | `#[allow(..both lints..)]` on the match + `_ =>` | E0453, both lints (arm-allow) |
| #186: a second arm | a second `Msg::Tick` arm | `unreachable_patterns` error (arm-twice) |
| #186: `perform` (runtime) | `_ => Vec::new()` for `Cmd::Copies` | refused (perform-rest) |
| MSG-2: handlers `pub(in crate::core)` | `crate::core::app::fit::fit` from runtime `perform.rs` | E0603 (msg2-handler) |
| #304: `wildcard_imports` in the lib | `use crate::core::*;` in `fit.rs` (names in use) | refused: "usage of wildcard import" (glob-core2) |
| #304: a module named `prelude` | `mod prelude { … } use prelude::*;` | refused too: no prelude bypass (glob-prelude) |
| L19: a glob in test-only code | `use crate::keys::*;` in `key_seq_tests.rs` | passes, rc 0, as L19 says (glob-test) |

A first glob plant had an unused glob behind `#[allow(unused_imports)]`. It passed (rc 0) because clippy
`wildcard_imports` lints only a glob whose names are used. That was a fault of my plant, not a gap: glob-core2
holds. The log is kept as `plants/glob-core.log`.

## Other checks of common.md

- No baseline rises (`baseline-check` rc 0 on both tips). No door, exception, `testing` hook or `cfg(test)`
  re-export was added: the only new core module is a private `#[cfg(test)] mod tests` of `app/mod.rs`. The
  test-support diff changes only doc comments.
- `Cargo.toml`, `docs/book`, `project-structure.toml`, `tests/snapshots` and `tests/app-graph.*` are unchanged in
  938dd936..fb847a7c. The snapshots are byte-equal.
- Commits: the 5 messages pass `.githooks/commit-msg`. Author and committer are the user. There is no
  Co-Authored-By line and no AI attribution: "the agent" in the messages is the agent pillar or the AGENTS.md
  rule. There is no version bump.
- Requirements: no requirement ID lost its last test. MODEL-2, MODEL-3, COMP-2, CORE-1, CORE-4, VIEW-1, PILLAR-6,
  TICKET-1/2, KEYMAP-5, COMMAND-6, MSG-2/3, MODEL-7, COMP-1/5/11, MOUSE-2 and VIEW-4 are each still named by 2 to
  57 test files at the removal tip. The IDs that only deleted files named (B4D-*, S13B-*, S13C-*, S81-120,
  W52X-8, A6W-8, R2B-3) are plan labels with no requirement table. The traceability test passes.
- Text checks: no file of `tea_rules/`, `shown_updates.rs`, `wrappers.rs`, `one_arm*`, `message_time.rs` or
  `ink_source.rs` is left. No new code reads source to check a rule. The only remaining text tests are the
  helper tests of the group scan (finding 4). No doc names a deleted test except
  `docs/zendo/tea-demo/tea-demo-rules.md`, whose tests live in the out-of-scope `tea_demo_source.rs` (U14).

## Evidence of the checks

- H3 tip aac5b3e1 (`full-h3.log`): clippy `--all-targets -D warnings` rc 0. nextest: 5735 passed, 14 skipped,
  rc 0. `cargo test --doc` rc 0. `fmt` 1.100.1 `--check` rc 0. `baseline-check --base 172b1108` rc 0 (5
  baselines). Snapshots diff 0. Tree clean. First run, no rerun, no crash.
- Removal tip fb847a7c (`removal.log`): `cargo nextest run -p zendo-checks`: 517 passed, rc 0.
  `baseline-check --base aac5b3e1` rc 0 (4 baselines; core-baseline gone). Snapshots diff 0.
