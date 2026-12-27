# Critic of part A (the cycle `core::docs` -> `core::app`), HEAD d708af531

Change: `git diff 229dfba52 d708af531` (b399a55af, d708af531). Clone `/data0/tmp-s4/s6/crit-a`, target
`/data0/tmp-s4/s6/crit-a-target` (deleted at the end), logs `/data0/tmp-s4/s6/crit-a-logs/`, plants and their
originals `/data0/tmp-s4/s6/crit-a-plants/`, scripts `/data0/tmp-s4/s6/crit-a-tools/`.

## Verdict

**accept.** The compiler holds every claim of visibility that the report makes. The compiler cannot hold "docs
names no type of `app`", but the graph key `graph_component_cycle_cut = 0` catches that plant. One low finding
about the report.

## Findings

| # | Location | Severity | Requirement | Finding | Suggested fix | Outcome |
|---|---|---|---|---|---|---|
| 1 | `/data0/tmp-s4/s6/a-report.txt` | low | brief impl-a step 3, step 5 | The report records no known limit `LA-*`. Brief step 3 asks for `LA-1` when no visibility form forbids `docs` to name a type of `app`. That is the case here: plant P1 (`docs` names `crate::core::app::Cmd`) compiles. The commit message of d708af531 says "the docs group names no type of the root" as a fact of HEAD. It does not say that the compiler holds it, so the claim is not wrong. The report just leaves out the limit and the guard that holds it (the graph key). | Add `LA-1` to the report: a sibling of `app` in one crate can name `pub` items of `app` (`Cmd`, also `Task` through its re-export). `graph_component_cycle_cut = 0` holds it (see G1). A crate of its own for the pillar (row 21/S8) would close it. | open |

## Claims and the compiler's answer (`cargo check --all-targets`)

Each plant was added at the end of `crates/zendo-core/src/core/docs/storage_feed.rs`, and the file was then put back
from its copy.

| Plant | Claim tested | Result |
|---|---|---|
| P1 `fn plant(_: crate::core::app::Cmd) {}` | docs names no `app::Cmd` | **compiles (exit 0)**: known limit LA-1, see below |
| P2 `fn plant(_: crate::core::app::Task) {}` | Task no longer under `app` | compiles (exit 0): the re-export `pub use crate::core::shared::Task` in `app/mod.rs` is the same type (known limit LA-2) |
| P3 `fn plant(_: crate::core::app::task::Task) {}` | Task left `app::task` | refused, **E0603** module `task` is private |
| P4 `crate::core::app::files_apply::docs_said(app, cmds, out)` from `core::docs` | `docs_said` is `pub(in crate::core::app)` | refused, **E0603** function `docs_said` is private |
| P5 `Out::Cmd(c)` with `c: app::Cmd` | `Out::Cmd(app::Cmd)` is gone | refused, **E0599** no variant `Cmd` for `docs::out::Out` |

The graph check with the same plants (`the_numbers_of_the_graph_of_the_app_only_go_down`):

| Plant | Result |
|---|---|
| G0 nothing | PASS |
| G1 = P1 | **FAIL**: "`graph_component_cycle_cut` is 0 ... and the code has 1", "`graph_core_cross_edges` is 236 ... the code has 237" |
| G2 = P2 | FAIL only because `tests/app-graph-top.dot` differs. No key rises: the graph resolves the re-export to `shared::Task`, which is not a type of `app` |

## Known limits (no finding, no fix round)

- **LA-1**: in one crate a sibling module can name any `pub`/`pub(crate)` item of `app`. `app::Cmd` must stay public,
  because the runtime and `ui` use it, so no visibility form refuses P1. The compiler cannot express the rule, but
  the graph key holds it (G1 fails). Closed by a crate of its own for the pillar (row 21/S8).
- **LA-2**: `app` re-exports `Task` (`app/mod.rs:121`) for outside code: the runtime (`route.rs`, `driver_tests.rs`,
  `executor_tests.rs`) and `tests/ui_panes/*`. So `docs` can still write the path `crate::core::app::Task` (P2
  compiles). It is the shared type, not a type of the root, so the plant breaks no COMP-2 rule. The graph counts no
  edge for it. The only cost is that the path goes through the root. Removing the re-export would mean changing
  the paths in the runtime. The S6 rule lets outside code name pillar-level types, so the re-export is legitimate.

## Brief checks

- Baselines: `git diff 229dfba52 d708af531 -- tests/*baseline*` lowers only `graph_core_cross_edges` 241 -> 236,
  `graph_component_cycle_cut` 5 -> 0 (its `[numbers]` item removed) and `governance_exceptions` 80 -> 79. No number
  rises. b399a55af alone: cycle 5 -> 2, cross edges 241 -> 238.
- Snapshots: `git diff 229dfba52 d708af531 -- tests/snapshots` is empty (byte-equal).
- Mutations (zendo-core, the three tests named in the change):
  - M0 nothing: 3 PASS.
  - M1 `docs_said`: `Out::Move(op) => cmds.push(..)` (root lane in place of the library part):
    `the_root_sends_a_waited_move_and_a_held_write_after_its_commands` FAIL.
  - M2 `storage_feed::to_root`: `Said::HeldWrite(_) => Vec::new()` (mapping removed):
    `a_held_write_goes_to_the_root_as_an_out_of_the_group` FAIL.
  Logs: `mut-m*.log`, patches `m-*.patch`.
- Full check of common.md on d708af531 (`full.sh`, `full-status.txt`): clippy 0, nextest 0 (5753 passed, 14
  skipped), doc 0, fmt 0, `.githooks/baseline-check.sh --base 229dfba52` 0 (all five baselines "no number ... above
  the base").
- Commit messages: `.githooks/commit-msg` exit 0 for b399a55af and d708af531. The author is the user, and there is no
  attribution, Co-Authored-By line or tool name in the messages or the diff. No change of `docs/book`,
  `project-structure.toml`, AGENTS.md or `Cargo.toml` (no version bump).
- No door, `testing` hook, `cfg(test)` re-export or exception line was added. The only new `cfg(test)` is the
  `storage_feed_tests.rs` module.

## Evidence

- Plant logs: `/data0/tmp-s4/s6/crit-a-logs/plant-p{1..5}-*.log`, `gplant-g{0,1,2}-*.log`.
- Baseline build: `check0.log` (exit 0). Full check: `full-{clippy,nextest,doc,fmt,baseline}.log`, `full-status.txt`.
- The clone is clean after all plants (`git status --short` empty, HEAD d708af531).
