# Critic of R1 part B (plan part 4, component shapes): `ea0dce40..00544380`

Clone `/data0/tmp-s4/s6/crit-r1b` at `00544380` (read-only review, no commit). Logs:
`/data0/tmp-s4/s6/crit-r1b-logs/`. Mutation runner: `/data0/tmp-s4/s6/crit-r1b-tools/mut.sh`.

## Verdict

**Changes requested: one finding of severity high (F1), three low (F2-F4), one note (F5).**
The 13 new views are real: a parent view or a draw calls each one, each gives what the draws read
before, and the snapshots are unchanged. No view is folded or renamed only to dodge the key. But one
of the 9 kept components, `key_seq`, is **drawn**: the status bar reads its facts through a root
query. Its item can go by a real view (8, not 9). The full check is green, and no baseline number
rose.

## Findings

| # | Location | Severity | Rule | Finding | Suggested fix | Outcome |
| -- | -- | -- | -- | -- | -- | -- |
| F1 | `crates/zendo-core/src/core/screen/key_seq.rs:89` `KeySeq::follows`; `app/input.rs:22` `seq_follows`; `ui/status_seq.rs:13`, called by `ui/status_keys.rs:79` | high | D-R1-3, plan part 4 ("a component whose facts reach no draw keeps its item"); the report's "key_seq: nothing drawn" is false | The status bar draws the SEQUENCE badge from `KeySeq::follows`: the first key that waits and the keys that can follow it. The doc comment of `follows` says so itself: "The status bar shows them (NAV-19)". So a draw reads `key_seq` facts through the root query `input::seq_follows`. The message of 00544380 ("the sequences of keys decide where a key goes") and the report's line for the 9 are wrong for this one. | Test first, then `KeySeq::view(&self, keys, pane, served) -> <record>` replaces `follows`. The record cannot be an `Option` (NO_VIEW), so use for example `SeqView { waits: Option<(Key, Vec<(Key, &'static str)>)> }` or `{ first, follows }`. `seq_follows` reads the record, and the status-bar draw reads it unchanged. This follows the D-RB2 precedent (`Hold::held` became `Hold::view` because a draw reads it), so it is no rename to dodge the key. The count becomes 22 → 8. Update the message of 4.6, the report and the plan line. | open |
| F2 | `crates/zendo-base/src/core/shared/agent/tab.rs` `SidesView::shown`; `agent/sessions/reads.rs:171` `side_shown` | low | plan §3 (a view part that no draw reads); D-R1-3 | No production code reads `SidesView.shown`. The draw (`ui/side_tabs`) gets the same fact through the parallel query `Sessions::side_shown` → `SideChats::shown`. Mutation m5 (`shown: None`) is caught only by the new unit test. The view carries a field that is dead in production while the draw keeps the old path. | `side_shown` reads `self.sides.view(s).shown`, so the draw goes through the view. Or drop the field. | open |
| F3 | `crates/zendo-base/src/core/shared/other.rs` `PeekView` (doc and field `ends`); `navigation/library/peek.rs` `Peek::view` | low | D-RB1 consistency | The doc says "what the screen draws of a held key: … when the key counts as up". But the only reader of `peek_ends` is the wake (`app/wake.rs:177` via `version::peek_ends_at`). Under D-RB1 a wake fact is "not drawn", and that same reading is why `recaps` (`auto_at`) and `names` (`next_at`) keep their items. The rule is applied one way here and the other way there. | Correct the doc. Record in D-RB1 that a field the parent's existing record (`library::View`, read by the root and the screen) already carried stays in the child's view. Or keep `ends` out of `PeekView` and give the library its own private read. | open |
| F4 | `crates/zendo-core/src/core/media/attention.rs:33` `Attention::sound`; report D-RB5 | low | no `testing` hook or door (common.md); D-RB5 | Production now reads `view().sound` only, so `sound()` is a public query that only tests read. D-RB5 names only `runtime/platform/perform_tests.rs` (a P1 path). Other readers are not P1 paths and could switch now: `tests/sessions_term/attention.rs:440,463`, `tests/cli_ops/user_config.rs:45,60,136`, `media/attention_tests.rs:19,25`. It does not change state, so it is no door. | Move the readers that are not P1 paths to `view().sound` now. Record in the plan line that `sound()` goes when P1 has landed (perform_tests). | open |
| F5 | `agent/background_work.rs:175-235` (`writes_recap_of`, `reads_for_review`, `review_of`) | note | "decisions live with their data" (TEA middle way) | 4.4 moved the per-file filters (`== Some(rel)`, `r.rel == rel`) from `Jobs` into the parent facade, over the child's view fields. These are read filters, not state decisions, and `graph_decisions_outside_owner` is unchanged. Mutation m2 is caught by `reads_tests`. The blink queries of `Sound` (`since`, `fork_since`, `forks_since`, `blinking`) also stay as parent queries over `attention.view()`, not as a parent view. This is acceptable under D-RB3/D-RB6. | none | no change needed |

## The 9 kept components

| Component | Readers of its facts (traced) | Judgment |
| -- | -- | -- |
| `comments` (`codenav/nav/comments.rs`) | Only `update`, with no query. `Out::Give` sends the lines to the document (FILES-119), and the draws read the document. | Agree: no draw reads it. |
| `link_open` (`docs/navigation/link_open.rs`) | Only `update` (called from `picks.rs:55`). Results go out as outs. | Agree. |
| `images` (`agent/conversation/images.rs`) | Only `update`. The single query is `#[cfg(test)] pub fn idle`. Names reach the chips through outs. | Agree. (`idle` is an old test-only query, not from this change.) |
| `meta` (`background_work/meta.rs`) | `update`. `waits` is `#[cfg(test)]`. The free functions build prompts. | Agree. |
| `recaps` (`background_work/recaps.rs`) | `reads` → `Jobs::has_no_job`/`takes_job` (decision). `auto_at` → `recap_at` → `app/work_recap.rs:79` → `wake.rs:180` (wake). `waits` is used only inside its own `update`. The draws read `writes_recap_of`, which comes from `jobs`, not `recaps`. | Agree. |
| `titles` (`background_work/titles.rs`) | `waits`/`live` → `app/work_title.rs::wants_title` → `work_recap.rs:95` (should the agent run). `keeps_name` → decisions and root tests (`tests/editor/note_to_spec.rs`). No match in `ui/`. | Agree. |
| `names` (`agent/sessions/names.rs`) | `asked_size` → `name_asked` (settle, tests). `next_at` → `app/work_names.rs:69` (wake). | Agree. |
| `codex_trust` (`machine/codex_trust.rs`) | `asking`/`asking_recipe` → `app/overlays.rs:149-150` `open_now` → overlay stack in `step.rs:50,72`. `ui/codex_trust.rs` draws constant text plus keymap labels, and `ui/layers.rs:89` `recipe_question` ignores `app`. | Agree: the screen reads the stack, not the component. |
| `key_seq` (`screen/key_seq.rs`) | `follows` → `input::seq_follows` → `ui/status_seq.rs::sequence` → status bar (`status_keys.rs:79`). | **Disagree: drawn (F1).** |

Are all 9 real components? Yes. Each one has state, a `Msg` enum and an `update` (`key_seq` returns a
`Seq` value in place of outs). So the key's member list is correct under COMP-1. Whether a component
with nothing to draw should need a view at all is a rule question for the user's final review, which
plan §6 already holds. There is no finding against the check.

## The new views (each checked)

- **hover, occ:** `Nav::view` composes them, and `CodeNav::view` gives them to the screen.
- **peek:** `Library::view` composes it. `on` is read by `ui/layout.rs:216` and by root decisions; `ends` is read only by the wake (F3).
- **whose:** `ui/tab_row.rs:111` → `colors::whose` → `docs.tab_whose` → `Classes::view().of` (D-RB6: a grandparent query composes it, not the parent's view).
- **composer and chat_input:** `ChatPane::view` composes `Composer::view`; `Inputs::view` → `query::agent.input_view` → draw. The old getter `Composer::view() -> Option<&ChipView>` is now `chip_view`; it was never a view by the check.
- **hold:** `Hold::view` (was `held`) is read by `ui/screen.rs:56` (layout), `hold_line` (`stopped`) and `transcript_holds` (`n`).
- **reviews and jobs:** `Jobs::view` composes `Reviews::view`. The draws `ui/review.rs`, `ui/read_head.rs:31` and `ui/tree.rs:52` read them through the facade.
- **board_link:** `board_holds` → slot buttons and tabs.
- **side_chats:** `side_tabs` → tab row (F2).
- **attention:** `Sound::view` composes `sound`; blinks go through `Sound` queries.
- **tips:** `ui/tips.rs` and `ui/status.rs` read it.

No view is a getter that nothing calls. No view is named only to dodge the key, apart from the open
point in F1, which goes the other way: there, a component that is drawn was left without a view.

The other checks:

- `Attention::sound` is kept: not a door (it does not change state). See F4.
- No `testing` hook, `cfg(test)` re-export, exception, `by_design` date or `Exception approved:` line was added. The `testing::now()` hits in the diff are all in `*_tests.rs`.
- No version bump, no `docs/book` change, no snapshot change, no change to a P1 path.
- `.githooks/commit-msg` passes for all 6 messages, and there is no attribution.
- D-RB3 and D-RB4 (records in base, chosen so that no number rises) are sound.
- D-RB2 is sound, and it is the precedent for F1.

## Mutations (each reverted with `git checkout HEAD -- <literal path>`; tree clean after each)

| # | File, change | Tests run | Result |
| -- | -- | -- | -- |
| m1 | `codenav/nav/occ.rs`: `Occ::view` ignores the text (drop the `text == Some(..)` guard) | `-p zendo-core occ` | **killed** by 2 tests: `the_view_gives_the_marks_of_the_text_of_the_note_pane`, `the_marks_show_only_in_the_text_that_they_came_for` |
| m2 | `agent/background_work.rs`: `review_of` drops `filter(r.rel == rel)` (the filter that moved to the parent) | `-p zendo-core agent` | **killed** by 1 test: `the_group_tells_the_review_that_it_reads_and_shows` |
| m3 | `shared/attention_view.rs`: `blinking` ignores the forks | `-p zendo-core -p zendo-base attention` | **killed** by 2 tests: `a_fork_blinks_through_the_slot_of_its_parent`, `a_closed_fork_ends_its_blink` |
| m4 | `screen/tips.rs`: `status: TIPS[0]` | `-p zendo-core -p zendo tips` | survived, but it is an **equivalent mutant**: `TIPS` has one entry |
| m4b | `screen/tips.rs`: `off: false` | same | **killed** by 2 tests: unit `the_view_gives_the_option_and_the_tip_of_the_status_bar` and flow `tips::the_tip_menu_follows_the_music_question` |
| m5 | `sessions/side_chats.rs`: `SidesView.shown: None` | `-p zendo-core side_chats` | killed, but only by the new unit test, because production does not read the field (F2) |

Side note, from before this change: the `forks_since` tests have only one fork per parent, so a
`min` → `max` change would survive. It was not run.

## Evidence

- Full check on `00544380` (`CARGO_INCREMENTAL=0`, target `/data0/tmp-s4/s6/crit-r1b-target`), RC 0:
  - clippy `--all-targets -D warnings` clean (`clippy.log`);
  - nextest `--no-fail-fast`: 5664 run, 5664 passed, 14 skipped (`nextest.log`), the same count as the implementer's c6;
  - `cargo test --doc` ok (`doc.log`);
  - `cargo +1.100.1 fmt --all -- --check` clean (`fmt.log`).
- `.githooks/baseline-check.sh --base fd6a6e6b`: all five baselines are at or below the base (`baseline.log`). `graph_core_cross_edges` went 250 → 246 and `tea_components_without_shape` 22 → 9. `tests/app-graph.md` lists the 9 members.
- No test failed and no binary crashed during the check or the mutations.
