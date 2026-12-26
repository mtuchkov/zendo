# Critic of the round 4 fix of R1 part F (critic round 4 of part F)

Change `2c380219..11a689b4` (1 commit) of branch `r1comb`, checked in the clone `/data0/tmp-s4/s6/crit-r1f4` at
`11a689b4`. Inputs: `critic-r1f3.md` (R3-1), section "Round 4" of `r1f-report.txt`.

## Verdict

**Changes requested: 1 medium, 1 low.** The medium finding gets fix round 5, the last round.

The mechanics are clean:

- clippy `--all-targets -D warnings` exits 0.
- `nextest -p zendo-checks`: 611 run, 611 passed.
- `.githooks/baseline-check.sh --base fd6a6e6b` passes for all five files.
- The commit touches only `shown_updates.rs` (146 lines).
- The message passes `.githooks/commit-msg`. The author and the committer are the user, and there is no attribution.

The guard against the copy:

- G1 to G8 fail the guard: the fixture asserts each one, and the fixture test passes.
- There is no false positive on the real `core/app`: `each_update_of_a_pillar_in_the_root_keeps_the_copy` passes on
  the clean tree.
- Five new spellings update the docs pillar past `app::shown`. Each one compiles, passes clippy `-D warnings` and
  leaves both tests of the guard green (R4-1). This is the fourth text form that misses planted violations.

## Findings

| Id | Location | Severity | Rule | What | Fix |
| -- | -- | -- | -- | -- | -- |
| R4-1 | `crates/zendo-checks/tests/governance/shown_updates.rs` `FORMS`, `patterns` | medium | rule change 3 of common.md (a check that misses a planted violation is at least medium); D-R1-2; R3-1 | Five forms, each planted in place of `shown::docs(app, logs);` in `new_loaded.rs`, compile, pass clippy `-D warnings` and pass the guard. **P1** `(app.docs).update(logs, app.now)`: the text is `.docs).update(`, and `FORMS[0]` needs `.docs.update(`. **P2** `app.r#docs.update(logs, app.now)`: a raw identifier puts `#` before `docs`, and each form needs `.docs`. `r#docs` in a pattern is missed the same way. **P3** `macro_rules! up { ($p:expr, $m:expr, $t:expr) => { $p.update($m, $t) }; }` then `up!(app.docs, logs, app.now)`: no text names `.docs.update`. **P4** `let App { docs, now, look: look::Look { .. }, .. } = app;`: a nested brace group defeats `[^{}]*` in `patterns`, and only the inner `Look{..}` is read. **P5** `let mut d = docs::Docs::default(); let _ = d.update(logs, app.now); app.docs = d;`: an assignment to a pillar field is not a form at all. Docs and Agent derive `Default`. Each new fix of the text check closes the spellings that were named and leaves others open. | Use the compiler form. It costs much less than the module doc says (see R4-2). Make each pillar field of `App` a `shown::Kept<T>`. `Kept` has a private inner field, implements `Deref<Target = T>` and does not implement `DerefMut` or `Default`. The functions of `shown.rs` reach `.0` mutably. The reads in `core/app` stay as they are, through auto-deref. The test helpers `agent_in` and `docs_in` move from `new_tests.rs` into a `#[cfg(test)] pub(in crate::core) mod tests` of `shown.rs`. That is the pattern that `new.rs` already uses, so it adds no door. The one hole left is a call of the constructor of `Kept` outside `new.rs`. A one-line text check can hold that, or `shown.rs` can build the pillars of `App`. If the text check stays, it must catch P1 to P5 and add them to the fixture. |
| R4-2 | the module doc of `shown_updates.rs`, lines 10 to 17; "Round 4" of `r1f-report.txt` | low | AGENTS.md (documentation is correct) | The reason against the compiler form is partly untrue. The counts hold: 694 reads `app./self./a.` of a pillar in `core/app` (506 outside tests, 188 in tests), against "about 720". There are 70 calls of `agent_in`/`docs_in` and 57 `&mut Agent`/`&mut Docs` in `*_tests.rs`, about 127, against "about 120". But the conclusions do not follow from them. (a) "The borrow of the whole `App` conflicts with writes to the other fields": this holds only for an accessor on `App`. An accessor on the field, or a `Deref` wrapper, borrows only that field. The probe `ok.rs` writes `app.other` from a read of the pillar in one expression, and it compiles. (b) "The 720 reads change form": with a `Deref`-only wrapper they do not change. (c) "Tests need a door": they need only to move into a test child of `shown.rs`, as above. **goes to: handoff** (moot if R4-1 takes the compiler form). | Correct the doc to the real cost, or remove it with the compiler form. |

## Evidence

- **Checks** on `11a689b4` (`CARGO_INCREMENTAL=0`, target `crit-r1f4-target`). Log: `crit-r1f4-logs/clean.log`.
  - `cargo clippy --all-targets -- -D warnings`: exit 0.
  - `cargo nextest run -p zendo-checks --no-fail-fast`: 611 passed.
  - `baseline-check --base fd6a6e6b`: all five files pass.
- **Planted forms**:
  - Setup: each form replaced `shown::docs(app, logs);` in `new_loaded.rs`, and the unused `shown` import was dropped.
    Then `cargo clippy -p zendo-core -- -D warnings` and `nextest -p zendo-checks shown_updates` ran.
  - Restore: the file was copied back from a saved original after each run. The tree was clean at the end.
  - Files: `crit-r1f4-logs/plants/P*.diff`, `P*.log` and `summary.txt`.

  | Id | Form | clippy | guard |
  | -- | -- | -- | -- |
  | P1 | `(app.docs).update(…)` | exit 0 | 2/2 pass: **not caught** |
  | P2 | `app.r#docs.update(…)` | exit 0 | 2/2 pass: **not caught** |
  | P3 | `macro_rules!` with `$p.update(…)`, `up!(app.docs, …)` | exit 0 | 2/2 pass: **not caught** |
  | P4 | `let App { docs, now, look: look::Look { .. }, .. } = app;` | exit 0 | 2/2 pass: **not caught** |
  | P5 | update a `Docs::default()`, then `app.docs = d;` | exit 0 | 2/2 pass: **not caught** |

- **Probe of the compiler form**: `crit-r1f4-logs/probe/`, standalone `rustc --edition 2024`.
  - `ok.rs` compiles and runs. It has a `Kept<T>` with `Deref` only, unchanged reads, a write of another field next to
    a read of the pillar, and the update only in `shown`.
  - `bad1.rs` (`app.docs.update(1)`) is rejected with E0596.
  - `bad2.rs` (`&mut app.docs`, then a write) is rejected with E0594.
  - `bad3.rs` re-builds the pillar through the constructor and compiles. This is the one hole that is left, and it is
    named in the fix of R4-1.
- **G1 to G8**: each one is asserted in `an_update_past_the_copy_is_found_in_each_form`, which passes.
- **Commit**:
  - `.githooks/commit-msg` exits 0 (`crit-r1f4-logs/msg-11a689b4.txt`).
  - The author and the committer are the user.
  - There is no `Co-Authored-By` line and no AI attribution.
