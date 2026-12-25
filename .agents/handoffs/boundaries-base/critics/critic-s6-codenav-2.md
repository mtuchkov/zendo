# Critic review: e98f8bd6 (fix of F1, s6-codenav)

Fresh context; nothing fixed. Clone /data0/tmp-s4/critic-s6-codenav-2/src, CARGO_INCREMENTAL=0, own target (deleted).

## Verdict

ACCEPT. F1 can be set to `fixed`.

## Checks

| Check | Result |
|---|---|
| Asserts of `a_check_after_the_first_indexing_holds_no_request_back` | unchanged; only `a.pass(SETTLE)` became a pass to `query::codenav(&a).wake_at(now)` |
| Diff scope (8b117a88..e98f8bd6) | 2 files: codenav/mod.rs (re-export and its comment), tests/code_nav/code_search.rs (use line and the pass) |
| Interface | 13 names: Msg, Cmd, Out, Sub, Key, Looked, LspCmd, News, Run, State, Wanted, CodeNav, View. `SETTLE` has no user outside `codenav::lsp` (module private) |
| Changed test, clean tree | pass |
| Plant `now > end` in `First::at` | test fails at "the first indexing is over" (author's claim true) |
| Plant end 1 s late in `First::at` (`now >= end + 1s`) | test fails at the same assert |
| Plant `First::Over` holds (`holds`) | test fails at the same assert |
| cargo clippy --workspace --all-targets -D warnings | pass |
| cargo nextest run -p zendo-checks | 581 passed |
| .githooks/baseline-check.sh --base ab58af5a | pass, all 5 baselines |
| .githooks/commit-msg on the message | pass |

## Notes

- Not trivial: the `until` before the pass requires `indexing(a).is_some()`, so the test still sees the
  change from Some to None across the pass; `wake_at` is the minimum of all wakes, so a wrong earlier wake
  makes the test fail, not pass.
- Info, no change needed: the test no longer pins the length of the settle (plant `since + 2*SETTLE` in
  `ends_at` passes it, since wake follows ends_at). That value is the subject of the unit tests:
  the same plant fails 3 tests of `codenav::lsp::life::tests`.
