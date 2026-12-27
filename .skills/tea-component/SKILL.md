---
name: tea-component
description: Use before you add a component to crates/zendo-core/src/core of zendo or move a part of the core into a component of its own (issue #187). The steps give the component the shape of The Elm Architecture that AGENTS.md (section Architecture) and the architecture documents state, and that the compiler and the review of each pull request hold.
---

# Add or move a TEA component

A component of `crates/zendo-core/src/core` has its own model, messages, out-messages, `update`, view and tests
([Components](../../docs/zendo/internals/components.md),
[Core and runtime](../../docs/zendo/internals/core-and-runtime.md)). Each step names the rules
that it keeps. The compiler holds their form where it can (the crates, the visibility, the bans of
the clippy files, the type pins), and review holds the rest: the architecture note of the pull
request and part I of the boyscout review
([ADR 0050](../../docs/architecture/decisions/0050-the-compiler-holds-the-rules-of-the-core.md)).
Work test first, and end with the full check of `AGENTS.md`, section Tests.

## The rule of the user (#229, 2026-12-13)

"The agent shall not add an exception, raise a number, or widen a list of a governance check to
make the check pass. IF a change cannot pass a check, THEN the agent shall stop and ask the user
(this is already the rule of the core; it now covers every governance check). WHERE the user asked
directly in the session to work autonomously, the agent shall not stop to ask: it shall change the
code so that the check passes, and IF that does not fit in the task, THEN it shall create an issue
for the rest (type, priority, sub-issue of the epic), leave the check as it is, and go on with the
plan."

So no number of a baseline of `tests/` goes up, and the build passes: the compiler holds the rules
of the core where it can, and review the rest (ADR 0050).

## 1. Read the component tree

Read the modules of the pillar and of its groups ([Components](../../docs/zendo/internals/components.md),
[Pillars](../../docs/zendo/internals/pillars.md)): each component is under its parent, the deepest
component that holds its model in a field, else the root. Put the component under the nearest
common parent of the components that it talks to (COMP-8). A parent that only passes messages
needs a reason (COMP-10); a rule across children lives in their parent (COMP-9).

## 2. The model

A module `crates/zendo-core/src/core/<name>.rs`, declared in `crates/zendo-core/src/core/mod.rs`. The model is a struct with private
fields, data only: no channel, handle, file, lock, cell or atomic (MODEL-2). Only its `update`
changes it (MODEL-3). A field that a command fills is a `Latest<T>` of `core::shared`
(TICKET-2). The parent holds the model in a field.

A model is a type with an `update` (COMP-1).

## 3. `Msg`

An enum `Msg`, exported as `core::<name>::Msg`, lists each event that changes the model: a key
action, a click, a paste, an answer, a tick. A message holds data only (MSG-6, COMP-1).

## 4. `Out`, for what the parent decides

WHEN an event needs a change in another component, `update` returns an `Out` that tells what
occurred, such as `Out::FileDeleted(path)` (COMP-3). The parent matches it and gives its other
children their own messages (COMP-7). The component names no type of its parent, a sibling or
the root, changes no model but its own, and reads another model only through its `pub fn`s
(COMP-2, ADR 0048).

Where the parent is the root, children that exchange out-messages through it get a parent of
their own under the root (COMP-8, #301). A parent that holds the model of its child, names its
`Msg`, `Cmd` and `Out` and what they carry, calls its `update` and its view, and reads it through
its queries delegates (COMP-5, COMP-7): a query takes `&self` and plain data, changes nothing, and
gives plain data, never a part of the model. A read of a public field of the child, a call that
changes it or gives a part of it, and a read of a grandchild past the child or of a sibling break
COMP-2; the private fields of the model make most of them fail to compile.

A model that the root changes through its methods and public fields, with no `update` of its own,
ties the root to each of them. WHEN the model gets its own `update`, each of those ties becomes a
delegation (`<name>::{Msg, Out, Cmd}`). So a model of `app/` that is no component yet can be the
bigger win of a move: count the places of the root that reach into it before you choose.

## 5. `update`

`pub fn update(&mut self, msg: Msg) -> Vec<Out>` changes the model in place (MODEL-4) and does no
IO (CORE-1). Methods of the model that share no field are two structs (COMP-1). The core crate
cannot name a module of IO (CORE-1, ADR 0049).

## 6. The view

A `view` or a `draw` that only reads the model (VIEW-1) and draws into a `&mut Frame`, or gives a
value that is no reference, option, number or text (COMP-1).

## 7. The variant of the parent that wraps the message

The parent gets one variant that wraps the message of the child, `Msg::<Name>(<name>::Msg)`, and
gives the content to the child and does nothing more with it (COMP-5). It changes the child only
with a message to its `update` (COMP-11). A move takes each flat variant of the parent that
belongs to the component into its `Msg`. A group may keep messages of its own
([ADR 0048](../../docs/architecture/decisions/0048-opaque-modules-and-decisions-with-their-data.md),
rule 3).

## 8. The command and its answer

The component asks with an out-message that carries its command type (`lsp::Out::Do(LspCmd)`); each
parent passes it up in its own `Out` (`agent::Out::Board(board_link::Out)`,
`codenav::Out::Ask(codenav::Cmd::Lsp(c))`), and the root turns it into one variant of its `Cmd`
(`Cmd::Code(c)`). `crates/zendo-runtime/src/runtime/perform.rs` gives that variant to one function for the
owner, which answers with one variant of the root `Msg` (`Msg::code(lsp::News)`).
Where the runtime needs data that only the root holds (`app.cfg`), the root variant carries it as a
field beside the child's command (`Cmd::Tips { ask, layers }`); the child does not name the type of
that data. Where a command carries a constant of a module of IO (a question or a mark of
`setup::answers`), the child names a data enum in its place
(`codex_trust::Question { Trust, Recipe(terminal) }`) and the runtime maps it to the constant: the
core then names no module of IO, which its crate cannot reach (ADR 0049). The root gives the answer
down, each parent wrapping it in the message of its child
(`agent::Msg::Board(board_link::Msg::News(n))`), so the runtime does not know where the component is
(COMP-6). A command that fills a field holds its ticket, and the answer returns it (TICKET-4);
`update` applies it only while the model waits for it (TICKET-1).

The runtime names the core only through the messages, the commands, the subscriptions with what
they carry, the seam of the root and the queries (CORE-3); the handlers of the root are
`pub(in crate::core)`. A test of the runtime and an integration test of `tests/` send the message
of the component or press the key of the user, and read the model through a query.

A command that a service of the runtime takes (`Music`, `Term`, `Find`, the send of `Lsp`) goes
through `Services::take` in `crates/zendo-runtime/src/runtime/services.rs`, which gives it to the one function
of its owner; `perform.rs` keeps an arm with no answer for it. A helper of the test driver for the
component (such as `music_msg` in `crates/zendo-runtime/src/runtime/driver_msgs.rs`) calls no function of the
core: it sends `Msg::<Name>(…)` with `send`. A
request of the driver with no key (open a file, end a visit) is a message of the child that owns the
work, which passes it up to the root; a message of a child of the docs group goes in plain data
(`docs::News::Plain`), since the root `Msg` is `Send`. It is the one news that is a request of a
test, not a fact of the runtime: its `PlainMsg` narrows the message of each child to the requests
that a test sends (`EditorPlain`, `LibraryPlain` and the others, with `TryFrom`), never a message of
the group itself, as a write or the follow of a move, nor a text or a line that a child saves, nor
the path of a file that a delete, a rename or a move changes, nor a news of the runtime: a test
types a text with the keys and selects the row of a file action in the tree. Three messages that
the core composes keep a plain form, as they write nothing: the render of the rows of the read view
(`Document`), the ask of annotations (`AskAnnotations`) and the keep of a document as it is after
its move to spec (`KeepAsIs`). A new request of a test goes into the plain form of its child.

A variant that moves or gets a new name changes these places with it:

- the kind of the message in `crates/zendo-core/src/core/app/msg_kind.rs`;
- `STARTS` in `crates/zendo-runtime/src/runtime/terminal_scenario_tests.rs`, the answers of the start, by that
  kind;
- `crates/zendo-core/src/core/app/cmd_order.rs`, the lane of each command;
- each test that sends the old variant: `cargo build --tests` names them.

Each answer of the runtime has a ticket, or a reason why no older answer can take the place of a
newer one (TICKET-1); review holds it, no check (ADR 0050).

A variant whose name stays (`Msg::Codex` that wraps `codex_trust::Msg` in place of a flat type)
needs no edit of `msg_kind.rs`, `cmd_order.rs` or `STARTS`, but its reason may change: the reason
tells what the answer carries and how it holds back a late one.

## 9. A test of the component alone

`crates/zendo-core/src/core/<name>_tests.rs`, declared with `#[cfg(test)] #[path = "<name>_tests.rs"] mod tests;`.
Each test gives the model and a message, and checks the model and the out-messages, with no
other component (COMP-4); it names only the component, its children and `core::shared`.

## 10. Keep the rules of ADR 0048

The rules of
[ADR 0048](../../docs/architecture/decisions/0048-opaque-modules-and-decisions-with-their-data.md)
come first:

1. **Opaque modules.** The model and the state that it holds keep their fields private, also from
   the rest of the component, and expose `pub fn`s. A plain value record (each field visible, no
   `&mut self` method) is a fact; a struct of `shared` that the state holds is state of its holder
   for rule 1, and a read of it names no component for rule 2. A read through a `pub fn` is no
   decision.
2. **Decisions live with their data.** A function that gives a `Cmd`, a `Msg` or an out-message
   (also into `&mut Commands`, wrapped in a result enum of the module, or as a message of any
   component given to an `update`) from the state of component X lives in X, the component that
   owns the data; a call of a forward of X (its whole result is the message) is no read. A message
   is a type named `…Cmd`, `…Msg` or `…Out` of a component, or such an enum of `shared`
   (`shared::agent::Cmd`); a record struct of `shared` is none.
3. **Components only for local state.** A nested model, `Msg` and `update` with out-messages is
   for truly local state (a picker, a dropdown, a terminal); other parts are modules called from
   one `update`. The existing groups stay; add no group only for the rules.

The architecture note of the pull request
([template](../../docs/guides/templates/architecture-note.md)) names the components that the change
adds or moves, each new `pub` item and each new tie between components, and its verdict against
these rules.

A move changes no snapshot. A new panel gets a snapshot scenario (`AGENTS.md`, section Visual
evidence: `SCENARIOS` of `tests/evidence/snapshots.rs`). A moved file is each file of the component
(`crates/zendo-core/src/core/<name>.rs`, its `_tests.rs` and its folder) and each file that a moved type left: format
them with `cargo +1.100.1 fmt`, and check with `cargo +1.100.1 fmt --all -- --check`, as CI does.

## 11. Rules from the reviews of #187

- The router of the parent has an arm for each `Out`, and no arm drops one. WHEN a function of the
  parent sends a message and takes the answer back from the same call, the router gives the answer
  to that function (`scroll_lines` waits for `Out::Lines`); an answer that no function waits for
  goes to the fallback of the core.
- A child takes the time that the message of the root brought (MSG-3) as a parameter of `update`
  (`update(msg, at)`), as `agent::update(msg, at)` does, not as a field of its messages.
- A bound that a module of IO knows (the count of the slots of `session`) comes from the parent as
  data (`Attention::new(sound, config, slots)`); the child names no module of IO.
- A message that only the test driver sends says so in the reason of its answer (TICKET-1).
- A test fails on the old code or on the defect that it guards: break the code on purpose once,
  and see it fail.
