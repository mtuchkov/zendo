---
status: "draft"
date: "2026-12-23"
scope: "4715fdc5 (baseline-check: keep the place of the reason and free a dropped list), its rules in AGENTS.md, the description of PR #431 (local draft /tmp/pr-363-docs.md), and the findings of rounds 1 to 4, #363 step 2"
reviewer: "critic with a new context"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: round 5 of the move of the Documents pillar (#363 step 2)

This review covers `4715fdc5`, which fixes N-1 to N-4 of round 4 (`critic-363-docs-4.md`). Each
of the four fixes does what it claims:

- `rests()` joins the commas before it trims the comma after `{`.
- The reason stays in the fields as `@`, so its place counts, and its text is compared on its own.
- Two new tests kill mutants E and J2 of round 4.
- The CI sentence of AGENTS.md now makes the exception for `[numbers]`.

Each mutant that the brief named is killed. Each finding of rounds 1 to 4 is fixed or handled.
The local PR draft matches the whole PR, but GitHub still shows the stale body at `bb5b2cdf`.
Four low findings remain:

- the comma folding also works inside the text of strings (fails open, cosmetic);
- one mutant survives (`,}`);
- the `[numbers]` exception in AGENTS.md and the PR draft can be read wider than the script
  allows;
- outside the change, AGENTS.md says "after the day of the head", but the script lets that day
  through.

Verdict: **ACCEPT**.

## Scope

Reviewed:

- `.githooks/baseline-check.sh` at `4715fdc5`: `rests()` (`:203-238`) with `field()`/`cut()`
  and the comma folding, its two calls in `gather()` (`:312`) and `check_file()` (`:695`),
  `changed()` (`:608-640`), the header (`:32-61`).
- `AGENTS.md:146-171`, compared with the script line by line.
- `tests/governance/baseline_check.rs`: the new parts of
  `a_number_that_goes_down_with_another_reason_needs_no_line`,
  `a_number_with_a_literal_reason_rewords_it_with_no_line`,
  `a_held_item_that_drops_a_whole_list_needs_no_line`, and
  `a_held_item_whose_reason_moves_needs_its_approval`.
- The PR description: the GitHub body at its head `bb5b2cdf`, and the local draft
  `/tmp/pr-363-docs.md`, compared with `067d882e..4715fdc5` (13 commits).
- The tables of `critic-363-docs-1.md` to `critic-363-docs-4.md`.

Not reviewed: clippy, the full nextest suite and the doc tests of the head. Cargo stays out of
the worktree, and the implementer's full check is the gate. The `governance` binary was run on
an archive copy.

## Findings

| ID   | Severity | Location | Finding | Requirement | Outcome |
| ---- | -------- | -------- | ------- | ----------- | ------- |
| N5-1 | low | `.githooks/baseline-check.sh:232-234` (`rests`) | The three `gsub` calls also run on the text of strings, because `rest` keeps the text of each string. So `,,` → `,`, `{,` → `{` and `,}` → `}` are folded inside a string. On a move, the reason `"the sound,, here"` → `"the sound, here"` passes with no line (probe: exit 0; a real rewording exits 1). In place, another string field `note = "a,,b"` → `"a,b"` passes with no line. The message even shows the folded base, `note="a,b"`. This fails open, but only for those three character pairs. It comes from `d585f06b`/`3f305c94`, and this commit reordered those lines | #229 | |
| N5-2 | low | `tests/governance/baseline_check.rs:1547` | Mutant M9 survives: with `gsub(/,\}/, "}", rest)` removed, all 65 `baseline_check` tests pass. No test drops a whole list at the end of an item, in place or on a move (`{ reason, by_design, calls = [] }` → no `calls`). A probe passes (exit 0) with the script as it is. Without the fold, such a drop would need the line, which fails closed | #229 | |
| N5-3 | low | `AGENTS.md:155`; PR draft (the `73745ce1` bullet and the AGENTS.md gate) | "a changed end, field, or reason (but of `[numbers]`)" can be read as freeing the end and the fields of a `[numbers]` item too. The script frees only the text of the reason: probes show that a moved or dropped `[numbers]` reason needs the line, and so do a new field (test) and a new end (mutant B). The draft says "the reason of a `[numbers]` item is free" and "a `[numbers]` reason is free", with the same breadth. The header (`:38-39`) and `AGENTS.md:151` ("changes its reason") are close enough | - | |
| N5-4 | low | `AGENTS.md:157`, outside the change (since `f077c266`) | AGENTS.md says that the check fails on "a date ... after the day of the head". `stale_end` (`:548`) fails only when `day(date) > day(head) + 1`, with the head's day in UTC (`:765`). So the day after the head passes, as the header says ("to the day after the head", `:37-38`) | - | |

### N5-1: commas folded inside strings

Suggested fix: fold only the separators of dropped fields, and never the text of a string. One
way: in `cut()`, when `put` is empty, drop the kept `,`. When the kept character is `{`, also
drop the `[ \t]*,` that follows. The three `gsub` calls can then go. Another way: build a second
`rest` from `b`, the copy with the strings blanked, and fold a comma only at a place where `b`
has one. Add a move probe as a test: a reason that differs only in `,,` needs the line.

### N5-2: `,}` fold untested

Suggested fix: add a third case to `a_held_item_that_drops_a_whole_list_needs_no_line`, with an
item that has its list last (`{ reason = "...", by_design = "...", calls = [] }`), and drop
`, calls = []`.

### N5-3: breadth of the `[numbers]` exception

Suggested fix: in AGENTS.md, write "a changed end or field, or a changed reason of an item
outside `[numbers]`". In the PR draft, write "the text of the reason of a `[numbers]` item is
free (its place and its presence are fields)".

### N5-4: the day after the head

Suggested fix: in AGENTS.md, write "a date before the base or more than one day after the day of
the head (UTC)". Or say that the script follows the header. This edit falls under the Defects
rule ("outside the change": a commit of its own).

## Round 1 to 4 findings

Rounds 1 and 2 both used R-1 to R-5, so the round number goes before each ID.

| ID | Severity | Finding | Outcome | Evidence |
| -- | -------- | ------- | ------- | -------- |
| 1/R-1 | low | `124bf809` gives the wrong cause for `attention.md` (b87e748f) | handled | The draft says so in the bullet "A defect older than the move"; the commit is pushed |
| 1/R-2 | low | `short_paths` fixtures used the old paths | fixed | `da313658` |
| 1/R-3 | low | The ADR 0017 note named `src/runtime/find/` | fixed | `da313658`: "(since #363: `src/runtime/docs/find/`)" is in the diff |
| 1/R-4 | low | `group_files` read only `pub mod` | fixed | `da313658` (syn, the rule of `pillars::outside`); round 2 probes |
| 1/R-5 | low | `652540a6` alone fails baseline-check (`rename_writes`) | handled | `d585f06b`; the draft names the cause ("Without it the move of `perform_files` failed ...") |
| 2/R-1 | medium | `moved()` compared no data but programs, reason, end | fixed | `3f305c94`: the rest is compared and calls go through `beyond`. N5-1 is a small leftover in the rest |
| 2/R-2 | low | `changed()` compared no reason and no calls in place | fixed | `73745ce1`, `344c61b5`, `4715fdc5` |
| 2/R-3 | low | The Auto approve text did not match the script | fixed | `AGENTS.md:167-171`: 90 %, "as written", order and form, "or fewer", nothing left at the old path. Matches `moved()` |
| 2/R-4 | low | A test comment, and no case of a list change on a move | fixed | `a_moved_file_whose_item_changes_its_list_needs_its_approval` |
| 2/R-5 | low | PR description | handled | The draft has the round 1 fixes and the compared rest, and no "Three tests" |
| F-1 | medium | A reworded reason needed a new end | fixed | `344c61b5` (`admit_kept`); the replay of `4758d02c` and seven more exits 0 |
| F-2 | low | "grow" in AGENTS.md | fixed | `AGENTS.md:149-150` |
| F-3 | low | Auto approve did not name order and form | fixed | `AGENTS.md:169` |
| F-4 | low | No rest comparison in place | fixed | `344c61b5`; the `[numbers]` test gap is closed in `4715fdc5` (mutant E killed) |
| F-5 | low | A repeated field passes the script | no change needed | Decision of the main session; `exceptions.rs` (toml) rejects it |
| F-6 | low | Commit type of `3f305c94` | handled | The draft has the note ("left as it is, since history is not rewritten") |
| F-7 | low | PR description | handled | The draft covers `73745ce1`, `344c61b5`, `4715fdc5` and the gates. GitHub still has the `bb5b2cdf` body until the push |
| N-1 | low | `rests()` folded `{,` before `,,` | fixed | `4715fdc5`; mutants M1, M7 and M8 are killed by `a_held_item_that_drops_a_whole_list_needs_no_line` |
| N-2 | low | Mutants E and J2 survived | fixed | Killed: E by the new field case of `a_number_that_goes_down_...`, J2 by `a_number_with_a_literal_reason_rewords_it_with_no_line` |
| N-3 | low | The comment on the order of the reason was not exact | fixed | Made strict instead: `@` keeps the place of the reason. The comment of `changed()` says so. Mutants M2 and M2b are killed by `a_held_item_whose_reason_moves_needs_its_approval` |
| N-4 | low | The CI sentence did not make the `[numbers]` exception | fixed | `AGENTS.md:155`; the wording can read too wide (N5-3) |
| N-5 | low | PR description stale | handled | The draft is right for `4715fdc5`. It reaches GitHub on the push; see N5-3 for its wording |

## Checks run

On a `git archive 4715fdc5` copy in `/data0/tmp-s4/critic-363d5`, with `CARGO_INCREMENTAL=0` and
`TMPDIR` inside the copy:

- `governance` binary: `baseline_check` 65 passed; the whole binary 498 passed.
- Mutants of the script, each run against the `baseline_check` tests. The script was restored
  after each run and compared with `cmp`.

  | Mutant | Change | Result | Tests that failed |
  | ------ | ------ | ------ | ----------------- |
  | M1 | Undo the gsub order (`{,` before `,,+`) | killed | `a_held_item_that_drops_a_whole_list_needs_no_line` |
  | M2 | No placeholder: hide the reason with `""` | killed | `a_held_item_whose_reason_moves_needs_its_approval` |
  | M2b | Old drop set `programs\|calls\|reason` | killed | `a_held_item_whose_reason_moves_needs_its_approval` |
  | M3 | The `[numbers]` reason is not free | killed | `a_number_that_goes_down_with_another_reason_needs_no_line`, `a_number_with_a_literal_reason_rewords_it_with_no_line` |
  | M4 (E) | `[numbers]` is exempt from the fields comparison | killed | `a_number_that_goes_down_...` |
  | M5 (J2) | `field()` matches no literal string | killed | `a_number_with_a_literal_reason_...` |
  | M6 | No hide (the reason text stays in the fields) | killed | both `[numbers]` tests |
  | M7 | No `,,+` fold | killed | `a_held_item_that_drops_a_whole_list_needs_no_line` |
  | M8 | No `{,` fold | killed | `a_held_item_that_drops_a_whole_list_needs_no_line` |
  | M9 | No `,}` fold | **survived** | (N5-2) |
  | M10 | Hide before drop | survived, equivalent | the two cuts do not overlap |
  | M11 | A changed field needs a new end (`admit_kept` → `admit`) | killed | `a_held_item_with_a_new_field_needs_its_approval`, `a_number_that_goes_down_...` |

- Scratch-repository probes with the script of `4715fdc5`:
  - exit 1, as decided: a `[numbers]` reason that moves after the end, a dropped `[numbers]`
    reason, a list reason that moves, a list string field `"a,b"` → `"a;b"` in place, and a
    real rewording of a reason on a move;
  - exit 0, as decided: a `[numbers]` reason in `'...'` with new text, a list item with other
    blanks outside strings, an unchanged item, and a whole `calls = []` dropped at the end;
  - exit 0, not decided (N5-1): a reason that differs only in `,,` on a move, and `note = "a,,b"`
    → `"a,b"` in place.
- Replay in a scratch `--shared` clone, with the script of `4715fdc5`: `4758d02c`, `debed68d`,
  `c1b3b01e`, `1550b80b`, `a8903621`, `b8ed6d70`, `81647511`, `0f613634`, each against its
  parent: exit 0. The head `4715fdc5` against the PR base `067d882e`: exit 0, and
  `rename_writes.src/runtime/docs/perform_files.rs` follows its move.
- The PR against `067d882e`: 26 renames into `src/runtime/docs/` (13 handlers and their tests).
  No baseline number changes; the only change to `tests/lists-baseline.toml` is the
  `perform_files` key. The documentation diff holds path references and the three theme paths.
  The draft says all of this.
- `.githooks/commit-msg` on the message of `4715fdc5`: pass. The message has no attribution.
