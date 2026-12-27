# The components of the core

The bar of the crate is in [../../CLAUDE.md](../../CLAUDE.md); the rules are in `AGENTS.md`
("Architecture") and [components](../../../../docs/zendo/internals/components.md). Here live the
pillars `agent`, `docs` and `codenav` with their groups, the ground `screen`, the plain modules
`machine` and `media`, the root `app` and `ui`, and `shared` from base
([pillars](../../../../docs/zendo/internals/pillars.md)).

## The bar of this place

- A decision lives with its data (ADR 0048, rule 2). The Elm debt test: if moving this `if` into
  the child's `update` needs nothing foreign, it belongs in the child. A decision on the state of
  several components is coordination: their nearest common parent makes it.
- Only the own `update` of a model changes it (MODEL-3). No component writes into the model of
  another, also not through a `pub fn` of that model, and none names a type of its parent or of a
  sibling (COMP-2).
- WHEN an action needs a change in another component, the component returns an out-message, and
  the nearest common parent decides which messages its children get (COMP-3, COMP-7). The message
  of a parent wraps the message of each child.
- A part with truly local state is a component
  ([tea-component](../../../../.skills/tea-component/SKILL.md)); its test gives its model and a
  message, with no other component (COMP-4). An answer of the runtime applies only while the model
  waits for its ticket (TICKET-1). The overlays are one stack; the core names no key but `esc`.
- Add no text or graph check: close a rule by visibility, or record it as a known limit in ADR 0050.

## What the compiler holds here

- Private fields of each model (E0616); a child of a pillar is private to it (E0603), and an item
  that only a pillar uses is `pub(in crate::core::<pillar>)`; the root handlers are
  `pub(in crate::core)`.
- The field of `app::shown::Kept` is private to `shown_kept.rs`; `ui::draw`, `ui::draw_over` and
  `ui::draw_screen` take `&App`; `on_msg` of `app/step.rs` forbids an arm that takes the rest.

## Known limits (review holds them)

- A group names a type of its sibling or its parent (privacy is by subtree); a sibling of `app`
  names a `pub` item of `app`, such as `app::Cmd` or the re-exported `app::Task`.
- A new `pub` field or `pub fn` with `&mut self` on a model; a decision through a generic
  parameter, such as a blanket impl over `Deref<Target = docs::Docs>`.
- A guard gives a variant a second arm; `Msg::Docs(..)` written past the constructors of the
  group; a view function with `&mut App` that the update calls.
- A second constructor of `Kept` in `shown_kept.rs`, a call of `keep_pillar` past `new.rs`, or an
  impl of `Kept` in another file of `app`.
- `step::update`, the hooks of `testing`, `info::flash_red` and `info::flash_each` are public.

Each pull request to `main` carries the section `## Architecture`
([template](../../../../docs/guides/templates/architecture-note.md)); see ADR 0048 and ADR 0050.
