# zendo-checks: the checks of the repository

The rules of the project are in `AGENTS.md`; the checks that it names (code size, doc limits,
traceability, handoffs, the book, the boyscout file, the hooks) live here, but
`tests/project_structure.rs` of the root. This file states only the bar of this crate.

## What it is for

- The test program `governance` (`tests/governance/main.rs`, one module per check) and a small
  library that finds the files of the repository from its root (`zendo_checks::root`, `at`).
- It depends on no crate of zendo, also as a dev-dependency but `zendo-test-support`
  (`MAY_USE` of `tests/governance/workspace.rs`), so a change of a document or a rule runs the
  checks without a build of the app: `cargo nextest run -p zendo-checks`.

## The bar of this place

- Add no check that reads the source to hold a rule of the core, and no graph of the types of
  the app (ADR 0050, ADR 0051): close a rule by visibility, a crate edge or a clippy ban, or record
  it as a known limit in ADR 0050. The checks that read the text of the tea demo
  (`tea_demo_source.rs`) and of the clippy files stay as they are.
- No number of a baseline of `tests/` rises (`.githooks/baseline-check.sh`), and no exception,
  `by_design` date or `Exception approved:` line comes without the user. WHEN a gap closes, its
  number goes down in the same commit.
- A check comes with a test that plants the break that it must find, as
  `a_dependency_up_from_the_checks_is_found` does; each test keeps its files in a folder of its own.

## What the compiler holds here

- The crate edge: `workspace.rs` fails a dependency of this crate on a crate of zendo. Review
  holds what a check does not read.

## Known limits (review holds them)

- While `main` has no `tests/lists-baseline.toml`, `baseline-check.sh` against it lets through a
  new named exception of that file and `documents_over_limit` up to 16; `exceptions.rs` and
  `doc_limits.rs` still assert the real counts.
- `baseline-check.sh` ignores a retired baseline in the checkout; the governance tests fail while
  such a file exists.
- `.githooks/pr-requirements.sh` passes an architecture note of meaningless text, or one of only
  `###` headings.
- The bans of `Child`, `Sender`, `Receiver`, the waits of `zendo-test-support`, `CallItem` and the
  reads of the syntax engine in `crates/zendo-core/clippy.toml` are not in the lists of
  `clippy_files.rs`: review holds them.

Each pull request to `main` carries the section `## Architecture`
([template](../../docs/guides/templates/architecture-note.md)). See also [ADR 0051](../../docs/architecture/decisions/0051-the-compiler-the-instructions-and-review-hold-the-architecture.md).
