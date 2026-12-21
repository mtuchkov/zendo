# Critic review of #320, round 3: `20151762`

Branch `refactor/music-player-in-runtime`, worktree `.worktrees/4`, head `20151762`. The review
was read-only. I probed copies of `.githooks/baseline-check.sh` (at `20151762` and at its parent
`9434acd7`) in scratch repositories under `/tmp/critic-320c-scratch`, and removed them at the end.
The log `/tmp/s4-check-320c.log` shows the four new or changed tests passing and `EXIT-BASE 0`.

## Verdict: REJECT

N1, N2 and N3 are fixed, and each test fails without its code. But the set comparison adds a new
hole (R3-1). `beyond()` reads a list that the parser cannot find as "no programs". So an item
whose key is written in quotes, `"programs" = [...]` or `'programs' = [...]`, can gain a program
with no approval line, both in place and on a move. TOML treats a quoted key the same as a bare
one, so `tests/governance/external_programs.rs` reads that list and passes. The parent commit
refused both cases. Fix R3-1, then this can be accepted.

## Round-2 findings

| # | Outcome | Notes |
|---|---|---|
| N1 | Fixed | `beyond()` reads both lists as sets. `changed()` asks for the line only for a program that is new. `moved()` keeps the item when the list has the same programs or fewer. Probes passed with no body: other blanks or quotes, another order, fewer programs, `[]`, `[ ]`, and a trailing comma. A wider list was still refused. The tests `…_new_program_in_place_needs_its_approval` (the loop over four lists) and `…_keeps_its_item_with_the_same_or_fewer_programs` fail with the parent script, which compared the text of the list. |
| N2 | Fixed | I removed only the line `[ "${1%%.*}" = external_programs ] \|\| return 1` from a copy of the script. On the new both-lists case, `own_writes.src/b/out.rs` then prints "follows the move" and the check exits 0. With the guard, it is refused. So the new case fails without the guard. |
| N3 | Fixed | `unread()` refuses a line with `"""` or `'''` (probe: line 3 refused). Without that line, the item matches the pattern of an item and no message comes, so the test fails. |

## Questions of the brief

- **A program name with a quote, a blank or a comma.** It passes as another program. `["paplay,aplay"]`, `["pa play", "aplay"]` and `["pa'play", "aplay"]` all pass against a base of `["paplay", "aplay"]`, because `programs()` drops the blanks and `beyond()` splits on `,` and drops the quotes (R3-2). No real program has such a name, so this is low.
- **Case.** `["Paplay", "aplay"]` is refused. It fails closed.
- **Escapes.** `["curl"]` is refused as a new program. It fails closed.
- **`programs` written twice in one item.** The script reads only the first list, so `programs = ["paplay"], programs = ["curl"]` passes the script. A duplicate key is not valid TOML, though: `exceptions::parse` panics in `cargo test`, so CI fails. No change needed.
- **An item drops `programs`, and a later pull request adds it back.** Each pull request is compared with its base. In one pull request, the steps in between do not count. Across two pull requests, the second base has no list, so every program of the second pull request is new and needs the line. This is safe. The one form that is not safe is the quoted key of R3-1: the script reads that list as empty too.
- **A narrower list on a move.** This is consistent with AGENTS.md. The rule on programs (Code) asks for approval only for a program that the entry "does not name". A narrower list in place needs no line. A pull request that moves the file in one commit and narrows the list in another is judged from base to head as one change. So refusing a move with a narrower list would be friction that depends on the order of the commits, and it would protect nothing. Auto approve lists changes that need no question. It does not make every other change need one. The 90% rule of `-M90%` still holds when a program leaves the code.
- **POSIX.** `beyond()` and `unread()` give the same results under `gawk --posix` (this machine has only gawk; `/bin/sh` is bash). The script passes an array that has no value yet as a function argument, which POSIX awk allows. `\047` was already in use. `moved()` uses `A && B && C || return 1`, which is valid in sh, and `set -e` does not apply inside the `if moved` condition.
- **Header.** Lines 23–42 describe the intended behavior, but R3-1 makes them false. The header says "a program that the base did not name passes only when … approved", and that is not true for a quoted key.
- **Commit.** The message passes `.githooks/commit-msg`. It has no attribution line and does not change the version, as in rounds 1 and 2.

## New findings

| # | Location | Severity | Rule | Finding | Suggested fix | Outcome |
|---|---|---|---|---|---|---|
| R3-1 | `.githooks/baseline-check.sh` `programs()` with `beyond()`, in `changed()` and `moved()` | Medium | AGENTS.md, Code (a new program needs the approval of the user); #229 | `programs()` looks for `programs = [` on the line with the strings blanked, so it does not find a quoted key. The list then reads as empty, and `beyond(now, before)` with an empty `now` reports no new program. Probes against a base of `["paplay", "aplay"]`, with an empty body: (a) `"programs" = ["paplay", "aplay", "curl"]` in place passes; (b) the same with `'programs'` passes; (c) a move to `src/b/out.rs` with `"programs" = [..., "curl"]` prints "follows the move" and passes. The parent `9434acd7` refused (a) ("has the programs none") and (c) ("a named exception that the base does not have"). The toml crate reads the quoted key, so the Rust check agrees with the code and CI is green. This is a regression of this commit: an empty list used to differ from the text of the base, and now it counts as "fewer programs". | Fail closed. One option: `unread()` refuses a quoted key inside the braces. On the line with the strings blanked, that is `[{,][ \t]*("[^"]*"\|'[^']*')[ \t]*=`. Another option: in `[external_programs]`, an item with no bare `programs = [` cannot be read. Either one also stops a quoted `reason`, `issue` or `by_design` from reading as empty. Add a test with a quoted key, in place and on a move. Then the header is true again. | open |
| R3-2 | `programs()` (`gsub(/[ \t]/…)`) and `beyond()` (split on `,`, drop quotes) | Low | AGENTS.md, Code | A program name is not read as one TOML string. `"pa play"`, `"pa'play"` and `"paplay,aplay"` collapse into names that the base already holds, so a new program whose name contains a blank, a quote or a comma passes with no line. | Read each string with `match` on `"[^"]*"\|'[^']*'` and keep its inner text exactly. Or treat any name with a character outside `[A-Za-z0-9._+-]` as new. | open |
| R3-3 | `unread()`, `/"""\|\047\047\047/` | Info | — | A `'''` or `"""` in a comment at the end of an item line, or inside a single-line string, makes the line unreadable. This fails closed, and no baseline has it. | No change needed. | no change needed |
| R3-4 | `.githooks/baseline-check.sh`, 622 lines (596 at the parent) | Info | AGENTS.md, Code (300 lines for a source file) | The script is over 300 lines. `tests/governance/code_size.rs` checks only `.rs` files, so this rule has never applied to shell scripts in practice. This commit did not cause it. | No change in this pull request. If the user wants the limit for scripts, that is a task of its own. | no change needed |
