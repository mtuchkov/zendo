---
status: "approved"
approved: "2026-12-12"
date: "2026-12-11"
version: "0.163.12"
parent: "tea-architecture.md"
spec: "../zendo/internals/internals.md"
level: "the scope, the temporary behavior, and the acceptance of one milestone"
note: "From issue #179 and the plan v12 of issue #177. The numbers are from main at 0.163.8 (31f37065). On 2026-12-12 the user approved the document with the plan of issue #177, and the default of each open item. The version is the one of the branch that adds the document; it changes to the version of main when the milestone completes. The fallback of the temporary behavior ended with the last pull request of issue #187, as its plan had it: step.rs and perform.rs are each one exhaustive match. With the plan of issue #188, which the user approved on 2026-12-16, the counters of phase 3 moved to its milestone, legacy-io-and-seam.md. With decision D2 of that plan, phase 6 also waits for #160, and phase 3 closes with its keys at the targets of its milestone, which changes the closing condition of #177."
---

# Milestone: the structural refactor

On `main` at 0.163.8, the 714 non-test source files of `src/` were never formatted,
`crates/zendo-core/src/core/app` holds 160 of them, `tests/` builds 133 test programs, and `step.rs` and `perform.rs`
find the handler of a message or a command through three chains with a fallback at each end. This
milestone changes the structure of the code and of the tests, not what the user sees. It comes after
[the core and the runtime](tea-architecture.md) and keeps its rules
([ADR 0028](../architecture/decisions/0028-a-core-that-decides-and-a-runtime-that-does.md)).

## Scope

In scope, the phases of the plan of issue #177:

| Phase | What changes | Decision |
| ----- | ------------ | -------- |
| 1 | The test programs of `tests/` become one program for each area; a check names the allowed top-level files of `tests/`. | This document |
| 2 | Each variant of `Msg` and `Cmd` gets one arm of an exhaustive `match`: first a source check of `step.rs` and `perform.rs`, then one component in each pull request. | This document; ADR 0028 |
| 4 | Formatting with `rustfmt`, and a cohesion test of the types of `src/`. | [ADR 0040](../architecture/decisions/0040-code-size-the-files-of-a-folder-and-formatting.md) |
| 5 | A CI job on macOS; a version for each release, not for each commit; release binaries and `install.sh`. | [ADR 0041](../architecture/decisions/0041-versions-on-release-tags-and-a-branch-up-to-date-with-main.md) |

Phase 0 is this document and the two decision records.

Out of scope, each in a milestone of its own:

- Phase 3: the IO of the modules that hold a model moves to `crates/zendo-runtime/src/runtime`, and the runtime calls
  the core only through `update` and the read-only queries. The keys of
  [its milestone](legacy-io-and-seam.md), in `tests/graph-baseline.toml` and
  `tests/core-baseline.toml`, count what is left. It starts when phase 2 is complete.
- Phase 6: a Cargo workspace with the crates of the core, the runtime, the demo and the mocks. It
  starts when the keys of phase 3 reach the targets of its milestone, issue #160 is closed
  (decision D2 of the plan of #188), and the user approves the folder `crates/` and its decision
  record.
- The pillars of ADR 0045: the folders and the moves, in [their milestone](pillars-move.md) (#363).

## Differences from issue #177

**The number of test programs.** Issue #177 asks for 1 to 3 programs. This milestone plans 13: one
for each area, and `write_mode_copies` (a global allocator) and `zz_scan` (a manual benchmark)
stay alone. Refactor 1.0 (#182) measured seconds on 64 cores; a full run is a clean build and its
tests (62 s):

| Programs | One test | `tests/common` | Pre-commit | Full, `debug = 0` | `target/`, GB | Full, `line-tables-only` | `target/`, GB |
| -------- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 133      | 2.7  | 8.6  | 0.7  | 117  | 7.6  | 127  | 16   |
| 3 + 2    | 10.7 | 10.8 | 2.3  | 114  | 1.2  | 118  | 2.1  |
| 13       | 4.1  | 4.7  | 0.7  | 113  | 1.7  | 119  | 3.0  |

Chosen: the 13 programs, faster than 3 for one test, plus `lsp_end_all` alone: under
`cargo test` it stops the language servers of its whole program. `project_structure` stays alone.
`target/` stays below 10 GB, so `debug = "line-tables-only"` comes back.

**CI.** With 13 programs the slowest of 4 parts took 352 s (2 parts: 549 s; 1: 596 s; `main`:
270 to 335 s), so CI keeps 4.

**The grouping of `Msg` and `Cmd`.** Issue #177 groups the variants by their kind: `Input`, `Disk`,
`Service`. This milestone groups them by the component that owns them, as `Msg::Code`,
`docs::Msg::Large`, `Cmd::Agent(agent::Cmd::Term(..))` and `Cmd::Docs(docs::Cmd::Find(..))`
already do. The message of a parent wraps the
message of its child (COMP-5), so a group by kind would have to be split again for issue #160. The
grouping by owner applies ADR 0028.

## Temporary behavior

Ended. From Refactor 2.0 to the last pull request of issue #187, the core had a fallback for a
message without a handler: a warning in the status bar and a command that wrote a line to the log,
with no panic (issue #179). Its two temporary requirements had no ID. The fallback ended when
`crates/zendo-core/src/core/app/step.rs` became one exhaustive `match`: the compiler now refuses a message without a
handler. [The failure default](../zendo/failures.md) gets no new requirement and stays at FAIL-8.

These lists exist only during the milestone:

| List | What it holds | Removed when |
| ---- | ------------- | ------------ |
| `tests/unformatted-files.txt` | The sorted paths of `src/`, `tests/` and `build.rs` that were not formatted yet. | Removed by issue #210: CI runs `cargo +1.100.1 fmt --all -- --check`, and `cargo +1.100.1 fmt` formats the code. |
| `tests/graph-baseline.toml`, `tests/app-graph.md` | Cohesion keys; each only goes down. | Not in this milestone: a key at 0 leaves the file and turns strict. |
| The allowed top-level files of `tests/` | The test programs of phase 1, in the check of Refactor 1.1. | No pull request that opened before Refactor 1.1 is still open. |

## Acceptance

The milestone is accepted when:

- each phase of the scope is complete, with the acceptance of its issue;
- the source check of Refactor 2.0 finds each variant of `Msg` in one arm of `step.rs` and each
  variant of `Cmd` in one arm of `perform.rs`, with no guard;
- ended with the fallback: a unit test of the fallback shows the warning, the command of the log
  and no panic;
- the test functions before and after phase 1 are the same set of pairs of the old file and the
  name;
- `tests/unformatted-files.txt` is gone;
- the cohesion report is current;
- `graph_core_to_io` is 0 at the end of phase 3;
- the full check passes on Linux and on macOS.

## Closure of issue #177

Issue #177 closes when phases 0 to 6 are complete, phase 3 with its keys at the targets of its
milestone, and each side item has an issue: the layout in `step.rs` (#160), the features of
`tokio`, the locks of `crates/zendo-runtime/src/agent/acp.rs`, a Cargo feature for the music (`cpal`), and the milestone
of phase 3.

## Open items

None. On 2026-12-12 the user chose the default of each item:

- The grouping of `Msg` and `Cmd` by owner needs no decision record of its own: this document names
  the difference and points to ADR 0028.
- The two temporary requirements get no ID: the test of the fallback names this document. Both
  ended with the fallback.
- The list of the top-level files of `tests/` stays until the condition of the table holds.
- `tests/` builds 13 test programs, with `lsp_end_all` alone.

## Completion record

Not completed.
