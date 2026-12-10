---
name: root-cause
description: Use when confidence is insufficient to make an accurate decision,
  when debugging ambiguous or persistent failures, when analyzing unknown
  behavior or evidence-backed comparisons, and ALWAYS for concurrency,
  complex protocols, state machines, or system design decisions.
---

# Root Cause

This is a stricter companion to `systematic-debugging`.
Use it for hard cases where ordinary debugging is not enough and accuracy
depends on explicit evidence.

## Mandatory Triggers

Use this skill when:

- confidence is insufficient to make an accurate decision
- a failure is persistent, ambiguous, or still unexplained
- the task is to explain unknown or surprising behavior
- the task is to compare two implementations, code paths, configs, or specs
  and the answer must be evidence-backed

Use this skill even if not requested when the issue involves:

- concurrency
- a complex protocol
- a state machine
- a system design decision

## Core Rule

Do not make the decision until the cause is supported.
A plausible story is not a root cause.

## Evidence Order

1. analyze the codebase first
2. analyze local specs and tests next
3. use tools to collect missing local evidence
4. use web search only when the question depends on behavior outside the
   repo, especially external dependencies, protocols, or official docs
5. request missing evidence if the decision still cannot be made accurately

Do not answer from memory when the evidence can be obtained directly.

## 5 Whys Contract

Produce an explicit 5 Whys chain.
Every Why must be grounded in observed code, specs, tests, traces, or other
retrieved evidence.

For every Why, do the investigation in this order:

1. state the Why question
2. show the current evidence
3. state the inference from that evidence
4. choose the next tool, experiment, or set of experiments
5. collect the new evidence
6. update the Why answer using that evidence

This skill is not a bare RCA form.
The reasoning and tool use between Whys are the core output.

If any Why is unsupported:

- stop the chain
- say what evidence is missing
- gather it with the appropriate tools or request it

Do not fill gaps with intuition.

## Required Output

Use this structure:

1. Problem statement
2. Decision at risk
3. Investigation body
4. Concise digest

## Investigation Body

For each Why, use this exact shape:

- Why
- Evidence
- Inference
- Next tool / experiment
- New evidence
- Updated answer

Multiple tool steps are allowed inside one Why when needed.
If new evidence invalidates the current inference, revise the Why before
moving on.

## Concise Digest

Keep the ending short and easy to scan:

- deepest supported cause
- confidence
- remaining unknowns
- next decision or next experiment

## Comparison Analysis

For A vs B questions:

- identify the exact code paths or specs being compared
- find the shared contract first
- list the concrete behavioral differences
- trace each difference back through the code and specs
- do not claim the reason for divergence until the chain is supported

## Tool Discipline

Use all needed tools.
Read code, inspect tests, search the repo, run commands, and trace behavior.
When external dependencies are the subject, verify with authoritative external
sources instead of guessing.

## Not Allowed

Do not:

- answer with a likely cause when confidence is insufficient
- stop at symptom-level explanations
- skip codebase or spec analysis
- skip the 5 Whys chain in mandatory-trigger cases
- reduce the output to a thin RCA form with little reasoning between Whys
- make concurrency, protocol, state-machine, or design calls from intuition
- propose a fix as a substitute for explaining the cause

## Rationalization Table

| Excuse | Reality |
|--------|---------|
| "I already have a good intuition." | Intuition is not enough for a hard-case decision. |
| "I can explain the symptom and move on." | Symptom explanation is not root-cause analysis. |
| "I only need a quick design answer." | Design decisions in hard cases still require evidence. |
| "I know the dependency behavior from memory." | External behavior must be verified from source when it matters. |
