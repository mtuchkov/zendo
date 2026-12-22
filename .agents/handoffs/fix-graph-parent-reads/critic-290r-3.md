# Critic review, round 3: 9c712791 and 569342c4

## Verdict

**ACCEPT, with one small change (finding 8).** Findings 5 to 7 of round 2 are fixed, and
behavior is unchanged at each site. The facts fix brings the graph in line with step 4 of
`.skills/tea-component/SKILL.md`. It is not a loosening to drop numbers (§11). Both items that
leave are real queries that take or give a date. No read of a model passes through the new rule.

## Round 2 findings

| # | Outcome | Check |
|---|---|---|
| 5 | fixed | `Writer::float_opened` is `self.float.as_ref().map(\|f\| f.opened)`, and `Docs::float_opened` relays it. All four sites of `work_title.rs` (`wants_title`, `title_tick`, `title_on_close`, `titled`) get the same `Option<DateTime<Local>>` as `float().map(\|f\| f.opened)` gave before. `titled` compares `*opened == job.opened`, which matches the old `f.opened == job.opened`. |
| 6 | fixed | `editor_queries_tests.rs`: `!asks_external()`, `!float_open()` and `!float_failed()` are now checked while `writing()` is true. `float_failed()` is checked true after `OpenFloat { error: Some(..) }`. `float_opened()` is checked as `at.local`, and `read_last_row()` as `Some(2)`. Each yes/no relay now has a state where its answer differs from the others. |
| 7 | fixed | `reached`: `read_cursor().0` is `reader().cursor().0`, which is `reader.row`, so it equals the old `reader().row()`. `read_last_row()` has the same expression as before: `document().map(\|d\| (head_rows + kept().totals().0).saturating_sub(1))`, with `unwrap_or(usize::MAX)` in place of `map_or(usize::MAX, ..)`. The raw graph loses `fit::fn -> Reader (reads)`. |

## The facts fix (569342c4)

- **Is a date a plain fact like `Instant`?** Yes. `DateTime<Local|Utc|FixedOffset>` is a `Copy`
  value. It holds no borrow, no trait object and no function, and it cannot reach a model. The
  list already had `Instant`, `SystemTime` and chrono's `NaiveDate`. The skill names "a time, a
  date". Leaving out `DateTime` was a real gap and did not follow from any rule.
- **Program zone refused?** Yes. `zoned` resolves the zone path with `Index::resolve`. That call
  follows `use … as`, globs and single-path aliases (`lookup_any`), so a zone that the program
  declares, or one that a program alias names, resolves to a node and is refused. The test case
  `pub struct Local { pub b: B }` covers the declared struct.
- **`DateTime` over a non-chrono type?** Refused in code. The single argument must be a path
  whose last name is `Local`, `Utc` or `FixedOffset`, with no `qself` and no program node.
  `DateTime<String>`, a bare `DateTime`, `DateTime<Tz>` and `DateTime<A, B>` are all refused. No
  test pins this (finding 8). A struct named `DateTime` in the program resolves to a node and
  takes the `value()` path. An alias named `DateTime` is refused at line 84. Both are the same as
  for the other facts.
- **The two items that leave.** `Docs -> Writer (reads)` came only from the relay
  `float_opened`, as the round-before commit stated at the relay. `Agent -> AgentLink (reads)`
  comes from `Agent::title_asked(opened)`, which calls `link.asks_title(opened: DateTime<Local>) ->
  bool` (`src/core/link/reads.rs:104`). Both are `&self` queries that take or give a date and
  nothing else. The raw `.dot` keeps both `reads` edges, as it does for every delegation.
- **Can a real read pass?** No. `signature` requires a `&self` receiver, and
  `tea_paths::changes` refuses any `&mut` in an input. So `f(&self, at: &mut DateTime<Local>)`
  and `f(&mut self) -> DateTime<Local>` are no queries. A `&DateTime<Local>` behind a reference
  passes, as `&Instant` does. It is a std-like value, not a part of the model.

## Tests, limits, attribution

- The new cases in `a_query_takes_and_gives_facts` (`Option<chrono::DateTime<chrono::Local>>`,
  `DateTime<Utc>`, an argument `DateTime<FixedOffset>`) fail before 569342c4, because
  `DateTime` was in no list and so was no fact. The test names COMP-2 and COMP-7 and cites the
  skill. The new queries of 9c712791 have their tests in `writer_facts_tests.rs` and
  `editor_queries_tests.rs`, and these tests did not compile before the queries existed.
- Sizes: `facts.rs` 132 lines, `fit.rs` 364 lines in total (366 before; the code-line count is
  under 300 and unchanged in kind), and `work_title.rs` 270. `zoned` is 20 lines.
- No AI attribution in either commit message or in the changed files.

## New findings

| # | Location | Severity | Problem | Suggested fix | Outcome |
|---|---|---|---|---|---|
| 8 | `tests/governance/app_graph/tea_tests.rs` `a_method_that_gives_a_part_of_the_model_is_no_query` | Low | The refusals of `zoned` have only one test: a zone that the program declares. Nothing pins that a `DateTime` over a type that is not a zone (`DateTime<String>`, `DateTime<crate::core::c::Part>`), a bare `DateTime`, or a zone that a program alias names (`type Local = Held;`) is no fact. A later edit of `zoned` could drop the zone check and no test would fail. | Add these negative cases next to `DateTime<Local>` with `pub struct Local`. | open |
| 9 | `facts.rs` `zoned` | Info | The arguments of the zone segment are ignored (`Local<X>`). chrono's zones take no argument, so code like that does not compile. | None. | no change needed |
