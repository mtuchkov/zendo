# Critic review: S6 documents pillar, pass 4 (branch s6-docs4, 1fef107a..d4e8cac6)

The clone is `/data0/tmp-s4/critic-s6-docs4/src`. It is clean at d4e8cac6, and the target is deleted. The logs and
scripts are in `/data0/tmp-s4/critic-s6-docs4/{logs,scripts}`.

## Checks

| Check | Result |
|---|---|
| `cargo clippy --workspace --all-targets -- -D warnings` | pass |
| `cargo nextest run --workspace` | pass: 5546 passed, 14 skipped |
| `cargo test --doc --workspace` | pass |
| `.githooks/baseline-check.sh --base 1fef107a` | pass. core_cross 433→426, decisions_outside_owner 235→234, root_fan_out 38→36. No other key changes |
| `.githooks/commit-msg` on all 7 messages | pass. The author is the user, and no message has AI attribution |
| `git diff --stat 1fef107a..HEAD -- tests/snapshots` | empty |
| Interface (`pub use` names in `docs/mod.rs`, plus `Docs`) | 38 → 25, as claimed. Gone: `Tabs`, `SessionMsg`, `WhoseMsg`, `TabsOut`, `WorkOut`, `FindOut`, `FindMode`, `Float`, and the five `Large*` names |
| `pillars.md` | `status: "draft"`. The word count is below 1,000 by the rule of `doc_limits.rs`, which passes. No attribution. The added paragraph is design, not progress |
| New `cfg(test)` re-export, door, or `testing` use | none, apart from `Docs::with_large_margin` (item 3). New `#[cfg(test)]` only narrows four methods that only unit tests call (`estimated_bytes`, `drops`, `memory`, `LargeDocs::get`). The new `pub fn` reads give plain values or `&LastDoc` (base data), never a model |

## Behaviour (check 1)

- **Tab choice (1b2d6090).** `Docs::tab_shown` does what `sync_active_tab` did: an optional `Open` when `own_tab` is set, the kept place of the active tab, `read_place` outside write mode, then `Sync`. The outs come in the same order. `tab_of_open` keeps the "another tab, not the active one" filter, then `Show(i)`, and adds `Out::TabAt(doc)` last. `keep_tabs` now runs before the root's `docs_said` of the other outs. That routing only pushes commands, so the order does not matter. `docs_said` ignores `TabAt`, as it ignored `Tabs`.
- **Whose guard.** The old root checks (`follow_whose` and `whose_msg`: no tabs, no question) are now the guard in `route`. At the base, the only sender of `Whose` was that root path, so behaviour is the same. `follow_whose` now builds `question(app)` for a session with no tabs. That is pure work, and the group drops it.
- **Probe.** `tabs_change` clones the tabs of the session, or a default, and compares the result with `Changed`. This is the old probe, moved.
- **Large reads, moves and draws (3b24cca3).** `large_lines` is `counted()`, which is `lines()` filtered by "a scan ended after the open". The value is the same and the check is stricter. `drawn()` reads `large_draw` from the top of the view. That also checks the top of the view, which the old `rows_of(view)` did not.
- **Top-level outs (d39d605b).** `work_said` and `find_said` map each child variant 1:1, and no variant is lost. `Same` now gives no out; only `sync_active_tab` could see two tab outs, and it ignores them. The root's `find_said` and `work_said` fall back to `docs_said` for other variants, and `docs_said` sends exactly the same 11 and 9 variants back. So no out loops, but see F3.
- **FindMode (b4392e9e).** `step_in` and `mode_order` are verbatim, as free functions. `FindMode::step` had no caller.
- **Delta button (926ca058).** `work_view().next` is `next_base(base)`, the same as `base.next()`. `commit_of` and `next_base` are verbatim.

## F1 (check 2): the fetch guard's words in the runtime

`tree_git_base::fetch` refuses a name that `valid()` rejects, and formats `"{name} is not a branch"` itself. The core asks for a fetch only after `check` answers `Missing`, which means the name is valid, so the guard is defence in depth on a path the core does not reach. The guard itself, "do not run git fetch on such a name", is correct work for the runtime (FILES-99, "shall not run the fetch").

The words, though, are a presentation decision of the base window, now in two places, and nothing ties them together. `base_pick_tests` checks the exact words. `tree_git_base_tests` checks only `contains("not a branch")`. A change of the FILES-99 words in `base_pick::no_branch` would leave the runtime with the old words, and every test would still pass. The comment "the words are the words of the base window" states a coupling that no test holds.

Severity low: the path is unreachable in normal flow, and the effect is cosmetic. Fix: give the guard words of its own, with no promise to match the core (for example `refused to fetch {name}: not a valid branch name`), and drop the comment. Or, if the words must match, carry a typed reason in `Answer::Fetched` (an `Invalid` failure) and let `base_pick` map it with `no_branch`.

## Item 3: `large_top`, `large_unsaved`, `docs_with_large_margin`

These are not a breach. ADR 0049 (Tests) names `core::app::testing` behind the feature `testing`, turned on only by a dev-dependency, as the place for "a test helper for its types". The module header says it holds "what only a test reads of a part of the model, how it builds one". AGENTS.md has no stricter rule. The pass replaces four hooks that returned references to child models (`&LargeDocs`, `&Large`, `&View`) with two plain values and one builder. That narrows the reach.

It still reads past the pillar interface: `Docs::large()` and `Docs::large_view()` are `pub(in crate::core)` under `cfg(any(test, feature = "testing"))`. Two of them can go:
- `large_top`: the DOC-34 test text has no digits on purpose. Let the lines after 400 read, say, `fn gamma()`, and assert that the screen shows `gamma`. The view is then past the head with no hook.
- `large_unsaved`: assert an observable fact instead: `!large_saving() && !large_autosave_waits()`, or that a quit raises no warning or wait (`large_warning()` is `None` after `Msg::Quit`).
- `docs_with_large_margin` is a builder, and the ADR names builders. Keep it.

Severity: info or low (F2 below).

## Mutations (check 4): 18 runs, 18 killed

Each ran first on `-p zendo-core -p zendo-runtime`. The survivors ran again on the workspace. The tree was restored after each run and is clean.

| # | Mutation | Killed by |
|---|---|---|
| M1a tab choice | `tab_shown` ignores `own_tab` | `tabs_queries::a_shown_document_goes_into_the_active_tab` |
| M1b tab choice | `tab_of_open` never switches | `tabs_queries::the_tab_of_an_open_document_shows_at_its_place` |
| M2 probe | `tabs_change` always true | `tabs_queries::the_probe_of_a_change_keeps_the_tabs` |
| M3 large move | `LargeDocs::moved` asks no read | 10 tests, among them `range_read::a_rewritten_block_in_a_growing_file_ends` and `..._late_block_...` |
| M4 large draw | the draw starts one row low | 18 tests, among them 3 `range_read` tests |
| M5a find step | `step_in` swaps forward and back | 7 `find` tests |
| M5b find order | Symbols after All | 3 `find` tests |
| M6a F1 | `library_with_root` drops `HashFiles` | `cmd_tests` and `library_tests` |
| M6b F1 | `library_in_order` false | `cmd_tests`, `library_tests`, `exit::a_title_move_there_back_and_there_again_goes_to_the_runtime` |
| M6c F1 | `next_base` Main → Worktree | 3 `work` tests |
| M6d F1 | `commit_of` is the identity | `work::the_bases_of_the_delta_go_round` |
| M6e F1 | `no_branch` words changed | `base_pick::an_invalid_name_says_so_and_fetches_nothing` |
| M7 out | `NoChanges` → `SyncVisit` | `work::said_tests::the_changes_of_the_note_reach_the_chat_through_the_docs_group` |
| M8 out | `Left` → `FindShow` | survives core and runtime. Killed in the workspace by `code_navigation::the_list_closes_when_the_user_changes_the_session` |
| M9 delta button | `next = base` | 2 `work` tests |
| M10 went | `Went.gone` empty | survives core and runtime. Killed in the workspace by `history::a_gone_document_is_skipped` |
| M11 whose guard | guard off | `tabs_queries::the_colors_of_the_tabs_are_facts_of_the_group` |
| M12 TabAt place | row 0 | survives core and runtime. Killed in the workspace by `doc_tabs::the_tree_shows_the_tab_that_holds_the_document_at_its_place` |

Info: under M5a, `terminal::keys_change_the_screen_while_services_are_slow` also failed, at 32.1 s. That is unrelated to the mutation and close to its 30 s deadline. The pass-3 critic saw a similar terminal test at 30.2 s. It passed on the head. It is not investigated, and it may be a timing-dependent test.

## Range-read tests (check 5)

All limits are unchanged (`< 50`, `< 200`, `< limit`), and `run` still counts only the large commands.
- `failed() == None` became `draw.failed == ""`. These are equivalent, because the draw gives `unwrap_or_default`.
- `rows_of(view)` became `drawn(view.len())` against `lines_of(path, view)`. This is as strong, and it also checks the top of the view.
- `lines() == Some(n)` became `large_lines()`, which is stricter (it needs an ended scan).
- The cancel arm matches `Out::Cancel { task, ticket }` against `cmd.task()`, the same key as before. The other outs are now ignored with `_` and no longer listed one by one. This is harmless for the test.

M3 and M4 show that the new tests still fail on a broken move or draw.

## Findings

| # | Location | Severity | Rule | Finding | Suggested fix |
|---|---|---|---|---|---|
| F1 | `runtime/docs/tree_git_base.rs:103` | low | ADR 0028 (the core decides), drift | The FILES-99 words are copied into the runtime guard, and no test ties the two copies. The runtime test checks only a substring | Give the guard neutral words of its own and drop the "same words" comment, or carry a typed `Invalid` failure in `Answer::Fetched` that `base_pick` maps |
| F2 | `core/app/testing.rs` (`large_top`, `large_unsaved`), `docs/views.rs` (`large`, `large_view` under `testing`) | low | ADR 0049 allows it; S6 aim (no look inside) | Two test reads still reach the child state of `Docs` through `testing` | `large_top`: digit-free markers in the DOC-34 text, asserted on the screen. `large_unsaved`: `!large_saving() && !large_autosave_waits()`, or a quit with no warning. Keep `docs_with_large_margin` |
| F3 | `app/find.rs` `find_said`, `app/work.rs` `work_said`, `app/write.rs` `edit` | low | robustness | The exhaustive matches became `out => docs_said(..)` wildcards. `docs_said` sends a fixed list of variants back to `find_said` and `work_said`. If a variant is added to that list and forgotten in the callee, the two functions recurse until the stack overflows, and the compiler no longer flags it | Have `docs_said` call the root helpers with the child-shaped values, or keep the callee matches exhaustive with an `unreachable!`-free split, for example `docs::Out::find(self) -> Option<FindSaid>` |
| F4 | `docs/zendo/internals/pillars.md:29` | info | Documentation authority | The paragraph says "(User, 2026-12-25)", but the `note` has no revision entry for it, and the backticked names mix modules with fields of `Docs` (`notes_given` is a counter; `writer`, `load_before` and `moving` are fields) | Confirm that the user made this decision (otherwise mark it `Design`), add a revision line to `note`, and name the parts as parts, not as code identifiers |
| F5 | `zendo-base/src/core/shared/find_mode.rs` `FindMode::ALL` | info | PILLAR-6 | The `tab` order without Symbols stays in base, while `mode_order` (the order with Symbols) moved to the pillar. Half of the order now lives in each place | Move `ALL` beside `mode_order`, or record it as the canonical list of the modes (data), not as an order |

Pass-3 F3 (the "what is left" list missing from the handoff plan) is not part of this pass, and I did not re-check it. As before, no commit bumps the version (stack note).

## Verdict per commit

| Commit | Verdict |
|---|---|
| 1b2d6090 tabs decided in the group | accept. Behaviour is the same; M1a, M1b, M2 and M11 are killed |
| 3b24cca3 range reads through the group | accept. The asserts are as strong or stronger, and M3 and M4 are killed (F2 low) |
| 926ca058 F1: decisions back from base | accept, with F1 low for the copied words in the runtime guard |
| f9c51675 F2: Paste branch test | accept. Keeping `FieldMsg` for the graph metric is a reasonable cost, and the arm is now covered |
| d39d605b child outs as group variants | accept. The mapping is 1:1, and M7, M8 and M10 are killed (F3 low) |
| b4392e9e FindMode to base, Float closed | accept. M5a and M5b are killed (F5 info) |
| d4e8cac6 pillars.md groups | accept. It stays a draft (F4 info) |

Overall: no regression, all checks are green, and every mutation is killed. Pass-3 F1 is closed, with one small residue (F1). Pass-3 F2 is answered. The findings are low or info.
