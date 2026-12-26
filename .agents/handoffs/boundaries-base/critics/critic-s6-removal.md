# Critic review: S6 removal (`36bcd19a..42847a0c`, branch `s6-removal`)

Clone `/data0/tmp-s4/s6/s6rm`, tip `42847a0c`. Target `/data0/tmp-s4/s6/s6rm-target`.
Fresh critic: I did not write the change.

## Verdict

**Accept.** Removing `graph_core_to_io` is sound. Each case that the key caught is now a
compile error, the baselines hold, and the tip passes the full check. I found no defect in the
change. The findings are three gaps in the IO and channel guards of the core: all three were
there before this change, and the key never covered them. Two more findings are stale
references (low and info).

## Evidence

1. **Plants (my own, each reverted with `git apply -R`; the clone is clean).**
   - `crates/zendo-core/src/core/app/after.rs`: `crate::session::Plant` E0433;
     `zendo_runtime::atomic::write()` E0433; `zendo::setup::Plant` E0433;
     `crate::runtime::platform::clipboard::copy()` E0433; `use zendo_runtime::mcp` E0432
     (`cargo check -p zendo-core`, 5 errors).
   - `crates/zendo-base/src/core/shared.rs`: `crate::lsp::Plant` E0433;
     `zendo_runtime::procs::Plant` E0433; `zendo_core::core::App` E0433
     (`cargo check -p zendo-base`, 3 errors).
   - Scope of the old key: it counted only pairs whose source has the top module `core`. In the
     graph those are the files of `crates/zendo-core/src/core` and `crates/zendo-base/src/core`
     (`members.rs`: both crates map to an empty module). The root `src/lib.rs` re-exports
     `zendo_core::core`, so the root cannot hold a `core` module of its own. Neither crate
     depends on the runtime or on the root (`cargo tree -e normal`; checked by
     `workspace::the_core_does_not_name_the_runtime`). So the build refuses every pair that
     the key counted.
2. **C6 claims.** `107ac27f` (CORE-8 path check, `runtime_paths.rs`) and `448c4597`
   (`the_core_uses_no_io`, `text_does_no_io`, `the_core_reads_no_clock`) are ancestors of
   `36bcd19a`. `core-and-runtime.md` names `clippy_files.rs` and `workspace.rs` as the
   acceptance tests. Both claims are true.
   Channel claim: a free function `mpsc::channel::<u8>()` in `core/app/after.rs` passes clippy
   (only `dead_code`). `the_model_holds_no_handle` and `the_tests_of_the_core_wait_for_nothing`
   both catch it ("2 src/core/app/after.rs"). So the claim holds for non-test, non-model code
   in `core/`. It does not hold outside the `CORE` folders: see F1.
3. **Baseline.** Only `tests/graph-baseline.toml` changes: the line `graph_core_to_io = 0`
   goes, and two comments and one reason are reworded. No number changes.
   `.githooks/baseline-check.sh --base 36bcd19a` passes on all five files. CORE-1 and CORE-8
   are still named by their acceptance tests. Traceability passes in the suite.
4. **Docs and comments.**
   - `failure.rs`: CORE-1 was used only by the rule of the removed key, and
     `the_sentences_of_the_failures_are_those_of_the_requirements` still passes.
   - `SKILL.md`: `skill_tests` would fail on the old name, and the new wording is correct.
   - `query.rs`: the new comment is more accurate. `keys::Keymap` (base) and `Responsiveness`
     were never modules that do IO.
   - `tests/app-graph.md`: one row and one title change, and `app-graph.dot` does not change.
     `the_numbers_of_the_graph_of_the_app_only_go_down` passes, so the regenerated file is
     current.
   - No check reads ADR or milestone text for key names: only the skill is checked. See F3 for
     the readers.
5. **Full check on `42847a0c`.**
   - clippy `--all-targets -D warnings` OK.
   - nextest: 5635 passed, 14 skipped.
   - `test --doc` OK.
   - `fmt --check` OK. Exit 0.
   - Both messages pass `.githooks/commit-msg`.
   - The author is the user, and the commits have no AI attribution or Co-Authored-By line.
   - There is no version bump, as `common.md` asks.

## Findings

| ID | Location | Severity | Rule | Finding | Suggested fix |
| -- | -------- | -------- | ---- | ------- | ------------- |
| F1 | `crates/zendo-core/clippy.toml`, `crates/zendo-base/clippy.toml`; `core_source.rs` `CORE` (`src/core`, `crates/zendo-base/src/core`) | low (was there before) | CORE-4, MODEL-2 | No check catches a channel in `crates/zendo-core/src/responsiveness`, `crates/zendo-base/src/keys` or `crates/zendo-base/src/text` outside `windows`. Planted `mpsc::channel::<u8>()` in `responsiveness/mod.rs` and `keys/free.rs`: clippy is clean, and all 33 `core_source` tests pass. The report and the plan record ("MODEL-2 and CORE-4 checks of `core_source` still find it") hold only for `core/`. | Add `std::sync::mpsc::channel`, `std::sync::mpsc::sync_channel`, `std::sync::mpsc::Receiver::recv` and `std::sync::mpsc::Receiver::recv_timeout` to `disallowed-methods` of both clippy files. No code of base or the core uses them. Prove each with a plant. Or reword the record to "in `core/`". |
| F2 | `crates/zendo-core/clippy.toml`, `crates/zendo-base/clippy.toml` | low (was there before) | CORE-1 | IO through a dependency passes clippy. In the core, `ratatui::crossterm::terminal::supports_keyboard_enhancement()` (queries the terminal) passed clippy, planted in `core/app/after.rs`. In base, `syntect::parsing::SyntaxSet::load_from_folder("x")` (reads the disk through `walkdir`, feature `yaml-load`) passed clippy, planted in `core/shared.rs`. By reading, these pass too: `syntect::parsing::SyntaxSetBuilder::add_from_folder`, `syntect::dumps::from_dump_file` and `from_uncompressed_dump_file` (feature `dump-load`, which `default-syntaxes` turns on), and `crossterm::tty::IsTty::is_tty`. | Add these paths to `disallowed-methods`, each with a plant: the syntect paths in base, the crossterm paths in the core. A fit for R1 or a follow-up commit. |
| F3 | `docs/architecture/decisions/0047-…md:65,78`; `docs/milestones/legacy-io-and-seam.md:97` | low | doc accuracy | ADR 0047 (draft, auto-approved) defines `graph_top_cycle_cut` as "without the pairs of `graph_core_to_io`" and gives the reason "that key counts them already". The key is gone, so a reader looks for a key that does not exist. The milestone acceptance says the checks of the key "are strict", but the key is now held by the crates. | Make a reference-only edit to ADR 0047: "without the pairs from the core into a module that does IO (none since ADR 0049; `graph_core_to_io` counted them until S6)". Add a note to the milestone. Leave the history in ADR 0040 as it is. |
| F4 | `crates/zendo-checks/tests/governance/app_graph.rs:470,1074`; `app_graph/nodes_tests.rs:45` | info | AGENTS.md Tests (tests name what they verify) | Three test comments still name CORE-1 for checks that no longer verify it: the gating-key test (no rule of `RULES` has CORE-1 now), a type-alias parser test, and an `atomic::update` parser test. The change fixed two such comments but missed these three. | Drop CORE-1 from these three comments. |
