# zendo-runtime: the runtime that does

The rules of the project are in `AGENTS.md` ("Architecture: the core and the runtime"). This file
states only the bar of this crate.

## What it is for

- All IO for the core: the libraries of the agent, the language servers, the sessions and the
  board, the documents on the disk, and setup without doctor. `src/runtime` holds a thin handler
  for each pillar and the runtime root, which assembles the app over the platform (PILLAR-12).
- Among the crates of zendo it depends on `zendo-platform`, `zendo-core` and `zendo-base`
  (`MAY_USE` of `crates/zendo-checks/tests/governance/workspace.rs`), and re-exports the
  platform (`runtime::platform`) and `atomic`. Its feature `testing` serves the tests of the root.

## The bar of this place

- The runtime makes no decision of its own (CORE-3): it calls a service only for a command or a
  subscription of the core, and gives each result as a message of the component that asked, with
  its ticket or key (COMP-6, TICKET-1).
- New code that does IO lives in `src/runtime` or in `zendo-platform`, never in a module that
  holds a model, also where older code does so (`src/docs`).
- User data is written only with `atomic` (FAIL-2); a new program that zendo starts needs the
  approval of the user (`external_programs.rs`).
- Add no check that reads the source to hold a rule of the core (ADR 0050, ADR 0051).

## What the compiler holds here

- The crate edges: neither the core nor the platform can name this crate.
- `perform` (`src/runtime/perform.rs`) forbids an arm that takes the rest: each command has its
  own arm.
- No IO ban: the crate has no clippy file, and the `clippy.toml` of the root holds only the
  shared keys.

## Known limits (review holds them)

- A decision in a handler, or an answer with no ticket, compiles (CORE-3, TICKET-1).
- A guard gives a command a second arm of `perform`.
- The parsers of `src/lsp` and `src/docs/link_find.rs` are pure only by review (A6W-8).
- `no_unit_test_below_the_runtime_starts_a_program` does not read the unit tests of this crate,
  and some of them start a program (ADR 0049, Limitations of the tests).

Each pull request to `main` carries the section `## Architecture`
([template](../../docs/guides/templates/architecture-note.md)). See also
[core and runtime](../../docs/zendo/internals/core-and-runtime.md) and
[pillars](../../docs/zendo/internals/pillars.md).
