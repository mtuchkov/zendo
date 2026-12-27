# zendo-platform: the platform below the pillars

The rules of the whole project are in `AGENTS.md` (section "Architecture: the core and the
runtime"). This file states only the bar of this crate.

## What it is for

- The mechanisms of IO that belong to no pillar (`runtime::platform`): the event loop with its
  frames and its exit (`event_loop`), what comes into the queue of the loop (`inbound`), what
  leaves the core (`outbound`, the executor), and the shared mechanisms of the files (`files`).
  Also the writes of user data (`atomic`, FAIL-2).
- Among the crates of zendo it depends only on `zendo-base` (`MAY_USE` of
  `crates/zendo-checks/tests/governance/workspace.rs`); the runtime re-exports it by name.
- The feature `testing` compiles the hooks of the tests for the runtime and the root (std only);
  only a dev-dependency turns it on (`the_hooks_of_the_tests_are_turned_on_only_by_the_tests`).

## The bar of this place

- The platform names neither the core nor a pillar (PILLAR-18). The binding at the runtime root
  gives it the app through its traits, such as `Program` and `Route` (PILLAR-12).
- It makes no decision of the app (CORE-3): it does what a command asks and reports the result.
- Each write of user data goes through `atomic` (FAIL-2): complete or not at all.
- A new program that zendo starts needs the approval of the user (`external_programs.rs`).
- A new hook of `testing` is a public item: keep it behind the feature, std only.
- Add no check that reads the source to hold a rule (ADR 0050, ADR 0051).

## What the compiler holds here

- The crate edge: a path into `zendo-core` or `zendo-runtime` fails the build, and
  `workspace.rs` fails a new dependency on them.
- No IO ban: the clippy file holds only the keys of the root.

## Known limits (review holds them)

- `Executor::start_serving` is an ungated `#[doc(hidden)] pub fn`; no check keeps it on the
  path of the program.
- The guard of the unit tests that start a program reads the text of a test, so a test that
  starts one only through the code under test (`clipboard_tests.rs`) is not seen.

Each pull request to `main` carries the section `## Architecture`
([template](../../docs/guides/templates/architecture-note.md)). See also
[ADR 0049](../../docs/architecture/decisions/0049-crates-by-layer-with-a-base-below-the-core.md)
and [pillars](../../docs/zendo/internals/pillars.md) (PILLAR-18).
