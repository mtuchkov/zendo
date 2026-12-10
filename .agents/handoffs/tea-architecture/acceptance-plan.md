---
status: "draft"
date: "2026-12-09"
branch: "tea-architecture"
level: "the manual acceptance test of the branch, step by step, for the user and the agent that guides the user"
---

# Acceptance test of the branch `tea-architecture`

The user tests the branch by hand before the merge into `main`. An agent guides the user: one step
at a time, it says what to do and what the user should see, waits for the answer, and records each
difference in [acceptance-findings.md](acceptance-findings.md) (AT-2, AT-3, ...). It fixes nothing
until the user says so. The milestone ([tea-architecture.md](../../../docs/milestones/tea-architecture.md),
"Acceptance") asks for terminal checks at 80 × 24 and 200 × 60 and an acceptance with real Claude;
this plan covers them and the work of the last days.

How the agent guides:

- Give one step: the action, the expected result, and the requirement in brackets.
- Ask "ok, or what did you see?". On a difference, write a finding with the words of the user,
  the step, the requirement, and "open", then go on unless the user stops.
- Look up keys in `docs/zendo/panes/` and the keymap (`resources/keymap*.toml`) when the user asks;
  do not guess a key.
- After each part, say how many steps passed and which findings are new.

## 0. Setup

1. Build: `cd /data0/src/zendo && ./install-dev.sh`. Expected: it ends with
   `installed ~/.local/bin/zendo-dev`; `~/.cargo/bin/zendo` is not touched.
2. A test repository, so that the installed `zendo` and `zendo-dev` never write the same files:
   `git clone /data0/src/zendo /tmp/at-repo && cd /tmp/at-repo`.
3. Test files in it:
   - `python3 -I -c "import sys; [print(f'line {i} ' + 'word ' * (i % 40)) for i in range(1, 1_400_001)]" > big50.md`
     (about 50 MB), and the same with `4_800_001` for about 200 MB (`big200.md`);
   - `cp docs/zendo/zendo.md small.md`.
4. Start: `/data0/src/zendo/run-dev.sh` in `/tmp/at-repo`, in a terminal of 200 × 60.

## 1. Start, sizes and exit (milestone)

1. The first screen comes at once; the top bar, the file tree and the note pane show. (CORE, FRAME)
2. Resize to 80 × 24 and back to 200 × 60: no broken rows, nothing left of the old frame. (LAYOUT)
3. Quit (`ctrl-q` or the quit of the keymap): zendo ends at once, the terminal is clean. (FAIL-8)
4. Start again.

## 2. Notes: edit, save, undo

1. Open `small.md`, enter write mode, type a line, wait: it is saved (autosave). (WRITE-1)
2. `Esc` saves and leaves write mode; undo and redo work across the save. (DOC)
3. Read mode: ctrl-click on a link in the note opens it in a tab. (LINK-1, LINK-2)

## 3. A write conflict

1. In write mode type a word in `small.md`; do not save. In another shell:
   `echo outside >> /tmp/at-repo/small.md`.
2. Expected: zendo shows the change from outside and asks which version to keep; your word is not
   lost; a backup `small.md~~` exists while the choice waits. (WRITE-10, WRITE-18)
3. While the question waits, quit once: zendo stays and names the file and the question; quit
   again: it ends. (WRITE-34)
4. Start again; the question comes back, choose, check the file.

## 4. Large documents (A6b)

1. Open `big50.md`: the first rows show in well under a second; no line numbers. (DOC-27, DOC-34)
2. Hold PgDn for 2 s, then End, then Home: each is instant; rows that are still read show as
   "loading" for a moment only. (DOC-28, BUDGET-1)
3. `i` (write mode): type on a line; save. Check with `grep -n` in a shell that only that line
   changed and the file is otherwise the same (`wc -c`). (DOC-31, DOC-32)
4. Undo the edit and save again: the file is as at the start.
5. Type, and while the save runs type more, then leave the document (open `small.md`): both edits
   are in the file. (A6W-130, A6W-131)
6. Type a word without saving; in a shell append a line to `big50.md`; save in zendo: a conflict,
   the outside line is kept, your word is not lost. (WRITE-10)
7. Repeat 1 to 3 with `big200.md`.
8. Type in `big50.md` and quit at once: the edit is saved, or the first quit names the file and
   stays. (WRITE-34)

## 5. A note that grows (DOC-35)

1. Open `small.md` in read mode. In a shell append about 11 MB:
   `python3 -I -c "print('x ' * 5_500_000)" >> /tmp/at-repo/small.md`.
2. Expected: within a second the note shows as plain rows (no markdown), at the same place; write
   mode and an unsaved edit still work. (DOC-35)

## 6. Chat with real Claude

1. Ask a question in the chat; the answer streams; the screen stays responsive. (stages 2, 3)
2. Scroll the transcript with the wheel: it moves at the speed of the wheel. (PANES-59)
3. Links in the transcript: ctrl-click a path of the repository, a path with a line
   (`docs/zendo/cli/upgrade.md:38`), a web address, and a path outside the repository
   (`/etc/hosts`). Expected: each opens; the last is the known AT-1. (LINK-1 to LINK-6)
4. A long CJK line in an answer wraps with no broken characters. (A7)
5. Side chat: `/side what does this repository do?`: a side tab opens and answers; the main thread
   is not changed. (ASIDE)
6. Fork: `/fork`: a child session opens with the history of the parent. (FORK-1)

## 7. Terminal and find (milestone)

1. Open a terminal session, run `ls`, `seq 1 100000`: output streams, keys stay instant.
2. Find a word in the repository: results come, Enter opens one.

## 8. The development build

1. `/data0/src/zendo/run-dev.sh upgrade`: it refuses and says to run `install-dev.sh`;
   `~/.cargo/bin/zendo --version` is unchanged. (CMD-29)
2. Start `zendo-dev` directly (`~/.local/bin/zendo-dev`): the upgrade button, if shown, only says
   to run `install-dev.sh`. (CMD-29)

## 9. End

The agent lists the findings, their state, and asks the user which to fix before the merge.
