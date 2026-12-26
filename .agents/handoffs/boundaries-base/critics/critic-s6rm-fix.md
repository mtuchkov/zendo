# Critic review: fixes of the S6 removal (`36bcd19a..36b1e2a6`, branch `s6-removal`)

Clone `/data0/tmp-s4/s6/crit-s6rmfix` at `36b1e2a6`. I am a critic with a fresh context, and I
did not write the change or its fixes.

## Verdict

**Accept the fixes F1-F4, with one condition: the full check is still open.** Each fix does
what the earlier critic asked. Every plant fails clippy, the helpers add no door, and no number
of a baseline changed. The full check of common.md did NOT finish here: it was stopped while
clippy was still compiling, when the run had to hand back. Run it on `36b1e2a6`, together with
`.githooks/baseline-check.sh --base 36bcd19a`, before the commit counts as checked. The
implementer reports six green full runs (nextest 5635 passed, 14 skipped).

## Per finding

| ID | Result | Evidence |
| -- | ------ | -------- |
| F1 | fixed | I wrote my own plants: path call, UFCS `Receiver::recv(&r)` and method call. In `zendo-base/src/keys/free.rs`, all four forms (`channel`, `sync_channel`, `Receiver::recv`, `Receiver::recv_timeout`) give "use of a disallowed method" (`cargo clippy -p zendo-base --all-targets -- -D warnings`). In `zendo-core/src/responsiveness/mod.rs` all four forms give the same error (`-p zendo-core`). Each plant was reverted with `git checkout HEAD -- <path>`. The plan record now says "only in `core/`". |
| F2 | fixed | Core plant in `core/app/after.rs`: `ratatui::crossterm::terminal::supports_keyboard_enhancement()` and `std::io::stdout().is_tty()` give a disallowed method for `crossterm::terminal::supports_keyboard_enhancement` and for `crossterm::tty::IsTty::is_tty` (69:31, a separate error from `std::io::stdout`). Base plant in `core/shared.rs`: `SyntaxSet::load_from_folder`, `SyntaxSetBuilder::add_from_folder`, `dumps::from_dump_file` and `dumps::from_uncompressed_dump_file` (with a `ThemeSet` type argument) each give a disallowed method. All four plants were reverted. `clippy_files` keeps the new bans (IO_BANS 53, TERMINAL_BANS 7, SYNTECT_BANS 4 for base). |
| F3 | fixed | ADR 0047 lines 65 and 78 are reference-only edits, and the ADR status stays `draft`. Milestone `legacy-io-and-seam.md`: the acceptance bullet now says the build holds the key. The wording is accurate. |
| F4 | fixed | CORE-1 is gone from `app_graph.rs:470` and `:1074` and from `nodes_tests.rs:45`. |

Helpers: `host::channel` and `host::recv_timeout` in `zendo-test-support` sit beside
`spawn` and `sleep`, the precedent of C3. `zendo-test-support` is listed under
`[dev-dependencies]` in both base and the core, so production code cannot reach the helpers.
Their only caller is the `#[ignore]` probe `text/decor_probe_tests.rs`. There is no `testing`
hook, no `cfg(test)` re-export and no exception. No file of `tests/` changes in
`42847a0c..36b1e2a6`, and none of the 5 baseline files changes in it.

Removal: `dfa41362` has not changed (it is still an ancestor, and its diff is the one the first
critic reviewed). My plants at `36b1e2a6` give E0433 for each: `zendo_runtime::board`,
`crate::lsp` and `zendo::procs` in the core, and `crate::telemetry` and `zendo_runtime::repo`
in base. The removal still drops only what the compiler holds.

Commits: all three messages pass `.githooks/commit-msg`. The author is the user. There is no
AI attribution, no Co-Authored-By line and no version bump.

## New findings

| ID | Location | Severity | Rule | Finding | Suggested fix |
| -- | -------- | -------- | ---- | ------- | ------------- |
| N1 | `crates/zendo-base/clippy.toml` | low (was there before; the list of F2 was not complete) | CORE-1 | With the syntect features of the workspace (`parsing`, `yaml-load`, `dump-load`), three more public functions read the disk and are not banned. `SyntaxSet::find_syntax_for_file` has no cfg and calls `File::open` (syntax_set.rs:261). `highlighting::ThemeSet::discover_theme_paths` has no cfg and walks a folder (theme_set.rs:25). `easy::HighlightFile::new` needs only `parsing` and calls `File::open` (easy.rs:176). I found these by reading the syntect 5.3.0 source and did NOT plant them. The plant is ready at `/data0/tmp-s4/s6/crit-s6rmfix-plant-base.rs`. | Add the three paths to `disallowed-methods` and to `SYNTECT_BANS`, each proved by a plant. |
| N2 | `crates/zendo-core/clippy.toml` | low (was there before) | CORE-1 | Crossterm, which the core reaches through ratatui, reads the environment in `crossterm::style::available_color_count` (COLORTERM, TERM) and in `crossterm::style::Colored::ansi_color_disabled` and `ansi_color_disabled_memoized` (NO_COLOR). These are not banned. Found by reading crossterm 0.29.0 and not planted; the plant is at `/data0/tmp-s4/s6/crit-s6rmfix-plant-core.rs`. That plant also tests `std::sync::mpmc::channel`, whose stability on the toolchain is not checked. Also: the `Display` of `Colored` reads NO_COLOR once, which no ban of a method can cover. | Ban the three paths (and `std::sync::mpmc::channel` if it is stable), each with a plant, or record the gap as known. |
| N3 | `crates/zendo-base/clippy.toml`, `crates/zendo-core/clippy.toml`, the new syntect and crossterm entries | info | doc accuracy | The reason "a test reaches it through zendo-test-support" is not true for the syntect and crossterm-query bans, because zendo-test-support offers no such path. The older crossterm entries share the same template. | Use a reason that fits, for example "base does no IO (ADR 0049): the runtime reads the syntaxes". |
| N4 | `crates/zendo-checks/tests/governance/clippy_files.rs:248` | info | style | The edited comment line is 141 characters long, while the comment around it wraps at 100. rustfmt does not wrap comments, so fmt passes. | Rewrap the comment. |

## Not done

- The full check of common.md on `36b1e2a6` (it was stopped during clippy) and
  `baseline-check.sh --base 36bcd19a`. The partial log is at `/data0/tmp-s4/s6/crit-s6rmfix-check.log`.
- The plants of N1 and N2.
