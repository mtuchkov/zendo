# Critic review: #301 group `code` (`codenav`), round 2

Reviewer: a critic with a fresh context that did not write the fixes. Read-only review of commit
28b3f403 on `refactor/group-code`, against F2, F3 and F4 of `critic-code-1.md`. F1 belongs to the
PR body and is not checked here. No cargo run. No file changed but this one. Sources:
`git show 28b3f403`, `src/core/codenav.rs`, `src/core/codenav/msgs.rs`, `src/core/nav.rs`,
`src/core/app/code_hover_tests.rs`, `src/core/codenav_tests.rs`, the edge rules of
`tests/governance/app_graph*`, and `.github/workflows/rust.yml`.

## Verdict

**Accept.** F2, F3 and F4 are fixed. No assertion can fire on a real path. The graph numbers stay
the same. N1 (low) is a one-line hardening of the two new tests. It does not block.

## Checks

**F2: fixed (fallback).**

- `Nav::update` gives `Counts` only for `nav::Msg::Answer` and `Call` only for `nav::Msg::Call`
  (`src/core/nav.rs:116,121`). `follow` gives `Cancelled`.
- The group sends `Answer` and `Call` only through `self.nav.update` in `answered` and `call`. It
  never sends them through `nav_msg`.
- The messages that `nav_msg` gets are `Cancel`, `Ask`, `Hover(Asked)`, `Occ(Answer)`,
  `Comments(Asked)`, and the `Msg::Nav` of the root.
- In non-test code, every `Msg::Nav(..)` is built in `codenav/msgs.rs`, with `Cancel`, `Follow`,
  `Text`, `Landed`, `Occ`, `Comments` or `Hover`. None of them is `Answer` or `Call`.
- `Msg::Call { .. }` is built only by `Msg::call`, which puts `nav::Msg::Call(path, line, range)`
  in it (msgs.rs:149-151).

So neither `debug_assert!(false, ..)` can fire on a real path. In a release build both arms behave
as before: the first drops the out, the second returns `()`.

The comments are correct. `return debug_assert!(..)` follows the `return to.outs.push(..)` style of
the same function. Keeping `nav::Msg` in `Msg::Call` because of `tea_flat_messages` is a fair
reason for the fallback.

**F3: fixed.** `Msg::News` binds `asked` and asserts `is_none()`. This is the check that the old
`app::lsp::lsp_news` made (`git show fae37f2b -- src/core/app/lsp.rs`). `Out::Asked` comes only
from the request path of `lsp/sync.rs:90`.

**F4: fixed.**

- `code_hover_tests.rs` no longer names `nav` or `hover`, and builds no `Msg::Nav`. It uses the
  constructors of the group: `hover_step`, `hovered`, and the new `hover_asked`.
- `hover_asked` is `#[cfg(test)] pub(crate)`. It builds a message and goes through
  `update`/`code_msg`. It does not touch a model, so it is no door into the model.
- `Msg::Nav` is already public, so the constructor gives no new power.
- The graph skips a `#[cfg(test)]` method in an `impl` of the program (`app_graph/edges.rs:326`,
  test at `app_graph.rs:827`). There are precedents: `writes.rs:245`, `board_posts.rs:41`,
  `work.rs:279`.

**Graph numbers.** The commit changes only `codenav.rs`, `codenav/msgs.rs` and two test files. It
adds no new type reference in non-test code: `nav::Out::Counts` and `nav::Out::Call` were already
named in the same arm. The test-only constructor gives no edge. No baseline file changed, and
none needs to change.

**The `#[should_panic]` tests.**

- Each test builds the forbidden message after `ready()` and hits its assertion directly:
  - `Msg::Nav(nav::Msg::Answer)` gives `Counts` in `nav_msg`;
  - `Msg::Call { call: Follow }` gives `Cancelled`, which is not `Call`.
- The `expected` substrings match the assertion texts: "only the group sends" and "the calls of a
  name".
- `nav` and `Kind` are imported.
- The tests are COMP-4 shaped: the group, one message, and no other component.
- Repo precedent: `tests/sessions_term/core_messages.rs:1779` tests the `debug_assert!` of
  `runtime/driver_steps.rs:32` in the same way.

## Findings

| # | Location | Severity | Requirement | Problem | Suggested fix | Outcome |
|---|----------|----------|-------------|---------|---------------|---------|
| N1 | `src/core/codenav_tests.rs:432-449` | low | AGENTS.md "Tests" (a test passes or fails for its own reason) | The two `#[should_panic]` tests depend on `debug_assert!` but are not gated. Under `cargo test --release` they would fail with "test did not panic". Today every test run of the project is a debug build: CI `cargo nextest run`, the check of AGENTS.md, and `perf-compare.sh`, which filters `--release` to `runtime::terminal::perf`. So this is hardening, not a current failure. The precedent at `core_messages.rs:1779` is also ungated. | Put `#[cfg(debug_assertions)]` on both tests. | open (optional) |
