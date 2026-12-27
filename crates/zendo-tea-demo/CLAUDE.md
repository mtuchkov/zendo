# zendo-tea-demo: the example of the architecture

The rules of the whole project are in `AGENTS.md`; the rules of the demo are in
[the tea demo](../../docs/zendo/tea-demo/tea-demo.md) and
[its rules and tests](../../docs/zendo/tea-demo/tea-demo-rules.md). This file states only the bar
of this crate.

## What it is for

- `zendo tea-demo`: a small app with a core (`src/core`) and a runtime (`src/runtime`) that is the
  permanent example of the architecture of the zendo book (`docs/book`).
- It depends on no crate of zendo, and no crate of zendo depends on it; only `main` of the root
  names it (TEA-1, `MAY_USE` of `crates/zendo-checks/tests/governance/workspace.rs`). It has its
  own folders of the tests (`src/runtime/test_folder.rs`), not `zendo-test-support`.

## The bar of this place

- The demo keeps each rule of the internals for each part that it has (TEA-2): its core does no IO
  and names no runtime; a decision lives with its data; a component names no parent and no
  sibling, and changes only in its `update`; messages go through the nearest common parent; the
  core names no key; an answer carries its ticket.
- A change of the demo is a change of the example that the book explains: the book changes only
  when the user starts it (AGENTS.md, Book).
- Add no new check that reads the source: close a new rule by visibility or a crate edge, or record
  it as a known limit.

## What holds it here

- The compiler: the crate edges (`workspace.rs`), private fields and private modules.
- The checks of `crates/zendo-checks/tests/governance/tea_demo_source.rs` read the source of the
  demo: `the_demo_uses_no_zendo_code`, `the_demo_core_does_no_io` (a closed list of outer paths,
  `CORE_MAY_USE`), `a_component_names_no_neighbor`, `a_component_changes_only_in_update`,
  `the_core_holds_no_key` and the others that `tea-demo-rules.md` names.
- The clippy file holds only the keys of the root: no IO ban.

## Known limits (review holds them)

- A rule with no row in `tea-demo-rules.md` has no check.
- The source checks read tokens and paths: a form that they do not read passes.

Each pull request to `main` carries the section `## Architecture`
([template](../../docs/guides/templates/architecture-note.md)).
