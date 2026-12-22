# Critic review: #301 group `look`, round 1

Reviewer: a critic with a fresh context that did not write the change. Read-only review of
83754414 and d400cf11 on `refactor/group-look`; no cargo run.

## Verdict

**Accept, with two low findings to fix (F1, F2).** The group is a real component. It moves each
internal edge of the proposal without a change of behavior. Its `Cmd` and its view are real
design, not a way around the keys. The defect that d400cf11 fixes is real, and the fix is right.
F3 to F6 need no change.

## Checks

1. **Real component, the root names no grandchild (COMP-1, COMP-2, COMP-5, MODEL-2/3).**
   - `Look { picker, fonts }` holds data only, and only `update` changes it.
   - `look::Msg` wraps the two child messages. Its constructors (`open`, `close`, `show`, `key`,
     `click`, `place`) build every message of the root.
   - `grep` of `src/core/app` and `src/core/ui` finds no `picker::`, `fonts::`, `ThemePicker` or
     `FontTip`. Only the runtime still names `fonts::Cmd`/`fonts::SafeCmd` (`perform_fonts.rs`,
     `terminal_effects.rs`), as it names `attention::SafeCmd::Ring` for the sound group.
   - The group matches row 2 of "Proposal of the groups" in #301.
2. **The moved edges, behavior unchanged (COMP-7, COMP-8).** I compared the old
   `modes::react`/`app/fonts.rs` with `Look::picker_msg`/`fonts_msg`, arm by arm:
   - `Opened` → `fonts::Msg::Look` (FONT-34).
   - `Font` → `Open` (FONT-36).
   - `PickFont` → `Pick`; when the list is closed, the click is `Held` (PANES-15).
   - `Offer` → `Key(font_key)`, else `picker::Msg::Act` (PANES-48).
   - `Keep`, `Unused` and `Pass` (KEYMAP-3) go out unchanged.

   The old code dropped the route of `Act`. The new code passes on the outs of `Act`, but
   `picker::act` gives only `Font` or `Keep` (`picker.rs:132-142`), so the route stays the same.
   `fonts_msg` returns `None` and drops the other outs only when `Unused` is among them, and
   `FontTip::update` gives `Unused` only alone. So no command or flash is lost. The `Show` of
   `state_loaded` gives no outs, as before.

   **The view on screen.** `fonts::Shown { items: Vec<String>, selected: self.list }` and the loop
   in `ui/overlays.rs:81-85` (`Some(i) == shown.selected`) draw the same rows as the old
   `Item { selected: Some(i) == self.list }`. The view is the same by the code. The snapshot does
   not prove it: `themes.frames` shows only the tip, and no screen test checks the `›` row (F3).
3. **The two `Cmd` variants and the plain-data view (§11).**
   - `look::Cmd::{Look, Set}` gives the parent the kind of each command: a read, or a write that
     keeps its order. The root used to tell them apart by `fonts::Cmd::Set`, a grandchild variant.
     It now matches its own child's variants, the same pattern as `docs::Cmd::Writes(_)` and
     `agent::Cmd::Board(_)` in `cmd_order.rs`. No read is hidden from the graph, so this is
     design. Weakness: the kind comes from a catch-all arm (F1).
   - The plain-data view: by §11, step 4, the view gives "only what the screen draws, as plain
     data". The root reads `Vec<String>` and `Option<usize>` of its child's own type `look::Fonts`.
     No borrow, trait or grandchild type remains, and two selected rows are no longer possible.
     This is a real simplification, not a hidden edge.
4. **d400cf11.** The defect is real. `answers_of_the_runtime` reads `Msg::<name>` from the runtime
   sources. The runtime builds the sound answers only with `Msg::sound`
   (`driver_msgs.rs:109,121`, `terminal_start.rs:81`, `sink.rs:66`), and `built` did not map
   `sound`. So `Sound` matched only through the doc comment `sink.rs:33`
   (`Ok(Msg::Sound(sound::...))`). The added `"sound" => "Sound"` is the right fix, in the form of
   the other groups. It is in a commit of its own that names the defect and its cause (AGENTS.md
   "Defects").
5. **Limits, tests, attribution.**
   - `look.rs` 259 lines, `modes.rs` 78; the longest function, `picker_msg`, has 18 lines.
   - `look_tests.rs` is COMP-4: model, message, and the outs and the model of the group only. The
     tests would fail without the routing of the group:
     - without `Opened` → `Look`, the `Ask` of `opened()` is missing;
     - without the `Act` fallback, the theme in `the_key_that_the_font_list_leaves...` stays 0;
     - without `PickFont` → `Pick`, the `set(..)` of `a_click_on_a_font...` is missing;
     - without `Offer` → font list first, `the_open_font_list_takes...` moves the theme.
   - The tests name the requirements. No test covers esc while the font list is open (F2).
   - The two commits have no AI attribution and no `Co-Authored-By`.
6. **Small points.** See F4 to F6.

## Findings

| # | Location | Severity | Problem | Suggested fix | Outcome |
|---|----------|----------|---------|---------------|---------|
| F1 | `src/core/look.rs:246-247` | low | The kind of a command comes from a catch-all: `Do(ask @ fonts::Cmd::Set{..}) => Set`, then `Do(ask) => Look`. A new `fonts::Cmd` variant that writes would become `Cmd::Look`, which does not keep its order, with no compile error. The old root had the same catch-all, but the group now owns this decision. | Match `fonts::Cmd` without a catch-all (`Look{..} => Cmd::Look`, `Set{..} => Cmd::Set`), so a new variant must be classified. | open |
| F2 | `src/core/look_tests.rs` | low | The group decides `font_key` (`Cancel`/`Font` → `Close`) and the return of a key to the picker, but no test checks that `esc` or `font` with the font list open closes only the list: the picker stays open and the theme does not change (FONT-36, PANES-48). No other test covered it before either. | Add a group test: `fonts_open()`, then `Msg::key(true, None, false)` gives `[]`, `items` is empty, `open()` is true, the theme is 0; the same with `ThemeAct::Font`. | open |
| F3 | `tests/snapshots/themes.frames`, `tests/ui_panes/fonts_tip.rs` | info | "No snapshot change" does not prove that the new view draws the same: no snapshot or screen test shows the open font list with its `›` row. The code shows the same render (check 2). | None in this PR. A scenario of the open font list would be a new snapshot, out of the scope of a move. | no change needed |
| F4 | `src/core/app/modes.rs:49` (`look_msg` is `pub(crate)`) | info | `sound_msg` is `pub`, `look_msg` is `pub(crate)`. That is right: `look_msg` returns the crate-private `Route`, and no integration test called the old `picker_msg`. | None. | no change needed |
| F5 | `tests/governance/core_source/writes.rs:487` | info | The fixture string names `modes::picker_msg(app, cmds, Msg::Open)`, which no longer exists. It is source text for the parser of the writes check, and it is not compiled; the form it tests (a call in a step) does not depend on the name. | Optional: rename it to `modes::look_msg(app, cmds, look::Msg::open())` to keep the text current. | no change needed |
| F6 | `docs/architecture/decisions/0042-...md:78-79` | info | The ADR names `app/fonts.rs`, which this change deletes. The ADR is an approved record of the files that its change touched at that time, so a rename would rewrite history. | None. | no change needed |
