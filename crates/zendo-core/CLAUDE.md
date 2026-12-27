# zendo-core: the core that decides

The rules of the project are in `AGENTS.md` ("Architecture: the core and the runtime"), the
rules of the components in [src/core/CLAUDE.md](src/core/CLAUDE.md). Here: the bar of the crate.

## What it is for

- The model, `update`, the view and the jobs of the agent (`core`), and the measure of its
  responsiveness (`responsiveness`). Each module keeps the path that it has in the root crate.
- Among the crates of zendo it depends only on `zendo-base` (`MAY_USE` of
  `crates/zendo-checks/tests/governance/workspace.rs`), and on no crate of IO. The feature
  `testing` compiles the hooks `core::app::testing` for the tests of the crates above; only a
  dev-dependency turns it on (`the_hooks_of_the_tests_are_turned_on_only_by_the_tests`).

## The bar of this place

- The core does no IO (CORE-1): no file, process, network, clock, thread, channel or terminal
  call. An effect is a `Cmd` that the runtime performs; its result comes back as a `Msg`.
- Its tests wait for nothing (CORE-4), and the core and its tests do not name the runtime (CORE-8).
- The model is data only: no handle, lock, cell or atomic (MODEL-2), and no `Cmd` (COMMAND-6).
- Add no check that reads the source to hold a rule of the core (ADR 0050, ADR 0051): close a rule
  by visibility, a crate edge or a clippy ban, or record it as a known limit in ADR 0050.
- Add no hook to `testing`, no door into a model and no `cfg(test)` re-export for another crate.

## What the compiler holds here

- The crate edges: a path into the runtime or the platform fails the build.
- `#![forbid(unsafe_code, ...)]` in `src/lib.rs` with the bans of `clippy.toml`: files, processes,
  threads, sleeps, clocks, the environment, sockets, channels, the terminal, the waits of
  `zendo-test-support`, `CallItem::new`, `json_text` and the reads of the syntax engine. No
  `allow` turns a ban off.
- `the_model_holds_no_handle` (`src/core/app/mod_tests.rs`) pins each part of `App` but the docs
  and the agent to `Sync`.

## Known limits (review holds them)

- A `Mutex`, a `OnceLock` or an atomic in the model; a `Cell` in the docs or the agent, which keep
  rows in an `Rc` and have no pin; a new field of `App` until it joins the pin; a handle type that
  `clippy.toml` does not list.
- A field that holds a `Cmd`; a wait helper under a name that `clippy.toml` does not list; a key
  code other than `esc`; `format!("{item:?}")` of a `CallItem`; a removed line of `clippy.toml`.
- A renderer of base that reads the syntax engine of the process, which the platform installs,
  such as `markdown::inked` in the hover of code (`app/code_hover_lay.rs`) and the code blocks of
  a document (`Kept::code` in `docs/editing/editor/geometry.rs`). `clippy.toml` bans only the
  direct reads.

Each pull request to `main` carries the section `## Architecture`
([template](../../docs/guides/templates/architecture-note.md)). See also
[core and runtime](../../docs/zendo/internals/core-and-runtime.md) and
[ADR 0050](../../docs/architecture/decisions/0050-the-compiler-holds-the-rules-of-the-core.md).
