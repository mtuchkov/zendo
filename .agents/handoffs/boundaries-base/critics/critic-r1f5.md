# Wrap-up critic of R1 part F, round 6: the round 5 fix

Change `11a689b4..abfff3b0` (1 commit) of branch `r1comb`, checked in the clone `/data0/tmp-s4/s6/crit-r1f5` at
`abfff3b0`. Inputs: R4-1 of `critic-r1f4.md`, section "Round 5" of `r1f-report.txt`.

## Verdict

**The fix of R4-1 is correct. Accepted; 4 new findings go to the handoff.**

- The compiler form holds every spelling that was named before. P1 to P5 and all of G1 to G8 fail to compile, all 13
  of them; round 5 planted only 9.
- The decision list is identical to `11a689b4`, line for line (126 items).
- A decision planted on a pillar in a function of the root is still counted.
- The full check is green.

Two of my own spellings get past the shrunk check or the graph (F1, F2). By rule change 3 of common.md each one is at
least medium. In this wrap-up round both go to the handoff.

## Findings

| Id | Location | Severity | Rule | What | Fix | Goes to |
| -- | -- | -- | -- | -- | -- | -- |
| F1 | `app_graph/nodes.rs` `self_path`; `core/app/shown_kept.rs` | medium | rule change 3 (a check misses a planted violation); ADR 0048 rule 2 (`graph_decisions_outside_owner`) | A decision of the root on the docs pillar, written as a method of `impl Kept<docs::Docs>`, is not counted. **D3a** reads `if self.0.writing() { return None; } Some(docs::Msg::…)`. It compiles, and the graph test passes with no number moved, so the decision is invisible. The graph gives the method to `Kept` (`self_path`), and it cannot type the field `0: T`. **D3b** (`self.writing()`) and **D3c** (`(**self).writing()`) are not counted as decisions either. They fail only by chance, on `graph_split_structs` 52 → 53 (the LCOM of `Kept`). Before this change there was no `Kept`, so the hiding place is new. | Type `self.0` of an `impl Kept<X>` block as `X` in the graph. Or check (syn) that the impl blocks of `Kept` hold only `deref`, `of` and the four `update` forwards. | handoff |
| F2 | `crates/zendo-checks/tests/governance/shown_updates.rs` `BUILDERS` | medium | rule change 3; D-R1-2 | The check exempts the whole file `new.rs`, but the commit claims "only `new::model` calls `shown::keep_pillar`". **S1**: a private `fn fresh_docs(d) -> shown::Kept<Docs> { shown::keep_pillar(d) }` in `new.rs`. `new_loaded.rs`, a child of `new`, then runs `let mut d = Docs::default(); d.update(logs, app.now); app.docs = super::fresh_docs(d);`. This compiles, passes clippy `-D warnings` and passes both tests of the check. With `pub(super)`, every file of `core/app` could call the helper. | Hold the claim and not the file: with syn, the only calls of `keep_pillar` are the four in `fn model` of `new.rs`, and `new.rs` has no other mention, `use` or alias. | handoff |
| F3 | `crates/zendo-core/src/lib.rs` `#![forbid(…)]` | low | D-R1-2 (the compiler form is the guard) | **S4** casts with `unsafe { &mut *ptr::from_mut(&mut app.docs).cast::<docs::Docs>() }` and then calls `update`. It compiles, passes clippy `-D warnings` and passes the check. `zendo-core` has no `forbid(unsafe_code)`, and there is no `unsafe` in `crates/zendo-core/src` today. | Add `unsafe_code` to the forbid list of `zendo-core`. | handoff |
| F4 | `core/app/shown.rs` line 87 | low | AGENTS.md (no door; a visibility change needs a reason) | The commit widens `shown::tests` from `mod tests` to `pub(in crate::core) mod tests`. Nothing uses it: with the line reverted, `cargo clippy -p zendo-core --tests -- -D warnings` exits 0, and no check reads it. The commit message does not mention it. Its items are private, so it opens nothing, but it is an unexplained widening. A related nit: the message says "no file … but `new.rs` and `shown.rs`", but `BUILDERS` also exempts `shown_kept.rs`. | Revert to `mod tests;`. | handoff |

## Evidence

- **Full check** on `abfff3b0` (`CARGO_INCREMENTAL=0`, target `crit-r1f5-target`). Log: `crit-r1f5-logs/full.log`.
  - clippy `--all-targets -D warnings`: OK.
  - nextest: 5762 passed, 14 skipped, 0 failed.
  - `cargo test --doc`: OK.
  - `fmt --check` (1.100.1): OK.
  - `.githooks/baseline-check.sh --base fd6a6e6b`: all five files pass. The script printed `EXIT 0`.
- **Plants in `new_loaded.rs`**, in place of `shown::docs(app, logs);`. Each one ran `cargo clippy -p zendo-core -- -D
  warnings`; when that was clean, it also ran `nextest -p zendo-checks shown_updates`. Files:
  `crit-r1f5-logs/plants/*.diff`, `*.log`, `summary1.txt` and `summary.txt`. The tree was restored from saved copies
  after each plant and was clean at the end.

  | Id | Result |
  | -- | -- |
  | P1, P2, P3, P4 | E0596 (cannot borrow data in dereference of `Kept<Docs>` as mutable) |
  | P5 | E0308 (mismatched types) |
  | G1 to G8 (all 8) | E0596 |
  | S1: a wrapper of `keep_pillar` in `new.rs` | clippy 0, check 2/2 pass: **not caught** (F2) |
  | S2: `shown::Kept(d)` | E0423 (private fields) |
  | S3: `shown::Kept::of(d)` | E0624 (`of` is private) |
  | S4: unsafe pointer cast | clippy 0, check 2/2 pass: **not caught** (F3) |

- **The `#[cfg(test)]` helpers.** `shown_kept_tests.rs` follows the pattern of `new.rs`:
  - It has the same `pub(in crate::core) mod tests`.
  - It has the same two functions `agent_in` and `docs_in`, with the same `pub(in crate::core)` visibility.
  - Its bodies are the old ones, `&mut app.agent` and `&mut app.docs`, now with `.0`.
  - `new::tests::agent_in` and `docs_in` stay as functions that call them. They are not a `pub use`, so there is no
    re-export.
  - The number of mutable ways to a pillar in tests is unchanged (2).
  - Because `kept` is `pub(in crate::core::app)`, the reach of the new functions is capped at `core::app`. That is
    narrower than before, not wider.
- **The graph.**
  - The section `graph_decisions_outside_owner` of `tests/app-graph.md` is byte-identical between `11a689b4` and
    `abfff3b0` (126 items).
  - The other report changes follow from the new `impl Kept<…>` forwards:
    - root → agent/docs/look/media +2 each;
    - `Kept` listed as a model of the root;
    - the fan-out of `App` 33 → 34.
  - The generic see-through matches only a `Kept<…>` with type arguments. The other `Kept` types (`markdown::Kept`,
    `own_text::Kept`) are not generic, so they are not affected.
- **Decision plants**: `crit-r1f5-logs/dplants/`, graph test `the_numbers_of_the_graph_of_the_app_only_go_down`.

  | Id | Plant | Graph test |
  | -- | -- | -- |
  | D1 | `if app.docs.writing() { return; }` in `new::loaded::state_loaded` | fails: 126 → 127, `state_loaded → core/docs (Docs.writing)` |
  | D2 | free fn with a parameter `&shown::Kept<docs::Docs>`, branching on `kept.writing()` and giving a `docs::Msg` | fails: 127, `typed_unless_writing → core/docs (Docs.writing)` |
  | D3a | the same decision as a method of `impl Kept<docs::Docs>`, through `self.0.writing()` | **passes**, nothing counted (F1) |
  | D3b, D3c | the same through `self.writing()` and `(**self).writing()` | fails only on `graph_split_structs` 53; no decision counted (F1) |

- **Commit.**
  - `.githooks/commit-msg` exits 0.
  - The author and the committer are the user.
  - There is no `Co-Authored-By` line and no AI attribution.
  - The snapshots and `Cargo.toml` are unchanged.
