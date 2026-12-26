# Critic review: R1 plan, revision 1 (`/data0/tmp-s4/s6/r1-plan.md`), made at `36bcd19a`

Reviewed in the clone `/data0/tmp-s4/s6/crit-r1plan` at `232afa14` (boundaries/base with agent passes 12-13).
No build was run. The counts were checked against the committed `tests/app-graph.md` and
`tests/*-baseline.toml`, which the graph tests keep equal to the code, against the in-flight tips (`docs8`
`0aa2bc67` and HEAD, `s6rm` HEAD, `p1` HEAD), and against the code itself.

## Verdict: revise

The measurements are right, and parts 0-5 and 7-10 are real work in a buildable order. Four things must
change before work starts:

1. 11.1 (a clippy ban of cells, locks and atomics in base and core) cannot pass the full check as written.
2. §5 replaces the handle, wait and pure-model checks with clippy bans that do not exist and cannot simply be
   added (F1-F4).
3. D-R1-2, the root copy of the screen facts, is allowed to clear domain decisions of docs (undo, write,
   delta, count). That moves the read without moving the decision.
4. Part 12 is stacked whole on the gate PR, so G1 blocks more of the removal than it needs to (see "Gate G1").

## Facts checked

| Claim | Result |
| -- | -- |
| `parent_doors` 24 = library `disk` 7, `ops` 7, `new` 4, `field` 2; editor `geometry_notes` 3; `App.keys` 1 | Correct. Counted the `&mut self` functions in each `impl Library`. `peek` is the only child of `library` in the component tree |
| `tea_components_without_shape` 22, all "no view", the listed members | Correct (app-graph.md §`tea_components_without_shape`) |
| `graph_decisions_outside_owner` 217: 30 in the pillars (agent 8, docs 21, codenav 1), 187 root items in 155 functions | Correct. The per-part arithmetic of part 5 (8 + 9 + 5 + 6, plus `peek_said` and `hover`) adds up |
| Most-read queries (`library_view` 33, `writing` 17, `float_open` 17, `edit_path` 15, `chat_shown` 14, `Threads.get` 11, `Agent.threads` 11, `full_screen` 7) and the count by module (`work` 19, `fit` 12, `code_nav` 12, …) | Correct |
| 51 of the 187 root items read only screen facts | Plausible. My bound is 41 to 64, depending on how many `library_view` reads use only `current`/`opening` |
| The three keys do not change at `0aa2bc67`, `e620efe2`, `ee6b8abc` | Correct. They are also unchanged at `docs8` HEAD and `p1` HEAD |
| "agent pass 12 only renames members" | Wrong. At `232afa14`, which holds passes 12-13, the member list of the 217 equals the list at `36bcd19a` line for line. The renames are not there yet (F17) |
| `core::ui` reads `app.keys` in 10 files | 14 files (F16) |
| `tea_edges_through_the_root`: agent→codenav, media→docs, docs→media and look→codenav are missing today | Correct (48 pairs listed) |
| Removed governance code ≈19,932 lines | 19,408 at `232afa14` (app_graph 13,005, core_update 2,847, core_source 2,272, pillars 910, graph_changes 374). Reports, scripts and baselines ≈21,013. Close enough |
| `Driver::arrange` is called only by `driver_tests.rs` | Correct |
| The nine keys of 11.4 are the graph keys above 0 that the plan does not take to 0 | Correct: 1189, 262, 52, 130, 24, 5, 23, 3, 48 |

## Findings

| ID | Section | Severity | What | Fix |
| -- | -- | -- | -- | -- |
| F1 | 11.1; §5 `model_cells` row | High | A ban of `Cell`, `RefCell`, `OnceCell`, `Mutex`, `RwLock`, `OnceLock`, `LazyLock` and the atomics in **base** breaks about 20 base files that use them on purpose: `text/syntaxes.rs` (`RwLock<Arc<Engine>>`, `AtomicU64`, `OnceLock<Mutex<Cache>>`), `text/highlight.rs`, `keys/mod.rs` (`OnceLock` keymaps), the thread-local counters in `text/counts.rs`, `memo.rs`, `note_hash.rs`, `windows/look.rs`, `kept_*`, and `testing.rs`. In the **core**, 10 `*_tests.rs` files use `Mutex`, `OnceLock`, `Cell` or `Receiver` (for example `chat_draw_model_tests`, `files_apply_tests`, `lsp_tests`, `fake_disk_tests`). `disallowed-types` applies under `--all-targets`, and the plan says the `lib.rs` forbid covers it, so no `allow` can save them. Only 2 of these uses are model cells (`WALKED`, `Wanted`). As written, the commit cannot pass the full check | Either (a) ban only in the core and first rewrite the 10 core test files as their own commits, or (b) keep `model_cells` as a strict syntax check in `tea_rules.rs`, which scans models only. Default: (b), because it matches what MODEL-2 means. Size it in the plan |
| F2 | §5 MODEL-2 "no handle", `the_model_holds_no_handle` | High | The proof "a `Sender` field fails clippy" is false at this base. `disallowed-types` of base and core holds only `Terminal`, `File`, `Command`, `TcpStream` and `JoinHandle`. `HANDLES` of `core_source.rs:117` also covers `Receiver`, `Sender<`, `Arc<`, `Mutex`, `RwLock`, the atomics, `Notify`, `mpsc`, `oneshot` and `Child`. Base uses `Arc`, `Mutex` and `mpsc` on purpose, so the ban cannot go into base. The acceptance test of `model.md` (status implemented) would then check a ban that does not exist | Keep `the_model_holds_no_handle` as a kept syntax check in `tea_rules.rs`, with the same name (traceability). Or add the handle types to the **core** `disallowed-types` after the core tests stop using them (see F1), and write the metadata test against that list. Plant a `Sender` field in both cases |
| F3 | §5 CORE-4 | Medium | zendo-core dev-depends on `zendo-test-support`, which exports `testing::waits` (`Signal`, `recv_timeout`). A core unit test that waits on it passes clippy: the ban applies at the call site only, and `recv_timeout` is not banned (only `try_recv` is). `TEST_WAITS` caught it | Keep `the_tests_of_the_core_wait_for_nothing` as a kept check, or ban `zendo_test_support::testing::waits` items and `Receiver::recv_timeout`/`recv` in the core `clippy.toml`. Plant a `waits::Signal` in a core test |
| F4 | §5 A6W-8 | Medium | `MODELS` of `the_models_outside_the_core_are_pure` also holds five **runtime** files: `lsp/symbols.rs`, `answers.rs`, `progress.rs`, `tokens.rs` and `docs/link_find.rs` (zendo-runtime). The base and core bans do not cover them | Move those pure parsers into base (real work, with its own commit), or keep the check for them, or add the row to the G4 "decision" list |
| F5 | §4 Part 6; D-R1-2 | High | The copy of the screen facts is meant for routing input. 6.3 also uses it for domain decisions of docs. One example is `undo::resume_log`: it reads `edit_path`, makes `rel` and sends docs a message about its own document. `undo::when_written`, `write::write_key`/`write_edit` (with `edit_anchor`), `delta::key` and `count::count_selection` are the same. Reading the copy instead of the query clears the key, but the decision stays in the root. §3 forbids exactly that ("a read moved … that gives no message"), and D-R1-1 says the root decides only on its own data. A copy of `edit_path` is docs data, not routing data | Limit `Shown` to the facts that choose a receiver (which pane is shown or focused, whether a float or the full screen is open). Add a test to each item that the copy clears: after the commit, the root function only picks a receiver and forwards. Any item that builds a pillar message from that pillar's facts moves into the pillar under the "one pillar" rule (part 7). Drop "the written path" from the fact list, or justify it item by item |
| F6 | §6 G2, G3; order of 3.2, 9-10 vs 11.4 | Medium | baseline-check.sh has no approval path for a number that rises. `check_file` fails any rise, and only `governance_exceptions` may rise by approved exceptions. So G2 and G3 are not user gates but hard stops. Their only relief is to move the key to `[information]`, which is G1, and the plan puts that after part 10 | Call G2 and G3 stops, each with its avoidance (the copy for G2, facts without new edges for G3). Open the gate PR (11.4) at the start of R1, so that the user can write its lines early. R1 still keeps every number from rising and records the nine numbers in each commit message |
| F7 | 12.2-12.3 | Medium | The kept checks read `tests/core-baseline.toml`: `check("component_neighbors")`, `key_literals` (`core_source.rs:249`), `model_changers` (`core_update.rs:622`) and the `long_queues` table (`core_source.rs:439`). Deleting the file in 12.3 breaks them | In 12.2, make each kept check strict (assert empty, so its key name stays in a test and stays strict at 0) and drop `long_queues` or keep it as a list in code. State it in 12.2 |
| F8 | 12.2-12.4 | Medium | `app_graph` depends on the files that 12.3 deletes: `core_update::{of_tests, cells, type_name, Models}`, `pillars::{pillar_of, pillars, in_platform, only_declares}` and `core_source::paths`. 12.3 cannot go before 12.4 unless those helpers move first | Move the helpers into `tea_rules.rs` (or a shared helper module) in 12.2, so that 12.3 does not depend on 12.4. This is also what lets 12.2-12.3 escape G1 (see below) |
| F9 | 3.3; D-R1-4 | Medium | The 20 library "doors" are `pub(super)` helpers in `library/{disk,ops,new,field}.rs`. Only the component `library` sees them. They are false positives of the door check, and moving `Peek` changes no access. The move makes `Library` stop being a parent so that its own helpers stop counting, which comes close to the forbidden "change to dodge a key" | Keep the move only on grounds of domain. Peek is the read-mode view of another version (FILES-45 to FILES-48), so check whether it belongs under navigation or editing (read mode), and give the reason in D-R1-4. The commit message should say that the 20 were component-internal helpers. Otherwise make the door check ignore `pub(super)` items in the component's own subtree, test-first, as a correction of the check |
| F10 | 3.1; D-R1-5 | Low | `Kept::update` → `remake` is a rename that lowers a key. It is defensible: `Kept` is an incremental render cache with no `Msg`, and `Remade` already exists. But the brief forbids renames that dodge a key, so the argument must be written down. Also, `kept_tests.rs:668` has a free `fn update(`, so `base_holds_no_model` must skip test files or that helper gets renamed | State in the commit why `Kept` is no model: no message, called while the view is prepared. Make `base_holds_no_model` skip `*_tests.rs`, and plant a `fn update` in a base non-test file |
| F11 | 3.2; §7 | Medium | Making `App.keys` private breaks the writers `app.keys = …` in `zendo-runtime/src/runtime/platform/exit_tests.rs:845,953`. P1 moves that file (P1 critic F3), and §7 does not list it. Also `after_tests.rs:59` and `files_apply_tests.rs:1950` (core, same crate, still fine) | List it in §7. Tests set the keymap through the rekey message (`rekey.rs:39`) or a constructor argument. No `testing` setter |
| F12 | §5 VIEW-1 | Low | The proof covers a helper, not the root. If `ui::draw` itself takes `&mut App`, everything compiles | Add a type pin in a test, such as `let _: fn(&App, &mut Frame) = ui::draw;`, and plant a `&mut App` signature |
| F13 | 11.4 | Low | `app_graph/failure.rs` (`INFORMATION`, `ungated_problems`) requires `[information]` to name exactly the keys that the code reports as information. Moving the nine keys needs that code change and its test first | Add it to 11.4 |
| F14 | §4 Part 4; D-R1-3 | Medium | The fallback "one that shows nothing becomes a part of its parent" clears the key by removing a component. AGENTS.md COMP-1 asks each stateful part to be a component. The user's S6 grouping names `jobs` and `titles` as members of background work | Use the fallback only for a part with no messages of its own. For each part folded in, name in its commit why it is no component, and do not fold `jobs` or `titles` without that reason |
| F15 | §5; part 0; §6 G4 | Low | Not stated: what holds PILLAR-1 and PILLAR-4 after the removal (their acceptance tests do not exist, and the spec is a draft). PILLAR-6 and PILLAR-7 are user-sourced (2026-12-16), and changing or retiring them is a user decision. D-R1-1 replaces the decision of S5 in `seams.md` | Add the PILLAR rows to §5. List the PILLAR-6 rewording, the PILLAR-7 retirement and the `seams.md` replacement among the items of the user's final review, beside G4 |
| F16 | §2 `parent_doors` row | Low | "`core::ui` reads `app.keys` in 10 files": it is 14 (`chat`, `codex_trust`, `float`, `delta_pane`, `read_hints`, `find`, `cli`, `find_query`, `overlay_keys`, `rekey`, `status_keys`, `paint`, `tree`, `watch_limit`), with 20 call sites of 5 methods | Fix the figure, and size 3.2 by it |
| F17 | §1 | Low | The renames claimed for agent pass 12 are not at `232afa14` | Drop the claim. The re-measure in the first commit of each part stays |
| F18 | Part 2 (e) | Low | Moving runtime unit tests that start `sh`, `git` or `sleep` into root `tests/` "through public functions only" can push internals to `pub`, which widens the interfaces that S6 just narrowed | Name the fallback: test through the effect/answer API, and say in the commit which items were made public and why, as no item may become public only for a test |

## Gate G1: is there a path with no line from the user?

No honest one for the nine keys:

- `check_gone` (`baseline-check.sh:375-388`) fails any key that is above 0 at the base and missing from
  every baseline of the checkout. A missing file does not help. The only exception is a key named in
  `[information]` of the checkout, and `check_information` (`:394-406`) accepts a key there only if the base
  already names it or the PR body has `Exception approved: information.<key>`.
- Taking the keys to 0 is not possible in R1. `graph_cross_edges` 1189 ("no plan drives to 0"),
  `graph_root_fan_out` 24 (the root must name its children) and `graph_core_cross_edges` 262 stay above 0.
- A loophole exists, and it must be rejected. No test checks that a baseline key is still computed: there is
  no orphan-key check in `exceptions.rs` or `baseline_check.rs`. So deleting the graph check while leaving
  `tests/graph-baseline.toml` with nine frozen numbers would pass CI. That is a door around #229 ("a deleted
  file is no way around its number"). The numbers then mean nothing, and the file can never leave without
  the same line.
- The three R1 keys (`parent_doors`, `tea_components_without_shape`, `graph_decisions_outside_owner`) and
  `model_cells`, `frame_reads` and `graph_platform_to_pillar` reach 0. They go strict and later leave with no
  line. G1 does not touch them.

**What G1 blocks.** The honest fallback while the line is missing is to keep `app_graph` running as the
ratchet of the nine numbers. Then G1 blocks:

- 11.4 (the gate PR itself and the move of `governance_exceptions`);
- 12.4 (`app_graph`, `graph_changes`, the hook, the workflow, the `app-graph.*` reports,
  `graph-baseline.toml`, and the information branch of `baseline-check.sh`): about 13,400 lines of checks
  and about 21,000 lines of reports. That is the larger share of the removal;
- the graph parts of 12.1 (the "graph retires" text of ADR 0050), 12.5 (AGENTS.md, `.skills/tea-component`,
  boyscout part I) and §5's last row.

It does **not** block parts 0-10, 11.1-11.3, or 12.2-12.3 (`core_source`, `core_update`, `pillars`,
`core-baseline.toml`). Those need no line once their keys are 0, F7 is done, and the helpers of F8 are
moved. The plan stacks all of part 12 on the gate PR, so it blocks 12.2-12.3 for no reason.

**Fix.** Split part 12:

- 12a: ADR 0050 for the compiler-held checks, plus 12.2 and 12.3. It sits on the R1 code PR, after P1.
- 12b: the graph removal. It sits on the gate PR.

Open the gate PR early (F6) and ask for its nine lines in the same review in which the user approves the
merges into `main`. That is a moment the user already acts in, so no extra round-trip is needed.

## Not found

- No door, `testing` hook, `cfg(test)` re-export, baseline rise or exception in any planned commit.
- The P1 overlap in §7 is right except F11.
- No need to change `project-structure.toml` or the book. Checked: `docs/book` names none of the removed
  files.
