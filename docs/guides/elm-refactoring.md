---
status: "draft"
date: "2026-12-18"
note: "A generic guide of The Elm Architecture (TEA), recorded on the decision of the user of 2026-12-18. It names no requirement."
---

# Refactoring toward The Elm Architecture

When a decision needs the state of more than one component, it has four homes. Choose by who owns
the fact and how soon the answer is needed, not by habit.

An *out-message* is the third result of the `update` of a child, beside its model and its
commands: a value that the child returns to its parent, which decides what follows (the `OutMsg`
pattern of nested TEA).

## 1. The nearest common parent decides

A parent holds the models of its children. It reads a child only through what the child
publishes (pattern 4), and it changes a child only with a message to that child. A decision
that needs two children lives in their nearest common parent: it sends each child its message and
turns the out-message of one child into a message of the other.

- Fits: a decision between two siblings, such as a list and its detail pane.
- Not: a parent that reads a grandchild past its child; a root that decides what only one subtree
  needs.

## 2. A shared context passed down

Facts that many components read and none of their readers owns, such as the signed-in user or the
settings, live in a context that their common ancestor, often the root, holds and passes, read
only, to the `update` and the `view` of each child. A child asks for a change with an
out-message; only that ancestor changes the context. Its type lives in a module of its own, not in
the module of the ancestor, so a child names no type of the ancestor or of its parent. This is the
`Shared` record of elm-spa.

- Fits: a read-only fact used across the tree.
- Not: a fact that one child owns; that child publishes it (pattern 4).

## 3. A service component

A child with its own model keeps state for several requesters, such as a cache or an index, and
answers their requests. A request and its answer travel as out-messages that the common parent
routes; the answer names the request. A plain load needs no service: it stays a command.

- Fits: state that several components ask about and none of them owns.
- Not: a fact that the `view` needs in every frame: the request and the answer add a round trip.

## 4. A fact published by its owner

The owner computes a plain fact in its `update`, such as "the form has unsaved input", and
publishes it through a small query on its model, or as a value that its view function returns
next to what it draws. Only the parent calls the query; it passes the fact to other readers in a
message or as an argument. A reader takes the fact, not the model.

- Fits: a yes or no, a count, a short text that others decide on.
- Not: a reference to the whole model under another name; the reader still depends on all of it.

Each pattern keeps one owner for each piece of state, and sends changes as messages.
