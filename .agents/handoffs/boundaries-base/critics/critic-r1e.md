# Critic of R1 part E, round 1 (`172b1108..cbf05423`, 6 commits)

Clone `/data0/tmp-s4/s6/crit-r1e` at `cbf05423`; logs `/data0/tmp-s4/s6/crit-r1e-logs/`; tools
`/data0/tmp-s4/s6/crit-r1e-tools/`. The target dir is deleted.

## Verdict

**Changes requested: 1 medium, 3 low.** The full check passes, and so does `baseline-check --base 172b1108`. No
baseline number rose and no snapshot changed. The moved tests keep what they checked, and `App.keys` is private with no
`&Keymap` reaching `ui`. The medium: the new guard skips `zendo-runtime` entirely, and nothing in the repository
records that gap (F1).

## Findings

| id | location | severity | rule | what | fix |
| -- | -- | -- | -- | -- | -- |
| F1 | `crates/zendo-checks/tests/governance/external_programs.rs` `below_the_runtime` (commit 61f447d2) | medium | ADR 0049 Tests ("A test that starts a program ... shall be in the root `tests/`", no condition). Plan 2.5 says "under `crates/`". Common rule 3: a check that misses a planted violation is at least medium. | The guard leaves out the whole runtime crate. This is an exception in disguise: it is not counted in `governance_exceptions`, and it is not in the ADR 0049 Limitations, `review-of-the-user.md` or the handoff follow-ups. It lives only in the commit message and `r1e-report.txt`. Planted `Command::new("git")` in `crates/zendo-runtime/src/runtime/engine_tests.rs`, a file that started no program before: the guard passes (M2). So a new runtime unit test that starts a program goes unseen, and the runtime is the one crate where such tests live. The guard also misses a start through the code under test, for example `zendo-platform` `clipboard_tests.rs`, which starts the test binary through `copy_outside` (items left 2). | Make the gap visible and bounded without a list or a number. (1) Add a Limitations line to ADR 0049 (draft text): the guard does not read the unit tests of `zendo-runtime` while the 38 named tests need crate-only items, and a start through the code under test is not seen. (2) Add a user item to `review-of-the-user.md` and the open follow-ups of the handoff: "the runtime is outside the guard until its N tests move", with the file list of items left 2. (3) Look again at whether a group can move through `perform(Cmd)` the way 2.4 did. If any can, move it. If none can, say so in the item. |
| F2 | `tests/code_nav/language_servers.rs` `a_new_language_comes_from_the_config` (commit 97495e10) | low | (d): tests wait for or assert what the user or the runtime sees, and keep what they checked | The old assertion was `rust == State::Off`. The new one is "no subscription names rust". `Lsp::running` leaves out `State::Failed` servers, so a rust server that started and failed now passes the "rust is off" check, which the old one refused. | Also assert that the tab row shows no wait: `app_lsp::shows(&a)` is `None`, or not `Shows::Waits` of `rust-analyzer`. A failed server shows `Waits`, so the two together restore "never started". |
| F3 | `tests/common/lsp.rs` `serves`/`rust`; the waits labelled "the server is ready" (`ready`, `history.rs`, `language_servers.rs`) | low | (d) | `CodeNav::serves` is true for Ready **or** Reading. The old wait was `== State::Ready`. With today's mocks (no progress in `ready()`) this makes no difference, but the label "the server is ready" now hides a weaker wait. `CodeNav::ready(path)` is also a fact the root reads (`app/lsp.rs:66`, `code_comments.rs:39`), and it is closer to the old wait. | Wait with `query::codenav(a).ready(path)` in the "is ready" waits, or rename the labels to "the server serves the file". |
| F4 | `crates/zendo-core/src/core/app/query.rs` `key_text`, `key_hint` (commit cbf05423) | low | Code reuse (no drift between two copies) | `key_hint` copies the body of `Keymap::hint`, and `key_text` rebuilds `Keymap::first` as `key().unwrap_or_default()`. Two copies can drift. | Delegate to `app.keys.hint(pane, action, text)` and `app.keys.first(pane, action)`. No new graph pair: `query → keys::Keymap` exists already. |

## Checks of the brief

- **(d) / D-RE1:** `CodeNav::serves` is a real fact: the root reads it in `app/code_nav.rs:50` and
  `app/code_comments.rs:38,89` before a click asks the server. The removal of `CodeNav::state`, `Lsp::state` and
  `static OFF` is clean. The `state` helper of the unit tests is in `lsp_tests.rs`, inside the cfg(test) test module,
  so it is no hook. The waits for Reading and Failed use `app::lsp::shows`, which the tab row shows. `checking` now
  pins 5 % in place of the title "cargo check", because `Shows` has no title (it is not shown). That is
  acceptable. The new condition "first indexing ends" is `shows().is_none() && indexing().is_some()`. It is
  equivalent: `First` holds only after a progress, so it cannot hold while the server starts. `forks.rs` reads the
  board journal, not codenav. Weaker spots: F2, F3.
- **(e) moves:** a script compared each moved test function with its old body (`crit-r1e-tools/cmp.py`). Result:
  every moved test has the same assertions and the same requirement IDs, and only its paths changed, except these.
  - `the_files_of_the_repository_have_no_backup_of_zendo` lost the misplaced comments, which are back above their own
    tests in `tests/tree_worktrees/disk_look.rs` (D-RE5, checked against `172b1108`).
  - The two perform tests go through `perform(Cmd)`. They check the same answers (empty for the stop; the
    `News::Read` of the work).
  - `a_rev_expression_or_an_invalid_name_is_no_branch` (D-RE2): `tree_git::base` is `merge-base HEAD main`. HEAD is
    `main` in that repo, so `rev-parse main` gives the same id, and the test is about `check`/`fetch`. Accepted.
  - No test was duplicated or lost. `#[cfg(unix)]` was dropped from the claude tests, as in the other root tests,
    which use `std::os::unix` freely.
- **No wider item:** the diff of non-test code adds `pub` only to the six `query::key*` facts and to `Shown.float` (a
  view record). It removes `App.keys`, `CodeNav::state`, `Lsp::state` and `pub use State`. There is no new `testing`
  hook and no `cfg(test)` re-export; `atomic::pause_by` and `testing::waits` existed from P1. No exception and no
  new `by_design`: the reason of the `parent_doors` `[numbers]` item changed, and its existing date stayed.
- **D-RE3:** accepted. `Worker::step()` hits the driver-step pattern of `core_source.rs:550`, and the check was not
  changed. A follow-up could teach the check to tell them apart.
- **D-RE4:** see F1.
- **3.3:** `App.keys` is private. `core::ui` and `core::screen::rekey::view` name no `Keymap`. The float takes
  `&[KeySeq]` and its target from `Shown.float`. The writers go through `rekey::Msg::Written` (`new::tests::rekeyed`
  and `exit_tests::keymap_msg`).
- **D-RE6** (observation, not a finding): it departs from the plan wording and from N6, because 4 new `query → keys`
  pairs appear. It is acceptable: CORE-3 makes `query` the door that the root tests read, those tests read the keymap
  in 14 places, and `graph_cross_edges` falls by 11. It stays recorded for the user.
- **Baselines** (`172b1108` → tip): `parent_doors` 24→23, `graph_cross_edges` 1179→1168, `graph_core_cross_edges`
  250→249, `graph_public_model_fields` 130→129. No number rose.
- **Graph:** regenerated in commits 1 and 6. Commits 2–5 touch no graph or baseline file. The graph test passes on
  the tip; the middle commits were not rebuilt by me.
- **Snapshots:** no `tests/snapshots/*` in the diff, so they are byte-equal.
- **Commits:** all 6 messages pass `.githooks/commit-msg`. The author and committer of each is the user. There is no
  attribution; the "claude" words in the messages name the product's CLI. No `Cargo.toml`, `docs/book` or
  `project-structure.toml` change.

## Mutations (each reverted with `git checkout HEAD -- <literal path>`)

| # | mutation | expected | result |
| -- | -- | -- | -- |
| M1 | `std::process::Command::new("git")` test planted in `zendo-core` `codenav/lsp_tests.rs` and `zendo-base` `keys/act_tests.rs` | guard fails | FAIL, naming both files (log `m1.log`) |
| M2 | same plant in `zendo-runtime` `runtime/engine_tests.rs` (no start before) | guard should fail (ADR 0049) | **not named**: the guard passes it (F1) |
| M3 | `pub keys: keys::Keymap` in `App` | door check fails | FAIL: "`parent_doors` ... is 23, the code has 24: src/core/app/mod.rs: field keys" (`m3.log`) |
| M4 | `Shown.float` always `None` (the float gets no keys) | a rekey test fails | FAIL in `core::screen::rekey::tests::a_click_makes_a_button_and_a_second_click_opens_the_float` and the root flow `ui_panes key_change::a_click_makes_a_button_and_a_second_click_opens_the_float` (`m4.log`) |

## Evidence

- Full check on `cbf05423` (`CARGO_INCREMENTAL=0`, log `crit-r1e-logs/full.log`): clippy `--all-targets -D warnings`
  OK. nextest: 5681 run, 5681 passed, 14 skipped. `cargo test --doc` OK. `fmt --check` (1.100.1) OK.
  `.githooks/baseline-check.sh --base 172b1108` OK. `ALL OK`.
- No test failed and then passed on a rerun, and no machine fault was seen.
