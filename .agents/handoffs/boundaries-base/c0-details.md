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

## The timing method

Script used for the table of ADR 0049 (in a `git archive` copy, own target):
for each of `src/text/answers.rs` (`{FONT_RECIPE}:{terminal}`), `src/core/app/chat.rs`
(`"agent session {}{}"`) and `src/runtime/docs/large_save.rs` (`"the edits are not over the lines
of the file"`), three times: toggle one character of the literal, time `cargo check -q`, then time
`cargo nextest run --no-run`; keep the best. All runs (s):

| File | check | no-run |
| ---- | ----- | ------ |
| text | 11.5, 17.1, 10.8 | 65.4, 73.5, 53.4 |
| core | 11.5, 12.5, 10.6 | 54.3, 63.5, 55.3 |
| runtime | 11.6, 16.2, 11.8 | 62.0, 77.4, 69.4 |
