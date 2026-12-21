# Wrap-up critic: fixes of N1 and N2 of round 5 (commit 3303defa)

Scope: only the fixes of N1 and N2 in `critic-counter5.md`. I looked for no new findings in the
rest of the change.

Evidence:

- The diff of 3303defa.
- The end of `/tmp/s4-check.log`: 4913 tests passed, the doc tests passed, format-check and
  baseline-check passed, EXIT 0. `the_numbers_of_the_graph_of_the_app_only_go_down` passed.
- One mutation in an archive copy of 3303defa (removed afterwards). In `Types::unseen` I changed
  the blanket arm from `(models.iter().copied().collect(), names)` to `(Vec::new(), names)`. Then
  I ran `a_disguised_type_is_no_fact`:
  - The default-method probe ran first in the loop and passed.
  - The blanket probe failed with `left: []`, `right: ["core::app::fn → core::b::B (reads)"]`.
  - So the blanket arm is the guard of the blanket case. With the fix in place, the default case
    passes on its own.
  - Round 5 measured zero pairs for both probes before the fix, so both probes fail on the old
    code.

## N1: default methods and blanket impls in the name-clash rule

**Fix: right.**

- `type_marks.rs` keeps two new things:
  - the default methods of each trait of the program (`defaults_of`);
  - each `impl` block of a trait, with its target type and its method names (`trait_impl`).
- `Types::unseen` gives these pairs:
  - for a trait impl for a model: each default method of the trait that the block does not
    override;
  - for a blanket impl (the self type, behind references, is a type parameter of the block):
    the methods of the block and the defaults of its trait, for every model.
- `queries` subtracts these names, as it already subtracts `others` and `open_fields`.
- The rule errs only on the safe side:
  - An unseen name always closes a query, also when the default or blanket method itself has
    the signature of a query.
  - A blanket impl closes its names for each model, whatever its bounds.
  - A trait impl in the parent's module closes the name too.
  - Each of these makes fewer queries and so counts more reads. It never hides a read.
- No number of the graph went up: the numbers test and baseline-check passed.
- A method that the trait impl block overrides stays out of `unseen`. `methods` sees it already
  (the earlier `clash` case), so nothing is counted twice and nothing is missed.
- Both probes of round 5 are in `a_disguised_type_is_no_fact`. They name the case that fails in
  the assert message. The test carries the requirement IDs of its existing comment.
- Size: type_marks.rs has 212 lines and queries.rs has 111. The code-size and clippy steps of the
  full check passed.
- Two limits remain. Neither is a defect of this fix:
  - A trait of std (for example the defaults of `Iterator`) does not resolve, so its defaults are
    not seen. Its methods are not code of the program, and the finding asked only for the traits
    of the program.
  - `impl<T> Bad for Box<T>` and similar are not blanket by this test. They do not put a method
    on `B` itself in the call syntax, so this does not matter.

**Finding: valid.** The docs said more than the code did. The two probes hid a real read of a part
of the child (`&Inner`), and pattern 4 and COMP-2 count such a read.

## N2: double negatives

**Fix: right.**

- The baseline comment now reads: "each other method of the model with the same name is a query
  too, also a default method of a trait and a method of a blanket impl".
- The skill now reads: "A name gives a query only if each method of the model with that name is a
  query, also a default method of a trait and a method of a blanket impl".
- Neither has a double negative. Both state N1 too.
- The docs say "only if". That is a necessary condition, so the stricter code agrees with them:
  the code never judges a default or blanket method and always closes its name. The module doc of
  `queries` says this directly ("the graph does not judge them").

**Finding: valid.** The old clauses ("no other method of its name on the model is no query", "nor
a name that another method of the model, no query, has too") were hard to read. AGENTS.md asks
for standard technical English.

## Regressions or high findings

None seen. The new known-limit sentence on view name clashes in the module doc of queries.rs
records a gap that round 5 judged older than this change. It changes no code.

## Verdict

**ACCEPT**
