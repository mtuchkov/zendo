# Boyscout part I (TEA): branch test/perf-acceptance (#369), 31f37065...f1da860c

Role: architect, fresh context, did not write the change.

## Result

No finding.

## Rules read

- AGENTS.md, "Architecture: the core and the runtime".
- ADR 0028.
- docs/zendo/internals/core-and-runtime.md.
- `.skills/zendo-boyscout/SKILL.md` at f1da860c, "Part I: TEA" (CORE-1..8, MODEL-2/3,
  COMP-1..7, TICKET-1, OVERLAY-1/5, KEYMAP-5, core-baseline).

## What was checked

Changed files of `src/` and `tests/`:

- `src/runtime/terminal.rs`: only `#[cfg(test)] mod perf`. No production code changes.
- `src/runtime/terminal_tests.rs`: `waits_so_with` becomes `pub(super)`. This is a test helper
  over the test-only `WAIT` static. It adds no door into a model.
- `src/runtime/terminal_perf_tests.rs`, `_user_tests.rs`, `_steps_tests.rs`, `_data_tests.rs`,
  `_reference_tests.rs`: these are runtime tests.
  - CORE-1 and the "new IO in src/runtime" rule: all file, thread, clock and channel use is in
    `src/runtime` test code. No file of `src/core` changes.
  - CORE-2, CORE-3 and CORE-5: the harness drives the real loop `run_on` with the real executor.
    Keys come in as `Input` on the key channel. Simulated agent events (`User::serve`) go into the
    results channel of the executor as `Msg::Agent`, the same path that `runtime/services.rs:57`
    and `runtime/driver.rs:194` use. The runtime decides nothing new.
  - CORE-6 and CORE-7: `app_at` uses the same start as the existing `terminal_measure_tests.rs:316`:
    sync config read, `syntax_load::init`, then `core::app::new::init`, then `update(Resize)`.
    The first commands go to `Start.first`. `Machine` comes from `runtime::machine()` (board, codex
    and answers are None) with a lock folder inside the test folder, so it has no user folder.
  - CORE-8: the core and its tests are untouched. The runtime tests may name the core.
  - MODEL-2 and MODEL-3: there is no new model. The statics (`RESULTS` Mutex, thread-local `DATA`
    RefCell) are test-harness state in `src/runtime`, not in a model. The core state changes only
    through `update`, in setup and in the loop.
  - COMP-1..7, TICKET-1, OVERLAY-1/5, KEYMAP-5: no new component, overlay, message type or key
    name in the core. The agent events carry the thread key of the app (`info::key`).
  - COMP-4: not applicable, because there is no component test.
- `tests/boyscout.rs`: tests of `.githooks/boyscout.sh` over temporary git repos. They do not
  touch the core or the runtime, so the TEA rules do not apply.
- `tests/core-baseline.toml`: unchanged. In both `/data0/tmp/s49/check10.log` (still running when
  read, past those tests) and `/data0/tmp/s49/impl-369d-check.log`, `tests/core_source.rs` and
  `tests/core_update.rs` pass.
- Touched code of earlier pull requests: the `waits_so_with` visibility and the `mod` line. I
  reviewed both line by line and found nothing.

## Notes outside part I (not findings of this part)

- The `start` step begins at `began` in `drive`, after `init` and, for the transcript, after
  about 25,000 `update` calls in `transcript_run`. So it measures the loop up to its first frame,
  not "the start of the app" as the module doc says. It has no gate, so it is information only.
  Part II may want the wording checked.
- `transcript_run` uses `offline = false` with the agent `/bin/false`. The runtime starts that
  program in the test. This follows the pattern of the existing measure test (which is offline),
  so part II may check it against `tests/external_programs.rs` and the "test data only" decision.
