# Plan: S6, close the three pillars (draft)

Measured on `s5` at commit 4ae9f745, with `rg` and a use-tree parser. Nothing was built.

## Decisions of session 4

These are auto-approved for the final review of the user.

- **D-S6-1.** The models that the root keeps move into their pillar: `base_pick` and `link_open` to Docs, `background` and `agent_log` to Agent (ADR 0048: a decision lives with its data). Update `pillars.md`.
- **D-S6-2.** Docs closes with the seam work that it still needs:
  - constructors, so that the root builds no child messages (COMP-5);
  - value types moved to base;
  - views moved into the pillar.

  If the interface still has more than about 30 names, record the count and its cause for the final review, and go on. Do not stop.
- **D-S6-3.** The large removal moves to after R1. `baseline-check.sh` fails a counted key that leaves while it is above 0, and P1 and R1 need those numbers. In S6, only the parts that the compiler now holds go:
  - the CORE-8 runtime-path check and the CORE-1 IO and clock checks of `core_source`, about 450 lines;
  - the `graph_core_to_io` part of `app_graph`.

  Each goes with a planted proof. After R1 has brought each key to 0, the rest goes: `app_graph`, `core_update`, the rest of `core_source`, `pillars`, `graph_changes`, about 19,000 lines. `wrappers` stays.
- **D-S6-4.** The line of `core-and-runtime.md` that names `core_source.rs` changes to name the test that replaces it. The acceptance-test names stay, as metadata tests in `workspace.rs`.

## 1. Pillars and their outside uses

| Pillar | Path | Outside files (of them tests) | Items reached (of them non-test) |
|---|---|---|---|
| Code navigation | `crates/zendo-core/src/core/codenav` | 29 (11) | 15 (11) |
| Agent | `…/core/agent` | 181 (83) | 110 (102) |
| Documents | `…/core/docs` | 209 (112) | 136 (124) |

The full lists of outside uses are in the report of the planning agent; see the handoff of this session.

## 2. How each pillar closes

The order is codenav, then agent, then docs.

These rules apply to every pillar:
- Declare each inner module as `pub(in crate::core::<p>) mod x;`, never as a bare `mod`.
- Move plain value types down to base.
- Give each `Msg` and `News` its constructors.
- Re-export with `pub use` only the types that a command, news item, out-message, fact or view carries.
- In tests, change only paths.
- Never use a `testing` feature to reach past the interface.
- Make the visibility change in the last commit. Prove it with a plant that gives E0603, and with clippy `private_interfaces`.

Per pillar:
- **codenav.** Move `LIMITS` to `shared::lsp::client`, then add the re-exports. This gives about 14 names.
- **agent.**
  - Move the key helpers to `shared::agent`.
  - Move the `work_*` prompts and parsers into the agent jobs; docs gives the text by an out-message.
  - Move the handling of the chip and tool keys into `chat_input`.
  - Move `ChatView` into the pillar.
  - Make `Threads` and `Hold` internal; the root reads facts instead.
  - Rewrite the board fuse test to use messages, delete `board_mut`, and lower `parent_doors` and `model_changers` in the same commit.
  - Give view functions in place of `lay` and `laid`.
  - Move `Background` and `AgentLog` in (D-S6-1).

  This gives about 28–32 names.
- **docs.**
  - Move the value types of `large` and `conflicts` to base.
  - Make `Pass`, `Pos` and `TextPlace` shared.
  - Add the constructors.
  - Make `Writer`, `Reader` and `Draft` internal.
  - Move `BasePick` and `LinkOpen` in (D-S6-1).

  The goal is 30 names or fewer (D-S6-2).

## 3. Risks

- **Baselines.** The rules of `check_gone` and `check_tables` apply, and `governance_exceptions` must be counted exactly.
- **Traceability.** Tests match by name; `tea_demo_source.rs` repeats two names.
- **Graph.** Rebuild it in every commit with `ZENDO_UPDATE_GRAPH=1`. A `pub use` or a move out of `ui` can shift edges; check that no number drops falsely.
- **Snapshots.** The 20 `.frames` files must stay byte-equal.
- **Flow tests.** Change only paths in them.
- **Docs.** `pillars.md` and `seams.md` must say there are no seam modules.

## 4. Commits

One pull request per pillar, then one for the removal of S6.

1. **codenav:** move to base and add the re-exports; change the visibility, with the plant; rebuild the graph and update the baselines.
2. **agent:** for each of these, the tests first, then the move: the key helpers, the `work_*` code, the fuse test and `board_mut`, `ChatView` and the re-exports, the view, the constructors, the models. Then change the visibility.
3. **docs:** the same steps, then change the visibility.
4. **Removal (S6 part):** the CORE-8 and CORE-1 parts of `core_source` and the `graph_core_to_io` part, each with its plant. Keep the acceptance names. Update the spec line (D-S6-4).
