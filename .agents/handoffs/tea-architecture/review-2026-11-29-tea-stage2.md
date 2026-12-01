---
status: "draft"
date: "2026-11-29"
scope: "branch tea-architecture, stage 2 (commands, IO out of the core): 38f9855; re-checks at 6282473 and c091335"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: stage 2 of the move to the core and the runtime

The review covers the move of all IO out of the core into commands and services. The critic
rejected the stage with four defects that failing experiments prove, three of them regressions;
the fixes passed two re-checks.

## Scope

Reviewed: `files*`, `new.rs`, `background.rs`, `link.rs`, `terms.rs`, the quit path of `cli.rs`,
`board.rs`, `recap.rs`, `title.rs`, the runtime, and the diffs of `tests/`.

Not reviewed: `find.rs`, `find_list.rs`, `board_deliver.rs`, `agent/work/{meta,review,names}.rs`
and `session/mod.rs` branch by branch; music, syncer, fonts, telemetry; Linux.

## Findings

| ID  | Severity | Location | Finding | Requirement | Outcome |
| --- | -------- | -------- | ------- | ----------- | ------- |
| R-1 | high | `src/app/files_ops.rs:131`, `src/runtime/perform.rs:165` | A new note was merged into a file that had its name and that the model did not list. | NOTE-7 | fixed |
| R-2 | medium | `src/runtime/executor.rs:55` | The process did not end while a command outside the ordered lane ran. | ASYNC-3 | fixed |
| R-3 | medium | `src/app/new.rs:61`, `src/app/version.rs:105` | At the start, a last document that is gone opened. | FILES-51 | fixed |
| R-4 | medium | `src/app/cmd.rs:223`, `src/app/field_keys.rs:69` | The keys after the paste key acted before the pasted text, and a paste after `esc` was lost. | TEXT-2 | fixed |
| R-5 | low | `src/docs/tree/sections.rs:22`, `src/text/clipboard.rs:76`, `src/ui/overlays.rs:92`, `src/text/editor/date.rs:24` | The core read the disk and the environment in four places. | CORE-1 | fixed |
| R-6 | medium | `src/app/files.rs:206` | R-3 was still open for a session with a worktree. | FILES-51 | fixed |
| R-7 | medium | `src/app/files.rs:92`, `src/app/files_apply.rs:86` | The fix of R-1 moved the undo history and the recent place of the other note to the new note. | NOTE-35 | fixed |
| R-8 | low | `src/app/version.rs` | The fix of R-7 held a name that has history and no file. | NOTE-35 | fixed |
| R-9 | low | `src/app/cli.rs:199` | A second quit with background processes and a terminal sent the stop signal two times. | - | fixed |
| R-10 | low | `src/main.rs` | `keys.legacy` was read before the terminal told its keyboard protocol. | - | fixed |
| R-11 | low | `src/app/files_apply.rs` | A load of the notes in flight brought the old name of a moved file back. | TICKET-1 | fixed |
| R-12 | low | `src/agent/work/title.rs:227` | A title rename onto a file that the model does not list is refused. | - | no change needed |
| R-13 | low | `src/ui/read.rs` | The first frame says "No notes yet" before the notes come. | - | |
| R-14 | low | `src/app/board.rs` | A late `Beat` can follow `Unbeat` at the exit. | - | skipped |
| R-15 | low | `src/agent/work/mod.rs:74` | The fix of R-8 lost the visit of a document that is renamed while it is open. | FILES-7 | fixed |
| R-16 | medium | `src/app/files_apply.rs` | A rename while the editor holds the document left the editor on the old path: the next save made a second file (the same before stage 2). | FILES-13 | fixed |

## Fixes

- R-1 to R-5, R-10, R-11: commit 6282473 (NOTE-35, TEXT-18, numbered looks, `Held`, plain
  threads, `Machine`, `Scan.named`). Critic re-check of 6282473: closed, with experiments.
- R-6, R-7, R-9: commit c091335. Critic re-check of c091335: closed, with experiments.
- R-8: commit 0fb9684 (a delete drops the history, a move takes it along, a document that is
  gone keeps no visit). Critic check of 0fb9684: closed, with experiments.
- R-15, R-16: commit cc38b27 (`Work::visit_moved`, `writer.moved` in `file_moved`; tests in
  `tests/rename.rs`). The critic of stage 4 accepted both; the race that R-16 left is B-1 of the
  stage 4 report.
- R-12: the note keeps its name and the status bar says why; no data is lost.
- R-13: the commit "say that zendo reads the notes before they come": the read pane and the
  notes view of the tree say "Reading the notes…" until the first documents come (test
  `the_first_frame_does_not_wait`). No critic review yet: the outcome stays empty until a critic
  checks the commit.
- R-14: left for the board work; no data is lost.
