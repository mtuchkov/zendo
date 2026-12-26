---
name: tea-component
description: Use before you add a component to crates/zendo-core/src/core of zendo or move a part of the core into a component of its own (issue #187), and whenever crates/zendo-checks/tests/governance/app_graph.rs fails on a key tea_*. The steps give the component the shape that the TEA keys of tests/graph-baseline.toml check, so that the governance test passes without a fix of the shape.
---

# Add or move a TEA component

A component of `crates/zendo-core/src/core` has its own model, messages, out-messages, `update`, view and tests
([Components](../../docs/zendo/internals/components.md),
[Core and runtime](../../docs/zendo/internals/core-and-runtime.md)). Each step names the key of
`tests/graph-baseline.toml` that checks it. Work test first, and end with the full check of
`AGENTS.md`, section Tests.

## The rule of the user (#229, 2026-12-13)

"The agent shall not add an exception, raise a number, or widen a list of a governance check to
make the check pass. IF a change cannot pass a check, THEN the agent shall stop and ask the user
(this is already the rule of the core; it now covers every governance check). WHERE the user asked
directly in the session to work autonomously, the agent shall not stop to ask: it shall change the
code so that the check passes, and IF that does not fit in the task, THEN it shall create an issue
for the rest (type, priority, sub-issue of the epic), leave the check as it is, and go on with the
plan."

So no number of `tests/graph-baseline.toml` or `tests/core-baseline.toml` goes up.

## 1. Read the component tree

Read "Component tree" in `tests/app-graph.md`: each component under its parent (the deepest
component that holds its model in a field, else the root). Put the component under the nearest
common parent of the components that it talks to (COMP-8). A parent that only passes messages
needs a reason (COMP-10); a rule across children lives in their parent (COMP-9).

## 2. The model

A module `crates/zendo-core/src/core/<name>.rs`, declared in `crates/zendo-core/src/core/mod.rs`. The model is a struct with private
fields, data only: no channel, handle, file, lock, cell or atomic (MODEL-2). Only its `update`
changes it (MODEL-3). A field that a command fills is a `Latest<T>` of `core::shared`
(TICKET-2). The parent holds the model in a field.

Key: `tea_components_without_shape` (COMP-1): a model is a type with an `update`.

## 3. `Msg`

An enum `Msg`, exported as `core::<name>::Msg`, lists each event that changes the model: a key
action, a click, a paste, an answer, a tick. A message holds data only (MSG-6). Key:
`tea_components_without_shape` (COMP-1).

## 4. `Out`, for what the parent decides

WHEN an event needs a change in another component, `update` returns an `Out` that tells what
occurred, such as `Out::FileDeleted(path)` (COMP-3). The parent matches it and gives its other
children their own messages (COMP-7). The component names no type of its parent, a sibling or
the root, changes no model but its own, and reads another model only through its `pub fn`s
(COMP-2, ADR 0048).

Keys: `graph_core_cross_edges` (COMP-2), and `tea_edges_past_the_parent` (COMP-2, COMP-7, COMP-8)
and `graph_foreign_reads` (COMP-2) as information with no gate (section 10). Where the parent is the
root, `tea_edges_through_the_root` (COMP-8, #301) counts each pair (A, B) of children of the root
where an arm of the root on an out-message of A (an `Out`, or what the `update` of A gives), or an
`if` or a `match` on the value of the `update` of A, gives B a message or changes it: children that
exchange out-messages get a parent of their own under the root. A parent that holds the model of its
child, names its `Msg`, `Cmd` and `Out` and what they carry, calls its `update` and its view, reads
it through its queries, and reads the value of its view or of a query where that value is a fact
(section 11) adds to none of them. The types that a view or a query of the child takes as a
parameter that is a fact and where no type that it reaches is held by a model of the child, but an
enum with no field, with what they hold, are a part of the same interface as the payloads of `Msg`:
the parent names, holds and builds them freely, also by a call of an associated function of such a
type by its path (`c::Screen::of(1)`, `side::Screen`, #254). A query is a method of the model of the
child, in the code of the child, that takes `&self` and facts, no `&mut`, no callback and no type
parameter, and gives a fact, not a model: a value of std (a flag, a number, a text, a path, a time,
a date, and an option, a result, a tuple, a slice, a `Vec`, a set or a map of them), or a type of
the child or of `shared` by value that holds no borrow, no trait and no function, and reaches no
model, no type that the model holds but an enum with no field, and no other component. A model that
implements `Deref` and a generic `impl` block give no query. A name gives a query only if each
method of the model with that name is a query, also a default method of a trait and a method of a
blanket impl. A read of a public field of the child, a call that changes it or gives a part of it
(`&Inner`, `View<'_>`, `&Vec<Item>`, a copy of a field, an iterator), a call that takes a callback,
the view of a grandchild that the child forwards, and a read of a grandchild past the child or of a
sibling still count, also through a parameter. So does a parameter type of a view that is no fact (a
borrow, a part of a model of the child, a type behind a reference), a parameter type of a method
that is no view and no query (one that changes the child, a view of the unit tests), and a parameter
type that a grandparent, a sibling or the runtime names.

A model that the root changes through its methods and public fields, with no `update` of its own,
gives the root an edge into each of them. WHEN the model gets its own `update`, each of those
edges becomes a delegation (`→ <name>::{Msg, Out, Cmd}`), and the edges go: `codex_trust` lowered
`graph_core_cross_edges` by 13. So a model of `app/` that is no component yet can be the bigger
win of a move: count the edges of the root into it before you choose.

## 5. `update`

`pub fn update(&mut self, msg: Msg) -> Vec<Out>` changes the model in place (MODEL-4) and does no
IO (CORE-1). Methods of the model that share no field are two structs. Keys:
`tea_components_without_shape` (COMP-1), `graph_split_structs` (COMP-1); the core crate cannot
name a module of IO (CORE-1, ADR 0049).

## 6. The view

A `view` or a `draw` that only reads the model (VIEW-1) and draws into a `&mut Frame`, or gives a
value that is no reference, option, number or text. Key: `tea_components_without_shape` (COMP-1).

## 7. The variant of the parent that wraps the message

The parent gets one variant that wraps the message of the child, `Msg::<Name>(<name>::Msg)`, and
gives the content to the child and does nothing more with it (COMP-5). It changes the child only
with a message to its `update` (COMP-11). A move takes each flat variant of the parent that
belongs to the component into its `Msg`. A group may keep messages of its own
([ADR 0048](../../docs/architecture/decisions/0048-opaque-modules-and-decisions-with-their-data.md),
rule 3): no key counts a variant of a parent that wraps no message of a child.

## 8. The command and its answer

The component asks with an out-message that carries its command type (`lsp::Out::Do(LspCmd)`); each
parent passes it up in its own `Out` (`agent::Out::Board(board_link::Out)`,
`codenav::Out::Ask(codenav::Cmd::Lsp(c))`), and the root turns it into one variant of its `Cmd`
(`Cmd::Code(c)`). `crates/zendo-runtime/src/runtime/platform/perform.rs` gives that variant to one function for the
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

Keys:

- `tea_runtime_past_update` (CORE-3) counts a path of `crates/zendo-runtime/src/runtime` into the core past the
  messages, the commands, the subscriptions with what they carry, the seam and the queries.
- `tea_tests_past_update` (CORE-3) counts the calls of free functions of the core past that seam
  in the unit tests of `crates/zendo-runtime/src/runtime` and in the integration tests of `tests/`: a test of the
  component sends its message or presses the key of the user, and reads the model through a query.
- `graph_cross_edges` (COMP-2, CORE-1) counts an edge of `crates/zendo-runtime/src/runtime` into the core past that
  seam; the command and the answer of the component add none.

A command that a service of the runtime takes (`Music`, `Term`, `Find`, the send of `Lsp`) goes
through `Services::take` in `crates/zendo-runtime/src/runtime/platform/services.rs`, which gives it to the one function
of its owner; `perform.rs` keeps an arm with no answer for it. A helper of the test driver for the
component (such as `music_msg` in `crates/zendo-runtime/src/runtime/platform/driver_msgs.rs`) calls no function of the
core: it sends `Msg::<Name>(…)` with `send`, and the line of `tea_runtime_past_update` goes. A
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

- `NAMED`, beside `each_answer_of_the_runtime_has_a_ticket_or_a_reason` in
  `crates/zendo-checks/tests/governance/core_update.rs`, the list of the answers of the runtime with their reason; the
  list stays in alphabetical order, so a new name goes to its place;
- the kind of the message in `crates/zendo-core/src/core/app/msg_kind.rs`;
- `STARTS` in `crates/zendo-runtime/src/runtime/platform/terminal_scenario_tests.rs`, the answers of the start, by that
  kind;
- `crates/zendo-core/src/core/app/cmd_order.rs`, the lane of each command;
- each test that sends the old variant: `cargo build --tests` names them.

A variant whose name stays (`Msg::Codex` that wraps `codex_trust::Msg` in place of a flat type)
needs no edit of `msg_kind.rs`, `cmd_order.rs` or `STARTS`, but its reason in `NAMED` may: the
reason tells what the answer carries and how it holds back a late one.

## 9. A test of the component alone

`crates/zendo-core/src/core/<name>_tests.rs`, declared with `#[cfg(test)] #[path = "<name>_tests.rs"] mod tests;`.
Each test gives the model and a message, and checks the model and the out-messages, with no
other component (COMP-4); it names only the component, its children and `core::shared`. Key:
`tea_components_without_alone_test` (COMP-4).

## 10. Lower the numbers in the same commit

The rules of
[ADR 0048](../../docs/architecture/decisions/0048-opaque-modules-and-decisions-with-their-data.md)
come first:

1. **Opaque modules.** The model and the state that it holds keep their fields private, also from
   the rest of the component, and expose `pub fn`s. A plain value record (each field visible, no
   `&mut self` method) is a fact; a struct of `shared` that the state holds is state of its holder
   for rule 1, and a read of it names no component for rule 2. A read through a `pub fn` is no
   decision, and `graph_core_cross_edges` still counts it across components, but for a parent
   through the query of its child. Key: `graph_public_model_fields`, goal 0.
2. **Decisions live with their data.** A function that gives a `Cmd`, a `Msg` or an out-message
   (also into `&mut Commands`, wrapped in a result enum of the module, or as a message of any
   component given to an `update`) from the state of component X lives in X, the component that
   owns the data; a call of a forward of X (its whole result is the message) is no read. A message
   is a type named `…Cmd`, `…Msg` or `…Out` of a component, or such an enum of `shared`
   (`shared::agent::Cmd`); a record struct of `shared` is none. Key:
   `graph_decisions_outside_owner`.
3. **Components only for local state.** A nested model, `Msg` and `update` with out-messages is
   for truly local state (a picker, a dropdown, a terminal); other parts are modules called from
   one `update`. The existing groups stay; add no group only for the rules.

`tea_edges_past_the_parent` and `graph_foreign_reads` are information: the report lists their items
and the table `[information]` of `tests/graph-baseline.toml` names them, with no number. The
pillars of #363 (ADR 0045) come next under these rules.

1. Run `cargo nextest run -p zendo-checks --test governance the_numbers_of_the_graph`. A failure names each new
   item with its place and its fix: fix it in the code, and run again until no item is new.
   A type that moves between two top modules of `src/` (into the core from `crates/zendo-runtime/src/docs`, say) can
   show new items while the count of the key goes down: the modules that use the type now name
   its new home. Move the rest that uses it as well. Or, when no key goes up, keep the change:
   name each new item in the pull request, and create an issue for the move that stays (type,
   priority, sub-issue of the epic). A key that goes up is no option.
2. Lower each gating key whose count went down to the count in `tests/graph-baseline.toml`, and
   delete a line at 0: the key is then strict. The same holds for `tests/core-baseline.toml`.
3. Run the test with `ZENDO_UPDATE_GRAPH=1`: it writes `tests/app-graph.md` and
   `tests/app-graph.dot`. Run it again without it: it passes.
4. Commit the baselines, the report and the full graph with the change. The pull request names
   each edge between components that it adds or removes.

A move changes no snapshot. A new panel gets a snapshot scenario (`AGENTS.md`, section Visual
evidence: `SCENARIOS` of `tests/evidence/snapshots.rs`). A moved file is each file of the component
(`crates/zendo-core/src/core/<name>.rs`, its `_tests.rs` and its folder) and each file that a moved type left: format
them with `cargo +1.100.1 fmt`, and check with `cargo +1.100.1 fmt --all -- --check`, as CI does.
`crates/zendo-checks/tests/governance/app_graph.rs` checks that this skill names each key `tea_*` and no key that the
baseline does not have.

## 11. A count goes down only by a change of the design

The graph reads the source with no types of its own, so some code hides an edge from it. A critic
rejects a lower count that comes from such code. Each of these came up in a review of #187:

- A name that a pattern binds has a type for the graph only where the pattern names a known variant
  or struct: in a `let`, a `match` arm, an `if let`, a `while let`, a closure parameter or a `for`
  loop, the name has the type of its field, and a field read or a method call through it reads that
  type, as through a field chain. A pattern of a struct reads each field that it binds, as `x.field`
  does; a pattern of a variant reads nothing of its enum. The graph does not see a variant that a
  `use Enum::*` brings alone, a pattern in a parameter of a function, a name of a pattern that is no
  bare name under a type annotation other than `_`, the value of a call whose type the graph cannot
  know (the next item) or of an `if`, and a block that does more than give a value: the reads
  through such a name give no edge. A `let` that binds the name of a parameter again to such a value
  hides the parameter (`let out = if done { a } else { out };`). A `let`, an arm, an `if let` or a
  `while let` whose pattern is a bare name keeps the type of another name or of a struct expression
  that it binds (`let b = &mut *b;`, `let v = T { ..*v };`). Under a type annotation, also of a
  closure parameter, the name holds the annotated type, as a parameter does, or keeps what the graph
  knows of a value of that type or under an inferred type (`&_`); an annotation that names no type
  of the code (`&str`, `&dyn T`) hides the name. Bind the value with a `let`, a `match` or an `if
  let` and a pattern of a known variant or struct, where the graph sees each read. A typed parameter
  makes only its field reads visible: a method call on it reads nothing unless its type is a model
  of another component (#254).
- The value of a call of a method or of a free function of the program has the type that it gives
  where the graph knows the type of the receiver and the methods of that name in the `impl` blocks
  of that type agree on one type of the code (a plain path, through `&`, `&mut`, `Box`, `Rc` and
  `Arc`, or `Self`): a field read or a method call on it reads that type, as through a field chain,
  also along a chain of calls (`seen(pass).reader().scroll()`, `app.docs.writer().mode()`). The graph
  does not type a call through a type parameter, an associated type, a method of a trait that the
  type does not implement in the code, a name that two blocks give different types, an option, a
  result, a tuple or a `Vec`, an associated function (`T::new(..)`), nor a call of a closure or a
  parameter that is bound in its scope. A method call on a value of the type of the parameter that
  its chain starts from (`p.again().m()`, also `let q = p.again(); q.m()`) reads nothing, as `p.m()`
  does (#254). The direct parent reads freely the call of a view or of a query of its child (step
  4), and each read on the value of that call or on a part of it (a field chain or a pattern), also
  through a name bound to it by a `let`, a type annotation, an alias or a tuple, where that value is
  plain data of the child by the rule of a fact: a value of the child or of `shared` with no borrow,
  no trait and no function, that reaches no model, no type that a model of the child holds and no
  type outside the child and `shared`. A view that gives a borrow (`View<'_>`), a type of another
  component, or a copy of the state of the model (`Pointer::view() -> Gesture` with its getters)
  gives the parent a read for each field or getter that it reads; the value of any view or query
  gives one to a grandparent, a sibling or the runtime, and so does a plain value of the child that
  another method gives, also where the code may change a name that held the value of a view: an
  assignment to it or to a part of it, or a `&mut` of it. The view gives only what the screen draws,
  as plain data; each decision that the parent took from a getter becomes a message of the child and
  an `Out` (`Release` → `Out::Released`).
- A typed parameter that becomes a tuple of numbers drops an edge and keeps the reads. A struct of
  the callee with only the values that it needs (`ScreenCells` of `code_comments`) drops the edge
  alike; it is the real change because it names what the callee needs. Say in the pull request why
  the callee needs no more. A struct of the child that its view or its query takes as a fact is a
  part of the delegation interface (step 4), so the view needs no loose plain parameters in its
  place to drop the edge of its parent.
- The graph sees a read, a call and a name inside a common macro of std (`vec!`, the format
  family, `write!`, the asserts, `matches!`) as outside it, but not inside a macro of the program
  or of another crate (#251): a read that moves into or out of such a macro changes
  `graph_split_structs` and the other keys with no change of the design. Say so in the pull
  request.
- `tea_edges_through_the_root` (#301) does not see a route of the root in these forms: the value
  of an `update` bound by a `let` before the `if` or the `match` that decides
  (`let used = fonts_msg(..); if !used {..}`); a local name bound to `app` or to a field
  (`let a = &mut *app;`, `let d = &mut app.docs;`); a method of a struct of the root called
  through a field (`app.machine.x()`) or a method called by its path (`App::m(app)`,
  `Self::m(..)`); an assignment to a public field of the model of B (`app.b.x = ..`); a free
  function of B that takes `&mut` its model (`b::f(&mut app.b)`); a call inside a macro
  of the program; a direct call that becomes a variant of the root `Msg` that the root routes by
  its content, where that variant carries no message of B, or a helper that moves into
  `core::app::step` with a parameter of the root `Msg` and that `step::update` reaches by its
  calls; the value of an `update` given back through a `&mut` parameter, or through a helper that
  gives nothing; and an `update` changed to give nothing, with a query that the root reads right
  after it in place of its out-message (`app.b.update(m); if app.b.took() {..}`). A route that
  moves into such a form lowers the key with no change of the design.

Some rules came up with them:

- The router of the parent has an arm for each `Out`, and no arm drops one. WHEN a function of the
  parent sends a message and takes the answer back from the same call, the router gives the answer
  to that function (`scroll_lines` waits for `Out::Lines`); an answer that no function waits for
  goes to the fallback of the core.
- A child takes the time that the message of the root brought (MSG-3) as a parameter of `update`
  (`update(msg, at)`), as `agent::update(msg, at)` does, not as a field of its messages.
- A bound that a module of IO knows (the count of the slots of `session`) comes from the parent as
  data (`Attention::new(sound, config, slots)`); the child names no module of IO.
- A message that only the test driver sends has a reason in `NAMED` that says so.
- A test fails on the old code or on the defect that it guards: break the code on purpose once,
  and see it fail.
