# Critic review of 5c891849 (#363, step 1, round 2: wrap-up)

Reviewed: `docs/zendo/internals/pillars.md`, `docs/milestones/pillars-move.md`, the reference
change of `docs/zendo/internals/internals.md` and `pillars-structure.diff`, against
`critic-363-1.md`, ADR 0045 and `AGENTS.md`.

## Verdict

**Accept.** Every finding of round 1 is fixed. No folder under `docs/` is new. The new findings
below are recorded for later and do not block step 1.

## Checks

- No new folder in `docs/`: `git diff --stat test/graph-cycles..HEAD -- docs` lists only
  `docs/milestones/pillars-move.md`, `docs/zendo/internals/internals.md` and
  `docs/zendo/internals/pillars.md`. `git ls-tree -d` of `docs/zendo/internals/` and
  `docs/milestones/` matches between `test/graph-cycles` and HEAD. No reference to
  `pillars/pillars.md` or `placement.md` is left.
- `project-structure.toml` is unchanged (`git diff --stat test/graph-cycles..HEAD`: empty).
- Words after the front matter, counted the way `tests/governance/doc_limits.rs` counts:
  `pillars.md` 981, `pillars-move.md` 914. Both are at most 1,000.
- EARS: each Ubiquitous row starts with no keyword. PILLAR-13 (Unwanted) starts with "If", and
  PILLAR-15 and PILLAR-16 (Event) start with "When".
- Retired IDs: the line "Retired in revision 2: PILLAR-2 (...), PILLAR-3 (...). Retired
  identifiers are never reused." uses the same form as `find-modes.md` and `visual-evidence.md`.
- Links: the spec links to its parent `internals.md`, and `internals.md` lists `pillars.md` in
  `children` and in its table. The spec links to the milestone, and the milestone links back
  through its `spec:` field and its body.
- `cargo nextest run --test governance --test project_structure`: 459 passed.

## Findings of round 1

| # | Severity | Outcome | Evidence |
| - | -------- | ------- | -------- |
| 1 | Medium | Fixed | The milestone opens with "the plan of the moves of issue #363 as of 2026-12-22". It says that the folders win, and that the last move deletes the plan, because no list names the pillar of a module. The parts about today's state are under "Temporary behavior" and in the plan. PILLAR-2 is retired, and PILLAR-1 checks its intent. |
| 2 | Medium | Fixed | Terms: "Visible outside a pillar" means that code outside the folder can name the item. Items for the pillar alone are `pub(in crate::core::<pillar>)` or narrower, with the reason that `pub(super)` in the pillar's `mod.rs` reaches the whole core. The root holds each pillar model in a field, and the model type is in the interface with no visible field (PILLAR-4). PILLAR-17 and an open point with a default cover the runtime part. |
| 3 | Low | Fixed | PILLAR-13 is reworded as suggested, with ADR 0045 (Consequences) as its source. "Stay in place" is the default in the milestone's open item and temporary behavior. |
| 4 | Low | Fixed | PILLAR-3 is retired ("CORE-1 covers it"). The prose says "The core part of a pillar keeps CORE-1". |
| 5 | Low | Fixed | "A decision" is a function that returns a command, a message or an out-message. "One page" is at most 500 words, counted as `doc_limits.rs` counts. Both are marked Design and are in an open point. |
| 6 | Low | Fixed | The prose says that the root's folders are `src/core/app` and `src/core/ui`, and PILLAR-1 names `app` or `ui`. The `leaving` proposal names the root folder `app`. |
| 7 | Low | Fixed | PILLAR-12 decides a helper that names no pillar type. Such a helper goes to the platform when ADR 0045 names its kind or several pillars call it, and to its callers' pillar otherwise. `uncovered` and `block_sum` are an open item with defaults, and the defaults agree with the tables. |
| 8 | Low | Fixed | Each `about` line is one purpose sentence that matches the spec's table, plus the charter's location. The runtime lines name only the pillar. |
| 9 | Low | Fixed (moot) | The folder `docs/zendo/internals/pillars/` is gone. The spec is flat. |

## New findings (for later)

| # | Location | Severity | Problem | Suggested fix |
| - | -------- | -------- | ------- | ------------- |
| N1 | `pillars.md`, PILLAR-4 and `a_pillar_shows_only_its_interface` | Medium | The interface lists messages, commands, out-messages, the view, the types they carry and the opaque model type. It does not list `update` or the constructor of the model, but the root must call both to hold and run the pillar. Read strictly, the test rejects them. | Add "its `update`, the constructor of its model" to PILLAR-4 and its term (Design), or state that the view, `update` and the constructor are methods of the model type. |
| N2 | `docs/milestones/pillars-move.md` front matter `parent: "structural-refactor.md"` | Low | `structural-refactor.md` does not name `pillars-move.md`, so the parent-child link runs one way only. Its sibling `legacy-io-and-seam.md` is linked from that parent. The milestone body also has no link to its parent. Also check whether #363 belongs under the milestone of #177. | Add a reference-only link in `structural-refactor.md` and one in the milestone body, or set the parent to the milestone that really holds #363. |
| N3 | `pillars.md` front matter `prev: "document/document.md"` | Low | `document/document.md` has no `next:` field, so the prev/next chain does not link back. The other files of `internals/` use `next:`. | Add `next: "../pillars.md"` to `document/document.md`, a reference-only edit. |
| N4 | ADR 0045, line 44 ("`pillars.md` places each module") and guard 1 ("`pub(super)` or narrower") | Low | The approved ADR now differs from the spec. The milestone places the modules, not `pillars.md`, and the spec shows that `pub(super)` is not narrow enough. | Leave the ADR unchanged, and name the two differences in the gate list of the pull request for the final review of the user. |
| N5 | `pillars.md`, term "Visible outside a pillar" | Low | The example visibility names only `crate::core::<pillar>`. PILLAR-17 makes the term apply to the runtime too, where the bound is `crate::runtime::<pillar>`. | Write `pub(in crate::<layer>::<pillar>)`. |
