# The type graph of the app

Written by `tests/governance/app_graph.rs` with `ZENDO_UPDATE_GRAPH=1` (ADR 0040); do not change it by hand. The test compares the summary with the code, and `tests/graph-baseline.toml` holds the numbers that only go down. The full graph is `tests/app-graph.dot`.

## Summary

<!-- summary -->
| Key | Count |
| --- | ---: |
| `graph_cross_edges` | 1127 |
| `graph_core_cross_edges` | 983 |
| `graph_split_structs` | 71 |
| `graph_foreign_reads` | 477 |
| `graph_core_to_io` | 373 |
<!-- end of summary -->

## Top modules of `src/`

An edge is the number of distinct pairs of nodes, of all kinds.

```mermaid
graph LR
    agent[agent] -->|1| setup[setup]
    bin[bin] -->|2| runtime[runtime]
    core[core] -->|63| agent[agent]
    core[core] -->|12| board[board]
    core[core] -->|110| docs[docs]
    core[core] -->|122| keys[keys]
    core[core] -->|41| lsp[lsp]
    core[core] -->|12| music[music]
    core[core] -->|4| procs[procs]
    core[core] -->|5| responsiveness[responsiveness]
    core[core] -->|27| session[session]
    core[core] -->|102| setup[setup]
    core[core] -->|2| telemetry[telemetry]
    core[core] -->|202| text[text]
    docs[docs] -->|1| setup[setup]
    docs[docs] -->|7| text[text]
    main[main] -->|2| board[board]
    main[main] -->|4| core[core]
    main[main] -->|1| music[music]
    main[main] -->|1| repo[repo]
    main[main] -->|2| runtime[runtime]
    main[main] -->|13| setup[setup]
    main[main] -->|1| telemetry[telemetry]
    mcp[mcp] -->|2| board[board]
    music[music] -->|2| core[core]
    music[music] -->|1| setup[setup]
    responsiveness[responsiveness] -->|2| keys[keys]
    responsiveness[responsiveness] -->|4| telemetry[telemetry]
    runtime[runtime] -->|9| agent[agent]
    runtime[runtime] -->|5| atomic[atomic]
    runtime[runtime] -->|4| board[board]
    runtime[runtime] -->|188| core[core]
    runtime[runtime] -->|76| docs[docs]
    runtime[runtime] -->|6| lsp[lsp]
    runtime[runtime] -->|3| music[music]
    runtime[runtime] -->|2| session[session]
    runtime[runtime] -->|11| setup[setup]
    runtime[runtime] -->|4| telemetry[telemetry]
    runtime[runtime] -->|25| text[text]
    setup[setup] -->|4| agent[agent]
    setup[setup] -->|1| atomic[atomic]
    setup[setup] -->|4| docs[docs]
    setup[setup] -->|6| keys[keys]
    setup[setup] -->|14| lsp[lsp]
    setup[setup] -->|1| repo[repo]
    setup[setup] -->|1| session[session]
    setup[setup] -->|5| text[text]
    telemetry[telemetry] -->|1| keys[keys]
    testing[testing] -->|1| core[core]
    text[text] -->|8| core[core]
```

## Components of `src/core`

```mermaid
graph LR
    agent[agent] -->|5| board_link[board_link]
    agent[agent] -->|7| chat_input[chat_input]
    agent[agent] -->|4| hold[hold]
    agent[agent] -->|1| images[images]
    agent[agent] -->|4| jobs[jobs]
    agent[agent] -->|3| names[names]
    agent[agent] -->|16| root[root]
    agent[agent] -->|4| side_chats[side_chats]
    agent[agent] -->|7| terms_io[terms_io]
    agent[agent] -->|3| titles[titles]
    agent[agent] -->|7| transcript[transcript]
    chat_input[chat_input] -->|8| shared[shared]
    docs[docs] -->|8| editor[editor]
    docs[docs] -->|49| root[root]
    docs[docs] -->|8| shared[shared]
    docs[docs] -->|4| tabs[tabs]
    editor[editor] -->|5| shared[shared]
    jobs[jobs] -->|3| meta[meta]
    jobs[jobs] -->|3| recaps[recaps]
    jobs[jobs] -->|3| reviews[reviews]
    jobs[jobs] -->|3| root[root]
    lsp[lsp] -->|1| shared[shared]
    names[names] -->|2| shared[shared]
    root[root] -->|124| agent[agent]
    root[root] -->|13| attention[attention]
    root[root] -->|14| background[background]
    root[root] -->|9| base_pick[base_pick]
    root[root] -->|12| board_link[board_link]
    root[root] -->|64| chat_input[chat_input]
    root[root] -->|14| codex_trust[codex_trust]
    root[root] -->|167| docs[docs]
    root[root] -->|150| editor[editor]
    root[root] -->|7| help[help]
    root[root] -->|5| hold[hold]
    root[root] -->|5| images[images]
    root[root] -->|13| jobs[jobs]
    root[root] -->|7| key_seq[key_seq]
    root[root] -->|28| lsp[lsp]
    root[root] -->|5| meta[meta]
    root[root] -->|6| music[music]
    root[root] -->|2| names[names]
    root[root] -->|28| nav[nav]
    root[root] -->|25| picker[picker]
    root[root] -->|7| recaps[recaps]
    root[root] -->|4| reviews[reviews]
    root[root] -->|127| shared[shared]
    root[root] -->|11| side[side]
    root[root] -->|7| side_chats[side_chats]
    root[root] -->|9| status[status]
    root[root] -->|6| syntax_ask[syntax_ask]
    root[root] -->|15| tabs[tabs]
    root[root] -->|23| terms_io[terms_io]
    root[root] -->|9| tips[tips]
    root[root] -->|7| titles[titles]
    root[root] -->|33| transcript[transcript]
    root[root] -->|9| version[version]
    root[root] -->|11| watch_limit[watch_limit]
    side_chats[side_chats] -->|3| shared[shared]
    tabs[tabs] -->|4| shared[shared]
    terms_io[terms_io] -->|1| shared[shared]
    transcript[transcript] -->|32| shared[shared]
```

## Component tree

Read it before you add or move a component: each component of `src/core` under its parent, with its model, its messages and its out-messages.

- **root**: model `AgentLink`, `App`, `ChatPane`, `ChatView`, `Conflicts`, `Files`, `Find`, `FontTip`, `Held`, `LinkWait`, `Overlays`, `Peek`, `Pointer`, `Rekey`, `StepWait`, `Symbols`, `TabRun`, `Work`, `Writes`; messages `FieldMsg`, `LogsMsg`, `Msg`, `StepMsg`, `WaitMsg`; out-messages `Out`, `StepOut`, `WaitOut`; parent `agent`, `docs`
  - **agent**: model `Agent`; messages `Msg`; out-messages `Out`; parent `root`
    - **board_link**: model `BoardLink`; messages `Msg`; out-messages `Out`; parent `agent`
    - **hold**: model `Hold`; messages `Msg`; out-messages `Out`; parent `agent`
    - **jobs**: model `Jobs`; messages `Msg`; out-messages `Out`; parent `agent`
      - **meta**: model `Metadata`; messages `Msg`; out-messages `Out`; parent `jobs`
      - **recaps**: model `Recaps`; messages `Msg`; out-messages `Out`; parent `jobs`
      - **reviews**: model `Reviews`; messages `Msg`; out-messages `Out`; parent `jobs`
    - **names**: model `Names`; messages `Msg`; out-messages `Out`; parent `agent`
    - **side_chats**: model `SideChats`; messages `Msg`; out-messages `Out`; parent `agent`
    - **terms_io**: model `Terminals`; messages `Msg`; out-messages `Out`; parent `agent`
    - **titles**: model `Titles`; messages `Msg`; out-messages `Out`; parent `agent`
    - **transcript**: model `Frozen`, `Threads`; messages `Msg`; out-messages `Out`; parent `agent`, `root`
  - **attention**: model `Attention`; messages `Msg`; out-messages `Out`; parent `root`
  - **background**: model `Background`; messages `Msg`; out-messages `Out`; parent `root`
  - **base_pick**: model `BasePick`; messages `Msg`; out-messages `Out`; parent `root`
  - **chat_input**: model `Composer`, `Tools`; messages `Msg`; out-messages `Out`; parent `root`
  - **docs**: model `Docs`, `LargeDocs`; messages `LargeMsg`, `Msg`; out-messages `Out`; parent `root`
    - **editor**: model `Document`, `Writer`; messages `Msg`; out-messages `Out`; parent `docs`
    - **tabs**: model `Classes`, `Tabs`; messages `Msg`; out-messages `Out`; parent `docs`
  - **help**: model `KeyHelp`; messages `Msg`; out-messages none; parent `root`
  - **images**: model `ImageNames`; messages `Msg`; out-messages `Out`; parent `root`
  - **key_seq**: model `KeySeq`; messages `Msg`; out-messages none; parent `root`
  - **lsp**: model `Lsp`; messages `Msg`; out-messages `Out`; parent `root`
  - **nav**: model `Comments`, `Hover`, `Nav`, `Occ`; messages `Msg`; out-messages `Out`; parent `root`
  - **picker**: model `ThemePicker`; messages `Msg`; out-messages `Out`; parent `root`
  - **side**: model `SidePanels`; messages `Msg`; out-messages none; parent `root`
  - **status**: model `Status`; messages `Msg`; out-messages none; parent `root`
  - **syntax_ask**: model `SyntaxAsk`; messages `SyntaxMsg`; out-messages `SyntaxOut`; parent `root`
  - **tips**: model `Tips`; messages `Msg`; out-messages `Out`; parent `root`
  - **version**: model `Update`; messages `Msg`; out-messages `Out`; parent `root`
  - **watch_limit**: model `WatchLimit`; messages `Msg`; out-messages `Out`; parent `root`
- **codex_trust**: model none; messages none; out-messages none; parent none
- **music**: model none; messages `Msg`; out-messages `Out`; parent none
- **shared**: model none; messages none; out-messages none; parent none

## Fan-out

The 20 types with the largest fan-out.

| Type | Fan-out | Fan-in | Instability |
| --- | ---: | ---: | ---: |
| `core::app::files_state::Files` | 42 | 6 | 0.88 |
| `core::app::cmd::Cmd` | 40 | 85 | 0.32 |
| `core::app::msg::Msg` | 40 | 37 | 0.52 |
| `core::app::App` | 34 | 151 | 0.18 |
| `runtime::driver::Driver` | 33 | 0 | 1.00 |
| `core::agent::Agent` | 29 | 65 | 0.31 |
| `core::docs::Docs` | 29 | 96 | 0.23 |
| `text::markdown::kept::Kept` | 26 | 15 | 0.63 |
| `core::chat_input::composer::Composer` | 24 | 5 | 0.83 |
| `runtime::guard::Asked` | 24 | 1 | 0.96 |
| `core::app::find::model::Find` | 23 | 3 | 0.88 |
| `core::docs::large::owner::Large` | 23 | 3 | 0.88 |
| `core::lsp::Lsp` | 21 | 4 | 0.84 |
| `runtime::executor::Executor` | 20 | 6 | 0.77 |
| `core::app::chat_view::ChatView` | 17 | 2 | 0.89 |
| `core::editor::writer::Writer` | 17 | 4 | 0.81 |
| `docs::tree::Tree` | 17 | 1 | 0.94 |
| `core::agent::Msg` | 16 | 52 | 0.24 |
| `runtime::services::Services` | 16 | 2 | 0.89 |
| `core::app::shown::Shown` | 14 | 7 | 0.67 |

## Cohesion of the top modules

| Group | Cohesion | Inner | All | Leaving edges by target |
| --- | ---: | ---: | ---: | --- |
| `mcp` | 0.00 | 0 | 2 | board: Ctx, Journal |
| `main` | 0.08 | 2 | 26 | board: Journal, Watch; core/root: App, Config, Config.agent_env, Config.notes_repo, Config.offline, Config.root, Config.user_config, Machine; music: Output; repo: Limits; runtime: Restore, Start; setup: AgentEnv, AgentEnv.off, AgentEnv.sources, Answers, Command, DoctorFlags, NotesRepo, Owner, Paths, Syncer, Terminal, UserConfig; telemetry: Telemetry |
| `runtime` | 0.37 | 192 | 525 | agent: AgentHandle, Api, Cmd, Event, Question; atomic: Locked, Step; board: Beat, How, Journal; core/agent: Msg; core/background: Background.list; core/board_link: Again, BoardAsk, BoardNews, BoardWatch, BoardWatch.dir, BoardWatch.posts, BoardWatch.repo, BoardWatch.sessions; core/chat_input: Msg, Out; core/codex_trust: Ask; core/docs: Base, Check, Check.block, Check.first, Check.stamp, Check.sums, Docs.moves_waiting, Docs.texts_in_no_file, Docs.writes, Docs.writes_held_by_moves, Draft, Failure, LargeCmd, LargeMsg, Msg, Saved, Scan, Scan.index, Scan.stamp, Scan.sums, Sized, Stamp, Stamp.file, Stamp.len, Waiting, Written; core/editor: Msg; core/lsp: Key.checkout, Key.language, Looked, LspCmd, News, Run, Run.clone, Run.key, Wanted, Wanted.command, Wanted.limits, Wanted.options, Wanted.run; core/music: Msg; core/root: App, App.bg, App.cfg, App.docs, App.quit, App.screen, BaseHash, Caret, Caret.block, Caret.color, Cmd, Cmd.asks, Cmd.at, Commands, Config, Config.agent_env, Config.root, Config.user_config, Diffed, FileOp, FindCmd, FloatButton, Focus, ForkAsk, Found, KeyTarget, KeysNow, LinkAsk, LinkAsk.dirs, LinkAsk.doc, LinkAsk.found, LinkAsk.notes, Machine, Msg, Own, PasteInto, Pointed, Reconcile, Refusal, Saved, Setting, Side, Sub, Target, Task, Told, Under, Version, Versions, Visible, Why, Wrap; core/shared: At, At.instant, Ticket; core/syntax_ask: SyntaxMsg; core/tabs: Facts, Files, Files.checkout, Files.tabs, Nested; core/terms_io: Msg, TermCmd; core/tips: Msg; core/transcript: Msg; docs: Answer, Ask, Ask.text, AtBase, BaseSaid, Bases, Bases.dirs, Bases.doc, Bases.home, Bases.notes, Change, ChangeKind, DirAsk, FindRules, Found, Hit, Look, Look.branches, Look.exist, Look.notes, Look.number, Look.open, Look.root, Look.sessions, Look.stamp, Made, Opened, Opening, Out, PathQuery, Rev, Scan, Scan.clone, Scan.root, Scan.want, Scanned, Seen, Snippet, Source, Stamp, Store, StructureNow, View, Want; lsp: Cmd, Event, Language, Start; music: Output, Player, Player.ask; session: Resume, Sessions, Sessions.finish, Sessions.news, Sessions.notify, Sessions.open, Sessions.open_shell, Sessions.paste, Sessions.printed, Sessions.put, Sessions.screens, Sessions.scroll, Sessions.size, Sessions.stop_all, Sessions.tell, Sessions.text, Sessions.watch, Sessions.write; setup: AgentEnv.sources, Answers, Logs, Recipes, Sources, State, Syncer, System, UserConfig; telemetry: Telemetry, Telemetry.finish, Telemetry.finish_until, Telemetry.record, Telemetry.tick; text: CodeKinds, CodeKinds.clone, CodeKinds.is_code, Config, DateFormat, Decor, Diff, DiffAsk, DiffAsk.key, DiffAsk.label, DiffAsk.new, DiffAsk.old, DiffAsk.path, DiffAsk.width, Engine, Filled, Found, Highlight, Kept, LineIndex, LineIndex.block, LineIndex.bytes, LineIndex.push, LineIndex.shrink_to_fit, Region, Selection, Selection.chat, Selection.region, Shared, Syntaxes, Syntaxes.install, Target |
| `testing` | 0.50 | 1 | 2 | core/shared: At |
| `responsiveness` | 0.54 | 7 | 13 | keys: Pane; telemetry: Event, Trigger |
| `bin` | 0.71 | 5 | 7 | runtime: Restore, Writer |
| `core` | 0.80 | 2760 | 3462 | agent: Api, Attachment, Choice, Cmd, Command, DiffView, Event, Pick, Question, ToolInfo, ToolInfo.error, ToolInfo.exit, ToolInfo.input, ToolInfo.output, ToolInfo.place, ToolState, ToolState.ended; board: End, Event, How, Line, Msg, Msg.from, SessionInfo, State, State.apply, State.choice, State.history, State.live_posts, State.msg, State.msgs, State.pending, State.taken, State.taken_as; docs: Answer, Ask, AtBase, BaseSaid, ChangeKind, DirAsk, FindRules, FindRules.order, FindRules.page, Found, Hit, Kind, Look, Note, Note.created, Note.modified, Note.path, Note.title, Opened, Opening, Order, Order.other, Out, RecapInput, RecapInput.commit, RecapInput.head, RecapInput.rel, RecapInput.text, Rev, Row, Row.depth, Row.kind, Row.name, Row.rel, Row.section, Scan, Scanned, Seen, Seen.absent, Seen.backups, Seen.branches, Seen.git, Seen.notes, Seen.number, Seen.open, Seen.prompt, Seen.repo, Seen.stamps, Seen.structure, Seen.worktrees, Snippet, Snippet.hits, Snippet.text, Source, Stamp, Store, Store.dir, Store.rel, Store.root, Structure, StructureNow, StructureNow.issues, StructureNow.seen, StructureNow.structure, Tree, Tree.change, Tree.collapse_all, Tree.deleted, Tree.expand_all, Tree.files, Tree.find, Tree.find_regex, Tree.hint_until, Tree.main_checkout, Tree.moved_here, Tree.next_view, Tree.notes, Tree.notes_view, Tree.reveal, Tree.root, Tree.rows, Tree.scan, Tree.scan_in, Tree.scan_wait, Tree.scanned, Tree.scroll, Tree.sel, Tree.set_base, Tree.set_own_moves, Tree.settle, Tree.stale, Tree.stale_at, Tree.structure, Tree.toggle, Tree.view, Tree.watched, Tree.worktree, View, View.is_worktree, View.name; keys: Clash, Key, KeySeq, Keymap, Keymap.act, Keymap.first, Keymap.get, Keymap.get_or_plain, Keymap.has_default_key, Keymap.hint, Keymap.key, Keymap.keys_of, Keymap.legacy, Pane; lsp: Access, Answer, CallItem, Choice, Cmd, Kind, Language, Language.command, Limits, Listed, Occurrence, Occurrence.access, Place, Place.column, Place.line, Place.path, Place.text, Symbol, Symbol.container, Symbol.item, Symbol.name, Symbol.place; music: Ask, Music, Music.ask_pending, Music.asking, Music.config, Music.state, Music.update, Output, State; procs: Proc; responsiveness: Responsiveness, Responsiveness.drawn, Responsiveness.end, Responsiveness.framed, Responsiveness.frames, Responsiveness.input, Responsiveness.ran, Responsiveness.take, Stamp, Work; session: Command, Fact, Message, News, News.ended, News.facts, News.finished, News.messages, Output, Output.done, Output.dropped, Output.exit, Snap, State; setup: AgentEnv, AgentEnv.agents_error, AgentEnv.off, AgentEnv.profile, AgentEnv.shell_vars, AgentEnv.sources, AgentEnv.trusted, AgentEnv.vars, DraftChip, Font, History, History.at, History.list, History.merge, History.places, History.push, InputDraft, InputDraft.about, InputDraft.chips, InputDraft.context, InputDraft.default, InputDraft.text, Kind, LastDoc, LastDoc.path, Logs, Names, NotesRepo, Opened, Profile, Recap, SavedChip, Sent, Sent.chips, Sent.text, Snapshot, Sources, State, State.code_column, State.column, State.drafts, State.file, State.files, State.forget_note, State.fork_numbers, State.history, State.move_note, State.moves, State.names, State.recent, State.session, State.session_docs, State.session_tabs, State.set_session, State.show_recap, State.take_session, State.text, State.theme, State.threads, State.tree, State.tree_all, State.tree_view, State.widths, Tabs, Tabs.active, Tabs.clock, Tabs.docs, Tabs.history, Tabs.used, UserConfig, UserConfig.auto_recap, UserConfig.find, UserConfig.highlight, UserConfig.keymap, UserConfig.lsp, UserConfig.music, UserConfig.sound, UserConfig.tips, UserConfig.width, Visit; telemetry: Event, Trigger; text: Annotation, Ask, BlockState, BlockView, BlockView.above, BlockView.code, BlockView.line, BlockView.line_rows, BlockView.lines, BlockView.row, BlockView.rows, BlockView.src, BlockView.starts, BlockView.state, BlockView.text, Code, Code.paint, CodeKinds, DateFormat, DateKey, Decor, Decor.is_empty, DeltaText, DiffAsk, Dir, Editor, Editor.anchor, Editor.clone, Editor.col, Editor.dirty, Editor.in_fence, Editor.is_empty, Editor.lines, Editor.move_to_end, Editor.opens_fence, Editor.row, Editor.take, Editor.text, Editor.type_str, Editor.version, Edits, Edits.memory, Field, Field.key, Field.set, Field.text, Field.trim, Found, Highlight, Hue, Ink, Kept, Kept.anchor_rows, Kept.annotate, Kept.block_of_word, Kept.comment, Kept.live, Kept.remade, Kept.renders, Kept.reserve, Kept.view, Kind, Line, LineIndex, LineIndex.block, LineIndex.lines, Lit, Live, Live.block, Live.line, Live.row, Live.rows, Live.words, Live.words_before, Loglet, Mark, Piece, Place, Range, Read, Read.bytes, Read.kind, Refused, Region, Remade, Remade.from, Remade.to, Rendered.lines, Rendered.words, Row, Row.clock, Row.fill, Row.text, Selection, Selection.anchor, Selection.head, Selection.rect, Selection.region, Shape, Shape.budget, Shared, SoftStop, SoftStop.step, Target, Typed, Windows |
| `telemetry` | 0.83 | 5 | 6 | keys: Pane |
| `setup` | 0.88 | 259 | 295 | agent: Cmd, Event; atomic: Locked; docs: FindConfig, Issue, Structure; keys: KeySeq, KeySpec, Keymap, Pane; lsp: Choice, Entry, Entry.off, Entry.on, Language, Language.command, Language.install, Language.name, Programs, Server, System; repo: Limits; session: Command; text: Config, Loglet, Shared |
| `docs` | 0.92 | 88 | 96 | setup: Problem; text: CodeKinds, Field, Hue, Ink, Row, Shared, Shared.clone, Shared.contains, Shared.split_whitespace |
| `music` | 0.96 | 64 | 67 | core/music: Msg, Out; setup: UserConfig, UserConfig.music |
| `text` | 0.97 | 307 | 315 | core/root: Fast, Theme, Theme.acc, Theme.acc2, Theme.add, Theme.bg, Theme.del, Theme.dim, Theme.fg, Theme.line, Theme.panel, Theme.sel |
| `agent` | 0.98 | 53 | 54 | setup: Kind |
| `atomic` | 1.00 | 5 | 5 |  |
| `board` | 1.00 | 51 | 51 |  |
| `keys` | 1.00 | 27 | 27 |  |
| `lsp` | 1.00 | 75 | 75 |  |
| `procs` | 1.00 | 4 | 4 |  |
| `repo` | 1.00 | 1 | 1 |  |
| `session` | 1.00 | 66 | 66 |  |
| `tea_demo` | 1.00 | 312 | 312 |  |

## Cohesion of the components of `src/core`

| Group | Cohesion | Inner | All | Leaving edges by target |
| --- | ---: | ---: | ---: | --- |
| `music` | 0.00 | 0 | 2 | music: Ask, Output |
| `agent` | 0.04 | 3 | 68 | agent: Attachment, Cmd, Command, Question; core/board_link: BoardLink, BoardLink.update, Msg, Out; core/chat_input: Msg, Out; core/hold: Hold, Msg, Out; core/images: Out; core/jobs: Jobs, Jobs.update, Msg, Out; core/names: Msg, Names, Names.update, Out; core/root: AgentLink, AgentLink.name_model, AgentLink.update, ChatPane, ChatPane.update, ChatView, Cmd, Msg, Out; core/side_chats: Msg, Out, SideChats, SideChats.update; core/terms_io: Msg, Out, Terminals, Terminals.choose, Terminals.slot_of_fork, Terminals.zendo_id; core/titles: Msg, Out, Titles, Titles.update; core/transcript: Msg, Out, Threads |
| `jobs` | 0.14 | 2 | 14 | core/meta: Metadata, Metadata.update, Msg, Out; core/recaps: Msg, Out, Recaps, Recaps.reads, Recaps.update; core/reviews: Msg, Out, Reviews, Reviews.update; core/root: RecapJob |
| `help` | 0.33 | 1 | 3 | keys: Pane |
| `key_seq` | 0.33 | 5 | 15 | keys: Key, Keymap, Pane |
| `transcript` | 0.36 | 35 | 98 | agent: Attachment, Pick, ToolInfo.error, ToolInfo.exit, ToolInfo.input, ToolInfo.output, ToolInfo.place, ToolState, ToolState.ended; core/shared: Ask, Ask.at, Ask.cursor, Ask.done, Ask.picks, Ask.questions, Ask.request, At, At.instant, Item, Items, Items.change_last, Items.clone, Items.get, Items.last_question, Items.push, Items.running_run, Outgoing, Outgoing.attach, Outgoing.command, Outgoing.n, Outgoing.question, Outgoing.reads, Outgoing.sent, Outgoing.text, ToolUse, ToolUse.id, ToolUse.info, ToolUse.kind, ToolUse.open, ToolUse.started, ToolUse.state, ToolUse.title; session: Message, State; text: Code, Code.paint, Hue, Ink, Lit, Place, Row, Row.clock, Row.fill |
| `terms_io` | 0.42 | 11 | 26 | core/shared: Programs, Programs.handoff, Programs.home, Programs.shell; session: Command, Fact, Message, News, News.ended, News.facts, News.finished, News.messages, Output, Snap, State |
| `root` | 0.44 | 1176 | 2658 | agent: Api, Attachment, Choice, Cmd, Command, DiffView, Event, Question; board: Msg, Msg.from, SessionInfo; core/agent: Agent, Agent.board, Agent.chat, Agent.cli, Agent.hold, Agent.jobs, Agent.link, Agent.names, Agent.sides, Agent.threads, Agent.titles, Agent.update, Agent.view, Msg, Out; core/attention: Attention, Attention.blinking, Attention.blinks, Attention.focused, Attention.since, Attention.sound, Attention.update, Msg, Out; core/background: Background, Background.list, Background.of, Background.open, Background.update, Bg, Msg, Out; core/base_pick: BasePick, BasePick.armed, BasePick.update, BasePick.window, Label, Msg, Out, Stage, Window; core/board_link: BoardNews, BoardWatch, Cmd, Msg, Out, Session; core/chat_input: ChipMove, ChipView, Composer, Msg, Out, Question, Question.doc, Question.shown, Question.text, Question.with_doc; core/codex_trust: Answer, Ask, CodexTrust, CodexTrust.answer, CodexTrust.answer_recipe, CodexTrust.answers, CodexTrust.ask, CodexTrust.ask_recipe, CodexTrust.asking, CodexTrust.asking_recipe, CodexTrust.config, CodexTrust.pending, CodexTrust.set_busy, CodexTrust.take_waiting, CodexTrust.wait, Start, Start.n, Start.prompt, Told; core/docs: Docs, Docs.all_tabs, Docs.as_now, Docs.conflicts, Docs.files, Docs.held_after, Docs.large, Docs.large_view, Docs.load_from_before, Docs.logs, Docs.moves_from, Docs.moves_into, Docs.moves_refused, Docs.moves_under, Docs.moves_wait, Docs.tabs, Docs.texts_in_no_file, Docs.tree_moves_under, Docs.update, Docs.work, Docs.writer, Docs.writes, Edit, Follow, Large, LargeCmd, LargeEvent, LargeMsg, Move, Msg, Out, Part, Row, Saved, Sized, Step, View, Waiting, Waiting.file, Waiting.kept; core/editor: Annotated, Body, Change, Column.get, Comments, Flags, Geometry, Geometry.code, Geometry.head, Geometry.kept, Geometry.key, Geometry.note, Geometry.rows, Geometry.text, LineRows, Mode, Msg, Out, Pass, Reader, Say, TextPlace, TextPlace.anchor, TextPlace.cursor, TextPlace.in_head, TextPlace.lead, Texts; core/help: KeyHelp, KeyHelp.file, KeyHelp.pane, KeyHelp.update, Msg; core/hold: Msg; core/images: ImageNames, ImageNames.update, Msg, Out; core/jobs: Msg, Out; core/key_seq: KeySeq, KeySeq.follows, KeySeq.update, Msg, Seq; core/lsp: Held, Key, Lsp, Lsp.animates, Lsp.answer, Lsp.indexing, Lsp.indexing_of, Lsp.ready, Lsp.running, Lsp.serves, Lsp.shows, Lsp.state, Lsp.update, Lsp.wake_at, Lsp.wants_text, LspCmd, Msg, News, Other, Out, Seen, Shows, State, Want, Wanted; core/meta: Meta, Msg, Out; core/music: Msg, Out; core/names: Msg, Out; core/nav: At, Focused, Here, Landed, Landed.item, Landed.name, Msg, Name, Name.line, Nav, Nav.comments, Nav.hover, Nav.landed, Nav.occ, Nav.update, Nav.waits, Out, Seen, Shown, Spot; core/picker: Msg, Out, ThemePicker, ThemePicker.index, ThemePicker.open, ThemePicker.update; core/recaps: Msg, Out; core/reviews: Msg, Out, Review; core/shared: Ask, At, At.instant, At.local, At.since, At.today, Chip, Item, Items, Items.command_before, Latest, Latest.cancel, Latest.edit, Latest.is_waiting, Latest.resolve, Latest.start, Latest.value, Latest.waiting, Outgoing, Outgoing.fresh, Outgoing.question, Outgoing.text, Programs, Programs.clone, Ticket, ToolUse; core/side: Class, Msg, Side, SidePanels, SidePanels.update; core/side_chats: Msg, Out; core/status: Msg, Status, Status.ends_at, Status.flash, Status.update; core/syntax_ask: SyntaxAsk, SyntaxAsk.asking, SyntaxAsk.due, SyntaxAsk.update, SyntaxMsg, SyntaxOut; core/tabs: Facts, Files, Msg, Out, Tabs, Whose; core/terms_io: Msg, Out, TermCmd, Terminals; core/tips: Msg, Out, Tips, Tips.open, Tips.status, Tips.update; core/titles: Msg, Out, TitleJob, TitleJob.old, TitleJob.opened; core/transcript: Choice, Frozen, Frozen.items, Frozen.laid, Frozen.update, ItemInks, ItemInks.rows, Laid, Msg, Out, RowPlace, Thread, Thread.items, Threads; core/version: Msg, Out, Update, Update.latest, Update.update; core/watch_limit: Answer, Ask, Msg, Out, WatchLimit, WatchLimit.asking, WatchLimit.update; docs: Answer, Ask, AtBase, BaseSaid, ChangeKind, DirAsk, FindRules, FindRules.order, FindRules.page, Hit, Kind, Look, Note, Note.created, Note.modified, Note.path, Note.title, Opened, Opening, Order, Order.other, Out, RecapInput, RecapInput.commit, RecapInput.head, RecapInput.rel, RecapInput.text, Rev, Row, Row.depth, Row.kind, Row.name, Row.rel, Row.section, Scan, Scanned, Seen, Seen.absent, Seen.backups, Seen.branches, Seen.git, Seen.notes, Seen.number, Seen.open, Seen.prompt, Seen.repo, Seen.stamps, Seen.structure, Seen.worktrees, Snippet, Snippet.hits, Snippet.text, Source, Stamp, Store, Store.dir, Store.rel, Store.root, Structure, StructureNow, StructureNow.issues, StructureNow.seen, StructureNow.structure, Tree, Tree.change, Tree.collapse_all, Tree.deleted, Tree.expand_all, Tree.files, Tree.find, Tree.find_regex, Tree.hint_until, Tree.main_checkout, Tree.moved_here, Tree.next_view, Tree.notes, Tree.notes_view, Tree.reveal, Tree.root, Tree.rows, Tree.scan, Tree.scan_in, Tree.scan_wait, Tree.scanned, Tree.scroll, Tree.sel, Tree.set_base, Tree.set_own_moves, Tree.settle, Tree.stale, Tree.stale_at, Tree.structure, Tree.toggle, Tree.view, Tree.watched, Tree.worktree, View, View.is_worktree, View.name; keys: Clash, Key, KeySeq, Keymap, Keymap.act, Keymap.first, Keymap.get, Keymap.get_or_plain, Keymap.has_default_key, Keymap.hint, Keymap.key, Keymap.keys_of, Keymap.legacy, Pane; lsp: Access, Answer, Cmd, Kind, Occurrence, Occurrence.access, Place, Place.column, Place.line, Place.path, Place.text, Symbol, Symbol.container, Symbol.item, Symbol.name, Symbol.place; music: Ask, Music, Music.ask_pending, Music.asking, Music.config, Music.state, Music.update, State; procs: Proc; responsiveness: Responsiveness, Responsiveness.drawn, Responsiveness.end, Responsiveness.framed, Responsiveness.frames, Responsiveness.input, Responsiveness.ran, Responsiveness.take, Stamp, Work; session: Command, Message, News, Output, Output.done, Output.dropped, Output.exit, Snap, State; setup: AgentEnv, AgentEnv.agents_error, AgentEnv.off, AgentEnv.profile, AgentEnv.shell_vars, AgentEnv.sources, AgentEnv.trusted, AgentEnv.vars, Font, History.list, History.merge, History.push, InputDraft, Kind, LastDoc, Logs, Names, NotesRepo, Opened, Profile, Recap, Snapshot, Sources, State, State.code_column, State.column, State.drafts, State.file, State.files, State.forget_note, State.fork_numbers, State.history, State.move_note, State.moves, State.names, State.recent, State.session, State.session_docs, State.session_tabs, State.set_session, State.show_recap, State.take_session, State.text, State.theme, State.threads, State.tree, State.tree_all, State.tree_view, State.widths, UserConfig, UserConfig.auto_recap, UserConfig.find, UserConfig.highlight, UserConfig.keymap, UserConfig.lsp, UserConfig.music, UserConfig.sound, UserConfig.tips, UserConfig.width; telemetry: Event, Trigger; text: Ask, BlockState, BlockView, BlockView.above, BlockView.code, BlockView.line, BlockView.line_rows, BlockView.lines, BlockView.row, BlockView.rows, BlockView.src, BlockView.starts, BlockView.state, BlockView.text, CodeKinds, DateFormat, DateKey, Decor, Decor.is_empty, DeltaText, DiffAsk, Dir, Editor, Field, Field.set, Field.trim, Found, Highlight, Hue, Ink, Kept, Kept.block_of_word, Kept.view, Lit, Live, Live.block, Live.line, Live.row, Live.rows, Live.words, Live.words_before, Loglet, Mark, Place, Range, Region, Rendered.lines, Rendered.words, Row, Row.text, Selection, Selection.anchor, Selection.head, Selection.rect, Selection.region, Shape, Shared, SoftStop, SoftStop.step, Target, Typed |
| `docs` | 0.45 | 80 | 179 | core/editor: Msg, Out, Writer, Writer.unsaved_of, Writer.written_docs; core/root: BaseHash, Cmd, Conflicts, Conflicts.holds, Conflicts.text_of_zendo, Conflicts.update, Effect, FileOp, Files, Files.body_of, Files.current, Files.notes, Files.shared_body_of, Files.text_of, Files.update, Files.waiting_load, LogsMsg, Msg, Out, Task, Work, Work.update, Writes, Writes.held_paths, Writes.new_again, Writes.runs, Writes.text_of, Writes.unsaved, Writes.update, Writes.waiting_paths, Writes.waits; core/shared: Latest, Latest.cancel, Latest.edit, Latest.is_waiting, Latest.resolve, Latest.start, Latest.value, Ticket; core/tabs: Msg, Out, Tabs; docs: Note; setup: Logs, Tabs; text: Edits, Edits.memory, Kind, Line, LineIndex, LineIndex.block, LineIndex.lines, Piece, Read, Read.bytes, Read.kind, Refused, Shape, Shape.budget, Shared, Typed, Windows |
| `chat_input` | 0.50 | 26 | 52 | agent: Attachment, Command; core/shared: Chip, Chip.attach, Chip.context, Chip.label, Latest, Latest.cancel, Latest.resolve, Latest.start, Ticket; docs: Opened; setup: DraftChip, InputDraft, InputDraft.about, InputDraft.chips, InputDraft.context, InputDraft.default, InputDraft.text, SavedChip, Sent, Sent.chips, Sent.text; text: DateFormat, DateKey, Editor, Editor.clone, Editor.col, Editor.dirty, Editor.in_fence, Editor.is_empty, Editor.lines, Editor.move_to_end, Editor.opens_fence, Editor.row, Editor.take, Editor.text, Editor.type_str |
| `recaps` | 0.50 | 3 | 6 | docs: RecapInput |
| `side_chats` | 0.50 | 3 | 6 | core/shared: Outgoing |
| `base_pick` | 0.55 | 11 | 20 | docs: Answer, Ask, Found; text: Field, Field.key, Field.set, Field.text, Typed |
| `board_link` | 0.57 | 13 | 23 | board: End, Event, How, Line, Msg, SessionInfo, State, State.apply, State.choice, State.history, State.live_posts, State.msg, State.msgs, State.pending, State.taken, State.taken_as |
| `shared` | 0.59 | 10 | 17 | agent: Attachment, Pick, Question, ToolInfo, ToolState; session: Command |
| `tabs` | 0.61 | 17 | 28 | core/shared: Latest, Latest.resolve, Latest.start, Latest.value, Latest.waiting, Ticket; setup: History, History.at, History.places, LastDoc, LastDoc.path, Tabs, Tabs.active, Tabs.clock, Tabs.docs, Tabs.history, Tabs.used, Visit |
| `editor` | 0.64 | 57 | 89 | core/shared: Latest, Latest.cancel, Latest.is_waiting, Latest.resolve, Latest.start, Ticket; text: Annotation, DateFormat, DateKey, Dir, Editor, Editor.anchor, Editor.col, Editor.dirty, Editor.lines, Editor.row, Editor.version, Kept, Kept.anchor_rows, Kept.annotate, Kept.comment, Kept.live, Kept.remade, Kept.renders, Kept.reserve, Live, Loglet, Mark, Range, Remade, Remade.from, Remade.to, Shared, SoftStop, SoftStop.step |
| `attention` | 0.67 | 2 | 3 | setup: UserConfig, UserConfig.sound |
| `background` | 0.67 | 4 | 6 | procs: Proc |
| `names` | 0.67 | 4 | 6 | core/shared: Item, Items |
| `lsp` | 0.75 | 36 | 48 | core/shared: Latest; lsp: Answer, Choice, Cmd, Kind, Language, Language.command, Limits, Listed |
| `nav` | 0.85 | 47 | 55 | lsp: CallItem, Kind, Occurrence; text: Row |
| `codex_trust` | 1.00 | 1 | 1 |  |
| `hold` | 1.00 | 3 | 3 |  |
| `images` | 1.00 | 2 | 2 |  |
| `meta` | 1.00 | 5 | 5 |  |
| `picker` | 1.00 | 2 | 2 |  |
| `reviews` | 1.00 | 3 | 3 |  |
| `side` | 1.00 | 5 | 5 |  |
| `status` | 1.00 | 1 | 1 |  |
| `syntax_ask` | 1.00 | 2 | 2 |  |
| `tips` | 1.00 | 2 | 2 |  |
| `titles` | 1.00 | 7 | 7 |  |
| `version` | 1.00 | 2 | 2 |  |
| `watch_limit` | 1.00 | 5 | 5 |  |

## Cohesion of the modules

Lowest first; a target is a type, or `Type.member` for a read.

| Group | Cohesion | Inner | All | Leaving edges by target |
| --- | ---: | ---: | ---: | --- |
| `agent::api::cli` | 0.00 | 0 | 2 | agent: Api, Api.effort, Api.env, Api.model, Api.path, Image |
| `agent::sessions` | 0.00 | 0 | 2 | agent: Event, Shared, Shared.keys, Shared.loading |
| `bin::zendo-mock-panic::main` | 0.00 | 0 | 2 | runtime: Restore, Writer |
| `board::compact` | 0.00 | 0 | 4 | board: Event, Line, Msg, State, State.msgs, State.posts |
| `board::deliver` | 0.00 | 0 | 2 | board: Kind.initiation, Kind.name, Msg, Msg.from, Msg.in_reply_to, Msg.kind, Msg.status, Msg.to |
| `board::state` | 0.00 | 0 | 7 | board: End, Event, How, Kind.initiation, Line, Line.at, Line.ev, Msg, Msg.from, Msg.id, Msg.kind, Msg.reply_to, Msg.repo, Msg.to, PostState |
| `board::tools_posts` | 0.00 | 0 | 6 | board: Ctx, Ctx.journal, Ctx.repo, Ctx.session, Event, Journal.beats, Journal.last_beat, Journal.now, Journal.state, Post, PostState, PostState.end, State |
| `core::agent::view` | 0.00 | 0 | 6 | core/root: ChatView, Msg, Out; core/transcript: Msg, Out, Threads |
| `core::app::after` | 0.00 | 0 | 11 | core/agent: Agent.cli, Agent.link, Agent.threads; core/docs: Docs.writer; core/editor: Pass; core/root: App, App.agent, App.cfg, App.docs, App.keys, App.now, App.state, Config.agent; core/shared: At.instant; keys: Keymap.key, Pane; setup: State.session; text: Place, Row |
| `core::app::app_config` | 0.00 | 0 | 3 | core/shared: Programs; setup: AgentEnv, AgentEnv.profile, NotesRepo |
| `core::app::at_keys` | 0.00 | 0 | 12 | agent: Attachment; core/agent: Msg; core/chat_input: Msg, Out; core/docs: Docs.files; core/root: App, App.cfg, App.docs, App.keys, Cmd, Commands, Config.root, Effect, Msg; keys: Keymap.get, Keymap.get_or_plain |
| `core::app::attention` | 0.00 | 0 | 18 | core/agent: Agent.cli, Agent.view, Msg; core/attention: Attention.blinks, Attention.focused, Attention.update, Msg, Out; core/docs: Docs.writer; core/editor: Mode; core/music: Msg; core/picker: ThemePicker.open; core/root: App, App.agent, App.attention, App.cfg, App.docs, App.now, App.picker, App.state, Cmd, Commands, Config.agent_env, Setting; core/shared: At.instant; core/terms_io: Msg; setup: AgentEnv.sources, State.session |
| `core::app::background` | 0.00 | 0 | 16 | core/agent: Agent.cli, Agent.threads, Msg; core/background: Background.list, Background.update, Bg, Msg, Out; core/root: App, App.agent, App.bg, App.now, App.quit, Cmd, Commands, Sub; core/shared: At.instant, Item, Items.command_before; core/transcript: Msg, Thread, Thread.items; procs: Proc |
| `core::app::base_pick` | 0.00 | 0 | 28 | core/base_pick: BasePick.update, Label, Msg, Out; core/docs: Docs.files, Msg; core/root: App, App.base_pick, App.cfg, App.docs, App.held, App.keys, App.now, App.overlays, App.rekey, Ask, Cmd, Commands, Config.root, Focus, Held.update, Msg, Out, Overlay, Overlays.top, PasteInto, Pointed, Rekey.update, Target; core/shared: At.instant; docs: Answer, View; keys: Keymap.get |
| `core::app::board` | 0.00 | 0 | 14 | board: SessionInfo; core/agent: Agent.board, Agent.cli, Agent.threads, Agent.update, Msg, Out; core/board_link: BoardWatch, Msg, Out, Session; core/root: App, App.agent, App.cfg, App.now, Cmd, Commands, Config.offline, Sub; core/shared: At.instant, At.local |
| `core::app::board_deliver` | 0.00 | 0 | 16 | agent: Question; board: Msg, Msg.from; core/agent: Agent.threads, Msg; core/attention: Msg; core/docs: Docs.files; core/root: App, App.agent, App.cfg, App.docs, App.now, App.state, Commands, Config.threads_key; core/shared: Ask, At.instant, Item, Outgoing; core/terms_io: Msg; core/transcript: Msg; setup: State.session |
| `core::app::branch` | 0.00 | 0 | 10 | core/docs: Docs.all_tabs, Docs.files, Docs.writer; core/editor: Mode, Pass; core/picker: ThemePicker.open; core/root: App, App.cfg, App.docs, App.focus, App.picker, App.state, Config.root, Focus, Other; setup: LastDoc, State.recent, State.session, State.session_docs, State.tree |
| `core::app::chat` | 0.00 | 0 | 37 | agent: Attachment; core/agent: Agent.chat, Agent.cli, Agent.hold, Agent.link, Agent.threads, Agent.view, Msg, Out; core/board_link: Msg; core/chat_input: Msg, Out, Question, Question.doc, Question.shown, Question.text, Question.with_doc; core/docs: Docs.files, Docs.writer, Msg; core/editor: Mode, Msg, Pass; core/picker: Msg; core/root: App, App.agent, App.cfg, App.docs, App.focus, App.held, App.keys, App.now, App.state, App.tab_run, Ask, Cmd, Commands, Config.agent, Config.agent_env, Config.offline, Config.root, Config.threads_key, Focus, Held.update, Msg, Overlay, Panel, TabRun.update; core/shared: At.instant, Outgoing, Outgoing.fresh, Outgoing.text; core/terms_io: Msg; core/transcript: Msg; keys: Keymap.hint, Pane; setup: AgentEnv.vars, State.drafts, State.session, State.tree |
| `core::app::chat::prompt` | 0.00 | 0 | 9 | core/agent: Agent.threads; core/chat_input: Msg, Out; core/docs: Docs.files, Docs.writer; core/editor: Mode, Pass; core/root: App, App.agent, App.docs, Commands; core/transcript: Thread |
| `core::app::chat_keys` | 0.00 | 0 | 27 | core/agent: Agent.cli, Agent.threads, Msg, Out; core/chat_input: Msg, Out, Question; core/docs: Docs.writer, Msg; core/editor: Msg, Pass; core/root: App, App.agent, App.docs, App.focus, App.held, App.keys, App.machine, App.now, App.state, Ask, Cmd, Commands, Facts.dates, Focus, Held.update, Msg, PasteInto, Then; core/shared: At.instant, At.local, At.today; core/transcript: Msg; keys: Keymap.get; setup: History.list, History.merge, History.push, State.history, State.session |
| `core::app::chat_view` | 0.00 | 0 | 21 | core/root: Asked, Follow, Freeze, Freeze.again, Freeze.holds, Freeze.key, Freeze.moved, Freeze.peek, Freeze.refreeze, Freeze.rows, Freeze.take, Kept, Live, Live.after, Live.at, Live.names, Msg, Out, Places, Refreeze, Round, Shown, Then, Transcript, Transcript.cursor, Transcript.drag_to, Transcript.enter_at, Transcript.focus, Transcript.go_to_end, Transcript.go_to_last_text, Transcript.key, Transcript.move_rows, Transcript.on, Transcript.place, Transcript.places, Transcript.put, Transcript.selection, Transcript.set_free, Transcript.show_rows, Transcript.unselect; core/shared: At; core/transcript: RowPlace, Threads; text: Row |
| `core::app::chat_view::msg` | 0.00 | 0 | 3 | core/root: Refreeze; core/shared: At; text: Row |
| `core::app::chat_view::transcript::places` | 0.00 | 0 | 1 | core/transcript: RowPlace |
| `core::app::chip_keys` | 0.00 | 0 | 10 | core/agent: Msg, Out; core/chat_input: ChipMove, Msg, Out; core/root: App, App.keys, Cmd, Commands, Task; keys: Keymap.get |
| `core::app::chip_keys::tools` | 0.00 | 0 | 8 | core/agent: Agent.sides; core/chat_input: Msg; core/docs: Docs.files; core/editor: Pass; core/root: App, App.agent, App.cfg, App.docs, Commands, Config.root |
| `core::app::cli` | 0.00 | 0 | 26 | core/agent: Agent.cli, Agent.threads, Msg, Out; core/background: Msg; core/board_link: Msg; core/chat_input: Msg, Out; core/docs: Docs.files, Docs.large, Docs.moves_wait, Docs.writes; core/hold: Msg; core/root: App, App.agent, App.cfg, App.docs, App.keys, App.now, App.quit, App.state, Cmd, Commands, Commands.terms, Config.root, Config.threads_key, Msg; core/shared: At.instant, At.since, Chip, Item; core/terms_io: Msg, Out; core/transcript: Msg; keys: Keymap.get, Keymap.key, Pane; session: Command, Message; setup: State.session |
| `core::app::cli::codex_hooks` | 0.00 | 0 | 11 | core/agent: Msg; core/codex_trust: Answer, Ask, CodexTrust.answer, CodexTrust.answer_recipe, CodexTrust.answers, CodexTrust.ask, CodexTrust.ask_recipe, CodexTrust.config, CodexTrust.pending, CodexTrust.set_busy, CodexTrust.take_waiting, CodexTrust.wait, Start, Start.n, Start.prompt, Told; core/root: App, App.machine, Cmd, Commands, Facts.codex; core/terms_io: Msg |
| `core::app::cli::codex_keys` | 0.00 | 0 | 7 | core/codex_trust: Answer; core/root: App, App.keys, Commands, Overlay, Pointed, Target; keys: Keymap.get |
| `core::app::cli::forks` | 0.00 | 0 | 11 | core/agent: Agent.cli, Agent.hold, Agent.view, Msg, Out; core/root: App, App.agent, App.cfg, App.state, Commands, Config.threads_key, Msg; core/terms_io: Msg, Out; core/transcript: Msg; setup: State.set_session |
| `core::app::cmd::own_text` | 0.00 | 0 | 1 | setup: Logs |
| `core::app::cmd::setting` | 0.00 | 0 | 1 | setup: UserConfig, UserConfig.highlight, UserConfig.music, UserConfig.sound, UserConfig.tips |
| `core::app::code_nav` | 0.00 | 0 | 27 | core/docs: Docs.files, Docs.writer, Msg; core/editor: Mode, Msg, Pass; core/lsp: Lsp.serves, Other, Want; core/nav: Focused, Landed, Landed.item, Landed.name, Msg, Nav.landed, Nav.update, Nav.waits, Out, Spot; core/root: App, App.docs, App.focus, App.keys, App.lsp, App.nav, App.overlays, Commands, Focus, NoLink, Overlay, Overlays.has, Place; keys: Keymap.act, Keymap.get, Pane; lsp: Answer, Kind, Place, Place.column, Place.line, Place.path, Symbol, Symbol.item, Symbol.name, Symbol.place |
| `core::app::code_nav::comments` | 0.00 | 0 | 20 | core/docs: Docs.files, Docs.writer, Msg; core/editor: Comments, Mode, Msg, Pass; core/lsp: Lsp.ready, Lsp.serves, Other, Want; core/nav: Msg, Nav.comments, Nav.update, Out, Seen; core/root: App, App.docs, App.lsp, App.nav, Commands; lsp: Answer; text: Region, Selection, Selection.anchor, Selection.head, Selection.rect, Selection.region |
| `core::app::code_nav::hover` | 0.00 | 0 | 27 | core/agent: Agent.cli; core/attention: Attention.focused; core/docs: Docs.files, Docs.writer; core/editor: Pass; core/lsp: Want; core/nav: Here, Msg, Name, Name.line, Nav.hover, Nav.update, Out, Shown, Spot; core/root: App, App.agent, App.attention, App.docs, App.focus, App.nav, App.now, App.overlays, App.pointer, Commands, Focus, Msg, Overlays.top, Pointed, Pointed.under, Pointer.sel, Pointer.update, Target; core/shared: At.instant; keys: Pane; lsp: Answer, Kind; text: Region |
| `core::app::code_nav::hover::lay` | 0.00 | 0 | 1 | text: Row |
| `core::app::code_nav::occurrences` | 0.00 | 0 | 21 | core/agent: Agent.cli; core/docs: Docs.files, Docs.writer; core/editor: Mode, Pass; core/lsp: Want; core/nav: At, Msg, Nav.occ, Nav.update, Out; core/root: App, App.agent, App.docs, App.focus, App.nav, App.now, App.overlays, Commands, Focus, Overlays.top, RowSpan; core/shared: At.instant; lsp: Access, Answer, Kind, Occurrence, Occurrence.access |
| `core::app::code_nav::search` | 0.00 | 0 | 18 | core/agent: Agent.cli; core/docs: Docs.files, Msg; core/lsp: Other, Want; core/root: App, App.agent, App.docs, App.find_back, App.focus, App.overlays, App.state, Ask, Ask.deps, Ask.from, Ask.query, Commands, Focus, Msg, Overlay, Overlays.has, Symbols; lsp: Answer, Kind, Place, Place.text, Symbol; setup: State.session |
| `core::app::commands` | 0.00 | 0 | 1 | core/root: Cmd |
| `core::app::conflict` | 0.00 | 0 | 20 | agent: Question; core/agent: Agent.link; core/docs: Docs.conflicts, Docs.moves_refused, Docs.texts_in_no_file, Docs.writer, Docs.writes, Msg; core/editor: Mode; core/root: App, App.agent, App.docs, App.keys, App.now, App.quit, App.status, Cmd, Commands, FileOp, Found, Light, Msg, Pointed, Side, Target; core/shared: At.local; core/status: Status.flash; docs: Stamp; keys: Keymap.get |
| `core::app::count` | 0.00 | 0 | 15 | core/agent: Agent.threads; core/docs: Docs.files, Docs.writer; core/editor: Mode; core/root: App, App.agent, App.docs, App.now, App.overlays, App.responsiveness, Cmd, Commands, Commands.root, Overlay, Overlays.has; core/shared: At.instant, At.local; keys: Pane; responsiveness: Responsiveness.drawn, Responsiveness.end, Responsiveness.framed, Responsiveness.frames, Responsiveness.input, Responsiveness.ran, Responsiveness.take, Stamp, Work; telemetry: Trigger; text: Region |
| `core::app::cursor_map` | 0.00 | 0 | 10 | core/docs: Docs.writer, Msg; core/editor: Flags, LineRows, Msg, Pass, Texts; core/root: App, App.docs, Commands |
| `core::app::date_keys` | 0.00 | 0 | 12 | core/chat_input: Msg, Out; core/docs: Msg, Out; core/editor: Msg, Out; core/root: App, App.keys, App.now, Commands; core/shared: At.instant; keys: Keymap.get, Pane; text: DateKey |
| `core::app::decor_ask` | 0.00 | 0 | 10 | core/agent: Agent.threads, Agent.view; core/docs: Docs.files, Docs.writer; core/editor: Mode, Pass; core/root: App, App.agent, App.docs, App.focus, App.now, App.screen, Base, Cmd, Commands, Focus; text: Highlight |
| `core::app::delta_ask` | 0.00 | 0 | 10 | core/docs: Docs.files, Docs.work, Docs.writer, Msg; core/editor: Mode, Pass; core/root: App, App.docs, Cmd, Commands, Focus, Msg; text: DiffAsk |
| `core::app::docs_calls` | 0.00 | 0 | 9 | core/docs: Docs.update, Msg, Out; core/root: App, App.docs, Commands, Commands.files, Effect, Msg, Out |
| `core::app::effect` | 0.00 | 0 | 7 | core/root: Changed, FileOp, Place, Refusal, Task; core/shared: Ticket; text: Shared |
| `core::app::events` | 0.00 | 0 | 24 | agent: Event; core/agent: Agent.sides, Agent.threads, Agent.update, Msg, Out; core/board_link: Msg; core/chat_input: Msg, Out; core/docs: Docs.writer, Msg; core/editor: Msg; core/hold: Msg; core/jobs: Msg, Out; core/root: App, App.agent, App.cfg, App.docs, App.now, App.state, Cmd, Commands, Commands.link, Commands.terms, Config.root, Config.threads_key, Msg; core/shared: At.instant, Item, ToolUse; core/transcript: Msg, Out; setup: State.session, State.set_session |
| `core::app::field_keys` | 0.00 | 0 | 21 | core/docs: Docs.files, Docs.writer, Msg, Out; core/editor: Mode, Msg; core/root: App, App.docs, App.held, App.keys, App.now, App.pointer, Ask, Cmd, Commands, Held.update, Msg, Overlay, Panel, PasteInto, Pointer.last_copy, Told; core/shared: At.instant; keys: Keymap.get, Pane; text: Typed |
| `core::app::files` | 0.00 | 0 | 38 | core/agent: Msg; core/docs: Docs.files, Docs.load_from_before, Docs.update, Docs.writer, Docs.writes, Msg, Out; core/editor: Mode, Msg, Out, Pass; core/hold: Msg; core/jobs: Msg; core/picker: Msg; core/recaps: Msg; core/root: App, App.cfg, App.docs, App.focus, App.now, App.overlays, App.quit, App.state, Cmd, Commands, Config.root, Effect, Focus, Msg, Out, Overlay, Overlays.has, Place; core/shared: At.instant, At.local, Ticket; core/tips: Msg; docs: Look, Note, Seen, Seen.backups, StructureNow; setup: State.session, State.tree, State.tree_all, State.tree_view; text: Shared |
| `core::app::files_apply` | 0.00 | 0 | 26 | core/agent: Msg; core/docs: Docs.as_now, Docs.files, Docs.held_after, Docs.logs, Docs.moves_into, Docs.moves_under, Docs.tree_moves_under, Docs.update, Follow, Msg, Out; core/editor: Out; core/root: App, App.cfg, App.docs, App.focus, App.keys, App.now, App.quit, App.state, BaseHash, Cmd, Commands, Commands.files, Config.root, Effect, FileOp, Focus, LogsMsg, Msg, Own, OwnText, Refusal; core/shared: At.local; core/titles: Msg; core/transcript: Msg; keys: Keymap.get; setup: State.files, State.forget_note, State.move_note, State.moves, State.recent |
| `core::app::files_open` | 0.00 | 0 | 23 | core/agent: Msg; core/chat_input: Msg; core/docs: Docs.files, Docs.writer, Msg; core/editor: Mode, Msg, Pass, TextPlace; core/root: App, App.docs, App.now, Cmd, Commands, Commands.files, Effect, Msg, Place, StepOutput, StepOutput.lines, Visible, Wrap; core/shared: At.instant; docs: Note; text: Kept |
| `core::app::files_state` | 0.00 | 0 | 42 | core/root: Changed, Cmd, Effect, FieldAt, FileOp, FilePrompt, FilterKey, Find, Find.update, Msg, Msg.at, Msg.what, Opening, Out, Peek, Peek.note, Peek.on, Peek.update, Picked, Place, Refusal, Task, TreeAct, Watch, Watch.again, Watch.busy, Watch.seen, Watch.take_again, WorktreeUi, WorktreeUi.confirm, WorktreeUi.recap_check, Wrap; core/shared: At, Latest, Latest.edit, Latest.is_waiting, Latest.resolve, Latest.start, Latest.value, Latest.waiting, Ticket; docs: ChangeKind, Kind, Note, Note.path, Row, Scan, Scanned, Seen, Seen.absent, Seen.backups, Seen.branches, Seen.git, Seen.notes, Seen.number, Seen.open, Seen.prompt, Seen.repo, Seen.stamps, Seen.structure, Seen.worktrees, Store, Store.dir, Store.rel, Store.root, Structure, StructureNow, StructureNow.issues, StructureNow.seen, StructureNow.structure, Tree, Tree.change, Tree.collapse_all, Tree.deleted, Tree.expand_all, Tree.files, Tree.find, Tree.find_regex, Tree.hint_until, Tree.main_checkout, Tree.moved_here, Tree.next_view, Tree.notes, Tree.notes_view, Tree.reveal, Tree.root, Tree.rows, Tree.scan, Tree.scan_in, Tree.scan_wait, Tree.scanned, Tree.scroll, Tree.sel, Tree.set_base, Tree.set_own_moves, Tree.settle, Tree.stale, Tree.stale_at, Tree.structure, Tree.toggle, Tree.view, Tree.watched, Tree.worktree, View, View.is_worktree, View.name; text: Field, Shared, Typed |
| `core::app::files_state::disk` | 0.00 | 0 | 1 | docs: Stamp |
| `core::app::files_state::file_prompt` | 0.00 | 0 | 2 | text: Field |
| `core::app::files_state::files_msg` | 0.00 | 0 | 11 | core/root: FileOp, Msg, Place, Refusal, TreeAct, Wrap; core/shared: Ticket; docs: Note, Seen, StructureNow; text: Shared |
| `core::app::files_state::find_part` | 0.00 | 0 | 4 | core/root: Files, Files.find, Find.update, Msg, Out |
| `core::app::files_state::opening` | 0.00 | 0 | 1 | core/root: Wrap |
| `core::app::files_state::tree_keys` | 0.00 | 0 | 1 | core/root: TreeAct |
| `core::app::find` | 0.00 | 0 | 37 | core/agent: Agent.cli, Msg; core/docs: Docs.files, Docs.writer, Msg; core/editor: Mode, Msg, Pass; core/hold: Msg; core/lsp: Want; core/picker: Msg, ThemePicker.open; core/root: App, App.agent, App.cfg, App.docs, App.find_back, App.focus, App.keys, App.now, App.overlays, App.picker, App.pointer, App.state, Cmd, Commands, Config.agent_env, Config.root, Config.user_config, FindMode, Focus, Msg, Out, Overlay, Overlays.has, Overlays.update, Place, Pointer.scroll_step, Pointer.update, Symbols, Task; core/shared: At.instant, At.local; core/terms_io: Msg; docs: FindRules; keys: Keymap.get; setup: AgentEnv.sources, Opened, State.recent, UserConfig, UserConfig.find |
| `core::app::find::find_list::dir` | 0.00 | 0 | 5 | core/docs: Docs.files; core/root: App, App.docs, FindMode, Row, Rows |
| `core::app::find::model::find_msg` | 0.00 | 0 | 13 | core/root: Ask, FindCmd, FindItem, Symbols; core/shared: Ticket; docs: FindRules, Note, Out; lsp: Symbol; setup: Sources; text: Kept, Typed |
| `core::app::fit` | 0.00 | 0 | 26 | core/agent: Msg; core/docs: Docs.update, Docs.writer, Msg; core/editor: Geometry, Mode, Msg, Pass; core/root: App, App.docs, App.focus, App.overlays, App.rekey, App.screen, App.side, App.sized, App.state, Commands, Focus, Msg, Overlays.top, Overlays.update, Rekey.update, ScreenLayout, Target, WritePlan; core/shared: At; core/side: Msg, SidePanels.update; core/terms_io: Msg; setup: State.tree; text: Decor |
| `core::app::fit::model` | 0.00 | 0 | 13 | core/docs: Docs.files, Docs.writer, Msg; core/editor: Body, Change, Geometry, Msg, Pass, TextPlace; core/root: App, App.docs, App.machine, App.sized, Commands, Facts.plain_past; text: Mark |
| `core::app::fit::place` | 0.00 | 0 | 9 | core/docs: Docs.writer, Msg; core/editor: Column.get, Geometry, Geometry.code, Geometry.head, Geometry.kept, Geometry.key, Geometry.note, Geometry.rows, Geometry.text, Msg, Pass, TextPlace, TextPlace.anchor, TextPlace.cursor, TextPlace.in_head, TextPlace.lead; core/root: App, App.docs, Commands |
| `core::app::float` | 0.00 | 0 | 10 | core/docs: Docs.writer, Msg; core/editor: Mode, Msg; core/root: App, App.cfg, App.docs, App.keys, App.now, Commands, Config.notes_off; core/shared: At.local; keys: Keymap.get, Pane |
| `core::app::fonts` | 0.00 | 0 | 8 | core/root: App, App.font_tip, App.keys, Cmd, Commands, Commands.root, FontTip.installed, FontTip.update, Msg, Pointed, Target; keys: Keymap.get |
| `core::app::forks` | 0.00 | 0 | 21 | agent: Choice, DiffView; core/agent: Agent.cli, Agent.link, Agent.sides, Msg; core/chat_input: Msg, Out, Question, Question.shown, Question.text; core/root: App, App.agent, App.cfg, App.state, Cmd, Commands, Config.root, Config.threads_key, ForkAsk, ForkEdit, ForkEdit.choices, ForkEdit.key, ForkEdit.request, Msg, Then, Told; core/shared: Item; core/side_chats: Msg, Out; core/transcript: Msg; setup: State.fork_numbers, State.session, State.take_session, State.threads |
| `core::app::fresh` | 0.00 | 0 | 8 | core/agent: Msg; core/root: App, App.cfg, App.state, Commands, Config.threads_key, Msg; core/shared: Outgoing, Outgoing.question, Outgoing.text; core/transcript: Msg; setup: State.names, State.take_session |
| `core::app::held` | 0.00 | 0 | 5 | core/root: App, App.held, App.now, Ask, Commands, Commands.root, Held.update, Held.waits, Told |
| `core::app::hold` | 0.00 | 0 | 8 | core/agent: Agent.hold, Msg; core/hold: Msg; core/root: App, App.agent, App.keys, App.now, Commands; core/shared: At.instant; keys: Keymap.get, Keymap.key, Pane |
| `core::app::info` | 0.00 | 0 | 25 | core/agent: Agent.chat, Agent.cli, Agent.link, Agent.sides, Agent.view, Msg; core/base_pick: BasePick, BasePick.armed; core/chat_input: Composer, Msg; core/docs: Docs.files, Docs.writer; core/editor: Mode, Pass; core/picker: ThemePicker.index, ThemePicker.open; core/root: App, App.agent, App.base_pick, App.cfg, App.docs, App.identity, App.now, App.picker, App.red, App.side, App.sized, App.start_waits, App.state, App.status, App.width_default, Commands, Config.agent, Config.agent_env, Config.notes_dir, Config.notes_repo, Config.root, Msg, Theme; core/shared: At.instant; core/side: SidePanels; core/status: Msg, Status.update; docs: Note, View; session: Command; setup: AgentEnv.agents_error, Names, Profile, State.code_column, State.column, State.session |
| `core::app::input` | 0.00 | 0 | 35 | core/agent: Agent.cli, Agent.hold, Agent.view, Msg; core/chat_input: Msg, Out; core/docs: Docs.files, Docs.work, Docs.writer; core/editor: Mode, Pass; core/help: KeyHelp.update, Msg; core/jobs: Msg; core/key_seq: KeySeq.follows, KeySeq.update, Msg, Seq; core/music: Msg; core/picker: ThemePicker.open; core/recaps: Msg; core/root: App, App.agent, App.docs, App.focus, App.key_help, App.key_seq, App.keys, App.music, App.now, App.overlays, App.picker, App.pointer, App.state, App.tab_run, Commands, Focus, Msg, Overlay, Overlays.has, Overlays.update, Panel, Pointer.update, TabRun.update; core/shared: At.instant; core/terms_io: Msg; keys: Key, Keymap.act, Keymap.get, Keymap.get_or_plain, Pane; music: Music.asking; setup: State.session, State.tree |
| `core::app::input::overlay_keys` | 0.00 | 0 | 6 | core/root: App, App.keys, App.overlays, Commands, Overlay, Overlays.has, Overlays.update; keys: Keymap.act, Keymap.get, Pane |
| `core::app::jobs` | 0.00 | 0 | 2 | core/meta: Meta; core/titles: TitleJob |
| `core::app::jumps` | 0.00 | 0 | 12 | core/docs: Docs.files, Docs.writer; core/editor: Pass; core/root: App, App.cfg, App.docs, App.focus, Commands, Config.root, Focus, Place, Pointed, Target; core/tabs: Msg, Out; setup: LastDoc |
| `core::app::key_hints` | 0.00 | 0 | 12 | agent: Question; core/root: App, App.keys, App.rekey, Cmd, Commands, KeyTarget, KeyTarget.action, KeyTarget.pane, Msg, Rekey.float, Rekey.question, Rekey.update; keys: Key, KeySeq, Keymap, Pane; setup: Names |
| `core::app::lsp` | 0.00 | 0 | 24 | core/docs: Docs.files, Docs.writer; core/lsp: Held, Key, Lsp, Lsp.animates, Lsp.answer, Lsp.indexing, Lsp.indexing_of, Lsp.ready, Lsp.running, Lsp.shows, Lsp.state, Lsp.update, Lsp.wake_at, Lsp.wants_text, LspCmd, Msg, News, Other, Out, Seen, Shows, State, Want; core/root: App, App.cfg, App.docs, App.lsp, App.now, App.state, Cmd, Commands, Config.agent_env, Config.root, Sub; core/shared: At.instant; lsp: Answer, Cmd, Kind; setup: State.session, UserConfig, UserConfig.lsp |
| `core::app::modes` | 0.00 | 0 | 14 | core/docs: Docs.writer, Msg; core/editor: Mode; core/picker: Msg, Out, ThemePicker.update; core/root: App, App.docs, App.focus, App.font_tip, App.keys, App.picker, App.state, Commands, Focus, FontTip.list, Msg; docs: View; keys: Keymap.get; setup: State.theme, State.tree |
| `core::app::mouse` | 0.00 | 0 | 36 | core/agent: Agent.cli, Agent.hold, Msg; core/chat_input: ChipMove, Msg; core/docs: Docs.files, Docs.writer, Msg; core/editor: Mode, Msg, Pass; core/jobs: Msg; core/key_seq: KeySeq.update, Msg; core/picker: ThemePicker.open; core/recaps: Msg; core/root: App, App.agent, App.docs, App.focus, App.font_tip, App.key_seq, App.keys, App.now, App.overlays, App.picker, App.pointer, App.state, App.tab_run, Commands, Focus, FontTip.list, Msg, Overlay, Overlays.top, Overlays.update, Pointed, Pointed.kind, Pointed.mods, Pointed.moved, Pointer.grabbed, Pointer.scroll_step, Pointer.update, TabRun.update, Target; core/shared: At.instant; core/terms_io: Msg; keys: Pane; setup: State.widths; text: Region, Selection |
| `core::app::mouse::buttons` | 0.00 | 0 | 12 | core/agent: Msg; core/attention: Msg; core/background: Msg; core/music: Msg; core/root: App, App.now, Commands, Pointed, Target; core/shared: At.instant; core/terms_io: Msg; core/version: Msg; keys: Pane |
| `core::app::music` | 0.00 | 0 | 15 | core/attention: Attention.update, Msg; core/music: Msg, Out; core/root: App, App.attention, App.cfg, App.keys, App.music, Cmd, Commands, Commands.music, Config.agent_env, Pointed, Setting, Target; keys: Keymap.get, Pane; music: Music.config, Music.update; setup: AgentEnv.sources |
| `core::app::note_tabs::colors` | 0.00 | 0 | 15 | core/docs: Docs.all_tabs, Docs.files, Docs.tabs, Msg, Out; core/editor: Pass; core/root: App, App.cfg, App.docs, App.state, Cmd, Commands, Config.root, Task; core/tabs: Files, Msg, Out, Whose; setup: State.session |
| `core::app::questions` | 0.00 | 0 | 14 | agent: Question; core/agent: Agent.threads, Msg; core/chat_input: Msg, Out; core/root: App, App.agent, App.keys, App.now, Commands; core/shared: Ask, At.instant, Item; core/transcript: Choice, Msg, Thread; keys: Keymap.get |
| `core::app::read` | 0.00 | 0 | 24 | core/agent: Agent.view, Msg; core/docs: Docs.files, Docs.work, Docs.writer, Msg, Out; core/editor: Msg, Out, Pass; core/picker: Msg; core/root: App, App.agent, App.docs, App.now, App.pointer, App.state, Cmd, Commands, Msg, NoLink, Other, Pointer.update; core/shared: At.instant; core/version: Msg; keys: Pane; setup: State.show_recap |
| `core::app::read::large` | 0.00 | 0 | 11 | core/docs: Docs.files, Docs.large, Docs.large_view, Docs.writer, LargeEvent, Move, Msg, View; core/editor: Mode, Pass; core/root: App, App.docs, Commands, Msg; text: Shape |
| `core::app::rekey` | 0.00 | 0 | 23 | core/docs: Docs.writer; core/help: KeyHelp.update, Msg; core/root: App, App.cfg, App.docs, App.focus, App.key_help, App.keys, App.now, App.overlays, App.rekey, Choice, Cmd, Commands, Config.agent_env, FloatButton, KeyFloat, KeyTarget, KeysNow, Msg, Overlays.top, Pointed, Rekey.button, Rekey.config, Rekey.float, Rekey.update, Target; core/shared: At.instant; keys: Clash, Key, KeySeq, Keymap.keys_of, Keymap.legacy; setup: AgentEnv.sources |
| `core::app::selection` | 0.00 | 0 | 25 | core/agent: Agent.cli, Agent.threads, Agent.update, Agent.view, Msg; core/chat_input: Msg, Out; core/docs: Docs.files, Docs.writer, Msg, Out; core/editor: Mode, Msg, Out, Pass; core/picker: ThemePicker.open; core/root: App, App.agent, App.docs, App.focus, App.keys, App.now, App.picker, App.pointer, Cmd, Commands, Commands.clip, Focus, Msg, Pointed, Pointed.mods, Pointed.moved, Pointer.dragging, Pointer.released, Pointer.rows, Pointer.sel, Pointer.update; core/shared: At.instant; keys: Keymap.get, Pane; text: Region |
| `core::app::side_chat` | 0.00 | 0 | 21 | agent: Attachment; core/agent: Agent.link, Agent.sides, Agent.threads, Msg, Out; core/chat_input: Msg, Out, Question, Question.shown, Question.text; core/root: App, App.agent, App.cfg, App.focus, App.now, App.state, Commands, Config.threads_key, Focus, Msg; core/shared: At.instant, Item, Outgoing, Outgoing.question; core/side_chats: Msg, Out; core/transcript: Msg, Out; setup: State.session |
| `core::app::side_chat::keys` | 0.00 | 0 | 7 | core/agent: Agent.sides; core/chat_input: Question, Question.shown, Question.text; core/root: App, App.agent, App.focus, Commands, Focus, Then; core/side_chats: Msg |
| `core::app::side_info` | 0.00 | 0 | 3 | core/agent: Agent.sides; core/root: App, App.agent, App.state; setup: State.session |
| `core::app::spec` | 0.00 | 0 | 15 | core/agent: Agent.chat, Agent.cli, Agent.threads, Agent.view, Msg; core/chat_input: Msg; core/docs: Docs.files, Docs.writer, Msg; core/editor: Pass; core/root: App, App.agent, App.cfg, App.docs, App.keys, App.state, Commands, Config.offline, Config.threads_key, Msg; core/terms_io: Msg; core/titles: Msg; keys: Keymap.key, Pane; setup: State.session |
| `core::app::step` | 0.00 | 0 | 35 | core/agent: Msg; core/background: Msg; core/board_link: Msg; core/chat_input: Msg; core/docs: Msg; core/editor: Msg, Pass; core/music: Msg; core/root: App, App.held, App.keys, App.now, App.overlays, App.screen, App.side, App.sized, App.unfit, App.write_failed, Ask, Cmd, Commands, Held.update, Msg, Overlays.update, Own, Setting, Told, Why; core/shared: At, At.instant; core/side: Msg, SidePanels.update; core/tabs: Msg; core/terms_io: Msg; core/tips: Msg; core/version: Msg; core/watch_limit: Msg; keys: Keymap.legacy |
| `core::app::syntax_question` | 0.00 | 0 | 19 | core/agent: Agent.view; core/chat_input: Question; core/editor: Pass; core/root: App, App.agent, App.cfg, App.keys, App.now, App.syntaxes, Cmd, Commands, Config.agent_env, Config.offline, Config.root, Config.user_config, Find, Pointed, Setting, Target; core/shared: Ask, At.instant; core/syntax_ask: SyntaxAsk.asking, SyntaxAsk.due, SyntaxAsk.update, SyntaxMsg, SyntaxOut; keys: Keymap.get; setup: AgentEnv.sources, UserConfig, UserConfig.highlight |
| `core::app::tab` | 0.00 | 0 | 9 | core/agent: Msg; core/root: App, App.focus, App.now, App.tab_run, Commands, Focus, Msg, TabRun.from_transcript, TabRun.update; core/shared: At.instant; keys: Pane |
| `core::app::task` | 0.00 | 0 | 1 | core/docs: Part |
| `core::app::tasks` | 0.00 | 0 | 8 | core/docs: Docs.writer, Msg; core/editor: Mode, Msg, Pass; core/root: App, App.docs, App.now, Commands; core/shared: At.instant |
| `core::app::terminal` | 0.00 | 0 | 23 | core/agent: Agent.cli, Agent.threads, Agent.view, Msg; core/chat_input: Msg, Out; core/docs: Docs.writer, Msg; core/editor: Mode, Msg, Pass; core/picker: Msg, ThemePicker.open; core/root: App, App.agent, App.cfg, App.docs, App.focus, App.keys, App.picker, Cmd, Commands, Commands.terms, Config.offline, Config.root, Focus, Msg; core/terms_io: Msg, Out; keys: Keymap.get, Pane; session: Output, Output.done, Output.dropped, Output.exit |
| `core::app::terminal_mouse` | 0.00 | 0 | 14 | core/agent: Agent.cli, Msg; core/picker: ThemePicker.open; core/root: App, App.agent, App.focus, App.now, App.picker, App.pointer, Commands, Focus, Msg, Pointed, Pointed.kind, Pointed.mods, Pointed.moved, Pointer.scroll_step, Pointer.update, Under; core/shared: At.instant; core/terms_io: Msg; text: Region, Selection |
| `core::app::tips` | 0.00 | 0 | 14 | core/root: App, App.cfg, App.keys, App.music, App.tips, Cmd, Commands, Config.agent_env, Pointed, Setting, Target; core/tips: Msg, Out, Tips.update; keys: Keymap.get; music: Music.ask_pending, Music.asking, Music.state, State; setup: AgentEnv.sources |
| `core::app::transcript_keys` | 0.00 | 0 | 10 | core/agent: Msg, Out; core/chat_input: Msg; core/root: App, App.now, Commands, Msg, NoLink, Out, Refreeze; core/shared: At.instant |
| `core::app::transcript_mouse` | 0.00 | 0 | 7 | core/agent: Agent.view, Msg; core/root: App, App.agent, App.pointer, Commands, Msg, Pointer.at, Pointer.dragging, Pointer.moved, Pointer.rows, Pointer.sel, Pointer.update |
| `core::app::tree` | 0.00 | 0 | 20 | agent: Attachment; core/agent: Agent.view; core/docs: Docs.files, Msg, Out; core/root: App, App.agent, App.cfg, App.docs, App.focus, App.keys, App.now, App.state, Cmd, Commands, Config.root, FilterKey, Focus, Msg, Out, Picked, TreeAct; core/shared: At.instant; docs: View; keys: Keymap.get, Pane; setup: State.tree, State.tree_all, State.tree_view |
| `core::app::undo` | 0.00 | 0 | 18 | core/background: Msg; core/chat_input: Msg; core/docs: Docs.logs, Docs.writer, Msg, Out; core/editor: Msg, Out; core/root: AfterWrite, App, App.docs, App.keys, App.now, Cmd, Commands, Msg, Out, Pointed, Target; core/shared: At.instant, At.local; keys: Keymap.get, Keymap.key, Pane |
| `core::app::unhandled` | 0.00 | 0 | 4 | core/root: App, Cmd, Commands, Msg |
| `core::app::upgrade` | 0.00 | 0 | 5 | core/root: App, App.update, Commands; core/version: Msg, Out, Update.update |
| `core::app::version` | 0.00 | 0 | 19 | core/docs: Docs.all_tabs, Docs.files, Docs.logs, Docs.moves_from, Docs.update, Docs.writer, Msg; core/editor: Mode; core/root: App, App.cfg, App.docs, App.now, App.state, Cmd, Commands, Config.root, Config.threads_key, Effect, Msg, Other, Place, Why; core/shared: At.instant, At.local, At.today, Ticket; docs: Note, Source; setup: LastDoc, State.session, State.session_docs |
| `core::app::watch_limit` | 0.00 | 0 | 14 | core/agent: Agent.cli, Msg; core/root: App, App.agent, App.keys, App.now, App.watch_limit, Commands, Pointed, Target; core/shared: At.instant; core/terms_io: Msg; core/watch_limit: Answer, Ask, Msg, Out, WatchLimit.asking, WatchLimit.update; keys: Keymap.get |
| `core::app::work::work_msg` | 0.00 | 0 | 6 | core/root: Base, Diffed, Visit; core/shared: Ticket; docs: AtBase |
| `core::app::write` | 0.00 | 0 | 15 | core/docs: Docs.writer, Msg, Out; core/editor: Msg, Out; core/root: App, App.docs, App.focus, App.held, App.keys, App.machine, App.now, Ask, Cmd, Commands, Facts.dates, Focus, Held.update, PasteInto; core/shared: At.instant, At.today; keys: Keymap.get |
| `core::app::write_large` | 0.00 | 0 | 20 | core/docs: Docs.files, Docs.large, Docs.large_view, Edit, Large, LargeEvent, LargeMsg, Move, Msg, Saved, Sized, Step, Waiting, Waiting.file, Waiting.kept; core/root: App, App.docs, App.focus, App.now, App.quit, App.status, App.wakes, Commands, Focus, Found, Version, Versions, Wakes.large_edited; core/shared: At.instant; core/status: Status.flash |
| `core::app::writes::base` | 0.00 | 0 | 2 | text: Shared |
| `core::chat_input::composer::chip_view` | 0.00 | 0 | 2 | core/chat_input: ChipMove, RowStarts, RowStarts.kept, RowStarts.made |
| `core::chat_input::composer::chips` | 0.00 | 0 | 1 | core/shared: Chip |
| `core::chat_input::composer::slash` | 0.00 | 0 | 2 | agent: Command |
| `core::chat_input::composer_msg` | 0.00 | 0 | 8 | agent: Attachment, Command; core/chat_input: AtKey, Question; core/shared: Chip; setup: InputDraft; text: DateKey |
| `core::docs::backups` | 0.00 | 0 | 3 | core/docs: Docs, Out; core/root: Msg |
| `core::docs::large::answer` | 0.00 | 0 | 3 | text: Kind, Read, Read.bytes, Windows |
| `core::docs::large::editing` | 0.00 | 0 | 3 | core/docs: Written; text: Edits, Piece |
| `core::editor::edits` | 0.00 | 0 | 2 | core/editor: Out; text: Editor, Editor.anchor, Editor.col, Editor.dirty, Editor.lines, Editor.row |
| `core::editor::float` | 0.00 | 0 | 3 | core/editor: Document, Draft, Reader |
| `core::editor::geometry::column` | 0.00 | 0 | 2 | core/editor: Flags, Texts |
| `core::editor::geometry::make` | 0.00 | 0 | 4 | core/editor: Column.len, Column.range, Geometry, Geometry.code, Geometry.head, Geometry.note, Geometry.rows, Geometry.text; text: Kept, Remade, Remade.from, Remade.to |
| `core::editor::geometry::notes` | 0.00 | 0 | 2 | core/shared: Ticket; text: Annotation |
| `core::editor::reader` | 0.00 | 0 | 7 | core/editor: Flags, TextPlace, Texts; text: Dir, Range, SoftStop, SoftStop.step |
| `core::editor::reader::select` | 0.00 | 0 | 1 | core/editor: Texts |
| `core::editor::writer::notes` | 0.00 | 0 | 2 | core/shared: Latest, Ticket |
| `core::lsp::shows` | 0.00 | 0 | 1 | lsp: Language, Language.command |
| `core::lsp::sync` | 0.00 | 0 | 3 | core/lsp: Server, State, Want |
| `core::music` | 0.00 | 0 | 2 | music: Ask, Output |
| `core::transcript::cli` | 0.00 | 0 | 6 | agent: ToolState; core/shared: Item, ToolUse; core/transcript: Out, Threads; session: Message |
| `core::transcript::laid::follow` | 0.00 | 0 | 2 | core/shared: Item; core/transcript: Entry |
| `core::transcript::lay::chips` | 0.00 | 0 | 3 | text: Hue, Ink, Row |
| `core::transcript::lay::questions` | 0.00 | 0 | 4 | core/shared: Ask, Ask.at, Ask.cursor, Ask.done, Ask.picks, Ask.questions; text: Hue, Ink, Row |
| `core::transcript::lay::steps` | 0.00 | 0 | 6 | agent: ToolInfo.error, ToolInfo.exit, ToolInfo.input, ToolInfo.output, ToolInfo.place, ToolState, ToolState.ended; core/shared: ToolUse, ToolUse.info, ToolUse.kind, ToolUse.open, ToolUse.state, ToolUse.title; text: Hue, Ink, Row |
| `core::transcript::life` | 0.00 | 0 | 5 | core/shared: Item, Items; core/transcript: Msg, Out, Threads |
| `core::transcript::thread` | 0.00 | 0 | 5 | core/shared: Ask, Item, Items, Items.change_last, Items.last_question, Items.push, Outgoing; core/transcript: Laid, Laid.fit, Laid.follow, Laid.settle |
| `core::transcript::threads` | 0.00 | 0 | 4 | core/shared: Items; core/transcript: Msg, Out, Thread |
| `core::transcript::tools` | 0.00 | 0 | 7 | agent: ToolState; core/shared: Item, Items.change_last, ToolUse, ToolUse.id, ToolUse.info, ToolUse.kind, ToolUse.started, ToolUse.state, ToolUse.title; core/transcript: Out, Thread, Thread.items, Threads |
| `core::ui` | 0.00 | 0 | 13 | core/docs: Docs.writer; core/editor: Pass; core/root: App, App.docs, App.pointer, Base, Body, Focus, Frame, Frame.pane_rects, Frame.pass, Frame.regions, Frame.screen, Frame.view_height, Frame.visible, Overlay, Pointer.grabbed, Pointer.rows, Pointer.sel, Theme, Theme.acc2, Theme.bg, Theme.line; core/shared: At; text: Decor, Selection |
| `core::ui::back_button` | 0.00 | 0 | 7 | core/docs: Docs.writer; core/editor: Mode; core/root: App, App.docs, Focus, Frame, Frame.back_button, Frame.pane_rects, Frame.pass, Frame.regions, Theme, Theme.add, Theme.bg; text: Region |
| `core::ui::background` | 0.00 | 0 | 6 | core/background: Background.of, Background.open, Bg; core/root: App, App.bg, Frame, Frame.bg_buttons, Frame.bg_toggle, Theme, Theme.dim; core/shared: At |
| `core::ui::base_pick` | 0.00 | 0 | 5 | core/base_pick: Stage, Window; core/root: App, Frame, Frame.base_rows, Theme, Theme.acc, Theme.acc2, Theme.bg, Theme.dim, Theme.fg, Theme.panel, Theme.sel |
| `core::ui::chat` | 0.00 | 0 | 12 | core/agent: Agent.cli, Agent.threads, Agent.view; core/docs: Docs.files; core/editor: Pass; core/root: App, App.agent, App.docs, App.focus, App.keys, App.state, Focus, Frame, Frame.chip_rects, Frame.doc_line, Frame.input_rect, Frame.input_width, Frame.new_terminal_button, Frame.pass, Frame.regions, Frame.session_buttons, Frame.transcript_chips, Theme, Theme.acc, Theme.bg, Theme.dim, Theme.fg, Theme.panel, Theme.sel; core/shared: At; keys: Keymap.key, Pane; setup: State.session; text: Region |
| `core::ui::chip_view` | 0.00 | 0 | 6 | core/chat_input: ChipView; core/editor: Pass; core/root: App, Frame, Frame.chip_view_rect, Overlay, Theme, Theme.acc, Theme.acc2, Theme.bg, Theme.dim, Theme.fg, Theme.panel |
| `core::ui::cli` | 0.00 | 0 | 14 | core/agent: Agent.cli; core/attention: Attention.since; core/background: Background.of; core/root: App, App.agent, App.attention, App.bg, App.focus, App.keys, App.status, Focus, Frame, Frame.regions, Theme, Theme.acc, Theme.acc2, Theme.acc3, Theme.bg, Theme.dim, Theme.fg; core/shared: At, At.instant; core/status: Status.flash; keys: Keymap.first, Keymap.has_default_key, Keymap.hint, Keymap.key, Pane; session: State; text: Decor, Region |
| `core::ui::code_hover` | 0.00 | 0 | 6 | core/docs: Docs.writer; core/root: App, App.docs, Focus, Frame, Frame.hover, Frame.pane_rects, Frame.regions, Theme, Theme.acc2, Theme.fg, Theme.panel; text: Region |
| `core::ui::code_pane` | 0.00 | 0 | 1 | core/root: Theme, Theme.dim, Theme.fg |
| `core::ui::codex_trust` | 0.00 | 0 | 6 | core/codex_trust: Answer; core/root: App, App.keys, Ext.doc, Theme, Theme.dim, Theme.ext, Theme.fg, Theme.panel; keys: Keymap.key, Pane |
| `core::ui::field` | 0.00 | 0 | 2 | core/root: Theme, Theme.sel; text: Field |
| `core::ui::find` | 0.00 | 0 | 14 | core/docs: Docs.files; core/editor: Pass; core/root: App, App.docs, FindItem, FindItem.at, FindItem.path, FindItem.path_hits, FindItem.title, FindMode, Frame, Frame.find_deps, Frame.find_list, Frame.find_rows, Frame.pass, Overlay, ReadOf, Theme, Theme.acc, Theme.acc2, Theme.bg, Theme.dim, Theme.panel, Theme.sel; core/shared: At; docs: Order, Snippet, Snippet.hits, Snippet.text; keys: Pane; text: Decor |
| `core::ui::find_query` | 0.00 | 0 | 7 | core/docs: Docs.files; core/root: App, App.docs, FindMode, Frame, Frame.find_order, Frame.find_regex, Theme, Theme.acc, Theme.acc2, Theme.del, Theme.dim; docs: Order; keys: Pane |
| `core::ui::find_symbols` | 0.00 | 0 | 5 | core/docs: Docs.files; core/root: App, App.docs, FindMode, Theme, Theme.acc, Theme.dim, Theme.sel; lsp: Symbol, Symbol.container, Symbol.name |
| `core::ui::float` | 0.00 | 0 | 9 | core/docs: Docs.writer; core/editor: Pass; core/root: App, App.docs, App.keys, Focus, Frame, Frame.float, Frame.pass, ScreenLayout, ScreenLayout.area, Theme, Theme.bg, Theme.dim, Theme.line; keys: Keymap.first, Pane |
| `core::ui::frame` | 0.00 | 0 | 12 | core/codex_trust: Answer; core/editor: Pass; core/root: FloatButton, Focus, KeyTarget, Overlay, Target; core/shared: At; core/watch_limit: Answer; docs: View; text: Decor, Region |
| `core::ui::ink` | 0.00 | 0 | 2 | core/root: Theme; text: Row |
| `core::ui::layout` | 0.00 | 0 | 19 | core/agent: Agent.view; core/attention: Attention.blinks, Attention.sound; core/docs: Docs.files, Docs.work, Docs.writer; core/editor: Mode; core/picker: ThemePicker.open; core/root: App, App.agent, App.attention, App.cfg, App.docs, App.music, App.picker, App.state, App.update, Config.agent_env, Config.notes_dir, Ext.doc, Focus, Frame, Frame.music_button, Frame.pass, Frame.session_buttons, Frame.sound_button, Frame.upgrade_button, Theme, Theme.bg, Theme.dim, Theme.ext, Theme.fg; core/side: Class, Side; core/version: Update.latest; docs: Note, Note.created, Note.modified; music: Music.state, State; setup: AgentEnv.profile, State.tree, State.widths |
| `core::ui::paint` | 0.00 | 0 | 5 | core/root: App, App.keys, Frame, Theme, Theme.acc2, Theme.bg, Theme.del, Theme.fg; keys: Keymap.first, Pane |
| `core::ui::read` | 0.00 | 0 | 15 | core/agent: Agent.jobs; core/docs: Docs.files, Docs.work, Docs.writer; core/editor: Pass, Reader; core/root: App, App.agent, App.cfg, App.docs, App.focus, App.keys, App.state, Config.notes_dir, Focus, Frame, Frame.over_limit, Frame.pass, Frame.regions, Frame.spec_button, Frame.text_width, Frame.word_count, Frame.word_limit, ReadShown, Theme, Theme.acc, Theme.acc2, Theme.bg, Theme.dim, Theme.fg; docs: Note, Note.path; keys: Keymap.key, Pane; setup: State.files, State.show_recap; text: Region |
| `core::ui::read_large` | 0.00 | 0 | 8 | core/docs: Docs.large, Docs.large_view, Docs.writer, Row; core/editor: Mode; core/root: App, App.docs, App.focus, Focus, Frame, Frame.regions, Theme, Theme.del, Theme.dim; text: Region |
| `core::ui::rekey` | 0.00 | 0 | 11 | core/root: App, App.keys, App.rekey, Choice, FloatButton, Frame, Frame.float_buttons, KeyFloat, KeyTarget, Rekey.button, Rekey.float, Theme, Theme.acc, Theme.acc2, Theme.bg, Theme.del, Theme.dim, Theme.fg, Theme.panel; keys: KeySeq, Keymap.keys_of, Pane |
| `core::ui::review` | 0.00 | 0 | 4 | core/agent: Agent.jobs; core/root: App, App.agent, Theme, Theme.bg, Theme.del, Theme.dim; docs: Note, Note.path |
| `core::ui::side_tabs` | 0.00 | 0 | 5 | core/agent: Agent.sides, Agent.threads; core/root: App, App.agent, Frame, Frame.side_tabs, Theme, Theme.acc, Theme.acc2, Theme.bg; core/shared: At |
| `core::ui::status` | 0.00 | 0 | 19 | core/agent: Agent.link, Agent.threads, Agent.view; core/docs: Docs.files, Docs.work, Docs.writer; core/editor: Mode; core/picker: ThemePicker.index, ThemePicker.open; core/root: App, App.agent, App.docs, App.focus, App.keys, App.overlays, App.picker, App.red, App.rekey, App.state, App.status, App.tips, FilePrompt, Focus, Frame, Frame.key_targets, Frame.over_limit, Frame.pass, Frame.word_count, Frame.word_limit, Overlay, Overlays.has, Rekey.button, Theme, Theme.acc, Theme.acc2, Theme.bg, Theme.del, Theme.dim, Theme.fg, Theme.panel, Theme.sel; core/shared: At, At.instant; core/status: Status.flash; core/tips: Tips.status; keys: Keymap.first, Keymap.key, Pane; setup: State.tree; text: Editor |
| `core::ui::status_seq` | 0.00 | 0 | 2 | core/root: App, Theme, Theme.acc2 |
| `core::ui::tab_row` | 0.00 | 0 | 6 | core/lsp: Shows; core/root: App, Focus, Frame, Frame.pane_rects, Frame.pass, Frame.tab_buttons, Theme, Theme.acc, Theme.acc2, Theme.bg, Theme.danger, Theme.dim, Theme.foreign; core/tabs: Whose |
| `core::ui::thread` | 0.00 | 0 | 9 | core/agent: Agent.threads, Agent.view; core/root: App, App.agent, App.focus, App.keys, Focus, Frame, Frame.play_buttons, Rows, Shown, Theme, Theme.acc2, Theme.bg; core/shared: At; text: Decor |
| `core::ui::thread_chips` | 0.00 | 0 | 1 | core/root: Theme |
| `core::ui::tips` | 0.00 | 0 | 4 | core/root: App, Ext.doc, Frame, Frame.tip_buttons, Theme, Theme.ext, Theme.panel |
| `core::ui::tree_strip` | 0.00 | 0 | 5 | core/docs: Docs.files; core/root: App, App.docs, Frame, Frame.view_buttons, Theme, Theme.acc, Theme.acc2, Theme.bg, Theme.dim, Theme.panel; docs: View |
| `core::ui::watch_limit` | 0.00 | 0 | 6 | core/root: App, App.keys, Ext.doc, Theme, Theme.dim, Theme.ext, Theme.panel; core/watch_limit: Answer; keys: Keymap.key, Pane |
| `core::work` | 0.00 | 0 | 31 | core/agent: Msg; core/chat_input: Msg; core/docs: Docs.files, Docs.work, Docs.writer, Msg; core/editor: Mode, Pass; core/jobs: Msg; core/recaps: Msg; core/root: App, App.cfg, App.docs, App.focus, App.now, App.overlays, App.state, Base, Cmd, Commands, Config.root, Focus, Msg, Out, Overlay, Overlays.has, Overlays.over, Task, Visit, Visit.edited, Visit.interactions, Visit.path, Why; core/shared: At.local, Ticket; docs: AtBase, BaseSaid, Rev, Source; setup: Snapshot, State.file, State.files; text: DeltaText |
| `core::work::image_names` | 0.00 | 0 | 8 | agent: Cmd, Event; core/agent: Agent.link, Msg; core/images: Msg; core/root: App, App.agent, Commands, Msg |
| `core::work::meta` | 0.00 | 0 | 13 | agent: Cmd; core/agent: Msg; core/docs: Docs.files, Docs.writer; core/jobs: Msg; core/meta: Meta, Msg, Out; core/root: App, App.cfg, App.docs, App.now, Commands, Config.offline, Config.root, Msg, RecapJob, RecapJob.buf, RecapJob.failed, RecapJob.meta, RecapJob.rel; core/shared: At.local |
| `core::work::names` | 0.00 | 0 | 17 | agent: Cmd, Question; core/agent: Agent.link, Agent.names, Agent.threads, Msg; core/images: Msg; core/jobs: Msg; core/names: Msg, Out; core/root: App, App.agent, App.cfg, App.now, App.state, Commands, Config.threads_key, Msg, RecapJob; core/shared: At.instant; core/titles: TitleJob; core/transcript: Msg; setup: State.names, State.session, State.set_session |
| `core::work::recap` | 0.00 | 0 | 22 | agent: Cmd; core/agent: Agent.jobs, Agent.link, Agent.threads, Msg; core/docs: Docs.files, Docs.work, Msg; core/editor: Pass; core/jobs: Msg; core/meta: Msg; core/recaps: Msg, Out; core/reviews: Msg; core/root: App, App.agent, App.cfg, App.docs, App.now, App.state, Cmd, Commands, Config.offline, Config.root, Msg, RecapJob, RecapJob.auto, RecapJob.buf, RecapJob.failed, RecapJob.hash, RecapJob.meta, RecapJob.name, RecapJob.rel, RecapJob.review, RecapJob.text, RecapJob.title; core/shared: At.instant, At.local; docs: RecapInput, RecapInput.commit, RecapInput.head, RecapInput.rel, RecapInput.text; setup: Recap, State.file, State.files, State.show_recap |
| `core::work::review` | 0.00 | 0 | 18 | agent: Cmd; core/agent: Agent.jobs, Msg; core/docs: Docs.files, Docs.writer; core/editor: Mode, Pass; core/jobs: Msg; core/reviews: Msg, Out, Review; core/root: App, App.agent, App.cfg, App.docs, App.keys, App.now, Commands, Config.offline, Config.root, Msg, RecapJob; core/shared: At.instant; keys: Keymap.key, Pane |
| `core::work::title` | 0.00 | 0 | 17 | agent: Cmd, Question; core/agent: Agent.jobs, Agent.link, Agent.titles, Msg; core/docs: Docs.files, Docs.writer, Msg; core/editor: Msg; core/jobs: Msg; core/root: App, App.agent, App.cfg, App.docs, App.now, Commands, Config.offline, Msg, RecapJob; core/shared: At.local, At.today; core/titles: Msg, Out, TitleJob, TitleJob.old, TitleJob.opened |
| `docs::find_member` | 0.00 | 0 | 3 | docs: FindRules, Verdict; text: CodeKinds |
| `docs::search_lines` | 0.00 | 0 | 3 | docs: Group, Note, Snippet |
| `docs::tree::changes` | 0.00 | 0 | 2 | docs: ChangeKind |
| `docs::tree::sections` | 0.00 | 0 | 1 | docs: Entry |
| `docs::tree::shown` | 0.00 | 0 | 3 | docs: Row, Structure, View |
| `keys::actions` | 0.00 | 0 | 3 | keys: Action, Group, Pane |
| `keys::actions::later` | 0.00 | 0 | 1 | keys: Action |
| `mcp` | 0.00 | 0 | 2 | board: Ctx, Journal |
| `music::output` | 0.00 | 0 | 2 | music: Control, Synth |
| `music::synth::drums` | 0.00 | 0 | 10 | music: Env, Env.active, Env.busy, Env.hit, Env.tick, Osc, Osc.set, Osc.step, Rng, Svf, Svf.clear, Svf.tick, Voice |
| `music::synth::piano` | 0.00 | 0 | 14 | music: Env, Env.active, Env.busy, Env.start, Env.tick, Osc, Osc.step, Rng, Svf, Svf.tick, Svf.tune, Voice |
| `procs::linux` | 0.00 | 0 | 1 | procs: Proc |
| `procs::macos` | 0.00 | 0 | 1 | procs: Proc |
| `runtime` | 0.00 | 0 | 2 | core/root: Machine; text: DateFormat |
| `runtime::clock` | 0.00 | 0 | 1 | core/shared: At |
| `runtime::disk_look` | 0.00 | 0 | 3 | docs: Look, Look.branches, Look.exist, Look.notes, Look.number, Look.open, Look.root, Look.sessions, Look.stamp, Seen, Stamp |
| `runtime::driver` | 0.00 | 0 | 33 | agent: Event; core/agent: Msg; core/background: Background.list; core/chat_input: Msg, Out; core/docs: Msg; core/editor: Msg; core/root: App, App.bg, App.quit, App.screen, Cmd, Commands, Config, Config.agent_env, Config.root, Config.user_config, Machine, Msg, Sub, Target; core/shared: At, At.instant; core/terms_io: Msg, TermCmd; core/transcript: Msg; runtime: BoardEye, BoardEye.look, Context, Context.clone, Context.decor, Context.opener, Mouse.message, Mouse.place_of, Mouse.show, PtySubs, PtySubs.sync, Screen, Services, Services.poll, Services.screens, Services.servers, Services.stop_agent, Services.take, Services.telemetry, Services.tell_terms, Services.term_news, Services.terminal_printed, Services.terminal_text, Services.wait, Terminal, Terminal.copied, Terminal.frame, Terminal.mouse, Terminal.take; setup: AgentEnv.sources; telemetry: Telemetry, Telemetry.finish; text: Decor |
| `runtime::driver::steps` | 0.00 | 0 | 3 | core/root: Cmd, Msg; runtime: Mouse |
| `runtime::driver_screen` | 0.00 | 0 | 7 | core/root: FloatButton, Focus, KeyTarget, Target; docs: View; runtime: Mouse, Mouse.place_of, Mouse.places; text: Region |
| `runtime::executor` | 0.00 | 0 | 21 | agent: AgentHandle, Event; core/root: Cmd, Msg, Sub; docs: Look, Seen; runtime: Aborts, Aborts.abort, Aborts.clone, Aborts.keep, AgentGate, Budget, Context, Context.decor, Context.locks, Lane, Lane.close, Lane.push, Lane.queued_writes, Minutes, Release, Services, Sources, Writer, Writer.expect, Writer.push, Writer.settle; telemetry: Telemetry; text: Decor, Highlight |
| `runtime::find::file` | 0.00 | 0 | 3 | docs: Ask, Hit, Snippet |
| `runtime::large_save` | 0.00 | 0 | 10 | atomic: Step; core/docs: Base, Draft, Saved, Sized, Waiting, Written; core/root: BaseHash; runtime: Over, Sum |
| `runtime::line_scan` | 0.00 | 0 | 1 | text: LineIndex |
| `runtime::link_resolve` | 0.00 | 0 | 4 | docs: Bases, Bases.dirs, Bases.doc, Bases.home, Bases.notes, Opening; text: Found, Target |
| `runtime::lsp_servers` | 0.00 | 0 | 14 | core/lsp: Key.checkout, Key.language, Looked, LspCmd, News, Run, Run.clone, Run.key, Wanted, Wanted.command, Wanted.limits, Wanted.options, Wanted.run; core/root: Msg, Sub; lsp: Cmd, Language, Start; runtime: Server |
| `runtime::perform_backup` | 0.00 | 0 | 11 | atomic: Locked; core/root: BaseHash, FileOp, Found, Msg, Reconcile, Refusal, Side, Version, Versions; runtime: Context, Context.locks |
| `runtime::perform_board` | 0.00 | 0 | 4 | board: How, Journal; core/board_link: BoardAsk, BoardNews |
| `runtime::perform_files` | 0.00 | 0 | 23 | atomic: Locked; core/root: BaseHash, Diffed, FileOp, LinkAsk, LinkAsk.dirs, LinkAsk.doc, LinkAsk.found, LinkAsk.notes, Msg, Refusal, Visible, Why, Wrap; core/shared: Ticket; docs: Bases, Opening, Source, Store; runtime: Context, Context.decor, Context.large, Context.locks, Context.placed, Over; text: Diff, DiffAsk, DiffAsk.key, DiffAsk.label, DiffAsk.new, DiffAsk.old, DiffAsk.path, DiffAsk.width, Filled, Highlight, Kept, Shared |
| `runtime::perform_forks` | 0.00 | 0 | 5 | core/codex_trust: Ask; core/root: ForkAsk, Msg, Told; setup: Answers |
| `runtime::range_read` | 0.00 | 0 | 6 | core/docs: Check, Check.block, Check.first, Check.stamp, Check.sums, Failure, LargeCmd, LargeMsg, Stamp, Stamp.file, Stamp.len; runtime: Sum |
| `runtime::services` | 0.00 | 0 | 16 | agent: AgentHandle, Event; core/lsp: LspCmd; core/root: Cmd, FindCmd, Msg, Sub; core/terms_io: TermCmd; music: Player, Player.ask; runtime: Ptys, Servers, Servers.finish, Servers.send, Servers.sync, Settings, Worker; session: Resume, Sessions, Sessions.finish, Sessions.news, Sessions.notify, Sessions.open, Sessions.open_shell, Sessions.paste, Sessions.printed, Sessions.put, Sessions.screens, Sessions.scroll, Sessions.size, Sessions.stop_all, Sessions.tell, Sessions.text, Sessions.watch, Sessions.write; telemetry: Telemetry, Telemetry.finish_until, Telemetry.record, Telemetry.tick |
| `runtime::syntax_watch` | 0.00 | 0 | 1 | core/root: Msg |
| `runtime::tab_whose` | 0.00 | 0 | 5 | core/root: Msg; core/shared: Ticket; core/tabs: Facts, Files, Files.checkout, Files.tabs, Nested |
| `runtime::terminal` | 0.00 | 0 | 16 | core/root: App, App.quit, Cmd, Commands, Msg; core/shared: At; runtime: Executor, Exit, Hold, Input, Input.event, Input.read, Mouse, Redraw, Restore, Screen, Start, Start.first, Start.given_up, Start.music, Writes, Written |
| `runtime::terminal::caret` | 0.00 | 0 | 1 | core/root: Caret, Caret.block, Caret.color |
| `runtime::terminal::effects` | 0.00 | 0 | 3 | core/root: Cmd; runtime: Bytes, Executor |
| `runtime::terminal::modes` | 0.00 | 0 | 2 | core/root: App, Caret |
| `runtime::terminal::panic` | 0.00 | 0 | 2 | runtime: Shared |
| `runtime::tree_git` | 0.00 | 0 | 9 | docs: Change, ChangeKind, Made, Scan, Scanned, Want; runtime: Link, Walk, Walked |
| `runtime::tree_git_base` | 0.00 | 0 | 3 | docs: Answer, Ask, Found |
| `session::hooks` | 0.00 | 0 | 1 | session: State |
| `session::screen` | 0.00 | 0 | 1 | session: Replies |
| `session::transcript` | 0.00 | 0 | 3 | session: Message, Stamp, Stamp.changed |
| `setup::config::change` | 0.00 | 0 | 2 | setup: Recipes, UserConfig |
| `setup::config::consent_ask` | 0.00 | 0 | 5 | setup: Answer, Origin, Owner, Owner.config, Owner.locks, Owner.user, RepoFile, RepoFile.allowed, RepoFile.home, RepoFile.root, Terminal, Terminal.input, Terminal.out |
| `setup::config::file_choice` | 0.00 | 0 | 2 | setup: Sources, Sources.profile, UserConfig |
| `setup::config::keys_write` | 0.00 | 0 | 4 | keys: KeySeq, KeySpec, Pane; setup: UserConfig |
| `setup::config::lsp_choice` | 0.00 | 0 | 3 | lsp: Choice, Entry, Entry.off, Entry.on, Language |
| `setup::config::lsp_write` | 0.00 | 0 | 3 | lsp: Entry, Entry.off, Entry.on; setup: Sources, UserConfig |
| `setup::config::models` | 0.00 | 0 | 1 | setup: Kind |
| `setup::config::paths` | 0.00 | 0 | 1 | setup: UserConfig |
| `setup::doctor::agent_checks` | 0.00 | 0 | 7 | agent: Cmd, Event; keys: Pane; setup: AgentEnv.untrusted, Out, Paths, Paths.env, Paths.root, Source |
| `setup::doctor::notes` | 0.00 | 0 | 6 | setup: Location, Out, Paths, Paths.repo_notes, Paths.root, State, SyncLock, UserConfig |
| `setup::doctor::off` | 0.00 | 0 | 5 | setup: AgentEnv.agents_error, AgentEnv.off, Answers, Out, Out.origin, Out.problem, Paths, Paths.agents_off, Paths.env, Terminal |
| `setup::doctor::release` | 0.00 | 0 | 2 | setup: Build, Out |
| `setup::doctor::setup` | 0.00 | 0 | 5 | setup: AgentEnv.clone, AgentEnv.sources, AgentEnv.vars, Out, Out.color, Paths, Paths.env, Paths.locks, Paths.repo_notes, Paths.root, Paths.settings, Place, UserConfig, UserConfig.agent, UserConfig.notes, UserConfig.system_ca |
| `setup::doctor::upgrade` | 0.00 | 0 | 2 | setup: Build, Out, Out.stdout |
| `setup::fonts::catalog` | 0.00 | 0 | 3 | setup: Font, Origin, Part |
| `setup::logs::shared_docs` | 0.00 | 0 | 1 | setup: DocLog |
| `setup::sync::conflict` | 0.00 | 0 | 2 | setup: Stage, State |
| `setup::sync::pull` | 0.00 | 0 | 2 | setup: Stage, State |
| `tea_demo::core::app::keys` | 0.00 | 0 | 11 | tea_demo: Action, Choice, Cmd, Keymap.action, Keymap.hint, Layout, Model, Model.keymap, Model.overlays, Msg, Overlay, Panel |
| `tea_demo::core::app::links` | 0.00 | 0 | 18 | tea_demo: Board.update, Choice, Cmd, ConflictDialog, Disk, Model, Model.board, Model.overlays, Model.size, Model.status, Model.store, Msg, Notice, Out, Overlay, Saved, StatusBar.update, Store.update |
| `tea_demo::core::app::test_model` | 0.00 | 0 | 17 | tea_demo: Action, Binding, Chord, Cmd, Config, FileText, Hash, Keymap, Model, Msg, Panel, Stored, TileId |
| `tea_demo::core::app::view` | 0.00 | 0 | 14 | tea_demo: Action, Board.is_seeding, Board.seed, Labels, Layer, Layout, Line, Model, Model.backup, Model.board, Model.overlays, Model.size, Model.status, Model.store, Msg, Overlay, Panel, SaveState, State, Store.is_saving, Store.state, Ui |
| `tea_demo::core::board::test_board` | 0.00 | 0 | 6 | tea_demo: Hue, Saved, Saved.seed, Saved.tiles, Seed, Snapshot, Tile, TileId |
| `tea_demo::core::board::tile::view` | 0.00 | 0 | 4 | tea_demo: Hue.0, Msg, Tile, Tile.area, Tile.hue, Ui, Ui.buffer |
| `tea_demo::core::board::view` | 0.00 | 0 | 4 | tea_demo: Areas, Areas.button, Areas.field, Board, Msg, Ui, Ui.buffer |
| `tea_demo::core::store::update` | 0.00 | 0 | 1 | tea_demo: Out |
| `tea_demo::runtime::executor` | 0.00 | 0 | 20 | tea_demo: Cmd, Disk, Event, FileText, Msg, Resolution, Save, Save.base, Save.text, Seed, Taken, Ticket, Written |
| `tea_demo::runtime::hit_map` | 0.00 | 0 | 2 | tea_demo: Hit, Msg |
| `tea_demo::runtime::input` | 0.00 | 0 | 2 | tea_demo: Event, Input |
| `tea_demo::runtime::keys` | 0.00 | 0 | 5 | tea_demo: Action, Binding, Chord, Keymap, Panel |
| `tea_demo::runtime::sources` | 0.00 | 0 | 9 | tea_demo: Event, Msg, Sub, Watch |
| `testing` | 0.00 | 0 | 1 | core/shared: At |
| `text::code` | 0.00 | 0 | 7 | core/root: Theme; text: Hue, Ink, Kind, Rendered, Row, Tone |
| `text::decor::paint` | 0.00 | 0 | 5 | text: Decor, Kept, Kind, Mark, Row |
| `text::decor::text` | 0.00 | 0 | 2 | text: Mark |
| `text::edit` | 0.00 | 0 | 2 | text: DateKey, Editor, Editor.date |
| `text::editor::history` | 0.00 | 0 | 5 | text: Known, Loglet, Mark, Op, Shared |
| `text::markdown::code` | 0.00 | 0 | 4 | text: Fence, Mark, Parse, Parse.doc, Rendered |
| `text::markdown::doc_comment` | 0.00 | 0 | 9 | text: Fence, Hue, Ink, Mark, Md, Parse, Parse.doc, Rendered, Rendered.code, Rendered.lines, Rendered.rows, Rendered.starts, Renderer, Row |
| `text::markdown::kept::lines` | 0.00 | 0 | 1 | text: Mark |
| `text::markdown::kept::live` | 0.00 | 0 | 1 | text: Rendered, Rendered.lines |
| `text::markdown::kept::tags` | 0.00 | 0 | 1 | text: Mark |
| `text::markdown::kept::walk` | 0.00 | 0 | 4 | text: Block, BlockTags, Mark, Parse |
| `text::markdown::kept::words` | 0.00 | 0 | 2 | text: Parse |
| `text::markdown::starts` | 0.00 | 0 | 3 | text: Mark, Renderer, Renderer.code_rows, Renderer.front_rows, Renderer.out, Renderer.width, ToSource |
| `text::markdown::table_dash` | 0.00 | 0 | 5 | text: Cell, Finder, Model, Part, Source |
| `text::markdown::table_draw` | 0.00 | 0 | 11 | text: Cell, Cell.blocks, Cell.col, Cell.cols, Cell.row, Cell.text, Hue, Ink, Model, Model.align, Model.bands, Model.caption, Model.cells, Model.cols, Model.head, Model.parts, Part, Row |
| `text::markdown::table_line` | 0.00 | 0 | 2 | text: Finder, Part |
| `text::markdown::themed` | 0.00 | 0 | 4 | core/root: Theme; text: Mark, Parse, Rendered |
| `text::windows::look` | 0.00 | 0 | 1 | text: Kind |
| `core::app::msg` | 0.02 | 1 | 41 | agent: Api, Event, Question; core/board_link: BoardNews; core/codex_trust: Told; core/docs: LargeMsg; core/editor: Annotated; core/lsp: News; core/root: Diffed, FileOp, Found, NoLink, Own, PasteInto, Pointed, Refusal, Saved, Setting, Told, Why; core/shared: Ticket; core/syntax_ask: SyntaxMsg; core/tabs: Facts, Files; docs: Answer, AtBase, Note, Opened, Opening, Out, RecapInput, Scanned, Seen, StructureNow; keys: Keymap; procs: Proc; session: News, Snap; text: Kept, Shared |
| `core::app` | 0.03 | 1 | 34 | core/agent: Agent; core/attention: Attention; core/background: Background; core/base_pick: BasePick; core/docs: Docs; core/help: KeyHelp; core/key_seq: KeySeq; core/lsp: Lsp; core/nav: Nav; core/picker: ThemePicker; core/root: Config, Facts, FontTip, Held, LinkWait, Overlays, Own, Pointer, Rekey, StepWait, TabRun, Wakes; core/shared: At; core/side: SidePanels; core/status: Status; core/syntax_ask: SyntaxAsk; core/tips: Tips; core/version: Update; core/watch_limit: WatchLimit; keys: Keymap; music: Music; responsiveness: Responsiveness; setup: State |
| `text::markdown::kept` | 0.03 | 1 | 33 | text: Annotation, BlockState, BlockTags, BlockView, Change, Change.held, Change.new_end, Change.old_end, Chunks, Chunks.hashes, Docs, Docs.lines, Docs.of, Docs.on, Docs.span, Docs.version, Light, Lines, Lines.len, Live, Mark, Notes, Notes.all, Notes.changed, Notes.of, Notes.on, Notes.put, Notes.rows, Offsets, Offsets.add_rows, Offsets.extend, Offsets.get, Offsets.last, Offsets.len, Offsets.range, Offsets.search, Offsets.shift_from, Offsets.splice, Offsets.truncate, Old, Old.next, Parse, Parse.clone, Parse.front, Parse.is_code, Parse.light, Pass, Pass.count, Pass.counted, Pass.dirty, Pass.kept, Pass.owned, Pass.remade, Pass.shift, Pass.since, Pass.skim, Pass.skim_row, Pass.stale, Pass.tail, Pass.walked, Pass.window, Place, Place.at, Place.fenced, Place.next, Remade, Remade.from, Remade.number, Remade.to, Row, Run, Run.first, Run.len, Since, Spare, Spare.put, Spare.take, Spare.trim, Spared, Spliced, Splits, Stop, Walk, Walk.at, Walk.fenced, Walk.line |
| `core::app::steps` | 0.03 | 1 | 29 | core/agent: Agent.cli, Agent.threads, Agent.view, Msg; core/chat_input: Msg; core/docs: Docs.files, Docs.writer; core/editor: Mode; core/root: App, App.agent, App.cfg, App.docs, App.focus, App.overlays, App.state, App.step_read, Cmd, Commands, Config.root, Focus, Msg, Overlay, Overlays.bottom_up, Place, Refreeze, StepMsg, StepOut, StepOutput, StepWait.update, Task, Why; core/shared: Item, Ticket, ToolUse; core/side: Side; core/transcript: Msg; docs: Source; setup: State.session, State.tree_view |
| `runtime::guard` | 0.04 | 1 | 28 | agent: Question; core/board_link: Again, BoardAsk, BoardNews; core/docs: LargeCmd; core/root: Cmd, Cmd.asks, Cmd.at, FileOp, Found, Msg, Own, PasteInto, Refusal, Saved, Setting, Why; core/shared: Ticket; docs: Ask, AtBase, BaseSaid, Opened, Scan, Scanned, StructureNow; runtime: Context; setup: State |
| `core::docs::large::owner` | 0.04 | 1 | 26 | core/docs: Check, Edit, Failure, LargeCmd, LargeMsg, Op, Part, Row, Saved, Scan, Stamp, Told, Writing; core/root: Cmd, Task; core/shared: Latest, Latest.cancel, Latest.edit, Latest.is_waiting, Latest.resolve, Latest.start, Latest.value, Ticket; text: Kind, Line, Read, Read.bytes, Read.kind, Refused, Shape, Shape.budget, Windows |
| `core::chat_input::composer` | 0.04 | 1 | 25 | agent: Attachment, Command; core/chat_input: AtKey, AtPick, ChipMove, ChipView, Msg, Out, Slash, Slash.commands, Slash.hits, Slash.open, Slash.sel, Tools, Tools.update; core/shared: Chip, Chip.attach, Chip.context, Chip.label, Latest, Latest.cancel, Latest.resolve, Latest.start, Ticket; docs: Opened; setup: DraftChip, InputDraft, InputDraft.about, InputDraft.chips, InputDraft.context, InputDraft.default, InputDraft.text, SavedChip, Sent, Sent.chips, Sent.text; text: Editor, Editor.clone, Editor.col, Editor.dirty, Editor.in_fence, Editor.is_empty, Editor.lines, Editor.move_to_end, Editor.opens_fence, Editor.row, Editor.take, Editor.text, Editor.type_str |
| `main` | 0.04 | 1 | 25 | board: Journal, Watch; core/root: App, Config, Config.agent_env, Config.notes_repo, Config.offline, Config.root, Config.user_config, Machine; music: Output; repo: Limits; runtime: Restore, Start; setup: AgentEnv, AgentEnv.off, AgentEnv.sources, Answers, Command, DoctorFlags, NotesRepo, Owner, Paths, Syncer, Terminal, UserConfig; telemetry: Telemetry |
| `core::app::find::model` | 0.04 | 1 | 24 | core/root: FindCmd, FindMode, FindMode.step_in, Msg, Out, PathMatch, Ranked, Ranked.lower, Ranked.paths, Ranked.text, Searched, Searched.ask, Searched.blank, Symbols, TextMatch; core/shared: Latest, Latest.resolve, Latest.start, Latest.value; docs: Ask, DirAsk, FindRules, FindRules.order, FindRules.page, Hit, Note, Order, Order.other, Out, Snippet; text: CodeKinds, Field, Field.set, Field.trim, Kept |
| `core::app::note_tabs` | 0.04 | 1 | 23 | core/agent: Agent.cli; core/docs: Docs.all_tabs, Docs.files, Docs.tabs, Docs.writer, Msg, Out; core/editor: Mode, Pass; core/picker: ThemePicker.open; core/root: App, App.agent, App.cfg, App.docs, App.focus, App.picker, App.state, Cmd, Commands, Config.root, Focus, Place, Pointed, Target, Why; core/tabs: Msg, Out, Tabs; docs: Source; setup: LastDoc, State, State.session, State.session_docs, State.session_tabs |
| `core::agent` | 0.05 | 3 | 62 | agent: Attachment, Cmd, Command, Question; core/board_link: BoardLink, BoardLink.update, Msg, Out; core/chat_input: Msg, Out; core/hold: Hold, Msg, Out; core/images: Out; core/jobs: Jobs, Jobs.update, Msg, Out; core/names: Msg, Names, Names.update, Out; core/root: AgentLink, AgentLink.name_model, AgentLink.update, ChatPane, ChatPane.update, ChatView, Cmd, Msg, Out; core/side_chats: Msg, Out, SideChats, SideChats.update; core/terms_io: Msg, Out, Terminals, Terminals.choose, Terminals.slot_of_fork, Terminals.zendo_id; core/titles: Msg, Out, Titles, Titles.update; core/transcript: Msg, Out, Threads |
| `core::docs::loads` | 0.05 | 1 | 20 | core/docs: Docs, Docs.files, Docs.load_before, Docs.moving, Docs.writer, Docs.writes, Moves.from, Moves.held_over, Moves.hold, Moves.last_name, Moves.sent_source, Moves.source_of, Moves.to, Out; core/editor: Msg; core/root: Cmd, Effect, Files.current, Files.notes, Files.shared_body_of, Files.update, Files.waiting_load, Msg, Out, Task, Writes.new_again, Writes.unsaved, Writes.update; core/shared: Ticket; docs: Note; text: Shared |
| `core::ui::overlays` | 0.05 | 1 | 20 | core/docs: Docs.writer; core/editor: Pass; core/help: KeyHelp.file, KeyHelp.pane; core/picker: ThemePicker.index; core/root: App, App.docs, App.font_tip, App.key_help, App.keys, App.machine, App.overlays, App.picker, Ext.doc, Facts.version, Frame, Frame.codex_answers, Frame.conflict_answers, Frame.conflict_explain, Frame.external_answers, Frame.float, Frame.font_button, Frame.font_items, Frame.key_targets, Frame.layers, Frame.music_answers, Frame.recipe_answers, Frame.syntax_answers, Frame.watch_limit_answers, KeyTarget, Layer, Overlay, Overlays.over, ScreenLayout, ScreenLayout.float, ScreenLayout.layers, Theme, Theme.acc, Theme.acc2, Theme.dim, Theme.ext, Theme.fg, Theme.panel, Theme.sel; keys: Keymap.key, Pane |
| `core::app::wake` | 0.05 | 1 | 19 | core/agent: Agent.chat, Agent.cli, Agent.hold, Agent.link, Agent.threads, Agent.view, Msg; core/attention: Attention.blinking; core/background: Background.list; core/docs: Docs.files, Docs.writer; core/editor: Mode; core/root: App, App.agent, App.attention, App.bg, App.docs, App.held, App.now, App.quit, App.rekey, App.status, App.wakes, Ask, Commands, Held.until, Msg, Rekey.float, Told; core/shared: At.instant; core/status: Msg, Status.ends_at, Status.update; session: State |
| `core::editor::writer` | 0.05 | 1 | 19 | core/editor: Annotated, Annotated.annotations, Annotated.path, Annotated.ticket, Annotated.version, Asks, Asks.asked, Asks.latest, Change, Change.body, Change.path, Comments, Comments.path, Comments.version, Document, Float, Mode, Moved, Moved.keys, Pass, Reader, Reader.rekey, Reader.rows_moved, Reader.text_changed, Say, Seen; core/shared: Latest.cancel, Latest.is_waiting, Latest.resolve, Latest.start, Ticket; text: Editor, Editor.lines, Editor.version, Kept |
| `runtime::perform` | 0.05 | 1 | 19 | agent: Api; core/root: Cmd, FileOp, KeysNow, Msg, Own, PasteInto, Saved, Setting; core/syntax_ask: SyntaxMsg; runtime: Placed; setup: Logs, Recipes, Sources, State, System, UserConfig; text: Decor |
| `core::docs` | 0.05 | 3 | 56 | core/docs: Follow, LargeDocs, LargeDocs.event, LargeDocs.shown, LargeEvent, Loads, Loads.answered, Loads.asked, Loads.before, Loads.forget, Moves, Moves.0, Moves.2, Moves.answered, Moves.any, Moves.asked, Moves.from, Moves.goes_to, Moves.goes_under, Moves.held_after, Moves.held_writes, Moves.now, Moves.rebase, Moves.release, Moves.tree_move, Moves.tree_under, Moves.writes_after, Moves.writes_back, View; core/editor: Msg, Out, Writer, Writer.unsaved_of, Writer.written_docs; core/root: BaseHash, Cmd, Conflicts, Conflicts.holds, Conflicts.text_of_zendo, Conflicts.update, Effect, FileOp, Files, Files.body_of, Files.current, Files.text_of, Files.update, Files.waiting_load, LogsMsg, Msg, Out, Work, Work.update, Writes, Writes.held_paths, Writes.runs, Writes.text_of, Writes.update, Writes.waiting_paths, Writes.waits; core/tabs: Msg, Out, Tabs; setup: Logs, Tabs; text: Shared, Typed |
| `core::app::new` | 0.06 | 3 | 51 | agent: Api; core/agent: Agent, Agent.link, Msg; core/attention: Attention; core/background: Background; core/board_link: Msg; core/codex_trust: CodexTrust; core/docs: Docs, Docs.files, Docs.update, Msg; core/help: KeyHelp; core/jobs: Msg; core/key_seq: KeySeq; core/picker: Msg, ThemePicker.update; core/recaps: Msg; core/root: AgentLink, App, App.agent, App.cfg, App.docs, App.focus, App.font_tip, App.music, App.picker, App.rekey, App.start_waits, App.state, Cmd, Commands, Config, Config.agent, Config.agent_env, Config.notes_dir, Config.programs, Config.root, Config.user_config, Files, Focus, FontTip.update, LogsMsg, Msg, Rekey.update, SavedLogs; core/shared: At, At.instant, At.local, Programs.clone; core/terms_io: Terminals; core/tips: Tips; core/version: Update; docs: Store; music: Music, Music.config; responsiveness: Responsiveness; setup: AgentEnv.agents_error, AgentEnv.off, AgentEnv.shell_vars, AgentEnv.trusted, AgentEnv.vars, Logs, State, State.drafts, State.moves, State.session_tabs, State.tree, UserConfig, UserConfig.auto_recap, UserConfig.keymap, UserConfig.width; text: DateFormat |
| `core::app::link_open` | 0.06 | 2 | 31 | core/agent: Agent.threads, Agent.view, Msg; core/docs: Docs.files, Docs.writer, Msg; core/editor: Msg, Pass; core/root: App, App.agent, App.cfg, App.docs, App.focus, App.link_wait, App.pointer, App.state, Cmd, Commands, Config.root, Focus, LinkWait.update, Msg, Pointer.ctrl, Pointer.moved, Pointer.rows, Pointer.sel, Pointer.update, TabChange, Task, WaitMsg, WaitOut; core/shared: Ticket; docs: Opening; keys: Pane; lsp: Kind; setup: State.session; text: Found, Region, Selection, Target |
| `core::app::say` | 0.07 | 1 | 14 | core/agent: Msg; core/chat_input: Msg; core/docs: Docs.writer, Msg; core/editor: Mode, Msg, Pass, Say; core/root: App, App.docs, App.focus, Commands, Focus, Place |
| `core::board_link` | 0.07 | 1 | 14 | board: End, Event, How, Line, Msg, SessionInfo, State, State.apply, State.choice, State.history, State.live_posts, State.msg, State.msgs, State.pending, State.taken, State.taken_as; core/board_link: Again, BoardAsk, Cmd, Msg, Out, Session |
| `core::terms_io::terminals` | 0.07 | 1 | 14 | core/shared: Programs, Programs.handoff, Programs.home, Programs.shell; core/terms_io: Msg, Out, TermCmd; session: Command, Fact, Message, News, News.ended, News.facts, News.finished, News.messages, Output, Snap, State |
| `core::ui::tree` | 0.07 | 1 | 14 | core/agent: Agent.jobs; core/docs: Docs.files; core/root: App, App.agent, App.docs, App.focus, App.state, Focus, Frame, Frame.find_regex, Frame.tree_base, Frame.tree_fold, Frame.tree_moves, Frame.tree_rows, Theme, Theme.acc, Theme.acc2, Theme.bg, Theme.dim, Theme.fg, Theme.panel, Theme.sel; docs: ChangeKind, Kind, Row, Row.depth, Row.kind, Row.name, Row.rel, Row.section, View; keys: Pane; setup: State.files, State.session |
| `runtime::tree_watch` | 0.07 | 1 | 14 | core/root: Msg; docs: Scan, Scan.clone, Scan.root, Scanned, Want; runtime: Backend, Walk, Walked, Walked.files, Walked.folder_of, Walked.folders, Walked.folders_of, Watching, Woke |
| `text::editor` | 0.08 | 1 | 13 | text: DateFormat, DateFormat.format, DateKey, DatePick, DatePick.col, DatePick.date, DatePick.fmt, DatePick.row, History, History.document, History.fold, History.known, History.log, History.logged, History.logged_at, History.mark, History.open, History.renumber, History.spare, Known, Loglet, Loglet.clone, Loglet.external_next, Loglet.keep_external, Loglet.record_external, Loglet.redo, Loglet.undo, Mark, Mark.after, Mark.lines, Mark.same, Op, Shared, Shared.capacity, Shared.clone, Shared.len, Shared.place, Since, Step, Step.after, Step.same, Touched, Touched.lines, Touched.steps |
| `agent::acp` | 0.08 | 1 | 12 | agent: Action, Can, Choice, Cmd, Command, DiffView, Event, Fork, Setting |
| `core::transcript::lay::after` | 0.08 | 1 | 12 | agent: ToolInfo.place; core/shared: Item, Items.get, Items.running_run, ToolUse, ToolUse.info, ToolUse.kind, ToolUse.title; core/transcript: Thread, Thread.busy, Thread.items, Thread.news, Thread.queue; session: State; text: Hue, Ink, Place, Row |
| `core::ui::write::write_shown` | 0.08 | 1 | 12 | core/docs: Docs.writer; core/editor: Pass; core/root: App, App.docs, RowSpan, Theme, Window, Window.line0, Window.line_rows, Window.starts, WindowOf; text: Decor, Row |
| `session::pty` | 0.08 | 1 | 12 | session: Command, Hooks, Inbox, Recorder, Resume, Resume.id, Resume.prompt, Shared, Shared.lock, Stopped, Tell, Teller, Threads, Threads.alive, Threads.input, Threads.reaped, Threads.stop |
| `setup::doctor::checks` | 0.08 | 1 | 12 | docs: Structure; lsp: System; setup: AgentEnv.off, AgentEnv.vars, Change, Fix, Out, Out.failed, Paths, Paths.agents_off, Paths.answers, Paths.env, Paths.locks, Paths.notes_dir, Paths.root, Place, Problem, Source, UserConfig, UserConfig.highlight, UserConfig.keymap, UserConfig.keys, UserConfig.music, UserConfig.profiles |
| `core::app::fit::chat` | 0.09 | 1 | 11 | core/agent: Agent.threads, Agent.update, Agent.view, Msg; core/editor: Pass; core/root: App, App.agent, App.now, App.sized, Base, Focus, Msg, ScreenLayout, ScreenLayout.area; core/shared: At.instant; core/transcript: Msg |
| `core::ui::read_plan` | 0.09 | 1 | 11 | core/docs: Docs.files, Docs.writer; core/editor: Geometry, Pass; core/root: App, App.docs, ReadOf, ReadShown; docs: Note, Note.path, Note.title; text: Decor, Editor |
| `core::ui::write` | 0.09 | 1 | 11 | core/agent: Agent.view; core/docs: Docs.writer; core/editor: Pass; core/root: App, App.agent, App.docs, App.focus, Focus, Frame, Frame.over_limit, Frame.pass, Frame.regions, Frame.text_width, Frame.word_count, Frame.word_limit, RowSpan, Theme, Theme.acc2, Theme.bg, Theme.fg; text: Decor, Region |
| `text::markdown::table` | 0.09 | 1 | 11 | text: Canvas, Canvas.every_line, Mark, Model, Model.bands, Model.parts, Parse, Part, Row |
| `core::app::work` | 0.10 | 1 | 10 | core/root: Base, Base.commit, Base.next, Msg, Out, Visit; core/shared: Latest, Latest.cancel, Latest.resolve, Latest.start, Latest.value, Ticket; docs: AtBase, BaseSaid; text: Row |
| `core::transcript::lay` | 0.10 | 1 | 10 | core/shared: Item, Items; text: Code, Code.paint, Hue, Ink, Lit, Row, Row.clock, Row.fill |
| `core::ui::layers` | 0.10 | 1 | 10 | core/docs: Docs.writer; core/editor: Pass; core/root: App, App.docs, App.overlays, Body, Focus, Overlay, Overlays.bottom_up, Overlays.over, Rows |
| `keys` | 0.10 | 1 | 10 | keys: Action, Action.name, Action.pane, Input, Key, Key.ctrl, Key.shift, KeySeq, Pane, Pane.name, PaneAct |
| `setup::config::stack` | 0.10 | 1 | 10 | setup: Layered, Layered.env, Layered.off, Layered.problems, Off, Origin, Problem, Problem.error, Raw, Raw.all, Raw.at, Raw.torn |
| `text::decor::chat` | 0.10 | 1 | 10 | text: Ask, Chunks, Decor, Lit, Mark, Rendered, Rendered.code, Rendered.lines, Rendered.starts, Row |
| `core::app::worktree` | 0.11 | 2 | 19 | core/agent: Agent.cli, Agent.jobs, Agent.link, Agent.threads, Msg; core/docs: Docs.files, Msg; core/jobs: Msg; core/root: App, App.agent, App.cfg, App.docs, App.keys, App.now, App.state, Cmd, Commands, Config.offline, Config.root, Msg, RecapJob; core/shared: At.instant, At.since; keys: Keymap.get, Keymap.key, Pane; session: State; setup: State.files, State.session, State.tree |
| `core::app::sub` | 0.11 | 1 | 9 | core/agent: Agent.cli; core/board_link: BoardWatch; core/docs: Docs.files; core/lsp: Wanted; core/root: App, App.agent, App.docs, App.state; docs: Look, Scan; setup: State.tree |
| `core::editor::writer::pass` | 0.11 | 1 | 9 | core/editor: Document, Draft, Float, Mode, Reader, Say, Writer, Writer.document, Writer.draft, Writer.float, Writer.floats, Writer.held, Writer.held_hash, Writer.mode, Writer.say, Writer.view; text: Editor |
| `setup::doctor::fix` | 0.11 | 1 | 9 | agent: Cmd, Event; docs: Issue, Structure; setup: AgentEnv.untrusted, Out, Paths, Paths.agents_off, Paths.env, Paths.locks, Paths.root, UserConfig |
| `tea_demo::runtime::safe_file` | 0.11 | 1 | 9 | tea_demo: Disk, FileText, Hash, Stored, Taken, Written |
| `core::editor` | 0.12 | 2 | 17 | core/editor: Annotated, Change, Comments, Float, Mode, Say, Writer; text: DateFormat, DateKey, Editor, Kept, Loglet, Shared |
| `runtime::terminal::start` | 0.12 | 2 | 17 | core/music: Msg; core/root: App, App.cfg, Cmd, Config.root, Msg; core/tips: Msg; music: Output; runtime: Context, Executor, Hold, Screen; setup: Syncer; telemetry: Telemetry |
| `board::tools` | 0.12 | 1 | 8 | board: Event, Journal, Journal.state, Journal.transact, Kind, Msg, Msg.kind, State, Status |
| `core::ui::delta_pane` | 0.12 | 1 | 8 | core/docs: Docs.files, Docs.work; core/root: App, App.docs, App.focus, Focus, Frame, Frame.regions, Theme, Theme.acc, Theme.dim, Theme.fg, Theme.line; keys: Pane; text: Region |
| `runtime::agent_gate` | 0.12 | 1 | 8 | agent: Cmd; core/root: Cmd; runtime: Writer |
| `runtime::pointer` | 0.12 | 1 | 8 | core/root: Msg, Pointed, Target, Under; text: Selection, Selection.chat, Selection.region |
| `runtime::writer` | 0.12 | 1 | 8 | core/root: Cmd, Msg |
| `setup::doctor::project` | 0.12 | 1 | 8 | lsp: System; setup: AgentEnv.problems, Asker, Out, Paths, Paths.env, Paths.locks, Paths.root, Place, UserConfig |
| `tea_demo::core::conflict_dialog::view` | 0.12 | 1 | 8 | tea_demo: Areas, Areas.error, Areas.frame, Areas.keep, Areas.take, Areas.text, Areas.veil, Choice, ConflictDialog, ConflictDialog.disk, ConflictDialog.phase, Disk, Msg, Phase, Ui, Ui.buffer |
| `core::app::find::find_list` | 0.13 | 2 | 15 | core/docs: Docs.files, Msg; core/root: App, App.cfg, App.docs, App.overlays, App.state, Commands, Config.notes_dir, Config.root, FindItem, Msg, Overlay, Overlays.has, Rows; docs: Order, Out; setup: State.recent |
| `core::transcript` | 0.13 | 2 | 15 | agent: Attachment, Pick; core/shared: At, At.instant, Item, Outgoing, Outgoing.attach, Outgoing.command, Outgoing.n, Outgoing.question, Outgoing.reads, Outgoing.sent, Outgoing.text, ToolUse; core/transcript: Choice, Threads; session: Message |
| `tea_demo::runtime::run_loop` | 0.14 | 3 | 22 | tea_demo: Cmd, Cycle, Disk, Event, Executor, Executor.board, Executor.is_writing, Executor.save, Executor.status, Executor.store, HitMap, HitMap.click, Input, Model, Msg, Saver, Saver.done, Saver.hurry, Saver.is_idle, Saver.note, Saver.start, Saver.wake, Screen, Sources, Sources.sync, Telemetry, Watch |
| `core::app::cmd` | 0.14 | 7 | 51 | agent: Api, Cmd, Question; core/board_link: Cmd; core/codex_trust: Ask; core/docs: LargeCmd; core/lsp: LspCmd; core/root: App, App.state, BaseHash, Commands, ForkAsk, KeyTarget, LinkAsk, NoLink, Other, OwnText, Reconcile, Setting, StepOutput, Task, Visible, Wrap; core/shared: Ticket; core/tabs: Files; core/terms_io: TermCmd; docs: Ask, DirAsk, Look, Scan, Source; keys: KeySeq; music: Ask; setup: Kind, Sources, State.text; telemetry: Event; text: DeltaText, DiffAsk, Highlight, Selection, Shared |
| `board::journal` | 0.14 | 1 | 7 | board: Beat, Beat.pid, Event, How, Line, State |
| `core::app::chat_view::transcript` | 0.14 | 1 | 7 | core/root: Local, Places, Places.anchor, Places.press, Places.row, Shown; text: Dir, Range, SoftStop, SoftStop.step |
| `core::app::write_rows` | 0.14 | 1 | 7 | core/docs: Docs.writer, Msg; core/editor: Msg, Pass; core/root: App, App.docs, Commands |
| `core::docs::large::registry` | 0.14 | 3 | 21 | core/docs: Edit, Large, Large.path, LargeMsg, Move, Out, Row, View, Writing; core/root: Cmd, Effect; text: Shape |
| `core::jobs` | 0.14 | 2 | 14 | core/meta: Metadata, Metadata.update, Msg, Out; core/recaps: Msg, Out, Recaps, Recaps.reads, Recaps.update; core/reviews: Msg, Out, Reviews, Reviews.update; core/root: RecapJob |
| `keys::free` | 0.14 | 1 | 7 | keys: Key, Key.alt, Key.code, Key.ctrl, KeySeq, KeySeq.first, Keymap, Pane |
| `session::teller` | 0.15 | 2 | 13 | session: Change, Inbox, Look, Message, Output, Shared, Stamp, State, Watch, Watch.look, Watch.printed |
| `setup::config` | 0.15 | 2 | 13 | docs: FindConfig; keys: Keymap; lsp: Entry; setup: Consent, Kind, Notes, NotesRepo, Problem, Profile, Trust; text: Config |
| `core::ui::write::write_window` | 0.16 | 3 | 19 | text: BlockState, BlockView, BlockView.line, BlockView.line_rows, BlockView.lines, BlockView.row, BlockView.starts, BlockView.state, Decor, Decor.is_empty, Hue, Ink, Kept, Kept.block_of_word, Kept.view, Lit, Live, Live.block, Live.line, Live.row, Live.rows, Live.words, Live.words_before, Rendered.lines, Rendered.words, Row, Row.text |
| `board::watch` | 0.17 | 1 | 6 | board: How, Journal, Journal.alive, Journal.claim, Journal.now, Journal.state, Kind, Msg, State |
| `core::app::chat_pane` | 0.17 | 3 | 18 | agent: Attachment, Command; core/chat_input: Composer, Msg, Out; core/shared: Chip; setup: InputDraft |
| `core::ui::conflict` | 0.17 | 1 | 6 | core/docs: Docs.conflicts; core/root: App, App.docs, App.screen, Ext.doc, Row, Theme, Theme.add, Theme.del, Theme.dim, Theme.ext, Theme.fg, Theme.panel |
| `music::synth` | 0.17 | 1 | 6 | music: Band, Band.chime, Band.clear, Band.play, Band.tick, Beat, Beat.bar, Beat.step, Master, Master.clear, Master.playing, Master.set_playing, Master.silent, Master.tick, Rng |
| `music::synth::band` | 0.17 | 2 | 12 | music: Bass, Chime, Hit, Kick, Piano, Pool, Pool.clear, Pool.play, Pool.tick, Rng, Room, Room.clear, Room.tick, Vinyl, Vinyl.clear, Vinyl.tick |
| `runtime::find` | 0.17 | 1 | 6 | docs: Ask, Hit; runtime: Compiled; text: CodeKinds, CodeKinds.is_code |
| `runtime::range_scan` | 0.17 | 2 | 12 | core/docs: Failure, Scan, Scan.index, Scan.stamp, Scan.sums, Stamp, Stamp.len; runtime: Sum, Sum.end, Sum.update; text: LineIndex, LineIndex.block, LineIndex.bytes, LineIndex.push, LineIndex.shrink_to_fit |
| `runtime::sources` | 0.17 | 4 | 24 | board: Beat, Journal; core/board_link: BoardWatch, BoardWatch.dir, BoardWatch.posts, BoardWatch.repo, BoardWatch.sessions; core/root: Cmd, Msg, Sub; docs: Look, Scan, Scanned, Seen; runtime: Backend, FolderWatch |
| `setup::fonts::install` | 0.17 | 1 | 6 | setup: Font, Font.parts, Net, Origin, Part, Part.file, Part.origin, Part.sha256, Zip |
| `tea_demo::core::board` | 0.17 | 4 | 24 | tea_demo: Hue, Latest, Latest.edit, Latest.is_waiting, Latest.resolve, Latest.start, Latest.value, Msg, Out, Rng, Saved, Saved.seed, Saved.tiles, Seed, Sides, Sides.height, Sides.width, Snapshot, Ticket, Tile, TileId |
| `text::decor::run` | 0.17 | 1 | 6 | text: Ask, Ask.doc, Ask.hashes, Ask.want, Decor |
| `core::app::shown` | 0.18 | 3 | 17 | core/root: Rows; core/shared: At, Item, Items; core/transcript: ItemInks, ItemInks.rows, Laid, RowPlace; keys: Keymap, Pane; text: Ask, Decor, Row |
| `core::app::writes::writes_msg` | 0.18 | 2 | 11 | core/root: AfterWrite, Base; setup: Logs; text: Loglet, Shared |
| `core::tabs` | 0.18 | 2 | 11 | core/shared: Ticket; core/tabs: Classes, Classes.update, Files, History, History.moved, History.rename, History.saved, History.step, Msg, Went; setup: LastDoc, LastDoc.path, Tabs, Tabs.active, Tabs.clock, Tabs.docs, Tabs.history, Tabs.used |
| `tea_demo::core::app::save` | 0.18 | 2 | 11 | tea_demo: Board.snapshot, FileText, Hash, Model, Model.board, Model.store, Msg, Snapshot, Snapshot.text, Store.pending |
| `text::markdown::split` | 0.18 | 2 | 11 | text: Cuts, DocAt, Fence, Finder, Finder.find, Mark, Rendered, Renderer |
| `agent::tool_events` | 0.20 | 1 | 5 | agent: Event, ToolInfo, ToolState |
| `core::base_pick::window` | 0.20 | 1 | 5 | core/base_pick: Label, Label.dir, Label.root, Out; docs: Ask; text: Field, Field.set, Field.text |
| `core::docs::moves` | 0.20 | 1 | 5 | core/docs: Docs, Out; core/root: Effect, Msg |
| `core::tabs::history` | 0.20 | 1 | 5 | setup: History, History.at, History.places, LastDoc, Visit |
| `core::transcript::ask` | 0.20 | 1 | 5 | core/shared: Ask, Ask.at, Ask.cursor, Ask.done, Ask.picks, Ask.questions, Ask.request, Item; core/transcript: Out, Threads |
| `core::ui::caret` | 0.20 | 1 | 5 | core/docs: Docs.writer; core/editor: Pass; core/root: App, App.docs; keys: Pane |
| `core::ui::read_window` | 0.20 | 2 | 10 | core/root: Theme; text: BlockState, BlockView, BlockView.above, BlockView.code, BlockView.line, BlockView.row, BlockView.rows, BlockView.src, BlockView.starts, BlockView.state, BlockView.text, Decor, Decor.is_empty, Kept, Lit |
| `runtime::syntax_load` | 0.20 | 1 | 5 | text: Config, Engine, Syntaxes, Syntaxes.install |
| `runtime::tree_git_read` | 0.20 | 1 | 5 | docs: AtBase, BaseSaid, Found, Rev |
| `runtime::tree_watching` | 0.20 | 1 | 5 | core/root: Msg; runtime: Backend, Backend.limit, Backend.start, Heard, Refused |
| `session` | 0.20 | 2 | 10 | session: Change, Cli, Fact, News, Seen, Snap, Stopped, Tell |
| `session::pty_io` | 0.20 | 1 | 5 | session: Change, Shared, Tell, Teller |
| `setup::config::agent_env` | 0.20 | 1 | 5 | repo: Limits; setup: RepoFile, Sources, UserConfig, UserConfig.profile_dirs, UserConfig.profiles, UserConfig.system_ca |
| `setup::logs` | 0.20 | 1 | 5 | text: Loglet, Shared |
| `setup::sync::meet` | 0.20 | 1 | 5 | setup: Change, Landed, State |
| `setup::sync::stage` | 0.20 | 1 | 5 | setup: Change, Change.new, Landed, State |
| `text::markdown::kept::view` | 0.20 | 1 | 5 | text: Annotation, Mark, Parse, Row |
| `text::markdown::table_grid` | 0.20 | 1 | 5 | text: Cell, Model, Part, Source |
| `core::app::link` | 0.21 | 3 | 14 | agent: Api, Cmd, Question; core/images: ImageNames, ImageNames.update, Msg, Out; core/root: Cmd |
| `lsp::conn` | 0.21 | 3 | 14 | lsp: Answer, Cmd, Disk, Disk.answer, Disk.request, Encoding, Event, Incoming, Kind, Legend, Queue, Queue.close, Queue.push, Queue.remove, What, Works, Works.apply |
| `core::shared` | 0.22 | 2 | 9 | agent: Attachment, Pick, Question, ToolInfo, ToolState; session: Command |
| `docs::tree` | 0.22 | 4 | 18 | docs: Change, ChangeKind, Changes, Changes.bases, Changes.error, Changes.fresh, Changes.kinds, Changes.known, Changes.own, Changes.shown, Entry, Entry.paths, Inputs, Listing, Listing.bare, Listing.dirs, Listing.dirs_mut, Listing.files, Listing.files_mut, Listing.full, Listing.lower, Listing.make, Listing.rev, Listing.set, Listing.set_made, Need, Node, Opened, Opened.clear, Opened.contains, Opened.extend, Opened.insert, Opened.remove, Opened.rev, Scan, Scanned, Scanned.scan, Structure, Want; text: Field |
| `core::nav` | 0.23 | 5 | 22 | core/nav: Comments, Comments.update, Hover, Hover.update, Msg, Occ, Occ.update, Out, Spot; lsp: CallItem, Kind |
| `setup::config::layers` | 0.23 | 3 | 13 | setup: Origin, Problem, Sources, Sources.profile, Sources.repo, Use, UserConfig, UserConfig.profiles |
| `setup::doctor::lsp` | 0.23 | 3 | 13 | lsp: Choice, Language, Language.command, Language.install, Language.name, Programs, Server; setup: AgentEnv.sources, AgentEnv.untrusted, Out, Paths, Paths.env, Paths.locks, Paths.root |
| `text::markdown` | 0.23 | 3 | 13 | core/root: Theme; text: Hue, Ink, Kind, Parse, Row, Tone |
| `core::app::chat_view::settle` | 0.25 | 1 | 4 | core/root: Out, Places; core/transcript: RowPlace |
| `core::app::files_state::tree_msg` | 0.25 | 2 | 8 | core/root: Cmd, Files, FilterKey, Picked; docs: Scanned, View |
| `core::app::held::model` | 0.25 | 2 | 8 | core/root: Msg; core/shared: At |
| `core::app::pointer` | 0.25 | 1 | 4 | text: Region, Selection |
| `core::app::target` | 0.25 | 3 | 12 | core/codex_trust: Answer; core/root: FloatButton, Focus, KeyTarget, Overlay; core/watch_limit: Answer; docs: View; text: Region |
| `core::board_link::msg` | 0.25 | 1 | 4 | board: Msg; core/board_link: BoardNews, Cmd |
| `core::chat_input::window` | 0.25 | 2 | 8 | core/chat_input: ChipMove, Composer, Msg; core/shared: Ticket; docs: Opened |
| `core::shared::items` | 0.25 | 1 | 4 | core/shared: Facts, Index, Index.agents, Index.asked, Index.command_before, Index.fronted, Index.inserted, Index.mark, Index.marked, Index.moved, Index.open, Index.question, Index.set, Index.size, Index.stepping, Index.tool, Index.user, Item |
| `core::transcript::frozen` | 0.25 | 1 | 4 | core/shared: Items, Items.clone; core/transcript: Laid, Laid.next_cycle, Laid.settle, Thread, Thread.items |
| `keys::seq` | 0.25 | 1 | 4 | keys: Key, Pane |
| `runtime::exit` | 0.25 | 2 | 8 | core/docs: Docs.moves_waiting, Docs.texts_in_no_file, Docs.writes, Docs.writes_held_by_moves; core/root: App, App.docs, App.quit, Cmd, FileOp, Msg; runtime: Executor |
| `runtime::lsp_client` | 0.25 | 1 | 4 | lsp: Cmd, Event, Start |
| `session::facts` | 0.25 | 1 | 4 | session: Message, Output, State |
| `setup::doctor::fonts` | 0.25 | 3 | 12 | keys: Pane; setup: Answers, Answers.drop_retry, Answers.forget, Answers.mark_retry, Answers.remember, Answers.said_no, Curl, Out, Outcome, Recipes, UserConfig |
| `setup::sync::syncer` | 0.25 | 1 | 4 | setup: State, SyncLock |
| `tea_demo::runtime` | 0.25 | 2 | 8 | tea_demo: Config, FolderWatch, Msg, SafeFile, Telemetry, Writer |
| `text::decor::delta` | 0.25 | 1 | 4 | text: Ink, Row |
| `text::markdown::blocks` | 0.25 | 1 | 4 | text: Finder, Mark |
| `text::markdown::change` | 0.25 | 1 | 4 | core/root: Fast; text: Mark |
| `tea_demo::core::app` | 0.26 | 6 | 23 | tea_demo: Board, Cmd, ConflictDialog, Keymap, Msg, StatusBar, Store, Store.subscriptions, Sub |
| `runtime::terminal::frame` | 0.26 | 5 | 19 | core/root: App, App.screen, Msg; runtime: Bytes, Executor, Hold, Mouse, Restore, Writer, Writer.bytes, Writer.finish_within, Writer.show, Written, Written.number, Written.shows, Written.took |
| `runtime::find::worker` | 0.28 | 7 | 25 | docs: Ask, DirAsk, FindRules, Out; runtime: Kinds, Ordered, Pager, TextFiles, TextFiles.code, TextFiles.included; setup: Sources; text: CodeKinds, CodeKinds.clone |
| `core::app::steps::model` | 0.29 | 2 | 7 | core/root: View; core/shared: Latest, Latest.cancel, Latest.edit, Latest.resolve, Latest.start, Latest.value, Ticket |
| `core::editor::geometry` | 0.29 | 4 | 14 | core/editor: Column, Comments, Comments.lines, Comments.rows, Comments.version, Moved; text: Annotation, Editor, Kept, Kept.anchor_rows, Kept.annotate, Kept.comment, Kept.live, Kept.remade, Kept.renders, Kept.reserve, Live, Mark |
| `core::editor::read` | 0.29 | 2 | 7 | core/editor: Geometry, Reader, TextPlace, Texts, Writer |
| `setup::config::parts` | 0.29 | 2 | 7 | setup: Problem, Raw, UserConfig |
| `setup::doctor` | 0.29 | 2 | 7 | setup: AgentEnv, AgentEnv.vars, Answers, Kind, UserConfig, UserConfig.system_ca |
| `tea_demo::runtime::disk` | 0.29 | 2 | 7 | tea_demo: FileText, Hash, Stored |
| `core::app::chat_view::frozen` | 0.30 | 3 | 10 | core/root: Shown; core/shared: At; core/transcript: Frozen, Frozen.items, Frozen.laid, Frozen.update, Msg, Thread; text: Row |
| `core::app::forks::io` | 0.30 | 6 | 20 | agent: Choice; core/agent: Agent.sides; core/chat_input: Msg, Question; core/root: App, App.agent, App.cfg, App.now, Cmd, Commands, Config.root; core/shared: At.instant; core/side_chats: Msg, Out |
| `core::docs::large::draft` | 0.31 | 4 | 13 | core/docs: Scan, Scan.index, Scan.stamp, Scan.sums, Stamp, Stamp.len; core/root: BaseHash; text: Edits, Edits.memory, LineIndex.block, LineIndex.lines |
| `text::decor` | 0.31 | 4 | 13 | text: Carry, Chunks, Chunks.hashes, Chunks.lines, Diff, Highlight, Kept, Lru, Lru.contains, Lru.get, Lru.is_empty, Lru.put, Lru.touch, Mark, Runner |
| `core::app::overlays` | 0.32 | 7 | 22 | core/agent: Agent.view; core/base_pick: BasePick.window; core/codex_trust: CodexTrust.asking, CodexTrust.asking_recipe; core/docs: Docs.conflicts, Docs.files, Docs.work, Docs.writer; core/picker: ThemePicker.open; core/root: App, App.agent, App.base_pick, App.docs, App.focus, App.machine, App.music, App.overlays, App.picker, App.rekey, App.state, App.syntaxes, App.tips, App.watch_limit, Facts.codex, Focus, Rekey.float; core/side: Side; core/syntax_ask: SyntaxAsk.asking; core/tips: Tips.open; core/watch_limit: WatchLimit.asking; music: Music.asking; setup: State.tree |
| `agent::api::ask` | 0.33 | 1 | 3 | agent: Api, Image |
| `core::app::peek` | 0.33 | 3 | 9 | core/shared: At, Latest, Latest.cancel, Latest.edit, Latest.resolve, Latest.start, Latest.value, Ticket; docs: Note |
| `core::app::tab::model` | 0.33 | 1 | 3 | keys: Pane |
| `core::app::writes` | 0.33 | 3 | 9 | core/root: Base, Ends, Ends.end, Ends.send, Ends.sent_of, Msg, Out; text: Shared |
| `core::base_pick` | 0.33 | 5 | 15 | core/base_pick: Stage, Window, Window.field; docs: Answer, Ask, Found; text: Field.key, Typed |
| `core::docs::large::write` | 0.33 | 3 | 9 | core/docs: Draft, Draft.clone, Draft.edits, Draft.edits_mut, Draft.is_over, Draft.memory, Scan, Told, Written; core/shared: Latest, Latest.resolve, Latest.start, Ticket |
| `core::help` | 0.33 | 1 | 3 | keys: Pane |
| `core::key_seq` | 0.33 | 5 | 15 | keys: Key, Keymap, Pane |
| `core::shared::items::index` | 0.33 | 1 | 3 | core/shared: Item |
| `lsp::session` | 0.33 | 5 | 15 | lsp: Cmd, Conn, Conn.bad, Conn.encoding, Conn.legend, Encoding, End, Event, Incoming, Legend, Limits.initialize, Limits.stop, Queue, Start, Start.command, Start.language, Start.limits, Start.options, Start.root |
| `runtime::write_locked` | 0.33 | 1 | 3 | atomic: Locked, Step |
| `setup::doctor::codex_hooks` | 0.33 | 1 | 3 | setup: Answers, Out |
| `text::markdown::inline` | 0.33 | 1 | 3 | text: Hue, Ink |
| `text::markdown::wrap` | 0.33 | 1 | 3 | text: Ink, Row |
| `core::transcript::laid` | 0.38 | 3 | 8 | core/shared: Items; core/transcript: ItemInks, Memory, Memory.emptied, Memory.gone, Memory.held, Memory.live, Memory.recent, Memory.spare, Memory.tick, Use |
| `runtime::find::read` | 0.38 | 3 | 8 | docs: Ask, Hit |
| `runtime::lane` | 0.38 | 3 | 8 | core/root: Cmd, Own |
| `tea_demo::core::status_bar::view` | 0.38 | 3 | 8 | tea_demo: Msg, Notice, Seed, StatusBar, Ui, Ui.buffer |
| `tea_demo::core::store` | 0.39 | 7 | 18 | tea_demo: FileText, FileText.hash, FileText.text, Hash, Latest, Latest.resolve, Latest.start, Latest.value, Stored, Ticket |
| `agent::fork` | 0.40 | 2 | 5 | agent: Cmd, Event, Shared, Shared.forks, Shared.keys, Shared.read_only |
| `agent::settings` | 0.40 | 2 | 5 | agent: Command, Event, Shared |
| `core::app::link_open::model` | 0.40 | 2 | 5 | core/shared: Latest, Latest.edit, Latest.resolve, Latest.start, Latest.value, Ticket |
| `core::chat_input` | 0.40 | 2 | 5 | core/chat_input: Composer; setup: Sent; text: DateFormat |
| `core::terms_io` | 0.40 | 4 | 10 | core/terms_io: Terminals, Terminals.pressed, Terminals.quit_asked; session: Command, Message, News, Snap |
| `docs::grep` | 0.40 | 2 | 5 | docs: FindRules, PathQuery; text: CodeKinds |
| `lsp::client` | 0.40 | 4 | 10 | lsp: CallItem, Encoding, Occurrence, Place, Progress, Symbol |
| `session::watch` | 0.40 | 4 | 10 | session: Message, Output, State |
| `setup::config::trust` | 0.40 | 4 | 10 | setup: AgentEnv, Origin, RepoFile, Sources, Use, UserConfig, UserConfig.repo_consents, UserConfig.trusted_dirs |
| `setup::config::write` | 0.40 | 2 | 5 | setup: Block, UserConfig |
| `telemetry` | 0.40 | 2 | 5 | keys: Pane; telemetry: Roll, Writer |
| `text::loglet` | 0.40 | 2 | 5 | text: Op, Op.is_noop |
| `tea_demo::core::board::saved` | 0.42 | 5 | 12 | tea_demo: Hue, Seed, Tile, TileId |
| `core::lsp::msgs` | 0.43 | 6 | 14 | core/lsp: Run, Want; lsp: Choice, Kind, Language, Listed |
| `tea_demo::core::app::layout` | 0.43 | 3 | 7 | tea_demo: Areas, Model, Model.overlays, Model.size, Overlay |
| `runtime::abort` | 0.44 | 4 | 9 | core/root: Cmd, Msg, Task; core/shared: Ticket |
| `core::lsp` | 0.45 | 13 | 29 | core/lsp: Held, LspCmd, Msg, News, Other, Out, Seen, Seen.active, Seen.allowed, Seen.held, Seen.now, Seen.root, Shows, Why; core/shared: Latest; lsp: Answer, Cmd, Kind, Language, Limits |
| `runtime::find::pages` | 0.45 | 9 | 20 | docs: Ask, Ask.text, FindRules, Hit, PathQuery; runtime: Compiled, TextFiles, TextFiles.code |
| `core::app::rekey::model` | 0.47 | 9 | 19 | agent: Api; keys: Key, KeySeq, Pane |
| `core::ui::screen` | 0.47 | 9 | 19 | core/agent: Agent.cli, Agent.hold; core/docs: Docs.writer; core/editor: Pass; core/root: App, App.agent, App.docs, App.screen, Focus, Layer, Overlay; core/side: Side |
| `agent::api` | 0.50 | 1 | 2 | setup: Kind |
| `core::app::conflicts::text` | 0.50 | 2 | 4 | core/root: Version, Waiting, Waiting.after_choice, Waiting.apart, Waiting.changed, Waiting.lost, Waiting.ours, Waiting.versions |
| `core::app::find::model::find_symbols` | 0.50 | 2 | 4 | lsp: Symbol |
| `core::app::fonts::model` | 0.50 | 1 | 2 | setup: Font |
| `core::recaps` | 0.50 | 3 | 6 | docs: RecapInput |
| `core::side_chats` | 0.50 | 3 | 6 | core/shared: Outgoing |
| `core::terms_io::choice` | 0.50 | 1 | 2 | core/terms_io: TermCmd |
| `core::transcript::laid::memory` | 0.50 | 1 | 2 | core/transcript: Entry, Entry.rows |
| `core::ui::chat_plan` | 0.50 | 3 | 6 | core/agent: Agent.cli, Agent.view; core/root: App, App.agent, App.focus, Focus |
| `core::ui::memo` | 0.50 | 1 | 2 | docs: Note, Note.modified, Note.path |
| `docs::notes` | 0.50 | 2 | 4 | docs: TextHash, TextHash.clone; text: Shared, Shared.clone, Shared.contains, Shared.split_whitespace |
| `lsp::answers` | 0.50 | 1 | 2 | lsp: Encoding |
| `music::synth::master` | 0.50 | 1 | 2 | music: Svf |
| `runtime::tree_git_submodule` | 0.50 | 1 | 2 | docs: Change |
| `setup::config::consent_save` | 0.50 | 1 | 2 | setup: Record, Record.fields |
| `setup::config::move_old` | 0.50 | 2 | 4 | setup: Block, Line |
| `setup::config::notes` | 0.50 | 1 | 2 | setup: Location |
| `setup::config::trust_save` | 0.50 | 1 | 2 | setup: Trust |
| `setup::doc_tabs` | 0.50 | 2 | 4 | setup: LastDoc |
| `tea_demo::runtime::budget` | 0.50 | 1 | 2 | tea_demo: Telemetry |
| `tea_demo::runtime::watch` | 0.50 | 1 | 2 | tea_demo: Msg |
| `text::decor::fill` | 0.50 | 3 | 6 | text: Ask, Ask.every, Ask.lang, Ask.want, Carry, Decor |
| `text::markdown::doc_comment::md` | 0.50 | 2 | 4 | text: Finder, Mark |
| `text::markdown::fence` | 0.50 | 1 | 2 | text: Carry |
| `text::markdown::kept::notes` | 0.50 | 1 | 2 | text: Row |
| `text::merge3::pairs` | 0.50 | 1 | 2 | text: Hunk |
| `text::select` | 0.50 | 1 | 2 | text: Range |
| `core::docs::large` | 0.53 | 10 | 19 | core/docs: Draft, Saved; core/root: Task; core/shared: Ticket; text: Kind, LineIndex, Read |
| `responsiveness` | 0.54 | 7 | 13 | keys: Pane; telemetry: Event, Trigger |
| `text::ink` | 0.54 | 7 | 13 | core/root: Theme, Theme.acc, Theme.acc2, Theme.add, Theme.bg, Theme.del, Theme.dim, Theme.fg, Theme.line, Theme.panel, Theme.sel; text: Kind |
| `docs::disk` | 0.56 | 5 | 9 | docs: Rev, Structure; setup: Problem |
| `core::app::files_state::field` | 0.57 | 4 | 7 | core/root: Files; text: Field, Typed |
| `music` | 0.57 | 8 | 14 | core/music: Msg, Out; music: Synth, Teller; setup: UserConfig, UserConfig.music |
| `tea_demo::core::board::tile` | 0.57 | 4 | 7 | tea_demo: Rng, Rng.below, Seed, Seed.0 |
| `agent::questions` | 0.60 | 3 | 5 | agent: Event, Shared, Shared.next, Shared.replies |
| `core::board_link::cmd` | 0.60 | 3 | 5 | board: Event |
| `docs::structure::check` | 0.60 | 3 | 5 | docs: Structure, Structure.entries |
| `text::highlight` | 0.60 | 3 | 5 | core/root: Theme, Theme.acc, Theme.acc2, Theme.add, Theme.del, Theme.dim; text: Syntaxes |
| `text::syntaxes` | 0.60 | 3 | 5 | text: Carry, Config |
| `core::app::conflicts` | 0.62 | 20 | 32 | core/root: BaseHash, Explain, Light, Lost, Row; docs: Stamp |
| `docs::delta` | 0.62 | 5 | 8 | text: Hue, Ink, Row |
| `setup::config::read` | 0.64 | 7 | 11 | setup: Lists, Origin, Path, UserConfig |
| `atomic::lock` | 0.67 | 2 | 3 | atomic: Locked |
| `board::state_posts` | 0.67 | 2 | 3 | board: Post |
| `core::app::find::model::find_rank` | 0.67 | 2 | 3 | docs: Ask |
| `core::attention` | 0.67 | 2 | 3 | setup: UserConfig, UserConfig.sound |
| `core::background` | 0.67 | 4 | 6 | procs: Proc |
| `core::names` | 0.67 | 4 | 6 | core/shared: Item, Items |
| `docs::tree::listing` | 0.67 | 4 | 6 | docs: Kind, Row |
| `docs::tree::scan` | 0.67 | 4 | 6 | docs: Change, Made |
| `lsp::detect` | 0.67 | 2 | 3 | lsp: Language |
| `lsp::entry` | 0.67 | 2 | 3 | lsp: Listed |
| `lsp::tokens` | 0.67 | 2 | 3 | lsp: Encoding |
| `setup::config::profile` | 0.67 | 4 | 6 | session: Command; setup: Source |
| `text::field` | 0.67 | 2 | 3 | text: Editor, Editor.anchor, Editor.col, Editor.commit, Editor.delete_selection, Editor.end, Editor.end_group, Editor.line_move, Editor.lines, Editor.redo, Editor.selected_text, Editor.selection, Editor.set_text, Editor.type_str, Editor.undo, Editor.want_x |
| `text::windows` | 0.67 | 8 | 12 | text: Found, Found.end, Found.kind, Found.start, Found.whole, Line, LineIndex, LineIndex.block, LineIndex.bytes, LineIndex.line_at_block, LineIndex.lines, LineIndex.newline_block, LineIndex.reach, Ring, Ring.cap, Ring.held, Ring.parts, Ring.push, Ring.ranges, Ring.slice |
| `lsp::symbols` | 0.70 | 7 | 10 | lsp: Encoding, Place |
| `setup::config::repo_file` | 0.71 | 5 | 7 | setup: Problem, Raw, Raw.all, Raw.at, Raw.problems, Raw.torn |
| `text::windows::edits` | 0.71 | 5 | 7 | text: Line, Windows |
| `core::tabs::whose` | 0.75 | 9 | 12 | core/shared: Latest, Latest.resolve, Latest.start, Latest.value, Latest.waiting, Ticket |
| `docs::search` | 0.75 | 3 | 4 | docs: Note |
| `session::messages` | 0.75 | 3 | 4 | session: Tail |
| `setup::sync::land` | 0.75 | 3 | 4 | atomic: Locked |
| `text::merge3` | 0.75 | 3 | 4 | text: Side |
| `text::softstop` | 0.75 | 3 | 4 | text: Table, Table.bottom, Table.lines, Table.top |
| `agent` | 0.77 | 10 | 13 | agent: Pick, Question, Shared |
| `core::nav::occ` | 0.78 | 7 | 9 | lsp: Occurrence |
| `runtime::frames` | 0.78 | 14 | 18 | runtime: Hold, Shared |
| `runtime::tree_walk` | 0.78 | 7 | 9 | docs: Scan, Scan.root, Scan.want, Want |
| `setup::state` | 0.78 | 7 | 9 | setup: History, Tabs |
| `tea_demo::runtime::frames` | 0.80 | 4 | 5 | tea_demo: Telemetry |
| `board::events` | 0.86 | 6 | 7 | board: End |
| `core::nav::hover` | 0.95 | 19 | 20 | text: Row |
| `atomic::in_place` | 1.00 | 2 | 2 |  |
| `bin::zendo-mock-lsp::main` | 1.00 | 2 | 2 |  |
| `bin::zendo-mock-lsp::script` | 1.00 | 3 | 3 |  |
| `board::beats` | 1.00 | 1 | 1 |  |
| `core::app::conflicts::explain` | 1.00 | 1 | 1 |  |
| `core::app::conflicts::view` | 1.00 | 1 | 1 |  |
| `core::app::files_state::place` | 1.00 | 1 | 1 |  |
| `core::chat_input::tools` | 1.00 | 1 | 1 |  |
| `core::codex_trust` | 1.00 | 1 | 1 |  |
| `core::docs::large::view` | 1.00 | 1 | 1 |  |
| `core::hold` | 1.00 | 3 | 3 |  |
| `core::images` | 1.00 | 2 | 2 |  |
| `core::lsp::life` | 1.00 | 1 | 1 |  |
| `core::meta` | 1.00 | 5 | 5 |  |
| `core::nav::comments` | 1.00 | 4 | 4 |  |
| `core::picker` | 1.00 | 2 | 2 |  |
| `core::reviews` | 1.00 | 3 | 3 |  |
| `core::shared::latest` | 1.00 | 1 | 1 |  |
| `core::side` | 1.00 | 5 | 5 |  |
| `core::status` | 1.00 | 1 | 1 |  |
| `core::syntax_ask` | 1.00 | 2 | 2 |  |
| `core::tips` | 1.00 | 2 | 2 |  |
| `core::titles` | 1.00 | 7 | 7 |  |
| `core::ui::theme` | 1.00 | 3 | 3 |  |
| `core::version` | 1.00 | 2 | 2 |  |
| `core::watch_limit` | 1.00 | 5 | 5 |  |
| `docs::find_rules` | 1.00 | 12 | 12 |  |
| `docs::structure` | 1.00 | 2 | 2 |  |
| `docs::tree::base` | 1.00 | 4 | 4 |  |
| `docs::tree::worktree` | 1.00 | 1 | 1 |  |
| `keys::pane` | 1.00 | 2 | 2 |  |
| `lsp::choice` | 1.00 | 1 | 1 |  |
| `lsp::disk` | 1.00 | 1 | 1 |  |
| `lsp::messages` | 1.00 | 1 | 1 |  |
| `lsp::position` | 1.00 | 1 | 1 |  |
| `lsp::programs` | 1.00 | 4 | 4 |  |
| `lsp::progress` | 1.00 | 1 | 1 |  |
| `lsp::queue` | 1.00 | 5 | 5 |  |
| `lsp::wire` | 1.00 | 1 | 1 |  |
| `main::args` | 1.00 | 1 | 1 |  |
| `music::synth::dsp` | 1.00 | 3 | 3 |  |
| `music::synth::room` | 1.00 | 4 | 4 |  |
| `procs` | 1.00 | 2 | 2 |  |
| `repo` | 1.00 | 1 | 1 |  |
| `runtime::budget` | 1.00 | 2 | 2 |  |
| `runtime::digest` | 1.00 | 1 | 1 |  |
| `runtime::folder_watch` | 1.00 | 8 | 8 |  |
| `runtime::tree_watcher` | 1.00 | 6 | 6 |  |
| `runtime::tty` | 1.00 | 6 | 6 |  |
| `runtime::uncovered` | 1.00 | 1 | 1 |  |
| `session::codex_hooks` | 1.00 | 1 | 1 |  |
| `session::output` | 1.00 | 2 | 2 |  |
| `setup::config::cut` | 1.00 | 1 | 1 |  |
| `setup::config::merge` | 1.00 | 2 | 2 |  |
| `setup::config::scan` | 1.00 | 5 | 5 |  |
| `setup::config::settings_read` | 1.00 | 1 | 1 |  |
| `setup::config::sizes` | 1.00 | 2 | 2 |  |
| `setup::exe` | 1.00 | 1 | 1 |  |
| `setup::fonts` | 1.00 | 3 | 3 |  |
| `setup::fonts::recipe` | 1.00 | 4 | 4 |  |
| `setup::fonts::remote` | 1.00 | 9 | 9 |  |
| `setup::history` | 1.00 | 6 | 6 |  |
| `setup::sync` | 1.00 | 1 | 1 |  |
| `setup::sync::git` | 1.00 | 1 | 1 |  |
| `tea_demo::core::board::layout` | 1.00 | 1 | 1 |  |
| `tea_demo::core::conflict_dialog` | 1.00 | 8 | 8 |  |
| `tea_demo::core::conflict_dialog::layout` | 1.00 | 1 | 1 |  |
| `tea_demo::core::file` | 1.00 | 2 | 2 |  |
| `tea_demo::core::keymap` | 1.00 | 6 | 6 |  |
| `tea_demo::core::latest` | 1.00 | 1 | 1 |  |
| `tea_demo::core::rng` | 1.00 | 1 | 1 |  |
| `tea_demo::core::sizes` | 1.00 | 1 | 1 |  |
| `tea_demo::core::status_bar` | 1.00 | 4 | 4 |  |
| `tea_demo::core::ui` | 1.00 | 1 | 1 |  |
| `telemetry::log` | 1.00 | 1 | 1 |  |
| `testing::waits` | 1.00 | 1 | 1 |  |
| `text::align` | 1.00 | 1 | 1 |  |
| `text::boxtable` | 1.00 | 2 | 2 |  |
| `text::editor::date` | 1.00 | 3 | 3 |  |
| `text::editor::touched` | 1.00 | 1 | 1 |  |
| `text::link_ref` | 1.00 | 6 | 6 |  |
| `text::markdown::kept::sums` | 1.00 | 2 | 2 |  |
| `text::markdown::table_find` | 1.00 | 10 | 10 |  |
| `text::ot` | 1.00 | 5 | 5 |  |
| `text::shell` | 1.00 | 1 | 1 |  |
| `text::windows::ring` | 1.00 | 1 | 1 |  |

## Structs with LCOM4 > 1

- `agent::acp::Shared`: LCOM4 2: {agent_commands, emit, emit_commands, forget, intercept, options, settings_of} {key_of}
- `atomic::in_place::Locked`: LCOM4 2: {back_up, choose_backup, choose_backup_with, choose_file, choose_file_with, drop_backup, half_written, keep_beside, keep_beside_with, name_backup, read, shown, versions, write, write_with} {drop}
- `bin::zendo-mock-lsp::script::Script`: LCOM4 2: {capabilities} {result}
- `board::journal::Journal`: LCOM4 3: {alive, append, append_lines, beat, beat_path, beats, claim, compact, compact_locked, dir, land, last_beat, lock, now, path, read, read_from, stamp, state, transact, transact_lines, unbeat, write_locked} {with_clock} {with_limit}
- `core::app::commands::Commands`: LCOM4 3: {copy} {into_vec} {push}
- `core::app::files_state::disk::Watch`: LCOM4 2: {again, take_again} {busy, seen}
- `core::app::find::model::find_symbols::Symbols`: LCOM4 2: {deps, from, rows, title, update, waits} {session}
- `core::app::link::AgentLink`: LCOM4 3: {api, api_asks, ask_api, can_fork, down, image_names, images, late, late_at, name, name_model, ready, running, update} {api_pending} {naming_off}
- `core::app::rekey::model::KeyFloat`: LCOM4 7: {choice} {first} {from_model} {message} {opened} {suggestions} {target}
- `core::app::shown::Shown`: LCOM4 6: {after_row, around, asks, block_at, blocks_in, clock, is_empty, item_rows, last_text, len, new_below, of, part_at, place_of, row_of, rows_of, source_at, step_at, text, texts, window, with_laid} {drawn} {keyed} {laying} {lit} {named}
- `core::app::chat_view::transcript::Transcript`: LCOM4 2: {block, cursor, drag_to, enter_at, focus, go_to_end, go_to_last_text, key, marked, move_col, move_rows, move_word, on, place, places, put, row_text, selecting, selection, set_free, show_rows, soft_stop, space, table, text, unselect} {step_at}
- `core::attention::Attention`: LCOM4 3: {bells, blinking, blinks, focused, since, sound, start, stop, update} {config} {with_config}
- `core::base_pick::window::Window`: LCOM4 3: {check, dir, fetch, stage, waits} {chosen, complete, field, loading, rows, selected, step, typed} {note}
- `core::codex_trust::CodexTrust`: LCOM4 4: {answer, ask, asking, pending, set_busy} {answer_recipe, ask_recipe, asking_recipe} {config} {take_waiting, wait}
- `core::docs::large::draft::Base`: LCOM4 3: {block} {stamp} {sums}
- `core::docs::large::view::View`: LCOM4 3: {doc} {follow, forget, lines, missed, moved, row, top, wheel} {path}
- `core::docs::moves::Moves`: LCOM4 2: {answered, any, asked, from, goes_to, goes_under, held_after, held_over, held_writes, hold, last_name, now, rebase, release, sent_source, source_of, to, writes_after, writes_back} {tree_move, tree_under}
- `core::editor::geometry::Document`: LCOM4 4: {annotate, comment, generation, geometries, geometry, head, head_rows, kept, key, live, live_renders, reannotated, relive, renders, reserve, with_live} {body} {path} {version}
- `core::editor::writer::Writer`: LCOM4 3: {active, active_mut, annotated, annotations_asked, annotations_moved, ask_annotations, change_document, commented, document, drop_document, editor_mut, end_asks, external, float, geometries, held, held_hash, hold, holding, keep_saved, live_document, live_renders, moved, not_saved, not_written, on_screen, open_float, place_float, rebase, renders, saved, set_asks_external, set_mode, start_held, start_new, start_on, take, take_blocks, take_float, touch, unsaved_of, view_mut, write_document, written_docs, written_mut} {asks_external, editor, file, float_number, idle, last_edit, mode, path, saved_at, seen, view} {end_say, say, start_say}
- `core::hold::Hold`: LCOM4 3: {n} {pressed} {stopped}
- `core::lsp::Lsp`: LCOM4 2: {animates} {answer, answered, ask, begin, cancel, cancel_ask, enough_memory, event, fail, follow, indexing, indexing_of, keep_most, key_of, lang, latest, latest_mut, look, measure, name, other, other_runs, progress, ready, run_of, running, serves, set_state, shows, start_again, state, stop, stop_idle, sync_docs, time_out, update, waiting, wake_at, want_active, wants_text}
- `core::shared::items::Items`: LCOM4 2: {append, at, change, change_last, change_sized, changed, changed_since, changes_since, command_before, fronts, get, index, insert, is_empty, iter, iter_from, last, last_change, last_question, last_user, len, name_from, new_conversation, open_tools, place, push, running_run, shared, stamp, stamps, to_vec, told, tool} {number}
- `core::shared::At`: LCOM4 2: {since} {today}
- `core::side_chats::Side`: LCOM4 4: {fork, label, name, name_by} {input} {key} {waits}
- `core::terms_io::terminals::Terminals`: LCOM4 6: {alternate, any_running, busy, choose, close_ended, count, env, failed, finished, fit, fork_slot, free_terminal, fresh_for_quit, in_pane, messages, news, open, open_shell, pane, paste, pending, pid, put, quit_decided, resize, resize_pane, result, results, running, running_fork, screens, scroll, shell_env, shown, slot, slot_of_fork, started, state, stop_all, text, tick, touch, view, with_screen, write, zendo_id} {born} {command} {pressed} {quit_asked} {with_programs}
- `core::tips::Tips`: LCOM4 5: {config} {off, open, update} {picked} {status, tip} {with_config}
- `core::transcript::laid::memory::Memory`: LCOM4 2: {emptied} {gone}
- `core::transcript::thread::Thread`: LCOM4 2: {after_new, primed_for_next, question_waits, sent_lately, sent_lately_for_next, waiting} {asking, fit, follow, laid, push, settle}
- `core::transcript::threads::Threads`: LCOM4 2: {busy, cycle, entry, entry_in_test, follow, get, get_mut, index, keys, remove, rename, values, values_mut} {number}
- `core::ui::frame::Frame`: LCOM4 3: {buttons, chips, clear_buttons, clear_pane_buttons, clear_places, cover, hits, questions} {decor} {now}
- `core::ui::screen::ScreenLayout`: LCOM4 2: {editor_area, main, note_area, pane, panes, rows, terminal_size} {layer}
- `core::ui::write::write_shown::WriteRows`: LCOM4 3: {cursor_span} {line_row} {row}
- `docs::find_rules::FindRules`: LCOM4 3: {excluded, included, verdicts} {order} {page, rank_by_path, rank_by_text}
- `docs::notes::Store`: LCOM4 2: {load_all, load_all_busy, path_for} {rel}
- `docs::tree::listing::Node`: LCOM4 2: {at} {flatten, rows}
- `docs::tree::Tree`: LCOM4 3: {ask, base_name, base_of, can_show, change, changes_dir, collapse_all, drop_changes, error, expand_all, files, filter_label, found, group_files, group_rows, inputs, make_rows, moved_here, named, need, next_view, notes_rows, own_moves, reveal, reveal_later, rows, scan, scan_in, scan_wait, scanned, section_of, section_rows, set_base, set_own_moves, settle, shown_base, stale, stale_at, structured, take_changes, toggle, views, want, watched, worktree_rows} {scanning} {walking}
- `lsp::programs::System`: LCOM4 2: {check} {install}
- `music::Control`: LCOM4 3: {chimes} {failed, open, report} {playing}
- `music::synth::dsp::Env`: LCOM4 2: {active, busy, tick} {hit, start}
- `runtime::driver::Driver`: LCOM4 6: {alone, arrange, asks_now, clip, commands_of, composer, decor, deref, docs_msg, draw, draw_alone, draw_at, drawn_at, edge_scroll, editor, end_telemetry, ended_of, files, finish_at, freeze, input, input_at, look, look_at_board, move_asked, next_message, now, on_agent, on_focus, on_key, on_mouse, on_paste, pass, perform, perform_now, place_of, poll_find, poll_terminals, reader, scan_background_now, scan_if_due, screen, send, send_at, set_opener, set_telemetry, settle, settle_at, settle_find, settle_quit, step, stop_agent, take_clip, take_messages, telemetry, telemetry_mut, terminal_printed, terminal_text, tick, tree, waiting, went_to} {open_shell} {stop_all} {term_put} {term_write} {transcript}
- `runtime::find::worker::Worker`: LCOM4 3: {close, more, search, stop, walk} {halt} {poll, wait}
- `runtime::frames::Slot`: LCOM4 2: {close, lock, put, put_bytes, take} {write}
- `runtime::frames::Bytes`: LCOM4 2: {flush} {write}
- `runtime::terminal::frame::Writes`: LCOM4 2: {built, on_way, wrote} {drawn}
- `runtime::tree_walk::Walk`: LCOM4 2: {again, all, builder, folder, keeps, walk} {dirs}
- `runtime::tty::Shared`: LCOM4 3: {give_back, hold, is_back} {is_held} {waited}
- `runtime::tty::Tty`: LCOM4 2: {flush} {write}
- `session::codex_hooks::Hook`: LCOM4 2: {arg, hash} {key}
- `session::pty::Cli`: LCOM4 6: {drop, pid, printed, resize, scroll, stop, threads, with_recorder, with_screen, write} {id} {last_output} {looks} {want_ready} {watch}
- `setup::config::agent_env::AgentEnv`: LCOM4 2: {agents_error, sources} {shell_vars}
- `setup::config::UserConfig`: LCOM4 8: {copy} {edited, save_changes} {hint_model} {keymap, keymap_file, keymap_file_in, keymap_in, keymap_path} {name_model} {notes_repo, notes_repo_mut} {save_to} {stats}
- `setup::config::profile::Profile`: LCOM4 3: {command, entry_path, install_dir, installed, installed_version} {handoff_command} {names}
- `setup::config::read::Reader`: LCOM4 2: {add_to_row, block, block_key, problem, settings, take, torn} {lines_of_settings}
- `setup::config::trust_save::Record`: LCOM4 3: {fields, is} {inline} {table}
- `setup::doctor::lsp::Place`: LCOM4 2: {detected} {show}
- `setup::doctor::Out`: LCOM4 3: {fail, hint, line, more, ok, print, text, warn} {head} {paint}
- `setup::logs::Logs`: LCOM4 3: {fmt, get, is_empty, len, put, remove, rename} {save} {text}
- `setup::state::State`: LCOM4 3: {file} {forget_note, move_note, session, set_session, take_session} {text}
- `setup::sync::syncer::Worker`: LCOM4 2: {last, set, state, step, who} {with_locks}
- `tea_demo::core::app::save::Save`: LCOM4 2: {conflict} {failed, written}
- `tea_demo::core::board::tile::Tile`: LCOM4 2: {area, hue, update} {id}
- `telemetry::Telemetry`: LCOM4 3: {dir} {due, finish, finish_until, measure, record, send, tick, waiting} {every}
- `testing::waits::Signal`: LCOM4 2: {lock, set, set_within} {wait}
- `testing::waits::Stepped`: LCOM4 3: {end} {paused} {step}
- `text::decor::text::Chunks`: LCOM4 2: {fmt} {hashes, line, redo}
- `text::highlight::Carry`: LCOM4 2: {generation, line, run} {pieces, pieces_with}
- `text::ink::Ink`: LCOM4 2: {bg, bold, crossed, fg, italic, on_page, style, underlined} {chip}
- `text::ink::Row`: LCOM4 2: {filled, insert, lead, line, on_page, pieces, width, with_clock, with_kinds} {with_places}
- `text::markdown::kept::Kept`: LCOM4 2: {anchor_rows, annotate, annotation_at, annotations, apply, begin, block, block_count, block_of_line, block_of_word, block_rows, blocks_in, by_block, changed, code_part_end, code_rows, code_rows_in, code_runs, comment, comment_head, comments, count_parts, count_tail, counted, counts_changed, current_in, edges_same, edits, extend, fence_end, fences_from, finish, first_block, front_end, front_lines, is_code, keep_tail, kept_from, kept_tail, limit_now, line_count, lit_before, lit_block, live, next_changed, note_rows_in, note_tags, noted, notes_at, notes_of, now, open, own_changed, part, place_of_row, prefix, push_raw, put, put_spare, refence, rehash, rekey, rekeyed, remade, remade_now, remade_since, render, render_lit, render_stale, renders, reserve, restack, restate, resume, rewrap, row_of_line, row_of_place, rows, rows_in, run_hashes, run_of, run_text, share_owned, shift_docs, shift_notes, shifts, show_annotations, show_comments, shows_comment, skim_above, skim_before, skim_part, skim_rest, skim_to, skims, source, spared, stale, start_of, starts, state_at, sums, tags, tags_from, tags_moved, text, text_rows, text_rows_in, totals, touch, unrender, update, update_lines, view, walk, walk_change, walk_from, widened, width, window, window_at, words, wrap, wrapped_in} {id, named}
- `text::markdown::split::Parse`: LCOM4 3: {after_code, is_doc} {is_code} {light}
- `text::shared::Shared`: LCOM4 6: {and_new_line, capacity, deref, lines, place, reuse, start, trim_new_lines} {as_ref} {as_str} {eq} {fmt} {serialize}
