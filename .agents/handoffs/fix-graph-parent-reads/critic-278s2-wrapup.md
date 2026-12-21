# Wrap-up critic: commit 0907a7c9 (answer to finding 1 of round 3)

Scope: commit `0907a7c9` on `refactor/large-module-move`, which reverts `e34f67a8` in
`src/core/large/registry.rs` and the graph files. I did not build or run tests. I read the log
of the full check of this tree.

## The revert is right

- `git diff e34f67a8^ 0907a7c9` changes one file only: `src/core/app/write_large_tests.rs`, where
  the comment of `a_large_document_opens_in_write_mode` no longer names FILES-19. That edit came
  from `e34f67a8` and should stay. `src/core/large/registry.rs`, `tests/graph-baseline.toml`,
  `tests/app-graph.md`, `tests/app-graph.dot` and `tests/app-graph-top.dot` are byte-identical
  to `a46c2d65`, the commit before `e34f67a8`. The revert of these files is exact.
- `registry.rs`: the import is `use crate::text::windows::{self, Shape};` again, and the field is
  `margin: windows::MARGIN` again, as before `e34f67a8`.
- The graph files agree on 1055:
  - `tests/graph-baseline.toml`: `graph_cross_edges = 1055`.
  - `tests/app-graph.md`: the summary is 1055. Its edge list has the pair again:
    `core::large::registry::LargeDocs → text::windows::fn` (uses). The `core → text` count is
    359, the fan-out of `core` and `large` is 5917 and 110, and the row of
    `core::large::registry` is 1/21 with `text::windows::fn`.
  - `tests/app-graph.dot`: the edge `"core::large::registry::LargeDocs" -> "text::windows::fn" [label="uses"]`
    is back.
  - `tests/app-graph-top.dot`: `core/large -> text` is 22 again.
- The commit changes nothing else: 5 files, 11 insertions and 9 deletions, all of them listed above.
- The check log `/tmp/s4-check-278j.log` (written 08:53, the same minute as the commit) ends with
  `EXIT-CORE 0`. In it, `governance app_graph::the_numbers_of_the_graph_of_the_app_only_go_down`
  passes and no test fails.

## Commit message

- `.githooks/commit-msg` on the message exits 0. The header `revert(large): name the margin of
  the windows where it lives` is a valid Conventional Commit header.
- The body says why: the graph does not type a field read on the value of an associated function
  call, so the drop to 1054 hid the read and did not change the design. It ends with
  `Refs: #278`.
- No AI attribution: no `Co-Authored-By` line, no tool name and no agent phrase. The author is
  the user.

## Notes (not findings)

- The commit does not raise the version in `Cargo.toml`. It stays at `0.165.118`, like the four
  commits before it on this branch, and is above `origin/main` (`0.163.8`). The branch bumps the
  version once for many commits, so this follows its practice. It is outside the scope of this
  review.
- Finding 2 of round 3 ("a new file opens in write mode" has no requirement) needs no code change.
  The coordinator records it in the PR body.

## Findings

| # | Location | Severity | Finding | Outcome |
| --- | --- | --- | --- | --- |

I found no regression and no high finding.

## Verdict

ACCEPT
