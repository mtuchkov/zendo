# zendo-base: the layer below the core

The rules of the project are in `AGENTS.md` ("Architecture: the core and the runtime"). This file
states only the bar of this crate.

## What it is for

- The plain types that every layer may name: the shared types of the core (`core::shared`), the
  text (`text`) and the keys (`keys`). Each module keeps the path that it has in the root crate.
- It depends on no crate of zendo (`MAY_USE` of
  `crates/zendo-checks/tests/governance/workspace.rs`) and on no crate of IO, and its tree holds
  no crate of the terminal on any target: its styles and text come from `ratatui-core` and
  `ratatui-widgets`, and its keys are its own types.
- Dev-dependencies: `zendo-test-support` and `proptest`. The feature `testing` compiles the module
  `testing` (helpers that build the types of base); only a dev-dependency turns it on.

## The bar of this place

- Base does no IO, also in its tests: no file, process, thread, channel, network, clock,
  environment or terminal (CORE-1, ADR 0049). A test reaches the clock and the host only through
  `zendo-test-support`.
- `shared` holds no model and no decision (PILLAR-6): no type with an `update`, and no function
  that gives a command, a message or an out-message.
- Base names no type of the core, the runtime or a component (COMP-2 for `shared`).
- Add no check that reads the source to hold a rule of the core (ADR 0050, ADR 0051): hold a rule
  by a crate edge, visibility or a clippy ban, or record it as a known limit in ADR 0050.

## What the compiler holds here

- The crate edges: a path into a crate above base fails the build, and `workspace.rs` fails a
  new dependency on a crate of zendo or of IO, or a crate of the terminal in the tree of base.
- `#![forbid(...)]` in `src/lib.rs` with the bans of `clippy.toml`: no `allow` turns off a
  ban of IO, of a standard stream or of `dbg!`.

## Known limits (review holds them)

- A model or a decision of `shared` on its own types compiles, also through a rename, an alias or
  an associated type.
- A call that no list of `clippy.toml` names passes; a print inside a local `macro_rules!` passes;
  code under `cfg(not(unix))` gets no lint (`core/shared/lsp/position.rs`).
- A removed line of `clippy.toml` or of the forbid shows only in review.

Each pull request to `main` carries the section `## Architecture`
([template](../../docs/guides/templates/architecture-note.md)). See also
[ADR 0049](../../docs/architecture/decisions/0049-crates-by-layer-with-a-base-below-the-core.md).
