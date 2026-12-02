---
status: "completed"
date: "2026-12-01"
scope: "branch tea-architecture, commit 81d18f3 (W1: kinds of change and moves in the worktree changed view, FILES-83 to FILES-87)"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: W1, kinds of change and moves in the worktree changed view

The review covers commit 81d18f3, which shows the kind of each change in the worktree changed view
with the letters of `git status`, pairs the two places of a move, and adds the buttons `[→]` and
`[←]` (FILES-83 to FILES-87). The commit was read against its parent, the git output was checked in
scratch repositories, and two scratch tests ran the real TUI in a clone at 81d18f3 (the scratch
tests were not committed). Clippy and all 1,575 tests pass. The main defects: at the default width
of the tree a typical move hides its button `[→]` and the old file name (FILES-84), and a file that
zendo moved twice is not paired (FILES-87).

## Scope

Reviewed: `git show 81d18f3` of `src/docs/tree/worktree.rs`, `src/docs/tree/changes.rs`,
`src/core/app/files_ops.rs`, `src/core/ui/tree.rs`, `src/core/ui/frame.rs`, `src/core/ui/hits.rs`,
`src/core/app/mouse.rs`, `src/core/app/target.rs`, `src/core/app/tree_keys.rs`,
`tests/worktree_moves.rs`, and `docs/zendo/files/files-worktree-changes.md`; the callers of
`Files::moved` (`files_msg.rs`, `files_apply.rs`, `docs.rs`, `work/title.rs`) and the scan code that
calls `drop_changes` (`scan.rs`).

Checked and found correct: the status `C` cannot come, because `-M` on the command line overrides
`diff.renames=copies` (checked with git); `T` and `U` show as `M`, which FILES-83 allows ("a changed
file"); moves across folders pair (the acceptance test moves `b.md` to `docs/b.md`); the paths of
the moves of zendo and the keys of the view are both from the repo root, in a worktree and in the
main checkout (agent session 0, where the folder of the changes is the empty path); a move out of a
worktree does not pair, as FILES-87 says; a move that the runtime refuses records the reverse move,
which pairs nothing; the old place of a move is in the deleted set, so it is struck (FILES-35,
FILES-84), and the click on `[←]` does not open it; the hit area of the button lies on `[→]` when the
row also has the mark `Δ`, as long as the row fits; file and function sizes are within the limits.

Not reviewed: the fonts of `zendo setup fonts` were not checked for the glyphs `→` and `←`
(FILES-78); the user approved these glyphs in FILES-84 and FILES-85.

## Findings

| ID   | Severity | Location                            | Finding                                                                                                                                                                                                                    | Requirement        | Outcome |
| ---- | -------- | ----------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------ | ------- |
| W1-1 | high     | `src/core/ui/tree.rs:240`           | The text ` → <new place>` is never cut: in a tree of the default width (about 28 columns) a move to `docs/zendo/files/...` draws `R  … → docs/zendo/files/d`, the old name becomes `…`, and `[→]` falls off the row while its hit area stays over the path text. | FILES-84           | fixed   |
| W1-2 | medium   | `src/docs/tree/changes.rs:89`       | `pair_own` pairs only one recorded move whose two ends git shows as deleted and added; a file that zendo moved twice (`a`→`b`, `b`→`c`, for example two title renames of a note) shows `D a` and `A c`, not paired.        | FILES-87           | fixed   |
| W1-3 | low      | `src/core/app/files_ops.rs:127`     | `Files::moved` records every move for FILES-87, also `note_placed` (`files_apply.rs:46`), which is not a move: the asked path is a file of another owner that stays. A later delete of that file and the new note then pair as a false move. | FILES-87           | fixed   |
| W1-4 | low      | `src/docs/tree/changes.rs:31`       | The moves of zendo are kept in memory only: after a restart of zendo the moves that it made show again as a deleted and a new file, though FILES-87 does not limit the pairs to one run.                                       | FILES-87           | fixed   |
| W1-5 | low      | `src/core/ui/tree.rs:232`           | The letter takes the place of `•`: in the changed view the open file shows no `•`, only the accent color of its letter; no requirement says which of the two wins.                                                         | FILES-78, FILES-83 | fixed   |
| W1-6 | low      | `src/docs/tree/worktree.rs:118`     | When a renamed file's old path has a new untracked file (`git mv k.md k2.md`, then a new `k.md`), `dedup_by` keeps the move: the new `k.md` shows struck as `R k.md → k2.md`, and `enter` opens `k2.md`.                  | FILES-83           | fixed   |
| W1-7 | low      | `src/docs/tree/worktree.rs:98`      | With `core.quotepath=off` git still quotes paths with a tab, a quote, a backslash or a newline (`R100 "q\"q.md" "r\"r.md"`); `parse` keeps the quotes, so such a row and its pair name files that do not exist. This existed before the commit for single paths. | FILES-27           | fixed   |
| W1-8 | low      | `docs/zendo/files/files-worktree-changes.md:30` | The text says git pairs "a move with `git mv`"; git pairs by similarity only, so a `git mv` of a file whose content then changed by more than half shows as `D` and `A` (checked with git).                         | FILES-87           | fixed   |
| W1-9 | low      | `tests/worktree_moves.rs:61`        | The tests click the hit area (`place_of`), not the drawn `[→]`, so a wrong button column (`tree.rs:261`) passes; no test checks the letter `D`, the strike of the old place, the letters only in the changed view, a long path or a narrow tree, or a second move. | FILES-83, FILES-84 | fixed   |
| W1-10 | medium  | `src/docs/tree/changes.rs:79`       | The prune of b2022b8 drops a move of zendo in a worktree when the changed view of the main checkout shows (the folder is the empty path, and git there lists no file of the ignored `.worktrees/`), and when git answers with an error (no paths). The move then shows as a deleted and a new file until a restart, and for good after the next move of zendo saves the state without it. The prune has no test. | FILES-87           | fixed   |

### W1-1: the text of the new place pushes the button out of the row

`room` subtracts the full width of ` → <new place>` and saturates at 0; the name is then cut to `…`,
`pad` is 0, and the line is wider than the row. The scratch test drew, at a screen width of 120:
`R  … → docs/zendo/files/d` for a move to `docs/zendo/files/deeper/b-with-a-long-name.md`; the hit
area `[→]` was at column 24, over the path text.

Suggested fix: give the name a minimum width (for example 8 columns) and cut the text of the new
place to the rest, from the left with `…` (`→ …/deeper/b-with-a-long-name.md`), so that the line is
never wider than `w` and `[→]` always shows at `at`. Add a test that draws a long move in a narrow
tree and checks that `[→]` is on the screen at the hit area.

### W1-2: a second move of the same file is not paired

`pair_own` looks at each recorded move alone. After `b`→`c` and `c`→`d`, git shows `D b` and `A d`,
and neither recorded move has both ends in that state (checked with a scratch test:
`b=Some(Deleted) d=Some(Added)`).

Suggested fix: follow the chain: before pairing, map each old path to the last new path of the
recorded moves (`b`→`c`→`d` gives `b`→`d`), or let `moved_here` replace an earlier record whose new
place is the old place of this move. Add a test with two moves of one file.

### W1-3: a placed note is recorded as a move

`note_placed` sends `docs::Msg::Moved { old: asked, new: at }` so that the document follows the
file; `Files::moved` now records it in `own` as well.

Suggested fix: record the move for FILES-87 in the handlers of real moves (`FileOp::Move` done,
`move_file`), not in `Files::moved`; or give `FilesMsg::Moved` a flag that says whether the file
moved on disk.

### W1-4: the moves of zendo are lost on a restart

Suggested fix: keep the recorded moves in the state file of the session (next to the files that
follow a move in `keys_moved`), or state in the specification that zendo pairs the moves that it
made since it started. The second changes requirement text and needs the approval of the user.

### W1-5: the open file loses `•` in the changed view

Suggested fix: ask the user which mark wins. One option is to keep the letter and draw `•` in the
free cell after it (` M• `); another is to state in FILES-83 that the open file shows its letter in
the accent color.

### W1-6: a new file at the old place of a move hides behind the move

Suggested fix: when an untracked file has the path of the old place of a move, keep both facts:
show the row as `A`, without the strike, and keep the pair only on the new place (`[←]` then leads
to the row of the new file), or drop the pair for that old path.

### W1-7: quoted paths of git

Suggested fix: run `git diff --name-status -z -M` and `git ls-files -z` and split on `\0`: with
`-z` git does not quote paths, and a rename gives its two paths as two fields.

### W1-8: the specification overstates what git pairs

Suggested fix: change the sentence to "git pairs a deleted and a new file when their contents are
similar enough (rename detection), for example after `git mv`". This changes the text of an
approved specification and needs the approval of the user; the requirements stay the same.

### W1-9: tests miss the button column and several kinds

Suggested fix: in the acceptance test, read the cells of the drawn buffer at the hit area of
`Target::TreeMove` and check that they are `[→]` and `[←]`; add checks of ` D  ` for a deleted file,
of the `CROSSED_OUT` modifier on the old place, of no letter in the Text view, and the tests of
W1-1 and W1-2.

### W1-10: the prune of the moves of zendo drops moves that should stay

`take_changes` drops each move whose two places are in the folder `wt` and are not in the answer.
For the main checkout `wt` is the empty path, so each move of zendo in `.worktrees/<n>` is in it,
and git in the main checkout lists none of them (`.worktrees/` is ignored). An error of git gives
no paths, so it drops each move of the worktree. Two probe tests in a clone at b2022b8 show
both: a move in worktree 1, then a look at the changed view of session 0, then back to session 1:
`Some(Deleted)`, not `MovedTo`; a move, then a scan with the error `Not a valid object name
main`, then a good scan: `Some(Deleted)`. Both probes pass at 997ea82. A third probe (a restart,
then the first scan) keeps the move. A mutation that removes the `retain` passes the whole suite.

A move of zendo can also go when a scan of the source of the tree started before the move and
answers after it: the answer has neither place, and the source sends it when anything else in the
worktree changed since its last answer (an agent that writes files). This was read in the code,
not probed.

Suggested fix: prune only on an `Ok` answer, and only the moves under the folder that git lists:
for the empty path, not the moves under `.worktrees/`. With these two conditions the two probes
and `tests/worktree_moves.rs` pass. Keep a move that zendo recorded after the last answer for one
more answer, so that an answer to a scan that started before the move drops nothing. Add tests of
the prune: a move whose places git no longer lists goes, and the cases above stay.

## Fix review

The critic of the fix is a critic with a new context that did not write the fix. It read
`git show 997ea82` in a clone at 997ea82 and ran each mutation below against the tests. The
user decided W1-4 (the state keeps the moves), W1-5 (` R• `) and W1-8 (the wording on rename
detection). docs/zendo/files/files-worktree-changes.md states all three.

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| W1-1 | 997ea82 | a critic with a new context that did not write the fix | accepted | `shorten_left` cuts the new place from its left to the room that is left after `min(name, 8)` columns of the name. The line is never wider than `w`, so `[→]` stays at `at`. With the old formula restored, `a_long_new_place_keeps_its_button` fails (the cells at the hit area are `les`, not `[→]`). |
| W1-2 | 997ea82 | a critic with a new context that did not write the fix | accepted | `moved_here` continues a recorded move whose new place is the old place of this move, and drops a move back to the first place. `the_moves_of_zendo_follow_a_file` checks both. |
| W1-3 | 997ea82 | a critic with a new context that did not write the fix | rejected | The code is right: only `FileOp::Move` done with `Ok` records a move (`record_move`), so neither `note_placed` nor the reverse move of a refused move (`undo_move`) is recorded. But no test covers it: with `self.record_move(old, target)` added back to `Files::moved`, all 1582 tests pass. Add a test that fails on that mutation, for example a `note_placed`, or a refused `FileOp::Move`, leaves `tree().own_moves()` empty. |
| W1-4 | 997ea82 | a critic with a new context that did not write the fix | accepted | `file_done` writes `own_moves` to `state.moves` and saves the state; `state_loaded` gives them to the tree. With the block in `file_done` removed, `a_move_of_zendo_pairs_its_places_and_enter_follows_it` fails after its restart (`Some(Deleted)`). |
| W1-5 | 997ea82 | a critic with a new context that did not write the fix | accepted | The icon is ` {letter}• ` for the open file (the decision of the user, FILES-83). With the dot removed, `a_move_leads_to_its_new_place_and_back` fails at its ` R• b.md` check. |
| W1-6 | 997ea82 | a critic with a new context that did not write the fix | accepted | `with_new` makes the old place `A` and its partner `A`. Without the partner change, `a_new_file_at_the_old_place_of_a_move_is_new` fails. |
| W1-7 | 997ea82 | a critic with a new context that did not write the fix | accepted | `git diff --name-status -z -M` and `git ls-files -z`, split on `\0`. `the_output_of_git_gives_each_path_as_it_is` parses a quote, a tab and a space. |
| W1-8 | 997ea82 | a critic with a new context that did not write the fix | accepted | The text says that git pairs files of its index or of a commit by similarity, and that a move that also rewrote the file shows as a deleted and a new file. This matches what the review saw in git. |
| W1-9 | 997ea82 | a critic with a new context that did not write the fix | rejected | Added and checked by mutation: the cells of `[→]` and `[←]` at the hit area (with the hit area moved one column right, `a_move_leads_to_its_new_place_and_back` and `a_long_new_place_keeps_its_button` fail), ` D  c.md`, no letter and no button in the Worktree view, the long place, the restart, and the chain of moves. Missing: the strike of the old place. With `Modifier::CROSSED_OUT` removed from `tree.rs:238`, all 1582 tests pass, and no other test checks the strike (FILES-35, FILES-84). Add a check of `CROSSED_OUT` on the cells of the old-place row in `a_move_leads_to_its_new_place_and_back`. |
| W1-3 | b2022b8 | a critic with a new context that did not write the fix | accepted | `a_placed_note_and_a_refused_move_are_no_moves` sends `NotePlaced` and a `FileDone` of a `FileOp::Move` refused with `Exists`, and checks that `own_moves` is empty. It fails on each of three mutations: `self.record_move(old, target)` in `Files::moved`; a `record_move` in the `Err` branch of `Files::done`; and `app.docs.files.record_move(asked, at)` in `note_placed` alone. |
| W1-9 | b2022b8 | a critic with a new context that did not write the fix | rejected | `the_old_place_of_a_move_is_struck` fails with `CROSSED_OUT` removed from `tree.rs:238`, so the strike of the old place has its test. But its second check, "the new place is not" struck, reads the wrong cells. `struck` takes the first `e.md` on the screen in row order, and that is the text ` → e.md` of the old-place row (row 4, column 14), not the row of the new place (row 5, `R  e.md [←]`). With the condition of `tree.rs:238` changed to `deleted.contains(&row.rel) \|\| change.is_some()`, which strikes the new place too, the test passes. Fix: find the name of the new place on its own row, for example the match that follows the icon ` R  `, or the row that holds `[←]`. |
| W1-9 | fe5b851 | a critic with a new context that did not write the fix | accepted | `struck` now takes the name on the first row that also holds the button: `b.md` on the row of `[→]`, `e.md` on the row of `[←]`. With `\|\| change.is_some()` added to the condition of `tree.rs:238`, `the_old_place_of_a_move_is_struck` fails at "the new place is not" (line 199). With the strike removed (`if false`), it fails at "the old place is struck" (line 198). |
| W1-10 | fe5b851 | a critic with a new context that did not write the fix | rejected | The code is right: `prune` runs only on an `Ok` answer, keeps a move under `.worktrees` when `wt` is empty, keeps a move whose new place is in `fresh` (the moves since the last answer), and keeps a move whose place git lists. `a_move_of_zendo_goes_only_when_git_no_longer_lists_it` fails on each of five mutations: prune on every answer (`if true`), no `.worktrees` clause, no `fresh.contains(new)`, `fresh` never cleared, no push to `fresh`. Without `listed(old, new)`, `a_move_of_zendo_pairs_its_places_and_enter_follows_it` fails. But one condition of the prune has no test: with `!p.starts_with(wt) \|\|` removed from `elsewhere`, the whole suite passes (1587 tests). A probe shows the effect: a move `a.md` to `b.md` of the main checkout and a move in `.worktrees/2` both go after the second answer for `.worktrees/1`, so the view of session 1 drops the moves of session 0 and of session 2, the same kind of loss as W1-10. Fix: in the unit test, also record a move of the main checkout (`a.md` to `b.md`) and check that it stays after two `Ok` answers for `.worktrees/1`. |
| W1-10 | 9433e99 | a critic with a new context that did not write the fix | rejected | The prune is now held: `a_move_of_zendo_goes_only_when_git_no_longer_lists_it` fails with `!p.starts_with(wt) \|\|` removed from `elsewhere`, with no `.worktrees` clause, with no `fresh.contains(new)`, with a prune on every answer (`if true`), with no push to `fresh`, with `fresh` never cleared (`partition(\|_p\| false)`), and with the prune given the moves of the other folders; without `listed(old, new)`, `a_move_of_zendo_pairs_its_places_and_enter_follows_it` fails. But the new partition of `fresh` in `take_changes` has no test, and it is wrong for the main checkout. With the old behavior back (`partition(\|_p\| true)`: each answer takes every fresh move), the whole suite passes (1587 tests); with `self.git.fresh = other` removed, the tests of `src/docs/tree` and `tests/worktree_moves.rs` pass. And `p.starts_with(&wt)` is true for every path when `wt` is empty, so an answer for the main checkout still takes the fresh moves of every worktree. A probe test shows the exact case of the remark of the last round: a move in `.worktrees/1`, an `Ok` answer for the main checkout, then a stale `Ok` answer for `.worktrees/1` drops the move. The same probe with `.worktrees/2` in place of the main checkout keeps the move. So the commit message and the comment ("a move stays fresh until an answer for its own folder comes") do not hold for the main checkout, and the change came without a test that fails first. Fix: take as seen only the fresh moves that the folder lists, with the rule of `elsewhere` (for example a shared `fn within(p, wt) -> bool { p.starts_with(wt) && !(wt.as_os_str().is_empty() && p.starts_with(".worktrees")) }`, used by the partition and by `prune`), and add to the unit test a move in `.worktrees/1` that stays after an `Ok` answer for `.worktrees/2` or for the main checkout and then one `Ok` answer for `.worktrees/1`. Both mutations above then fail. |
| W1-10 | cb60e7d | a critic with a new context that did not write the fix | accepted | `within(p, wt)` in `src/docs/tree/changes.rs` is now the one rule for the paths that an answer of git covers: a path under `wt`, and for the main checkout (`wt` empty) not under `.worktrees`. The partition of `fresh` in `take_changes` and `elsewhere` in `prune` both use it, so an answer for the main checkout no longer takes the fresh moves of the worktrees. `a_move_stays_fresh_until_an_answer_for_its_folder` records a move in `.worktrees/1`, sends `Ok` answers for the main checkout and for `.worktrees/2`, checks that the move stays after the first answer for `.worktrees/1`, and that it goes with the next one. It fails on each of these mutations: `partition(\|_p\| true)`; `partition(\|_p\| false)`; the partition of 9433e99 (`p.starts_with(&wt)`) with the new `prune`; `self.git.fresh = other` dropped; `within` without its `p.starts_with(wt)` clause; `within` without its `.worktrees` clause. The last three also fail `a_move_of_zendo_goes_only_when_git_no_longer_lists_it`. Not blocking: with only `elsewhere(old)` or only `elsewhere(new)` removed, the tests of `src/docs/tree` and `tests/worktree_moves.rs` still pass. The two differ only for a move between two folders, which no test has. |

The critic of fe5b851 saw one more issue, which does not block a verdict: `fresh` is cleared by
an `Ok` answer for any folder. A move in `.worktrees/1`, then an answer for the main checkout,
then a stale answer for `.worktrees/1` from a scan that started before the move, drops the move.
`scanned` drops an answer for a folder that the view does not show, so this needs two switches of
the session within one scan; it was read in the code, not probed. Keeping `fresh` per folder, or
clearing only the entries under `wt`, removes it.

The critic also saw these new issues in 997ea82. None of them blocks a verdict:

- `src/docs/tree/worktree.rs:104`: with `-z`, a status with two paths that `parse` does not know
  takes one path only, so every entry after it loses its alignment. Without `-z`, only its own
  line was lost. Today only `R` has two paths, because `-M` overrides `diff.renames=copies` (W1
  review). For safety, `parse` can take the second path of a `C` too.
- `src/docs/tree/worktree.rs:118`: `with_new` calls `position` over all changes for each
  untracked file. This is quadratic. Before, it was a sort and a dedup. It runs in the scan, off
  the frame. With thousands of untracked files, an index by path keeps it linear.
- `src/core/app/files_apply.rs:74`: the state keeps up to 200 moves and never drops one whose two
  places are no longer a deleted and a new file. A worktree that a new session creates again at
  the same path can then pair a deleted and a new file that zendo did not move. This is low;
  a prune of the moves that no longer pair at the next scan removes it.

## Checks run

In a clone at 81d18f3 with its own target folder:

- `cargo clippy --all-targets -- -D warnings`: passes.
- `cargo nextest run`: 1,575 tests passed, 3 skipped.
- git 2.x in scratch repositories: `git -c core.quotepath=off diff --name-status -M <base>` with and
  without `-c diff.renames=copies` (no `C`), a type change (`T`), quoted paths, an empty file, a
  `git mv` with rewritten content (`D` and `A`), and a new file at the old place of a move.
- Two scratch integration tests (not committed): a second move of zendo (W1-2), and the drawing of
  a long move at screen widths 80 and 120 plus the open file in the changed view (W1-1, W1-5).

The fix review ran in a clone at 997ea82 with its own target folder:

- `cargo clippy --all-targets -- -D warnings`: no warning. `cargo nextest run --no-fail-fast`:
  1582 passed, 3 skipped. `cargo test --doc`: passes.
- Mutations of `src/core/ui/tree.rs` (the old room formula, no dot, the hit area one column to
  the right, no `CROSSED_OUT`), `src/core/app/files_ops.rs` (a move recorded in `Files::moved`),
  `src/core/app/files_apply.rs` (no state of the moves) and `src/docs/tree/worktree.rs` (no
  change of the partner in `with_new`), against the whole suite.
- `.githooks/commit-msg` on 997ea82: no error; it raises the version; no AI attribution.

The second fix review (W1-3 and W1-9) ran in a clone at b2022b8 with its own target folder:

- `cargo clippy --all-targets -- -D warnings`: no warning. `cargo nextest run --no-fail-fast`:
  1584 passed, 3 skipped. `cargo test --doc`: passes.
- Mutations of `src/core/app/files_ops.rs`, `src/core/app/files_msg.rs` and
  `src/core/app/files_apply.rs` (a recorded placed note or refused move), and of
  `src/core/ui/tree.rs:238` (no strike; a strike of the new place too), against
  `tests/worktree_moves.rs`. A print of the drawn rows of `the_old_place_of_a_move_is_struck`.
- Three probe tests of the prune of b2022b8 (W1-10), at b2022b8, at 997ea82 and with the
  suggested fix; the removal of the `retain` against the whole suite.
- `parse` now reads the two paths of a `C`; no test has a `C` line (`worktree_tests.rs`).
- `.githooks/commit-msg` on b2022b8: no error; it raises the version; no AI attribution.

The third fix review (W1-9 and W1-10) ran in a clone at fe5b851 with its own target folder:

- `cargo clippy --all-targets -- -D warnings`: no warning. `cargo nextest run --no-fail-fast`:
  1586 passed, 3 skipped. `cargo test --doc`: passes.
- Two mutations of `src/core/ui/tree.rs:238` (a strike of the new place too; no strike) against
  `tests/worktree_moves.rs`.
- Eight mutations of `prune` and of `moved_here` in `src/docs/tree/changes.rs` against the tests
  of `src/docs/tree` and `tests/worktree_moves.rs`; the one that survived, against the whole
  suite. A probe unit test of a move of the main checkout and of `.worktrees/2` in the view of
  `.worktrees/1`, with and without that mutation.
- `the_output_of_git_gives_each_path_as_it_is` now has a `C90` line with two paths, followed by
  an `A` line; without the `C` branch of `parse`, the entries after it lose their alignment and
  the test fails (read in the code).
- `.githooks/commit-msg` on fe5b851: no error; it raises the version (0.139.175); no AI
  attribution.

The fourth fix review (W1-10) ran in a clone at 9433e99 with its own target folder:

- `cargo clippy --all-targets -- -D warnings`: no warning. `cargo nextest run --no-fail-fast`:
  1587 passed, 3 skipped. `cargo test --doc`: passes.
- Twelve mutations of `prune`, of the partition of `fresh` in `take_changes` and of `moved_here`
  in `src/docs/tree/changes.rs` against the tests of `src/docs/tree` and
  `tests/worktree_moves.rs`. Eight fail. Four survive: no `elsewhere(old)`, no `elsewhere(new)`
  (each alone; they differ only for a move between two folders), the old partition
  (`partition(|_p| true)`, also against the whole suite), and `self.git.fresh = other` removed.
- Two probe unit tests (not committed): a move in `.worktrees/1`, an `Ok` answer for
  `.worktrees/2` or for the main checkout, then a stale `Ok` answer for `.worktrees/1`. The first
  keeps the move; the second drops it.
- `.githooks/commit-msg` on 9433e99: no error; it raises the version (0.139.177); no AI
  attribution.

The fifth fix review (W1-10) ran in a clone at cb60e7d with its own target folder:

- `cargo clippy --all-targets -- -D warnings`: no warning. `cargo nextest run --no-fail-fast`:
  1590 passed, 3 skipped. `cargo test --doc`: passes.
- Eight mutations of `within`, of the partition of `fresh` in `take_changes` and of `prune` in
  `src/docs/tree/changes.rs` against the tests of `src/docs/tree` and `tests/worktree_moves.rs`.
  Six fail. Two survive: no `elsewhere(old)` and no `elsewhere(new)`, each alone (not
  blocking, see the Fix review row).
- `.githooks/commit-msg` on cb60e7d: no error; it raises the version (0.139.181 to 0.139.182); no
  AI attribution.
