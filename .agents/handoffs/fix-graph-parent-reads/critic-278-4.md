# Critic review 4 of #278 step 1b (2e79f38a, 09d2000e)

Reviewed: `git show 2e79f38a 09d2000e` on `refactor/large-module-move`, against F1 and F3 to F5 of
`critic-278-3.md`. Only read-only git was used in the worktree; nothing was built. I read
`src/core/ui/read_large.rs` and `read_large_tests.rs`, `src/core/large/draw.rs`, `owner.rs`
(`rows`, `rows_cut`), `owner_save.rs` (`saved`), `src/core/shared/large_draw.rs`,
`docs/zendo/internals/document/large-documents.md`, the source of `unicode-width` 0.2.3
(`lookup.rs`) and of `ratatui-widgets` 0.3.2 (`reflow.rs`, `LineTruncator`). The log
`/tmp/s4-check-278d.log` shows clippy, 4942 of 4942 tests (with
`core::ui::read_large::tests::a_control_char_before_the_caret_fills_one_column`), the doc tests, and
the format check with and without `--base f1ad49d9` passing. Both messages pass `.githooks/commit-msg`
(headers of 67 and 65 chars). The author is the user. No message has a `Co-Authored-By` line or names a
tool. No snapshot, baseline or version changed. The worktree `AGENTS.md` (ADR 0041) says that only a
release commit changes the version.

## Verdict: ACCEPT

F1, F3, F4 and F5 are fixed. F2 goes to the PR body, as planned. All new findings are low. G1 is a
second defect in `caret_line` that is on `main` since b87e748f, like F1. This change did not cause
it.

## Round-3 findings

| # | Outcome | Evidence |
| - | ------- | -------- |
| F1 | fixed | See "F1 in detail" below. |
| F2 | not in these commits (PR body) | As agreed. Check that the PR body says the commit bounds the copy and that the line lookup in `windows` stays O(line). |
| F3 | fixed | `draw.rs:10-13`: "four for each column leave room for three such marks, and more than three marks for each column cut the row short". This is true. A row copies `4 × width` chars (`span`), so `width` columns that each hold one base char and three zero-width marks just fit. More marks end the copy before the last column. Wide chars and tabs only add slack. The same holds for `around` (`span` chars on each side of the caret). |
| F4 | fixed | `large_draw.rs:7-11`: "in a `Draw`, as far as the screen can show it". This is true. `LargeDocs::draw` builds the rows through `rows_cut` with `chars(text, 0..span)`. `Owner::rows` (`str::to_string`) gives the whole line to the save snapshot in `owner_save.rs:54-61`. |
| F5 | fixed | `read_large.rs:20-21`: `width` is computed once and passed to `large_draw`. `active` and `writing` are the same as before. |

### F1 in detail

**Does `wide` now agree with `cut` for every char?** Yes. The two now have the same three arms in the
same order: `'\t'` gives 4; `is_control()` gives 1; anything else gives
`UnicodeWidthChar::width(c).unwrap_or(0)`. `unicode-width` 0.2.3 returns `None` only for
U+0000–U+001F and U+007F–U+009F (`lookup.rs:49-65`). That set is exactly the Unicode `Cc` category
that `char::is_control` tests, so the third arm never reaches `unwrap_or(0)` for a control char. Each
kind of char:

| Char | `wide` | `cut` |
| ---- | ------ | ----- |
| tab | 4 | 4 (four spaces) |
| other C0/C1 control, also `\r`, `\n`, `\x1b`, `\0`, `\x7f` | 1 | 1 (a space) |
| wide char (CJK, emoji) | 2 | 2 |
| zero-width mark, ZWJ, variation selector | 0 | 0 (kept) |
| other printable | 1 | 1 |

`cut(&before, used)` now always keeps all of `before`: `used` is the sum of `wide` over `before`, and
`cut` stops only when its running width goes past that sum. This also restores the `left ≥ start`
bound of round 3 for lines heavy in control chars.

**Do the new tests fail on the old code?** Yes, all three asserts. I traced them by hand:

| Assert | Old `caret_line` | New |
| ------ | ---------------- | --- |
| `shown("a\x1bb", 3, 10)` | `used` 2, `cut` stops before `b`: `"a  "` | `"a b "` |
| `shown("50%\r100%", 8, 12)` | `used` 7: `"50% 100 "` | `"50% 100% "` |
| `shown("ab\x1bcd", 5, 4)` | `used` 4, `left` 1: `"b c "` | `"ab"` scrolled away: `" cd "` |

The tests are in a `*_tests.rs` file beside the code, with `#[path]`, as in `caret.rs` and
`base_pick.rs`. They use only `THEMES[0]` and no shared state or time. They name DOC-32 and DOC-34
(see G3).

**Does the commit message name the defect and its cause?** Yes. It names the symptom (`"a\x1bb"`
shows `"a "` and the caret), the cause (`wide` gave 0 to a control char, because `unicode-width`
gives it no width, while `cut` draws a one-column space), and the origin. "On main since b87e748f" is
right: `git log -S "fn caret_line" origin/main` finds only b87e748f. The fix is in a commit of its own,
as the rule "Defects that the agent finds" asks.

**Is the note right that no requirement covers this behavior?** I did not find the note in the
commits or the handoff. On the merits, it is half right. No requirement says how a control char is
drawn. A search of `docs/zendo` for control chars, escapes and ANSI finds only TERM-33, which is about
terminal output. That is a detail of the view, below the altitude of `large-documents.md`. But the
behavior the fix corrects is that the caret line drops typed text before the caret, and DOC-32
covers that. DOC-32 says "the system shall let the user edit a document of each size in write mode",
and its acceptance test says "the editor shows the word in the document". So the rule "IF a fix
corrects behavior that no requirement covers, THEN add a requirement" does not apply. No new ID is
needed, and naming DOC-32 in the tests is right.

## New findings

| # | Location | Severity | Rule | Finding | Suggested fix |
| - | -------- | -------- | ---- | ------- | ------------- |
| G1 | `src/core/ui/read_large.rs:74-78` (`caret_line`, left-scroll loop); on `main` since b87e748f | low (visible defect, not caused by this change) | AGENTS.md "Defects that the agent finds"; DOC-32 | The loop keeps only one column for the caret cell (`used + 1 > width`), but a wide char under the caret fills two (`rest` already counts `wide(c).max(1)`). When the caret is on a wide char in the last column, the line is one column wider than `width`. `LineTruncator` (`ratatui-widgets` 0.3.2 `reflow.rs:301`) then drops the char, so no caret shows. Example: `caret_line("abc日", 3, 4)` gives `"abc"` + `"日"` = 5 columns in 4, and the screen shows `abc` and no caret. | In its own commit that names the defect: compute the caret width once (`let at_w = chars.get(col).filter(\|c\| !c.is_control()).map_or(1, \|c\| wide(c).max(1));`), use it in the loop (`used + at_w > width.max(1)`) and in `rest`. Add a test: `shown("abc日", 3, 4) == "bc日"` (fails now). |
| G2 | `src/core/ui/read_large.rs:68-72` and `:104-108` | low | maintainability (the cause of F1) | `wide` and `cut` each have their own copy of the width rule. F1 came from these copies drifting apart, and the comment at `:67` is the only link between them. | Make one `fn columns(c: char) -> usize` (tab 4, control 1, else `unicode-width` or 0), and use it in `wide` and in `cut`. Then the two cannot differ again. |
| G3 | `src/core/ui/read_large_tests.rs:13` | low | AGENTS.md Tests: "Tests shall name the requirements that they verify" | The first test names DOC-34 ("no line numbers for a large document"). It does not check line numbers, and nothing about the caret line depends on them. The requirement it verifies is DOC-32. | Name only DOC-32 in the comment of `a_control_char_before_the_caret_fills_one_column`. |

Not a finding: when the caret is on a tab, `caret_line` draws a one-column reverse space, while `cut`
draws the tab as four columns. The text after the caret moves three columns left while the caret is
on the tab. This was already so before the change, no requirement covers it, and it does not break
the agreement between `wide` and `cut` (`wide` is not used for the caret cell of a control char).

Core rules: these commits add no IO, no model field and no edge between components. `read_large.rs`
has 124 lines and the test file 27. Every function is well under 70 lines.
