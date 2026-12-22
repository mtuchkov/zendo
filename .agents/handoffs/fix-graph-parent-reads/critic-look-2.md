# Critic review: #301 group `look`, round 2

Reviewer: a critic with a fresh context that did not write the fixes. Read-only review of
88b46938 on `refactor/group-look` against F1, F2 and F5 of `critic-look-1.md`; no cargo run.

## Verdict

**Accept.** F1, F2 and F5 are fixed right. The commit changes nothing else, and I found no new
defect.

## Checks

| # | Fixed | Evidence |
|---|-------|----------|
| F1 | yes | `look.rs` `fonts_msg` now has one arm for each variant of `fonts::Cmd`: `Do(ask @ fonts::Cmd::Look { .. })` → `Cmd::Look` and `Do(ask @ fonts::Cmd::Set { .. })` → `Cmd::Set`. The catch-all `Do(ask)` is gone. `fonts::Cmd` has only `Look` and `Set` (`fonts.rs:91-105`), so the match covers every case. Rust checks exhaustiveness through nested patterns, so a new `fonts::Cmd` variant makes the `Do(..)` patterns non-exhaustive, and the code does not compile until someone gives the variant a kind. Behavior is the same: `Look` was the catch-all before. |
| F2 | yes | `esc_or_font_in_the_open_font_list_closes_only_the_list` starts from `fonts_open()` (picker open, list open) and sends `Msg::key(true, None, false)` (esc → `picker::Key::Cancel`) and `key(Some(ThemeAct::Font))` (→ `picker::Key::Font`). Both become `fonts::Key::Close`. `FontTip::key` on an open list sets `list = None` and returns `[]`, not `Unused`, so `Act` does not reach the picker. The test asserts outs `[]`, empty `items`, `open()` true, and theme 0. It would fail if the group sent the key to the picker. **esc to the picker:** `Act(Cancel)` closes the picker (`open()` false), and the list stays open (`items` not empty). **font to the picker:** `act` returns `Out::Font` → `fonts::Msg::Open`, so the list stays open (`items` not empty). The test also fails if the group sent the key to both children, and if `font_key` mapped `Cancel`/`Font` to `Other`, because the list then stays open. The test names COMP-8, FONT-36 and PANES-48. |
| F5 | yes | The `writes.rs:487` fixture now reads `modes::look_msg(app, cmds, look::Msg::open())`. This is parser input for the writes check, and the form it tests (a call in a step) is unchanged. `grep` finds no `picker_msg` left outside `src/core/look.rs`, where it is the group's own private method. |

## New findings

| # | Location | Severity | Problem | Suggested fix | Outcome |
|---|----------|----------|---------|---------------|---------|
| N1 | `src/core/look_tests.rs`, new test | info | `look.view().theme == 0` is a weak check. The theme is 0 when the test starts, and `Cancel` puts back `before` (also 0), so this assertion alone does not show a wrong route. The `open()` and `items` assertions already catch every wrong route, so the test does what F2 asked. | None. | no change needed |
