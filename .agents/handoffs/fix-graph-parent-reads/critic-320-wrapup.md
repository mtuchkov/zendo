# Wrap-up critic review of #320: `2bf623ae`

Branch `refactor/music-player-in-runtime`, worktree `.worktrees/4`, head `2bf623ae`. The scope is
only the fixes of round 4 (R4-1 to R4-4 of `critic-320-4.md`). The review was read-only. I ran one
probe of `unread()` and `beyond()`, taken from the script at `2bf623ae`, in
`/tmp/wrapup-320-scratch`, which I removed at the end. `/tmp/s4-check-320e.log` shows 4986 tests
passed and `EXIT-BASE 0`.

## Verdict: ACCEPT

Each fix is right, and each finding was valid. Dropping the character rule loosens one case in
theory, but `tests/governance/external_programs.rs` closes it. See R4-2/R4-3. I saw no regression
and no high finding.

## Findings of round 4

| # | Finding valid | Fix | Notes |
|---|---|---|---|
| R4-1 | Valid | Right | `unread()` blanks the strings, then refuses a line of a table that has more than one `{` or more than one `}`. Each key inside an item needs an inline table, so it needs a second `{`. The probe refuses `x = { programs = [...] }, programs = [...]` and `x = [{ y = 1 }], programs = [...]`. It passes `reason = "a { brace } in text"`, because blanking hides the braces. A basic string with an escaped quote and a `{` (`"a\"{"`) is blanked whole. A `{` in a comment after the item, or an unbalanced literal string (which is not valid TOML), makes the line unreadable. Both fail closed. A dotted key inside an item (`x.programs = [...]`) is not refused, and it does no harm: `[{,][ \t]*programs` does not match `.programs`, so `programs()` reads the real field. The new test covers both nested forms in place and a nested table on a move. The real baselines pass (`EXIT-BASE 0`), and the header (lines 23–25) is now true. |
| R4-2 | Valid | Right | `beyond()` now prints only the names that the base does not hold. An unchanged `/usr/bin/open` passes, and `/usr/bin/x` needs the line. The new test checks both. |
| R4-3 | Valid | Right (by removal) | The branch is gone, so no code is left without a test. Each name is still read as one raw string. `paplay` against `paplay`, a name with a blank, a quote or a comma, and the pieces that an escaped quote leaves (`a\`, `, `, `(no string: …)`) are all new unless the base holds the same text. |
| R4-4 | Valid | Right | The comment above `beyond()` and the new comment above `unread()` wrap at 100 columns. |

## Is dropping the character rule safe?

The comparison uses the raw text of each string and ignores the kind of quote. Only a `\` makes the
raw text and the decoded name differ, and the two kinds of quote decode a `\` differently. The probe
shows the case: base `["curl"]` (a basic string, decoded `curl`) and head `['curl']` (a
literal string, decoded `curl`) give no new name. The old rule made each name with a `\` new,
so it caught this case.

Neither direction can pass CI:

- `a_known_file_names_only_its_known_programs` needs the decoded list of each item to equal the
  names that `named()` finds in the file. `named()` yields only `[A-Za-z0-9-_./]`.
- If the head decodes to a name with a `\`, that name can never equal a found name, so the head is
  red.
- If the base holds a literal string with a `\`, that name cannot equal a found name either, so the
  base was never green.

The only raw match that is not exact is a name with a `\`, and that name fails the test that runs
in CI. No program that the rule caught can now pass with green checks. No change needed.

## Regressions and high findings

None.
