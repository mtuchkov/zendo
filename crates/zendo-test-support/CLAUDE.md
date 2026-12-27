# zendo-test-support: the support of the tests

The rules of the whole project are in `AGENTS.md` (section Tests). This file states only the bar
of this crate.

## What it is for

- The folders of the tests (`test_folder`) and the helpers of the tests that belong to no one
  module and name no module of zendo (`testing`): the clock and the seed of a test, the host
  threads, the reads of the sources, the terminal of a test of a view (`screen`), and the waits
  for another thread or process (`waits`, with `WITHIN` of 30 s).
- It depends on no crate of zendo (`MAY_USE` of
  `crates/zendo-checks/tests/governance/workspace.rs`), and each crate takes it only as a
  dev-dependency, so no user gets it.

## The bar of this place

- A helper names no module of zendo; a helper that builds a type of zendo lives in the feature
  `testing` of the crate of that type.
- A wait waits for a signal, or polls with a deadline far above the normal time and a failure
  that names what it waited for (AGENTS.md, Tests). No helper sleeps to let another side get
  somewhere.
- The tests of the core wait for nothing (CORE-4): `crates/zendo-core/clippy.toml` bans the waits
  by their paths. A new wait helper gets a ban line there too.
- Add no check that reads the source to hold a rule of the core (ADR 0050, ADR 0051).

## What the compiler holds here

- The crate edges: `workspace.rs` fails a dependency on a crate of zendo, or a normal dependency
  of another crate on this one.

## Known limits (review holds them)

- A wait helper under a name that `crates/zendo-core/clippy.toml` does not list passes in a test
  of the core.

Each pull request to `main` carries the section `## Architecture`
([template](../../docs/guides/templates/architecture-note.md)). See also
[ADR 0049](../../docs/architecture/decisions/0049-crates-by-layer-with-a-base-below-the-core.md).
