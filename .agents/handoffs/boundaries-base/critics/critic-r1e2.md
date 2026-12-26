# Critic of R1 part E, round 2 (`172b1108..a08c52f9`, 6 commits; fixes `cbf05423..a08c52f9`)

Clone `/data0/tmp-s4/s6/crit-r1e2` at `a08c52f9` (clean); logs `/data0/tmp-s4/s6/crit-r1e2-logs/`; tools
`/data0/tmp-s4/s6/crit-r1e2-tools/`. The target dir is deleted.

## Verdict

**Changes requested: 1 low (G1).** F2, F3 and F4 are fixed. F1 is fixed in substance: the 10 moved tests keep
their checks, no item is widened, the ADR 0049 limitation line is true, and the 5 sampled files of the 28 truly need
a crate-only item. The user item has one gap: 6 sync unit tests that start git and need no crate-only item are
neither moved nor named (G1). The full check passes, and so does `baseline-check --base 172b1108`. No baseline
number rose and no snapshot changed.

## Findings

| id | location | severity | rule | what | fix |
| -- | -- | -- | -- | -- | -- |
| G1 | `crates/zendo-runtime/src/setup/sync/git_tests.rs` (header and 6 tests); `/data0/tmp-s4/s6/r1e-user-items.txt` | low | ADR 0049 Tests ("A test that starts a program ... shall be in the root `tests/`"); F1 (3) of round 1 | These 6 tests use only public items: `commit_in`, `setup::sync::git`, `atomic::in_place`/`lock`/`pause_by` and test-support. Their setup starts git (`git init`, `git config`, `git ls-files` through the public `setup::sync::git`, a `sh` hook through `waiting_hook`): `the_sync_takes_each_name_as_it_is`, `a_slow_hook_of_the_commit_does_not_stop_a_save`, `a_new_note_that_goes_away_during_the_sync_does_not_fail_it`, `many_long_names_do_not_stop_the_sync`, `an_empty_folder_is_nothing_to_commit`, `a_lock_that_zendo_did_not_make_stays`. Root tests of the same shape already exist (`a_note_that_a_long_write_holds_waits_for_the_next_interval`, and the 4 of round 2 now use `git` in the same way). The file header says the tests left "reach `run`, `stage` or `with_env`", which is false for these 6. The user item counts only tests that have `Command::new` in their own text (28). It puts these 6 under "through the code under test" with no count, together with the ~30 `land_tests.rs` tests that set up clones with `git`. So "until its 28 unit tests ... move" reads as the whole gap, and it is not. | Move the 6 to `tests/cli_ops/notes_sync_writes.rs`. `notes_repo`, `waiting_hook` and `end_hook` are there already, and `pause_by`/`stepped` are used there. Fix the header of `git_tests.rs`. Or, if they stay, name them in the user item as movable and give the size of the "through the crate's own `git`" group (`git_tests.rs` 8 left after the move, `land_tests.rs` ~30 via `two_clones`/`notes_repo`). |

## Checks of the brief

- **F1, the 10 moved tests:** a script compared the bodies (`crit-r1e2-tools/fn.py`, old = `cbf05423` unit files).
  - The 4 sync tests and the helpers `waiting_hook`, `commit_ended_in_its_hook` and `a_lock_that_zendo_left` are
    byte-equal. The only change is in `fetch_held_while_the_user_commits` and `commit_ended_in_its_hook`: `run` became
    the public `git`, and `Result<Vec<u8>>` became `Result<String>`. `git` is `run` plus a lossy UTF-8 trim, so the
    errors ("took more than", "index.lock") are the same.
  - `tree_git_base`, 4 tests: `file_at(HEAD, p)` became `read_head(p)`. `read_head` maps `Ok(t)` to `(t, None)` and
    `Err(e)` to `(None, Some(reason(e)))`, so the `Ok(None)` cases become `(None, None)`.
    - Twice-listed: HEAD is now a commit of the doubled tree (`commit-tree` + `update-ref`). The check is the exact
      `"git listed 2 entries for a.md"`, which is stronger than "contains 2 entries".
    - Link: the `file_at` assertion is gone. The `read_head` assertion "a link at the base" covers the same `Err`.
  - The `claude -p` test now goes through `api::ask` with a 2-byte image file (`[0,0]` is `AAA=`, which is right). It
    checks the arguments the mock got (`claude.args`), not `args(...)`. It is end to end and keeps every flag check.
  - The submodule setup change: the old setup was `commit lost; branch lost; reset --soft HEAD~1; add lib` with
    `changes_at(lost)`. The new one is `commit lost; branch lost; add lib; commit found` with `changes(lost)`.
    `changes` takes `merge-base HEAD lost`, which is `lost`, then calls `changes_at`, so it compares against the same
    base. `found`'s tree equals the original tree, so the later `changes(main)` checks compare against the same tree
    (`main` = `found`). `repo()` is identical in both files. `GITLINK` became the literal `160000`, with a comment.
- **No item widened:** `git diff 172b1108 a08c52f9` of non-test code adds `pub` only to the six `query::key*` facts
  and `Shown.float` (accepted in round 1). `read_head`, `read_at`, `setup::sync::{git, commit_in}` and
  `agent::api::ask` were public before. `file_at`, `file_in` and `holder` stay `pub(crate)`.
- **The 28 left (sample 5):**
  - `tree_git_base_tests` needs `file_in` with a git env. It is `pub(crate)`, and no public read takes an env.
  - `tree_git_submodule_tests` needs `holder`, which is `pub(crate)`.
  - `agent_env_tests` needs `build` (`#[cfg(test)] pub(super)`, which existed before) and `checkout_within`
    (`pub(super)`).
  - `land_tests` needs `land` and `changes`, both `pub(super)`.
  - `sync/mod_tests` needs `Worker::set` (`pub(super)`) and `Worker::step` (D-RE3).
  - All 5 confirmed. The 8 files of the item are exactly the runtime `*_tests.rs` files that hold
    `Command::new`/`CommandBuilder::new`.
- **ADR 0049 limitation line:** it is true. `below_the_runtime` filters out `crates/zendo-runtime`.
  `unit_test_starters` matches text, so a start inside called code is not seen. `zendo-platform` `clipboard_tests.rs`
  exists. The ADR stays `draft`, and only this line was added.
- **User item:** complete for the 28, with files, counts and reasons. The gap is G1.
- **F2:** "rust is off" now also requires `!matches!(shows, Some(Shows::Waits{..}))`. A `Failed` server is shown as
  `Waits` by `shows()` (`lsp/shows.rs:53`), and `running()` drops only `Failed`. Together they restore "never
  started". A `Reading` toy server would hide a `Waits`, but the mock sends no progress, so this is acceptable.
- **F3:** `is_ready` now uses `CodeNav::ready` (synced and no first indexing). This is closer to the old `== Ready`,
  and the doc comment says what it waits for.
- **F4:** `key_text` is `keys.first` and `key_hint` is `keys.hint`. They are identical to the removed bodies
  (`Keymap::key` = `first` filtered non-empty). The graph change is names only: `Keymap.first` and `Keymap.hint`
  were added to 3 rows, and every number column is unchanged.
- **Baselines vs `172b1108`:** `parent_doors` 24→23, `graph_cross_edges` 1179→1168, `graph_core_cross_edges` 250→249,
  `graph_public_model_fields` 130→129. No number rose. The changed `parent_doors` `[numbers]` item keeps its date.
- **No hook or exception:** no new `cfg(test)` re-export, no `testing` hook, no `by_design` date and no `Exception
  approved:` in the diff. `zendo-test-support` is not changed.
- **Snapshots, Cargo.toml, docs/book, project-structure.toml:** none are in the diff.
- **Commits:** all 6 pass `.githooks/commit-msg`. The author and committer is the user. There is no attribution: the
  only match was "regenerated".

## Mutations (each reverted with `git checkout HEAD -- <literal path>`; the clone is clean after)

| # | mutation | expected | result |
| -- | -- | -- | -- |
| M1 | `tree_git_read.rs` `entry`: a doubled entry returns `Ok(None)` in place of the error | root `a_path_listed_twice_is_not_read` fails | FAIL at `tests/tree_worktrees/tree_git_base.rs:539` (`m12.log`) |
| M2 | `agent/api/cli.rs`: drop `--no-session-persistence` from the arguments | root `claude_p_answers_with_no_tools_and_no_settings` fails | FAIL at `tests/chat/claude_cli.rs:174`, naming the flag and the arguments the mock got (`m12.log`) |
| M3 | `tree_git_read.rs` `file_in`: a link returns `Ok(None)` in place of "a link at the base" | root `a_link_at_the_base_is_not_read` fails | FAIL at `tree_git_base.rs:560`, "link.md" (`m3.log`) |

## Evidence

- Full check on `a08c52f9` (`CARGO_INCREMENTAL=0`, `crit-r1e2-logs/full.log`): clippy `--all-targets -D warnings` OK;
  nextest 5681 run, 5681 passed, 14 skipped; `cargo test --doc` OK; `fmt --check` (1.100.1) OK;
  `.githooks/baseline-check.sh --base 172b1108` OK; `ALL OK`.
- No test failed and then passed on a rerun. No machine fault was seen.
