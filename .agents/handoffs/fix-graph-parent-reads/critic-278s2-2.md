# Critic review: #278 step 2, commit a46c2d65 (round 2)

Reviewed: `a46c2d65 refactor(large): build the shape of a large view in its component` on
`refactor/large-module-move`. This commit fixes findings 2 to 6 of round 1
(`critic-278s2-1.md`, on `f9079a15`). I read the diff and the old code (`b6055653`, which has the
same `src/` as before `f9079a15`). I also read the log of the full check of this tree,
`/tmp/s4-check-278h.log`: clippy passed, 4950 tests passed (the three new or changed tests among
them), the doc tests passed, and format-check passed with and without `--base f1ad49d9`. I built
nothing.

## Verdict: ACCEPT

Every finding in scope is fixed. The new findings are low or info. N1 corrects a claim of the
implementer and asks for a line in the PR description. It does not block this commit.

## Round-1 findings

| # | Outcome | Notes |
| - | ------- | ----- |
| 2 | fixed | Round 1 was wrong, and the implementer is right on the first claim. In the new order, `write_large::start` sees `large_shows()` and sends `Step::Start`. `Large::start_write` refuses it with `NOT_YET` because `scan_now()` is `None` before the scan (`src/core/large/editing.rs:35-43`). `start` still returns `true`, so `files::start_write` returns and no new-note editor starts. The new test `a_new_file_that_opens_large_writes_over_its_windows_once_its_lines_show` goes through the real path (`files_apply::file_made` → `write_when_open` → `LargeOpened`). It asserts the exact `NOT_YET` words, which only the `write: true` path can produce, and that the editor is not in `Mode::Write`. After the scan, `i` starts the large write mode and a typed word shows. The second claim of the implementer, that the old save "could have written over the file", is wrong (see below and N1). |
| 3 | fixed | `large::Msg::View { path, budget, height }`. `LargeDocs` holds `margin` (plain data, MODEL-2) and builds the `Shape`. The group forwards the fields of `Out::Large` and names no `text::windows`. `#[cfg(test)] pub(crate) fn with_margin` is a constructor that only the unit tests compile, so the program cannot call it. It is no door into the model and no 1:1 wrapper. All callers that give a `View` and depend on a small margin moved to `with_margin` (the `queries`, `steps` and `registry` tests, the three `range_read_tests` that use `open`, and `saving_large`). The remaining `LargeDocs::default()` users call `open(path, SHAPE)` with an explicit shape or open no view. The graph numbers are right: `core::docs::Docs → text::windows::{fn, Shape}` go (−2), and `core::large::registry::LargeDocs → text::windows::fn` comes (+1; `LargeDocs → Shape` was there already). `graph_cross_edges` goes from 1056 to 1055, `core → text` from 360 to 359, the `docs` out-count from 208 to 206, and `large` from 109 to 110. `app-graph.md` and the two `.dot` files agree. |
| 4 | fixed | `d.large.rows(10) == Some((vec![Row::Loading; 10], None))` before the scan asserts the loading rows of DOC-28. |
| 5 | fixed | `a_large_file_of_megabytes_names_its_budget_in_mb` (`3 << 20` → "3 MB") covers the MB branch of `too_large`. It is true that no requirement states the words: no line of `docs/zendo` or `docs/milestones` has "larger than … shows it from the disk", and DOC-27 is about memory. The comment no longer cites DOC-27. |
| 6 | fixed | `perform_files.rs:130` now cites DOC-27. Other "(A6b draft)" references stay in files that this change does not touch (`src/docs/notes.rs`, `src/core/docs.rs`, `src/core/large.rs`, `src/core/app/{msg,step,read_large}.rs`). Round 1 asked only for the changed line. |

## The old behavior of (2)

The old order was `Out::Shown { write }` first and `Out::Large` after it, and the library set no
large refusal (`Answer::Large(budget) => Out::Large { path, budget }`). So `files::start_write(app,
cmds, false)` ran with no large view. The steps were:

1. `write_large::start` was false.
2. `MayWrite` gave no refusal.
3. `note_facts` was `None` for a file with no text.
4. `start_write(app, cmds, true)` sent `editor::Msg::StartNew` and set `Mode::Write`.

`Writer::start_new` sets `path = None`. The editor did not take the path of the large file. Its
save goes through `write_note`: path `None` → `version::new_note_path(title)`, `Write { new: true }`.
NOTE-35 then saves at the next free name and does not change a file that exists. So the old save
could not write over the large file.

**My judgement:** the old behavior is a defect, but no data is lost. The user asked for write mode
on the new file and got write mode on another, empty, untitled note. The typed keys went there, and
a save made a stray new note. The large file stayed untouched.

- DOC-32 covers this: the user could not edit the large document in write mode. No new requirement
  is needed, and the Failure requirements rules do not apply, because no write of the large file
  was at risk.
- The PR description still says "Behavior for the user does not change". The PR should name this
  change as a defect fixed on the way, with its cause: the root handled `Shown { write: true }`
  before the large view opened (N1).

## New findings

| # | Location | Severity | Rule | Finding | Suggested fix |
| - | -------- | -------- | ---- | ------- | ------------- |
| N1 | PR #394 description; handoff of the implementer | low | Defects that the agent finds (name the defect and its cause) | `f9079a15` changed what the user gets when a new file is already large when its open answers. The PR still says "Behavior for the user does not change". The implementer also says the old save "could have written over the file", which is wrong: the old editor had no path, and NOTE-35 saves a new note at a free name. | When step 2 goes into the PR description, list it under the defects fixed on the way: "a new file that was larger than the budget at its open started write mode on an empty new note; its keys and its save went to a new note; now the large write mode is refused until the lines show (DOC-32)". State no data-loss claim. |
| N2 | `src/core/app/write_large_tests.rs:286` (comment of the new test) | low | Tests: tests name the requirements that they verify | The test names FILES-19, which is about the template of a new markdown file in a folder. The test checks no template. No requirement says that a new file opens in write mode. The code already cites FILES-19 for that (`files_open.rs:74`, `library.rs:50`, `library_said.rs:36`, `out.rs:36`), so this repeats an older misuse. Round 1 raised the same kind of finding about DOC-28 (finding 4). | Drop FILES-19 from the test comment and keep DOC-32 (and DOC-9 if wanted). In the handoff, note for the user's review that "a new file opens in write mode" has no requirement. Add no ID without approval. |
| N3 | `src/core/large/registry.rs:93` (`margin: windows::MARGIN`) | low (optional) | COMP-2 (graph cost) | `LargeDocs` already names `text::windows::Shape`. `Shape::default()` is `{ BUDGET, MARGIN }`. `margin: Shape::default().margin` may avoid the new edge `LargeDocs → text::windows::fn` and bring `graph_cross_edges` to 1054. I did not run the graph; the graph tool might count the call as a new edge too. | Optional: try it, and lower the baseline if the edge goes. |
| N4 | `src/core/app/write_large_tests.rs:292` (test name) | info | — | The name says the file "writes over its windows once its lines show", but write mode starts only on a second `i` after the scan. The `NOT_YET` words ("write mode starts when its lines show") can also read as an automatic start. The comment of the test states the real flow, and the words are older than this change. | No change needed. |
| N5 | `src/core/large/registry.rs:21,183` `Msg::Open { path, shape }` | info | — | It is older than this change and outside it. No program code sends `large::Msg::Open`; only tests do (`registry_tests.rs:89`, `read_large_tests.rs:683`). It is the only way left in the program to give a full `Shape` with a margin. | Outside this change. Optional, later: `#[cfg(test)]` on the variant and its arm, or remove it. |
| N6 | `a46c2d65`, the new app test | info | Tests (test-driven development) | `f9079a15` had already fixed the behavior, so the new test could not be seen failing at this commit. The test does fail on the old order: `StartNew` sets `Mode::Write`, and no `NOT_YET` words show. It also uses the new `LargeOpened { height }`. | No change needed. |

## Other checks

- **No change for the user.** Production builds the same `Shape { budget, margin: MARGIN }` as
  before, so this commit changes nothing the user sees. No snapshot changed.
- **Architecture.** The parent no longer builds a type of its child. `with_margin` exists only in
  tests. The model holds only data. CORE-1 holds: the core does no IO. COMP-4 holds: the library
  test gives the library model and `Msg::Opened`, and checks `Out` and `refused()`.
- **Size.** Each file is within 300 lines of code by the counting of `tests/governance/code_size.rs`.
  `library_feed.rs` has 325 physical lines and `perform_files.rs` has 310, but only lines of code
  count, and the check passed. `library_feed.rs` shrank by 7 lines.
- **Commit message.** The header has 66 characters, and the body has `Motivation:`,
  `Modifications:` and `Result:`. It names no AI tool. The version did not change, as in round 1
  (ADR 0041).
