# Critic review of #320, round 4: `4f5c729a`

Branch `refactor/music-player-in-runtime`, worktree `.worktrees/4`, head `4f5c729a`. The review was
read-only. I probed copies of `.githooks/baseline-check.sh` (at `4f5c729a` and at its parent
`20151762`) in scratch repositories under `/tmp/critic-320d-scratch`, which I removed at the end. I
also ran the script of a clone of the head against `--base 3bc75445`, with plain `awk` (gawk) and
with `gawk --posix`. Both exit 0, which matches `EXIT-BASE 0` of `/tmp/s4-check-320d.log`. The log
shows 4984 tests passed, with `a_quoted_key_in_an_item_cannot_be_read` and
`a_program_with_a_blank_a_quote_or_a_comma_in_its_name_is_new` among them.

## Verdict: REJECT

R3-1 and R3-2 are fixed, and each new test fails with the parent script. But a nested inline table
still lets a new program pass with no approval line, in place and on a move (R4-1). The brief asks
about this case ("nested arrays"). CI stays green with it, because the toml crate reads the outer
`programs` and ignores the unknown key. Fix R4-1. R4-2 and R4-3 are low and can go into the same
commit.

## Round-3 findings

| # | Outcome | Notes |
|---|---|---|
| R3-1 | Fixed | `unread()` refuses `"programs" = […]` and `'programs' = […]` in place, and `"programs"` on a move: "line 3 … cannot read it". It also refuses any other quoted key, for example `"by_design" = …`. The rule runs on `blank($0)`, so a quote inside a reason does not trigger it. The parent script passes the in-place quoted key (exit 0), so the new test fails without the code. No line of the real baselines is refused: `--base 3bc75445` exits 0. |
| R3-2 | Fixed | `beyond()` reads each string whole, through `ENVIRON`. With `-v`, awk would turn `\"` into `"`. These lists fail with an empty body: `"pa play"`, `"pa'play"`, `"pa\"play"`, `"paplay,aplay"`, `""`, `["paplay", 1]`, `[["paplay"], "aplay"]` and `"aplay"`. These pass, which is right: `[ 'aplay' ,"paplay", ]` in place, a tab between items, and `['aplay','paplay']` on a move. All five name cases of the new test pass with the parent script (exit 0), so the test fails without the code. The empty-name case also fails without the `new: ` prefix: I took the prefix out of a copy and that case passed. |
| R3-3 | — | No change needed, as in round 3. |
| R3-4 | — | No change needed, as in round 3. The script is 633 lines. |

## Questions of the brief

- **Literal strings `'…'`.** These are read as the same names: right, because a literal string has no escapes. A literal string that holds `"` becomes a name with a quote, which counts as new. This fails closed.
- **`\u` and other escapes.** Every escape leaves a `\` in the name, so the name counts as new. This fails closed.
- **A list split over lines.** `unread()` needs `{…}` on one line, so a multi-line inline table (allowed in TOML 1.1) or a multi-line array is refused. This fails closed.
- **Inline comments.** A comment after `}` is ignored. A comment that holds `"x" =` makes the line unreadable, which fails closed. Inside one line, an array cannot hold a comment.
- **Nested arrays.** `[["paplay"], "aplay"]` is new through the `(no string: [)` part. This fails closed.
- **Nested inline tables.** They are not refused. See R4-1.
- **Dotted keys.** `x.programs = […]` is not found by `[{,][ \t]*programs`, and it is not the top-level key, so it does no harm. A dotted item key (`a.b = {…}`) is refused by `unread()`.
- **A quoted table header.** `["external_programs"]`, `[external_programs."src/a"]`, `[[external_programs]]` and `[ external_programs ]` are all refused by `unread()`.
- **The real baselines.** Nothing is refused, and `--base 3bc75445` exits 0. No real program name has a character outside the allowed set. No real item line has a second `{` once its strings are blanked.
- **POSIX.** The script passes under `gawk --posix`: the real baselines, and the quoted-key, name, `int`, nested-array and whitespace probes. `ENVIRON`, `\047` in an ERE, and the prefix assignment `now=… before=… awk` are all POSIX.
- **Tests fail without the code.** Yes for the quoted key, for the five names and for the `new: ` prefix. No for the character-set branch (R4-3).
- **Header.** Lines 41–43 and the comments of `unread()` and `beyond()` are true. Lines 23–25 ("a program that the base did not name passes only when … approved") are still false because of R4-1.
- **Commit.** `.githooks/commit-msg` accepts the message. It names no AI tool and has no attribution line. On this branch, AGENTS.md, Commits (ADR 0041, `787744bc`) changes the version only in a release commit, so no version bump is due.

## New findings

| # | Location | Severity | Rule | Finding | Suggested fix | Outcome |
|---|---|---|---|---|---|---|
| R4-1 | `.githooks/baseline-check.sh` `unread()`, `programs()` (also `reasons()` and `ends()`) | Medium | AGENTS.md, Code (a new program needs the approval of the user); Auto approve (a move keeps its programs); #229 | `programs()` takes the first `[{,] programs = [...]` on the line. A nested inline table that comes before the real key hides the real list: `"src/a/out.rs" = { x = { programs = ["paplay", "aplay"] }, programs = ["paplay", "aplay", "curl"], reason = "the sound", by_design = "2026-11-20" }` passes with an empty body (exit 0) in place. Moved to `src/b/out.rs`, it prints "follows the move" (exit 0). An array of inline tables, `x = [{ programs = ["paplay"] }]`, does the same. TOML (checked with `tomllib`) reads the outer list `["paplay", "aplay", "curl"]`. `Exception::strings` uses `toml::Value::get` and rejects no unknown key, so `external_programs.rs` agrees with code that starts `curl`, and CI is green. The same trick hides a new `reason` on a move (`x = { reason = "the sound" }`, then `reason = "another"`: "follows the move"), and a new end in place (`x = { by_design = "2026-11-20" }`, then `by_design = "2026-12-21"`: exit 0). The parent `20151762` has the same hole, so this is not a regression of `4f5c729a`, but it is still open. | Fail closed in `unread()`: in a table, refuse a line whose blanked text has more than one `{`, for example `table && gsub(/\{/, "{", b) > 1` with `b = blank($0)`. Blanking keeps a `{` inside a reason out of the count. No line of the real baselines has a second `{`. Add a test with a nested inline table and an array of inline tables, in place and on a move. After that, lines 23–25 of the header are true. | open |
| R4-2 | `beyond()`, `p !~ /^[A-Za-z0-9._+-]+$/` | Low | AGENTS.md, Code; #229 | The character-set rule also applies to a name that the base already holds. An item of the base that names such a program, unchanged, fails every later pull request: "has the programs ["/usr/bin/open"], and the base has ["/usr/bin/open"]" (probe: a commit with that item, an unrelated change, `--base HEAD`, exit 1). `changed()` runs for every held item. Each approval needs a new end (`stale_end`), so the user would have to approve the item again in every pull request. The finder of `tests/governance/external_programs.rs` (`named`) takes the names `[A-Za-z0-9-_./]`, so a path such as `/usr/bin/open` or `./x` is a valid entry today. The script's set leaves out `/` and adds `+`, which the finder never yields. No real entry is affected now. | Use the character set of the finder, `^[A-Za-z0-9._/-]+$`. Or apply the rule only to a name that the base does not hold, because an escape or a quote always leaves a `\` or a quote in the name, and that name is not in the base. Add a test: an unchanged base item passes. | open |
| R4-3 | `beyond()`, the `|| p !~ …` branch; `tests/governance/baseline_check.rs` | Low | AGENTS.md, Tests (test first) | No test fails without the character-set branch. I removed `\|\| p !~ /…/` from a copy, and all five name cases still fail, because none of those names is in the base. The `(no string: …)` part is also never needed on its own: each escaped quote leaves a name that ends in `\`, which counts as new anyway. | Cover the branch with the test of R4-2, or drop the branch if the set comparison alone is meant to be enough. | open |
| R4-4 | `.githooks/baseline-check.sh:450` | Info | — | The new comment line is 109 columns. The text around it wraps at 100. | Wrap it. | open |
