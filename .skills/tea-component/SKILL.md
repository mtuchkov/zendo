---
name: tea-component
description: Use before you add a component to src/core of zendo or move a part of the core into a component of its own (issue #187), and whenever tests/governance/app_graph.rs fails on a key tea_*. The steps give the component the shape that the TEA keys of tests/graph-baseline.toml check, so that the governance test passes without a fix of the shape.
---

# Add or move a TEA component

A component of `src/core` has its own model, messages, out-messages, `update`, view and tests
([Components](../../docs/zendo/internals/components.md),
[Core and runtime](../../docs/zendo/internals/core-and-runtime.md)). Each step names the key of
`tests/graph-baseline.toml` that checks it. Work test first.

## The rule of the user (#229, 2026-12-13)

Never pass a check by an exception, a raised number or a widened list: no number of
`tests/graph-baseline.toml` or `tests/core-baseline.toml` goes up, and no name goes into
`[tea_flat_messages_kept]` or another list of `tests/governance/`. IF a step cannot keep a rule,
THEN stop and ask the user. WHERE the user asked to work autonomously, change the code until the
check passes, and IF that does not fit in the task, THEN create an issue for the rest and leave
the check as it is.

## 1. Read the component tree

Read the section "Component tree" of `tests/app-graph.md`: each component under its parent, with
its model, its messages and its out-messages. The parent of a component is the deepest component
that holds its model in a field of a struct; a component that no other one holds is a child of the
root.

Put the component under the nearest common parent of the components that it talks to (COMP-8).
Add a parent that only passes messages only to keep out-messages away from the root or to relieve
a parent with too many children (COMP-10). A rule across children lives in their parent (COMP-9).

## 2. The model

The component is a module `src/core/<name>.rs` (a folder `src/core/<name>/` for its parts),
declared in `src/core/mod.rs`. Its model is a struct with private fields, data only: no channel,
handle, file, lock, cell or atomic (MODEL-2). Only its `update` changes it, as the answer to a
message (MODEL-3). A field that a command fills is a `Latest<T>` of `core::shared` (TICKET-2). The
parent holds the model in a field of its own model.

Key: `tea_components_without_shape` (COMP-1) counts a component with no model (no type with an
`update`), no `Msg`, no `update` or no view.

## 3. `Msg`

One enum whose name ends with `Msg` lists each event that changes the model: an action of a key, a
click, a paste, the answer of a command, a tick. A message holds data only (MSG-6). Key:
`tea_components_without_shape` (COMP-1).

## 4. `Out`, for what the parent decides

WHEN an event needs a change in another component, `update` returns an `Out` that tells what
occurred, such as `Out::FileDeleted(path)`, and names no other component (COMP-3). The parent
matches each `Out` and gives its other children their own messages: the links between components
live only in the nearest common parent (COMP-7).

The component names no type of its parent, of a sibling or of the root, and reads no model but its
own (COMP-2). Keys: `tea_edges_past_the_parent` (COMP-2, COMP-7, COMP-8), `graph_core_cross_edges`
and `graph_foreign_reads` (COMP-2).

## 5. `update`

`pub fn update(&mut self, msg: Msg)` changes the model in place (MODEL-4) and gives the parent its
out-messages and its commands. It does no IO (CORE-1): an effect is a command. Keep the methods of
the model on shared fields: methods that fall into groups with no common field are two structs.
Keys: `tea_components_without_shape` (COMP-1), `graph_split_structs` (COMP-1), and
`graph_core_to_io` (CORE-1) for an edge into a module that does IO.

## 6. The view

A `view` or a `draw` that only reads the model (VIEW-1): it draws into a `&mut Frame`, or gives a
value that is no reference, no option, no number and no text. A getter named `view` is no view.
Key: `tea_components_without_shape` (COMP-1).

## 7. The variant of the parent that wraps the message

The parent gets one variant that wraps the whole message of the child, `Msg::<Name>(<name>::Msg)`,
and its `update` gives the content to the child and does nothing more with it (COMP-5). The parent
changes the child only with a message to its `update` (COMP-11): keys, clicks, pastes and answers
reach the child as its own messages. WHEN you move a component, each flat variant of the parent
that belongs to it moves into its `Msg`. Key: `tea_flat_messages` (COMP-5) counts each variant of
the `Msg` and the `Cmd` of a parent that wraps no type of a child.

## 8. The command and its answer

The component has its own command type, and the `Cmd` of the parent wraps it in one variant, such
as `Cmd::<Name>(<name>::Cmd)`. A command that fills a field holds the ticket of the field, and its
answer returns it (TICKET-4). The runtime gives the result as a `Msg` of the component, which the
parent wraps, and does not know where the component is in the tree (COMP-6). `update` applies the
answer only while the model still waits for it (TICKET-1). `src/runtime/perform.rs` gives the
command to one function for that owner.

The runtime names only the messages, the commands, the subscriptions, the seam of the root and the
queries that read a model and change nothing (CORE-3). Keys: `tea_flat_messages` (COMP-5) and
`tea_runtime_past_update` (CORE-3).

## 9. A test of the component alone

`src/core/<name>_tests.rs`, declared with `#[cfg(test)] #[path = "<name>_tests.rs"] mod tests;`.
Each test gives the model and a message, and checks the model, the commands and the out-messages,
with no other component (COMP-4); it names only the component, its children and `core::shared`,
and the requirements that it verifies. Key: `tea_components_without_alone_test` (COMP-4).

## 10. Lower the numbers in the same commit

1. Run `ZENDO_UPDATE_GRAPH=1 cargo nextest run --test governance the_numbers_of_the_graph`: it
   writes `tests/app-graph.md` and `tests/app-graph.dot`.
2. A failure names the key, its requirement, each new item at its place with its fix, and each
   removed item. Fix each new item in the code.
3. Lower each key whose count went down to the count in `tests/graph-baseline.toml`, and delete a
   line at 0: the key is then strict. The same holds for `tests/core-baseline.toml`.
4. Commit the baselines, the report and the full graph with the change. The pull request names each
   edge between components that the change adds or removes, and the boyscout review starts from
   that diff (`.skills/zendo-boyscout/SKILL.md`).

A move changes no snapshot. A moved file of `tests/unformatted-files.txt` is formatted, and its
line goes.

Then run the full check of `AGENTS.md`, section Tests. `tests/governance/app_graph.rs` checks
that this skill names each key `tea_*` and no key that the baseline does not have.
