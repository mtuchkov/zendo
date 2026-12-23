# Part 1 step 6: missing outside-in tests of the seven flows (survey of 99866ad5)

Harness: `tests/common/mod.rs` (`repo`, `config` with the mock agent, `app`, `app_with_keys`, `key`, `ctrl`, `typ`, `key_of`, `start_agent`, `ask_slow`/`ask_slow_in`, `until`/`until_mut` with `WITHIN` 30 s, `draw`, `drawn_rows`, `status_bar`, `shown`; `common::input`, `common::claude::mock_claude*`, `common::lsp`). Mock agent `src/bin/zendo-mock-agent/turn.rs`, `tasks.rs`: a prompt naming a note proposes an edit and writes it on allow; "slow" with `ZENDO_MOCK_SLOW_UNTIL`; "ask me"; "shell"; "background N"; scripted title, recap, review, metadata ("Write metadata…"), names; env `ZENDO_MOCK_RECORD_PROMPTS`, `_REPLY`, `_NO_FORK`, `_FAIL_FORK`, `_REFUSE_MODE`, `_NO_MODES`, `_LINE`.

Most agent→document tests today fake the edit (`fs::write` + `reload`) and never pass `events_said` → `AgentOut::Reload` → `files::reload`. Only `chat_flows.rs edit_is_applied_without_a_question` uses a real mock edit, and it checks the disk and the chat only.

Missing, highest risk first:
1. Seam 2: a real mock-agent edit of a document open in write mode with unsaved text — the editor merges, a save keeps both, undo asks (UNDO-12, UNDO-13, WRITE-12).
2. Seam 2: an agent delete or rename of an open document with unsaved text (plain, not after a failed write).
3. Seam 3: `work_meta` end to end (the mock answers "Write metadata…"), with the user back in write mode.
4. Seam 7: quit during a chat turn with unsaved text, a terminal and a background process together; an agent edit landing between the two quits.
5. Seam 5: an agent question ("ask me", or a slow turn in another session) while the user types in write mode or the float — keys stay put; esc cancels the question; with a conflict question or the help: stack order and closing (OVERLAY-1, OVERLAY-3).
6. Seam 2: two sessions (session 2's agent edits a file shown in session 0); a large file changed while open; a Reload arriving after a tab or session switch.
7. Seam 6: allow or deny of a fork's outside-worktree edit, with the parent's document open; a board-delivered turn that edits a document open with unsaved text.
8. Seam 3: a late review or recap after an edit or a switch; a review with unsaved text (saves first); a late title after the note was reopened.
9. Seam 4: a link or code-nav name resolved in a session's worktree checkout (`session_root`); a link followed from write mode with unsaved text.
10. Seam 1: say with a selection, say in a code file (NOTE-44), say while an earlier say's answer runs.
