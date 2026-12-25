# Critic review: S6 documents pillar, pass 5 (branch s6-docs5, d4e8cac6..14b11806)

The clone is `/data0/tmp-s4/critic-s6-docs5/src`. It is clean at 14b11806, and the targets are deleted. The logs and
scripts are in `/data0/tmp-s4/critic-s6-docs5/{logs,scripts}`.

## Checks

| Check | Result |
|---|---|
| `cargo clippy --workspace --all-targets -- -D warnings` | pass |
| `cargo nextest run --workspace` | pass: 5556 passed, 14 skipped |
| `cargo test --doc --workspace` | pass |
| `.githooks/baseline-check.sh --base d4e8cac6` | pass. core_cross 426→418 and decisions_outside_owner 234→233, as claimed. No other key moves |
| `.githooks/commit-msg` on all 6 messages | pass. The author is the user. No message has AI attribution. No commit bumps the version (stack note, as before) |
| `git diff --stat d4e8cac6..HEAD -- tests/snapshots` | empty |
| Interface (`pub use` in `docs/mod.rs`, plus `Docs`) | 25 → 24. Only `Follow` is gone, and it is now in base `shared::file_op` |
| `pillars.md` | `status: "draft"`, revision 5, with a note line. The `doc_limits` word count is **exactly 1,000** (it was 998), so the file is at the limit. The text is design, with no progress words. `date` is still 2026-12-23 |
| Door or `testing` hook | No new one. `app::testing` loses `large_top` and `large_unsaved`. `Docs::large`, `large_view` and `LargeDocs::shown` narrow to `cfg(test)`. The new pub-field types are message payloads (`storage::Loaded`) or base values (`QuestionView`, `Kept`). `graph_public_model_fields` does not change |

## Behaviour against the base (check 1)

I compared each old function with its new form, line by line.

- **Save.** The old `loads::save` is now split into `Msg::Save` → `Out::Base{names}` → `save_on` (the library's `known`, `waiting_load`) → `Msg::SaveOn` → `Storage::save`. Several things are unchanged:
  - The name logic (`save_target`, `save_names`) is verbatim, and it runs twice on the same move state.
  - The base lookup order is unchanged: named, then `source_of`, then `in_folder`.
  - The writes order is unchanged: `new_again`, then `Ask`, then the held check, then `load_before.asked`, then `held_over` (hold) or `write`.

  The library `HasText` and the editor `Rebase` now come after the writes `Ask`/`Send` and not between them. They touch other models, so the order does not matter. `waiting_load` is read before `HasText` instead of after it, and `has_text` does not touch the ticket. In the held case, the docs-level effects of the conflict outs still see the library and editor after `HasText`/`Rebase`, because they come later in the out vector.
- **Write answers.** Each case behaves as in the base:
  - `Written Err`: the writes outs come first, then `NotWritten`.
  - `Ended`/`Resend`: verbatim.
  - `Placed`/`Waits` → `told`, and `BackupWaits` → `Look`.
  - `Written Ok` with a load from before: reload, then the news. See F1 for how it gets there.
  - The editor outs that `give_editor` now drops are always empty for these messages: `Rebase`, `External`, `Take` and `NotWritten` all go through `life`, which gives no out.
- **Outside change.** `Meets` → `KeepBoth{chosen:false}` → `keep_both` reads `disk` from the library. This is the same as the old `keep_both(..., false)`. On merge, the same steps run, and the writes `Send` now comes before the editor `External` and the library `HasText`, which are independent of it.
- **Backup choice.** `chosen`, `no_text_chosen`, `write_on`, `apart`, `went`, `hold` and `keep` are the same steps, and the root outs come in the same order:
  - Reload outs, then `Flash`.
  - Take, then `write_on`, then `Flash`.
  - `KeepBoth`, then `Flash`.

  `typed` (`writer.unsaved_of`) is now read when `Out::Chose` is handled. That is after the earlier outs of the same update, as before. `Writes::onto` is a thin wrapper for `merge3::merge3`, and `Writes::meets` for `merge3::meet`. `loaded_into_editors` filters by `settled` before any keep, as before. `disk` and `unsaved` are read up front, and no keep in the loop changes them.
- **Quit.** `Retry` → `Out::Retry` → `loads::save` (the full save path), then `Quit` → `Stays(words)` → `[Flash(words), Stays]`. The order and the moment the warning is read are as in the base.
- **Moves.** The steps match the base:
  - `Asked`/`Back` bookkeeping, then `writes_back`, then `send_back` (rename, then `HeldWrite` → `Out::Cmd(Docs(Writes))`).
  - `Followed`: `release`, then `writes_after` (sent), then `answered`, then the rename. The root order is load outs, then moves, then held writes, as before.
  - `Moved`/`MovedOutside`: rebase, then rename, then the editors and the visit.

  The only change is that the writes rename now comes before the editor `Moved`, which is independent.
- **Loads.** `seen_failed` → `Msg::Saw{there = notes ∪ busy, gone}` gives the same marks. The load `extra` uses `unsaved_paths()`.
- **Base window words (F1).** The runtime gives `Unfetched::Invalid` and no words. `base_pick` maps it with `no_branch`, so there is one copy of the words. The new unit test pins the exact text.
- **Large view (F2).** The DOC-34 file is 401 alpha lines, then gamma lines. "No `fn alpha()` on screen and `fn gamma()` shown" is equivalent to the old `top > 400`. The save test now asks `!large_saving && !large_autosave_waits && large_warning().is_none()`. The warning check means something here: the esc after the edit would set `warned` if edits were in no file. The file-bytes assert before it stays.
- **Find modes (F5).** `mode::TEXT` is the old `ALL`, verbatim. `WITH` and `TEXT` both live in the find panel. `find_rules.rs` uses the index of `[Notes, Docs, Code]`, which gives the same indices.
- **F3.** `docs_said` maps each find and work out to `docs_told::{Find, Work}`. The callees match those exhaustively, with no fallback. `app/write.rs` `edit` still falls back to `docs_said`, but `docs_said` never calls `edit`, so there is no loop.

## COMP-2 and the test facts (checks 2, 3)

- `storage/` names no sibling: no `library`, `editor`, `Writer`, `large`, `tabs`, `work`, `tree`, `find`, `app` or `Docs`. The facts of the library and the editors come only in `Msg::{SaveOn, Keep, Chosen, Loaded, News.waiting, Saw}`. Its requests go out only as `Out::{HasText, Rebase, External, Take, NotWritten, Reload, Base, KeepBoth, Chose, Old}`.
- The `#[cfg(test)]` storage facts (`write_waits`, `unsaved_marks`, `unsaved_texts`, `sent_of`, `loads_empty`, `loads_of`, `log_at`) are `pub(in crate::core::docs)`. Only `docs/mod_tests.rs` calls them, 12 calls. (The `sent_of` in `writes/ends.rs` is `Writes::sent_of`, a different method.) Nothing outside the pillar calls them. Under AGENTS.md this is acceptable: they are test-only reads by the parent group's own unit tests, return plain values, and are no door. Some docs tests still call `d.storage.update(...)` directly, as they called `d.writes.update` before. That is not a regression.

## Mutations (check 4): 16 runs, 16 killed

Each mutation ran first on `-p zendo-core`. The survivors ran again on the workspace. The tree was restored after each run and is clean.

| # | Mutation | Killed by |
|---|---|---|
| M1 save | a held move: the save keeps `path`, not `last` (B4B-172) | `files_apply::a_second_move_while_the_first_waits_keeps_the_base` |
| M2 write answer | `Old`: no reload before the news | 6 `files_apply` load tests, by **stack overflow** (see F1) |
| M3 write answer | a failed write gives no `NotWritten` | `storage::a_failed_write_is_not_saved_...`, `docs::the_news_of_the_writes_go_to_the_writes` |
| M13 write answer | WRITE-31 guard off | 6 `files_apply` tests, `storage::a_write_asked_while_a_load_waits_makes_it_old` |
| M4 backup choice | `typed = None` in `Chose` | survives core. Killed in the workspace by `write_conflicts::words_not_saved_yet_stay_at_a_choice` and `words_typed_on_a_recovered_file_stay_at_a_choice` |
| M12 backup choice | a choice with no text does not reload | `backups::every_load_looks_at_the_files_of_failed_writes` (the news-driven test) |
| M10 backup went | `went` does not reload | the same news-driven test |
| M5 quit | a text in no file never stays | `quit::a_text_in_no_file_keeps_the_quit_once`, `backups::a_failed_command_..._after_a_quit_stayed` |
| M14 quit | `Stays` before `Flash` | `quit::a_text_in_no_file_keeps_the_quit_once` |
| M15 quit | a failed text gets no retry | `quit::a_quit_writes_each_failed_text_again`, and 2 more |
| M6 move | a done move releases no held move | `files_apply::a_second_move_goes_when_the_first_is_done` |
| M16 move | `Back` does not send the held writes back | survives core. Killed in the workspace by 5 `runtime::platform::exit` tests |
| M7 load | the newest load gives no `External` | `storage::the_newest_load_goes_into_the_editors_or_keeps_both` |
| M11 outside merge | the library does not take the merged text | **survives the workspace**. The same mutation on the base (`editor_feed.rs`) also survives the workspace, so the gap is older than this pass (F3) |
| M8 F1 | `Invalid` gets other words | `base_pick::a_refused_fetch_says_that_the_name_is_not_a_branch` |
| M9 F5 | `TEXT` swaps Notes and Docs | 17 `find` tests |

## Tests (check 5)

- **`core_update.rs`.** Only the path of the exempt `Loads` item changes. The reason text is the same, and no exemption is added.
- **`every_load_looks_at_the_files_of_failed_writes`.** The test now drives `backup_look` + `News::Found::None` (→ `went`), and `Found::Both` → `Found::Chosen(File)` with the file `Missing` (→ `no_text_chosen`). It no longer calls private methods. M10 and M12 show that it still fails on each reload path, so it is no weaker and covers more.
- **`quit_tests`.** `unsaved().count()` became `writes_failed().len()`, a public fact with the same meaning here.
- **`each_write_is_built_in_one_place`.** The test now counts `storage/saves.rs` = 1 and `loads.rs` = 0. Like before, it checks a fixed list of files (see F5).

## Findings

| # | Location | Severity | Rule | Finding | Suggested fix |
|---|---|---|---|---|---|
| F1 | `docs/storage_feed.rs` `Said::Old` → `loads::writes_news` → `Storage::news` | low | robustness (the pass-4 F3 family) | After the reload, the news goes back through `Storage::news`, which checks the WRITE-31 guard again with the new `waiting_load`. The loop ends only because `library::reload` always starts a new ticket. That rule lives in another component, and nothing states it. M2 (no reload) gave a stack overflow, not a failed assert. The base gave the news straight to the writes (`Msg::Writes(News)`) with no second check | After the reload, give `storage::Msg::Writes(writes::Msg::News(news))`, the base path. Or mark the news as already checked |
| F2 | `docs/storage_feed.rs` `to_root` | info | robustness | It ends with `_ => Vec::new()`. A new `storage::Out` that both `storage_said` and `to_root` forget is dropped silently, and the compiler does not flag it | List the 13 variants that `storage_said` takes in one arm, with no wildcard |
| F3 | outside merge, `Out::HasText` in `Storage::outside` | info | test gap | No test sees whether the library takes the merged text (M11). The same gap is on the base | Add a unit test: after `News::Outside` merges, the outs hold `HasText` with the merged text, or the library body of the doc is the merged text |
| F4 | `docs/zendo/internals/pillars.md` | info | doc limits | The word count is exactly 1,000 (`doc_limits` rule), so the next added word fails the test. The `date` is still 2026-12-23 at revision 5 | Trim a few words. Update `date` if the project uses it for revisions |
| F5 | `docs/mod_tests.rs` `each_write_is_built_in_one_place` | info | test scope | The fixed list does not include `storage_feed.rs`, which maps `storage::Out::Write` to `docs::Out::Write`, or the other storage files. The base had the same kind of gap | Scan every file under `src/core` for `Out::Write(` building, or state the list's scope in the comment |

## Verdict per commit

| Commit | Verdict |
|---|---|
| bf5640b1 storage group | accept. Behaviour and root order are the same, COMP-2 holds, and 13 storage mutations are killed. F1 is low, F2, F3 and F5 are info |
| b5e9e555 F1 `Unfetched` | accept. One copy of the words, and M8 is killed |
| 3ecd61fc F2 large view | accept. The screen assert is equivalent to `top > 400`, and the two `testing` reads are gone |
| 1e8b273d F3 typed takers | accept. Exhaustive matches, and no out goes back to the router |
| c73f7a07 F4 pillars | accept. Draft, design wording, revision noted (F4 info: at the 1,000-word limit) |
| 14b11806 F5 mode order | accept. `TEXT` is verbatim, both orders are in the panel, and M9 is killed |

Overall: no regression found, all checks are green, and all 16 mutations are killed (M11 is an older gap). Pass-4 F1–F5 are closed. The new findings are one low and four info.
