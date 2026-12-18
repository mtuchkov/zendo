---
status: "draft"
date: "2026-12-18"
note: "A generic guide of The Elm Architecture (TEA), recorded on the decision of the user of 2026-12-18. It names no requirement."
---

# Refactoring toward The Elm Architecture

When a decision needs the state of more than one component, it has four standard homes. Choose by
who owns the fact and how soon the answer is needed, not by habit.

## 1. The nearest common parent decides

A parent holds the models of its children, so it may read them and decide for them. A decision
that needs two children lives in their nearest common parent: it sends each child its message and
turns the out-message of one child into a message of the other.

- Fits: a decision between two siblings, such as a list and its detail pane.
- Not: a parent that reads a grandchild past its child; a root that decides what only one subtree
  needs.

## 2. A shared context passed down

Facts that many components read and none of them owns, such as the signed-in user or the
settings, live in a context that the parent owns and passes, read only, to the `update` and the
`view` of each child. A child asks for a change with an out-message; only the parent changes the
context. This is the `Shared` record of elm-spa.

- Fits: a read-only fact used across the tree.
- Not: a fact that one child owns; that child publishes it (pattern 4).

## 3. A service component

A child with its own model answers requests: a request leaves as an out-message or a command, and
the answer comes back later as a message that names the request. Use it for slow or asynchronous
work, such as a search or a load.

- Fits: a request whose answer may wait.
- Not: a fact that the `view` needs in every frame: the request and the answer add a round trip.

## 4. A fact published by its owner

The owner computes a plain fact in its `update`, such as "the form has unsaved input", and gives
it in its `view` or a small query. A reader takes the fact, not the model.

- Fits: a yes or no, a count, a short text that others decide on.
- Not: a reference to the whole model under another name; the reader still depends on all of it.

Each pattern keeps one owner for each piece of state, and sends changes as messages.
