---
status: "implemented"
approved: "2026-11-29"
revision: "1"
date: "2026-11-21"
parent: "internals.md"
prev: "commands.md"
next: "view.md"
level: "the model as the one place of the state: what it holds, who changes it, and its shape"
note: "From the chapter The model (Model) of the zendo book, the target architecture (User, 2026-11-20). On 2026-12-08 the user asked for its acceptance tests; with them in the code, the status is implemented. In step R1 of the plan of real boundaries (#177, 2026-12-26) the compiler took over the text checks of MODEL-2 and MODEL-3 (ADR 0050): a type pin and the clippy file of the core for MODEL-2, the visibility of the models for MODEL-3; the requirements did not change."
---

# The model

Sources: the chapter [The model (Model)](../../book/04-model.md) of the zendo book.

Parent: [Internals of the TUI](internals.md).

## All the state in one place

The model holds all the state of the application: the open documents, the cursor, the selection,
the chats, the mode, the size of the screen, and the write queue. If a thing has an effect on what
the user sees, then it is in the model. The screen keeps no state of its own
([VIEW-3](view.md)), so the screen and the data cannot differ.

**The model is data only.** The handle of the agent, a PTY, the find thread: these live in the
runtime and in the services. The model keeps only what is known about them: "the agent is
connected", "session 3 is busy", "search number 17 runs".

**The model changes in place.** `update` gets `&mut Model` and changes it directly, because a new
copy of a large document for each message is slow. A pure core means "no IO and no clock"
([CORE-1](core-and-runtime.md)), not "no change of data". The order stays strict: only `update`
changes the model, and only as the response to a message.

## The shape prevents errors

A state that cannot exist does not compile. The float exists only in write mode, so it is inside
the variant of that mode:

```rust
enum Mode {
    Read { cursor: Cursor, sel: Option<Selection> },
    Write { editor: Editor, float: Option<Float> },
}
```

No code checks "the mode is Read, and the float is open": the model cannot hold that state.

The model is large, so it is a tree of parts: see [Components](components.md).

## Architecturally significant requirements

| ID | Pattern | Requirement | Source |
| -- | ------- | ----------- | ------ |
| MODEL-1 | Ubiquitous | The model shall hold all the state that has an effect on what the user sees, and shall be the only source of that state. | User, 2026-11-20 |
| MODEL-2 | Ubiquitous | The model shall be data only: it shall hold no channel, no handle of a task, a thread or a process, and no file. | User, 2026-11-20 |
| MODEL-3 | Ubiquitous | Only `update` shall change the model, and only as the response to a message. | User, 2026-11-20 |

### Acceptance tests

**`a_copy_of_the_model_gives_the_same_screen`** (unit test, `tests/ui_panes/view.rs`; verifies
MODEL-1)

- Given the model at the end of a scenario with an open document, a selection and a chat.
- When the test copies the model and draws the copy with the same cache and the same time.
- Then the screen of the copy is equal to the screen of the scenario.

**`the_model_holds_no_handle`** (unit test, `crates/zendo-core/src/core/app/mod_tests.rs`, a type
pin (ADR 0050); verifies MODEL-2)

- Given the parts of the model of the root, and the clippy file of the core.
- When the test pins each part but the docs and the agent to `Sync`, and clippy reads the core
  with the forbid of `disallowed_types`.
- Then the build refuses a cell, a channel, a handle of a thread or a process, and a file in them.

MODEL-3 has no acceptance test (ADR 0050): the private fields of each model, the restricted
visibility of the functions that change it, the narrow interface of the root and the type pins of
the view hold it where the compiler sees it (E0616, E0603, E0308). A new `pub` function that
changes a model is a known limit that review holds.

## Detailed requirements

| ID | Pattern | Requirement | Source |
| -- | ------- | ----------- | ------ |
| MODEL-4 | Ubiquitous | `update` shall change the model in place and shall not build a new model for each message. | User, 2026-11-20 |
| MODEL-5 | Ubiquitous | For a thing of the runtime or of a service, the model shall keep only what is known about it, such as "connected", "busy", or the number of the search that runs. | User, 2026-11-20 |
| MODEL-6 | Ubiquitous | The types of the model shall not be able to hold a state that cannot exist: data that exists only in one mode shall be inside the variant of that mode. | User, 2026-11-20 |
| MODEL-7 | Ubiquitous | The model of a thread shall hold the wrapped rows of each item and the ranges of their kinds at the width of the chat pane, and the view shall draw the rows of its window from them and shall change none. | User, 2026-12-03 |
