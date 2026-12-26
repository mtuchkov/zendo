# C0 details: the lists behind ADR 0049

Working notes for steps C1 to C7. ADR 0049 holds the decisions; these lists become code
(`Cargo.toml`, `clippy.toml`, moved files) and then go with the handoff. Measured on
`boundaries/base` (`62eec738`), 2026-12-23.

## What each crate takes

| Crate | Modules |
| ----- | ------- |
| `zendo-base` | `core::shared` (re-exported by the core), `text` without the IO of `text::clipboard`, `keys`, `core::ui::memo` (`Fast`, the stamps), the type `Setting` (from `core::app`, named by `setup/config/mod.rs:33`) |
| `zendo-core` | `core` without the above, `responsiveness` |
| `zendo-runtime` | `runtime` (with `Driver`, `runtime/platform/driver.rs`), `agent`, `atomic`, `board`, `docs` (with `docs::delta`: no file of the core names it any more; its users are `runtime/docs/perform_view.rs`, `docs/disk.rs`, `setup/doctor/fix.rs`), `lsp`, `mcp`, `procs`, `repo`, `session`, `telemetry`, `setup` without `doctor` (config, state, sync, fonts, answers, logs, `exe`), the IO of the clipboard |
| `zendo` (root) | `main*.rs`, `src/bin` (the mocks), `setup::doctor`, `build.rs`, `lib.rs` (re-exports), `tests/` |
| `zendo-tea-demo` | `tea_demo` |
| `zendo-checks` | `tests/governance` |
| `zendo-test-support` | `test_folder`, `testing::{within_three_runs_now, over}`, `testing::waits` (`WITHIN`), the clock, environment and file helpers of the tests of base and core |

The cut of the runtime edge to doctor (`runtime/platform/mod.rs:40`, `doctor::help_version`):
the root passes the help text in from `main`, with the build values.

## The split of the clipboard

`zendo-base` keeps `base64` and `osc52`. `paste`, `paste_image`, `open_outside`, `dropped_files`
(reads `HOME`), the system tool and the re-export of `text/select.rs:10` go to the runtime.

## The lists of `clippy.toml` for base and core

Each file repeats the keys of the root `clippy.toml`, then:

- `disallowed-methods`: `std::fs::*` (read, write, read_to_string, read_dir, metadata,
  create_dir_all, remove_file, rename, copy), `std::fs::File::open`, `File::create`,
  `OpenOptions::open`, `Path::exists`, `is_file`, `is_dir`, `metadata`, `canonicalize`,
  `read_dir`, `std::process::Command::new`, `std::thread::spawn`, `std::thread::sleep`,
  `Instant::now`, `Instant::elapsed`, `SystemTime::now`, `chrono::Local::now`, `chrono::Utc::now`,
  `std::env::var`, `var_os`, `vars`, `current_dir`, `home_dir`, `TcpStream::connect`,
  `TcpListener::bind`, `UdpSocket::bind`, `std::io::stdin`, `stdout`, `stderr`.
- `disallowed-types`: `std::fs::File`, `std::process::Command`, `std::net::TcpStream`,
  `std::thread::JoinHandle`. Not the locks: `text` caches and `core/shared/items_index.rs`,
  `core/docs/find/list.rs` hold a `Mutex` or a `OnceLock`; MODEL-2 stays a check of the graph.

## Tests that call what the lists forbid (move to `zendo-test-support` calls, C3 and C5)

C3 moved the tests of base (see the section of C3); the tests of the core follow in C5.

About 55 test files of the core and 6 of base call `Instant::now`; 15 and 16 call
`env::var("PROPTEST_SEED")`; 4 and 3 use `std::fs`; `testing::now` and `testing::at` read the
clock; 52 test lines call chrono. Each becomes a call of a helper of `zendo-test-support`.

## Tests that use a higher layer today (C1 moves them)

- `core/agent/chat_input/composer_tests.rs`, `core/docs/tree_tests.rs`: `docs::disk`,
  `repo::tests`.
- `core/docs/library_tests.rs`: `docs::notes`, `repo::tests`.
- `text/markdown/mod_tests.rs`: `runtime::platform::budget`.

Each moves to the runtime crate or to the root `tests/` (P3 of #191), or loses the higher use.

## The number of `pub(crate)` items

784 = the non-test lines with `pub(crate)` in `src/core` without `shared` and `ui/memo.rs`:

```sh
git grep -c 'pub(crate)' -- src/core ':!src/core/shared' ':!src/core/shared.rs' \
  ':!src/core/ui/memo.rs' ':!*_tests.rs' | awk -F: '{s+=$NF} END{print s}'
```

## Uses of the version and the build values

`env!("CARGO_PKG_VERSION")`: `core/ui/overlay_keys.rs:48`, `lsp/messages.rs:95`, `mcp/mod.rs:147`,
`runtime/platform/terminal_crash.rs:20`, `telemetry/mod.rs:44,144`, and `setup/doctor/*` (root).
`option_env!`: `ZENDO_COMMIT`, `ZENDO_DIRTY`, `ZENDO_SRC` in `setup/doctor/version.rs` (root);
`ZENDO_DEV_BUILD`, `ZENDO_RELEASE` in `setup/exe.rs` (runtime: passed in).

C2b took the read of the core (`overlay_keys.rs`) out: the help shows the version of `Machine`.
The reads of the runtime (`lsp`, `mcp`, `telemetry`, `terminal_crash`, and `setup/exe` with
`ZENDO_DEV_BUILD` and `ZENDO_RELEASE`) stay in `src` and move in C5 with their crate: the root
passes the values to the runtime at its start. The check `version_source` reads `crates/` and,
until C5, the folders of `src` that become base and core; once the runtime is in `crates/`, it
fails each read that is left.

## C3: what base made public, and its test hooks

20 of the 53 non-test `pub(crate)` items of base became `pub`, those that the core, the runtime and
their tests name (`memo_weighed`, `counts::made_one` and `lines_read` stay `pub(crate)`: only base
calls them):

- `text::memo`: `memo`, `stamp`, `stamp_lines`.
- `text::counts`: `windowed`.
- `text::syntaxes`: `Engine` (its fields stay `pub(crate)`; new `on()`, `problems()`,
  `into_report()`), `PROCESS`, `Syntaxes` (now with `Default`), `Syntaxes::new`, `install`,
  `generation`, `build_from`.
- `text::highlight` (methods of `Syntaxes`): `knows`, `pieces`, `pieces_with`, `start`.
- `core::shared::tree::worktree::Change::under`, `text::hooks::EVENTS`, `core::shared::items::CHANGES`.

The test-only parts of base that the tests above it need (decisions of 2026-12-24, auto-approved
for the final review of the user):

- Always on, as `text::counts`: `items::items_walked`, `markdown::renders` and `rendered`,
  `windows::looked`. The diffs of `docs::delta` count only in a unit test of the root.
- The module `testing` of base, behind the feature `testing` that only the dev-dependency of the
  root turns on: `filled`, `render_chat`, `call_item`, `made_by_the_scan` with `ScanMade`, and the
  cells and the looks of rows (`styled_chars`, `assert_cells`, `looks`, `assert_look`).
  `cargo tree -e normal` shows base with no feature.
- `FileRequest::MoveFile` (a `cfg(test)` variant) went; a unit test of the runtime moves a file as
  a title does with `step::move_as_title`.
- `impl From<windows::Kind> for large_doc::Part` moved beside `Part` (the orphan rule).
- The tests of base reach the clock and the threads through `zendo-test-support`
  (`testing::now`, `since`, `proptest_seed`, `host::spawn`, `host::sleep`). The tests that start
  `git` or `sh` moved to `tests/editor/merge_git.rs` and `tests/cli_ops/hooks.rs`, so that no
  list of programs or writes gets an item.
- The guard of `workspace` reads the direct dependencies of base, crossterm, ignore and
  grep-searcher among them: ratatui brings crossterm (for the key events of `keys`) and with it
  rustix, libc and mio. The clippy file of base forbids the terminal calls of crossterm and ratatui
  (raw mode, the size, the read and the poll of events, `execute`, `queue`, `ratatui::init`,
  `Terminal`). Follow-up for C4: key and mouse types of zendo in base, converted in the runtime,
  and `ratatui-core`, would drop crossterm from base.

Timing after C3 (method below, `cargo check -q`, 3 runs, load 2 to 5 on 64 cores): an edit in
`crates/zendo-base/src/text/answers.rs` 9.6, 9.3, 9.4 s (base and the root rebuild); an edit in
`src/core/app/chat.rs` 9.3, 6.9, 7.0 s (the root only).

## C5: the core and the runtime in their crates

Taken on the word of the user of 2026-12-23 (auto-approved for the final review of the user):

- The test hooks of the core, behind its feature `testing`: `core::app::testing` (the large
  documents, `large_docs_of`, `large_view`, the notes, the written plan, and the steps
  `move_as_title`, `write` and `tree_file`, which replace the test-only variants
  `PlainMsg::Write`, `LibraryPlain::File` and `library::Msg::File`, gone). Of the runtime, behind
  its feature `testing`: `atomic::meet_halfway` and the pause hook of the locks, for two tests of
  doctor.
- The clippy file of the core forbids the IO of the list above, also in its tests; 80 test files
  take the clock, the seed and the test terminal (`testing::screen`) from `zendo-test-support`,
  and read the sources through `testing::files`. The tests of the library and of the tree, which
  answer as the runtime does, keep their files in memory (`docs::fake_disk`): no test of the core
  writes a file, so no list of writes gets an item.
- `main` reads the version once and gives it to the telemetry (`Telemetry::version`), the MCP
  server (`serve`), the report of a panic (`Restore::reports_in`) and the loop
  (`terminal::Start::version`), which gives it to each language server (`lsp::Start::version`).
  The marks of a development and of a release build are in `setup::doctor::version`.
- The temporary guard of the layers went: five planted paths up fail the build (E0433). The table
  `MAY_USE` of `workspace.rs` checks the layers in `cargo metadata`; base and the core depend on
  no crate of IO.
- `zendo_checks::at` finds a path of `src` that the root no longer holds in the crate that holds
  it; the graph reads its files in the order of their paths in `src`.
- A folder of a list follows the move of the folder in `baseline-check.sh` (Auto approve).

Timing after C5 (method below, `cargo check -q` and `cargo nextest run --no-run`, 3 runs, load 6 to
20): an edit in `crates/zendo-base/src/text/answers.rs` (`:` to `-`) 9.7, 10.1, 9.7 s and 32.8,
33.0, 32.9 s; in `crates/zendo-core/src/core/app/chat.rs` 9.8, 7.5, 7.2 s and 32.7, 28.1, 28.1 s;
in `crates/zendo-runtime/src/runtime/docs/large_save.rs` 7.2, 3.6, 3.4 s and 27.9, 19.2, 19.3 s.

## C6: the source checks that the compiler and clippy replace

Each check went with a planted mistake on the commit that removes it (D5); the bodies of the
commits hold the proofs.

| Check | Rule | Planted mistake and what fails |
| ----- | ---- | ------------------------------ |
| `core_interface` (whole file) | ADR 0049 Visibility | `pub(crate)` and `pub(super)` items of `core/mod.rs`, a `pub(in crate::core)` module and field, named from the runtime: E0603, E0616 |
| `core_source::the_core_does_not_name_the_runtime` with `runtime_paths.rs` | CORE-8 | `crate::runtime`, `zendo_runtime`, `zendo::runtime` in the core and in a unit test of it: E0433. `workspace::the_core_does_not_name_the_runtime` reads the dependencies |
| `core_source::the_core_uses_no_io`, `text_does_no_io`, `the_core_reads_no_clock` | CORE-1 | 30 forms of IO and of a clock in base and the core: `disallowed_methods`, `disallowed_types`, `print_stdout`, `print_stderr`, `dbg_macro`; the services of the runtime, tokio and the clock of the tests outside a test: E0433; `At::default()`: E0599 |

12 of the 30 forms passed clippy before C6; the clippy files of base and the core gained
`DirBuilder::create`, `process::id`, `thread::{current, yield_now, park, park_timeout,
available_parallelism}`, `env::vars_os`, `Receiver::try_recv` and `SystemTime::elapsed`, and
their `lib.rs` forbid `print_stdout`, `print_stderr` and `dbg_macro` (`allow-print-in-tests`).
The reviews of C6 added 18 bans, each proven by a planted call that failed clippy:
`os::unix::fs::{symlink, chown, fchown, lchown, chroot}` and `Path::symlink_metadata`, forms of
the marks `fs::` and `metadata(` that the 30 samples missed; and 12 that the old check missed too:
`Path::{try_exists, read_link, is_symlink}`, `path::absolute`, `UnixStream::{connect, pair}`,
`UnixListener::bind`, `UnixDatagram::{bind, unbound, pair}`, `ToSocketAddrs::to_socket_addrs`
and `os::unix::process::parent_id`. The `lib.rs` forbid, not deny, `disallowed_methods` and
`disallowed_types` too: a planted `allow(clippy::disallowed_methods)`, `allow(clippy::all)`,
`expect(clippy::print_stdout)` or inner `allow(clippy::disallowed_types)` fails with E0453.
The forbid covers only the lib, so `workspace::base_and_the_core_have_only_a_lib` keeps it the
only target of both crates, with `doctest = false` (neither crate had a doc test): a planted
`crates/zendo-core/tests/plant.rs`, `crates/zendo-base/build.rs` or `doctest = true` fails it.
`doctest = false` does not stop `cargo test --doc`, so
`doc_tests::base_and_the_core_have_no_doc_test` fails, by a rule stricter than rustdoc's, on a doc
attribute (also `include_str!`, `cfg_attr`), a block doc comment (`/**`, `/*!`), a fence of a
`///` or `//!` comment not tagged exactly `text`, and a doc line indented four columns past the
least indented line of its block. The plants of the reviews (a fence, a heading then an indented
line, `#[doc = …]`, `/** … */`) fail it; the fence of `keys/mod.rs` became `text`. `code_only`
also skips char literals, as `'"'`, apart from lifetimes and labels.

Round 6 of the review of C6 found four forms in which rustdoc ran a doc test that passed the
check, clippy and rustfmt (each planted with `std::fs::read_to_string` in base; no file of base or
the core used one):

- A doc block split by an attribute line: `/// Text`, `///`, `#[allow(dead_code)]`,
  `///     code`. The check takes a block as a run of consecutive doc lines; rustdoc joins all
  doc fragments of the item and removes their shared indent, so the last line is an indented code
  block.
- A fence inside a blockquote: `` /// > ``` ``, `/// > code`, `` /// > ``` ``. A fence must come
  first in the trimmed line.
- An open fence in a list item: `` /// - ``` ``, `///   code`, with no closing fence. A closed
  one is caught only at its closing line.
- A doc attribute passed through a `meta` macro argument:
  `macro_rules! m { ($m:meta) => { #[$m] pub fn p() {} } }` with
  ``m!(doc = "```\n…\n```");``. The exception for a doc metavariable looks for the word `doc`,
  so it exempts each metavariable in attribute position, and the call passes `doc = …` without
  `#[`.

Part 1 of R1 closed them: each form fails the check, and so do `include!` and a `#[path]` out of
`src` in base or the core.

The review of part 1 of R1 found more forms that rustdoc ran and that passed the checks (each
planted in `text/answers.rs` of base):

- The `//!` doc of a module and the `///` doc of its first item, joined across a blank line into
  one block by part 1 itself: the fence of the item closed the open `text` fence of the module.
  The check of C6 found it.
- A fence on a continuation line of a list item, `/// - item`, `///   ```text`, then `/// ````
  outside the item, which opens a fence of its own. Also a list in a block quote and a block
  quote in a list.
- `$h [doc = $t]` in a rule of a macro, with `#` passed as a `tt`; `$h [path = $p]` the same way.
- `# [doc = …]`, with a space after `#`, kept from rustfmt by `#[rustfmt::skip]`.
- `use core::include as inc;`, a macro that calls `$i!` with `include`, and a `#[path]` to a file
  that is not `.rs` or to a `_tests.rs` file with no `cfg(test)`, which no check read.

Each fails now. A doc block ends where `//!` turns to `///`. A fence on a line indented to the text
of the last list item stands in that item. Each fence in a block quote is found. `doc_macros`
finds a `tt` metavariable followed by a bracket, a `!` or a `tt`. `clippy_files/hashes.rs` finds
each `#` that does not start an attribute at once (`#[` or `#![`). `outside_src` finds `include` in
a `use`, a macro named by a metavariable and a `#[path]` to a file that is not `.rs`. The check of
the doc tests reads the unit tests too.

The review of these fixes found two more ways past `outside_src`, each run by rustdoc: a raw
identifier (`r#include!(…)`, `use core::r#include as inc;`, `#[r#path = "x.txt"]`), and
`include $b` in a rule, with the `!` passed as a `tt` (`h!(!)`). Each fails now: the checks
compare each word without its `r#`, any `include` in a `macro_rules!` fails, and so does `$i $b`
with `$b:tt`. The rules on the `#` of an attribute read only `tt` metavariables: only a `tt`
carries a `#` or the bracket after it (rustc refuses an `expr` or a `stmt` there), so an index
`$a[0]` or an operator `$a $o $b` passes. A macro called by a metavariable (`$cb!(1)`, any
fragment) stays refused on purpose: a call could name it `include`. No code of base or the core
calls one.

Left: the checks read tokens, so they miss a doc or an `include!` that a macro of another crate
writes.

The check of the forbid reads the code without its comments and strings
(`clippy_files/code_only.rs`): a lint in a comment of the list or a forbid line in a doc attribute
does not count.
`clippy_files::the_core_uses_no_io`, the acceptance test of CORE-1, checks the bans and the lints.

Kept, with the reason:

- `tea_demo_source::the_demo_uses_no_zendo_code`: ADR 0049 lets any crate take
  `zendo-test-support` as a dev-dependency, so a test of the demo that names it builds.
- `core_source::the_tests_of_the_core_wait_for_nothing` (CORE-4): `zendo-test-support` gives
  `testing::waits`, and clippy does not forbid a channel.
- `the_model_holds_no_handle`, `the_model_holds_no_command` (MODEL-2): rules of the shape of the
  model; clippy lets the core hold a lock.
- `the_models_outside_the_core_are_pure`: most of its models are in the runtime, which has no
  clippy file of IO (`text/windows` is in base, under its clippy file); it also checks the
  handles of MODEL-2 in them.
- The other checks of `tea_demo_source`: the core and the runtime of the demo are one crate.
- The app graph, `core_update`, `pillars`, `wrappers` and the rest of `core_source`: links inside
  the core, which crates do not see (C6).

Timing after C7 (method below, `cargo check -q` and `cargo nextest run --no-run`, 3 runs, load 12
to 57): an edit in `crates/zendo-base/src/text/answers.rs` 13.1, 11.2, 11.1 s and 34.8, 49.6,
46.9 s; in `crates/zendo-core/src/core/app/chat.rs` 13.0, 8.0, 8.4 s and 34.8, 29.6, 29.1 s; in
`crates/zendo-runtime/src/runtime/docs/large_save.rs` 7.7, 4.2, 5.8 s and 30.0, 21.5, 30.8 s.
The best runs are near those of C5: C6 changed no crate boundary.

## The timing method

Script used for the table of ADR 0049 (in a `git archive` copy, own warm target,
`CARGO_INCREMENTAL=0`):
for each of `src/text/answers.rs` (`{FONT_RECIPE}:{terminal}`), `src/core/app/chat.rs`
(`"agent session {}{}"`) and `src/runtime/docs/large_save.rs` (`"the edits are not over the lines
of the file"`), three times: toggle one character of the literal, time `cargo check -q`, then time
`cargo nextest run --no-run`; keep the best. All runs (s):

| File | check | no-run |
| ---- | ----- | ------ |
| text | 11.5, 17.1, 10.8 | 65.4, 73.5, 53.4 |
| core | 11.5, 12.5, 10.6 | 54.3, 63.5, 55.3 |
| runtime | 11.6, 16.2, 11.8 | 62.0, 77.4, 69.4 |
