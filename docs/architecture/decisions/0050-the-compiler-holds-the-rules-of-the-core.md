---
status: "draft"
date: "2026-12-26"
note: "Auto-approved for the final review of the user: the word of the user of 2026-12-23 is that nothing waits for the user before the acceptance. Part 12a of the plan of step R1 of the plan of real boundaries (#177), D-R1-13, revised by the steering of the user of 2026-12-26: the compiler holds the rules, not text checks. The checks dropped by decision are the gate G4 of that plan, and the known limits are for the final review of the user. The graph of the app is no part of this record; it waits for the gate G1 and part 12b."
sources:
  - "The user, 2026-12-26: the compiler holds the rules of the core, not text checks; a bypass that the compiler lets through is a known limit"
  - "0028-a-core-that-decides-and-a-runtime-that-does.md"
  - "0048-opaque-modules-and-decisions-with-their-data.md"
  - "0049-crates-by-layer-with-a-base-below-the-core.md"
  - "../../zendo/internals/core-and-runtime.md (CORE-1, CORE-4)"
  - "../../zendo/internals/model.md (MODEL-2, MODEL-3)"
  - "../../zendo/internals/components.md (COMP-2)"
---

# 0050 The compiler holds the rules of the core

## Context

During the move to the core and the runtime (ADR 0028), checks in `crates/zendo-checks/tests/governance`
read the source of the core and counted or refused the forms of a broken rule: `core_source.rs` and `core_update.rs` with the numbers of `tests/core-baseline.toml`,
then the strict checks of `tea_rules`, `shown_updates.rs`, `wrappers.rs`, `one_arm.rs`,
`message_time.rs` and `ink_source.rs`. Each review of step R1 found one more spelling that such a
check missed: a rename, an alias, an associated type, a macro, a child module, a constant. Since ADR
0049 the crates, the clippy files and the visibility of the pillars hold much of the same.

## Options

| Option | Benefit | Cost or constraint |
| -- | -- | -- |
| Keep the syntax checks; add each spelling that a review finds | Each named form fails. | Never complete. |
| The compiler holds what it can; review holds the rest | A break fails the build; no reader of the source to keep. | What the compiler cannot hold is a known limit that only review sees. |
| A lint crate of our own | Complete for its rules. | A new tool to keep. |

## Decision

The second option (the user, 2026-12-26). The project shall have no check that reads the source to
hold a rule of the core. Each rule has a class: (a) visibility, a crate or a lint holds all of it;
(b) it holds a part, and the rest is a known limit; (c) no compiler form exists: review holds
the rule (ADR 0051).

| Rule | Class | Compiler form | Known limit |
| -- | -- | -- | -- |
| CORE-1 in the core | a | the core depends on base only; the forbid of the clippy bans of IO | — |
| CORE-4 | a | clippy bans threads, sleeps, channels and the waits of `zendo-test-support` in each target of the core | a helper that waits under another name |
| MODEL-2, handles and cells | b | `the_model_holds_no_handle` pins each part of `App` to `Sync`; clippy bans `File`, `Command`, `Child`, `TcpStream`, `JoinHandle`, the channels, and the reads of the syntax engine of the process in base | the docs and the agent keep rows in an `Rc`, so they have no pin; a lock, an atomic, a `OnceLock`; a new field of `App` until it joins the pin; a renderer of base that reads the syntax engine, such as `markdown::inked` in the hover of code |
| MODEL-2, the item of a call | a | clippy bans `CallItem::new` and `json_text` in the core | — |
| COMMAND-6, no command in the model | c | — | a field that holds a `Cmd` |
| MODEL-3 | b | private fields; restricted changers; the handlers of the root `pub(in crate::core)` | a new `pub` changer or field; a change through a cell in the docs or the agent |
| COMP-2 | b | private fields; a child of a pillar is private to it (E0603) | a name of a sibling or of the parent |
| COMP-2 for `shared`, PILLAR-6 | b | base is below the core (E0433) | a model or a decision on the own types of `shared` |
| VIEW-1 | b | the type pins of `ui::draw`, `ui::draw_over` and `ui::draw_screen` (E0308); a `&App` gives no `&mut App` | a function of the view with `&mut App` that the update calls |
| The kept pillars of the root (D-R1-2) | b | the field of `Kept` is private to `shown_kept.rs` (E0423); no `DerefMut` (E0594, E0596); its `update` is `pub(super)`; no unsafe code | a second constructor in `shown_kept.rs`, also by a macro or a child module; a call of `keep_pillar` past the start; a method of `Kept` in another file |
| One arm for each message and command (#186) | b | the match is exhaustive; `on_msg` and `perform` forbid `wildcard_enum_match_arm` and `match_wildcard_for_single_variants`; `unreachable_patterns` | a guard or a narrowed field gives a second arm |
| No glob import (#304) | b | clippy `wildcard_imports` | the code that is built only for tests |
| A6W-8 | b | base forbids IO, so `text/windows` does none | the parsers of `crates/zendo-runtime/src/lsp` and `crates/zendo-runtime/src/docs/link_find.rs`, outside base |
| MSG-2, nothing past `update` | b | the handlers of the root are `pub(in crate::core)` (E0603, E0425) | `step::update`, the hooks of the feature `testing`, `info::flash_red` and `info::flash_each` are public; review holds them (ADR 0051) |
| KEYMAP-5, TICKET-1, MSG-3, MODEL-7, the constructors of the groups (#304), the visible declaration of a component in a pillar | c | — | review |
| CORE-3, the sort of the router | c | — | the router of the runtime names the commands in order that the quit waits for (`Route::awaited`, WRITE-7) and tells the core one fact, whether such a change runs; review holds that the router only sorts commands and the core decides the wait |

Dropped by decision (G4): `frame_reads` and MOUSE-2, `app_methods` (COMP-1), VIEW-4,
S13B-3, TICKET-2 and `parent_doors` (COMP-11). The baseline of the core and its two counting
checks retired once each key was 0, with the graph of the app (ADR 0051).

The agent shall not add code that reads the source to check a rule of the core. The agent shall
hold a new rule of the core with a compiler form where one exists, and shall record the rest as a
known limit in this record.

## Consequences

- AGENTS.md, the skills `tea-component` and `zendo-boyscout`, `model.md` and `components.md`
  name the compiler forms; MODEL-3 and COMP-2 have no acceptance test.
- A break of a rule of class (c), or of a known limit, shows only in review (ADR 0051).
- The checks of the project in AGENTS.md are out of this record.

## Verification

- Each compiler form fails on a planted violation, reverted, named in the commits of part H3: E0277 at the pin for a `Cell`, a `RefCell` and an `Rc`; clippy for a `Sender`, a `Child`, a
  wait and a `CallItem`; E0616, E0603, E0433, E0308, E0423, E0594 and E0596; clippy for an arm that
  takes the rest.
- The full check of AGENTS.md passes.
