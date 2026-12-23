---
status: "draft"
date: "2026-12-23"
scope: "344c61b5 (baseline-check: keep the end of a held item whose reason changes), its rules in AGENTS.md, and the description of PR #431, #363 step 2"
reviewer: "critic with a new context"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: round 4 of the move of the Documents pillar (#363 step 2)

This review covers `344c61b5`, which fixes F-1 to F-4 of round 3 (`critic-363-docs-3.md`), as
the main session decided:

- a held `[numbers]` item rewords its reason freely;
- a held item of a list of files changes its reason with an unchanged end on the line alone;
- a new program or call, a swap too, needs the line and a new end;
- another field, value, order or form needs the line alone.

The script follows these decisions where they are strict. Each mutant that the brief named is
killed. The burn-down case `4758d02c` passes again, with no line, and so do the eight other
historical rewordings of `[numbers]`. AGENTS.md and the header of the script state the rules
that the script applies. Five low findings remain:

- `rests()` normalizes badly, so dropping a whole list field in place needs the line (fails
  closed);
- two mutants survive;
- the comment on in-place reason order is not exact;
- one AGENTS.md sentence does not except `[numbers]`;
- the PR body is stale for `344c61b5`, which is not pushed yet.

Verdict: **ACCEPT**.

## Scope

Reviewed:

- `.githooks/baseline-check.sh` at `344c61b5`:
  - `changed()` (`:598-633`), with the order of its checks: end, lists, reason, fields;
  - `admit_kept()` (`:565-573`);
  - `rests()` with its drop set (`:202-231`);
  - `gather()` / `check_file()`, which make `base-fields` and `fields`;
  - the header (`:32-45`).
- `AGENTS.md`: the exception rules (`:146-159`) and Auto approve (`:163-171`), compared with
  the script line by line.
- `tests/governance/baseline_check.rs`:
  - `a_number_that_goes_down_with_another_reason_needs_no_line`;
  - `a_held_item_with_a_new_field_needs_its_approval`;
  - the changed end of `a_changed_end_of_an_exception_of_the_base_needs_its_approval`.
- PR #431: its body and its commits. The GitHub head is `bb5b2cdf`, a draft.

Not reviewed: clippy, the full nextest suite and the doc tests. Cargo stays out of the worktree,
and the implementer's full check is the gate.

## Findings

| ID  | Severity | Location | Finding | Requirement | Outcome |
| --- | -------- | -------- | ------- | ----------- | ------- |
| N-1 | low | `.githooks/baseline-check.sh:225-226` (`rests`) | `rests()` runs `gsub(/\{,/, "{")` before `gsub(/,,+/, ",")`. When two dropped fields stand together at the start of an item, as `{ calls = [...], reason = ..., by_design = ... }` (the form of every `calls` item of the lists) or `{ programs = [], reason = ..., ... }` (10 items of `[external_programs]`), the fields come out as `{,by_design=...}`. If the item then drops its whole `calls` or `programs` field in place, the result is `{by_design=...}`, so the check asks for the line. That breaks "a program or a call that leaves needs no line" (header `:56-58`, `changed()` comment). The check fails closed: the line passes it, and nothing passes wrongly. The message ("has the fields {by_design=...}, and the base has {,by_design=...}") does not say why | #229 | |
| N-2 | low | `tests/governance/baseline_check.rs` | Two mutants survive. In E, `changed()` also exempts `[numbers]` from the fields comparison. In J2, `rests()` drops no literal string (`'...'`), so a reworded `reason = '...'` of a `[numbers]` item needs the line. No test covers a `[numbers]` item that gains a field, or a literal reason of `[numbers]`. No real baseline has a literal reason today | #229 | |
| N-3 | low | `.githooks/baseline-check.sh:603-605` (`changed()` comment) | The comment says that another order of the fields needs the line. In place, `reason` is left out of the fields, so moving the reason before or after the end (`{ by_design = ..., reason = "x" }`) passes with no line, while any other order change needs it. Nothing of meaning changes, but the comment is not exact | - | |
| N-4 | low | `AGENTS.md:155` | The CI sentence says the check fails on "a changed end, reason or field ... without its line", and does not except the reason of a `[numbers]` item. The sentence before it (`:152`) does except it, so the rule is stated, but this sentence is not exact | - | |
| N-5 | low | PR #431 description | The body matches its GitHub head `bb5b2cdf`, but not `344c61b5` and `5b60725f`. The `73745ce1` bullet says "a reworded reason therefore needs a new end too", and the AGENTS.md gate says "A reworded reason of an exception now costs a new end". Both are wrong after `344c61b5`. The body does not name the free reason of `[numbers]` or the in-place fields rule (line alone). It has no note for F-6 (the `test(governance)` type of `3f305c94`) | - | |

### N-1: `{,` from two dropped fields at the start

Probes in a scratch repository with the script of `344c61b5`:

- `own_writes."src/a.rs" = { calls = ["a::f"], reason = "x", by_design = "2026-11-20" }` drops
  `calls = ["a::f"], `. Result: exit 1, "has the fields {by_design=...}, and the base has
  {,by_design=...}".
- `external_programs."src/b.rs" = { programs = [], reason = "y", by_design = ... }` drops
  `programs = [], `. Result: exit 1, the same message.
- The same drop with the list at the end of the item, or with `calls = []` kept, passes.

Before `344c61b5`, `rests()` dropped only the two lists, and no real item starts with both, so
this is new with the reason in the drop set. On a move (`programs|calls`), the real forms do not
trigger it.

Suggested fix: run `gsub(/,,+/, ",", rest)` before `gsub(/\{,/, "{", rest)`. Add a test: a held
item of the real form drops its whole `programs = []` (or its last call with the field) and
passes with no line.

### N-2: surviving mutants

Suggested fix: extend `a_number_that_goes_down_with_another_reason_needs_no_line` with two cases.
In the first, the `[numbers]` item gains `scope = "x"`: it fails with "has the fields", and passes
with the line. In the second, a reason written `'b'` is reworded to `'b, one left'` and passes
with no line.

### N-3: order of the reason in place

Suggested fix: write "another order of the other fields" in the comment, or say that the place
of the reason is free in place. No change of the code is needed.

### N-4: CI sentence

Suggested fix: "a changed end, field, or reason (but of `[numbers]`)".

### N-5: PR description

Suggested fix: on the push of `344c61b5`, make these changes:

- Rewrite the `73745ce1` bullet:
  - the end, or a new program or call (a swap too), needs the line and a new end;
  - the reason or another field (also another value, order or form) needs the line alone, with
    the end of the base;
  - a `[numbers]` reason is free, and the burn-down of `4758d02c` passes again.
- Change the AGENTS.md gate to the same text, with no "costs a new end".
- Add the F-6 note on the commit type of `3f305c94`.

## Round 3 findings (critic-363-docs-3)

| ID  | Severity | Finding | Outcome | Evidence |
| --- | -------- | ------- | ------- | -------- |
| F-1 | medium | An approved reworded reason needed a new end; the burn-down of `[numbers]` could pass only with false data | fixed | The `changed()` reason check uses `admit_kept`, and `[numbers]` is exempt. The replay passes; mutants D, H, I and J are killed (Checks run) |
| F-2 | low | "grow" in AGENTS.md | fixed | `AGENTS.md:149-150`: "names a program or a call that the base did not name (each with a new end)". A swap probe (`"a::f"` → `"a::g"` with the line and the old end) fails on "its end ... is not new", as decided |
| F-3 | low | Auto approve did not name order and form | fixed | `AGENTS.md:166-167`: "the same order and form of the fields". Blanks outside strings do not count, which the header states, and which carries no data |
| F-4 | low | No rest comparison in place | fixed | The `fields` comparison works through `admit_kept`. Mutant C is killed. Probes: a new field, another end form (`'...'`) and another order of the other fields each need the line. One test gap remains for `[numbers]` (N-2) |
| F-5 | low | A repeated field passes the script | no change needed | Decision of the main session. `exceptions.rs` parses each baseline with `toml` in `cargo test` |
| F-6 | low | Commit type of `3f305c94` | handled | Decision: noted in the PR. The body does not hold the note yet (N-5) |
| F-7 | low | PR description | handled | At `bb5b2cdf` the body covers the round 1 and 2 state: the move rule as now compared, the `73745ce1` bullet and gate, and the round 1 fixes. It is stale again for `344c61b5` (N-5) |

## Checks run

On a `git archive 344c61b5` copy in `/data0/tmp-s4/critic-363d4`, with `CARGO_INCREMENTAL=0` and
`TMPDIR` inside the copy:

- `cargo test --test governance baseline_check`: 62 passed. The whole `governance` binary: 495
  passed.
- Mutants of the script, each run against the `baseline_check` tests. The script was restored
  and compared after each run.

  | Mutant | Change | Result | Tests that failed |
  | ------ | ------ | ------ | ----------------- |
  | A | A list item rewords its reason with no line (`:624` false) | killed | `a_held_item_with_another_reason_needs_its_approval`, `a_changed_end_of_an_exception_of_the_base_needs_its_approval` |
  | B | A `[numbers]` item changes its end with no line | killed | `a_number_that_goes_down_with_another_reason_needs_no_line` |
  | C | `changed()` without the rest (fields) comparison | killed | `a_held_item_with_a_new_field_needs_its_approval` |
  | D | A reworded list reason needs a new end (`admit_kept` → `admit`) | killed | `a_changed_end_of_an_exception_of_the_base_needs_its_approval` |
  | E | `[numbers]` is also exempt from the fields comparison | **survived** | (N-2) |
  | G | A new program or call keeps its end (`admit` → `admit_kept` in the list loop) | killed | `a_file_of_external_programs_with_a_new_program_in_place_needs_its_approval` |
  | H | A `[numbers]` reason needs the line (no exemption) | killed | `a_number_that_goes_down_...` |
  | I | The fields keep the reason (drop `programs\|calls` only) | killed | `a_number_that_goes_down_...` |
  | J | `rests()` drops lists only, no strings | killed | `a_number_that_goes_down_...` |
  | J2 | `rests()` drops no literal string | **survived** | (N-2) |
  | K | No end comparison in place | killed | 4 tests |
  | L | The fields keep `calls` | killed | `a_held_item_with_a_new_call_needs_its_approval_and_one_with_fewer_passes` |

- 21 scratch-repository probes, in place. Each passes with no line (exit 0) or fails (exit 1) as
  decided:
  - exit 0:
    - a `[numbers]` reason reworded, also with the same number, in `'...'` form, or dropped (an
      item with no reason fails `exceptions.rs`);
    - the place of the `[numbers]` reason changes;
    - a list item's reason with the line and the old end, or with the line and a new date;
    - a list item's `calls` becomes a string: Rust reads it as no calls, so this fails closed in
      `cargo test`.
  - exit 1:
    - a `[numbers]` item with a new field (passes with the line);
    - a `[numbers]` burn-down with a new field;
    - a list item's reason with no line;
    - a list item that drops its reason;
    - the end form changes;
    - a list reason with a swap of a call, also with the line and the old end;
    - the order of the other fields changes;
    - N-1.
- The replay, in a scratch `--shared` clone `/data0/tmp-s4/critic-363d4-clone`, with the script
  of `344c61b5`:
  - each of these commits against its parent exits 0 with no body: `4758d02c` (parent_doors 4 →
    3), `debed68d`, `c1b3b01e`, `1550b80b`, `a8903621`, `b8ed6d70`, `81647511` and `0f613634`;
  - `3a924925` exits 1, only on its two numbers that rise (16 → 249, a change of measurement in
    its stack), and not on a reason;
  - the head `5b60725f` against the PR base (merge base `067d882e` with `refactor/pillars-agent`)
    exits 0, and `perform_files` follows its move;
  - against the merge base with `main`, the only failures are the two `information.*` keys that
    the PR bodies of the stack approve.
- `.githooks/commit-msg` on the message of `344c61b5`: pass. The message has no attribution.
  Under ADR 0041, no commit needs a version bump.
