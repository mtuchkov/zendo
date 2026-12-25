# Traces of the seven seams

Working notes of steps S1 and S2 of the plan of real boundaries (#177), traced from the code of
`boundaries/base` on 2026-12-23. Not authoritative: the owners, the proposed requirements and the
open points are in `docs/zendo/internals/seams.md`.

**The rule after the pilot (S4, 2026-12-24, option 1), as S5 round 2 states it.** The owner of the
data decides; the root only passes messages on. The core has no module of `seams/`: where one
decision needs the data of two pillars, the nearest common parent, the root, decides (COMP-3), as
the prompt of a question of seam 1 (`app/chat_prompt.rs::prompt_text`). Auto-approved for the
final review of the user (2026-12-24). In the step tables, "Owner" names the pillar that decides
after the moves, or "root" for a decision of two pillars.

Paths are under `src/core/`; `rt/` is `src/runtime/`. "Root" is `app/`. "Decides today" names the
folder whose code makes the choice now; "Owner" is the owner after the rule of S4 above. The flow tests of part 1,
step 6, `Out::MovedOutside` and `app/files_moves.rs::moved_outside` (the change of the flows) are on
the base.

## Seam 1: the user asks the agent about the text in front of them



**Trigger.** The action `say` of the keymap (say it here). `app/read.rs::read_action` (`ReadAct::Say`)
and the `WriteAct::Say` arm of `app/write.rs` call `app/say.rs::start_say`.

### Steps

| # | Step | Code | Decides today | Owner | Requirements |
| - | ---- | ---- | ------------- | ----- | ------------ |
| 1 | Take the mark, the selection and the lines, in read or write mode | `app/say.rs::start_say` gives the facts of the screen; `docs::Msg::Say`, `docs/say.rs` (S5) | docs | docs | NOTE-25, NOTE-26 |
| 2 | Build the context: the text around the mark; the words of code or of a document | `docs/say_text.rs::say_context`, `cursor_place`, `default_question` (S5); `docs::Out::Say` | docs | docs | NOTE-25, NOTE-26, NOTE-33, NOTE-44 |
| 3 | Open the chat and start the agent; read mode stays, and the float keeps the keys | `app/chat.rs::open_panel`, `editor::Msg::Behind` (`Out::KeepsKeys`) | agent; docs (S5) | agent; docs | CLAUDE-26, FLOAT-3, FLOAT-10 |
| 4 | Set the mark of say it here with the key of the thread | `docs::Msg::Editor(StartSay)`, `docs/editor/writer.rs::start_say` | root picks the key | docs, with the key of the agent in the message | NOTE-25 |
| 5 | Put the context as a chip into the input | `ComposerMsg::AddChip` | root passes | agent | NOTE-25, NOTE-26, CLAUDE-59 |
| 6 | Save a note with unsaved text, then build the prompt: rules, `Note file:`, the context | `app/chat.rs::send_input`, `app/chat_asks.rs::ask_question`, `app/chat.rs::saved_for_question`, `app/chat_prompt.rs::prompt_text` | root | docs saves; root builds the prompt (two pillars) | COMMAND-7, TOOLS-3, TOOLS-16, HISTORY-10 |
| 7 | Queue the question while the thread is busy, else send it | `agent/transcript.rs` (`Msg::Ask`, `Out::Dispatch`) | agent | agent | CLAUDE-66 |
| 8 | Send in the thread or in a fork | `app/events_said.rs::threads_said`, `app/chat_asks.rs::dispatch`, `send_now`, `agent/lift.rs` (`Cmd::Prompt`) | root | agent | none |
| 9 | Hold the prompt until the write of the note ends; send it over ACP | `rt/platform/executor.rs`, `rt/agent/agent_gate.rs`, `src/agent/mod.rs::apply` | runtime | runtime | COMMAND-7, WRITE-11 |
| 10 | The agent writes the file itself; the end of the tool call reloads the documents | seam 2, steps 1 to 8 | see seam 2 | see seam 2 | UNDO-13 |
| 11 | End the mark at the end of the turn of its own question, on esc, or when the agent exits | `app/chat_asks.rs::ask_checked` (`SaySent`), `agent/transcript.rs` (`Out::Numbered`, `Out::Answered`, `Out::Withdrawn`), `docs/editor/writer_say.rs`; `app/chat_keys.rs::back`, `app/events.rs::on_exited` | docs | docs, at the end of the turn that the agent tells | NOTE-27 |

### Failures and late answers

- **A say while an earlier answer runs.** The mark takes the first question that the user sends
  in its thread, and only the end of the turn of that question ends it (step 11); a question that
  goes back into the input from the queue is taken again when the user sends it.
  `say_keeps_the_mark_while_an_earlier_turn_ends`.
- **The agent fails or exits.** A failed turn ends the mark: `src/agent/conn.rs::end_turn` sends
  `Error` and then `TurnEnd { stop: "error" }`. When the agent exits, `app/events.rs::on_exited`
  ends the mark (`say_ends_the_mark_when_the_agent_exits`). No requirement.
- **The save fails.** `app/events.rs::question_not_sent` puts the question back into the input.
- **The file changes after the send.** The prompt holds the text of the send; a question in the
  queue carries old lines. No requirement.
- **The float.** The context names the note of the float, but `Note file:` names the document behind
  it (TOOLS-16). See the open points of `seams.md`.
- **Stop.** `app/chat_keys.rs::stop_answer`; a late event of a dropped thread gives `Out::Late`.

### Tests

- Unit: `app/say_tests.rs` (7 tests, NOTE-44 in `in_code_the_context_asks_for_code`);
  `docs/editor` tests of the mark (`the_mark_stays_until_its_end`,
  `the_mark_of_say_it_here_is_of_its_file`, `the_editor_draws_the_arrow_of_say_it_here`).
- Integration: `tests/ui_panes/ui_flows.rs` (`say_marks_the_place_until_the_answer_ends`,
  `say_and_add_to_chat_work_in_write_mode`); `tests/editor/write_keys.rs`
  (`alt_a_s_b_work_in_read_and_write_mode`).
- Flow test with the mock agent (part 1, step 6): `tests/chat/say_flow.rs`
  `say_with_a_selection_sends_the_text_around_and_takes_the_edit`, steps 1 to 11.
- No test: say in a code file from end to end, a say while the thread is busy, an exit of the agent, say from the float.

### Owners

- **docs**: the place, the selection and the context text (steps 1, 2), with the lines and the key
  of the rows that the screen shows as facts (S5: `docs::Msg::Say`, `Out::Say`); the save before
  the question.
- **agent**: the chat, the queue, fresh thread or fork (steps 3, 5, 7, 8).
- **root** (one text from the data of two pillars, COMP-3): the prompt from the note in front and
  its context (docs) and the input, the rules and the thread of the agent (step 6).
- **docs** also: the start and the end of the mark (steps 4, 11); the agent tells the key and the
  end of the turn as messages. The end shall follow the turn of the question, not the thread: the
  proposed revision of NOTE-27 in `seams.md`.

## Seam 2: the agent changes a file that is open



The agent writes the file itself; zendo writes nothing for it. zendo learns of the change in four
ways (the triggers):

- **T1, a tool call ends.** `src/agent/tool_events.rs` gives `Event::Tool`;
  `agent/transcript/tools.rs::tool_call` returns `Out::Reload` when the call is done.
- **T2, the turn ends.** `app/events_said.rs::turn_ended` reloads each time.
- **T3, the watch of the disk.** `rt/platform/sources.rs::watch_disk` and `rt/platform/disk_look.rs::look`
  give `library::News::Seen`.
- **T4, the terminal gets the focus back.** `app/attention.rs::on_focus` passes
  `docs::Msg::Focused` on; `docs/mod.rs::focused` reloads in write mode.

### Steps

| # | Step | Code | Decides today | Owner | Requirements |
| - | ---- | ---- | ------------- | ----- | ------------ |
| 1 | `AgentOut::Reload` becomes a reload of the documents | `app/events_said.rs::agent_said`, `app/files.rs::reload` | agent tells; root passes | agent | WORK-7, WRITE-11; none for "before the turn ends" |
| 2 | Start a load with a new ticket; cancel the load that it replaces | `docs/library.rs::reload`, `docs/loads.rs::said` | docs | docs | TICKET-1, TICKET-6 |
| 3 | Load the notes and the open file | `docs::Cmd::Library(LoadNotes)`, `rt/docs/perform_files.rs::load_notes`, back `News::Loaded` | runtime | runtime | WRITE-13, WRITE-31 |
| 4 | Tell the library the session of the look | `app/files_news.rs::library_news`, `app/files.rs::before_look` | root | docs, with the session of the screen as a fact | FILES-38, FILES-42 |
| 5 | Take the load: keep the text of a write that waits; choose `current` | `docs/library_feed.rs::library_news`, `docs/library.rs::loaded` | docs | docs | TICKET-1 |
| 6 | Each editor: a clash keeps both; else an outside change | `docs/backups.rs::loaded_into_editors` (`merge3::meet`, `keep_both`) | docs | docs | WRITE-12, WRITE-18 |
| 7 | Merge the change with the unsaved text | `docs/editor/writer_active.rs::external`, `src/text/editor/history.rs::external` | docs | docs | UNDO-6, UNDO-13 |
| 8 | A save meets a change on the disk: merge, or keep both | `app/files.rs::write_note`, `rt/docs/perform_files.rs::write_note`, `docs/writes/outside.rs::outside` | docs | docs | WRITE-10, WRITE-12 |
| 9 | The undo of an outside change asks first | `app/undo.rs::after_write` passes `editor::Msg::AfterWrite`; `docs/editor/step.rs` (`writer.undoes_external()`) | docs | docs | UNDO-12 |
| 10 | The conflict question | `docs::Cmd::Conflicts(Keep)`, `rt/docs/perform_backup.rs::reconcile`, `app/conflict.rs::key_conflict` | docs | docs | WRITE-19, WRITE-26, WRITE-29 |
| 11 | T3: a change of the notes reloads; a large document that shows scans again | `docs/library/disk.rs::seen`, `docs/library_feed.rs::seen` (`ReloadSoon`, `large::Msg::Touched`), `docs/mod.rs::large_msg`; `app/files_news.rs::seen_changed` takes the rest of the look | docs | docs | SUB-3, FILES-40, FILES-44, A6W-31 |
| 12 | A delete or a rename of the document of write mode | `docs/library.rs` (`Out::MovedOutside`), `app/files_moves.rs::moved_outside`: the tool `open document` and the undo log follow | docs tells; root passes | docs | TOOLS-5; none for write mode |

### Failures and late answers

- **The load fails.** `docs/library.rs::load_failed` keeps the notes and shows one flash (FAIL-1,
  FAIL-4); one unreadable file gives `Out::Unreadable`.
- **A late load.** `src/core/shared/latest.rs::resolve` drops an old load; `docs/library/disk.rs`
  drops an older look by its number. No ticket holds a tab or a session.
- **A switch of the session.** `app/chat.rs::switch_session` saves and leaves write mode
  (`app/files.rs::open_file`); a late load then changes only the read view.
- **Two sessions.** A reload is global: the edit of any session reloads all open documents.
- **A large file.** Only T3 reaches it; `Out::Reload` never touches a large document.
- **The file is gone or renamed.** Before the fix, `current` jumps to the newest other note and a
  save writes the old path again, so a rename leaves two files. The fix keeps the held document
  and follows a rename (proposed requirements 1 and 2 of `seams.md`). The fix cites TOOLS-16, which is about the
  float.
- **A dropped thread.** `Msg::Tool` has no check for a dropped thread; `Msg::News` has one.

### Tests

- Unit: `docs/library_tests.rs` (`a_late_answer_of_an_old_request_does_not_show`,
  `a_load_keeps_the_text_of_a_write_that_waits`, `a_look_counts_for_the_session_that_the_root_told`);
  `docs/mod_tests.rs` (`a_change_outside_reaches_the_editor`, `a_new_load_cancels_the_load_that_waits`);
  `docs/writes_tests.rs` (`a_change_from_outside_is_merged_and_not_written_over`);
  `docs/conflicts_tests.rs` (`a_conflict_keeps_the_text_of_zendo_and_asks`); `docs/large_tests.rs`
  (`a_changed_file_is_scanned_again`); `agent/transcript_tests.rs`
  (`the_answer_and_the_tool_calls_go_into_the_thread`).
- Integration, with a reload by the test, not by the agent: `tests/editor/undo.rs`
  (`an_external_change_merges_with_unsaved_text`, `the_undo_of_an_external_change_asks_first`,
  `the_focus_brings_the_external_change`); `tests/editor/write_conflicts.rs`.
- Flow tests with the mock agent (part 1, step 6), `tests/editor/agent_edits.rs`:
  `an_agent_edit_merges_with_unsaved_text_and_its_undo_asks` (1 to 9),
  `an_edit_of_another_session_merges_with_unsaved_text` (1 to 7),
  `the_edit_reaches_write_mode_before_the_turn_ends` (T1 alone),
  `an_agent_delete_keeps_the_unsaved_text` and `an_agent_rename_keeps_one_document` (5, 12).
- Pilot tests of S3, same file: `the_watch_brings_a_change_from_outside_into_unsaved_text` (T3, 11),
  `the_focus_brings_an_agent_rename_before_its_tool_call` (T4),
  `an_agent_edit_that_meets_unsaved_text_keeps_both_and_asks` (6, 10),
  `a_late_tool_call_after_a_switch_of_the_session_loses_no_text` (5, 8),
  `a_large_document_scans_again_when_the_watch_sees_a_change` (11),
  `a_held_load_that_answers_after_the_load_of_the_agent_changes_nothing` (2),
  `the_end_of_the_turn_brings_a_change_that_no_tool_call_reported` (T2); unit:
  `docs/mod_tests.rs::a_change_on_the_disk_scans_no_large_document_that_the_note_pane_left` (11).

### Owners

No seam module (S4): no decision of the flow needs the data of two pillars.

- **agent**: a done tool call or an ended turn tells a reload (T1, T2, step 1); the root passes
  `library::Msg::Reload` on.
- **docs**: all else, also the session of a look (step 4), with the session of the screen as a
  fact; a move from outside (step 12): docs tells `Out::MovedOutside`, and the root passes it to
  the tool `open document` and the undo log. Step S3 moved the checks of the root that read only
  the data of documents into docs (ADR 0048): the focus (`docs::Msg::Focused`), the look
  (`library_feed.rs::seen`), the scan of a large document (`large_msg`), the undo after a save
  (`editor::Msg::AfterWrite`), and the end of write mode at an open (`editor::Msg::Leave`, which
  tells `Out::Leave`; the root saves).

## Seam 3: the agent works on a note



**Triggers.** Review: the action `review` (twice), `app/work_review.rs::review_key`. Recap: the action
`recap`, `app/work_recap.rs::recap_now`, or the settle. Title and front matter: the end of write
mode, `app/files.rs::finish_write` calls `app/work_meta.rs::ask_for_meta`. Title of the float:
`app/float.rs::close_float` calls `app/work_title.rs::title_on_close`. Names of sessions: the settle.

### The common path

| # | Step | Code | Decides today | Owner | Requirements |
| - | ---- | ---- | ------------- | ----- | ------------ |
| 1 | The settle gives the facts: float, unnamed, offline | `app/files_news.rs::settle`, `app/work_recap.rs::agent_settle` | root | agent, with the facts of docs in the message | none |
| 2 | Choose the next job: review, meta, title, name, recap | `agent/settle.rs::job_tick` | agent | agent | none for the order |
| 3 | Pass the job out on | `app/events_said.rs::jobs_said`, `answers_said` | root passes | root | COMP-3 |
| 4 | Build the prompt from the text, start the job | `app/work_review.rs::start_review`, `app/work_recap.rs::start_recap`, `app/work_meta.rs::ask_meta`, `app/work_title.rs::send_title`, `app/work_names.rs::ask_name`; then `jobs::Msg::Start` and `Cmd::Prompt`, which `app/events.rs::to_agent` only wraps | root | agent, with the text that docs tells | see the jobs |
| 5 | Take the answer | `agent/event.rs::job_event`, `agent/jobs.rs::ended`, `answered_here` | agent | agent | WORK-2 |

### The jobs

| Job | Steps (code) | Decisions in the root today | Owner | Requirements |
| --- | ------------ | --------------------------- | ----- | ------------ |
| Review | `agent/reviews.rs::update` → `app/work_review.rs::review_now` (offline; `editor::Msg::SaveDirty`) → `start_review` (`docs::Msg::Review`: docs starts it only with a text, `Out::Review`; then `jobs::Msg::Review`: the job and the numbered prompt) → `reviews::Done`; `app/fit.rs::fit_screen` drops an old review | offline (S5 moved the save to the editor, the start with the text to docs, the job and the prompt to the jobs) | agent: chord, queue, start, prompt; docs: save, body | WORK-4, WORK-10 |
| Recap | `agent/recaps.rs::update` → `app/work.rs::ask_counted_visit` → `docs/work.rs` → `app/work_recap.rs::recap_auto_of`; `Cmd::Jobs(Recaps)` in `rt/docs/perform_docs.rs::jobs` → `app/work_recap.rs::start_recap`, `keep_recap` | the candidates, keep | docs: candidates, keep; agent: start | WORK-13, WORK-18, WORK-20 |
| Meta | `app/work_meta.rs::ask_for_meta`, `meta_needs` → `agent/meta.rs` queue → `ask_meta` → `meta_done` → `meta_write` → `app/files.rs::change_doc` | needs, the text of now | docs: needs, `with_meta`, write; agent: start | NOTE-22, NOTE-23, WRITE-3 |
| Float title | `agent/titles.rs` → `app/work_title.rs::send_title` (light model `link::Cmd::AskApi`, or a throwaway session `agent/asks.rs`) → `titled` (matches the float by `opened`) → `title_into_float`, `title_into_file`, `name_by_title` | quiet, the float, the rename | docs: `opened`, the rename; agent: start | FLOAT-18 to FLOAT-23, SPEC-7, NOTE-7 |
| Names | `app/work_names.rs::unnamed` → `agent/names.rs` → `ask_name` → `named` → `names_said`; `claude_session_started` keeps or drops on resume or clear | open, keep | agent | NAMES-1 to NAMES-3, NAMES-10, NAMES-15 to NAMES-17 |

### Failures and late answers

- **A failed turn** ends in a flash: `agent/reviews.rs::update`, `agent/recaps.rs::done`,
  `agent/meta.rs::done`, `agent/titles.rs::answer`.
- **A review of a changed file.** `agent/jobs.rs::answered_here` drops the hash of the job, so the
  marks of lines can be wrong. No requirement, no test (proposed requirement 3).
- **A review after the user moved on.** It lands; the next fit drops it; the flash "review ready"
  still shows.
- **Meta.** `agent/meta.rs::with_meta` adds only what is missing; `app/files.rs::change_doc` merges
  it with the typing. When the document is not loaded, `meta_done` returns and the answer is lost.
- **Late answers.** No TICKET-1 ticket. The checks are the throwaway key (`agent/jobs.rs::ended`),
  `opened` (`app/work_title.rs::titled`, `agent/titles.rs::closed_note`) and `open`
  (`app/work_names.rs::named`).
- **The agent exits.** `app/events.rs::on_exited` drops the jobs; a review or meta that left the
  queue is not asked again (proposed requirement 4).

### Tests

- Unit: `agent/reviews_tests.rs`, `recaps_tests.rs`, `meta_tests.rs`
  (`title_and_front_matter_go_in_only_when_missing`), `titles_tests.rs`, `names_tests.rs`,
  `jobs_tests.rs`, `settle_tests.rs`; `app/work_said_tests.rs`.
- Integration: `tests/tree_worktrees/work.rs` (`recaps_on_request_and_when_idle`,
  `ctrl_r_twice_marks_the_confusing_lines`); `tests/editor/float.rs`
  (`closing_the_float_titles_or_updates_the_note`, `the_api_titles_the_note_after_three_lines`);
  `tests/editor/note_to_spec.rs` (`a_late_title_goes_into_the_open_editor`,
  `a_late_title_changes_only_the_note`); `tests/sessions_term/session_names.rs`.
- Flow test with the mock agent (part 1, step 6): `tests/editor/agent_work.rs`
  `the_title_of_the_agent_comes_while_the_user_writes_again` (meta, from end to end).
- No test: a review of a changed file, a late review, a job lost at the exit, meta of a document
  that is not loaded.

### Owners

- **agent**: the order of the jobs, the queues, the chord, the names of sessions.
- **docs**: what a document needs (`meta_needs`, `with_meta`, `with_title`, `name_by_title`), the
  candidates of a recap and its keep; the check of `opened` for a late title.
- No seam module (S4): docs tells what a document needs, with its text; the agent builds the
  prompt of the job (steps 1, 4); the answer goes to docs as a message, and docs makes the change.

## Seam 4: the user follows a link or a name



**Trigger.** `enter` or a ctrl-click in the transcript or in read mode, `ctrl-enter` in write mode, a
ctrl-click on a name in code. A link names a URL, a note, a path or a heading
(`src/text/link_ref.rs::Target`). There is no link to a session: the session takes part only in the
place (`Here`) of an answer.

### Steps

| # | Step | Code | Decides today | Owner | Requirements |
| - | ---- | ---- | ------------- | ----- | ------------ |
| 1 | Take the texts around the link from the rows of the agent | `app/link_open.rs::open_link_at_transcript` | root | agent gives the texts; docs searches | LINK-1, LINK-8 |
| 2 | From write mode: no link in the float; save first | `app/link_open.rs::open_link_at_editor`, `app/files.rs::save` | root | docs | LINK-8, LINK-13, JUMP-3 |
| 3 | A link or a definition at the pointer | `app/link_open.rs::open_link_at_reader`, `app/code_nav.rs::click_read`, `click_write` | root | docs | LINK-1, NAV-1, NAV-5, FILES-122 |
| 4 | The root of the session and the place of the answer | `app/link_open.rs::session_root` (`docs.worktree_of(state.session)`), `here` | root | docs, with the session of the screen as a fact | LINK-7, TICKET-1 |
| 5 | Find the candidates; a ticket; `LinkOpen(Find)` | `app/link_open.rs::ask_link`, `docs/link_open.rs::update` | docs | docs | LINK-5, LINK-7 |
| 6 | Resolve on the disk | `rt/docs/perform_link.rs::link_open`, `rt/docs/link_resolve.rs::resolve`, back `News::Found` | runtime | runtime | LINK-3, COMP-6 |
| 7 | A found link ends the step of the agent that the reader shows | `app/link_open.rs::link_open_msg` (`steps::drop_step_read`) | root | agent, at the message of docs | A5R-11, in no table |
| 8 | Open: a jump in the tab or a new tab | `app/link_open.rs::open_file`, `app/jumps.rs::shows`, `open_link` | root | docs | LINK-2, JUMP-1 |
| 9 | Leave write mode and keep the unsaved text | `app/note_tabs.rs::leave_and_change`, `editor::Msg::Finish` (`Out::Finish`), `app/files.rs::finish_write` | docs (S5) | docs | TABS-1, TABS-11, TABS-16 |
| 10 | No link: ask the language server | `app/link_open.rs::no_link` (`NoLink::Code`), `app/code_nav.rs::ask` | root | docs tells; codenav asks | NAV-1, LINK-8 |
| 11 | Send the request; the answer comes back | `codenav/nav.rs::update`, `Cmd::Code(Lsp)`, `rt/platform/services.rs` | codenav | codenav | NAV-2, NAV-7, LSP-17 |
| 12 | One place, many places, or none; drop it while Find is open | `app/code_places.rs::places` | root | codenav | NAV-6, NAV-8, NAV-29 |
| 13 | Open the place | `app/code_nav.rs::open` (write mode ends by `editor::Msg::Finish`, S5), `app/jumps.rs::jump_to`, `app/files_open.rs::to_line`, `to_name` | root; docs ends write mode | docs | NAV-2, NAV-3, LINK-10 |
| 14 | Keep the jump in the history; back | `app/jumps.rs::moved`, `go`, `click_back` | root | docs | HIST-2, HIST-3, JUMP-2, NAV-36 |

### Failures and late answers

- **A missing target.** `Opening::Missing` gives a flash in `docs/link_open.rs::opened` (LINK-11). A
  tab of a gone file says "is not here" (`app/note_tabs.rs::tab_read`, TABS-4). A line past the end
  opens at the last line (LINK-10). A gone place in the history is skipped (`app/jumps.rs::go`,
  HIST-7).
- **A late link answer.** `docs/link_open.rs::update` checks the ticket and `Here`; a new search
  cancels the old one (`SafeCmd::Cancel(Task::Link)`, TICKET-6). An answer in another session opens
  nothing.
- **A late or silent server.** `codenav/nav.rs::update` takes an answer only at its place; a new
  step cancels the last one (NAV-7); during the first index a flash (NAV-24); a silent server
  times out (`codenav/lsp/life.rs::time_out`, LSP-16). esc cancels (`app/code_nav.rs::cancel`).

### Tests

- Unit: `docs/link_open_tests.rs` (`an_answer_after_the_user_went_elsewhere_opens_nothing`,
  `a_new_search_of_a_link_cancels_the_one_that_waits`); `rt/docs/link_resolve_tests.rs`;
  `codenav/nav_tests.rs` (`an_answer_counts_only_where_the_request_was_asked`);
  `app/code_nav_tests.rs`.
- Integration: `tests/ui_panes/links.rs` (`enter_in_the_transcript_opens_the_link`,
  `a_line_past_the_end_opens_at_the_last_line`); `tests/ui_panes/tab_waits.rs`
  (`ctrl_enter_writes_the_document_before_the_search`, `a_late_answer_of_a_link_opens_nothing`,
  `an_answer_in_another_session_opens_nothing`); `tests/ui_panes/jumps.rs`;
  `tests/code_nav/code_navigation.rs` (`a_link_under_the_pointer_wins_over_the_server`,
  `esc_in_write_mode_cancels_the_request_that_waits`); `tests/code_nav/history.rs`.
- Flow test with the mock agent (part 1, step 6): `tests/ui_panes/links.rs`
  `a_link_of_the_agent_opens_from_write_mode_and_keeps_the_text` (steps 1, 4, 5, 6, 8, 9, 14).
- No test: step 7; a link resolved in the worktree of a session; a silent server from end to end.

### Owners

- **docs**: the search of a link, the open, the tabs, write mode, the history, the root of the
  session and the place of the answer (steps 2, 4, 5, 8, 9, 13, 14).
- **codenav**: the request and the choice among the places (steps 11, 12); the open overlay comes
  as a fact of the screen.
- No seam module (S4): docs decides link or definition at the pointer and tells codenav a word
  with no link (steps 3, 10); the agent gives the texts around a link (step 1) and ends its step at
  the message of a found link (step 7).

## Seam 5: something needs an answer while the user types elsewhere



**Triggers.** A question of the agent: `src/agent/questions.rs::ask` keeps the reply and gives
`Event::Question`. A question of a fork about an edit outside its worktree. A conflict of a write.
The help, the tips and the other overlays.

### Steps

| # | Step | Code | Decides today | Owner | Requirements |
| - | ---- | ---- | ------------ | ----- | ------------ |
| 1 | The question goes up as heard | `agent/event.rs::event` (`Heard::Question`) | agent | agent | ACT-4 |
| 2 | Put the question into the thread; call the attention | `app/events.rs::heard`, `app/questions.rs::on_question` | root passes | agent | ACT-4, ACT-11 |
| 3 | Does the user see the session? The view, the slot, the full screen, the session, the focus | `app/attention.rs::calls`, `shown`, `shown_fork`, `turn_ended`, `fork_place`; `media/attention.rs` (`Msg::Ended`, `Msg::Fork { seen }` with its own focus) | media, with facts | media, with what the screen shows as facts of the agent and the screen, and its own focus | ATTN-1, ATTN-2, ATTN-11, ATTN-13 |
| 4 | Ring the bell | `app/sound.rs::sound_msg`, `media/attention.rs::update` (`SafeCmd::Ring`), `rt/platform/terminal_effects.rs::bytes` | media | media | ATTN-1, ATTN-12 |
| 5 | End the blink | `app/attention.rs::attention_tick`, `looked`; `media/attention.rs` (`Msg::Seen`, `Msg::Forks`) | media, with facts | media | ATTN-4 |
| 6 | Allow a permission at once; a closed side chat and a job answer no | `agent/event.rs::allow`, `closed_side_event`, `job_event` | agent | agent | ASK-1, ASIDE-2, ASIDE-4 |
| 7 | A fork edits outside its worktree: a question | `app/forks.rs::outside_asked` | root | agent | FORK-10 |
| 8 | The status line says that the agent waits for an answer | `agent/transcript/lay_after.rs::status` | agent | agent | ACT-5 |
| 9 | A key goes to the top overlay, else to the active pane; the question has no overlay | `app/input.rs::key_in`, `app/overlays.rs::active` | root passes | screen | ACTIVE-1, OVERLAY-2 |
| 10 | In the chat: a key answers the question | `app/chat_keys.rs::key_panel`, `app/questions.rs::question_key` | root | agent | ACT-4 |
| 11 | The answer goes to the agent | `agent/transcript/ask.rs::choose_in`, `agent/lift.rs` (`Cmd::Reply`), `src/agent/mod.rs::apply` | agent | agent | ACT-4 |
| 12 | Open the overlays that a part asks for | `app/step.rs::step`, `app/overlays.rs::open_now` (reads docs, agent, machine, tips) | root | screen holds the stack; each pillar tells its flag | OVERLAY-1, OVERLAY-3 |
| 13 | The conflict question: keys to an answer | `app/overlay_keys.rs::key_overlay`, `app/conflict.rs::key_conflict`, `docs::Msg::Conflicts(Answer)` | root | docs | WRITE-18, WRITE-23, WRITE-26, WRITE-29, UNDO-12 |
| 14 | The help over a pane closes alone | `app/overlay_keys.rs::key_overlay`, `global_over` | root | screen | KEYMAP-3, PANES-47 |

### Failures and late answers

- **esc in the chat.** `app/chat_keys.rs::stop_answer` cancels the question and the turn (CLAUDE-34).
  esc in write mode or in the help does not reach the question.
- **An answer after the turn ended.** `agent/transcript.rs::turn_end` closes the open question of
  the turn (`Ask::in_turn`: a question of the agent, or the edit of a fork outside its worktree), so
  a later pick gives no answer. `src/agent/questions.rs::drop_waiting`, at the end of a turn and at
  its cancel, answers each question and permission request of the thread as cancelled and removes
  it. No requirement (proposed requirement 5); `a_question_whose_turn_ended_takes_no_answer`.
- **A late question of a closed side chat** gets no (`closed_side_event`).
- **Two overlays in one step.** The fixed order of the array of `open_now` decides which is on top,
  against OVERLAY-5. No test.

### Tests

- Unit: `agent/transcript_tests.rs` (`the_question_of_the_agent_takes_the_choices_of_the_user`);
  `app/overlays_tests.rs` (`the_stack_keeps_the_order_of_opening`,
  `the_top_overlay_gets_the_keys_and_is_drawn_on_top`); `app/attention_tests.rs`
  (`a_question_of_a_hidden_fork_blinks_its_parent_and_then_its_tab`,
  `the_root_gives_the_bell_of_the_attention_to_the_runtime`); `media/attention_tests.rs`.
- Integration: `tests/sessions_term/activity.rs` (`a_question_waits_and_the_answer_goes_to_the_agent`,
  `a_question_away_rings_and_blinks`); `tests/chat/chat_queue.rs`
  (`esc_stops_and_puts_the_queue_back_in_the_input`); `tests/editor/write_conflicts.rs`
  (`a_conflict_keeps_both_versions`); `tests/ui_panes/active_panel.rs`
  (`the_key_of_the_help_closes_the_help`).
- Flow test with the mock agent (part 1, step 6): `tests/ui_panes/agent_asks.rs`
  `a_question_of_the_agent_leaves_the_keys_where_the_user_types` (steps 1, 2, 8 to 12, 14; not the
  bell).
- No test: a conflict or fork question while the user types; two
  overlays that open in one step.

### Owners

- **agent**: the question in the thread, the attention, the permission, the fork question, the
  status, the keys of the answer, the reply (steps 1, 2, 3, 5, 6, 7, 8, 10, 11).
- **docs**: the conflict question and its keys (step 13).
- **media**: the bell (step 4).
- **screen** (the ground): the stack of overlays and the way of a key (steps 9, 12, 14);
  `app/overlays.rs` moves into `screen`, and each pillar tells only whether it asks for its overlay.
- **media** (the attention) also: the start and the end of a blink (steps 3, 5). Step S5 moved them
  from the root: the root gives what the screen shows, facts of the agent and of the screen
  (`attention::looked`, `fork_place`), only when they changed or the attention asks to look again
  (`LookAgain`: a blink started, the focus came back); the attention decides with its own focus
  (`Msg::Ended`, `Msg::Fork { seen }`, `Msg::Seen`, `Msg::Forks`).

## Seam 6: a message or a fork moves work between sessions and worktrees



**Triggers.** A line of the board comes into the journal; the settle ticks the board
(`app/work_recap.rs::agent_settle` in `app/files_news.rs::settle`). A fork asks to edit a file. The
user chooses another session.

### Steps

| # | Step | Code | Decides today | Owner | Requirements |
| - | ---- | ---- | ------------- | ----- | ------------ |
| 1 | Choose the messages to deliver; claim them | `agent/board.rs::tick`, `agent/board_link.rs::deliver`; `rt/agent/perform_board.rs::ask`, back `Msg::Done` | agent | agent | BOARD-1, BOARD-3, BOARD-37 |
| 2 | A won claim goes out | `agent/board_link.rs::done` (`Out::Won`), `app/board.rs::board_said` | agent; root passes | agent | BOARD-2 |
| 3 | Choose the target: terminal, fork or chat; add the prompt text of the documents; blink when not seen | `app/board_deliver.rs::board_send` | root | agent, with the rules text that docs tells in a message | BOARD-2, ATTN-13, FORK-1, FORK-18, SESSIONS-4 |
| 4 | The turn edits a note with unsaved text | seam 2, steps 1 to 8 | docs | docs | UNDO-6, UNDO-13, WRITE-12; none for a save before the turn |
| 5 | The turn ends; the answer lands on the board | `app/events_said.rs::turn_ended`, `agent/board_link.rs::update` (`BoardAsk::Land`) | agent | agent | BOARD-9 |
| 6 | A fork edits: inside or outside its worktree | `agent/event.rs::fork_event`, `agent/side_chats/forks.rs::edit_of`; `rt/agent/perform_forks.rs::perform`, back `Told::Edit` | agent | agent | FORK-10 |
| 7 | Inside: allow. Outside: ask the user; the reply goes to the agent | `agent/side_chats/forks.rs::edit_told`, `app/forks.rs::outside_asked`, `app/questions.rs::on_question`, `agent/lift.rs::replied` | agent; root builds the text | agent | FORK-10, ASK-1, ASK-2 |
| 8 | The documents follow the session | `app/chat.rs::switch_session`, `docs/library/disk.rs::seen` (`Changed.worktree`), `app/files_news.rs::seen_changed`, `version::follow_session` | root | docs; the screen holds the session | FILES-32, FILES-38, FILES-42, FILES-50, FILES-51, FILES-58, SESSIONS-23 |
| 9 | The checkout of a fork; its dirty state | `app/fork_io.rs::checkout_of`, `confirm_dirty`, `dirty_told` | root | agent | FORK-19, FORK-20, TICKET-1 |

### Failures and late answers

- **An old ticket.** `agent/board_link.rs::done` drops a ticket that it does not wait for.
- **A lost claim.** `rt/agent/perform_board.rs::ask` drops a message that another zendo won.
- **No agent.** No delivery while offline (`agent/board.rs::tick`).
- **A fork with no session.** The message waits in the queue of the transcript.
- **A dead terminal.** `app/board_deliver.rs::board_send_cli` has no path for a failure; the paste is
  lost. No requirement (proposed requirement 7).
- **A question that is not sent.** `app/events.rs::question_not_sent` ends the turn, so the message
  stays with no answer, against BOARD-1.
- **The worktree of a fork.** `docs.worktree_of(state.session)` knows only sessions, so the documents
  never follow the worktree of a fork. No requirement, no test (open point of the
  `seams.md`).
- **The layout of a checkout.** `app/fork_io.rs::checkout_of` builds `.worktrees/<id>` again, as
  `agent/side_chats` and the worktree of docs also do.

### Tests

- Unit: `app/board_deliver_tests.rs` (`a_board_message_waits_behind_the_first_question_of_a_fork`);
  `agent/board_link_tests.rs` (`the_board_decides_its_deliveries`,
  `a_late_answer_of_an_old_ticket_is_dropped`); `agent/board_tests.rs`;
  `rt/agent/perform_board_tests.rs`; `agent/side_chats_tests.rs`
  (`an_edit_outside_the_worktree_of_a_fork_asks_the_user`); `app/forks_tests.rs`,
  `app/fork_pending_tests.rs`.
- Integration: `tests/chat/board.rs` (`a_task_reaches_the_inbox_once`,
  `messages_wait_for_the_turn_and_go_as_one`, `the_fuse_holds_a_chain_until_the_user_asks`);
  `tests/tree_worktrees/forks.rs` (`a_fork_asks_for_an_edit_outside_its_worktree`,
  `a_fork_in_its_terminal_gets_the_board_there`); `tests/tree_worktrees/worktree.rs`
  (`the_worktree_views_follow_the_agent_session`,
  `choosing_a_session_shows_its_version_of_the_document`).
- Flow test with the mock agent (part 1, step 6): `tests/chat/board.rs`
  `a_task_of_the_board_edits_a_note_with_unsaved_text` (steps 1 to 4).
- No test: the allow or deny of the user from end to end; a fork edits outside its worktree while
  the parent shows that document with unsaved text; a failed delivery to a terminal.

### Owners

- **agent**: the delivery, the claim, the fuse, the landing, the fork edit and its question, the
  checkout of a fork (steps 1, 2, 5, 6, 7, 9). Step S5 moved the choice of the forks that waited
  for the end of the turn of their parent into the side chats (`side_chats::Msg::TurnEnded`,
  `Out::Go`, FORK-13); the root sends the first question of each.
- **docs**: the edit of an open note (step 4) and the follow of the session (step 8): docs gives a
  `Follow` out-message, the root passes it on.
- **Stayed in the root after S5** (step 8), one decision each:
  - `version::follow_session`: deferred; the open of the session needs the last document of the
    session and its place (`state.session_docs`, data of the root), and the open and the place are
    steps of the root (`files::open_file`, `when_open`) that docs would have to ask for.
  - `version::track_session_doc`: it changes `state.session_docs`, data of the root, from facts of
    the documents (`body_of`, `follows`, `read_place`); the owner already decides.
  - `version::rename_session_docs`: it changes `state.session_docs` of the sessions whose checkout
    holds the file (`worktree_of`, `all_tabs` of the documents); the owner already decides.
- **Moved in S5 round 3:** `version::peek_at` and `peeked`: the library takes the open document
  itself (`library::Msg::PeekHold`, `PeekRead`) and tells the read (`Out::Peek { source }`); the
  root makes `Cmd::Read`.
- No seam module (S4): the agent chooses the target of a delivery from its own facts (step 3); the
  rules text of the documents (`prompt_text`) comes to it in a message of docs, not as a decision.

## Seam 7: the user quits with unsaved text, a busy agent or open terminals



**Trigger.** The quit key: `app/input.rs::quit` calls `app/conflict.rs::quit`.

### Steps

| # | Step | Code | Decides today | Owner | Requirements |
| - | ---- | ---- | ------------- | ----- | ------------ |
| 1 | Save: the large document, write mode, each text that waits; a text in no file stops the quit once | `app/conflict.rs::quit` (`write_large::quit`, `editor::Msg::SaveWriting`, `docs::Msg::Quit` in `docs/quit.rs`) | docs | docs | WRITE-3, WRITE-7, WRITE-23, WRITE-34, FAIL-4, DOC-32 |
| 2 | The runtime waits for the writes, in a limit of time; then it settles the quit | `rt/platform/exit.rs::leave`, `rt/platform/terminal.rs::leaves`, `app/ending.rs` (`Out::Settle`), `app/leaving.rs::leaving_msg` | runtime | runtime | WRITE-7, CORE-3 |
| 3 | Ask the terminals what runs | `app/cli.rs::settle_quit`, `running_at_answer`; `terms_io::Msg::CheckQuit`, `rt/platform/services.rs::tell_terms`, back `QuitReady` | agent; root passes | agent | TERM-18, TICKET-1 |
| 4 | Background processes: the first press asks, the second stops them | `agent/background.rs::quit` (`MayQuit`, `signal`) | agent | agent | BG-4 |
| 5 | Claude Code sessions and commands in terminals: a second press in 5 s stops them | `agent/terms_io/terminals_shells.rs::quit_again` (`stop_all`); else the root shows a flash | agent; root builds the text | agent | SESSIONS-6, SESSIONS-19, TERM-18 |
| 6 | Quit: end the visit, keep the drafts, end the actions, leave the board | `app/cli.rs::quit_now` (`end_visit`, `save_drafts`, `end_actions`, `board_quit`) | root passes | each pillar its part | FILES-54, RESP-9; `agent/wrap.rs::board_quit`: BOARD-22, through the heartbeat (ADR 0021) |
| 7 | A turn of the agent that runs | no step: the core neither asks nor stops it; `rt/platform/services.rs::finish` stops terminals, language servers, telemetry and the journal, not the agent | none | agent | none |

**The order of the questions** is: a text in no file, then the background processes, then the
sessions and commands. A press that answers one question stops its processes at once, and the next
question can still keep zendo open: the second press stops the background processes, and then the
question of the terminals stays. No requirement states the order (proposed requirement 8).

### Failures and late answers

- **A save fails during the quit.** `app/files_news.rs::not_written` calls the quit off and stops the
  exit once for each text; `app/conflict.rs::backup_failed` covers a failed keep of a backup.
- **The limit of time.** `rt/platform/exit.rs::leave` ends; `exit.rs::end` names what it gave up
  (FAIL-6).
- **An agent edit between two presses** merges as in seam 2; the next
  `app/conflict.rs::quit` saves the merged text.
- **A turn that ends between two presses** lands its board answer and reloads; nothing checks the
  quit again.
- **The quit is called off** while it waits for the terminals: `app/cli.rs::quit_off`.
- An edit after the quit has started has no handling.

### Tests

- Unit: `app/cli_tests.rs` (`the_quit_decides_with_the_facts_of_its_answer`,
  `a_quit_that_is_called_off_leaves_its_answer_to_no_quit`); `app/leaving_group_tests.rs`
  (`the_quit_asks_while_a_background_process_runs`); `app/ending_tests.rs`;
  `app/background_app_tests.rs`.
- Integration: `tests/sessions_term/background.rs` (`quit_asks_about_background_processes`,
  `quit_again_stops_background_processes`); `tests/sessions_term/sessions.rs`
  (`quit_asks_while_sessions_run`); `tests/sessions_term/program_terminal.rs`
  (`quit_while_a_command_runs`); `tests/editor/write_conflicts.rs`
  (`a_quit_while_a_text_is_in_no_file_stays_once`, `a_failed_write_is_written_at_the_quit`).
- Flow test with the mock agent (part 1, step 6): `tests/sessions_term/background.rs`
  `the_quit_with_unsaved_text_a_process_and_a_turn_keeps_every_text`, with a busy terminal (steps 1,
  3 to 6, and an edit between two presses). It does not fix the order or the number of presses.
- No test: a failed save while the agent works; a turn that ends between two presses; background
  processes stopped while zendo stays open; the agent process at the exit.

### Owners

- **docs**: the saves and the stop for a text in no file (step 1): docs tells whether the quit can
  go on.
- **agent**: the background processes, the terminals, the sessions, a running turn (steps 4, 5, 7).
- No seam module (S5): no decision of the quit reads the data of two pillars. The order of the
  questions is the order in which the root passes the quit on: `app/conflict.rs::quit` asks the
  docs group first (`editor::Msg::SaveWriting`, then `docs::Msg::Quit`, which writes each failed
  text again and tells `Out::Stays` for a text in no file); only when docs does not stay does the
  root set the quit, and `app/cli.rs::settle_quit` then passes it to the agent (terminals,
  background processes). A failed keep of a backup tells the root only for a text that kept a quit
  (`docs/backups.rs`); the terminals forget an ask of a quit that a step called off
  (`terms_io::Msg::QuitOff`, sent while no quit waits).
## Known defects of identifiers in the code

The code cites these identifiers for a rule that they do not state. This patch changes no code.

| Place | Cites | States | Meant |
| ----- | ----- | ------ | ----- |
| The change of the flows (`docs/library.rs`, `docs/library_feed.rs`) | TOOLS-16 | the tool `open document` and the float | proposed requirements 1 and 2 of `seams.md` |

Comments of the code also name S71, S72, S74, S75, S76, A5R, A6W and B4B identifiers, which no
table holds.
