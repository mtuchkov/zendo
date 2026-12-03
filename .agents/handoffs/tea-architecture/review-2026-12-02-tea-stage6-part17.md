---
status: "completed"
date: "2026-12-02"
scope: "branch tea-architecture, stage 6 part 17 (plan 6.3e1): 507639db"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: stage 6 part 17 of the move to The Elm Architecture

The review covers 507639db (plan 6.3e, part e1). `Kept` now shows its blocks (`BlockView`,
`BlockState`) and keeps prefix sums of lines and rows, rebuilt in `update`. It finds the blocks of
a row window and of a source line by binary search. `Document` builds its `Geometry` only when a
reader asks, and write mode asks none. The rows of write mode (`write_shown`) are keyed by the
slot of the editor (the float by its open time, or the note pane), the path and the version of
the editor. They are no longer keyed by a stamp of every line. Words and the over-limit row are
made once per miss. The block views, the lookups and the lazy geometry are correct. Inside one
app, every path that changes the lines of the pane or of a float raises the version or changes
the slot. The new key is not a hash of the input, though, and two models that share the thread
also share the cache. A second app in the same test thread therefore draws the rows of the first
(D17-1). The main claim of e1 also does not hold: every `write_plan` call still stamps every
line, through the tags of the head (D17-2). The test meant to show that no line is read cannot
see that stamp (D17-3).

## Scope

Reviewed: the diff of 507639db (`kept.rs`, `kept_view.rs`, `geometry.rs`, `writer.rs`, `fit.rs`,
`read_plan.rs`, `write.rs`, `memo.rs`, `text/editor/mod.rs`, and the tests in `kept_tests.rs`,
`geometry_tests.rs`, `version_tests.rs`, `tests/document_text.rs`, `tests/float.rs`). Also
reviewed, where the new key depends on them: every writer of `Editor::lines` (`edit.rs`,
`select.rs`, `marks.rs`, `fence.rs`, `date.rs`, `wrap.rs`, `history.rs`, `Msg::Line`,
`retitle`), every replacement of a draft editor (`hold`, `rebase`, `keep_saved`, `start_new`,
`start_on`, `external`, `Float::new`, `CloseFloat`, `moved`), `write_head` and `note_head`,
`read::update`, and the readers of `Document::geometry`. These were checked against DOC-1, DOC-2,
DOC-7, DOC-10, DOC-17, VIEW-6 and BUDGET-1.

Not reviewed: parts e2 to e5 and 6.3d. The findings do not count their absence. That includes
the walk of `BlockStore` and the copy of the lines in `fit_written`, which still make a typed key
cost about 12 ms on 300 KB.

Each finding was reproduced with a probe in a copy of the repository. The probes are not in the
repository.

Probes that found no defect:

- Every writer of `Editor::lines` is followed by `touch`, `changed` or `set_lines`, and `resume`,
  `keep_external` and `flush` do not change the lines. Each replacement of the pane editor goes
  through `Editor::after`. A float starts at version 0 under its own slot. A rename changes the
  path in the key, so it only causes a miss. Theme, width, head (with the recap and the tags),
  title row, cursor row, language and word limit are all in the key. In one app, the memo is not
  served stale after an edit.
- Mutations: removing the slot fails `a_second_float_shows_its_own_text`. An eager `geometry()` in
  `Document::update` fails `a_key_in_write_mode_makes_no_geometry` and
  `the_geometry_is_made_when_a_reader_asks`. Changing `<=` to `<` in `blocks_in` fails
  `the_blocks_of_a_row_window` and the property test. Removing `touch` from `quote_lines` fails
  `each_change_of_the_lines_makes_a_new_version`.
- `offsets` is set in `Kept::new` and in each `update`, and `Kept` has no other constructor and no
  `Default`. The property test compares the views with sums over the blocks after stale and raw
  tails. Its lines include a title and `---`, so blocks with zero rows occur. `stale()` reads
  `offsets[s]` with `s <= len`, which is in bounds.
- The lazy geometry cannot be stale. Each change makes a new `Document` with an empty `OnceCell`.
  The cell is built from that document's own `kept`, `head` and `key`, and an `Rc` handed out
  earlier stays the geometry of its own key. `Document::of` keeps key 0 with an empty geometry, as
  before.

## Findings

| ID     | Severity | Location | Finding | Requirement | Outcome |
| ------ | -------- | -------- | ------- | ----------- | ------- |
| D17-1  | medium   | `src/core/ui/write.rs:161` | The key of the rows of write mode names the editor only by its slot and version, so two models in one thread, or two floats opened at the same time, get the rows of another text. | VIEW-6, DOC-2 | fixed |
| D17-2  | medium   | `src/core/ui/read.rs:28` | Every `write_plan` call on a note still stamps every line, through the tags in the head, and each edit joins and scans the whole text for the tags. | BUDGET-1, DOC-7 | fixed |
| D17-3  | low      | `tests/document_text.rs:568`, `src/core/ui/write.rs:147` | `the_rows_of_write_mode_are_found_with_no_read_of_the_lines` counts only the lines read on a miss, so it passes when every line is stamped in the key. | BUDGET-1 | fixed |
| D17-4  | low      | `src/core/editor/geometry.rs:85` | `Document::kept()` gives rows that start at the body, while the `Geometry` rows start after the head, and the head count is only available from the full geometry. | DOC-2, DOC-10 | fixed |
| D17-5  | low      | `src/text/markdown/kept.rs:131` | `update` rebuilds all prefix sums from block 0 on each key, which adds one more pass in the size of the note that e5 must remove. | BUDGET-1 | skipped |

### D17-1: the rows of write mode are keyed by identity, not by input

`write_shown` keys its memo by `(slot, path, version, head, title, row, lang, width, theme,
word limit)`. The slot is `None` for the note pane and the open time of a float. The memo is
thread-local. Each new app starts its pane editor at version 0 and follows the same version
sequence, so two apps in one thread that hold the same note can have the same key for different
texts. Before this commit the key held the lines, and the cache was safe across models. The
project already tests that rule for read mode (`a_second_start_shows_its_own_text`, DOC-2: "the
key of the rows names the model that holds the text"). VIEW-6 says that the cache keeps each
result "under the hash of its input".

Probe `probe_two_apps_share_the_rows` (`tests/float.rs` of the copy): app `a` opens the note, `i`,
types `AAAA` and draws. Then app `b` opens the same note in the same thread, `i`, types `BBBB` and
draws. Both are at version 6. The text of `b` is `BBBB# Idea`, but its screen shows
`AAAA# Idea`. The probe passes at c0b342d6 and fails at 507639db. Tests do run several apps in one
thread (`alt_n_opens_a_float_from_every_pane` makes five, and `a_second_start_shows_its_own_text`
makes two). A test like these that writes in each app can pass or fail for the wrong reason.

Probe `probe_two_floats_same_time` (`tests/document_text.rs` of the copy): two floats opened with
the same `at`, `AAAA` typed in the first and `BBBB` in the second. The second float draws
`AAAA`. In the app, `at` comes from separate messages, so equal times need a clock step back or a
replay with fixed times. That is unlikely, but the slot depends on the wall clock to tell two
editors apart.

Suggested fix: give the slot an identity that the model owns and that is deterministic. For
example, the writer counts the floats it opened, and the slot is that count. Do not share the
cache between models: keep the write rows in the view cache of the app, or clear the kind
`write-rows` when an app starts. Add the two probes as tests. If the key by version stays, VIEW-6
needs a revision that allows "the identity and version of its input". That revision needs the
approval of the user.

### D17-2: the head still stamps every line on each call

`write_shown` calls `write_head`, and for the pane on a note that calls `note_head`. There,
`app.docs.writer.held_hash().unwrap_or_else(|| memo::stamp(&editor.lines))` is the key of the
tags. In write mode `held_hash()` is `None`, because the version moved on from the held text. So
each `write_plan` call hashes every line, and `write_plan` runs at least three times per key and
once per draw. On each new version the `tags` memo misses and runs
`tags_in(&editor.text())`, a join and a scan of the whole note. The plan for e1 says that
`write_plan` and `write_shown` key on the version, "not on a stamp of all lines". The doc comment
of `write_shown` says that "a found result reads no line of the text".

Probe `probe_bench_write_key` (release, a prose note at width 120 and height 50, the cursor near
the top, 60 keys):

| Note | Commit | Typed key + draw | Cursor move: key | Cursor move: draw | `write_plan` on a hit |
| ---- | ------ | ---------------- | ---------------- | ----------------- | --------------------- |
| 326 KB | c0b342d6 | 12.9 + 2.0 ms | 342 µs | 1.87 ms | - |
| 326 KB | 507639db | 12.1 + 1.45 ms | 175 µs | 1.31 ms | 72 µs |
| 326 KB | 507639db, tags keyed by version | 11.9 + 0.93 ms | 35 µs | 0.82 ms | 2.7 µs |
| 1.3 MB | 507639db | 54.2 + 3.2 ms | 716 µs | 2.85 ms | 282 µs |
| 1.3 MB | 507639db, tags keyed by version | 53.6 + 1.26 ms | 100 µs | 0.87 ms | 2.6 µs |

The commit improves a key by about 1.5 ms (the message says 12.5 to 10.6 ms). The cost of a cursor
move and of a draw still grows with the size of the note, and the line stamp in the head is most
of it.

Suggested fix: key the tags of the head by the same identity and version as the rows (or keep
the tags in the writer for each version), not by `stamp(&editor.lines)`. Add the counter of
D17-3 to that path. The scan of the tags on each edit then remains, and goes with the work of e5.

### D17-3: the test of "no line read" cannot fail on a stamp

`write_lines_read` is raised only inside the `make` closure of the memo, so it counts misses,
the same thing that `made("write-rows")` counts. Mutation: `&editor.lines` added back to the key
of `write_shown`. `the_rows_of_write_mode_are_found_with_no_read_of_the_lines` still passes. The
doc comment of `write_lines_read` ("rows found in the cache of the view cost no work in the size
of the note") is therefore not checked, and D17-2 passes the test.

Suggested fix: measure the work of a hit in a way that sees a stamp of the lines. For example,
count the lines hashed by `memo::stamp` of a `Vec<String>` through a test counter, or compare
the time of a hit on a note of 1,000 lines with one of 100,000 lines. Then make the test fail
with the mutation above and with D17-2.

### D17-4: the rows of the block views do not include the head

`Document::kept()` is offered "for a view that reads them block by block". `BlockView::row` counts
from the first body row, while `Geometry::rows` and the drawn rows count from the top, after the
head rows. `Document` keeps `head` private and exposes its length only through
`geometry().head`, which builds the whole geometry. A view of e2 or e3 that takes blocks from
`kept()` either builds the geometry (the work that e1 removed) or draws its window shifted by the
head.

Suggested fix: add `Document::head_rows()` (or `head()`), and say in the doc of `kept()` that its
rows are body rows. Alternatively, give `Document` a `blocks_in` that takes screen rows and
subtracts the head.

### D17-5: the prefix sums are rebuilt from the start on each update

`self.offsets = Self::offsets_of(&out)` walks every block after each `update`. Today this is small
next to `Change::of` and the walk of `BlockStore` (a few microseconds for 4,300 blocks). Plan e5
removes the other passes in the size of the note per key, though, and this one would remain.

Suggested fix: keep the sums up to the first block that the walk changed, and recompute from there
(the tail after a `Stop::Same` only shifts by a constant). Or record this as a known residual in
e5.

## Fix review

Reviewed: b807acc5, the fix of D17-1 to D17-4. D17-5 is deferred to plan part e5. The review
used a new copy of the repository. It reran the probes of the first review, added probes for a
float closed and opened again and for a rename in write mode, and checked each fix with a
mutation against its new test.

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| D17-1 | b807acc5 | a critic with a new context that did not write the fix | accepted | The key of `write_shown` is (app identity, float number or pane, path, version, ...). `runtime::app_identity` is an `AtomicU64` in `src/runtime`. The core gets a plain `u64` through `init`, so the HANDLES rule of `tests/core_source.rs` holds, and that test passes. The compiler makes every caller of `init` pass the identity (`main.rs`, `Driver::new`, `new_tests`, `core_messages.rs`, `user_config.rs`). The identity is used only in two keys of the view cache (`write.rs:161`, `read.rs:30`). No state that a run or a test compares holds it, so two runs give the same model and the same screens. `Writer::open_float` counts the floats. `fit` and `draw` put the same float back with `set_float`, which keeps its number, as it should. `probe_two_apps_share_the_rows` now passes. A new probe passes: three floats opened, typed and closed in one app, each showing only its own text. Without the identity in the key, `two_apps_in_write_mode_draw_their_own_rows` fails. With the float keyed by its time again, `two_floats_opened_at_one_time_show_their_own_text` fails. One gap: the tags key in `note_head` also needs the identity, and no test fails when it is removed. The cause is that the texts of the two-app test have no tags. Adding a different tag to each text would cover it. |
| D17-2 | b807acc5 | same | accepted | In write mode the tags key on (app, path, version), so a hit reads no line. In release, 326 KB, no recap: a `write_plan` hit takes 2.8 to 3.1 µs (was 72 µs), a cursor-move key 36 to 39 µs (was 175 µs), and a draw 0.88 ms (was 1.31 ms). On 1.3 MB: a hit takes 3.0 µs, a move key 114 µs (was 716 µs), and a draw 0.93 ms (was 2.85 ms). Each edit still scans the tags of the whole text, as the finding expected, and a typed key still takes about 12 ms (e2, e5). A residual remains: a note with a recap stamps the whole saved text (`note-hash`, `read.rs:80`) on each `write_plan`. It is the same kind of cost, and the plan records it for e2 (55 µs a hit). The test of D17-3 does not see it, because its note has no recap. |
| D17-3 | b807acc5 | same | accepted | `write_mode_hashes_no_line_of_the_editor_on_a_hit_or_a_move` checks `bytes_hashed`, the bytes that every `stamp` reads. That count also sees a stamp of the lines made through plain `stamp`. Mutations: `&editor.lines` back in the key of `write_shown`, and `stamp(&editor.lines)` back as the tags key. Both fail the test. `lines_hashed` alone would miss the second. The test checks bytes only on the hit and on the moves in the line. It checks only `lines_hashed` on `Down` and `Up`. |
| D17-4 | b807acc5 | same | accepted | `Document::head_rows()` gives the head with no geometry, and the doc of `kept()` says that its rows are body rows. `the_head_rows_come_with_no_geometry` fails when `head_rows` returns 0, and it checks the document of an open too. |

D17-5 (deferred to e5): accepted as a skip. The pass over the blocks costs a few microseconds per
key on 4,300 blocks, against about 12 ms for the walk of `BlockStore` and the copy of the lines,
which e2 and e5 remove. It belongs with the incremental `Change` of e5. The plan should name it
there, so that e5 does not close with this pass left.

Regression checks, all without a failure:

- `probe_rename_in_write_mode`: in write mode, `AAAA` is typed, then `Moved` from A to B, then
  ` #two` is typed. Each draw shows the current text and the new tag. The path in the key only
  causes a miss, and the identity and version already name the text.
- `probe_float_reopen_and_rename`: three floats opened with `alt-n`, typed, and closed with `esc`.
  Each one shows its own text and none of the others, including the float whose path changes on
  its first save.
- `probe_two_apps_share_the_rows` (the probe of D17-1) passes.

## Checks run

On a clean copy of 507639db, with the probes added:

- `cargo clippy --all-targets -- -D warnings`: no warning.
- `cargo nextest run`: 1,733 tests run, 1,732 pass, 3 skipped. The one failure is the probe
  `probe_two_apps_share_the_rows` (D17-1). This includes `code_size`, `traceability`,
  `doc_limits` and `user_data_writes`.
- Sizes: `write.rs` 260 lines, `kept.rs` 245, `kept_view.rs` 74, `geometry.rs` 115,
  `memo.rs` 161, `text/editor/mod.rs` 209. The longest new or changed function is `write_shown`,
  with 27 lines. Tests live in `*_tests.rs` or in `tests/`, and each names its requirements.
- `probe_two_apps_share_the_rows` passes at c0b342d6 and fails at 507639db.
  `probe_two_floats_same_time` fails at 507639db.
- `probe_bench_write_key` in release at c0b342d6 and at 507639db, with notes of 32 KB, 326 KB and
  1.3 MB. The numbers are in D17-2. Each run was repeated, and the spread was below 0.5 ms for a
  key.
- Mutations: see "Probes that found no defect" and D17-3.

On a clean copy of b807acc5 (fix review), with the probes added:

- `cargo clippy --all-targets -- -D warnings`: no warning.
- `cargo nextest run`: 1,740 tests run, all pass, 3 skipped. This includes `core_source`,
  `code_size`, `traceability` and the four probes.
- Mutations, each against its new test: no identity in the key of `write_shown`, a float keyed
  by its time, `&editor.lines` in the key, `stamp(&editor.lines)` as the tags key, and
  `head_rows` returning 0. Each fails its test. Removing the identity from the tags key fails no
  test (see D17-1 above).
- `probe_bench_write_key` in release at 326 KB (two runs) and 1.3 MB. The numbers are in D17-2
  above.


D17-5 skipped to plan part e5, named there with the test gap of the tags key (accepted by the critic).
