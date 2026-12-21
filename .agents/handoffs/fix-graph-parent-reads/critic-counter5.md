# Critic report 5: c47ecdac..e2419e88 (fb1a531d, fa203f52, 3b164fb8, e706b819, e2419e88), the counter of parent reads

Verdict: **ACCEPT**. There is no high or medium finding. The fix of L1, L3 and L4 of report 4 is complete. The fix of L2 is right, but it does not cover
two narrow cases. Two low findings remain (N1, N2).

## What I checked and how

- I copied the tree with `git archive e2419e88` into /tmp/critic-counter5 and gave the copy a local git. I only read the worktree. At the end I ran
  `cargo clean` in the copy and removed it.
- `cargo test --test governance app_graph`: 61 passed.
- `cargo clippy --test governance -- -D warnings`: clean.
- `ZENDO_UPDATE_GRAPH=1`: the run changes no tracked file, so `tests/app-graph.md`, the `.dot` files and `tests/graph-baseline.toml` are
  **reproducible**.
- Numbers from c47ecdac to e2419e88:
  - The md diff has the two summary lines and 58 removed pair lines (29 pairs × 2 sections). It adds no pair.
  - `graph_core_cross_edges` goes from 606 to 577, and `graph_foreign_reads` from 337 to 308.
  - `tea_edges_past_the_parent` stays at 171, and no other key changes.
  - No file of `src/` and no line of `Cargo.toml` changes.
  - **True.**
- The 29 pairs: the sorted removed pairs are the same as /data0/tmp/s4-left-pairs.txt (`diff` is empty). I checked three queries in the source:
  - `Background::height(&self, &str) -> u16`
  - `Writer::written_docs(&self) -> Vec<PathBuf>`
  - `Writer::unsaved_of(&self, &Path) -> Option<(String, String)>`

  Each one takes facts and gives a fact.
- Commits:
  - `.githooks/commit-msg` passes on e2419e88, whose header has 67 characters.
  - The user is the author of all five commits, and no commit has AI attribution.
  - The version does not change. VERSION.md says that a commit that is not a release shall not change the version. This conflicts with AGENTS.md, as
    reports 2 to 4 said, and is not a defect of this change.
- Sizes:
  - queries.rs has 104 lines, facts.rs 104 and type_marks.rs 138.
  - `signature` has 17 lines and `queries` about 35.
  - The control flow is flat.
  - `tests/governance/code_size.rs` checks only `src/`. edges.rs had 636 lines before the change and has 637 now, from a reflowed comment. That
    file was too long before this change, and the change does not make it worse.

## Findings of report 4

For each code fix I reverted only that fix in the copy and ran the app_graph tests.

| # | Status | Evidence |
|---|---|---|
| L1 alias name of another module | fixed | The `alias` case of `a_disguised_type_is_no_fact` now uses `String`. Mutation `if false && …aliases…any(..)` in `Facts::path`: `a_disguised_type_is_no_fact` fails. |
| L2 two methods of one name | fixed, but incomplete (see N1) | `queries` subtracts `others`, the methods of the model that fail `keep`. The `clash` case (`Good::f -> bool`, `Bad::f -> &Inner`) is in `a_disguised_type_is_no_fact`. Mutation that drops `others` from `closed`: that test fails. My probe with `impl Bad for B` in the parent's module is counted, which is correct. My probe with a `Good` trait query beside an inherent `&mut self` method of another name is still free, which is correct. |
| L3 rule of a query in two files | fixed | `signature` and the block and model conditions are now together in queries.rs. facts.rs only answers "is this type a fact". `Facts::fact` became `pub` for that. The module docs of both files say so. |
| L4 test comment | fixed | The comment above `a_query_takes_and_gives_facts` now says "but an enum with no field (`an_enum_with_no_field_is_a_fact`)". |

## Earlier findings (reports 1 to 3): none reopened

Mutations in the copy, each one reverted after its run:

| Guard | Mutation | Test that fails |
|---|---|---|
| R3 L-A, generic impl block | `generic = false` | `a_method_that_takes_a_callback_is_no_query` |
| R3 L-B, `std` through `expand` | `std = true` | `a_disguised_type_is_no_fact` |
| R3 L-C, `Deref` model | the `derefs` check dropped | `a_disguised_type_is_no_fact` |
| R3 L-E, fieldless enum | the `fieldless` exemption dropped | `an_enum_with_no_field_is_a_fact`, `the_numbers_of_the_graph_of_the_app_only_go_down` |
| impl in the code of the child only | `own = true` | `a_parent_reads_its_direct_child_through_a_query` |
| no type of the child behind a reference | the `!behind` check dropped | `a_method_that_gives_a_part_of_the_model_is_no_query`, `a_disguised_type_is_no_fact`, `a_method_that_takes_a_callback_is_no_query` |
| no `&mut` | the `!changes(sig)` check dropped | `a_method_that_gives_a_part_of_the_model_is_no_query` |

The cases that must stay foreign are still in the tests and pass:

- the grandchild past its child (`past`)
- a sibling, the parent, and a component outside the subtree
- `sneak`, an impl in the parent's module
- the callbacks
- `&Inner`, `View<'_>`, `&Vec<Item>`, an iterator
- a copy of a part, the aliases, `Snap { Box<dyn Any> }`

## Fresh review

- The decision of 2026-12-18 holds. A parent reads its direct child freely only through a view or a query. Every other read still counts.
- Cohesion is good:
  - type_marks.rs holds what the program says of its types.
  - facts.rs holds what a fact is.
  - queries.rs holds `methods` and the whole rule of a query.
  - delegations.rs uses `methods` for the views, so the old copy of the walk is gone.
- The cost is small: `queries` walks the sources twice (`methods` with `keep`, then with `fails`), and `keep` builds a `Facts` for each method of a
  model.
- The docs of the key (tests/graph-baseline.toml), the skill (.skills/tea-component/SKILL.md), the module docs and the test comments agree with the
  code, apart from N1 and N2.
- No number goes up, no exception is added, and no file of `src/` changes (#229).

## Findings

| # | Location | Severity | Rule | Finding | Suggested fix |
|---|---|---|---|---|---|
| N1 | tests/governance/app_graph/queries.rs `queries` (`fails` and `others` through `methods`) | low | COMP-2; guide pattern 4; honest graph | The name-clash check sees only the methods of `impl` blocks whose self type `methods` resolves to the model. It misses two cases, and both probes in the copy give **zero pairs**, so the read is hidden. **(a) A default method of a trait:** `trait Bad { fn f(&self) -> &Inner { todo!() } }` with `impl Bad for B {}`, beside `impl Good for B { fn f(&self) -> bool }`. The root does `use …::Bad; b.f().x`. **(b) A blanket impl:** `impl<T: AsRef<B>> Bad for T { fn f(&self) -> &Inner { … } }` beside the same `Good`. Both need a deliberate clash between two trait methods: an inherent method wins the call syntax. The docs say more than the code: "No query has the name of another method of the model that is no query" (doc of `queries`, baseline comment, SKILL.md). No code of the app does this, and the numbers do not depend on it. | In `fails`, also close the names of the default methods of each trait that has an `impl … for` the model, and the names of the methods of each blanket impl (an impl whose self type is a type parameter). Add both probes to `a_disguised_type_is_no_fact`. Or state the two cases as a known limit next to #251 in the module doc of queries.rs and in the baseline comment. |
| N2 | tests/graph-baseline.toml comment of `graph_core_cross_edges` ("and no other method of its name on the model is no query"); .skills/tea-component/SKILL.md ("nor a name that another method of the model, no query, has too") | low | AGENTS.md Documentation (standard technical English) | The new clause is a double negative and is hard to read. The meaning is right. | For example: "and each other method of the model with the same name is a query too", and in the skill: "and a name that the model also gives a method that is no query gives no query". |

Checked, no change needed:

- A local alias of a real std type, and `use … as P` of a std type, are counted, as report 4 said. This is the safe side.
- A view whose name clashes with a non-view trait method has the same kind of gap as N1. It is older than c47ecdac (`views` existed before), and an
  inherent view wins the call syntax. It is outside this change.
- The long lines of tests/graph-baseline.toml after line 90 are older than this change. The changed comment lines fit in 100 columns.
