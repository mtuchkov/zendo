---
status: "completed"
date: "2026-12-01"
scope: "branch tea-architecture, stage 5 part 14 (S12 step 4 and step 5): 073e75f..17c8243 without the docs and handoff commits and e3c5fdc"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: stage 5 part 14 of the move to The Elm Architecture

The review covers S12 step 4 (no `Default` for `App` and `At`; `new::init` names each field) and
S12 step 5 (the models move into their components, the fields become private, the root changes the
models with messages, the checks `a_component_names_no_neighbor`,
`the_shared_types_name_no_component` and `only_update_changes_the_model`). The moves keep the
behavior, with one exception: a draft restored at the start can open the slash suggestions (P14-7).
The new checks catch the forms that they name, but mutations show forms that pass them: a returned
`&mut`, a parameter whose type name ends in `Msg`, the files that `#[path]` includes, the
`pub` fields of the parents, and paths that are not literal `crate::core::<component>::` text
(P14-1 to P14-6). The numbering of a queued question in the transcript has no test (P14-8).

## Scope

Reviewed: 073e75f, d2e0b2f, 150bbbe, ac0e071, 875d3a4, aae845c, b5e49ed, 6d5d70f, f930c07, 3b674fd,
b13fa70, 2da55fd, 9439e3e, 912d358, 2b4c5e2, aa29095, 1a4ef62, 17c8243. Files: `src/core/app/new.rs`,
`src/core/shared.rs`, `src/core/transcript.rs`, `src/core/transcript/*`, `src/core/terms_io.rs`,
`src/core/terms_io/*`, `src/core/chat_input/*`, `src/core/editor/*`, `src/core/attention.rs`,
`src/core/tips.rs`, `src/core/board_link.rs`, `src/core/app/chat_pane.rs`, `src/core/app/cli.rs`,
`src/core/app/board_deliver.rs`, `src/core/app/chat.rs`, `tests/core_update.rs`,
`tests/core_source.rs`, `tests/core-baseline.toml`, and the changed tests.

Not reviewed: the docs and handoff commits (c8d613b, 3a9db62) and e3c5fdc. The pure renames of
the moved files were checked by their diff only.

## Findings

| ID     | Severity | Location                                     | Finding | Requirement | Outcome |
| ------ | -------- | -------------------------------------------- | ------- | ----------- | ------- |
| P14-1  | medium   | `tests/core_update.rs:130`                   | `only_update_changes_the_model` reads only the inputs of a function: a `&mut` to a model in the return type, from an input that is not a model, is not counted. | MODEL-3 | fixed |
| P14-2  | medium   | `tests/core_update.rs:160`                   | Any method of a model with a parameter whose type name ends in `Msg` counts as an update, with any other parameters and a message of any component. | MODEL-3 | fixed |
| P14-3  | medium   | `tests/core_update.rs:14`                    | The models are found by the file name and the type name: the `#[path]` files of a component, the model of `hold` (found as `Option`) and a type alias of a model are not checked. | MODEL-3 | fixed (type aliases: skipped, see Follow-up) |
| P14-4  | medium   | `src/core/agent.rs:13`                       | The check counts only the changers inside the components; the `pub` fields of the parents (`Agent`, `Docs`, `App`) give a `&mut` to each model to any code of the crate. | MODEL-3 | fixed |
| P14-5  | medium   | `tests/core_source.rs:281`                   | `a_component_names_no_neighbor` matches the text `crate::core::<component>::` only: a brace import, a `super::` path and the new aliases `core::terms`, `core::reader`, `core::chip_window` pass. | COMP-2 | fixed |
| P14-6  | low      | `tests/core_source.rs:297`                   | `the_shared_types_name_no_component` reads only `src/core/shared.rs`: `src/core/shared/latest.rs` is checked by no COMP-2 check, and a `super::` path passes. | COMP-2 | fixed |
| P14-7  | low      | `src/core/app/chat_pane.rs:75`               | `ChatPane::load` now runs `update_slash` through `ComposerMsg::Commands`: a draft such as `/ne` opens the slash suggestions at the start, which stayed closed before aa29095. | CLAUDE-45 | fixed |
| P14-8  | medium   | `src/core/transcript.rs:127`                 | No test fails when the `Ask` branch does not number the question: queued questions then wait with the number 0. | RESP-1 | fixed |
| P14-9  | low      | `src/core/transcript.rs:192`                 | Three doc comments moved onto the wrong item: `send`, `ComposerMsg::UpdateSlash`, and `button_bg` in `tests/attention.rs`. | - | fixed |
| P14-10 | low      | `docs/zendo/internals/model.md:74`           | The acceptance test entry still says "unit test, not written yet", and its text differs from what the check does. | MODEL-3 | fixed |
| P14-11 | low      | `src/core/chat_input/composer_msg.rs:44`     | `RenameChip { old, new }` says that the chip gets the label `new`, but `new` is the base of a free label, which can get a suffix. | - | fixed |

### P14-1: a returned `&mut` is not counted

`Changers::changes_a_model` visits `signature.inputs` only. The mutation
`pub fn poke_c(a: &mut super::agent::Agent) -> (&mut Threads, usize)` in `src/core/transcript.rs`
left `model_changers` at 8. An `impl DerefMut` or `impl AsMut<Model>` on a wrapper type passes in
the same way.

Suggested fix: visit `signature.output` with `ToAModel` too, so that a `&mut` to a model in the
return type (alone, in a tuple, in an `Option` or an iterator) counts.

### P14-2: the `*Msg` rule exempts any method that takes a message

`takes_a_msg` is true for any by-value parameter whose last path segment ends in `Msg`. The
mutation `impl Tips { pub fn poke_d(&mut self, _m: Msg, open: bool) { self.open = open; } }` passed.
A message of another component (`super::super::hold::Msg`) passes in the same way.

Suggested fix: count a method as the update of a part only when it has the receiver and exactly
one more parameter, a message enum that the component declares (collect the enum names from its
files). Or name the part updates (`choose`, `update`) in a short list in the test.

### P14-3: models that the check does not find

- `transcript_ask.rs`, `transcript_cli.rs` and `board_posts.rs` are modules of `transcript` and
  `board_link` (`#[path]`), but `components()` makes each of them a component with no model. The
  mutation `pub fn poke_f(threads: &mut Threads)` in `transcript_ask.rs`, with
  `pub use ask::poke_f;` in `transcript.rs`, passed.
- `hold::update(hold: &mut Option<Hold>, ..)` makes the model `Option`; `Hold` (all fields `pub`)
  is not a model. The mutation `pub fn poke_g(h: &mut Hold)` passed.
- `pub type TipsAlias = Tips; pub fn poke_e(t: &mut TipsAlias)` passed.

Suggested fix: give each `#[path]` file to the component whose file includes it (read the
`#[path]` attributes, as the code does). In a free `update`, take the type inside `Option` or
`Box`. Add the names of `type` aliases of a model to the models of the component.

### P14-4: the parents give the models away

`Agent` (`threads`, `cli`, `chat`, `board`, `hold`, ...), `Docs` and `App` hold the models in
`pub` fields, and `ChatPane::composer_mut` returns `&mut Composer`. Any code of the crate can
replace a model or change it with no message, and the check, which looks only inside the
components, counts none of it. One such write exists: `src/core/app/chat_pane.rs:74` replaces a
`Composer` with `Composer::from_draft`.

Suggested fix: count in the ratchet (or in a second one) each `pub` field of a parent whose type
holds a model, and each function of a parent that returns a `&mut` to a model; the decision on the
root (`App`) is for the plan. Load a draft with a message of the chat input.

### P14-5: the neighbor check reads text

Each of these lines, added to a component, passed `a_component_names_no_neighbor`:

- `use super::super::editor::Writer as PokeC1;` in `src/core/chat_input/composer.rs`;
- `use crate::core::{editor as poke_c2};` in `src/core/chat_input.rs`;
- `use crate::core::terms::Msg as PokeC3;` and `use crate::core::reader::Msg as PokeC4;` in
  `src/core/transcript.rs`.

The aliases of step 5 (`core::terms`, `core::reader`, `core::chip_window`) are names of no file,
so the check never counts them as a neighbor.

Suggested fix: parse the `use` trees and the paths with `syn`, resolve `super` from the place of
the file, and map each `pub use` alias of `src/core/mod.rs` to the component that it names.

### P14-6: the shared types are checked in one file

`the_shared_types_name_no_component` reads only `src/core/shared.rs`, and `neighbors()` skips
`shared` as a parent, so `src/core/shared/latest.rs` is checked by neither. The mutations
`use super::transcript::Thread` in `shared.rs` and `use crate::core::transcript::Thread` in
`shared/latest.rs` passed.

Suggested fix: read `shared.rs` and each file of `src/core/shared/`, and find `super::` paths with
the parser of P14-5.

### P14-7: a restored slash draft opens the suggestions

Before aa29095, `load` called `set_commands` only. Now it sends `ComposerMsg::Commands`, which
calls `set_commands` and then `update_slash`. The own commands (`with_own`) make the list
non-empty, so a draft `/ne` (one line, the cursor at the end after `from_draft`) opens the
suggestions at the start, and `enter` completes the name instead of sending. A probe test in
`chat_pane_tests.rs` fails on 17c8243 and passes on aa29095^.

Suggested fix: give `load` a message that only sets the commands (or a `ComposerMsg::Load` for the
draft and its commands), keep `update_slash` for `set_commands`, and add the probe as a test.

### P14-8: the number of a queued question has no test

With `let out = out;` in place of `let out = numbered(threads, out);` in the `Msg::Ask` branch,
all 1573 tests pass. Each queued question then has `n = 0` until it leaves the queue: two inputs
that queue a question share `Work::Answer(0)`, so the second one waits for no work of its own, and
the question gets a new number when it goes, against the doc of `Thread::waiting` ("keeps its
number"). The other mutation, a new number for each `Send`, fails
`a_question_waits_or_goes_to_the_agent`.

Suggested fix: a unit test of the transcript: two `Ask` with `n: 0` while the turn runs give the
queue two different numbers that are not 0, and `Next` keeps them; an `Ask` with no turn gives a
`Dispatch` with a number; a `Send` with `n: 0` (the board) gets one.

### P14-9: displaced doc comments

- `src/core/transcript.rs:192`: the doc of `send` ("The question shows in the thread ...") now sits
  above `numbered`, so `send` has none and `numbered` has two texts.
- `src/core/chat_input/composer_msg.rs:40`: "The slash commands follow the text; a key in them."
  moved from `UpdateSlash` onto `Commands`.
- `tests/attention.rs:104`: the doc of `button_bg` sits above `button_bg_at`.

Suggested fix: put each comment back above its item.

### P14-10: the acceptance test entry of MODEL-3

`docs/zendo/internals/model.md:74` names `only_update_changes_the_model` as a "unit test, not
written yet". The test exists in `tests/core_update.rs`, and it counts `pub` changers against a
ratchet, while the acceptance text says that each function is `update` or one that only `update`
calls.

Suggested fix: change the reference (the kind and the file of the test). The difference between
the text and the check is for the user to decide.

### P14-11: the doc of `RenameChip`

`rename_chip(old, base)` labels the chip with `free_label(base)`; the message calls its second
field `new` and says that the chip gets that label.

Suggested fix: name the field `base` and say that the chip gets a free label from it.

## Fix review

The critic of the fixes is a critic with a new context that did not write the fix. It read the
diffs of 1d3e16e and e2f3c27 in a clone at 997ea82 and ran each mutation below against the tests.

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| P14-1  | e2f3c27 | a critic with a new context that did not write the fix | accepted | `signature.output` is visited. The mutations `poke_c(a: &mut Agent) -> (&mut Threads, usize)` and `poke_k(a: &mut Agent) -> Option<&mut Threads>` in `transcript.rs` raise `model_changers` by 2. |
| P14-2  | e2f3c27 | a critic with a new context that did not write the fix | accepted | Only a method with exactly one typed parameter named `Msg` is the update of a part. `poke_d(&mut self, _m: Msg, open: bool)` on `Tips` is counted. `poke_h(&mut self, _m: super::hold::Msg)` still passes `only_update_changes_the_model`, but `a_component_names_no_neighbor` counts it (`super::hold` resolves to a neighbor), so a message of another component is caught. |
| P14-3  | e2f3c27 | a critic with a new context that did not write the fix | accepted, with the part on type aliases skipped | `poke_f(&mut Threads)` in `transcript_ask.rs` (re-exported by `transcript.rs`) and `poke_g(&mut Hold)` in `hold.rs` are counted. `pub type TipsAlias = Tips; poke_e(&mut TipsAlias)` and `use self::Tips as TipsUse; poke_i(&mut TipsUse)` still pass. The skip is acceptable: no `type` alias and no `use ... as` rename of a model exists in `src/core` today (checked with grep), and both forms need a new name for the model on a line of the diff. See Follow-up. |
| P14-4  | e2f3c27 | a critic with a new context that did not write the fix | accepted | `the_parents_open_no_door_into_their_children` lists 16 doors (10 fields of `Agent`, 5 of `Docs`, `ChatPane::composer_mut`). Adding `pub fn threads_mut(&mut self) -> &mut Threads` to `Agent` and making `Jobs::recaps` public gives 18. The draft is now loaded with `ComposerMsg::Load`. The root (`App`) is not counted. The finding left that decision to the plan, but no plan or handoff records it yet. |
| P14-5  | e2f3c27 | a critic with a new context that did not write the fix | rejected | The four forms of the finding are counted now (`super::super::editor` in `composer.rs`, `crate::core::{editor as ..}`, `crate::core::terms`, `crate::core::reader`). Two new holes: (1) `syn` does not parse the tokens of a macro. `pub fn poke_m() -> String { format!("{}", std::any::type_name::<crate::core::editor::Msg>()) }` in `tips.rs` passes, but the old text check counted it. The form is common in the core (`matches!(o, crate::core::board_link::Out::Replied)` in `agent.rs`; 42 lines of `src/core` have a `crate::`/`super::` path inside a macro). (2) `module_of` gives `transcript_ask.rs` the module `crate::core::transcript_ask`, but `#[path]` makes it `crate::core::transcript::ask`. So `use super::super::editor as poke_a;` there resolves to `crate::editor` and passes. Fix: in `Paths`, also read the paths in the tokens of each macro (for example, walk the `TokenStream` for `crate`/`super`/`self` followed by `::`). Make `module_of` follow the `#[path]` attributes, as `components()` in `tests/core_update.rs` does. |
| P14-6  | e2f3c27 | a critic with a new context that did not write the fix | rejected | `use super::transcript::Thread` in `shared.rs` and `use crate::core::transcript::Thread` in `shared/latest.rs` are reported now. The same macro hole as P14-5 applies: `format!("{}", std::any::type_name::<crate::core::transcript::Thread>())` in `shared/latest.rs` passes, and the old text check of `shared.rs` counted that form. The fix of P14-5 (paths in macro tokens) fixes this too. |
| P14-7  | 1d3e16e, e2f3c27 | a critic with a new context that did not write the fix | accepted | `ComposerMsg::Commands` only sets the commands. `ChatPane::set_commands` sends `UpdateSlash`, and `load` does not. This matches `ChatPane` at aa29095^. With `update_slash()` added back to the `Commands` branch, `a_draft_comes_back_without_suggestions` fails. |
| P14-8  | 1d3e16e | a critic with a new context that did not write the fix | accepted | With `let out = out;` in the `Msg::Ask` branch, `each_question_gets_its_own_number_when_it_comes` fails ("the questions that wait have their numbers"). |
| P14-9  | 1d3e16e | a critic with a new context that did not write the fix | accepted | The doc of `send`, the doc of `UpdateSlash` and the doc of `button_bg` are each back above their item. |
| P14-10 | 1d3e16e | a critic with a new context that did not write the fix | accepted | The entry names `tests/core_update.rs` and the ratchet. This is a change of a reference only. The text of the acceptance test still differs from what the check does, which is for the user, as the finding says. The same kind of stale entry exists for `a_component_names_no_neighbor` in `docs/zendo/internals/components.md:70` ("not written yet"). It is not part of this finding. |
| P14-11 | 1d3e16e | a critic with a new context that did not write the fix | accepted | `RenameChip { old, base }`; the doc says that the chip gets a free label made from `base`. |
| P14-5  | b2022b8 | a critic with a new context that did not write the fix | rejected | The forms of the last review are counted now: `poke_m` with `type_name::<crate::core::editor::Msg>()` in `format!` in `tips.rs`, and `use super::super::editor as poke_a;` in `transcript_ask.rs`. `module_of` gives the right module to each of the 19 files that a sibling includes with `#[path]` (for example `chat_input/at.rs` is `crate::core::chat_input::composer::at`), and `super::super::super::editor` in `at.rs` and in `terminals_read.rs` is counted. One hole is left: `visit_macro` splits the printed tokens at whitespace, and proc_macro2 prints a group with no space after its open delimiter. A path that directly follows `(` or `[` in a macro becomes the token `(crate` and is not read. `matches!(o, Some(crate::core::editor::Msg::Foo))` and `assert!(f(super::editor::X))` in `tips.rs` pass, and the old text check counted the first. The form is common in the code: `matches!(o, crate::core::docs::Out::Editor(crate::core::editor::Out::Edited))` in `app/undo.rs` and in `app/date_keys.rs`. Fix: replace the delimiters with spaces before the split (`mac.tokens.to_string().replace(['(', ')', '[', ']', '{', '}'], " ")`), or walk the `TokenTree`s with recursion into each group. With the replace, the critic saw all ten probe forms counted, and `component_neighbors` stays 0. Add a probe of the form `Some(crate::core::<neighbor>::..)` in a macro. |
| P14-6  | b2022b8 | a critic with a new context that did not write the fix | rejected | `format!("{}", std::any::type_name::<crate::core::transcript::Thread>())` in `shared/latest.rs` is reported now. The hole of P14-5 applies: `matches!(o, Some(crate::core::transcript::Thread { .. }))` in `shared/latest.rs` passes `the_shared_types_name_no_component`. The fix of P14-5 fixes this too. |
| P14-5  | fe5b851 | a critic with a new context that did not write the fix | accepted | `visit_macro` replaces `(`, `)`, `[`, `]`, `{`, `}` and `,` with spaces before it splits the tokens. In a probe of `paths::named`, 24 macro forms resolve to the neighbor, among them `Some(crate::core::editor::Msg::Foo)`, `f(super::editor::X)`, `vec![crate::..]`, `({crate::..})`, `a,crate::..`, `&crate::..`, `<crate::.. as T>::f()`, `Vec::<crate::..>` and `$crate::..`. Each of four mutations of `src/core/tips.rs` (in `#[cfg(any())]` items: `matches!(o, Some(crate::core::editor::Msg::Foo))`, `assert!(f(super::editor::X))`, `vec![crate::core::docs::X]`, `format!("{}", a,crate::core::editor::X)`) makes `a_component_names_no_neighbor` fail (1, baseline 0). Not blocking: a `use` with a group inside a macro, `m!(use crate::core::{shared, editor};)`, gives only its first name. No test of `paths.rs` holds the macro forms, so the removal of the `replace` passes the suite; the mutations of `src/core` above are the evidence. |
| P14-6  | fe5b851 | a critic with a new context that did not write the fix | accepted | The fix of P14-5 applies. Each of three mutations of `src/core/shared/latest.rs` makes `the_shared_types_name_no_component` fail: `matches!(o, Some(crate::core::transcript::Thread { .. }))`, `assert!(f(super::super::transcript::X))` and `vec![crate::core::app::X]`. |

## Checks run

In a clone at 3a9db62 with its own target folder:

- `cargo clippy --all-targets -- -D warnings`: no warning.
- `cargo nextest run --no-fail-fast`: 1573 passed, 3 skipped.
- Mutations of `src/core` against `cargo test --test core_update --test core_source`: a
  `pub(in crate::core)` changer and a trait with `&mut self` were found (`model_changers` 11);
  P14-1 to P14-3, P14-5 and P14-6 passed.
- Mutations of `numbered`: P14-8.
- A probe test of `ChatPane::load` on 17c8243 and on aa29095^: P14-7.
- `.githooks/commit-msg` on each commit message: no error. Each commit raises the version; no
  commit names an AI tool.

The fix review ran in a clone at 997ea82 with its own target folder:

- `cargo clippy --all-targets -- -D warnings`: no warning. `cargo nextest run --no-fail-fast`:
  1582 passed, 3 skipped. `cargo test --doc`: passes.
- `model_changers`, `parent_doors` and `component_neighbors` set to 999 to list what the checks
  find: 8 changers, 16 doors, 0 neighbors.
- The mutations of each row of the Fix review against `cargo test --test core_update --test
  core_source` and the unit tests of `chat_pane` and `transcript`.
- `.githooks/commit-msg` on 1d3e16e and e2f3c27: no error; each raises the version; no AI
  attribution.

The second fix review (P14-5 and P14-6) ran in a clone at b2022b8 with its own target folder:

- `cargo clippy --all-targets -- -D warnings`: no warning. `cargo nextest run --no-fail-fast`:
  1584 passed, 3 skipped. `cargo test --doc`: passes.
- A probe test printed `module_of` for each file of `src/core` that differs from its file path,
  and `paths::named` for ten macro forms. Ten mutations of `src/core` (in `#[cfg(any())]` items)
  ran against `a_component_names_no_neighbor` and `the_shared_types_name_no_component`.
- The suggested fix (delimiters to spaces) against the probe and the whole of
  `tests/core_source.rs`.
- `.githooks/commit-msg` on b2022b8: no error; it raises the version (0.139.169); no AI
  attribution.

The third fix review (P14-5 and P14-6) ran in a clone at fe5b851 with its own target folder:

- `cargo clippy --all-targets -- -D warnings`: no warning. `cargo nextest run --no-fail-fast`:
  1586 passed, 3 skipped. `cargo test --doc`: passes.
- A probe test printed the tokens and `paths::named` for 26 macro forms (24 resolve; the two
  others are a literal with a suffix, one token for the lexer, and no hole).
- Seven mutations of `src/core` (in `#[cfg(any())]` items) against `cargo test --test
  core_source`.
- `.githooks/commit-msg` on fe5b851: no error; it raises the version (0.139.175); no AI
  attribution.

## Follow-up

| Finding | Why it was skipped | Where it is tracked |
| ------- | ------------------ | ------------------- |
| P14-3 (type aliases) | No `type` alias or `use ... as` rename of a model exists in `src/core`. Both forms put a new name for the model on a line of the diff, where a review sees it. Resolving names across the crate costs more than the risk. | This report |
