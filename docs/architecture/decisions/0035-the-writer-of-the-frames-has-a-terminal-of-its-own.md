---
status: "draft"
date: "2026-12-08"
note: "Draft for the review of the user. It records how the code of c6ad4070 writes the frames and gives the terminal back after a panic (S81-1, S81-9, S81-15), and two defaults that the user has not decided. It changes no requirement text."
sources:
  - "../../zendo/internals/frame-and-budget.md (FRAME-1 to FRAME-4)"
  - "../../zendo/failures.md (FAIL-8)"
  - "ADR 0028 (a core that decides and a runtime that does)"
---

# 0035 The writer of the frames has a terminal of its own

## Context

FRAME-1 asks for a writer thread of its own that writes each frame, so that the UI loop does not
wait for the terminal. FAIL-8 asks that a panic gives the terminal back to the shell: the modes of
zendo go off, the alternate screen goes, and the failure shows on the screen of the shell.

The two meet when a terminal blocks: a slow SSH connection, a busy tmux, a relay that stops
reading. The writer then sits in a write of a frame. If the loop panics at that time, the way
back writes to the same terminal.

The first writer wrote to `std::io::Stdout`. A blocked write holds the lock of stdout, so the way
back waited for it with no limit. After the unblock, the rest of the frame and the sequences of
the way back went out in turns: modes stayed on, and cells of the frame landed on the shell below
the failure (S81-1). A flag that the writer checked once for each frame could not stop a frame
that was already in the write.

The decision needed: how the writer writes, so that nothing of a frame can come after the way
back, and what the way back does when the terminal never reads.

## Options

| Option | Benefit | Cost or constraint |
| ------ | ------- | ------------------ |
| Stdout, a lock for each frame (the first writer) | No second open file. | A blocked frame holds the way back; the rest of the frame can follow it (S81-1). |
| Stdout with `O_NONBLOCK` | Writes do not block. | The flag is on the open file that the shell shares: the shell gets a non-blocking stdin and stdout, also after the exit. |
| The terminal of stdout opened again by its name, with `O_NONBLOCK` | A new open file: the flag touches only the writer. Each write call is short, so a lock for each call keeps the way back waiting for microseconds. | A second open file of the same terminal; it needs the name of the terminal of stdout. |

## Decision

Proposal for the review of the user; not accepted yet.

The writer of the frames shall write through the terminal of stdout, opened again by its name
(`ttyname`) as a new open file with `O_NONBLOCK` and `O_NOCTTY`. Each write call shall take the
lock that the writer and the way back share, and shall write nothing once the terminal went back.
A write that the terminal does not take now shall wait outside the lock and try again.

The way back shall set the flag first, wait at most 500 ms for the same lock, and write its
sequences in one write to stdout: CAN, which drops a sequence that a cut frame left open, the
modes of zendo off, and the cursor shown. Then the alternate screen goes, and the failure prints.
With the terminal of its own, the writer holds the lock for one write call that does not block,
so the wait ends at once. When the lock does not come in 500 ms, the way back writes without it.

Where the terminal cannot be opened by its name, the writer shall write to stdout and hold the
lock for each frame, as the first writer did.

### Open questions for the user

1. **The fallback to stdout.** When stdout is not a terminal that zendo can open again (another
   user's terminal after `su`, a terminal with no name), the writer holds the lock for each frame.
   Then a panic while that terminal blocks waits 500 ms for the lock, writes the way back without
   it, and can still put a part of a frame after the way back. Default: keep the fallback; a
   zendo with no frames is worse than this rare case.
2. **A terminal that never reads.** The way back writes its sequences to stdout and waits until
   the terminal takes them. A terminal that never reads again keeps zendo from its end, as any
   program that writes to it. Default: accept; the sequences must reach the terminal for the
   shell to work, and a time limit would leave the modes on.

## Consequences

- `crates/zendo-platform/src/runtime/platform/event_loop/tty.rs` holds the shared terminal (`Shared`, `Given`), the open file of the
  writer (`Tty`), the output (`Out`) and the choice of the two holds (`Hold::EachWrite` for the
  terminal of its own, `Hold::EachFrame` for the fallback).
- The bytes of the loop between frames (the clipboard, the bell, the shape of the cursor) go
  through the same open file as the frames, so they keep their order with the frames.
- The start of zendo writes to stdout before the writer starts, and the normal way back comes after
  the writer ended or was refused, so the two open files do not reorder bytes.
- A frame can end in the middle of a sequence at a panic; CAN closes it. A terminal that shows a
  glyph for CAN shows it on the alternate screen, which the way back then leaves.
- zendo starts no program for this, and needs no utility: `ttyname` and `fcntl` come from
  `rustix`.

## Verification

- `runtime::platform::event_loop::tty::tests::a_terminal_that_does_not_read_does_not_hold_the_way_back`: on a
  pipe that nobody reads, the way back gets the lock at once, and no byte goes after it.
- `program_terminal::no_frame_comes_after_the_terminal_went_back`: a terminal that stops reading
  while the writer is in a frame, and a panic of the loop; after the leave of the alternate screen
  comes only the failure, and the way back has the modes off and the cursor shown.
- `program_terminal::the_writer_writes_through_a_terminal_of_its_own`: on a terminal, the writer
  holds the lock for each write, its output does not block, and stdout still blocks.
- `runtime::platform::event_loop::frames::tests::the_end_of_a_writer_whose_terminal_went_back_writes_nothing`.
