---
status: "draft"
date: "2026-12-23"
scope: "refactor/pillars-agent..8a04a3da on refactor/pillars-docs (PR #431, #363 step 2, the Documents pillar): wrap-up of review rounds 1 to 5, with 893a80d8 (fold only the separators of a field that leaves) and 8a04a3da (the last day of an approval date)"
reviewer: "wrap-up critic with a new context"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: wrap-up of the move of the Documents pillar (#363 step 2)

This wrap-up checks three things. First, that each finding of rounds 1 to 5
(`critic-363-docs-1.md` … `-5.md`) is fixed or handled. Second, the two commits that fix round
5. Third, whether the PR description and AGENTS.md match the code. Each of the 26 findings of
rounds 1 to 5 is fixed or handled, and the fixes are in the head. `893a80d8` removes the three
comma folds: `cut()` drops each field with exactly one separator, and the text of a string stays
as written. Both mutants that the brief named are killed: the comma folding put back, and the
end-of-item case dropped. `8a04a3da` makes AGENTS.md say what `stale_end` does, and the cause
that it names (f077c266) is right. Four low findings remain. Two mutants that put back only one
of the folds survive. AGENTS.md does not say that the list fields are sets outside "fields". Two
edited comment lines are not rewrapped. The PR description does not name the last two commits,
and they are not pushed. Verdict: **ACCEPT**.

## Scope

Reviewed:

- `893a80d8`:
  - `rests()`/`cut()` in `.githooks/baseline-check.sh:202-250`;
  - the header (`:32-61`);
  - AGENTS.md `:146-161`;
  - the third case of `a_held_item_that_drops_a_whole_list_needs_no_line` and the new test
    `the_commas_inside_a_string_are_its_text`.
- `8a04a3da`: AGENTS.md `:155-161`, compared with `stale_end` (`:547-565`) and with the way that
  `head_date` and `base_date` are computed (`:773-774`). I checked the cause at f077c266: that
  commit added "after the day of the head" to AGENTS.md, and `stale_end` already had `+ 1` and
  the head date in UTC.
- AGENTS.md (the exception rules and Auto approve) compared with `changed()`, `moved()`,
  `admit()`, `admit_kept()` and `stale_end()`, line by line.
- The PR description on GitHub (head `c1d7d355`) and the local draft `/tmp/pr-363-docs.md`.
  The two are the same, but for one trailing newline.
- The tables of rounds 1 to 5, and whether each fix is in `8a04a3da`.

Not reviewed: the design of the move and of the baseline rules (out of the brief), clippy, the
full nextest suite and the doc tests. No cargo ran in the worktree.

## Findings

| ID  | Severity | Location | Finding | Requirement | Outcome |
| --- | -------- | -------- | ------- | ----------- | ------- |
| W-1 | low | `tests/governance/baseline_check.rs:1590-1632` (`the_commas_inside_a_string_are_its_text`) | The test covers only `,,` inside a string. Two mutants survive (66 of 66 tests pass): one puts back only `gsub(/\{,/, "{", rest)`, the other only `gsub(/,\}/, "}", rest)`. With the new `cut()`, a rest has a `{,` or a `,}` only inside the text of a string, so these mutants are not equivalent. Under either one, a reason `"a{,b"` → `"a{b"` (or `"a,}b"` → `"a}b"`) on a move would pass with no line. The real script refuses it (probe `strcomma`: exit 1) | #229 | |
| W-2 | low | `AGENTS.md:150` ("whose reason or other fields change"), `AGENTS.md:167-170` (Auto approve) | AGENTS.md does not say that the lists `programs` and `calls` are not among the "fields". The script compares them only as sets. So an added empty list, a whole list that leaves, the place of a list field, and the order and quote form of the names pass with no line, in place and on a move. Probes `addempty`, `reorder` and `listmove`: exit 0, with no line. A reader of "other fields change" or "the same order and form of the fields" expects the line for these. The header of the script (`:56-58`) and the comment of `changed()` say it; only AGENTS.md does not. Nothing new passes: no program and no call is added | - | |
| W-3 | low | `.githooks/baseline-check.sh:39` (123 columns), `:205` (110 columns) | The two comment lines that `893a80d8` edited were not rewrapped. Every other comment line of the script has at most 100 columns | - | |
| W-4 | low | PR #431 description; branch on GitHub | The GitHub head is `c1d7d355`, so `893a80d8`, `8a04a3da` and `89a10ea7` are not pushed. The body (= `/tmp/pr-363-docs.md`) does not name `8a04a3da`, a defect older than the move that changes the rule text of AGENTS.md. Neither the defect bullet nor the AGENTS.md gate lists it. Nor does the body name `893a80d8`: the move rule now keeps the text of each string as written. The rest of the body matches the code: the baseline bullets, the `[numbers]` wording of N5-3, and the notes on `124bf809` and `3f305c94` | - | |

### W-1: single folds untested

Suggested fix: add a case to `the_commas_inside_a_string_are_its_text` for each of `{,` and `,}`
inside a string. For example, a reason `"the sound {, here,} now"` reworded to
`"the sound { here} now"` on a move fails with "is a named exception that the base does not have".

### W-2: the lists are no "fields" in AGENTS.md

Suggested fix: add one clause after the exception rule, and refer to it in Auto approve:
"`programs` and `calls` are sets: their place, their order, the form of their names, and a name
or a whole list that leaves need no line".

### W-3: long comment lines

Suggested fix: rewrap `:35-42` and `:202-207` of the script to 100 columns. Only the text of the
comments changes.

### W-4: PR description

Suggested fix: push the branch. Then add `8a04a3da` to the bullet "A defect older than this PR"
(or to a bullet of its own, with its cause f077c266), and add it to the AGENTS.md gate ("a date
of approval may be the day after the head, in UTC"). Add `893a80d8` to the bullet on the move
rule: no comma of the text of a string is folded.

## Round 1 to 5 findings

Rounds 1 and 2 both use R-1 to R-5, so the number of the round comes before each of their IDs.

| ID | Severity | Finding | Outcome | Evidence (checked at `8a04a3da`) |
| -- | -------- | ------- | ------- | -------------------------------- |
| 1/R-1 | low | The wrong cause for `attention.md` in `124bf809` | handled | The PR body says so in the bullet "A defect older than the move" (b87e748f) |
| 1/R-2 | low | The `short_paths` fixtures had the old paths | fixed | `rewrite_tests.rs` names `crate::core::docs::{library,tree}` 5 times; `governance` passes |
| 1/R-3 | low | The ADR 0017 note named `src/runtime/find/` | fixed | The note has "(since #363: `src/runtime/docs/find/`)" |
| 1/R-4 | low | `group_files` read only `pub mod` | fixed | `library_tests.rs:1946-1952` parses `mod.rs` with `syn` and the visibility rule |
| 1/R-5 | low | `652540a6` alone failed baseline-check (`rename_writes`) | handled | `d585f06b`. The replay of the head against `067d882e` exits 0: "`perform_files.rs` follows the move", and the body names it |
| 2/R-1 | medium | `moved()` compared only programs, reason and end | fixed | `3f305c94`: `moved()` compares the whole rest and passes `calls` through `beyond`; `a_moved_item_with_a_new_call_needs_its_approval` and `a_moved_item_with_another_field_...` pass |
| 2/R-2 | low | `changed()` compared no reason and no calls in place | fixed | `73745ce1`, `344c61b5`, `4715fdc5`: `changed()` `:624-650` |
| 2/R-3 | low | The Auto approve text did not match the script | fixed | `AGENTS.md:167-171`. One more gap: the lists (W-2) |
| 2/R-4 | low | A test comment, and no case of a list change on a move | fixed | `a_moved_file_whose_item_changes_its_list_needs_its_approval` (`:1490`) |
| 2/R-5 | low | PR description | handled | The body has the round 1 fixes and the compared rest; see W-4 for the last two commits |
| 3/F-1 | medium | A reworded reason needed a new end | fixed | `admit_kept`. With the script of `8a04a3da`, the replay of `4758d02c`, `debed68d`, `c1b3b01e`, `1550b80b`, `a8903621`, `b8ed6d70`, `81647511` and `0f613634` against their parents exits 0 with no body |
| 3/F-2 | low | "grow" in AGENTS.md | fixed | `AGENTS.md:149-150`: "names a program or a call that the base did not name" |
| 3/F-3 | low | Auto approve did not name order and form | fixed | `AGENTS.md:169` |
| 3/F-4 | low | No comparison of the rest in place | fixed | The `fields` comparison in `changed()`; `a_held_item_with_a_new_field_needs_its_approval` |
| 3/F-5 | low | A repeated field passes the script | no change needed | Decision of the main session: `exceptions.rs` parses each baseline with `toml` |
| 3/F-6 | low | The commit type of `3f305c94` | handled | The PR body notes it |
| 3/F-7 | low | PR description | handled | Covered by the body; see W-4 |
| 4/N-1 | low | `rests()` folded `{,` before `,,` | fixed | Fixed again in `893a80d8`, without folds: `cut()` drops the comma after a first field. Mutants `nofirst` and `oldcut` are killed by the first two cases of `a_held_item_that_drops_a_whole_list_needs_no_line` |
| 4/N-2 | low | Mutants E and J2 survived | fixed | The tests are in the head (`:1529` and the new field case); round 5 killed both mutants |
| 4/N-3 | low | The order of the reason in place | fixed | `@` keeps the place of the reason; `a_held_item_whose_reason_moves_needs_its_approval` (`:1635`) |
| 4/N-4 | low | The CI sentence did not except `[numbers]` | fixed | Rewritten again in `893a80d8` (N5-3) |
| 4/N-5 | low | PR description | handled | See W-4 |
| 5/N5-1 | low | The comma folds also ran on the text of strings | fixed | `893a80d8`: the three `gsub` calls are gone. Mutants `fold` (all three back) and `fold1` (`,,+` back) are killed by `the_commas_inside_a_string_are_its_text`. A `rests()` probe of 15 items gives the expected rest for each. The single-fold mutants survive (W-1) |
| 5/N5-2 | low | The `,}` fold was untested | fixed | The third case of `a_held_item_that_drops_a_whole_list_needs_no_line` (a list at the end). It kills mutants `noend` (a comma head is treated as a first field) and `keepcomma` (a comma head stays) |
| 5/N5-3 | low | The `[numbers]` exception read too wide | fixed | `AGENTS.md:151-152` and `:156-157`, the header `:38-39`, and the PR body all say that only the text of the reason is free, and that its place, its removal, a new field or a new end need the line. This matches `changed()`: the reason text is skipped for `[numbers]`, and the `@` field, a new field and a new end are still checked |
| 5/N5-4 | low | AGENTS.md said "after the day of the head" | fixed | `8a04a3da`: "more than one day after the day of the head commit, in UTC", as `stale_end` (`day > day(head) + 1`, `head_date` in `TZ=UTC0`). The cause f077c266 is right. The commit stands on its own and has a `docs(rules)` header |

## Checks run

On a `git archive 8a04a3da` copy in `/data0/tmp-s4/critic-363dw` (made a git repository), with
`CARGO_INCREMENTAL=0` and `TMPDIR` inside the copy:

- `cargo test --test governance baseline_check`: 66 passed. The whole `governance` binary: 499
  passed.
- Mutants of `rests()`, each run against the `baseline_check` tests. The script was restored
  after each run and compared with `cmp`.

  | Mutant | Change | Result | Tests that failed |
  | ------ | ------ | ------ | ----------------- |
  | fold | Put back the three `gsub` folds | killed | `the_commas_inside_a_string_are_its_text` |
  | fold1 | Put back `gsub(/,,+/, ",")` only | killed | `the_commas_inside_a_string_are_its_text` |
  | foldbrace | Put back `gsub(/\{,/, "{")` only | **survived** | (W-1) |
  | foldend | Put back `gsub(/,\}/, "}")` only | **survived** | (W-1) |
  | noend | Drop the end-of-item case (a `,` head goes to the first-field branch) | killed | `a_held_item_that_drops_a_whole_list_needs_no_line` (the third case) |
  | keepcomma | A `,` head stays | killed | `a_held_item_that_drops_a_whole_list_needs_no_line` |
  | nofirst | A first field leaves the comma after it | killed | `a_held_item_that_drops_a_whole_list_needs_no_line` |
  | oldcut | The `cut()` of `4715fdc5` with no folds | killed | `a_held_item_that_drops_a_whole_list_needs_no_line` |
  | swap | Hide the reason before the drop | survived, equivalent | The two cuts never overlap, so the rests are the same |

- A probe of `rests()` alone on 15 items. Each gave the expected rest: a list first, in the
  middle, at the end, alone, two lists first, a list with a comma in a string, no blanks, a blank
  before a comma, a fake `calls = [x]` inside a reason, and `,,` in a reason. A double comma
  between fields (not valid TOML) stays and fails closed.
- Probes of the script in scratch repositories, in place:
  - exit 0: an added `calls = []`; reordered calls with another quote kind; a `calls` field moved
    from first to last (W-2);
  - exit 1: a reason `"r{, x"` → `"r{ x"`.
- A scratch `--shared` clone `/data0/tmp-s4/critic-363dw-clone`:
  - the head `8a04a3da` against the PR base `067d882e`, with the PR body: exit 0, and
    `perform_files` follows its move;
  - the replay of eight `[numbers]` burn-downs (3/F-1 row): exit 0 each.
- `.githooks/commit-msg` on the messages of `893a80d8` and `8a04a3da`: both pass, with no
  attribution.
- Not a finding: AGENTS.md (`:158-159`) puts "in UTC" after the whole parenthesis. The script
  takes the head day in UTC and the base date in the zone of its committer (`%cs`). The text
  claims UTC only for the head, so it does not contradict the script.
