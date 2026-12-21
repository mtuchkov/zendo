# Second wrap-up critic review of #254 part 2: commit defbc572

Reviewed: `git show defbc572` on `fix/graph-pattern-reads`, against the wrap-up report
`critic-254p2-wrapup.md` (W1, W2) and the round-5 report `critic-254p2-5.md` (N1 to N6). I also
diffed `e035bf39^..defbc572` and `e035bf39..defbc572` for `origins.rs`. The log of the full check,
`/tmp/s4-check-254p2g.log`, was written 3 minutes after the commit. It shows 4932 tests run and
passed, among them `a_read_on_a_name_that_an_assignment_changed_counts` and
`the_view_or_the_query_of_a_child_and_its_plain_value_stay_free`. The doc tests and the format
check pass. The baseline check fails only on the three known keys. No probe ran: reading the code
and the log settled every question.

## Verdict: ACCEPT

## W1, W2 and the N6 undo

| Item | Result | Why |
|---|---|---|
| W1 (tuple swap) | right | The `(Tuple, Tuple)` arm of `assign` is gone. `(s, t) = (t, s)` falls to `mutate`, and `changed_by` walks `Expr::Tuple`, so `s` and `t` both lose their origin and `t.lit` counts. The swap is a test case with the read asserted. On e035bf39 the first wrap-up probe showed this read hidden, so the new assertion (`hidden.is_empty()`) fails there. |
| W2 (labeled block, early exit) | right | Every `Block` is a scope (`visit_block` → `scoped`), the inner block of `'a: { … }` too. Its `s = …` puts `s` in `changed`, because `s` is not fresh in the inner scope. `back` now forgets every name in `changed` with no filter, so `s` loses its origin in the outer scope and `s.lit` counts. The case is in the `assigned` list. On e035bf39 the `same` filter kept `view` (probe of the first wrap-up), so the test fails there. |
| N6 undone, nothing else | right | `Values::back` at defbc572 is byte for byte the one before e035bf39: it does not show in the `e035bf39^..defbc572` diff. The tuple pairing came in with e035bf39 and is now removed. The only other code change is the doc comment of `assign`. The two N6 cases moved from the free list to the counted list. The rewrite of the counted test keeps every earlier case: the nine `assigned` items still end with `s.lit`, `later` is unchanged, and the `field` check is unchanged. N1 to N5 are untouched: `changed_by`, `Changes`, `compound`, `mutate`, `before_runs`, the hooks in `reads.rs` and `scopes.rs`, and the `own` test cases (`[q] = …`, `mem::replace(&mut q, …)`, `(q, _) = …`, the `later` loop and closure). |
| Documented limit | true | Assigning a name in a nested scope or through a tuple calls `change` (via `back` or `mutate`). That removes the name's `given` and `own` entries whatever the new value is. A later read then has no origin and counts, so the error is a false read, never a hidden read: the safe side. The two examples in the module doc (`if c { s = self.b.view(); }`, `(s, _) = (self.b.view(), 1)`) are exactly the two test cases that now count. The doc comment of `back` matches the code. |
| Key items | no change | The commit touches only `origins.rs` and `returns_tests.rs`: no graph output (`tests/app-graph.md`, `tests/app-graph-top.dot`) and no baseline. The full check, which compares the graph with those files, passes on this tree. The commit message gives the same four numbers as before. |

## Regressions or high findings

None. Removing the `same` filter and the tuple arm can only make more names forget their origin.
That can add a counted read but cannot hide one. The safe-side note of the first wrap-up still
stands: `Changes` does not skip names that a body binds again.
