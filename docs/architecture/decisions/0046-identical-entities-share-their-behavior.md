---
status: "draft"
date: "2026-12-18"
note: "Records the decision of the user of 2026-12-18; the text waits for the review of the user. Open point for that review: the user decided that a question of a fork blinks; whether it also rings, as ACT-11 says of a session, is not decided (the end of the answer of a fork rings nothing, attention-forks.md)."
sources:
  - "Decision of the user, 2026-12-18 (session 4): forks should behave as regular sessions; identical behavior is not duplicated in requirements; sessions and forks are an example of identical entities."
  - "../../zendo/attention-forks.md (ATTN-13)"
  - "../../zendo/activity.md (ACT-11)"
  - "0033-forks-as-child-zendo-sessions.md (ADR 0033)"
  - "Issue #295"
---

# 0046 Identical entities share their behavior

## Context

A fork is a child of a zendo session: a copy of its thread that goes on as a thread of its own
([ADR 0033](0033-forks-as-child-zendo-sessions.md)). Its requirements were written in part
for sessions and in part again for forks: ATTN-13 makes the end of the answer of a fork blink, while
ACT-11 says that a question rings and blinks "as at the end of a turn" and names no fork, so a
question of a fork does not blink (#295). A requirement written twice can drift, and the gap
between the two copies is a difference that no one chose.

## Options

| Option | Benefit | Cost or constraint |
| ------ | ------- | ------------------ |
| A requirement for each kind of entity | Each text is explicit | The copies drift |
| Identical entities share one behavior | No drift | A real difference must be named |

## Decision

Forks behave as regular sessions. Behavior that identical entities share is not duplicated in
requirements: a requirement of an agent session holds for a fork, and only a difference of a fork
is stated. Agent sessions and forks are an example of identical entities.

## Consequences

- #295 follows: a question of a fork blinks as a question of a session does (ACT-11), at the place
  that ATTN-13 names for a fork. The code and its test are the work of #295.

## Verification

A review of a specification that names sessions or forks checks that no requirement of a session
is written again for a fork.
