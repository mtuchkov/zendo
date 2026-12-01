---
status: "completed"
date: "2026-11-29"
scope: "branch tea-architecture, stage 1 (messages and time): 324c658, re-check at 28d2ed5"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: stage 1 of the move to the core and the runtime

The review covers the move of each event to a message and of the time to the messages (MSG-1 to
MSG-6, CORE-2). The critic found no defect in the production code, and rejected two tests that
did not guard MSG-3; both are fixed.

## Scope

Reviewed: the diff of stage 1, `tests/core_messages.rs`, `tests/core_source.rs`.

Not reviewed: the stage 2 work that 28d2ed5 also holds.

## Findings

| ID  | Severity | Location | Finding | Requirement | Outcome |
| --- | -------- | -------- | ------- | ----------- | ------- |
| R-1 | medium | `tests/core_messages.rs:27` | The test of MSG-3 passed when each message time was shifted by one hour or by 30 days. | MSG-3 | fixed |
| R-2 | medium | `tests/core_source.rs:22` | The clock marks missed `clock::now()`, `Instant::elapsed(&x)` and `Default::default()` for `At`. | MSG-3 | fixed |
| R-3 | low | `tests/core_source.rs` | `use crate::runtime as rt` passed the check of the runtime name. | CORE-1 | fixed |

## Fixes

- R-1: `the_time_of_the_core_is_the_time_of_its_messages` fails on a clock read in `App::flash` and
  in `App::tick`. Critic re-check: accepted.
- R-2: the marks `::elapsed(` and the test `the_core_does_not_name_the_runtime`. Critic re-check:
  accepted for two of the three ways; `Default` for `At` stays until `App::default()` is gone
  (stage 5).
- R-3: the mark `crate::runtime`. Checked by the test itself.
