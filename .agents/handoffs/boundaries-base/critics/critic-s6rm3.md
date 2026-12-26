# Critic review, round 3: fixes N1-N4 of the S6 removal (`36b1e2a6..e620efe2`, branch `s6-removal`)

Clone `/data0/tmp-s4/s6/crit-s6rm3` at `e620efe2`. I am a critic with a fresh context. I did not
write the change or its fixes.

## Verdict

**Accept N1-N4, with one small fix needed (N5).** Each of N1-N4 is fixed as the earlier critic asked.
Every plant fails clippy, and a control run without the new bans shows that the bans cause the
failures. The full check of common.md exits 0 on `e620efe2`, and `baseline-check.sh --base 36bcd19a`
exits 0. The change adds no door, no exception and no baseline rise. N5 is a new gap of the same
kind as N1: base can still call two syntect functions that write the disk, and no ban stops them.

## Per finding

| ID | Result | Evidence |
| -- | ------ | -------- |
| N1 | fixed | I planted these in `crates/zendo-base/src/lib.rs`: a method call `set.find_syntax_for_file`, a UFCS call through a `use` alias (`Set::find_syntax_for_file(set, ..)`), `Themes::discover_theme_paths` through an alias, and `syntect::easy::HighlightFile::new`. `cargo clippy -p zendo-base --all-targets -- -D warnings` gives "use of a disallowed method" four times, once for each form. As a control I put back the `clippy.toml` of `36b1e2a6` and ran the same plant: 0 disallowed-method errors, only `absolute_paths`. Reverted with `git checkout HEAD -- crates/zendo-base/clippy.toml crates/zendo-base/src/lib.rs`. |
| N2 | fixed | I planted these in `crates/zendo-core/src/lib.rs`: a path call `ratatui::crossterm::style::available_color_count()`, `C::ansi_color_disabled()` and `C::ansi_color_disabled_memoized()` through a `use ... Colored as C` alias, and a function pointer `let f: fn() -> bool = C::ansi_color_disabled`. `cargo clippy -p zendo-core --all-targets -- -D warnings` gives 4 disallowed-method errors, one for each form. The control with the old `clippy.toml` gives none. Reverted the same way. The `Display` gap of `Colored` is now a comment in the core clippy file, which is what the earlier critic asked for. |
| N2 (mpmc) | claim true | On a probe file, `rustc --edition 2021 --crate-type lib --emit=metadata` gives `E0658 use of unstable library feature mpmc_channel` for `std::sync::mpmc::channel`, both on the workspace toolchain 1.95.0 and on `+1.100.1`. A stable compiler rejects `#![feature]`, so the build fails such a call. No ban is needed. |
| N3 | fixed | All syntect entries of base now give "the runtime reads the disk". The crossterm terminal entries and the `ratatui` init/restore/run, `DefaultTerminal`, `CrosstermBackend` and `EventStream` entries of the core give "the runtime drives the terminal". The three env entries give "the runtime reads the environment". `ratatui::Terminal` keeps the zendo-test-support reason, which is accurate (`testing::screen::test_terminal`). Every reason fits its entry. |
| N4 | fixed | The comment above `the_core_uses_no_io` now wraps at 100 columns. The diff adds no line over 100. Three lines of the file are still longer than 100 (line 3, a doc line of 101 characters, and lines 52 and 65, which are strings). They date from `96c617af` and `6feae2cf`, outside this change, and rustfmt accepts them. |
| Counts | correct | `TERMINAL_BANS` 7 -> 10 (the three crossterm env methods) and `SYNTECT_BANS` 4 -> 7 (the three N1 paths). `IO_BANS` stays 53. `the_core_uses_no_io` passes in nextest. No other file of the repository names these lists. |

Commit: the message passes `.githooks/commit-msg`. The author is Mikhail Tuchkov. There is no AI
attribution, no Co-Authored-By line, no version bump and no file of `tests/` in the diff. None of
the 5 baseline files changes.

## New findings

| ID | Location | Severity | Rule | What | Fix |
| -- | -------- | -------- | ---- | ---- | --- |
| N5 | `crates/zendo-base/clippy.toml`, `SYNTECT_BANS` in `crates/zendo-checks/tests/governance/clippy_files.rs` | low (the gap was there before, and the N1 list is still incomplete) | CORE-1, ADR 0049 | The syntect feature `parsing`, which base turns on itself, turns on `dump-create` (syntect 5.3.0 `Cargo.toml`: `parsing = ["regex-syntax", "fnv", "dump-create", "dump-load"]`, also shown by `cargo tree -p zendo-base -e features -i syntect`). So base compiles `syntect::dumps::dump_to_file` and `syntect::dumps::dump_to_uncompressed_file`, and each calls `File::create` (`dumps.rs:66`, `:97`), which writes the disk. Neither is banned. I proved it with a plant at `/data0/tmp-s4/s6/crit-s6rm3-plants/base-dump.rs`, which imports both through a `use`. Clippy reports no disallowed method, only an `absolute_paths` error from the plant's own signature. Reverted. The other IO of syntect with these features is covered: `ThemeSet::get_theme`/`load_from_folder`/`add_from_folder` need `plist-load`, which is off, and `metadata` is off. | Ban both paths in the base clippy file with the reason "base does no IO (ADR 0049): the runtime writes the disk" (or "reads and writes"). Add them to `SYNTECT_BANS` (7 -> 9), widen its doc comment and the comment above `the_core_uses_no_io` from "reads of the disk" to "reads and writes of the disk", and prove the change with the plant. |

## Evidence

- Plants and logs: `/data0/tmp-s4/s6/crit-s6rm3-plants/` (`base.rs`, `core.rs`, `base-dump.rs`;
  `base-clippy.log` and `base-clippy-control.log`, `core-clippy.log` and `core-clippy-control.log`,
  `base-dump-clippy.log`).
- Full check on `e620efe2` with target `/data0/tmp-s4/s6/crit-s6rm3-target`:
  `/data0/tmp-s4/s6/crit-s6rm3-plants/check.log`. Clippy `--all-targets -D warnings` is clean.
  nextest: 5635 tests run, 5635 passed (15 slow), 14 skipped. `cargo test --doc` is ok, and
  `cargo +1.100.1 fmt --all -- --check` is clean (`CHECK_EXIT=0`).
  `.githooks/baseline-check.sh --base 36bcd19a`: all 5 baselines pass (`BASELINE_EXIT=0`).
- No test failed, and the run had no SIGSEGV and no rustc crash.
- The clone has a clean working tree at `e620efe2`. The target dir is deleted.
