# A6b stage 7: release measurements of large documents (a1db4dcc)

Date 2026-12-09, 09:04 to 09:23. Machine: AMD Threadripper 3970X, 64 threads, 125 GB RAM, NVMe
(`/data0`, btrfs, 93 % full). Load (`uptime`): 17.2 at the start (10 MB run), 14.4 (50 MB),
11.9 (200 MB), 10.4 (200 MB CRLF), 9.1 (1,000 MB), 7.2 at the end. Other agents were building, so
single numbers can have scheduling noise. The machine was never short of CPUs.

## Method

- Scratch copy `git archive a1db4dcc`, `CARGO_INCREMENTAL=0`, target inside the copy;
  `cargo build --release -j 8` and `cargo test --release --lib --no-run` (release profile, no
  debug assertions).
- Harness: `src/runtime/terminal_measure_tests.rs`, an `#[ignore]` test in the `terminal` module.
  It runs the real loop of the program (`terminal::run_on`) with the real executor and disk
  services (`begin_with` + `Executor::start(Context::new(root))`). A `TestBackend` keeps the text
  of the last 256 frames with their times. The telemetry is on, with `Budget::each_cycle()`, so
  every cycle (`slow_cycle`: from the first message that draws to the filled buffer, BUDGET-2) and
  every `update` (`slow_update`) is a record. The app comes from `core::app::new::init` with a temp
  root and a config of `music = false`, `tips = false`. The open is `files::open_file` before the
  loop starts, so "open" counts from that step to the first frame that shows the first line of the
  file with no `loading…` row.
- A script thread sends keys as the input thread does (`Input { read: now }`):
  1. Wait for the first view, then 500 ms of quiet.
  2. Hold PgDn for 2 s: a key every 33 ms, 61 keys, about 2,000 lines.
  3. Press End and wait until a frame shows the last line; then Home and the first line.
  4. Wait 1 s, then read the RSS.
  5. Press `i`, type `X` at the top line and wait for the frame with it.
  6. Press Esc to save. The save is done when the file has its length + 1 and `doc.md~~` is gone.
  7. Wait 1 s, then press ctrl-q.
  RSS comes from `/proc/self/status`. The peak (VmHWM) starts again at each phase through
  `/proc/self/clear_refs`. The cycles go to the phases by their `at` time.
- Command for each file, with each size run twice:
  `ZENDO_MEASURE_FILE=<dir>/doc.md target/release/deps/zendo-<hash> --ignored --exact runtime::terminal::measure::measure_large_document --nocapture`
- Files: `/tmp/s0-r33-gen.py` (seed 42). The first line is `ZFIRST …` and the last is `ZLAST …`.
  - Headings, list items and paragraphs of 5 to 40 words; 8 % CJK lines of 10 to 120 characters
    (3 bytes each); 0.2 % long lines of 2 to 36 KB; 7 % empty lines.
  - Each line ends with a counter ` pN`. LF, plus one CRLF file at 200 MB.
  - Sizes are decimal. 10,000,000 B is less than the 10 MiB budget, so it opens through the note
    path (held whole, DOC-27). 12,000,000 B is the smallest size on the large path.
  - Each file was deleted after its runs. At most 1 GB of generated files at a time, plus the
    1 GB `doc.md~~` backup while the 1 GB save runs.
- Not done: a launch of the release binary in a real terminal. The loop, the core and the services
  are the code of the program; only the terminal is a test backend.

Each cell gives run 1 / run 2. "Longest cycle" is the longest single loop cycle, `update` calls and
`view` together (BUDGET-1: 8 ms). "Wall" runs from the read of the key to the first frame that
shows the result. The baseline RSS before the open is 30.1 to 30.4 MB.

## 10 MB (10,000,000 B: note path, held whole)

| Measure | Wall | Longest cycle (longest `update`) |
| -- | -- | -- |
| Open, to the first view | 769 / 777 ms | **78.4 / 84.2 ms** (`DocumentOpened` 77.6 / 83.5 ms); also **11.2 ms** (`NotesLoaded` 10.7 ms) in run 1 |
| PgDn held 2 s (61 keys) | text 1.6 ms after the last key | 3.8 / 5.2 ms (`Tick` 3.1 / 4.1 ms) |
| End | 4.8 / 4.8 ms | 4.4 / 4.2 ms |
| Home | 3.5 / 4.7 ms | 3.1 / 4.1 ms |
| `i` (write mode on) | n/a | 3.2 / **14.2 ms** (`Key` 2.6 / 13.6 ms) |
| Edit key `X` | 1.3 / 1.4 ms | 3.0 / 3.1 ms |
| Save (Esc to file written) | 79 / 75 ms | 6.9 / 6.9 ms (`NotesLoaded` 6.3 ms) |
| RSS | | peak open 114 / 169 MB; held 115 / 158 MB; peak save 154 / 179 MB; after save 154 / 178 MB |

## 12 MB (12,000,000 B: large path, just over the budget)

| Measure | Wall | Longest cycle |
| -- | -- | -- |
| Open | 9.0 / 9.9 ms | 0.77 / 0.67 ms |
| PgDn held 2 s | text 1.0 / 0.9 ms after the last key; 2 `loading` frames | 0.98 / 0.92 ms |
| End / Home | 0.9 / 1.1 ms, 0.9 / 1.0 ms | 0.53 / 0.67 ms, 0.50 / 0.56 ms |
| Edit key | 0.8 / 1.0 ms | 0.44 / 0.53 ms |
| Save | 76 / 74 ms | 3.6 / 3.2 ms (`Large` 2.9 / 2.8 ms) |
| RSS | | peak browse 36.5 / 35.9 MB; held 36.5 / 35.9 MB (+6 MB); peak save 54 / 54 MB; after save 37 / 37 MB |

## 50 MB

| Measure | Wall | Longest cycle |
| -- | -- | -- |
| Open | 31 / 30 ms | 0.59 / 0.89 ms |
| PgDn held 2 s | 0.8 / 0.8 ms after the last key; 2 `loading` frames | 1.6 / 1.7 ms (view 1.6 ms) |
| End / Home | 0.9 / 0.8 ms, 0.9 / 0.8 ms | 0.50 / 0.45 ms, 0.47 / 0.43 ms |
| Edit key | 1.0 / 0.8 ms | 0.66 / 0.41 ms |
| Save | 267 / 250 ms | 0.80 / 0.83 ms |
| RSS | | held 35.9 / 36.4 MB (+6 MB); peak save 126 / 128 MB; after save 36.5 / 36.9 MB |

## 200 MB, LF

| Measure | Wall | Longest cycle |
| -- | -- | -- |
| Open | 113 / 104 ms | 0.85 / 0.83 ms |
| PgDn held 2 s | 0.8 / 0.8 ms after the last key | 0.85 / 1.5 ms |
| End / Home | 0.9 / 0.8 ms, 1.1 / 1.1 ms | 0.66 / 0.46 ms, 0.66 / 0.48 ms |
| Edit key | 0.9 / 0.8 ms | 0.46 / 0.44 ms |
| Save | 987 / 967 ms | 0.81 / 0.68 ms |
| RSS | | held 36.8 / 36.1 MB (+6 MB); peak save 413 / 412 MB; after save 37.3 / 37.0 MB |

## 200 MB, CRLF

| Measure | Wall | Longest cycle |
| -- | -- | -- |
| Open | 104 / 105 ms | 0.75 / 0.59 ms |
| PgDn held 2 s | 0.8 / 1.4 ms after the last key | 1.7 / 1.0 ms |
| End / Home | 1.0 / 1.0 ms, 1.0 / 0.9 ms | 0.63 / 0.55 ms, 0.54 / 0.53 ms |
| Edit key | 1.1 / 0.8 ms | 0.61 / 0.53 ms |
| Save | 976 / 937 ms | 0.74 / 6.1 ms (run 2: `update` calls 0.1 ms, view 0.34 ms; the rest is loop time outside both) |
| RSS | | held 36.0 / 36.2 MB; peak save 411 / 411 MB; after save 36.8 / 36.9 MB |

## 1,000 MB

| Measure | Wall | Longest cycle |
| -- | -- | -- |
| Open | 508 / 519 ms | 0.62 / 0.59 ms |
| PgDn held 2 s | 1.0 / 0.9 ms after the last key | 0.84 / 1.05 ms |
| End / Home | 0.9 / 1.0 ms, 1.0 / 1.1 ms | 0.55 / 0.57 ms, 0.58 / 0.68 ms |
| Edit key | 0.8 / 0.8 ms | 0.51 / 0.44 ms |
| Save | 4.49 / 4.39 s (5 diagnostic runs: 4.18 to 4.35 s) | **30.7 / 13.7 ms** (`update` calls 0.16 / 0.13 ms, view 0.35 / 0.34 ms); 5 more runs: 1.7 to 5.1 ms |
| RSS | | held 36.7 / 36.3 MB (+6 MB); **peak save 1,933 / 1,936 MB**; after save 38.0 / 37.3 MB |

## Over BUDGET-1 or over 10 MB held

1. **10 MB note, open: one `update` of 76 to 84 ms (3 runs).** Temporary timers in
   `files_open.rs:document_opened` split the time:
   - about 30 ms in `src/core/app/fit_model.rs:hold_document`;
   - about 44 ms in `src/core/app/fit.rs:read_model` (the rows and geometry of the whole note).

   The note path builds both for the whole 10 MB text on the loop. The large path is not used
   below 10 MiB.
2. **10 MB note, open: `NotesLoaded` 10.7 ms** (run 1; the save phase shows 6.2 ms), in
   `src/core/app/files.rs:notes_loaded` with a 10 MB note in the library.
3. **10 MB note, `i`: `Key` 13.6 ms** in run 2 (2.4 to 2.6 ms in the other two runs). Write mode
   starts on the whole note (`files::start_write`). The cause is not isolated; it is a sometimes
   overrun.
4. **10 MB note memory: about 115 to 178 MB of RSS held** (+85 to +148 MB over the baseline,
   about 8 to 15 times the file). DOC-27 allows a note of 10 MB or less to be held whole, so this
   is not a window overrun. The memory is the rendered blocks and geometry of the whole note
   (items 1 and 2), and it grows after a save.
5. **1,000 MB save: one cycle of 30.7 ms and one of 13.7 ms** (one in each run, at the end of the
   save: 3 `Large` answers in the cycle). Their `update` calls (0.16 ms) and view (0.35 ms) are
   small, so the time is loop time outside the core: `executor_run` and the frame prologue.
   - Temporary timers caught one `Executor::run` of 2.5 ms (`src/runtime/executor.rs:run`, the
     `std::thread::spawn` for each `Cmd::Large` read). Its thread had 0.26 ms on the CPU and 0 ms
     in the run queue, so it was blocked in the kernel.
   - Reading: the save holds and frees about 2 GB (the whole file plus the edited copy, DOC-31)
     and writes 2 GB (`~~` backup and the file in place). Thread spawns (stack mmap) and page
     faults on the loop then wait for kernel memory locks or reclaim.
   - The overrun did not come back in 5 more runs (longest 5.1 ms). It is real but sometimes
     happens and depends on the machine. A spawn-free lane for the large reads would avoid this
     path.

   The same kind of cycle reached 6.1 ms at 200 MB CRLF, under the budget.
6. **Save peak RSS is about 2 times the file**: 54 MB at 12 MB, 127 MB at 50 MB, 412 MB at
   200 MB, 1.93 GB at 1,000 MB (`src/runtime/large_save.rs:save_with`: `under_lock` reads the
   whole file, and `draft.edits().apply` makes a second whole copy). DOC-31 allows this ("The
   memory holds the whole text only then"). It is above 10 MB, but only during the save. After
   the save the RSS goes back to 37 to 38 MB.

The large path holds RSS within the 10 MB budget at every size: +6 MB over the baseline, flat from
12 MB to 1 GB (DOC-27). No key cycle on it went over 1.7 ms. The open scales with the scan, about
0.5 ms/MB: 9, 31, 104 to 113 and 508 to 519 ms. It stays off the loop, with cycles of 0.9 ms or
less. PgDn held never waited for text: 2 `loading` frames, and the text 1 ms after the last key.
CRLF costs the same as LF.

## Files

- `/tmp/s0-r33.patch`: the harness (`src/runtime/terminal_measure_tests.rs`, 323 lines, an
  `#[ignore]` test) and the 4-line module wiring in `src/runtime/terminal.rs`.
  - Clippy passes with `-D warnings` (`cargo clippy --lib --tests`).
  - It is worth keeping as an ignored test to measure again. Watch three things: it is
    Linux-only (`/proc`), it reads `ZENDO_MEASURE_FILE`, and it writes `.git`, `.zendo`, the config
    and the telemetry into the folder of the file.
- `/tmp/s0-r33-gen.py`: the generator.
