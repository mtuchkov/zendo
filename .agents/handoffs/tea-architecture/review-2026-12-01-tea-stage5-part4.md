---
status: "completed"
date: "2026-12-01"
scope: "branch tea-architecture, stage 5 part 4 (first half of slice S10, the agent group): the commits of 8a9f56b..5d3a3a0 (4a32dbb and 55c14ab the board, bd57a1d and a8aad4d the choice of a terminal and the steps, 2a2bea0 the chat input, 5d3a3a0 the waiting view)"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: stage 5 part 4 of the move to The Elm Architecture

The review covers the four parts of the agent group that became components in S10: the board
(`src/core/board_link.rs`, `board_posts.rs`), the choice of a terminal and the steps through the
sessions (`src/core/terms.rs`), the chat input (`src/core/chat_input.rs`) and the waiting view of
the handoff (`src/core/hold.rs`). The code of each part was compared line by line with the code
at 8a9f56b. The board, the terminals and the waiting view keep their behaviour: the order of the
claims, the appends and the outs, the fuse and its one message, the watched messages once, the
request ids of a task without a target and its reply, offline, the new threads, the leases, the
posts context once per session and the quit are as before; `F5`, `[+]`, a command into a free
terminal, `alt-]` and `alt-[` in the chat pane and on the full screen, and the leave of the full
screen give the same calls in the same order; the second `ctrl-o`, a late one, the leave and
session keys, the turn end of another session, the 5 s timeout with its message after the start
of Claude Code, the queued questions and find over the view are as before. The chat input keeps
what the user sees, but each edit key now copies the whole history of the session, so a key
costs time that grows with the history. Parent code still changes the models of the terminals
and of the chat input without a message (COMP-11), and the models of two components stay in the
parent module.

## Scope

Reviewed: the diff of `8a9f56b..5d3a3a0` in `src/core`, `src/runtime/driver_steps.rs` and the
tests of the range; the S10 entries of `.agents/handoffs/tea-architecture/progress.md`.

Not reviewed: a run of the TUI in a real terminal; the timing of S10-1 in a release build.

## Findings

| ID    | Severity | Location | Finding | Requirement | Outcome |
| ----- | -------- | -------- | ------- | ----------- | ------- |
| S10-1 | medium | `src/core/app/chat_keys.rs:119` | `input_act` builds `Msg::Act` with `history.list(session)` for every action of the chat input (backspace, delete, arrows, newline, paste, the shared edits), and `list` clones and sorts up to 1000 messages with their text chips; at 8a9f56b the list was read only for `up` or `down` on the edge (`recall`). | - (no change that a requirement allows) | fixed |
| S10-2 | medium | `src/core/app/chat_keys.rs:36`, `:37`, `:40`, `:51`, `:113` | The parent still edits the model of the chat input without a message: `\` with `enter`, `enter` in code, a modified `up`/`down`, and every shared edit of `Out::Shared` (copy, cut, undo, bold and the others), which the parent does with `rich_action` on the editor of the child. | COMP-11 | fixed |
| S10-3 | medium | `src/core/app/cli.rs:22`, `:43`, `:78`; `src/core/app/terminal.rs:38`, `:40`, `:53`, `:83`, `:88`; `src/core/app/chat.rs:36`; `src/core/app/find.rs:191`; `src/core/app/spec.rs:49`, `:114` | The parent still sets `cli.view` and `cli.pane`, the model of the terminals component, directly. Two sites repeat a message that the component has: the session keys on the full screen (`cli.rs:78`) are `Msg::Full`, and the leave of a terminal in the chat pane (`terminal.rs:83`) is the half of `Msg::Leave`. | COMP-11 | fixed |
| S10-4 | low | `src/core/terms.rs:5`, `:47`; `src/core/chat_input.rs:5`, `:30`; `src/core/board_link.rs:6` | The models of two components stay in the parent module (`app::Terminals` in `src/core/app/terms.rs`, `app::Composer` in `src/core/app/composer.rs`), and the components name them, and the board names the `Cmd` of the app. Their entry points are `choose` and `edit`, not `update` as in the S9 pattern. | COMP-1, COMP-2 | skipped |
| S10-5 | low | `src/core/board_link.rs:104`, `src/core/app/step.rs:151` | The root takes the next command of the board with `take_command`, which sets `busy` and drains `asks` outside `update`. The journal says that no parent changes the board now. | COMP-11 | fixed |
| S10-6 | low | `src/core/app/hold.rs:51` | `key_hold` became a free function that takes `&mut App`: `app_methods` goes down by one, and no part of the code moved into a component. | COMP-1 | no change needed |
| S10-7 | low | `src/core/board_link.rs:1`, `src/core/board_link_tests.rs:4`, `src/core/app/board_deliver.rs:1` | The comments still describe 4a32dbb: the parent decides the deliveries, and a tick asks the parent to decide (`Out::Decide` is gone since 55c14ab). `board_deliver.rs` no longer holds the delivery and the choice. | - | fixed |
| S10-8 | low | `src/core/board_link_tests.rs:8` | The decisions that 55c14ab moved into the board (the claims, the fuse and its one `Held`, `Watched` once, `Ask` with its request id, `Reply`) have no test of the component alone; only the app tests of `tests/board.rs` check them. | COMP-4 | fixed |

### S10-1: each key of the chat input copies the history

Proof: an experiment test in a copy (`tests/active_panel.rs`, 100 `backspace` presses in the
chat input, then 1000 messages with a 20 KB chip in the common history, 100 presses again).
At 5d3a3a0: 114 ms with the empty history, 1465 ms with the full one (debug build). At 8a9f56b:
113 ms and 109 ms. 100 typed chars: 76 ms on both.

Suggested fix: give the history only with `up` and `down` (for example `Msg::Recall { back,
width, history }` sent by the parent when the input is on the edge), or give a reference to the
list in the message, so the other actions do not read it.

### S10-2: the parent edits the chat input

Proof: the lines named; each writes `composer_mut().input_mut()` in the parent, outside
`Composer::edit`.

Suggested fix: send these as messages of the chat input (an `Act` with a flag for a modified
key, a `Newline`), and let the component do the shared edits, with the copy of the pointer as an
out-message (for example `Out::Copied(text)`).

### S10-3: the parent sets the view and the pane of the terminals

Proof: `grep -n "cli\.\(view\|pane\) = " src/core/app` at 5d3a3a0 lists the 12 sites.

Suggested fix: add messages for the show of a terminal (`Show`), the start of Claude Code
(`Full`), the leave of the pane, and the closes of find and the spec, and send `Msg::Full` from
`cli.rs:78`. Where the work goes to a later slice, name the sites in the journal.

### S10-4: models in the parent module

Proof: `grep -n "use crate::app" src/core/*.rs` lists only the three new components; the S9
components name no type of the app.

Suggested fix: move `Terminals` (the choice part) and the chat input part of `Composer` into
their component modules with an `update`, or record in the journal why they stay and in which
slice they move.

### S10-5: `take_command` changes the board outside `update`

Proof: the lines named.

Suggested fix: let `update` return `Out::Command` with the next command at the end of each
message, and drop `take_command` from the root step.

### S10-6: a free function to lower the count

Proof: the diff of 5d3a3a0 in `src/core/app/hold.rs`: the body is the same, the `impl App` is
not.

Suggested fix: map the keys of the waiting view to `hold::Msg` in the key route of the overlay,
or count free functions that take `&mut App` in `app_methods`.

### S10-7: stale comments

Proof: the lines named, against `Out` in `src/core/board_link.rs:158`.

Suggested fix: say that the board decides the deliveries with the sessions that the parent gives,
and that `board_deliver.rs` writes into the chats what the board tells.

### S10-8: no test alone for the decisions of the board

Proof: `the_board_runs_alone` checks the new thread, the poll after a stir, the quit and the
fuse reset only.

Suggested fix: extend it: a ready session with a pending message gives a claim; at `FUSE` turns
one `Held` and no claim; a watched message gives `Watched` once; a task without a target gives
`Ask` with `BOARD_REQUEST + 1`, and its `Reply` an `Append(Choice)` and `Replied`.

## Fix review

The fixes are in 214cad4 (after 76fa599, which turned the private methods of `impl App` into free
functions; not part of these findings). Re-checked in a new copy at 214cad4.

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| S10-1 | 214cad4 `input_act` | a critic with a new context | accepted | The experiment of S10-1 at 214cad4: 100 `backspace` 98 ms with the empty history, 90 ms with 1000 messages of 20 KB (1465 ms at 5d3a3a0). |
| S10-2 | 214cad4 `chat_input::Msg::Move`, `Out::Send`, `Out::Copy`, `text_edit::rich_edit` | a critic with a new context | accepted | No `input_mut()` edit is left in `chat_keys.rs`. The send rules, the shared edits and the modified arrows give the same result: an experiment test (`\` with `enter` is a new line and sends nothing, `ctrl-c` copies the selection, `ctrl-up` moves one row with no history, `enter` sends) passes, and so do the tests of cut, bold, undo, the code fence, the chips and the history. `Composer::edit` works on the same composer as the shared edits did (`App::composer_mut` is `chat.composer_mut(state.session)`). |
| S10-3 | 214cad4 `terms::Msg::View`, `Msg::Pane`, `Msg::Full` in `cli.rs` | a critic with a new context | rejected | Eleven sites are messages now, with the same values in the same order. One write is left: `open_find` takes the view with `self.cli.view.take()` (`src/core/app/find.rs:104`), so find over a session on the full screen still changes the model of the terminals without a message. Fix: read the view, then send `Msg::View(None)`. |
| S10-3 | 41d2413 `open_find` | a critic with a new context | accepted | `open_find` reads `cli.view`, sends `terms::Msg::View(None)` and keeps the view read in `files.find.back`, as `take()` did. No direct write of `cli.view` or `cli.pane` is left outside `src/core/terms.rs`. At 41d2413: `cargo nextest run` 1416 passed, 3 skipped (25 find tests among them); clippy clean. |
| S10-4 | none | a critic with a new context | accepted as skipped | The models move when the agent parent groups them (S10); `Composer` hosts two components (the chat input, the chip window). Note: `chat_input.rs` now also calls `crate::app::text_edit::rich_edit`, which moves with them. |
| S10-5 | 214cad4 `board_link::Msg::Send` | a critic with a new context | accepted | `take_command` is private; the root step sends `Msg::Send` and pushes `Out::Command`, at the same place as before. |
| S10-6 | none | a critic with a new context | accepted as no change needed | The map of the keys of the waiting view belongs to the parent (KEYMAP-1); after 76fa599 every private method of the root is a free function, so the count is no longer a sign of this case. |
| S10-7 | 214cad4 comments | a critic with a new context | accepted | The module comments of `board_link.rs` and `board_deliver.rs` and the test comment describe the board that decides. |
| S10-8 | 214cad4 `the_board_decides_its_deliveries` | a critic with a new context | accepted | It checks the claim of a ready session, the `Ask` once with `BOARD_REQUEST + 1`, `Replied`, and one `Held` at `FUSE`. `Watched` and the `Append(Choice)` of the reply are not asserted; the app tests of `tests/board.rs` still cover them. |

## Checks run

- At 5d3a3a0 in `/data0/tmp/critic-s5p4`: `cargo nextest run`: 1413 passed, 3 skipped;
  `cargo clippy --all-targets -- -D warnings`: no warnings.
- The experiment of S10-1 at 5d3a3a0 and at 8a9f56b (numbers above).
- At 214cad4 in a new copy: `cargo nextest run`: 1416 passed, 3 skipped;
  `cargo clippy --all-targets -- -D warnings`: no warnings; `cargo test --doc`: ok. The two
  experiment tests (the timing of S10-1, the chat input) pass.
