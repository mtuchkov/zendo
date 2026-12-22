# Critic review 1 of issue #301 step 0 (key `tea_edges_through_the_root`)

Reviewed: commit `17029008` on `refactor/root-edges-key` in `.worktrees/4`
(`tests/governance/app_graph/tea_root.rs`, `tea_root_scan.rs`, `tea_root_tests.rs`, `tea.rs`,
`failure.rs`, `tea_tests.rs`, `app_graph.rs`, `tests/graph-baseline.toml`, `tests/app-graph.md`,
`tests/app-graph.dot`, `.skills/tea-component/SKILL.md`), against the proposal of #301 (hand count
57, lower bound) and the report of the implementer (66 items). Read-only: no build, no test run.

## Verdict

**Changes needed.** The 66 items are real routes under the definition that the commit states: I
found no false item. But the definition is narrower than the proposal ("an arm on A's `Out` (or the
value of A's update)"): the value case covers only an `if`, not a `match`, and an arm needs an enum
whose name ends with `Out`. This misses routes today and lets a later change lower the key with no
change of the design (F1). Rule 1 hides more than it needs to (F2). The three rules that cut the
count from 324 and 83 items down to 66 have no unit test (F3).

## Count: sample of the items

I read the route of each of these items in `src/core/app/`. Each one is real.

| Item | Route |
| ---- | ----- |
| music → attention | `music.rs:16` `MusicOut::Ring` → `attention_msg(.., core_attention::Msg::Ring)` |
| music → status | `music.rs:14` `Flash` → `info::flash` → `app.status.update` |
| attention → music | `attention.rs:93` `Call` → `music_msg(.., core_music::Msg::Call)` |
| version → status / docs / agent | `upgrade.rs:12-13` `Quit` → `conflict::quit` → `files_apply::docs_msg`, `info::flash`, `files::save` → `write_note` → `tools_keys::first_save` → `chip_msg(.., window::Msg::Tools(..))` |
| fonts → status | `fonts.rs:17` `FontsOut::Flash` → `info::flash` |
| picker → fonts | `modes.rs:61` `Out::Opened` → `fonts_msg(.., core_fonts::Msg::Look)` |
| fonts → picker | `modes.rs:77` `if !fonts_msg(..) { picker_msg(..) }` (the value case) |
| watch_limit → agent / status | `watch_limit.rs:25` `terms_io::Msg::Put` (terms_io counts for agent), `:21` `info::flash` |
| syntax_ask → agent / docs / picker / status | `syntax_question.rs:37` `ask_agent` → `chat::open_panel` (agent `View`, docs `Mode`, picker `Close`, `say_offline`) |
| copies → status, agent_log → status | `selection.rs:131`, `new.rs:120` `flash_each` |
| agent → pointer | `terminal_mouse.rs:18` `agent::Out::MouseTaken` → `press_in_session` → `pointer_msg` |
| agent → picker | `events.rs:87` `View(ViewOut::Open)` → `chat::open_panel` |
| agent → docs / status | `chat_keys.rs:154` `InputOut::Send` (chat_input counts for agent) → `send_to_claude_code` |
| pointer → link_open / agent | `pointer.rs:16` `Click` → `link_open::clicked`; `:20` `Unselect` → `view_msg` → `agent::Msg::View` |
| lsp → status / nav | `lsp.rs:91` `Say`; `:93` `Answered` → `code_nav::answered` |
| link_open → status | `link_open.rs:99` area, `Flash` → `info::flash` |
| background → agent_log | `background.rs:90` `LogFailed` → `agent_log_msg` |
| rekey → help / status | `rekey.rs:34` `Keymap` → `app.key_help.update`; `:42` `Flash` |
| docs → lsp | `find.rs:205` `FindOut::Back` → `app_lsp::cancel` |
| docs → base_pick | `tree.rs:318` `TreeOut::View` → `base_pick::disarm` |

False negatives, three children checked by hand: `tips` (no route: correct), `attention` (only
→ music: correct), `key_seq`: missed, see F1. The `picker` misses routes too (F1).

## Findings

| # | Location | Severity | Problem | Suggested fix |
| - | -------- | -------- | ------- | ------------- |
| F1 | `tea_root_scan.rs` `decide`, `visit_expr_match`, `outs`; `Known::child_of_enum(.., "Out")` | medium | The value case covers only the condition of an `if`. A `match` on the value of A's `update` is not a route. Two routes are missed today. (1) `input.rs:173-176`: `match app.key_seq.update(..)` sends `Seq::Act(Pane::Code, ..)` to `code_nav::run` (key_seq → nav) and `Seq::Act(_, ..)` to `dispatch`. (2) `input.rs:143-157`: `match modes::theme_key(..)` sends `Route::Passed`, the picker's `Out::Pass` turned into a root enum, to `global_key` or `quit`. That is the same kind of route as the counted fonts → picker at `modes.rs:77`. An arm also needs an enum whose name ends with `Out`, and no shape check requires that name (`tea.rs` `without_shape` checks only the model, `Msg`, `update` and view). So `Seq` does not count, and renaming the `Out` of a child would hide all its edges. Hidden-route loophole (SKILL §11): rewriting `if !fonts_msg(..) { picker_msg(..) }` as a `match`, or as `let used = fonts_msg(..); if !used {..}`, drops fonts → picker with no change of the design. | Treat the scrutinee of a `match` like the condition in `decide`, with its arms like the branches. Take the `Out` of a child as the enum that its `update` returns (`-> E`, `Vec<E>`, `Option<E>`), not by its name. If the user does not want key fall-through counted (key_seq `dispatch`, picker `Passed`), state that exclusion in the module doc and in the baseline comment, and make the fonts → picker `if` follow the same rule. In all cases, add these forms to SKILL §11 as hidden routes that a critic rejects. |
| F2 | `tea_root.rs` `of_the_update`, `scan` (`continue`) | medium | Rule 1 drops the whole touch of any function with *any* typed parameter that resolves to the root `Msg`. Adding a `_: &Msg` parameter to a helper hides everything that the helper does. Sending the root a `Msg` variant that carries no message of B (`Msg::Key`, …) through `update_into` hides the route as well. Both lower the key with no change of the design. | Do not drop the touch of such a function. Isolate only its arms on variants of the root `Msg`, as rule 2 does for an `Out`, or limit the rule to the named dispatchers (`step`, `update_into`, `on_msg`). Add to §11: a direct call that becomes a root `Msg` carrying no message of B is a hidden route. |
| F3 | `tea_root_tests.rs` | medium | The three rules that took the count from 324 and 83 items down to 66 have no test. No test checks that a call into a function taking the root `Msg` is not followed. No test checks that an arm on C's `Out` inside a helper that A's arm calls counts for C only (A → B through B's `update` still counts, A → C does not). No test checks that a method call on a receiver other than `self` or `app` is not resolved. No test checks the first place (minimum `file:line`) across two files. A regression in any of these shows only as a changed baseline number (AGENTS.md, Tests: test first, tests name the requirement). | Add one fixture test per rule, with the COMP-8 / #301 comment. Break each rule once and check that its test fails. |
| F4 | `tea_root.rs` `fields`; `tea_root_scan.rs` `on_a_field`, `method`, `Known::function` | low | `fields` makes an entry, often empty, for every named field of every struct of `core::app`, so `on_a_field` returns `true` for `app.<any field>.m()` and never resolves the method. Not followed: methods of the root's own structs called through a field (`app.machine.x()`; `Kept` holds `transcript::Frozen` and calls `self.copy.update`), calls such as `App::m(app)` or `Self::m(..)` (`function` keeps only `Kind::Free`), and an alias of `app` (`let a = &mut *app;`). No false negative today: all 1122 parameters of type `App` are named `app`, and `core/app` has no alias of a field. These are hidden-route tricks all the same. | Name them under "Known limits" in the module doc and in §11. Optionally resolve `App::m`/`Self::m` paths, and method calls on fields of root structs. |
| F5 | `tea_root_scan.rs` | low | Not counted as a change of B: an assignment to a public field of B's model (`app.b.x = ..`), a free function of B's module that takes `&mut B` (`b::f(&mut app.b)`), and calls inside a macro. `matches!` is already listed as a limit. | Add them to "Known limits" and to §11. |
| F6 | `tea_root.rs` `ups` | low | A component with two parents counts for the first one in alphabetical order (`p.iter().next()`), which can be the wrong child of the root. | Map the component to each child of the root above it, or state the rule in the module doc. |
| F7 | `tea_root.rs:228-232`, `tea_root_scan.rs:66-74`, `tea.rs`, `SKILL.md:57-60` | low | `of_the_root` is repeated inline in `Known::function`. The `entry(..).or_insert(here.clone())` followed by `*at = (*at).clone().min(here)` is clumsy. `fields`, `scan` and `on_a_field` nest loops where iterators would do. `tea.rs` has about 319 lines of code (about 315 before; `code_size.rs` checks only `src/`, so no test fails), and `tea_root_scan.rs` has 311 physical lines (247 of code). The new line of `SKILL.md` runs past the 100-column wrap of the file. | Move `of_the_root` into `tea_root_scan.rs` and use it in both places. Use `.and_modify(..).or_insert(..)`. Use iterators. Rewrap the SKILL line. Consider moving a key out of `tea.rs`. |
| F8 | `tests/graph-baseline.toml` | info | Verified: `governance_exceptions` 99 → 100 is the only way. `exceptions.rs` `problems` requires an item in `[numbers]` for each number above 0. `baseline-check.sh` lets a new `[numbers]` item pass without a line (`starts`) only when the base has no check of the exceptions (`knows = 0`). Otherwise the item needs `Exception approved: numbers.tea_edges_through_the_root` in the body of the PR, and the count may rise by the approved items. No other baseline changed. The diff of `graph-baseline.toml` holds only the key, its comment, its `[numbers]` item and the count. | The body of the step-0 PR must have that line, and the PR must not close #301 (the item ends with issue 301). |
| F9 | `tests/app-graph.md`, `tests/app-graph.dot` | low | The rows of `session::echo` come from `8dd7639e`. That commit is in the history of this branch but not on `origin/main` (`tests/app-graph.md` is not on `origin/main` at all), and it did not write the report again. The rows are the true output for HEAD, and the test compares only the summary. Fine to include. | Say in the commit body that the rewrite also brings the rows of `session::echo` from `8dd7639e`, or move them into a commit of their own. |
