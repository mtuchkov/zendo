---
status: "draft"
date: "2026-12-26"
level: "the architecture note of one pull request: what the change touches, how it stands against The Elm Architecture, and its verdict"
---

# Architecture note

<!--
Rules for the author:

- Each pull request to `main` has this note in its description: copy the section `## Architecture`
  below, with its parts, into the description (AGENTS.md, "Architecture: the core and the
  runtime"). Keep the parts at the level `###`: a heading `##` ends the section.
  `.githooks/pr-requirements.sh` fails a description without the section, or with no text in it
  but an HTML comment.
- The author of the change writes the note; the architect of the boyscout review (part I) checks it
  against the diff and corrects it. A pull request with no change of code says so in one line and
  gives the verdict "keeps".
- Name each item by its path or its crate. Write "none" in a row that does not apply; do not delete
  the row.
- Give facts that a reader can check in the diff: a name, a path, a number. Do not repeat the
  description of the pull request. Name a file by its path from the root of the repository, not
  by a relative link.
- Keep the note within one page.
- The author shall delete this comment.
-->

## Architecture

### What the change touches

| Item             | In this change                                                         |
| ---------------- | ---------------------------------------------------------------------- |
| Crates           | [`zendo-core`, `zendo-runtime`, ..., or none]                          |
| Pillars          | [agent, documents, code navigation, `shared`, the root, or none]       |
| Components       | [each component that comes, goes, or changes its messages, or none]    |
| New `pub` items  | [each item that a crate or a pillar gives out for the first time]      |
| New dependencies | [each new crate, or new edge between the crates of the workspace]      |

### Against The Elm Architecture

Answer each question with "no", or with "yes" and the place (`path:line`) and the reason.

| Question                                                                              | Answer       |
| ------------------------------------------------------------------------------------- | ------------ |
| Does a decision live outside the component that owns its data (ADR 0048, rule 2)?     | [no, or yes] |
| Does a component write into the model of another component (MODEL-3, COMP-2)?        | [no, or yes] |
| Does a message go past the nearest common parent of its sender and receiver (COMP-7)? | [no, or yes] |
| Do two components share state: a cell, a lock, a global, or a field of both?          | [no, or yes] |
| Does the core do IO (CORE-1), or does the runtime decide (CORE-3)?                    | [no, or yes] |

### Known limits

[Each known limit of ADR 0050
(`docs/architecture/decisions/0050-the-compiler-holds-the-rules-of-the-core.md`) that the change
uses, and each new limit that it adds to that record, with its rule. Or "none".]

### Verdict

[keeps, improves, or erodes] the architecture: [one or two sentences with the reason].

Follow-up: [for "erodes" only: the issue or the plan that removes the erosion, and the pull
request or the date by which it goes].
