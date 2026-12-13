# The type graph of the app

Written by `tests/governance/app_graph.rs` with `ZENDO_UPDATE_GRAPH=1` (ADR 0040); do not change it by hand. The test compares the summary with the code, and `tests/graph-baseline.toml` holds the numbers that only go down. The full graph is `tests/app-graph.dot`.

## Summary

<!-- summary -->
| Key | Count |
| --- | ---: |
| `graph_cross_edges` | 1488 |
| `graph_core_cross_edges` | 1050 |
| `graph_split_structs` | 69 |
| `graph_foreign_reads` | 455 |
| `graph_core_to_io` | 437 |
<!-- end of summary -->

## Top modules of `src/`

An edge is the number of distinct pairs of nodes, of all kinds.

```mermaid
graph LR
    agent[agent] -->|2| mcp[mcp]
    agent[agent] -->|1| setup[setup]
    agent[agent] -->|1| text[text]
    atomic[atomic] -->|1| setup[setup]
    bin[bin] -->|4| runtime[runtime]
    board[board] -->|1| atomic[atomic]
    board[board] -->|3| core[core]
    board[board] -->|1| procs[procs]
    core[core] -->|63| agent[agent]
    core[core] -->|22| board[board]
    core[core] -->|131| docs[docs]
    core[core] -->|135| keys[keys]
    core[core] -->|43| lsp[lsp]
    core[core] -->|12| music[music]
    core[core] -->|7| procs[procs]
    core[core] -->|5| responsiveness[responsiveness]
    core[core] -->|46| session[session]
    core[core] -->|111| setup[setup]
    core[core] -->|2| telemetry[telemetry]
    core[core] -->|252| text[text]
    docs[docs] -->|3| atomic[atomic]
    docs[docs] -->|2| repo[repo]
    docs[docs] -->|1| runtime[runtime]
    docs[docs] -->|4| setup[setup]
    docs[docs] -->|9| text[text]
    lsp[lsp] -->|2| procs[procs]
    main[main] -->|1| atomic[atomic]
    main[main] -->|5| board[board]
    main[main] -->|7| core[core]
    main[main] -->|1| keys[keys]
    main[main] -->|1| mcp[mcp]
    main[main] -->|1| music[music]
    main[main] -->|2| repo[repo]
    main[main] -->|10| runtime[runtime]
    main[main] -->|33| setup[setup]
    main[main] -->|1| tea_demo[tea_demo]
    main[main] -->|1| telemetry[telemetry]
    mcp[mcp] -->|6| board[board]
    mcp[mcp] -->|3| core[core]
    mcp[mcp] -->|1| setup[setup]
    music[music] -->|2| core[core]
    music[music] -->|1| setup[setup]
    responsiveness[responsiveness] -->|3| keys[keys]
    responsiveness[responsiveness] -->|4| telemetry[telemetry]
    runtime[runtime] -->|11| agent[agent]
    runtime[runtime] -->|14| atomic[atomic]
    runtime[runtime] -->|6| board[board]
    runtime[runtime] -->|215| core[core]
    runtime[runtime] -->|104| docs[docs]
    runtime[runtime] -->|8| lsp[lsp]
    runtime[runtime] -->|3| music[music]
    runtime[runtime] -->|2| procs[procs]
    runtime[runtime] -->|3| repo[repo]
    runtime[runtime] -->|3| session[session]
    runtime[runtime] -->|30| setup[setup]
    runtime[runtime] -->|4| telemetry[telemetry]
    runtime[runtime] -->|36| text[text]
    session[session] -->|2| core[core]
    session[session] -->|1| mcp[mcp]
    session[session] -->|1| setup[setup]
    session[session] -->|1| text[text]
    setup[setup] -->|4| agent[agent]
    setup[setup] -->|20| atomic[atomic]
    setup[setup] -->|1| core[core]
    setup[setup] -->|10| docs[docs]
    setup[setup] -->|6| keys[keys]
    setup[setup] -->|18| lsp[lsp]
    setup[setup] -->|1| music[music]
    setup[setup] -->|6| repo[repo]
    setup[setup] -->|1| runtime[runtime]
    setup[setup] -->|2| session[session]
    setup[setup] -->|5| text[text]
    telemetry[telemetry] -->|1| keys[keys]
    telemetry[telemetry] -->|1| setup[setup]
    text[text] -->|17| core[core]
    text[text] -->|3| docs[docs]
    text[text] -->|1| setup[setup]
```

## Components of `src/core`

```mermaid
graph LR
    agent[agent] -->|6| board_link[board_link]
    agent[agent] -->|7| chat_input[chat_input]
    agent[agent] -->|5| hold[hold]
    agent[agent] -->|2| images[images]
    agent[agent] -->|4| jobs[jobs]
    agent[agent] -->|3| names[names]
    agent[agent] -->|16| root[root]
    agent[agent] -->|2| shared[shared]
    agent[agent] -->|6| side_chats[side_chats]
    agent[agent] -->|8| terms_io[terms_io]
    agent[agent] -->|3| titles[titles]
    agent[agent] -->|11| transcript[transcript]
    attention[attention] -->|1| shared[shared]
    board_link[board_link] -->|1| shared[shared]
    chat_input[chat_input] -->|12| shared[shared]
    docs[docs] -->|12| editor[editor]
    docs[docs] -->|51| root[root]
    docs[docs] -->|8| shared[shared]
    docs[docs] -->|4| tabs[tabs]
    editor[editor] -->|2| root[root]
    editor[editor] -->|5| shared[shared]
    jobs[jobs] -->|3| meta[meta]
    jobs[jobs] -->|3| recaps[recaps]
    jobs[jobs] -->|3| reviews[reviews]
    jobs[jobs] -->|3| root[root]
    lsp[lsp] -->|1| shared[shared]
    names[names] -->|2| shared[shared]
    picker[picker] -->|1| root[root]
    root[root] -->|125| agent[agent]
    root[root] -->|12| attention[attention]
    root[root] -->|16| background[background]
    root[root] -->|8| base_pick[base_pick]
    root[root] -->|12| board_link[board_link]
    root[root] -->|66| chat_input[chat_input]
    root[root] -->|14| codex_trust[codex_trust]
    root[root] -->|167| docs[docs]
    root[root] -->|151| editor[editor]
    root[root] -->|5| help[help]
    root[root] -->|7| hold[hold]
    root[root] -->|6| images[images]
    root[root] -->|13| jobs[jobs]
    root[root] -->|6| key_seq[key_seq]
    root[root] -->|28| lsp[lsp]
    root[root] -->|7| meta[meta]
    root[root] -->|6| music[music]
    root[root] -->|3| names[names]
    root[root] -->|31| nav[nav]
    root[root] -->|23| picker[picker]
    root[root] -->|7| recaps[recaps]
    root[root] -->|4| reviews[reviews]
    root[root] -->|158| shared[shared]
    root[root] -->|10| side[side]
    root[root] -->|21| side_chats[side_chats]
    root[root] -->|8| status[status]
    root[root] -->|6| syntax_ask[syntax_ask]
    root[root] -->|17| tabs[tabs]
    root[root] -->|23| terms_io[terms_io]
    root[root] -->|9| tips[tips]
    root[root] -->|9| titles[titles]
    root[root] -->|57| transcript[transcript]
    root[root] -->|8| version[version]
    root[root] -->|11| watch_limit[watch_limit]
    side_chats[side_chats] -->|4| shared[shared]
    tabs[tabs] -->|4| shared[shared]
    terms_io[terms_io] -->|3| shared[shared]
    transcript[transcript] -->|1| root[root]
    transcript[transcript] -->|35| shared[shared]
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
| `core::app::files_state::Files` | 51 | 6 | 0.89 |
| `runtime::driver::Driver` | 51 | 0 | 1.00 |
| `core::agent::Agent` | 40 | 65 | 0.38 |
| `core::app::cmd::Cmd` | 40 | 85 | 0.32 |
| `core::app::msg::Msg` | 40 | 37 | 0.52 |
| `core::docs::Docs` | 38 | 95 | 0.29 |
| `text::markdown::kept::Kept` | 37 | 15 | 0.71 |
| `core::app::App` | 34 | 151 | 0.18 |
| `core::chat_input::composer::Composer` | 33 | 5 | 0.87 |
| `core::docs::large::owner::Large` | 27 | 3 | 0.90 |
| `core::app::find::model::Find` | 26 | 1 | 0.96 |
| `core::lsp::Lsp` | 26 | 4 | 0.87 |
| `runtime::executor::Executor` | 25 | 6 | 0.81 |
| `docs::tree::Tree` | 24 | 1 | 0.96 |
| `runtime::guard::Asked` | 24 | 1 | 0.96 |
| `text::editor::Editor` | 22 | 13 | 0.63 |
| `core::app::chat_view::ChatView` | 21 | 2 | 0.91 |
| `core::app::shown::Shown` | 20 | 7 | 0.74 |
| `lsp::conn::Conn` | 20 | 1 | 0.95 |
| `core::editor::writer::Writer` | 19 | 4 | 0.83 |

## Cohesion of the top modules

| Group | Cohesion | Inner | All | Leaving edges by target |
| --- | ---: | ---: | ---: | --- |
| `mcp` | 0.00 | 0 | 10 | board: Ctx, Journal, fn; core/shared: fn; core/side_chats: fn; core/transcript: fn; setup: fn |
| `main` | 0.05 | 3 | 66 | atomic: fn; board: Journal, Watch, fn; core/root: App, Config, Config.agent_env, Config.notes_repo, Config.offline, Config.root, Config.user_config, Machine, fn; keys: fn; mcp: fn; music: Output; repo: Limits, fn; runtime: Restore, Start, fn; setup: AgentEnv, AgentEnv.off, AgentEnv.sources, Answers, Command, DoctorFlags, NotesRepo, Owner, Paths, Syncer, Terminal, UserConfig, fn; tea_demo: fn; telemetry: Telemetry |
| `runtime` | 0.41 | 303 | 742 | agent: AgentHandle, Api, Cmd, Event, fn; atomic: fn; board: Beat, How, Journal, fn; core/agent: Msg; core/background: Background.list; core/board_link: Again, BoardAsk, BoardNews, BoardWatch, BoardWatch.dir, BoardWatch.posts, BoardWatch.repo, BoardWatch.sessions; core/chat_input: Msg, Out; core/codex_trust: Ask; core/docs: Base, Check, Check.block, Check.first, Check.stamp, Check.sums, Docs.moves_waiting, Docs.texts_in_no_file, Docs.writes, Docs.writes_held_by_moves, Draft, Failure, LargeCmd, LargeMsg, Msg, Saved, Scan, Scan.index, Scan.stamp, Scan.sums, Sized, Stamp, Stamp.file, Stamp.len, Waiting, Written; core/editor: Msg; core/lsp: Key.checkout, Key.language, Looked, LspCmd, News, Run, Run.clone, Run.key, Wanted, Wanted.command, Wanted.limits, Wanted.options, Wanted.run; core/music: Msg; core/root: App, App.bg, App.cfg, App.docs, App.quit, App.screen, BaseHash, Caret, Caret.block, Caret.color, Cmd, Cmd.asks, Cmd.at, Commands, Config, Config.agent_env, Config.root, Config.user_config, Diffed, FileOp, FindCmd, FloatButton, Focus, ForkAsk, Found, KeyTarget, KeysNow, LinkAsk, LinkAsk.dirs, LinkAsk.doc, LinkAsk.found, LinkAsk.notes, Machine, Msg, Own, PasteInto, Pointed, Reconcile, Refusal, Saved, Setting, Side, Sub, Target, Task, Told, Under, Version, Versions, Visible, Why, Wrap, fn; core/shared: At, At.instant, Ticket; core/syntax_ask: SyntaxMsg; core/tabs: Facts, Files, Files.checkout, Files.tabs, Nested; core/terms_io: Msg, TermCmd; core/tips: Msg; core/transcript: Msg; docs: Answer, Ask, Ask.text, AtBase, BaseSaid, Bases, Bases.dirs, Bases.doc, Bases.home, Bases.notes, Change, ChangeKind, DirAsk, FindRules, Found, Hit, Look, Look.branches, Look.exist, Look.notes, Look.number, Look.open, Look.root, Look.sessions, Look.stamp, Made, Opened, Opening, Out, PathQuery, Rev, Scan, Scan.clone, Scan.root, Scan.want, Scanned, Seen, Snippet, Source, Stamp, Store, StructureNow, View, Want, fn; lsp: Cmd, Event, Language, Start, fn; music: Output, Player, Player.ask; procs: fn; repo: fn; session: Resume, Sessions, Sessions.finish, Sessions.news, Sessions.notify, Sessions.open, Sessions.open_shell, Sessions.paste, Sessions.printed, Sessions.put, Sessions.screens, Sessions.scroll, Sessions.size, Sessions.stop_all, Sessions.tell, Sessions.text, Sessions.watch, Sessions.write, fn; setup: AgentEnv.sources, Answers, Logs, Recipes, Sources, State, Syncer, System, UserConfig, fn; telemetry: Telemetry, Telemetry.finish, Telemetry.finish_until, Telemetry.record, Telemetry.tick; text: CodeKinds, CodeKinds.clone, CodeKinds.is_code, Config, DateFormat, Decor, Diff, DiffAsk, DiffAsk.key, DiffAsk.label, DiffAsk.new, DiffAsk.old, DiffAsk.path, DiffAsk.width, Engine, Found, Kept, LineIndex, LineIndex.block, LineIndex.bytes, LineIndex.push, LineIndex.shrink_to_fit, Region, Selection, Selection.chat, Selection.region, Shared, Syntaxes, Syntaxes.install, Target, fn |
| `responsiveness` | 0.53 | 8 | 15 | keys: Pane, fn; telemetry: Event, Trigger |
| `bin` | 0.60 | 6 | 10 | runtime: Restore, Writer, fn |
| `telemetry` | 0.80 | 8 | 10 | keys: Pane; setup: fn |
| `core` | 0.83 | 4001 | 4830 | agent: Api, Attachment, Choice, Cmd, Command, DiffView, Event, Pick, Question, ToolInfo, ToolInfo.error, ToolInfo.exit, ToolInfo.input, ToolInfo.output, ToolInfo.place, ToolState, ToolState.ended, fn; board: End, Event, How, Line, Msg, Msg.from, SessionInfo, State, State.apply, State.choice, State.history, State.live_posts, State.msg, State.msgs, State.pending, State.taken, State.taken_as, fn; docs: Answer, Ask, AtBase, BaseSaid, ChangeKind, DirAsk, FindRules, FindRules.order, FindRules.page, Found, Hit, Kind, Look, Note, Note.created, Note.modified, Note.path, Note.title, Opened, Opening, Order, Order.other, Out, RecapInput, RecapInput.commit, RecapInput.head, RecapInput.rel, RecapInput.text, Rev, Row, Row.depth, Row.kind, Row.name, Row.rel, Row.section, Scan, Scanned, Seen, Seen.absent, Seen.backups, Seen.branches, Seen.git, Seen.notes, Seen.number, Seen.open, Seen.prompt, Seen.repo, Seen.stamps, Seen.structure, Seen.worktrees, Snippet, Snippet.hits, Snippet.text, Source, Stamp, Store, Store.dir, Store.rel, Store.root, Structure, StructureNow, StructureNow.issues, StructureNow.seen, StructureNow.structure, Tree, Tree.change, Tree.collapse_all, Tree.deleted, Tree.expand_all, Tree.files, Tree.find, Tree.find_regex, Tree.hint_until, Tree.main_checkout, Tree.moved_here, Tree.next_view, Tree.notes, Tree.notes_view, Tree.reveal, Tree.root, Tree.rows, Tree.scan, Tree.scan_in, Tree.scan_wait, Tree.scanned, Tree.scroll, Tree.sel, Tree.set_base, Tree.set_own_moves, Tree.settle, Tree.stale, Tree.stale_at, Tree.structure, Tree.toggle, Tree.view, Tree.watched, Tree.worktree, View, View.is_worktree, View.name, fn; keys: Clash, Key, KeySeq, Keymap, Keymap.act, Keymap.first, Keymap.get, Keymap.get_or_plain, Keymap.has_default_key, Keymap.hint, Keymap.key, Keymap.keys_of, Keymap.legacy, Pane, fn; lsp: Access, Answer, CallItem, Choice, Cmd, Kind, Language, Language.command, Limits, Listed, Occurrence, Occurrence.access, Place, Place.column, Place.line, Place.path, Place.text, Symbol, Symbol.container, Symbol.item, Symbol.name, Symbol.place, fn; music: Ask, Music, Music.ask_pending, Music.asking, Music.config, Music.state, Output, State; procs: Proc, fn; responsiveness: Responsiveness, Responsiveness.drawn, Responsiveness.end, Responsiveness.framed, Responsiveness.frames, Responsiveness.input, Responsiveness.ran, Responsiveness.take, Stamp, Work; session: Command, Fact, Message, News, News.ended, News.facts, News.finished, News.messages, Output, Output.done, Output.dropped, Output.exit, Snap, State, fn; setup: AgentEnv, AgentEnv.agents_error, AgentEnv.off, AgentEnv.profile, AgentEnv.shell_vars, AgentEnv.sources, AgentEnv.trusted, AgentEnv.untrusted, AgentEnv.vars, DraftChip, Font, History, History.at, History.list, History.merge, History.places, History.push, InputDraft, InputDraft.about, InputDraft.chips, InputDraft.context, InputDraft.default, InputDraft.text, Kind, LastDoc, LastDoc.path, Logs, Names, NotesRepo, Opened, Profile, Recap, SavedChip, Sent, Sent.chips, Sent.text, Snapshot, Sources, State, State.code_column, State.column, State.drafts, State.file, State.files, State.forget_note, State.fork_numbers, State.history, State.move_note, State.moves, State.names, State.recent, State.session, State.session_docs, State.session_tabs, State.set_session, State.show_recap, State.take_session, State.text, State.theme, State.threads, State.tree, State.tree_all, State.tree_view, State.widths, Tabs, Tabs.active, Tabs.clock, Tabs.docs, Tabs.history, Tabs.used, UserConfig, UserConfig.auto_recap, UserConfig.find, UserConfig.highlight, UserConfig.keymap, UserConfig.lsp, UserConfig.music, UserConfig.sound, UserConfig.tips, UserConfig.width, Visit, fn; telemetry: Event, Trigger; text: Annotation, Ask, BlockState, BlockView, BlockView.above, BlockView.code, BlockView.line, BlockView.line_rows, BlockView.lines, BlockView.row, BlockView.rows, BlockView.src, BlockView.starts, BlockView.state, BlockView.text, Code, Code.paint, CodeKinds, DateFormat, DateKey, Decor, Decor.is_empty, DeltaText, DiffAsk, Dir, Editor, Editor.anchor, Editor.as_own_document, Editor.clone, Editor.col, Editor.date, Editor.dirty, Editor.in_fence, Editor.is_empty, Editor.lines, Editor.logged_again, Editor.move_to_end, Editor.opens_fence, Editor.row, Editor.take, Editor.text, Editor.trim_text_end, Editor.type_str, Editor.version, Editor.want_x, Edits, Edits.memory, Field, Field.key, Field.set, Field.text, Field.trim, Found, Hue, Ink, Kept, Kept.anchor_rows, Kept.annotate, Kept.block_of_word, Kept.comment, Kept.live, Kept.remade, Kept.renders, Kept.reserve, Kept.view, Kind, Line, LineIndex, LineIndex.block, LineIndex.lines, Lit, Live, Live.block, Live.line, Live.row, Live.rows, Live.words, Live.words_before, Loglet, Mark, Piece, Place, Range, Read, Read.bytes, Read.kind, Refused, Region, Remade, Remade.from, Remade.to, Rendered.lines, Rendered.words, Row, Row.clock, Row.fill, Row.text, Selection, Selection.anchor, Selection.head, Selection.rect, Selection.region, Shape, Shape.budget, Shared, SoftStop, SoftStop.step, Target, Typed, Windows, fn |
| `docs` | 0.85 | 109 | 128 | atomic: fn; repo: fn; runtime: fn; setup: Problem, fn; text: CodeKinds, Field, Hue, Ink, Row, Shared, Shared.clone, Shared.contains, Shared.split_whitespace, fn |
| `setup` | 0.86 | 459 | 533 | agent: Cmd, Event; atomic: fn; core/version: fn; docs: FindConfig, Issue, Structure, fn; keys: KeySeq, KeySpec, Keymap, Pane; lsp: Choice, Entry, Entry.off, Entry.on, Language, Language.command, Language.install, Language.name, Programs, Server, System, fn; music: fn; repo: Limits, fn; runtime: fn; session: Command, fn; text: Config, Loglet, Shared |
| `atomic` | 0.91 | 10 | 11 | setup: fn |
| `board` | 0.94 | 75 | 80 | atomic: fn; core/shared: fn; procs: fn |
| `session` | 0.95 | 86 | 91 | core/shared: fn; mcp: fn; setup: fn; text: fn |
| `agent` | 0.95 | 72 | 76 | mcp: fn; setup: Kind; text: fn |
| `text` | 0.96 | 453 | 474 | core/root: Fast, Theme, Theme.acc, Theme.acc2, Theme.add, Theme.bg, Theme.del, Theme.dim, Theme.fg, Theme.line, Theme.panel, Theme.sel, fn; docs: fn; setup: fn |
| `music` | 0.97 | 88 | 91 | core/music: Msg, Out; setup: UserConfig, UserConfig.music |
| `lsp` | 0.98 | 92 | 94 | procs: fn |
| `keys` | 1.00 | 39 | 39 |  |
| `procs` | 1.00 | 6 | 6 |  |
| `repo` | 1.00 | 1 | 1 |  |
| `tea_demo` | 1.00 | 320 | 320 |  |
| `test_folder` | 1.00 | 1 | 1 |  |

## Cohesion of the components of `src/core`

| Group | Cohesion | Inner | All | Leaving edges by target |
| --- | ---: | ---: | ---: | --- |
| `music` | 0.00 | 0 | 2 | music: Ask, Output |
| `agent` | 0.06 | 5 | 82 | agent: Attachment, Cmd, Command, fn; core/board_link: BoardLink, Msg, Out, fn; core/chat_input: Msg, Out; core/hold: Hold, Msg, Out, fn; core/images: Out, fn; core/jobs: Jobs, Msg, Out; core/names: Msg, Names, Out; core/root: AgentLink, AgentLink.name_model, ChatPane, ChatView, Cmd, Msg, Out; core/shared: fn; core/side_chats: Msg, Out, SideChats, fn; core/terms_io: Msg, Out, Terminals, Terminals.choose, Terminals.slot_of_fork, Terminals.zendo_id, fn; core/titles: Msg, Out, Titles; core/transcript: Msg, Out, Threads, fn |
| `jobs` | 0.14 | 2 | 14 | core/meta: Metadata, Msg, Out; core/recaps: Msg, Out, Recaps, Recaps.reads; core/reviews: Msg, Out, Reviews; core/root: RecapJob |
| `help` | 0.33 | 1 | 3 | keys: Pane |
| `key_seq` | 0.38 | 6 | 16 | keys: Key, Keymap, Pane |
| `transcript` | 0.39 | 49 | 127 | agent: Attachment, Pick, ToolInfo.error, ToolInfo.exit, ToolInfo.input, ToolInfo.output, ToolInfo.place, ToolState, ToolState.ended; core/root: fn; core/shared: Ask, Ask.at, Ask.cursor, Ask.done, Ask.picks, Ask.questions, Ask.request, At, At.instant, Item, Items, Items.change_last, Items.clone, Items.get, Items.last_question, Items.push, Items.running_run, Outgoing, Outgoing.attach, Outgoing.command, Outgoing.n, Outgoing.question, Outgoing.reads, Outgoing.sent, Outgoing.text, ToolUse, ToolUse.id, ToolUse.info, ToolUse.kind, ToolUse.open, ToolUse.started, ToolUse.state, ToolUse.title, fn; session: Message, State, fn; text: Code, Code.paint, Hue, Ink, Lit, Place, Row, Row.clock, Row.fill, fn |
| `terms_io` | 0.39 | 12 | 31 | core/shared: Programs, Programs.handoff, Programs.home, Programs.shell, fn; session: Command, Fact, Message, News, News.ended, News.facts, News.finished, News.messages, Output, Snap, State, fn |
| `attention` | 0.40 | 2 | 5 | core/shared: fn; session: fn; setup: UserConfig, UserConfig.sound |
| `side_chats` | 0.46 | 6 | 13 | board: fn; core/shared: Outgoing, fn |
| `docs` | 0.47 | 93 | 199 | core/editor: Msg, Out, Writer, Writer.unsaved_of, Writer.written_docs, fn; core/root: BaseHash, Cmd, Conflicts, Conflicts.holds, Conflicts.text_of_zendo, Effect, FileOp, Files, Files.body_of, Files.current, Files.notes, Files.shared_body_of, Files.text_of, Files.waiting_load, LogsMsg, Msg, Out, Task, Work, Writes, Writes.held_paths, Writes.new_again, Writes.runs, Writes.text_of, Writes.unsaved, Writes.waiting_paths, Writes.waits, fn; core/shared: Latest, Latest.cancel, Latest.edit, Latest.is_waiting, Latest.resolve, Latest.start, Latest.value, Ticket; core/tabs: Msg, Out, Tabs; docs: Note; setup: Logs, Tabs; text: Edits, Edits.memory, Kind, Line, LineIndex, LineIndex.block, LineIndex.lines, Piece, Read, Read.bytes, Read.kind, Refused, Shape, Shape.budget, Shared, Typed, Windows, fn |
| `chat_input` | 0.53 | 35 | 66 | agent: Attachment, Command; core/shared: Chip, Chip.attach, Chip.context, Chip.label, Latest, Latest.cancel, Latest.resolve, Latest.start, Ticket, fn; docs: Opened; setup: DraftChip, InputDraft, InputDraft.about, InputDraft.chips, InputDraft.context, InputDraft.default, InputDraft.text, SavedChip, Sent, Sent.chips, Sent.text; text: DateFormat, DateKey, Editor, Editor.clone, Editor.col, Editor.dirty, Editor.in_fence, Editor.is_empty, Editor.lines, Editor.move_to_end, Editor.opens_fence, Editor.row, Editor.take, Editor.text, Editor.type_str, fn |
| `board_link` | 0.54 | 14 | 26 | board: End, Event, How, Line, Msg, SessionInfo, State, State.apply, State.choice, State.history, State.live_posts, State.msg, State.msgs, State.pending, State.taken, State.taken_as, fn; core/shared: fn |
| `base_pick` | 0.55 | 12 | 22 | docs: Answer, Ask, Found, fn; text: Field, Field.key, Field.set, Field.text, Typed |
| `background` | 0.56 | 5 | 9 | procs: Proc, fn; session: fn |
| `recaps` | 0.57 | 4 | 7 | docs: RecapInput |
| `root` | 0.57 | 2222 | 3879 | agent: Api, Attachment, Choice, Cmd, Command, DiffView, Event, Question, fn; board: Msg, Msg.from, SessionInfo, fn; core/agent: Agent, Agent.board, Agent.chat, Agent.cli, Agent.hold, Agent.jobs, Agent.link, Agent.names, Agent.sides, Agent.threads, Agent.titles, Agent.view, Msg, Out, fn; core/attention: Attention, Attention.blinking, Attention.blinks, Attention.focused, Attention.since, Attention.sound, Msg, Out; core/background: Background, Background.list, Background.of, Background.open, Bg, Msg, Out, fn; core/base_pick: BasePick, BasePick.armed, BasePick.window, Label, Msg, Out, Stage, Window; core/board_link: BoardNews, BoardWatch, Cmd, Msg, Out, Session; core/chat_input: ChipMove, ChipView, Composer, Msg, Out, Question, Question.doc, Question.shown, Question.text, Question.with_doc, fn; core/codex_trust: Answer, Ask, CodexTrust, CodexTrust.answer, CodexTrust.answer_recipe, CodexTrust.answers, CodexTrust.ask, CodexTrust.ask_recipe, CodexTrust.asking, CodexTrust.asking_recipe, CodexTrust.config, CodexTrust.pending, CodexTrust.set_busy, CodexTrust.take_waiting, CodexTrust.wait, Start, Start.n, Start.prompt, Told; core/docs: Docs, Docs.all_tabs, Docs.as_now, Docs.conflicts, Docs.files, Docs.held_after, Docs.large, Docs.large_view, Docs.load_from_before, Docs.logs, Docs.moves_from, Docs.moves_into, Docs.moves_refused, Docs.moves_under, Docs.moves_wait, Docs.tabs, Docs.texts_in_no_file, Docs.tree_moves_under, Docs.work, Docs.writer, Docs.writes, Edit, Follow, Large, LargeCmd, LargeEvent, LargeMsg, Move, Msg, Out, Part, Row, Saved, Sized, Step, View, Waiting, Waiting.file, Waiting.kept, fn; core/editor: Annotated, Body, Change, Column.get, Comments, Flags, Geometry, Geometry.code, Geometry.head, Geometry.kept, Geometry.key, Geometry.note, Geometry.rows, Geometry.text, LineRows, Mode, Msg, Out, Pass, Reader, Say, TextPlace, TextPlace.anchor, TextPlace.cursor, TextPlace.in_head, TextPlace.lead, Texts, fn; core/help: KeyHelp, KeyHelp.file, KeyHelp.pane, Msg; core/hold: Msg, fn; core/images: ImageNames, Msg, Out, fn; core/jobs: Msg, Out; core/key_seq: KeySeq, KeySeq.follows, Msg, Seq; core/lsp: Held, Key, Lsp, Lsp.animates, Lsp.answer, Lsp.indexing, Lsp.indexing_of, Lsp.ready, Lsp.running, Lsp.serves, Lsp.shows, Lsp.state, Lsp.wake_at, Lsp.wants_text, LspCmd, Msg, News, Other, Out, Seen, Shows, State, Want, Wanted; core/meta: Meta, Msg, Out, fn; core/music: Msg, Out; core/names: Msg, Out, fn; core/nav: At, Focused, Here, Landed, Landed.item, Landed.name, Msg, Name, Name.line, Nav, Nav.comments, Nav.hover, Nav.landed, Nav.occ, Nav.waits, Out, Seen, Shown, Spot, fn; core/picker: Msg, Out, ThemePicker, ThemePicker.index, ThemePicker.open; core/recaps: Msg, Out; core/reviews: Msg, Out, Review; core/shared: Ask, At, At.instant, At.local, At.since, At.today, Chip, Item, Items, Items.command_before, Latest, Latest.cancel, Latest.edit, Latest.is_waiting, Latest.resolve, Latest.start, Latest.value, Latest.waiting, Outgoing, Outgoing.fresh, Outgoing.question, Outgoing.text, Programs, Programs.clone, Ticket, ToolUse, fn; core/side: Class, Msg, Side, SidePanels, fn; core/side_chats: Msg, Out, fn; core/status: Msg, Status, Status.ends_at, Status.flash; core/syntax_ask: SyntaxAsk, SyntaxAsk.asking, SyntaxAsk.due, SyntaxMsg, SyntaxOut; core/tabs: Facts, Files, Msg, Out, Tabs, Whose, fn; core/terms_io: Msg, Out, TermCmd, Terminals; core/tips: Msg, Out, Tips, Tips.open, Tips.status, fn; core/titles: Msg, Out, TitleJob, TitleJob.old, TitleJob.opened, fn; core/transcript: Choice, Frozen, Frozen.items, Frozen.laid, ItemInks, ItemInks.rows, Laid, Msg, Out, RowPlace, Thread, Thread.items, Threads, fn; core/version: Msg, Out, Update, Update.latest; core/watch_limit: Answer, Ask, Msg, Out, WatchLimit, WatchLimit.asking; docs: Answer, Ask, AtBase, BaseSaid, ChangeKind, DirAsk, FindRules, FindRules.order, FindRules.page, Hit, Kind, Look, Note, Note.created, Note.modified, Note.path, Note.title, Opened, Opening, Order, Order.other, Out, RecapInput, RecapInput.commit, RecapInput.head, RecapInput.rel, RecapInput.text, Rev, Row, Row.depth, Row.kind, Row.name, Row.rel, Row.section, Scan, Scanned, Seen, Seen.absent, Seen.backups, Seen.branches, Seen.git, Seen.notes, Seen.number, Seen.open, Seen.prompt, Seen.repo, Seen.stamps, Seen.structure, Seen.worktrees, Snippet, Snippet.hits, Snippet.text, Source, Stamp, Store, Store.dir, Store.rel, Store.root, Structure, StructureNow, StructureNow.issues, StructureNow.seen, StructureNow.structure, Tree, Tree.change, Tree.collapse_all, Tree.deleted, Tree.expand_all, Tree.files, Tree.find, Tree.find_regex, Tree.hint_until, Tree.main_checkout, Tree.moved_here, Tree.next_view, Tree.notes, Tree.notes_view, Tree.reveal, Tree.root, Tree.rows, Tree.scan, Tree.scan_in, Tree.scan_wait, Tree.scanned, Tree.scroll, Tree.sel, Tree.set_base, Tree.set_own_moves, Tree.settle, Tree.stale, Tree.stale_at, Tree.structure, Tree.toggle, Tree.view, Tree.watched, Tree.worktree, View, View.is_worktree, View.name, fn; keys: Clash, Key, KeySeq, Keymap, Keymap.act, Keymap.first, Keymap.get, Keymap.get_or_plain, Keymap.has_default_key, Keymap.hint, Keymap.key, Keymap.keys_of, Keymap.legacy, Pane, fn; lsp: Access, Answer, Cmd, Kind, Occurrence, Occurrence.access, Place, Place.column, Place.line, Place.path, Place.text, Symbol, Symbol.container, Symbol.item, Symbol.name, Symbol.place, fn; music: Ask, Music, Music.ask_pending, Music.asking, Music.config, Music.state, State; procs: Proc, fn; responsiveness: Responsiveness, Responsiveness.drawn, Responsiveness.end, Responsiveness.framed, Responsiveness.frames, Responsiveness.input, Responsiveness.ran, Responsiveness.take, Stamp, Work; session: Command, Message, News, Output, Output.done, Output.dropped, Output.exit, Snap, State, fn; setup: AgentEnv, AgentEnv.agents_error, AgentEnv.off, AgentEnv.profile, AgentEnv.shell_vars, AgentEnv.sources, AgentEnv.trusted, AgentEnv.untrusted, AgentEnv.vars, Font, History.list, History.merge, History.push, InputDraft, Kind, LastDoc, Logs, Names, NotesRepo, Opened, Profile, Recap, Snapshot, Sources, State, State.code_column, State.column, State.drafts, State.file, State.files, State.forget_note, State.fork_numbers, State.history, State.move_note, State.moves, State.names, State.recent, State.session, State.session_docs, State.session_tabs, State.set_session, State.show_recap, State.take_session, State.text, State.theme, State.threads, State.tree, State.tree_all, State.tree_view, State.widths, UserConfig, UserConfig.auto_recap, UserConfig.find, UserConfig.highlight, UserConfig.keymap, UserConfig.lsp, UserConfig.music, UserConfig.sound, UserConfig.tips, UserConfig.width, fn; telemetry: Event, Trigger; text: Ask, BlockState, BlockView, BlockView.above, BlockView.code, BlockView.line, BlockView.line_rows, BlockView.lines, BlockView.row, BlockView.rows, BlockView.src, BlockView.starts, BlockView.state, BlockView.text, CodeKinds, DateFormat, DateKey, Decor, Decor.is_empty, DeltaText, DiffAsk, Dir, Editor, Field, Field.set, Field.trim, Found, Hue, Ink, Kept, Kept.block_of_word, Kept.view, Lit, Live, Live.block, Live.line, Live.row, Live.rows, Live.words, Live.words_before, Loglet, Mark, Place, Range, Region, Rendered.lines, Rendered.words, Row, Row.text, Selection, Selection.anchor, Selection.head, Selection.rect, Selection.region, Shape, Shared, SoftStop, SoftStop.step, Target, Typed, fn |
| `editor` | 0.63 | 66 | 105 | core/root: fn; core/shared: Latest, Latest.cancel, Latest.is_waiting, Latest.resolve, Latest.start, Ticket; text: Annotation, DateFormat, DateKey, Dir, Editor, Editor.anchor, Editor.as_own_document, Editor.col, Editor.date, Editor.dirty, Editor.lines, Editor.logged_again, Editor.row, Editor.trim_text_end, Editor.version, Editor.want_x, Kept, Kept.anchor_rows, Kept.annotate, Kept.comment, Kept.live, Kept.remade, Kept.renders, Kept.reserve, Live, Loglet, Mark, Range, Remade, Remade.from, Remade.to, Shared, SoftStop, SoftStop.step, fn |
| `tabs` | 0.66 | 21 | 32 | core/shared: Latest, Latest.resolve, Latest.start, Latest.value, Latest.waiting, Ticket; setup: History, History.at, History.places, LastDoc, LastDoc.path, Tabs, Tabs.active, Tabs.clock, Tabs.docs, Tabs.history, Tabs.used, Visit |
| `picker` | 0.67 | 2 | 3 | core/root: fn |
| `shared` | 0.67 | 14 | 21 | agent: Attachment, Pick, Question, ToolInfo, ToolState; session: Command |
| `names` | 0.71 | 5 | 7 | core/shared: Item, Items |
| `lsp` | 0.76 | 42 | 55 | core/shared: Latest; lsp: Answer, Choice, Cmd, Kind, Language, Language.command, Limits, Listed, fn |
| `nav` | 0.84 | 49 | 58 | lsp: CallItem, Kind, Occurrence; text: Row, fn |
| `codex_trust` | 1.00 | 1 | 1 |  |
| `hold` | 1.00 | 3 | 3 |  |
| `images` | 1.00 | 3 | 3 |  |
| `meta` | 1.00 | 6 | 6 |  |
| `reviews` | 1.00 | 4 | 4 |  |
| `side` | 1.00 | 6 | 6 |  |
| `status` | 1.00 | 2 | 2 |  |
| `syntax_ask` | 1.00 | 3 | 3 |  |
| `tips` | 1.00 | 3 | 3 |  |
| `titles` | 1.00 | 8 | 8 |  |
| `version` | 1.00 | 3 | 3 |  |
| `watch_limit` | 1.00 | 6 | 6 |  |

## Cohesion of the modules

Lowest first; a target is a type, or `Type.member` for a read.

| Group | Cohesion | Inner | All | Leaving edges by target |
| --- | ---: | ---: | ---: | --- |
| `agent::api::cli` | 0.00 | 0 | 3 | agent: Api, Api.effort, Api.env, Api.model, Api.path, Image, fn |
| `agent::sessions` | 0.00 | 0 | 4 | agent: Event, Shared, Shared.keys, Shared.loading, fn; mcp: fn |
| `bin::zendo-mock-panic::main` | 0.00 | 0 | 4 | runtime: Restore, Writer, fn |
| `board` | 0.00 | 0 | 1 | procs: fn |
| `board::compact` | 0.00 | 0 | 6 | board: Event, Line, Msg, State, State.msgs, State.posts, fn |
| `board::deliver` | 0.00 | 0 | 3 | board: Kind.initiation, Kind.name, Msg, Msg.from, Msg.in_reply_to, Msg.kind, Msg.status, Msg.to, fn |
| `board::ids` | 0.00 | 0 | 1 | core/shared: fn |
| `board::state` | 0.00 | 0 | 11 | board: End, Event, How, Kind.initiation, Line, Line.at, Line.ev, Msg, Msg.from, Msg.id, Msg.kind, Msg.reply_to, Msg.repo, Msg.to, PostState, fn; core/shared: fn |
| `board::tools_posts` | 0.00 | 0 | 11 | board: Ctx, Ctx.journal, Ctx.repo, Ctx.session, Event, Journal.beats, Journal.last_beat, Journal.now, Journal.state, Post, PostState, PostState.end, State, fn; core/shared: fn |
| `core::agent::view` | 0.00 | 0 | 7 | core/root: ChatView, Msg, Out; core/transcript: Msg, Out, Threads, fn |
| `core::app::after` | 0.00 | 0 | 15 | core/agent: Agent.cli, Agent.link, Agent.threads; core/docs: Docs.writer; core/editor: Pass; core/root: App, App.agent, App.cfg, App.docs, App.keys, App.now, App.state, Config.agent, fn; core/shared: At.instant, fn; core/transcript: fn; keys: Keymap.key, Pane; setup: State.session; text: Place, Row |
| `core::app::app_config` | 0.00 | 0 | 3 | core/shared: Programs; setup: AgentEnv, AgentEnv.profile, NotesRepo |
| `core::app::at_keys` | 0.00 | 0 | 17 | agent: Attachment; core/agent: Msg; core/chat_input: Msg, Out; core/docs: Docs.files; core/root: App, App.cfg, App.docs, App.keys, Cmd, Commands, Config.root, Effect, Msg, fn; keys: Keymap.get, Keymap.get_or_plain |
| `core::app::attention` | 0.00 | 0 | 24 | core/agent: Agent.cli, Agent.view, Msg; core/attention: Attention.blinks, Attention.focused, Msg, Out; core/docs: Docs.writer; core/editor: Mode; core/music: Msg; core/picker: ThemePicker.open; core/root: App, App.agent, App.attention, App.cfg, App.docs, App.now, App.picker, App.state, Cmd, Commands, Config.agent_env, Setting, fn; core/shared: At.instant, fn; core/terms_io: Msg; core/transcript: fn; setup: AgentEnv.sources, State.session |
| `core::app::background` | 0.00 | 0 | 23 | core/agent: Agent.cli, Agent.threads, Msg; core/background: Background.list, Bg, Msg, Out; core/root: App, App.agent, App.bg, App.now, App.quit, Cmd, Commands, Sub, fn; core/shared: At.instant, Item, Items.command_before, fn; core/transcript: Msg, Thread, Thread.items, fn; procs: Proc, fn; session: fn |
| `core::app::base_pick` | 0.00 | 0 | 30 | core/base_pick: Label, Msg, Out; core/docs: Docs.files, Msg; core/root: App, App.base_pick, App.cfg, App.docs, App.held, App.keys, App.now, App.overlays, App.rekey, Ask, Cmd, Commands, Config.root, Focus, Msg, Out, Overlay, Overlays.top, PasteInto, Pointed, Target, fn; core/shared: At.instant; docs: Answer, View, fn; keys: Keymap.get |
| `core::app::board` | 0.00 | 0 | 19 | board: SessionInfo; core/agent: Agent.board, Agent.cli, Agent.threads, Msg, Out; core/board_link: BoardWatch, Msg, Out, Session; core/root: App, App.agent, App.cfg, App.now, Cmd, Commands, Config.offline, Sub, fn; core/shared: At.instant, At.local, fn |
| `core::app::board_deliver` | 0.00 | 0 | 27 | agent: Question; board: Msg, Msg.from, fn; core/agent: Agent.threads, Msg; core/attention: Msg; core/docs: Docs.files; core/root: App, App.agent, App.cfg, App.docs, App.now, App.state, Commands, Config.threads_key, fn; core/shared: Ask, At.instant, Item, Outgoing, fn; core/side_chats: fn; core/terms_io: Msg; core/transcript: Msg; session: fn; setup: State.session |
| `core::app::branch` | 0.00 | 0 | 13 | core/docs: Docs.all_tabs, Docs.files, Docs.writer; core/editor: Mode, Pass; core/picker: ThemePicker.open; core/root: App, App.cfg, App.docs, App.focus, App.picker, App.state, Config.root, Focus, Other, fn; core/shared: fn; docs: fn; setup: LastDoc, State.recent, State.session, State.session_docs, State.tree |
| `core::app::chat` | 0.00 | 0 | 59 | agent: Attachment; core/agent: Agent.chat, Agent.cli, Agent.hold, Agent.link, Agent.threads, Agent.view, Msg, Out; core/board_link: Msg; core/chat_input: Msg, Out, Question, Question.doc, Question.shown, Question.text, Question.with_doc; core/docs: Docs.files, Docs.writer, Msg; core/editor: Mode, Msg, Pass; core/picker: Msg; core/root: App, App.agent, App.cfg, App.docs, App.focus, App.held, App.keys, App.now, App.state, App.tab_run, Ask, Cmd, Commands, Config.agent, Config.agent_env, Config.offline, Config.root, Config.threads_key, Focus, Msg, Overlay, Panel, fn; core/shared: At.instant, Outgoing, Outgoing.fresh, Outgoing.text, fn; core/side_chats: fn; core/terms_io: Msg; core/transcript: Msg; keys: Keymap.hint, Pane; setup: AgentEnv.vars, State.drafts, State.session, State.tree |
| `core::app::chat::prompt` | 0.00 | 0 | 16 | core/agent: Agent.threads; core/chat_input: Msg, Out; core/docs: Docs.files, Docs.writer; core/editor: Mode, Pass; core/root: App, App.agent, App.docs, Commands, fn; core/transcript: Thread, fn |
| `core::app::chat_keys` | 0.00 | 0 | 47 | core/agent: Agent.cli, Agent.threads, Msg, Out; core/chat_input: Msg, Out, Question; core/docs: Docs.writer, Msg; core/editor: Msg, Pass; core/root: App, App.agent, App.docs, App.focus, App.held, App.keys, App.machine, App.now, App.state, Ask, Cmd, Commands, Facts.dates, Focus, Msg, PasteInto, Then, fn; core/shared: At.instant, At.local, At.today, fn; core/side_chats: fn; core/transcript: Msg; keys: Keymap.get, fn; setup: History.list, History.merge, History.push, State.history, State.session |
| `core::app::chat_view::msg` | 0.00 | 0 | 3 | core/root: Refreeze; core/shared: At; text: Row |
| `core::app::chat_view::transcript::places` | 0.00 | 0 | 1 | core/transcript: RowPlace |
| `core::app::chip_keys` | 0.00 | 0 | 14 | core/agent: Msg, Out; core/chat_input: ChipMove, Msg, Out; core/root: App, App.keys, Cmd, Commands, Task, fn; keys: Keymap.get |
| `core::app::chip_keys::tools` | 0.00 | 0 | 15 | core/agent: Agent.sides; core/chat_input: Msg; core/docs: Docs.files; core/editor: Pass; core/root: App, App.agent, App.cfg, App.docs, Commands, Config.root, fn; core/shared: fn; core/transcript: fn |
| `core::app::cli` | 0.00 | 0 | 43 | core/agent: Agent.cli, Agent.threads, Msg, Out; core/background: Msg; core/board_link: Msg; core/chat_input: Msg, Out; core/docs: Docs.files, Docs.large, Docs.moves_wait, Docs.writes; core/hold: Msg; core/root: App, App.agent, App.cfg, App.docs, App.keys, App.now, App.quit, App.state, Cmd, Commands, Commands.terms, Config.root, Config.threads_key, Msg, fn; core/shared: At.instant, At.since, Chip, Item, fn; core/side_chats: fn; core/terms_io: Msg, Out; core/transcript: Msg; keys: Keymap.get, Keymap.key, Pane; session: Command, Message, fn; setup: State.session |
| `core::app::cli::codex_hooks` | 0.00 | 0 | 16 | core/agent: Msg; core/codex_trust: Answer, Ask, CodexTrust.answer, CodexTrust.answer_recipe, CodexTrust.answers, CodexTrust.ask, CodexTrust.ask_recipe, CodexTrust.config, CodexTrust.pending, CodexTrust.set_busy, CodexTrust.take_waiting, CodexTrust.wait, Start, Start.n, Start.prompt, Told; core/root: App, App.machine, Cmd, Commands, Facts.codex, fn; core/terms_io: Msg; session: fn; setup: fn |
| `core::app::cli::codex_keys` | 0.00 | 0 | 9 | core/codex_trust: Answer; core/root: App, App.keys, Commands, Overlay, Pointed, Target, fn; keys: Keymap.get |
| `core::app::cli::forks` | 0.00 | 0 | 20 | board: fn; core/agent: Agent.cli, Agent.hold, Agent.view, Msg, Out; core/root: App, App.agent, App.cfg, App.state, Commands, Config.threads_key, Msg, fn; core/shared: fn; core/side_chats: fn; core/terms_io: Msg, Out; core/transcript: Msg, fn; setup: State.set_session |
| `core::app::cmd::own_text` | 0.00 | 0 | 1 | setup: Logs |
| `core::app::cmd::setting` | 0.00 | 0 | 1 | setup: UserConfig, UserConfig.highlight, UserConfig.music, UserConfig.sound, UserConfig.tips |
| `core::app::cmd::wrap` | 0.00 | 0 | 1 | core/root: fn |
| `core::app::code_nav` | 0.00 | 0 | 45 | core/docs: Docs.files, Docs.writer, Msg; core/editor: Mode, Msg, Pass; core/lsp: Lsp.serves, Other, Want; core/nav: Focused, Landed, Landed.item, Landed.name, Msg, Nav.landed, Nav.waits, Out, Spot, fn; core/root: App, App.docs, App.focus, App.keys, App.lsp, App.nav, App.overlays, Commands, Focus, NoLink, Overlay, Overlays.has, Place, fn; keys: Keymap.act, Keymap.get, Pane, fn; lsp: Answer, Kind, Place, Place.column, Place.line, Place.path, Symbol, Symbol.item, Symbol.name, Symbol.place; text: fn |
| `core::app::code_nav::comments` | 0.00 | 0 | 31 | core/docs: Docs.files, Docs.writer, Msg; core/editor: Comments, Mode, Msg, Pass; core/lsp: Lsp.ready, Lsp.serves, Other, Want; core/nav: Msg, Nav.comments, Out, Seen; core/root: App, App.docs, App.lsp, App.nav, Commands, fn; lsp: Answer; text: Region, Selection, Selection.anchor, Selection.head, Selection.rect, Selection.region, fn |
| `core::app::code_nav::hover` | 0.00 | 0 | 40 | core/agent: Agent.cli; core/attention: Attention.focused; core/docs: Docs.files, Docs.writer; core/editor: Pass; core/lsp: Want; core/nav: Here, Msg, Name, Name.line, Nav.hover, Out, Shown, Spot, fn; core/root: App, App.agent, App.attention, App.docs, App.focus, App.nav, App.now, App.overlays, App.pointer, Commands, Focus, Msg, Overlays.top, Pointed, Pointed.under, Pointer.sel, Target, fn; core/shared: At.instant; keys: Pane; lsp: Answer, Kind; text: Region, fn |
| `core::app::code_nav::hover::lay` | 0.00 | 0 | 3 | text: Row, fn |
| `core::app::code_nav::occurrences` | 0.00 | 0 | 30 | core/agent: Agent.cli; core/docs: Docs.files, Docs.writer; core/editor: Mode, Pass; core/lsp: Want; core/nav: At, Msg, Nav.occ, Out, fn; core/root: App, App.agent, App.docs, App.focus, App.nav, App.now, App.overlays, Commands, Focus, Overlays.top, RowSpan, fn; core/shared: At.instant; lsp: Access, Answer, Kind, Occurrence, Occurrence.access |
| `core::app::code_nav::search` | 0.00 | 0 | 23 | core/agent: Agent.cli; core/docs: Docs.files, Msg; core/lsp: Other, Want; core/root: App, App.agent, App.docs, App.find_back, App.focus, App.overlays, App.state, Ask, Ask.deps, Ask.from, Ask.query, Commands, Focus, Msg, Overlay, Overlays.has, Symbols, fn; lsp: Answer, Kind, Place, Place.text, Symbol; setup: State.session |
| `core::app::commands` | 0.00 | 0 | 1 | core/root: Cmd |
| `core::app::conflict` | 0.00 | 0 | 26 | agent: fn; core/agent: Agent.link; core/docs: Docs.conflicts, Docs.moves_refused, Docs.texts_in_no_file, Docs.writer, Docs.writes, Msg; core/editor: Mode; core/root: App, App.agent, App.docs, App.keys, App.now, App.quit, App.status, Cmd, Commands, FileOp, Found, Light, Msg, Pointed, Side, Target, fn; core/shared: At.local; core/status: Status.flash; docs: Stamp; keys: Keymap.get |
| `core::app::count` | 0.00 | 0 | 16 | core/agent: Agent.threads; core/docs: Docs.files, Docs.writer; core/editor: Mode; core/root: App, App.agent, App.docs, App.now, App.overlays, App.responsiveness, Cmd, Commands, Commands.root, Overlay, Overlays.has; core/shared: At.instant, At.local, fn; keys: Pane; responsiveness: Responsiveness.drawn, Responsiveness.end, Responsiveness.framed, Responsiveness.frames, Responsiveness.input, Responsiveness.ran, Responsiveness.take, Stamp, Work; telemetry: Trigger; text: Region |
| `core::app::cursor_map` | 0.00 | 0 | 15 | core/docs: Docs.writer, Msg; core/editor: Flags, LineRows, Msg, Pass, Texts; core/root: App, App.docs, Commands, fn; text: fn |
| `core::app::date_keys` | 0.00 | 0 | 15 | core/chat_input: Msg, Out; core/docs: Msg, Out; core/editor: Msg, Out; core/root: App, App.keys, App.now, Commands, fn; core/shared: At.instant; keys: Keymap.get, Pane; text: DateKey |
| `core::app::decor_ask` | 0.00 | 0 | 12 | core/agent: Agent.threads, Agent.view; core/docs: Docs.files, Docs.writer; core/editor: Mode, Pass; core/root: App, App.agent, App.docs, App.focus, App.now, App.screen, Base, Cmd, Commands, Focus, fn; text: fn |
| `core::app::delta_ask` | 0.00 | 0 | 15 | core/docs: Docs.files, Docs.work, Docs.writer, Msg; core/editor: Mode, Pass; core/root: App, App.docs, Cmd, Commands, Focus, Msg, fn; text: DiffAsk |
| `core::app::docs_calls` | 0.00 | 0 | 8 | core/docs: Msg, Out; core/root: App, App.docs, Commands, Commands.files, Effect, Msg, Out |
| `core::app::effect` | 0.00 | 0 | 7 | core/root: Changed, FileOp, Place, Refusal, Task; core/shared: Ticket; text: Shared |
| `core::app::events` | 0.00 | 0 | 51 | agent: Event; core/agent: Agent.sides, Agent.threads, Msg, Out, fn; core/board_link: Msg; core/chat_input: Msg, Out; core/docs: Docs.writer, Msg; core/editor: Msg; core/hold: Msg, fn; core/images: fn; core/jobs: Msg, Out; core/root: App, App.agent, App.cfg, App.docs, App.now, App.state, Cmd, Commands, Commands.link, Commands.terms, Config.root, Config.threads_key, Msg, fn; core/shared: At.instant, Item, ToolUse, fn; core/side_chats: fn; core/transcript: Msg, Out; setup: State.session, State.set_session |
| `core::app::field_keys` | 0.00 | 0 | 31 | core/docs: Docs.files, Docs.writer, Msg, Out; core/editor: Mode, Msg; core/root: App, App.docs, App.held, App.keys, App.now, App.pointer, Ask, Cmd, Commands, Msg, Overlay, Panel, PasteInto, Pointer.last_copy, Told, fn; core/shared: At.instant; keys: Keymap.get, Pane; text: Typed |
| `core::app::files` | 0.00 | 0 | 71 | core/agent: Msg; core/docs: Docs.files, Docs.load_from_before, Docs.writer, Docs.writes, Msg, Out; core/editor: Mode, Msg, Out, Pass; core/hold: Msg; core/jobs: Msg; core/picker: Msg; core/recaps: Msg; core/root: App, App.cfg, App.docs, App.focus, App.now, App.overlays, App.quit, App.state, Cmd, Commands, Config.root, Effect, Focus, Msg, Out, Overlay, Overlays.has, Place, fn; core/shared: At.instant, At.local, Ticket, fn; core/tips: Msg; core/titles: fn; docs: Look, Note, Seen, Seen.backups, StructureNow; setup: State.session, State.tree, State.tree_all, State.tree_view; text: Shared |
| `core::app::files_apply` | 0.00 | 0 | 39 | core/agent: Msg; core/docs: Docs.as_now, Docs.files, Docs.held_after, Docs.logs, Docs.moves_into, Docs.moves_under, Docs.tree_moves_under, Follow, Msg, Out; core/editor: Out; core/root: App, App.cfg, App.docs, App.focus, App.keys, App.now, App.quit, App.state, BaseHash, Cmd, Commands, Commands.files, Config.root, Effect, FileOp, Focus, LogsMsg, Msg, Own, OwnText, Refusal, fn; core/shared: At.local; core/titles: Msg; core/transcript: Msg; keys: Keymap.get; setup: State.files, State.forget_note, State.move_note, State.moves, State.recent |
| `core::app::files_open` | 0.00 | 0 | 38 | core/agent: Msg; core/chat_input: Msg; core/docs: Docs.files, Docs.writer, Msg; core/editor: Mode, Msg, Pass, TextPlace, fn; core/root: App, App.docs, App.now, Cmd, Commands, Commands.files, Effect, Msg, Place, StepOutput, StepOutput.lines, Visible, Wrap, fn; core/shared: At.instant; docs: Note; text: Kept |
| `core::app::files_state` | 0.00 | 0 | 51 | core/root: Changed, Cmd, Effect, FieldAt, FileOp, FilePrompt, FilterKey, Find, Msg, Msg.at, Msg.what, Opening, Out, Peek, Peek.note, Peek.on, Picked, Place, Refusal, Task, TreeAct, Watch, Watch.again, Watch.busy, Watch.seen, Watch.take_again, WorktreeUi, WorktreeUi.confirm, WorktreeUi.recap_check, Wrap, fn; core/shared: At, Latest, Latest.edit, Latest.is_waiting, Latest.resolve, Latest.start, Latest.value, Latest.waiting, Ticket; docs: ChangeKind, Kind, Note, Note.path, Row, Scan, Scanned, Seen, Seen.absent, Seen.backups, Seen.branches, Seen.git, Seen.notes, Seen.number, Seen.open, Seen.prompt, Seen.repo, Seen.stamps, Seen.structure, Seen.worktrees, Store, Store.dir, Store.rel, Store.root, Structure, StructureNow, StructureNow.issues, StructureNow.seen, StructureNow.structure, Tree, Tree.change, Tree.collapse_all, Tree.deleted, Tree.expand_all, Tree.files, Tree.find, Tree.find_regex, Tree.hint_until, Tree.main_checkout, Tree.moved_here, Tree.next_view, Tree.notes, Tree.notes_view, Tree.reveal, Tree.root, Tree.rows, Tree.scan, Tree.scan_in, Tree.scan_wait, Tree.scanned, Tree.scroll, Tree.sel, Tree.set_base, Tree.set_own_moves, Tree.settle, Tree.stale, Tree.stale_at, Tree.structure, Tree.toggle, Tree.view, Tree.watched, Tree.worktree, View, View.is_worktree, View.name, fn; setup: fn; text: Field, Shared, Typed |
| `core::app::files_state::disk` | 0.00 | 0 | 1 | docs: Stamp |
| `core::app::files_state::files_msg` | 0.00 | 0 | 11 | core/root: FileOp, Msg, Place, Refusal, TreeAct, Wrap; core/shared: Ticket; docs: Note, Seen, StructureNow; text: Shared |
| `core::app::files_state::find_part` | 0.00 | 0 | 3 | core/root: Files, Files.find, Msg, Out |
| `core::app::files_state::opening` | 0.00 | 0 | 1 | core/root: Wrap |
| `core::app::files_state::tree_keys` | 0.00 | 0 | 1 | core/root: TreeAct |
| `core::app::find` | 0.00 | 0 | 59 | core/agent: Agent.cli, Msg; core/docs: Docs.files, Docs.writer, Msg; core/editor: Mode, Msg, Pass; core/hold: Msg; core/lsp: Want; core/picker: Msg, ThemePicker.open; core/root: App, App.agent, App.cfg, App.docs, App.find_back, App.focus, App.keys, App.now, App.overlays, App.picker, App.pointer, App.state, Cmd, Commands, Config.agent_env, Config.root, Config.user_config, FindMode, Focus, Msg, Out, Overlay, Overlays.has, Place, Pointer.scroll_step, Symbols, Task, fn; core/shared: At.instant, At.local; core/tabs: fn; core/terms_io: Msg; docs: FindRules; keys: Keymap.get, fn; setup: AgentEnv.sources, Opened, State.recent, UserConfig, UserConfig.find |
| `core::app::find::find_list::dir` | 0.00 | 0 | 7 | core/docs: Docs.files; core/root: App, App.docs, FindMode, Row, Rows, fn |
| `core::app::find::model::find_msg` | 0.00 | 0 | 14 | core/root: Ask, FindCmd, FindItem, Symbols; core/shared: Ticket; docs: FindRules, Note, Out, fn; lsp: Symbol; setup: Sources; text: Kept, Typed |
| `core::app::fit` | 0.00 | 0 | 43 | core/agent: Msg; core/docs: Docs.writer, Msg; core/editor: Geometry, Mode, Msg, Pass; core/root: App, App.docs, App.focus, App.overlays, App.rekey, App.screen, App.side, App.sized, App.state, Commands, Focus, Msg, Overlays.top, ScreenLayout, Target, WritePlan, fn; core/shared: At; core/side: Msg; core/terms_io: Msg; setup: State.tree; text: Decor |
| `core::app::fit::model` | 0.00 | 0 | 19 | core/docs: Docs.files, Docs.writer, Msg; core/editor: Body, Change, Geometry, Msg, Pass, TextPlace; core/root: App, App.docs, App.machine, App.sized, Commands, Facts.plain_past, fn; text: Mark, fn |
| `core::app::fit::place` | 0.00 | 0 | 14 | core/docs: Docs.writer, Msg; core/editor: Column.get, Geometry, Geometry.code, Geometry.head, Geometry.kept, Geometry.key, Geometry.note, Geometry.rows, Geometry.text, Msg, Pass, TextPlace, TextPlace.anchor, TextPlace.cursor, TextPlace.in_head, TextPlace.lead; core/root: App, App.docs, Commands, fn |
| `core::app::float` | 0.00 | 0 | 21 | core/docs: Docs.writer, Msg; core/editor: Mode, Msg; core/root: App, App.cfg, App.docs, App.keys, App.now, Commands, Config.notes_off, fn; core/shared: At.local; keys: Keymap.get, Pane |
| `core::app::fonts` | 0.00 | 0 | 9 | core/root: App, App.font_tip, App.keys, Cmd, Commands, Commands.root, FontTip.dirs, FontTip.installed, FontTip.recipes, FontTip.terminal, Msg, Pointed, Target, fn; keys: Keymap.get |
| `core::app::forks` | 0.00 | 0 | 35 | agent: Choice, DiffView; board: fn; core/agent: Agent.cli, Agent.link, Agent.sides, Msg; core/chat_input: Msg, Out, Question, Question.shown, Question.text; core/root: App, App.agent, App.cfg, App.state, Cmd, Commands, Config.root, Config.threads_key, ForkAsk, ForkEdit, ForkEdit.choices, ForkEdit.key, ForkEdit.request, Msg, Then, Told, fn; core/shared: Item, fn; core/side_chats: Msg, Out, fn; core/transcript: Msg, fn; setup: State.fork_numbers, State.session, State.take_session, State.threads |
| `core::app::fresh` | 0.00 | 0 | 14 | core/agent: Msg; core/root: App, App.cfg, App.state, Commands, Config.threads_key, Msg, fn; core/shared: Outgoing, Outgoing.question, Outgoing.text, fn; core/transcript: Msg, fn; setup: State.names, State.take_session |
| `core::app::held` | 0.00 | 0 | 7 | core/root: App, App.held, App.now, Ask, Commands, Commands.root, Held.waits, Told, fn; core/shared: At.instant |
| `core::app::hold` | 0.00 | 0 | 13 | core/agent: Agent.hold, Msg; core/hold: Msg; core/root: App, App.agent, App.keys, App.now, Commands, fn; core/shared: At.instant; keys: Keymap.get, Keymap.key, Pane |
| `core::app::info` | 0.00 | 0 | 38 | core/agent: Agent.chat, Agent.cli, Agent.link, Agent.sides, Agent.view, Msg; core/base_pick: BasePick, BasePick.armed; core/chat_input: Composer, Msg; core/docs: Docs.files, Docs.writer; core/editor: Mode, Pass; core/picker: ThemePicker.index, ThemePicker.open; core/root: App, App.agent, App.base_pick, App.cfg, App.docs, App.identity, App.now, App.picker, App.red, App.side, App.sized, App.start_waits, App.state, App.status, App.width_default, Commands, Config.agent, Config.agent_env, Config.notes_dir, Config.notes_repo, Config.root, Msg, Theme, fn; core/shared: At.instant, fn; core/side: SidePanels; core/status: Msg; core/transcript: fn; docs: Note, View; session: Command; setup: AgentEnv.agents_error, Names, Profile, State.code_column, State.column, State.session, fn; text: fn |
| `core::app::input` | 0.00 | 0 | 66 | core/agent: Agent.cli, Agent.hold, Agent.view, Msg; core/background: fn; core/chat_input: Msg, Out; core/docs: Docs.files, Docs.work, Docs.writer; core/editor: Mode, Pass; core/help: Msg; core/jobs: Msg; core/key_seq: KeySeq.follows, Msg, Seq; core/music: Msg; core/picker: ThemePicker.open; core/recaps: Msg; core/root: App, App.agent, App.docs, App.focus, App.key_help, App.key_seq, App.keys, App.music, App.now, App.overlays, App.picker, App.pointer, App.state, App.tab_run, Commands, Focus, Msg, Overlay, Overlays.has, Panel, fn; core/shared: At.instant; core/terms_io: Msg; keys: Key, Keymap.act, Keymap.get, Keymap.get_or_plain, Pane, fn; music: Music.asking; setup: State.session, State.tree |
| `core::app::input::overlay_keys` | 0.00 | 0 | 21 | core/root: App, App.keys, App.overlays, Commands, Overlay, Overlays.has, fn; keys: Keymap.act, Keymap.get, Pane |
| `core::app::jobs` | 0.00 | 0 | 2 | core/meta: Meta; core/titles: TitleJob |
| `core::app::jumps` | 0.00 | 0 | 18 | core/docs: Docs.files, Docs.writer; core/editor: Pass; core/root: App, App.cfg, App.docs, App.focus, Commands, Config.root, Focus, Place, Pointed, Target, fn; core/tabs: Msg, Out; setup: LastDoc |
| `core::app::key_hints` | 0.00 | 0 | 15 | agent: fn; core/root: App, App.keys, App.rekey, Cmd, Commands, KeyTarget, KeyTarget.action, KeyTarget.pane, Msg, Rekey.float, Rekey.question, fn; keys: Key, KeySeq, Keymap, Pane, fn; setup: Names |
| `core::app::lsp` | 0.00 | 0 | 32 | core/docs: Docs.files, Docs.writer; core/lsp: Held, Key, Lsp, Lsp.animates, Lsp.answer, Lsp.indexing, Lsp.indexing_of, Lsp.ready, Lsp.running, Lsp.shows, Lsp.state, Lsp.wake_at, Lsp.wants_text, LspCmd, Msg, News, Other, Out, Seen, Shows, State, Want; core/root: App, App.cfg, App.docs, App.lsp, App.now, App.state, Cmd, Commands, Config.agent_env, Config.root, Sub, fn; core/shared: At.instant; lsp: Answer, Cmd, Kind, fn; setup: AgentEnv.off, AgentEnv.untrusted, State.session, UserConfig, UserConfig.lsp |
| `core::app::modes` | 0.00 | 0 | 21 | core/docs: Docs.writer, Msg; core/editor: Mode; core/picker: Msg, Out; core/root: App, App.docs, App.focus, App.font_tip, App.keys, App.picker, App.state, Commands, Focus, FontTip.list, Msg, fn; docs: View; keys: Keymap.get; setup: State.theme, State.tree |
| `core::app::mouse` | 0.00 | 0 | 69 | core/agent: Agent.cli, Agent.hold, Msg; core/chat_input: ChipMove, Msg; core/docs: Docs.files, Docs.writer, Msg; core/editor: Mode, Msg, Pass; core/jobs: Msg; core/key_seq: Msg; core/picker: ThemePicker.open; core/recaps: Msg; core/root: App, App.agent, App.docs, App.focus, App.font_tip, App.key_seq, App.keys, App.now, App.overlays, App.picker, App.pointer, App.state, App.tab_run, Commands, Focus, FontTip.list, Msg, Overlay, Overlays.top, Pointed, Pointed.kind, Pointed.mods, Pointed.moved, Pointer.grabbed, Pointer.scroll_step, Target, fn; core/shared: At.instant; core/terms_io: Msg; keys: Pane; setup: State.widths; text: Region, Selection, fn |
| `core::app::mouse::buttons` | 0.00 | 0 | 24 | core/agent: Msg; core/attention: Msg; core/background: Msg; core/music: Msg; core/root: App, App.now, Commands, Pointed, Target, fn; core/shared: At.instant, fn; core/terms_io: Msg; core/version: Msg; keys: Pane |
| `core::app::music` | 0.00 | 0 | 15 | core/attention: Msg; core/music: Msg, Out; core/root: App, App.attention, App.cfg, App.keys, App.music, Cmd, Commands, Commands.music, Config.agent_env, Pointed, Setting, Target, fn; keys: Keymap.get, Pane; music: Music.config; setup: AgentEnv.sources |
| `core::app::note_tabs::colors` | 0.00 | 0 | 20 | core/docs: Docs.all_tabs, Docs.files, Docs.tabs, Msg, Out; core/editor: Pass; core/root: App, App.cfg, App.docs, App.state, Cmd, Commands, Config.root, Task, fn; core/tabs: Files, Msg, Out, Whose; setup: State.session |
| `core::app::questions` | 0.00 | 0 | 20 | agent: Question; core/agent: Agent.threads, Msg; core/chat_input: Msg, Out; core/root: App, App.agent, App.keys, App.now, Commands, fn; core/shared: Ask, At.instant, Item, fn; core/transcript: Choice, Msg, Thread, fn; keys: Keymap.get |
| `core::app::read` | 0.00 | 0 | 49 | core/agent: Agent.view, Msg; core/docs: Docs.files, Docs.work, Docs.writer, Msg, Out; core/editor: Msg, Out, Pass; core/picker: Msg; core/root: App, App.agent, App.docs, App.now, App.pointer, App.state, Cmd, Commands, Msg, NoLink, Other, fn; core/shared: At.instant; core/version: Msg; keys: Pane; setup: State.show_recap |
| `core::app::read::large` | 0.00 | 0 | 18 | core/docs: Docs.files, Docs.large, Docs.large_view, Docs.writer, LargeEvent, Move, Msg, View; core/editor: Mode, Pass; core/root: App, App.docs, Commands, Msg, fn; text: Shape, fn |
| `core::app::rekey` | 0.00 | 0 | 25 | core/docs: Docs.writer; core/help: Msg; core/root: App, App.cfg, App.docs, App.focus, App.key_help, App.keys, App.now, App.overlays, App.rekey, Choice, Cmd, Commands, Config.agent_env, FloatButton, KeyFloat, KeyTarget, KeysNow, Msg, Overlays.top, Pointed, Rekey.button, Rekey.config, Rekey.float, Target, fn; core/shared: At.instant; keys: Clash, Key, KeySeq, Keymap.keys_of, Keymap.legacy, fn; setup: AgentEnv.sources |
| `core::app::selection` | 0.00 | 0 | 38 | core/agent: Agent.cli, Agent.threads, Agent.view, Msg; core/chat_input: Msg, Out; core/docs: Docs.files, Docs.writer, Msg, Out; core/editor: Mode, Msg, Out, Pass; core/picker: ThemePicker.open; core/root: App, App.agent, App.docs, App.focus, App.keys, App.now, App.picker, App.pointer, Cmd, Commands, Commands.clip, Focus, Msg, Pointed, Pointed.mods, Pointed.moved, Pointer.dragging, Pointer.released, Pointer.rows, Pointer.sel, fn; core/shared: At.instant; docs: fn; keys: Keymap.get, Pane; text: Region |
| `core::app::side_chat` | 0.00 | 0 | 30 | agent: Attachment; core/agent: Agent.link, Agent.sides, Agent.threads, Msg, Out; core/chat_input: Msg, Out, Question, Question.shown, Question.text; core/root: App, App.agent, App.cfg, App.focus, App.now, App.state, Commands, Config.threads_key, Focus, Msg, fn; core/shared: At.instant, Item, Outgoing, Outgoing.question, fn; core/side_chats: Msg, Out, fn; core/transcript: Msg, Out, fn; setup: State.session |
| `core::app::side_chat::keys` | 0.00 | 0 | 14 | core/agent: Agent.sides; core/chat_input: Question, Question.shown, Question.text; core/root: App, App.agent, App.focus, Commands, Focus, Then, fn; core/side_chats: Msg, fn |
| `core::app::side_info` | 0.00 | 0 | 7 | core/agent: Agent.sides; core/root: App, App.agent, App.state, fn; core/shared: fn; core/side_chats: fn; core/transcript: fn; setup: State.session |
| `core::app::spec` | 0.00 | 0 | 26 | core/agent: Agent.chat, Agent.cli, Agent.threads, Agent.view, Msg; core/chat_input: Msg; core/docs: Docs.files, Docs.writer, Msg; core/editor: Pass; core/root: App, App.agent, App.cfg, App.docs, App.keys, App.state, Commands, Config.offline, Config.threads_key, Msg, fn; core/shared: fn; core/terms_io: Msg; core/titles: Msg; core/transcript: fn; keys: Keymap.key, Pane; setup: State.session |
| `core::app::step` | 0.00 | 0 | 83 | core/agent: Msg; core/background: Msg; core/board_link: Msg; core/chat_input: Msg; core/docs: Msg; core/editor: Msg, Pass; core/music: Msg; core/root: App, App.held, App.keys, App.now, App.overlays, App.screen, App.side, App.sized, App.unfit, App.write_failed, Ask, Cmd, Commands, Msg, Own, Setting, Told, Why, fn; core/shared: At, At.instant; core/side: Msg; core/tabs: Msg; core/terms_io: Msg; core/tips: Msg; core/version: Msg; core/watch_limit: Msg; keys: Keymap.legacy |
| `core::app::syntax_question` | 0.00 | 0 | 20 | core/agent: Agent.view; core/chat_input: Question; core/editor: Pass; core/root: App, App.agent, App.cfg, App.keys, App.now, App.syntaxes, Cmd, Commands, Config.agent_env, Config.offline, Config.root, Config.user_config, Pointed, Setting, Target, fn; core/shared: At.instant; core/syntax_ask: SyntaxAsk.asking, SyntaxAsk.due, SyntaxMsg, SyntaxOut; keys: Keymap.get; setup: AgentEnv.sources, UserConfig, UserConfig.highlight |
| `core::app::tab` | 0.00 | 0 | 11 | core/agent: Msg; core/root: App, App.focus, App.now, App.tab_run, Commands, Focus, Msg, TabRun.from_transcript, fn; core/shared: At.instant; keys: Pane |
| `core::app::task` | 0.00 | 0 | 1 | core/docs: Part |
| `core::app::tasks` | 0.00 | 0 | 15 | core/docs: Docs.writer, Msg; core/editor: Mode, Msg, Pass; core/root: App, App.docs, App.now, Commands, fn; core/shared: At.instant; text: fn |
| `core::app::terminal` | 0.00 | 0 | 34 | core/agent: Agent.cli, Agent.threads, Agent.view, Msg; core/chat_input: Msg, Out; core/docs: Docs.writer, Msg; core/editor: Mode, Msg, Pass; core/picker: Msg, ThemePicker.open; core/root: App, App.agent, App.cfg, App.docs, App.focus, App.keys, App.picker, Cmd, Commands, Commands.terms, Config.offline, Config.root, Focus, Msg, fn; core/terms_io: Msg, Out; keys: Keymap.get, Pane; session: Output, Output.done, Output.dropped, Output.exit, fn |
| `core::app::terminal_mouse` | 0.00 | 0 | 18 | core/agent: Agent.cli, Msg; core/picker: ThemePicker.open; core/root: App, App.agent, App.focus, App.now, App.picker, App.pointer, Commands, Focus, Msg, Pointed, Pointed.kind, Pointed.mods, Pointed.moved, Pointer.scroll_step, Under, fn; core/shared: At.instant; core/terms_io: Msg; session: fn; text: Region, Selection |
| `core::app::tips` | 0.00 | 0 | 13 | core/root: App, App.cfg, App.keys, App.music, App.tips, Cmd, Commands, Config.agent_env, Pointed, Setting, Target; core/tips: Msg, Out; keys: Keymap.get; music: Music.ask_pending, Music.asking, Music.state, State; setup: AgentEnv.sources |
| `core::app::transcript_keys` | 0.00 | 0 | 17 | core/agent: Msg, Out; core/chat_input: Msg; core/root: App, App.now, Commands, Msg, NoLink, Out, Refreeze, fn; core/shared: At.instant |
| `core::app::transcript_mouse` | 0.00 | 0 | 11 | core/agent: Agent.view, Msg; core/root: App, App.agent, App.pointer, Commands, Msg, Pointer.at, Pointer.dragging, Pointer.moved, Pointer.rows, Pointer.sel, fn |
| `core::app::tree` | 0.00 | 0 | 33 | agent: Attachment; core/agent: Agent.view; core/docs: Docs.files, Msg, Out; core/root: App, App.agent, App.cfg, App.docs, App.focus, App.keys, App.now, App.state, Cmd, Commands, Config.root, FilterKey, Focus, Msg, Out, Picked, TreeAct, fn; core/shared: At.instant; docs: View; keys: Keymap.get, Pane; setup: State.tree, State.tree_all, State.tree_view |
| `core::app::undo` | 0.00 | 0 | 26 | core/background: Msg; core/chat_input: Msg; core/docs: Docs.logs, Docs.writer, Msg, Out; core/editor: Msg, Out; core/root: AfterWrite, App, App.docs, App.keys, App.now, Cmd, Commands, Msg, Out, Pointed, Target, fn; core/shared: At.instant, At.local; keys: Keymap.get, Keymap.key, Pane |
| `core::app::unhandled` | 0.00 | 0 | 5 | core/root: App, Cmd, Commands, Msg, fn |
| `core::app::upgrade` | 0.00 | 0 | 6 | core/root: App, App.update, Commands, fn; core/version: Msg, Out |
| `core::app::version` | 0.00 | 0 | 27 | core/docs: Docs.all_tabs, Docs.files, Docs.logs, Docs.moves_from, Docs.writer, Msg; core/editor: Mode; core/root: App, App.cfg, App.docs, App.now, App.state, Cmd, Commands, Config.root, Config.threads_key, Effect, Msg, Other, Place, Why, fn; core/shared: At.instant, At.local, At.today, Ticket; core/tabs: fn; docs: Note, Source, fn; setup: LastDoc, State.session, State.session_docs |
| `core::app::watch_limit` | 0.00 | 0 | 16 | core/agent: Agent.cli, Msg; core/root: App, App.agent, App.keys, App.now, App.watch_limit, Commands, Pointed, Target, fn; core/shared: At.instant; core/terms_io: Msg; core/watch_limit: Answer, Ask, Msg, Out, WatchLimit.asking; keys: Keymap.get |
| `core::app::work::work_msg` | 0.00 | 0 | 6 | core/root: Base, Diffed, Visit; core/shared: Ticket; docs: AtBase |
| `core::app::write` | 0.00 | 0 | 30 | core/docs: Docs.writer, Msg, Out; core/editor: Msg, Out; core/root: App, App.docs, App.focus, App.held, App.keys, App.machine, App.now, Ask, Cmd, Commands, Facts.dates, Focus, PasteInto, fn; core/shared: At.instant, At.today; keys: Keymap.get, fn; text: fn |
| `core::app::write_large` | 0.00 | 0 | 29 | core/docs: Docs.files, Docs.large, Docs.large_view, Edit, Large, LargeEvent, LargeMsg, Move, Msg, Saved, Sized, Step, Waiting, Waiting.file, Waiting.kept, fn; core/root: App, App.docs, App.focus, App.now, App.quit, App.status, App.wakes, Commands, Focus, Found, Version, Versions, Wakes.large_edited, fn; core/shared: At.instant; core/status: Status.flash; keys: fn |
| `core::chat_input::composer::chip_view` | 0.00 | 0 | 3 | core/chat_input: ChipMove, RowStarts, RowStarts.kept, RowStarts.made, fn |
| `core::chat_input::composer::chips` | 0.00 | 0 | 2 | core/shared: Chip, fn |
| `core::chat_input::composer::slash` | 0.00 | 0 | 2 | agent: Command |
| `core::chat_input::composer_msg` | 0.00 | 0 | 8 | agent: Attachment, Command; core/chat_input: AtKey, Question; core/shared: Chip; setup: InputDraft; text: DateKey |
| `core::docs::backups` | 0.00 | 0 | 3 | core/docs: Docs, Out; core/root: Msg |
| `core::docs::large::answer` | 0.00 | 0 | 3 | text: Kind, Read, Read.bytes, Windows |
| `core::docs::large::editing` | 0.00 | 0 | 3 | core/docs: Written; text: Edits, Piece |
| `core::editor::edits` | 0.00 | 0 | 3 | core/editor: Out; text: Editor, Editor.anchor, Editor.col, Editor.dirty, Editor.lines, Editor.row, fn |
| `core::editor::float` | 0.00 | 0 | 3 | core/editor: Document, Draft, Reader |
| `core::editor::geometry::make` | 0.00 | 0 | 4 | core/editor: Column.len, Column.range, Geometry, Geometry.code, Geometry.head, Geometry.note, Geometry.rows, Geometry.text; text: Kept, Remade, Remade.from, Remade.to |
| `core::editor::geometry::notes` | 0.00 | 0 | 2 | core/shared: Ticket; text: Annotation |
| `core::editor::reader::select` | 0.00 | 0 | 2 | core/editor: Texts; text: fn |
| `core::editor::writer::notes` | 0.00 | 0 | 2 | core/shared: Latest, Ticket |
| `core::lsp::shows` | 0.00 | 0 | 1 | lsp: Language, Language.command |
| `core::lsp::sync` | 0.00 | 0 | 3 | core/lsp: Server, State, Want |
| `core::music` | 0.00 | 0 | 2 | music: Ask, Output |
| `core::side_chats::names` | 0.00 | 0 | 1 | board: fn |
| `core::transcript::cli` | 0.00 | 0 | 8 | agent: ToolState; core/shared: Item, ToolUse; core/transcript: Out, Threads, fn; session: Message, fn |
| `core::transcript::laid::follow` | 0.00 | 0 | 3 | core/shared: Item; core/transcript: Entry, fn |
| `core::transcript::lay::chips` | 0.00 | 0 | 6 | core/shared: fn; text: Hue, Ink, Row, fn |
| `core::transcript::lay::questions` | 0.00 | 0 | 5 | core/shared: Ask, Ask.at, Ask.cursor, Ask.done, Ask.picks, Ask.questions; text: Hue, Ink, Row, fn |
| `core::transcript::lay::steps` | 0.00 | 0 | 7 | agent: ToolInfo.error, ToolInfo.exit, ToolInfo.input, ToolInfo.output, ToolInfo.place, ToolState, ToolState.ended; core/shared: ToolUse, ToolUse.info, ToolUse.kind, ToolUse.open, ToolUse.state, ToolUse.title; text: Hue, Ink, Row, fn |
| `core::transcript::life` | 0.00 | 0 | 6 | core/shared: Item, Items; core/transcript: Msg, Out, Threads, fn |
| `core::transcript::threads` | 0.00 | 0 | 4 | core/shared: Items; core/transcript: Msg, Out, Thread |
| `core::transcript::tools` | 0.00 | 0 | 7 | agent: ToolState; core/shared: Item, Items.change_last, ToolUse, ToolUse.id, ToolUse.info, ToolUse.kind, ToolUse.started, ToolUse.state, ToolUse.title; core/transcript: Out, Thread, Thread.items, Threads |
| `core::ui` | 0.00 | 0 | 28 | core/docs: Docs.writer; core/editor: Pass; core/root: App, App.docs, App.pointer, Base, Body, Focus, Frame, Frame.pane_rects, Frame.pass, Frame.regions, Frame.screen, Frame.view_height, Frame.visible, Overlay, Pointer.grabbed, Pointer.rows, Pointer.sel, Theme, Theme.acc2, Theme.bg, Theme.line, fn; core/shared: At; text: Decor, Selection |
| `core::ui::back_button` | 0.00 | 0 | 9 | core/docs: Docs.writer; core/editor: Mode; core/root: App, App.docs, Focus, Frame, Frame.back_button, Frame.pane_rects, Frame.pass, Frame.regions, Theme, Theme.add, Theme.bg, fn; text: Region |
| `core::ui::background` | 0.00 | 0 | 10 | core/background: Background.of, Background.open, Bg, fn; core/root: App, App.bg, Frame, Frame.bg_buttons, Frame.bg_toggle, Theme, Theme.dim, fn; core/shared: At; procs: fn |
| `core::ui::base_pick` | 0.00 | 0 | 9 | core/base_pick: Stage, Window; core/root: App, Frame, Frame.base_rows, Theme, Theme.acc, Theme.acc2, Theme.bg, Theme.dim, Theme.fg, Theme.panel, Theme.sel, fn |
| `core::ui::chat` | 0.00 | 0 | 27 | core/agent: Agent.cli, Agent.threads, Agent.view; core/docs: Docs.files; core/editor: Pass; core/root: App, App.agent, App.docs, App.focus, App.keys, App.state, Focus, Frame, Frame.chip_rects, Frame.doc_line, Frame.input_rect, Frame.input_width, Frame.new_terminal_button, Frame.pass, Frame.regions, Frame.session_buttons, Frame.transcript_chips, Theme, Theme.acc, Theme.bg, Theme.dim, Theme.fg, Theme.panel, Theme.sel, fn; core/shared: At, fn; keys: Keymap.key, Pane; session: fn; setup: State.session; text: Region |
| `core::ui::chip_view` | 0.00 | 0 | 13 | core/chat_input: ChipView; core/editor: Pass; core/root: App, Frame, Frame.chip_view_rect, Overlay, Theme, Theme.acc, Theme.acc2, Theme.bg, Theme.dim, Theme.fg, Theme.panel, fn; text: fn |
| `core::ui::cli` | 0.00 | 0 | 25 | board: fn; core/agent: Agent.cli; core/attention: Attention.since; core/background: Background.of; core/root: App, App.agent, App.attention, App.bg, App.focus, App.keys, App.status, Focus, Frame, Frame.regions, Theme, Theme.acc, Theme.acc2, Theme.acc3, Theme.bg, Theme.dim, Theme.fg, fn; core/shared: At, At.instant, fn; core/status: Status.flash; core/transcript: fn; keys: Keymap.first, Keymap.has_default_key, Keymap.hint, Keymap.key, Pane; session: State, fn; text: Decor, Region |
| `core::ui::code_hover` | 0.00 | 0 | 8 | core/docs: Docs.writer; core/root: App, App.docs, Focus, Frame, Frame.hover, Frame.pane_rects, Frame.regions, Theme, Theme.acc2, Theme.fg, Theme.panel, fn; text: Region |
| `core::ui::code_pane` | 0.00 | 0 | 2 | core/root: Theme, Theme.dim, Theme.fg; text: fn |
| `core::ui::codex_trust` | 0.00 | 0 | 7 | core/codex_trust: Answer; core/root: App, App.keys, Ext.doc, Theme, Theme.dim, Theme.ext, Theme.fg, Theme.panel, fn; keys: Keymap.key, Pane |
| `core::ui::field` | 0.00 | 0 | 2 | core/root: Theme, Theme.sel; text: Field |
| `core::ui::find` | 0.00 | 0 | 23 | core/docs: Docs.files; core/editor: Pass; core/root: App, App.docs, FindItem, FindItem.at, FindItem.path, FindItem.path_hits, FindItem.title, FindMode, Frame, Frame.find_deps, Frame.find_list, Frame.find_rows, Frame.pass, Overlay, ReadOf, Theme, Theme.acc, Theme.acc2, Theme.bg, Theme.dim, Theme.panel, Theme.sel, fn; core/shared: At; docs: Order, Snippet, Snippet.hits, Snippet.text; keys: Pane; text: Decor |
| `core::ui::find_query` | 0.00 | 0 | 10 | core/docs: Docs.files; core/root: App, App.docs, FindMode, Frame, Frame.find_order, Frame.find_regex, Theme, Theme.acc, Theme.acc2, Theme.del, Theme.dim, fn; docs: Order; keys: Pane |
| `core::ui::find_symbols` | 0.00 | 0 | 8 | core/docs: Docs.files; core/root: App, App.docs, FindMode, Theme, Theme.acc, Theme.dim, Theme.sel, fn; lsp: Symbol, Symbol.container, Symbol.name |
| `core::ui::float` | 0.00 | 0 | 15 | core/docs: Docs.writer; core/editor: Pass; core/root: App, App.docs, App.keys, Focus, Frame, Frame.float, Frame.pass, ScreenLayout, ScreenLayout.area, Theme, Theme.bg, Theme.dim, Theme.line, fn; keys: Keymap.first, Pane; text: fn |
| `core::ui::frame` | 0.00 | 0 | 12 | core/codex_trust: Answer; core/editor: Pass; core/root: FloatButton, Focus, KeyTarget, Overlay, Target; core/shared: At; core/watch_limit: Answer; docs: View; text: Decor, Region |
| `core::ui::ink` | 0.00 | 0 | 2 | core/root: Theme; text: Row |
| `core::ui::layout` | 0.00 | 0 | 30 | core/agent: Agent.view; core/attention: Attention.blinks, Attention.sound; core/docs: Docs.files, Docs.work, Docs.writer; core/editor: Mode; core/picker: ThemePicker.open; core/root: App, App.agent, App.attention, App.cfg, App.docs, App.music, App.picker, App.state, App.update, Config.agent_env, Config.notes_dir, Ext.doc, Focus, Frame, Frame.music_button, Frame.pass, Frame.session_buttons, Frame.sound_button, Frame.upgrade_button, Theme, Theme.bg, Theme.dim, Theme.ext, Theme.fg, fn; core/shared: fn; core/side: Class, Side, fn; core/version: Update.latest; docs: Note, Note.created, Note.modified, fn; music: Music.state, State; setup: AgentEnv.profile, State.tree, State.widths |
| `core::ui::paint` | 0.00 | 0 | 8 | core/root: App, App.keys, Frame, Theme, Theme.acc2, Theme.bg, Theme.del, Theme.fg, fn; keys: Keymap.first, Pane; text: fn |
| `core::ui::read` | 0.00 | 0 | 31 | core/agent: Agent.jobs; core/docs: Docs.files, Docs.work, Docs.writer; core/editor: Pass, Reader; core/root: App, App.agent, App.cfg, App.docs, App.focus, App.keys, App.state, Config.notes_dir, Focus, Frame, Frame.over_limit, Frame.pass, Frame.regions, Frame.spec_button, Frame.text_width, Frame.word_count, Frame.word_limit, ReadShown, Theme, Theme.acc, Theme.acc2, Theme.bg, Theme.dim, Theme.fg, fn; docs: Note, Note.path, fn; keys: Keymap.key, Pane; setup: State.files, State.show_recap; text: Region, fn |
| `core::ui::read_large` | 0.00 | 0 | 10 | core/docs: Docs.large, Docs.large_view, Docs.writer, Row; core/editor: Mode; core/root: App, App.docs, App.focus, Focus, Frame, Frame.regions, Theme, Theme.del, Theme.dim, fn; text: Region |
| `core::ui::rekey` | 0.00 | 0 | 17 | core/root: App, App.keys, App.rekey, Choice, FloatButton, Frame, Frame.float_buttons, KeyFloat, KeyTarget, Rekey.button, Rekey.float, Theme, Theme.acc, Theme.acc2, Theme.bg, Theme.del, Theme.dim, Theme.fg, Theme.panel, fn; keys: KeySeq, Keymap.keys_of, Pane, fn |
| `core::ui::review` | 0.00 | 0 | 6 | core/agent: Agent.jobs; core/root: App, App.agent, Theme, Theme.bg, Theme.del, Theme.dim, fn; docs: Note, Note.path |
| `core::ui::side_tabs` | 0.00 | 0 | 9 | core/agent: Agent.sides, Agent.threads; core/root: App, App.agent, Frame, Frame.side_tabs, Theme, Theme.acc, Theme.acc2, Theme.bg, fn; core/shared: At, fn |
| `core::ui::status` | 0.00 | 0 | 34 | core/agent: Agent.link, Agent.threads, Agent.view; core/docs: Docs.files, Docs.work, Docs.writer; core/editor: Mode; core/picker: ThemePicker.index, ThemePicker.open; core/root: App, App.agent, App.docs, App.focus, App.keys, App.overlays, App.picker, App.red, App.rekey, App.state, App.status, App.tips, FilePrompt, Focus, Frame, Frame.key_targets, Frame.over_limit, Frame.pass, Frame.word_count, Frame.word_limit, Overlay, Overlays.has, Rekey.button, Theme, Theme.acc, Theme.acc2, Theme.bg, Theme.del, Theme.dim, Theme.fg, Theme.panel, Theme.sel, fn; core/shared: At, At.instant, fn; core/status: Status.flash; core/tips: Tips.status; docs: fn; keys: Keymap.first, Keymap.key, Pane; setup: State.tree; text: Editor |
| `core::ui::status_seq` | 0.00 | 0 | 5 | core/root: App, Theme, Theme.acc2, fn |
| `core::ui::tab_row` | 0.00 | 0 | 11 | core/lsp: Shows; core/root: App, Focus, Frame, Frame.pane_rects, Frame.pass, Frame.tab_buttons, Theme, Theme.acc, Theme.acc2, Theme.bg, Theme.danger, Theme.dim, Theme.foreign, fn; core/tabs: Whose; core/transcript: fn |
| `core::ui::thread` | 0.00 | 0 | 13 | core/agent: Agent.threads, Agent.view; core/root: App, App.agent, App.focus, App.keys, Focus, Frame, Frame.play_buttons, Rows, Shown, Theme, Theme.acc2, Theme.bg, fn; core/shared: At; text: Decor |
| `core::ui::thread_chips` | 0.00 | 0 | 4 | core/root: Theme, fn; core/shared: fn; core/transcript: fn |
| `core::ui::tips` | 0.00 | 0 | 6 | core/root: App, Ext.doc, Frame, Frame.tip_buttons, Theme, Theme.ext, Theme.panel, fn; core/tips: fn |
| `core::ui::tree_strip` | 0.00 | 0 | 6 | core/docs: Docs.files; core/root: App, App.docs, Frame, Frame.view_buttons, Theme, Theme.acc, Theme.acc2, Theme.bg, Theme.dim, Theme.panel, fn; docs: View |
| `core::ui::watch_limit` | 0.00 | 0 | 10 | core/root: App, App.keys, Ext.doc, Theme, Theme.dim, Theme.ext, Theme.panel, fn; core/watch_limit: Answer; keys: Keymap.key, Pane |
| `core::work` | 0.00 | 0 | 42 | core/agent: Msg; core/chat_input: Msg; core/docs: Docs.files, Docs.work, Docs.writer, Msg; core/editor: Mode, Pass; core/jobs: Msg; core/recaps: Msg; core/root: App, App.cfg, App.docs, App.focus, App.now, App.overlays, App.state, Base, Cmd, Commands, Config.root, Focus, Msg, Out, Overlay, Overlays.has, Overlays.over, Task, Visit, Visit.edited, Visit.interactions, Visit.path, Why, fn; core/shared: At.local, Ticket, fn; docs: AtBase, BaseSaid, Rev, Source, fn; setup: Snapshot, State.file, State.files, fn; text: DeltaText |
| `core::work::image_names` | 0.00 | 0 | 9 | agent: Cmd, Event; core/agent: Agent.link, Msg; core/images: Msg; core/root: App, App.agent, Commands, Msg, fn |
| `core::work::meta` | 0.00 | 0 | 18 | agent: Cmd; core/agent: Msg; core/docs: Docs.files, Docs.writer; core/jobs: Msg; core/meta: Meta, Msg, Out, fn; core/root: App, App.cfg, App.docs, App.now, Commands, Config.offline, Config.root, Msg, RecapJob, RecapJob.buf, RecapJob.failed, RecapJob.meta, RecapJob.rel, fn; core/shared: At.local |
| `core::work::names` | 0.00 | 0 | 25 | agent: Cmd, fn; core/agent: Agent.link, Agent.names, Agent.threads, Msg; core/images: Msg; core/jobs: Msg; core/names: Msg, Out, fn; core/root: App, App.agent, App.cfg, App.now, App.state, Commands, Config.threads_key, Msg, RecapJob, fn; core/shared: At.instant, fn; core/titles: TitleJob; core/transcript: Msg, fn; setup: State.names, State.session, State.set_session |
| `core::work::recap` | 0.00 | 0 | 33 | agent: Cmd; core/agent: Agent.jobs, Agent.link, Agent.threads, Msg; core/docs: Docs.files, Docs.work, Msg; core/editor: Pass; core/jobs: Msg; core/meta: Msg; core/recaps: Msg, Out; core/reviews: Msg; core/root: App, App.agent, App.cfg, App.docs, App.now, App.state, Cmd, Commands, Config.offline, Config.root, Msg, RecapJob, RecapJob.auto, RecapJob.buf, RecapJob.failed, RecapJob.hash, RecapJob.meta, RecapJob.name, RecapJob.rel, RecapJob.review, RecapJob.text, RecapJob.title, fn; core/shared: At.instant, At.local; docs: RecapInput, RecapInput.commit, RecapInput.head, RecapInput.rel, RecapInput.text; setup: Recap, State.file, State.files, State.show_recap |
| `core::work::review` | 0.00 | 0 | 22 | agent: Cmd; core/agent: Agent.jobs, Msg; core/docs: Docs.files, Docs.writer; core/editor: Mode, Pass; core/jobs: Msg; core/reviews: Msg, Out, Review; core/root: App, App.agent, App.cfg, App.docs, App.keys, App.now, Commands, Config.offline, Config.root, Msg, RecapJob, fn; core/shared: At.instant; keys: Keymap.key, Pane |
| `core::work::title` | 0.00 | 0 | 26 | agent: Cmd, fn; core/agent: Agent.jobs, Agent.link, Agent.titles, Msg; core/docs: Docs.files, Docs.writer, Msg; core/editor: Msg; core/jobs: Msg; core/meta: fn; core/root: App, App.agent, App.cfg, App.docs, App.now, Commands, Config.offline, Msg, RecapJob, fn; core/shared: At.local, At.today; core/titles: Msg, Out, TitleJob, TitleJob.old, TitleJob.opened, fn; docs: fn |
| `docs::find_member` | 0.00 | 0 | 3 | docs: FindRules, Verdict; text: CodeKinds |
| `docs::notes::sums` | 0.00 | 0 | 1 | setup: fn |
| `docs::search_lines` | 0.00 | 0 | 4 | docs: Group, Note, Snippet, fn |
| `docs::tree::changes` | 0.00 | 0 | 2 | docs: ChangeKind |
| `docs::tree::sections` | 0.00 | 0 | 1 | docs: Entry |
| `docs::tree::shown` | 0.00 | 0 | 3 | docs: Row, Structure, View |
| `keys::actions` | 0.00 | 0 | 4 | keys: Action, Group, Pane, fn |
| `keys::actions::later` | 0.00 | 0 | 2 | keys: Action, fn |
| `mcp` | 0.00 | 0 | 10 | board: Ctx, Journal, fn; core/shared: fn; core/side_chats: fn; core/transcript: fn; setup: fn |
| `music::output` | 0.00 | 0 | 3 | music: Control, Synth, fn |
| `procs::linux` | 0.00 | 0 | 1 | procs: Proc |
| `procs::macos` | 0.00 | 0 | 1 | procs: Proc |
| `runtime` | 0.00 | 0 | 3 | core/root: Machine; setup: fn; text: DateFormat |
| `runtime::clock` | 0.00 | 0 | 1 | core/shared: At |
| `runtime::disk_look` | 0.00 | 0 | 10 | atomic: fn; docs: Look, Look.branches, Look.exist, Look.notes, Look.number, Look.open, Look.root, Look.sessions, Look.stamp, Seen, Stamp, fn; repo: fn; setup: fn |
| `runtime::driver` | 0.00 | 0 | 51 | agent: Event; core/agent: Msg; core/background: Background.list; core/chat_input: Msg, Out; core/docs: Msg; core/editor: Msg; core/root: App, App.bg, App.quit, App.screen, Cmd, Commands, Config, Config.agent_env, Config.root, Config.user_config, Machine, Msg, Sub, Target, fn; core/shared: At, At.instant; core/terms_io: Msg, TermCmd; core/transcript: Msg; runtime: BoardEye, BoardEye.look, Context, Context.clone, Context.decor, Context.opener, Mouse.message, Mouse.place_of, Mouse.show, PtySubs, PtySubs.sync, Screen, Services, Services.poll, Services.screens, Services.servers, Services.stop_agent, Services.take, Services.telemetry, Services.tell_terms, Services.term_news, Services.terminal_printed, Services.terminal_text, Services.wait, Terminal, Terminal.copied, Terminal.frame, Terminal.mouse, Terminal.take, fn; setup: AgentEnv.sources, fn; telemetry: Telemetry, Telemetry.finish; text: Decor |
| `runtime::driver::steps` | 0.00 | 0 | 4 | core/root: Cmd, Msg; runtime: Mouse, fn |
| `runtime::driver_screen` | 0.00 | 0 | 7 | core/root: FloatButton, Focus, KeyTarget, Target; docs: View; runtime: Mouse, Mouse.place_of, Mouse.places; text: Region |
| `runtime::find::file` | 0.00 | 0 | 5 | docs: Ask, Hit, Snippet, fn |
| `runtime::large_save` | 0.00 | 0 | 13 | atomic: fn; core/docs: Base, Draft, Saved, Sized, Waiting, Written; core/root: BaseHash; runtime: Over, Sum, fn |
| `runtime::line_scan` | 0.00 | 0 | 1 | text: LineIndex |
| `runtime::link_resolve` | 0.00 | 0 | 7 | atomic: fn; docs: Bases, Bases.dirs, Bases.doc, Bases.home, Bases.notes, Opening, fn; text: Found, Target, fn |
| `runtime::lsp_servers` | 0.00 | 0 | 18 | core/lsp: Key.checkout, Key.language, Looked, LspCmd, News, Run, Run.clone, Run.key, Wanted, Wanted.command, Wanted.limits, Wanted.options, Wanted.run; core/root: Msg, Sub; lsp: Cmd, Language, Start, fn; runtime: Server, fn; setup: fn |
| `runtime::perform_backup` | 0.00 | 0 | 13 | atomic: fn; core/root: BaseHash, FileOp, Found, Msg, Reconcile, Refusal, Side, Version, Versions; runtime: Context, Context.locks; text: fn |
| `runtime::perform_board` | 0.00 | 0 | 4 | board: How, Journal; core/board_link: BoardAsk, BoardNews |
| `runtime::perform_files` | 0.00 | 0 | 34 | atomic: fn; core/root: BaseHash, Diffed, FileOp, LinkAsk, LinkAsk.dirs, LinkAsk.doc, LinkAsk.found, LinkAsk.notes, Msg, Refusal, Visible, Why, Wrap, fn; core/shared: Ticket; docs: Bases, Opening, Source, Store, fn; runtime: Context, Context.decor, Context.large, Context.locks, Context.placed, Over, fn; text: Diff, DiffAsk, DiffAsk.key, DiffAsk.label, DiffAsk.new, DiffAsk.old, DiffAsk.path, DiffAsk.width, Kept, Shared, fn |
| `runtime::perform_forks` | 0.00 | 0 | 9 | board: fn; core/codex_trust: Ask; core/root: ForkAsk, Msg, Told; setup: Answers, fn |
| `runtime::range_read` | 0.00 | 0 | 9 | core/docs: Check, Check.block, Check.first, Check.stamp, Check.sums, Failure, LargeCmd, LargeMsg, Stamp, Stamp.file, Stamp.len; runtime: Sum, fn |
| `runtime::services` | 0.00 | 0 | 19 | agent: AgentHandle, Event, fn; core/lsp: LspCmd; core/root: Cmd, FindCmd, Msg, Sub; core/terms_io: TermCmd; music: Player, Player.ask; runtime: Ptys, Servers, Servers.finish, Servers.send, Servers.sync, Settings, Worker, fn; session: Resume, Sessions, Sessions.finish, Sessions.news, Sessions.notify, Sessions.open, Sessions.open_shell, Sessions.paste, Sessions.printed, Sessions.put, Sessions.screens, Sessions.scroll, Sessions.size, Sessions.stop_all, Sessions.tell, Sessions.text, Sessions.watch, Sessions.write, fn; telemetry: Telemetry, Telemetry.finish_until, Telemetry.record, Telemetry.tick |
| `runtime::syntax_watch` | 0.00 | 0 | 3 | core/root: Msg; runtime: fn |
| `runtime::tab_whose` | 0.00 | 0 | 6 | core/root: Msg, fn; core/shared: Ticket; core/tabs: Facts, Files, Files.checkout, Files.tabs, Nested |
| `runtime::terminal` | 0.00 | 0 | 27 | core/root: App, App.quit, Cmd, Commands, Msg, fn; core/shared: At; runtime: Executor, Exit, Hold, Input, Input.event, Input.read, Mouse, Redraw, Restore, Screen, Start, Start.first, Start.given_up, Start.music, Writes, Written, fn |
| `runtime::terminal::caret` | 0.00 | 0 | 1 | core/root: Caret, Caret.block, Caret.color |
| `runtime::terminal::effects` | 0.00 | 0 | 7 | core/root: Cmd; runtime: Bytes, Executor, fn; text: fn |
| `runtime::terminal::modes` | 0.00 | 0 | 4 | core/root: App, Caret, fn; runtime: fn |
| `runtime::tree_git` | 0.00 | 0 | 11 | atomic: fn; docs: Change, ChangeKind, Made, Scan, Scanned, Want, fn; runtime: Link, Walk, Walked |
| `runtime::tree_git_base` | 0.00 | 0 | 4 | docs: Answer, Ask, Found, fn |
| `session::hooks` | 0.00 | 0 | 1 | session: State |
| `session::screen` | 0.00 | 0 | 1 | session: Replies |
| `session::shells` | 0.00 | 0 | 1 | core/shared: fn |
| `setup::codex_trust` | 0.00 | 0 | 2 | session: fn; setup: fn |
| `setup::config::change` | 0.00 | 0 | 5 | atomic: fn; setup: Recipes, UserConfig, fn |
| `setup::config::consent_ask` | 0.00 | 0 | 10 | setup: Answer, Origin, Owner, Owner.config, Owner.locks, Owner.user, RepoFile, RepoFile.allowed, RepoFile.home, RepoFile.root, Terminal, Terminal.input, Terminal.out, fn |
| `setup::config::file_choice` | 0.00 | 0 | 6 | setup: Sources, Sources.profile, UserConfig, fn |
| `setup::config::keys_write` | 0.00 | 0 | 7 | keys: KeySeq, KeySpec, Pane; setup: UserConfig, fn |
| `setup::config::lsp_choice` | 0.00 | 0 | 4 | lsp: Choice, Entry, Entry.off, Entry.on, Language, fn |
| `setup::config::lsp_write` | 0.00 | 0 | 9 | lsp: Entry, Entry.off, Entry.on; setup: Sources, UserConfig, fn |
| `setup::config::models` | 0.00 | 0 | 1 | setup: Kind |
| `setup::config::paths` | 0.00 | 0 | 3 | atomic: fn; setup: UserConfig, fn |
| `setup::doctor::agent_checks` | 0.00 | 0 | 10 | agent: Cmd, Event; keys: Pane; setup: AgentEnv.untrusted, Out, Paths, Paths.env, Paths.root, Source, fn |
| `setup::doctor::notes` | 0.00 | 0 | 12 | setup: Location, Out, Paths, Paths.repo_notes, Paths.root, State, SyncLock, UserConfig, fn |
| `setup::doctor::off` | 0.00 | 0 | 8 | setup: AgentEnv.agents_error, AgentEnv.off, Answers, Out, Out.origin, Out.problem, Paths, Paths.agents_off, Paths.env, Terminal, fn |
| `setup::doctor::release` | 0.00 | 0 | 3 | core/version: fn; setup: Build, Out |
| `setup::doctor::setup` | 0.00 | 0 | 15 | repo: fn; setup: AgentEnv.clone, AgentEnv.sources, AgentEnv.vars, Out, Out.color, Paths, Paths.env, Paths.locks, Paths.repo_notes, Paths.root, Paths.settings, Place, UserConfig, UserConfig.agent, UserConfig.notes, UserConfig.system_ca, fn |
| `setup::doctor::upgrade` | 0.00 | 0 | 6 | repo: fn; setup: Build, Out, Out.stdout, fn |
| `setup::fonts::catalog` | 0.00 | 0 | 3 | setup: Font, Origin, Part |
| `setup::logs::shared_docs` | 0.00 | 0 | 1 | setup: DocLog |
| `setup::sync::conflict` | 0.00 | 0 | 2 | setup: Stage, State |
| `setup::sync::killed` | 0.00 | 0 | 1 | atomic: fn |
| `setup::sync::mirror` | 0.00 | 0 | 2 | atomic: fn |
| `setup::sync::pull` | 0.00 | 0 | 4 | setup: Stage, State, fn |
| `tea_demo::core::app::keys` | 0.00 | 0 | 13 | tea_demo: Action, Choice, Cmd, Keymap.action, Keymap.hint, Layout, Model, Model.keymap, Model.overlays, Msg, Overlay, Panel, fn |
| `tea_demo::core::app::links` | 0.00 | 0 | 16 | tea_demo: Choice, Cmd, ConflictDialog, Disk, Model, Model.board, Model.overlays, Model.size, Model.status, Model.store, Msg, Notice, Out, Overlay, Saved, fn |
| `tea_demo::core::app::view` | 0.00 | 0 | 15 | tea_demo: Action, Board.is_seeding, Board.seed, Layer, Layout, Model, Model.backup, Model.board, Model.overlays, Model.size, Model.status, Model.store, Msg, Overlay, Panel, State, Store.is_saving, Store.state, Ui, fn |
| `tea_demo::core::board::tile::view` | 0.00 | 0 | 5 | tea_demo: Hue.0, Msg, Tile, Tile.area, Tile.hue, Ui, Ui.buffer, fn |
| `tea_demo::core::board::view` | 0.00 | 0 | 5 | tea_demo: Areas, Areas.button, Areas.field, Board, Msg, Ui, Ui.buffer, fn |
| `tea_demo::core::store::update` | 0.00 | 0 | 1 | tea_demo: Out |
| `tea_demo::runtime::hit_map` | 0.00 | 0 | 2 | tea_demo: Hit, Msg |
| `tea_demo::runtime::input` | 0.00 | 0 | 2 | tea_demo: Event, Input |
| `tea_demo::runtime::keys` | 0.00 | 0 | 5 | tea_demo: Action, Binding, Chord, Keymap, Panel |
| `text::clipboard` | 0.00 | 0 | 1 | setup: fn |
| `text::code` | 0.00 | 0 | 9 | core/root: Theme; text: Hue, Ink, Kind, Rendered, Row, Tone, fn |
| `text::decor::last` | 0.00 | 0 | 1 | core/root: fn |
| `text::decor::paint` | 0.00 | 0 | 8 | text: Decor, Kept, Kind, Mark, Row, fn |
| `text::edit` | 0.00 | 0 | 2 | text: DateKey, Editor, Editor.date |
| `text::editor::history` | 0.00 | 0 | 5 | text: Known, Loglet, Mark, Op, Shared |
| `text::markdown::code` | 0.00 | 0 | 8 | text: Fence, Mark, Parse, Parse.doc, Rendered, fn |
| `text::markdown::doc_comment` | 0.00 | 0 | 14 | text: Fence, Hue, Ink, Mark, Md, Parse, Parse.doc, Rendered, Rendered.code, Rendered.lines, Rendered.rows, Rendered.starts, Renderer, Row, fn |
| `text::markdown::kept::lines` | 0.00 | 0 | 1 | text: Mark |
| `text::markdown::kept::live` | 0.00 | 0 | 1 | text: Rendered, Rendered.lines |
| `text::markdown::kept::tags` | 0.00 | 0 | 2 | docs: fn; text: Mark |
| `text::markdown::kept::walk` | 0.00 | 0 | 4 | text: Block, BlockTags, Mark, Parse |
| `text::markdown::kept::words` | 0.00 | 0 | 2 | text: Parse |
| `text::markdown::starts` | 0.00 | 0 | 6 | text: Mark, Renderer, Renderer.code_rows, Renderer.front_rows, Renderer.out, Renderer.width, ToSource, fn |
| `text::markdown::table_dash` | 0.00 | 0 | 7 | text: Cell, Finder, Model, Part, Source, fn |
| `text::markdown::table_line` | 0.00 | 0 | 4 | text: Finder, Part, fn |
| `text::markdown::themed` | 0.00 | 0 | 9 | core/root: Theme, fn; text: Mark, Parse, Rendered, fn |
| `text::windows::look` | 0.00 | 0 | 1 | text: Kind |
| `main` | 0.02 | 1 | 64 | atomic: fn; board: Journal, Watch, fn; core/root: App, Config, Config.agent_env, Config.notes_repo, Config.offline, Config.root, Config.user_config, Machine, fn; keys: fn; main: fn; mcp: fn; music: Output; repo: Limits, fn; runtime: Restore, Start, fn; setup: AgentEnv, AgentEnv.off, AgentEnv.sources, Answers, Command, DoctorFlags, NotesRepo, Owner, Paths, Syncer, Terminal, UserConfig, fn; tea_demo: fn; telemetry: Telemetry |
| `runtime::perform` | 0.02 | 1 | 50 | agent: Api, fn; core/root: Cmd, FileOp, KeysNow, Msg, Own, PasteInto, Saved, Setting; core/syntax_ask: SyntaxMsg; docs: fn; procs: fn; runtime: Placed, fn; setup: Logs, Recipes, Sources, State, System, UserConfig, fn; text: Decor, fn |
| `text::markdown::kept` | 0.02 | 1 | 47 | core/root: fn; docs: fn; text: Annotation, BlockState, BlockTags, BlockView, Change, Change.held, Change.new_end, Change.old_end, Chunks, Chunks.hashes, Docs, Docs.lines, Docs.of, Docs.on, Docs.span, Docs.version, Light, Lines, Lines.len, Live, Mark, Notes, Notes.all, Notes.changed, Notes.of, Notes.on, Notes.put, Notes.rows, Offsets, Offsets.add_rows, Offsets.extend, Offsets.get, Offsets.last, Offsets.len, Offsets.range, Offsets.search, Offsets.shift_from, Offsets.splice, Offsets.truncate, Old, Old.next, Parse, Parse.clone, Parse.front, Parse.is_code, Parse.light, Pass, Pass.count, Pass.counted, Pass.dirty, Pass.kept, Pass.owned, Pass.remade, Pass.resized, Pass.shift, Pass.since, Pass.skim, Pass.skim_row, Pass.stale, Pass.tail, Pass.walked, Pass.window, Pass.wrapped, Place, Place.at, Place.fenced, Place.next, Remade, Remade.from, Remade.number, Remade.to, Row, Run, Run.first, Run.len, Since, Spare, Spare.put, Spare.take, Spare.trim, Spared, Spliced, Splits, Stop, Walk, Walk.at, Walk.fenced, Walk.line, fn |
| `core::ui::overlays` | 0.02 | 1 | 42 | core/docs: Docs.writer; core/editor: Pass; core/help: KeyHelp.file, KeyHelp.pane; core/picker: ThemePicker.index; core/root: App, App.docs, App.font_tip, App.key_help, App.keys, App.machine, App.overlays, App.picker, Ext.doc, Facts.version, FontTip.installed, FontTip.lacks, FontTip.list, FontTip.shows_list, Frame, Frame.codex_answers, Frame.conflict_answers, Frame.conflict_explain, Frame.external_answers, Frame.float, Frame.font_button, Frame.font_items, Frame.key_targets, Frame.layers, Frame.music_answers, Frame.recipe_answers, Frame.syntax_answers, Frame.watch_limit_answers, KeyTarget, Layer, Overlay, Overlays.over, ScreenLayout, ScreenLayout.float, ScreenLayout.layers, Theme, Theme.acc, Theme.acc2, Theme.dim, Theme.ext, Theme.fg, Theme.panel, Theme.sel, fn; keys: Keymap.key, Pane, fn |
| `core::app::msg` | 0.02 | 1 | 41 | agent: Api, Event, fn; core/board_link: BoardNews; core/codex_trust: Told; core/docs: LargeMsg; core/editor: Annotated; core/lsp: News; core/root: Diffed, FileOp, Found, NoLink, Own, PasteInto, Pointed, Refusal, Saved, Setting, Told, Why; core/shared: Ticket; core/syntax_ask: SyntaxMsg; core/tabs: Facts, Files; docs: Answer, AtBase, Note, Opened, Opening, Out, RecapInput, Scanned, Seen, StructureNow; keys: Keymap; procs: Proc; session: News, Snap; text: Kept, Shared |
| `core::app::wake` | 0.03 | 1 | 39 | core/agent: Agent.chat, Agent.cli, Agent.hold, Agent.link, Agent.threads, Agent.view, Msg; core/attention: Attention.blinking; core/background: Background.list; core/docs: Docs.files, Docs.writer; core/editor: Mode; core/hold: fn; core/root: App, App.agent, App.attention, App.bg, App.docs, App.held, App.now, App.quit, App.rekey, App.status, App.wakes, Ask, Commands, Held.until, Msg, Rekey.float, Told, fn; core/shared: At.instant; core/status: Msg, Status.ends_at; core/transcript: fn; session: State, fn |
| `core::app` | 0.03 | 1 | 34 | core/agent: Agent; core/attention: Attention; core/background: Background; core/base_pick: BasePick; core/docs: Docs; core/help: KeyHelp; core/key_seq: KeySeq; core/lsp: Lsp; core/nav: Nav; core/picker: ThemePicker; core/root: Config, Facts, FontTip, Held, LinkWait, Overlays, Own, Pointer, Rekey, StepWait, TabRun, Wakes; core/shared: At; core/side: SidePanels; core/status: Status; core/syntax_ask: SyntaxAsk; core/tips: Tips; core/version: Update; core/watch_limit: WatchLimit; keys: Keymap; music: Music; responsiveness: Responsiveness; setup: State |
| `core::app::steps` | 0.03 | 1 | 33 | core/agent: Agent.cli, Agent.threads, Agent.view, Msg; core/chat_input: Msg; core/docs: Docs.files, Docs.writer; core/editor: Mode; core/root: App, App.agent, App.cfg, App.docs, App.focus, App.overlays, App.state, App.step_read, Cmd, Commands, Config.root, Focus, Msg, Overlay, Overlays.bottom_up, Place, Refreeze, StepMsg, StepOut, StepOutput, Task, Why, fn; core/shared: Item, Ticket, ToolUse; core/side: Side; core/transcript: Msg; docs: Source; setup: State.session, State.tree_view |
| `core::app::note_tabs` | 0.03 | 1 | 30 | core/agent: Agent.cli; core/docs: Docs.all_tabs, Docs.files, Docs.tabs, Docs.writer, Msg, Out; core/editor: Mode, Pass; core/picker: ThemePicker.open; core/root: App, App.agent, App.cfg, App.docs, App.focus, App.picker, App.state, Cmd, Commands, Config.root, Focus, Place, Pointed, Target, Why, fn; core/tabs: Msg, Out, Tabs; docs: Source; setup: LastDoc, State, State.session, State.session_docs, State.session_tabs |
| `runtime::guard` | 0.04 | 1 | 28 | agent: fn; core/board_link: Again, BoardAsk, BoardNews; core/docs: LargeCmd; core/root: Cmd, Cmd.asks, Cmd.at, FileOp, Found, Msg, Own, PasteInto, Refusal, Saved, Setting, Why; core/shared: Ticket; docs: Ask, AtBase, BaseSaid, Opened, Scan, Scanned, StructureNow; runtime: Context; setup: State |
| `core::app::find::model` | 0.04 | 1 | 27 | core/root: FindCmd, FindMode, FindMode.step_in, Msg, Out, PathMatch, Ranked, Ranked.lower, Ranked.paths, Ranked.text, Searched, Searched.ask, Searched.blank, Symbols, TextMatch; core/shared: Latest, Latest.resolve, Latest.start, Latest.value; docs: Ask, DirAsk, FindRules, FindRules.order, FindRules.page, Hit, Note, Order, Order.other, Out, Snippet, fn; text: CodeKinds, Field, Field.set, Field.trim, Kept |
| `runtime::executor` | 0.04 | 1 | 26 | agent: AgentHandle, Event; core/root: Cmd, Msg, Sub; docs: Look, Seen; runtime: Aborts, Aborts.abort, Aborts.clone, Aborts.keep, AgentGate, Budget, Context, Context.decor, Context.locks, Lane, Lane.close, Lane.push, Lane.queued_writes, Minutes, Release, Services, Sources, Writer, Writer.expect, Writer.push, Writer.settle, fn; telemetry: Telemetry; text: Decor, fn |
| `setup::doctor::checks` | 0.04 | 1 | 26 | docs: Structure, fn; lsp: System; music: fn; repo: fn; runtime: fn; setup: AgentEnv.off, AgentEnv.vars, Change, Fix, Out, Out.failed, Paths, Paths.agents_off, Paths.answers, Paths.env, Paths.locks, Paths.notes_dir, Paths.root, Place, Problem, Source, UserConfig, UserConfig.highlight, UserConfig.keymap, UserConfig.keys, UserConfig.music, UserConfig.profiles, fn |
| `core::app::chat_view` | 0.04 | 1 | 25 | core/root: Asked, Follow, Freeze, Freeze.again, Freeze.holds, Freeze.key, Freeze.moved, Freeze.peek, Freeze.refreeze, Freeze.rows, Freeze.take, Kept, Live, Live.after, Live.at, Live.names, Msg, Out, Places, Refreeze, Round, Shown, Then, Transcript, Transcript.cursor, Transcript.drag_to, Transcript.enter_at, Transcript.focus, Transcript.go_to_end, Transcript.go_to_last_text, Transcript.key, Transcript.move_rows, Transcript.on, Transcript.place, Transcript.places, Transcript.put, Transcript.selection, Transcript.set_free, Transcript.show_rows, Transcript.unselect, fn; core/shared: At; core/transcript: RowPlace, Threads, fn; text: Row, fn |
| `core::app::say` | 0.04 | 1 | 24 | core/agent: Msg; core/chat_input: Msg; core/docs: Docs.writer, Msg; core/editor: Mode, Msg, Pass, Say; core/root: App, App.docs, App.focus, Commands, Focus, Place, fn; text: fn |
| `core::ui::write` | 0.04 | 1 | 24 | core/agent: Agent.view; core/docs: Docs.writer; core/editor: Pass; core/root: App, App.agent, App.docs, App.focus, Focus, Frame, Frame.over_limit, Frame.pass, Frame.regions, Frame.text_width, Frame.word_count, Frame.word_limit, RowSpan, Theme, Theme.acc2, Theme.bg, Theme.fg, fn; text: Decor, Region |
| `core::app::link_open` | 0.04 | 2 | 47 | core/agent: Agent.threads, Agent.view, Msg; core/docs: Docs.files, Docs.writer, Msg; core/editor: Msg, Pass; core/root: App, App.agent, App.cfg, App.docs, App.focus, App.link_wait, App.pointer, App.state, Cmd, Commands, Config.root, Focus, Msg, Pointer.ctrl, Pointer.moved, Pointer.rows, Pointer.sel, TabChange, Task, WaitMsg, WaitOut, fn; core/shared: Ticket; docs: Opening; keys: Pane; lsp: Kind; setup: State.session; text: Found, Region, Selection, Target, fn |
| `core::app::new` | 0.05 | 3 | 66 | agent: Api; core/agent: Agent, Agent.link, Msg; core/attention: Attention; core/background: Background; core/board_link: Msg; core/codex_trust: CodexTrust; core/docs: Docs, Docs.files, Msg; core/help: KeyHelp; core/jobs: Msg; core/key_seq: KeySeq; core/picker: Msg; core/recaps: Msg; core/root: AgentLink, App, App.agent, App.cfg, App.docs, App.focus, App.font_tip, App.music, App.picker, App.rekey, App.start_waits, App.state, Cmd, Commands, Config, Config.agent, Config.agent_env, Config.notes_dir, Config.programs, Config.root, Config.user_config, Files, Focus, LogsMsg, Msg, SavedLogs, fn; core/shared: At, At.instant, At.local, Programs.clone; core/terms_io: Terminals; core/tips: Tips; core/version: Update; docs: Store; music: Music, Music.config; responsiveness: Responsiveness; setup: AgentEnv.agents_error, AgentEnv.off, AgentEnv.shell_vars, AgentEnv.trusted, AgentEnv.vars, Logs, State, State.drafts, State.moves, State.session_tabs, State.tree, UserConfig, UserConfig.auto_recap, UserConfig.keymap, UserConfig.width, fn; text: DateFormat |
| `core::docs::loads` | 0.05 | 1 | 22 | core/docs: Docs, Docs.files, Docs.load_before, Docs.moving, Docs.writer, Docs.writes, Moves.from, Moves.held_over, Moves.hold, Moves.last_name, Moves.sent_source, Moves.source_of, Moves.to, Out, fn; core/editor: Msg, fn; core/root: Cmd, Effect, Files.current, Files.notes, Files.shared_body_of, Files.waiting_load, Msg, Out, Task, Writes.new_again, Writes.unsaved; core/shared: Ticket; docs: Note; text: Shared |
| `core::ui::layers` | 0.05 | 1 | 22 | core/docs: Docs.writer; core/editor: Pass; core/root: App, App.docs, App.overlays, Body, Focus, Overlay, Overlays.bottom_up, Overlays.over, Rows, fn |
| `core::ui::tree` | 0.05 | 1 | 21 | core/agent: Agent.jobs; core/docs: Docs.files; core/root: App, App.agent, App.docs, App.focus, App.state, Focus, Frame, Frame.find_regex, Frame.tree_base, Frame.tree_fold, Frame.tree_moves, Frame.tree_rows, Theme, Theme.acc, Theme.acc2, Theme.bg, Theme.dim, Theme.fg, Theme.panel, Theme.sel, fn; docs: ChangeKind, Kind, Row, Row.depth, Row.kind, Row.name, Row.rel, Row.section, View; keys: Pane; setup: State.files, State.session |
| `core::ui::write::write_shown` | 0.05 | 1 | 21 | core/docs: Docs.writer; core/editor: Pass; core/root: App, App.docs, RowSpan, Theme, Window, Window.line0, Window.line_rows, Window.starts, WindowOf, fn; text: Decor, Row, fn |
| `tea_demo::runtime::executor` | 0.05 | 1 | 21 | tea_demo: Cmd, Disk, Event, FileText, Msg, Resolution, Save, Save.base, Save.text, Seed, Taken, Ticket, Written |
| `text::markdown::table_draw` | 0.05 | 1 | 21 | text: Cell, Cell.blocks, Cell.col, Cell.cols, Cell.row, Cell.text, Hue, Ink, Model, Model.align, Model.bands, Model.caption, Model.cells, Model.cols, Model.head, Model.parts, Part, Row, fn |
| `agent::acp` | 0.05 | 1 | 19 | agent: Action, Can, Choice, Cmd, Command, DiffView, Event, Fork, Setting, fn |
| `core::transcript::lay` | 0.05 | 1 | 19 | core/root: fn; core/shared: Item, Items; core/transcript: fn; text: Code, Code.paint, Hue, Ink, Lit, Row, Row.clock, Row.fill, fn |
| `core::agent` | 0.05 | 4 | 75 | agent: Attachment, Cmd, Command, fn; core/agent: fn; core/board_link: BoardLink, Msg, Out, fn; core/chat_input: Msg, Out; core/hold: Hold, Msg, Out, fn; core/images: Out, fn; core/jobs: Jobs, Msg, Out; core/names: Msg, Names, Out; core/root: AgentLink, AgentLink.name_model, ChatPane, ChatView, Cmd, Msg, Out; core/shared: fn; core/side_chats: Msg, Out, SideChats, fn; core/terms_io: Msg, Out, Terminals, Terminals.choose, Terminals.slot_of_fork, Terminals.zendo_id, fn; core/titles: Msg, Out, Titles; core/transcript: Msg, Out, Threads, fn |
| `core::chat_input::composer` | 0.06 | 2 | 36 | agent: Attachment, Command; core/chat_input: AtKey, AtPick, ChipMove, ChipView, Msg, Out, Slash, Slash.commands, Slash.hits, Slash.open, Slash.sel, Tools, fn; core/shared: Chip, Chip.attach, Chip.context, Chip.label, Latest, Latest.cancel, Latest.resolve, Latest.start, Ticket, fn; docs: Opened; setup: DraftChip, InputDraft, InputDraft.about, InputDraft.chips, InputDraft.context, InputDraft.default, InputDraft.text, SavedChip, Sent, Sent.chips, Sent.text; text: Editor, Editor.clone, Editor.col, Editor.dirty, Editor.in_fence, Editor.is_empty, Editor.lines, Editor.move_to_end, Editor.opens_fence, Editor.row, Editor.take, Editor.text, Editor.type_str, fn |
| `core::terms_io::terminals` | 0.06 | 1 | 18 | core/shared: Programs, Programs.handoff, Programs.home, Programs.shell, fn; core/terms_io: Msg, Out, TermCmd, fn; session: Command, Fact, Message, News, News.ended, News.facts, News.finished, News.messages, Output, Snap, State, fn |
| `core::ui::read_plan` | 0.06 | 1 | 18 | core/docs: Docs.files, Docs.writer; core/editor: Geometry, Pass; core/root: App, App.docs, ReadOf, ReadShown, fn; docs: Note, Note.path, Note.title; text: Decor, Editor |
| `core::docs` | 0.06 | 4 | 65 | core/docs: Follow, LargeDocs, LargeDocs.event, LargeDocs.shown, LargeEvent, Loads, Loads.answered, Loads.asked, Loads.before, Loads.forget, Moves, Moves.0, Moves.2, Moves.answered, Moves.any, Moves.asked, Moves.from, Moves.goes_to, Moves.goes_under, Moves.held_after, Moves.held_writes, Moves.now, Moves.rebase, Moves.release, Moves.tree_move, Moves.tree_under, Moves.writes_after, Moves.writes_back, View, fn; core/editor: Msg, Out, Writer, Writer.unsaved_of, Writer.written_docs, fn; core/root: BaseHash, Cmd, Conflicts, Conflicts.holds, Conflicts.text_of_zendo, Effect, FileOp, Files, Files.body_of, Files.current, Files.text_of, Files.waiting_load, LogsMsg, Msg, Out, Work, Writes, Writes.held_paths, Writes.runs, Writes.text_of, Writes.waiting_paths, Writes.waits, fn; core/tabs: Msg, Out, Tabs; setup: Logs, Tabs; text: Shared, Typed, fn |
| `core::app::fit::chat` | 0.06 | 1 | 16 | core/agent: Agent.threads, Agent.view, Msg; core/editor: Pass; core/root: App, App.agent, App.now, App.sized, Base, Focus, Msg, ScreenLayout, ScreenLayout.area, fn; core/shared: At.instant; core/transcript: Msg, fn |
| `core::app::sub` | 0.07 | 1 | 15 | core/agent: Agent.cli; core/board_link: BoardWatch; core/docs: Docs.files; core/lsp: Wanted; core/root: App, App.agent, App.docs, App.state, fn; docs: Look, Scan; setup: State.tree |
| `core::docs::large::owner` | 0.07 | 2 | 30 | core/docs: Check, Edit, Failure, LargeCmd, LargeMsg, Op, Part, Row, Saved, Scan, Stamp, Told, Writing, fn; core/root: Cmd, Task; core/shared: Latest, Latest.cancel, Latest.edit, Latest.is_waiting, Latest.resolve, Latest.start, Latest.value, Ticket; text: Kind, Line, Read, Read.bytes, Read.kind, Refused, Shape, Shape.budget, Windows |
| `core::transcript::lay::after` | 0.07 | 1 | 15 | agent: ToolInfo.place; core/shared: Item, Items.get, Items.running_run, ToolUse, ToolUse.info, ToolUse.kind, ToolUse.title, fn; core/transcript: Thread, Thread.busy, Thread.items, Thread.news, Thread.queue; session: State; text: Hue, Ink, Place, Row, fn |
| `setup::doctor::fix` | 0.07 | 1 | 15 | agent: Cmd, Event; atomic: fn; docs: Issue, Structure, fn; setup: AgentEnv.untrusted, Out, Paths, Paths.agents_off, Paths.env, Paths.locks, Paths.root, UserConfig, fn |
| `board::tools` | 0.08 | 1 | 12 | board: Event, Journal, Journal.state, Journal.transact, Kind, Msg, Msg.kind, State, Status, fn |
| `core::ui::conflict` | 0.08 | 1 | 12 | core/docs: Docs.conflicts; core/root: App, App.docs, App.screen, Ext.doc, Row, Theme, Theme.add, Theme.del, Theme.dim, Theme.ext, Theme.fg, Theme.panel, fn |
| `runtime::terminal::start` | 0.08 | 2 | 24 | atomic: fn; core/music: Msg; core/root: App, App.cfg, Cmd, Config.root, Msg, fn; core/tips: Msg; music: Output; runtime: Context, Executor, Hold, Screen, fn; setup: Syncer; telemetry: Telemetry |
| `runtime::tree_git_read` | 0.08 | 1 | 12 | docs: AtBase, BaseSaid, Found, Rev, fn; repo: fn; runtime: fn; setup: fn |
| `setup::doctor::project` | 0.08 | 1 | 12 | docs: fn; lsp: System; repo: fn; setup: AgentEnv.problems, Asker, Out, Paths, Paths.env, Paths.locks, Paths.root, Place, UserConfig, fn |
| `core::app::worktree` | 0.09 | 2 | 22 | core/agent: Agent.cli, Agent.jobs, Agent.link, Agent.threads, Msg; core/docs: Docs.files, Msg; core/jobs: Msg; core/root: App, App.agent, App.cfg, App.docs, App.keys, App.now, App.state, Cmd, Commands, Config.offline, Config.root, Msg, RecapJob, fn; core/shared: At.instant, At.since; core/transcript: fn; keys: Keymap.get, Keymap.key, Pane; session: State; setup: State.files, State.session, State.tree |
| `core::editor::reader` | 0.09 | 1 | 11 | core/editor: Flags, TextPlace, Texts, fn; text: Dir, Range, SoftStop, SoftStop.step, fn |
| `core::ui::delta_pane` | 0.09 | 1 | 11 | core/docs: Docs.files, Docs.work; core/root: App, App.docs, App.focus, Focus, Frame, Frame.regions, Theme, Theme.acc, Theme.dim, Theme.fg, Theme.line, fn; keys: Pane; text: Region |
| `text::editor` | 0.09 | 2 | 22 | text: DateFormat, DateFormat.format, DateKey, DatePick, DatePick.col, DatePick.date, DatePick.fmt, DatePick.row, History, History.at, History.document, History.fold, History.known, History.log, History.logged, History.logged_at, History.mark, History.open, History.renumber, History.spare, Known, Loglet, Loglet.clone, Loglet.external_next, Loglet.keep_external, Loglet.last, Loglet.record, Loglet.record_external, Loglet.redo, Loglet.replace_last, Loglet.undo, Mark, Mark.after, Mark.lines, Mark.same, Op, Shared, Shared.and_new_line, Shared.capacity, Shared.clone, Shared.len, Shared.place, Shared.split, Shared.trim_end, Since, Step, Step.after, Step.same, Touched, Touched.lines, Touched.steps, fn |
| `core::app::find::find_list` | 0.10 | 2 | 20 | core/docs: Docs.files, Msg; core/root: App, App.cfg, App.docs, App.overlays, App.state, Commands, Config.notes_dir, Config.root, FindItem, Msg, Overlay, Overlays.has, Rows, fn; docs: Order, Out, fn; setup: State.recent |
| `core::app::write_rows` | 0.10 | 1 | 10 | core/docs: Docs.writer, Msg; core/editor: Msg, Pass; core/root: App, App.docs, Commands, fn; text: fn |
| `keys::free` | 0.10 | 1 | 10 | keys: Key, Key.alt, Key.code, Key.ctrl, KeySeq, KeySeq.first, Keymap, Pane, fn |
| `runtime::tree_watch` | 0.10 | 2 | 20 | core/root: Msg; docs: Scan, Scan.clone, Scan.root, Scanned, Want, fn; runtime: Backend, Walk, Walked, Walked.files, Walked.folder_of, Walked.folders, Walked.folders_of, Watching, Woke, fn |
| `session::pty` | 0.10 | 2 | 20 | mcp: fn; session: Command, Hooks, Inbox, Recorder, Resume, Resume.id, Resume.prompt, Shared, Shared.lock, Stopped, Tell, Teller, Threads, Threads.alive, Threads.input, Threads.reaped, Threads.stop, fn; setup: fn |
| `tea_demo::runtime::sources` | 0.10 | 1 | 10 | tea_demo: Event, Msg, Sub, Watch |
| `core::editor` | 0.11 | 2 | 19 | core/editor: Annotated, Change, Comments, Float, Mode, Say, Writer, fn; text: DateFormat, DateKey, Editor, Kept, Loglet, Shared, fn |
| `music::synth::piano` | 0.11 | 2 | 19 | music: Env, Env.active, Env.busy, Env.start, Env.tick, Osc, Osc.step, Rng, Svf, Svf.tick, Svf.tune, Voice, fn |
| `core::editor::writer::pass` | 0.11 | 1 | 9 | core/editor: Document, Draft, Float, Mode, Reader, Say, Writer, Writer.document, Writer.draft, Writer.float, Writer.floats, Writer.held, Writer.held_hash, Writer.mode, Writer.say, Writer.view; text: Editor |
| `core::transcript` | 0.11 | 2 | 18 | agent: Attachment, Pick; core/shared: At, At.instant, Item, Outgoing, Outgoing.attach, Outgoing.command, Outgoing.n, Outgoing.question, Outgoing.reads, Outgoing.sent, Outgoing.text, ToolUse; core/transcript: Choice, Threads, fn; session: Message |
| `setup::sync::meet` | 0.11 | 1 | 9 | setup: Change, Landed, State, fn |
| `text::decor::run` | 0.11 | 1 | 9 | text: Ask, Ask.doc, Ask.hashes, Ask.want, Decor, fn |
| `core::board_link` | 0.12 | 2 | 17 | board: End, Event, How, Line, Msg, SessionInfo, State, State.apply, State.choice, State.history, State.live_posts, State.msg, State.msgs, State.pending, State.taken, State.taken_as, fn; core/board_link: Again, BoardAsk, Cmd, Msg, Out, Session; core/shared: fn |
| `setup::sync::stage` | 0.12 | 2 | 17 | atomic: fn; setup: Change, Change.new, Landed, State, fn |
| `text::markdown::split` | 0.12 | 2 | 17 | text: Cuts, DocAt, Fence, Finder, Finder.find, Mark, Rendered, Renderer, fn |
| `text::markdown::table` | 0.12 | 2 | 17 | text: Canvas, Canvas.every_line, Mark, Model, Model.bands, Model.parts, Parse, Part, Row, fn |
| `core::app::chat_view::transcript` | 0.12 | 1 | 8 | core/root: Local, Places, Places.anchor, Places.press, Places.row, Shown; text: Dir, Range, SoftStop, SoftStop.step, fn |
| `core::ui::caret` | 0.12 | 1 | 8 | core/docs: Docs.writer; core/editor: Pass; core/root: App, App.docs, fn; keys: Pane |
| `keys` | 0.12 | 2 | 16 | keys: Action, Action.name, Action.pane, Input, Key, Key.ctrl, Key.shift, KeySeq, Pane, Pane.name, PaneAct, fn |
| `music::synth` | 0.12 | 1 | 8 | music: Band, Band.chime, Band.clear, Band.play, Band.tick, Beat, Beat.bar, Beat.step, Master, Master.clear, Master.playing, Master.set_playing, Master.silent, Master.tick, Rng, fn |
| `runtime::find` | 0.12 | 1 | 8 | atomic: fn; docs: Ask, Hit; runtime: Compiled, fn; text: CodeKinds, CodeKinds.is_code |
| `runtime::pointer` | 0.12 | 1 | 8 | core/root: Msg, Pointed, Target, Under; text: Selection, Selection.chat, Selection.region |
| `setup::config::consent_save` | 0.12 | 1 | 8 | setup: Record, Record.fields, fn |
| `tea_demo::core::conflict_dialog::view` | 0.12 | 1 | 8 | tea_demo: Areas, Areas.error, Areas.frame, Areas.keep, Areas.take, Areas.text, Areas.veil, Choice, ConflictDialog, ConflictDialog.disk, ConflictDialog.phase, Disk, Msg, Phase, Ui, Ui.buffer |
| `setup::config` | 0.13 | 3 | 23 | atomic: fn; docs: FindConfig; keys: Keymap; lsp: Entry; setup: Consent, Kind, Notes, NotesRepo, Problem, Profile, Trust, fn; text: Config |
| `setup::doctor::fonts` | 0.13 | 3 | 23 | keys: Pane; setup: Answers, Answers.drop_retry, Answers.forget, Answers.mark_retry, Answers.remember, Answers.said_no, Curl, Out, Recipes, UserConfig, fn |
| `runtime::range_scan` | 0.13 | 2 | 15 | core/docs: Failure, Scan, Scan.index, Scan.stamp, Scan.sums, Stamp, Stamp.len; runtime: Sum, Sum.end, fn; text: LineIndex, LineIndex.block, LineIndex.bytes, LineIndex.push, LineIndex.shrink_to_fit |
| `core::editor::writer` | 0.14 | 3 | 22 | core/editor: Annotated, Annotated.annotations, Annotated.path, Annotated.ticket, Annotated.version, Asks, Asks.asked, Asks.latest, Change, Change.body, Change.path, Comments, Comments.path, Comments.version, Document, Float, Mode, Moved, Moved.keys, Pass, Reader, Reader.anchor, Reader.rekey, Reader.row, Reader.rows_moved, Reader.scroll, Reader.text_changed, Say, Seen; core/root: fn; core/shared: Latest.cancel, Latest.is_waiting, Latest.resolve, Latest.start, Ticket; text: Editor, Editor.anchor, Editor.as_own_document, Editor.col, Editor.date, Editor.dirty, Editor.lines, Editor.logged_again, Editor.row, Editor.trim_text_end, Editor.version, Editor.want_x, Kept |
| `core::app::cmd` | 0.14 | 7 | 51 | agent: Api, Cmd, fn; core/board_link: Cmd; core/codex_trust: Ask; core/docs: LargeCmd; core/lsp: LspCmd; core/root: App, App.state, BaseHash, Commands, ForkAsk, KeyTarget, LinkAsk, NoLink, Other, OwnText, Reconcile, Setting, StepOutput, Task, Visible, Wrap; core/shared: Ticket; core/tabs: Files; core/terms_io: TermCmd; docs: Ask, DirAsk, Look, Scan, Source; keys: KeySeq; music: Ask; setup: Kind, Sources, State.text; telemetry: Event; text: DeltaText, DiffAsk, Selection, Shared, fn |
| `core::jobs` | 0.14 | 2 | 14 | core/meta: Metadata, Msg, Out; core/recaps: Msg, Out, Recaps, Recaps.reads; core/reviews: Msg, Out, Reviews; core/root: RecapJob |
| `music::synth::drums` | 0.14 | 2 | 14 | music: Env, Env.active, Env.busy, Env.hit, Env.tick, Osc, Osc.set, Osc.step, Rng, Svf, Svf.clear, Svf.tick, Voice, fn |
| `runtime::exit` | 0.14 | 2 | 14 | core/docs: Docs.moves_waiting, Docs.texts_in_no_file, Docs.writes, Docs.writes_held_by_moves; core/root: App, App.docs, App.quit, Cmd, FileOp, Msg, fn; runtime: Executor, fn |
| `setup::fonts::install` | 0.14 | 1 | 7 | setup: Font, Font.parts, Net, Origin, Part, Part.file, Part.origin, Part.sha256, Zip, fn |
| `board::journal` | 0.15 | 2 | 13 | atomic: fn; board: Beat, Beat.pid, Event, How, Line, State, fn |
| `core::app::work` | 0.15 | 2 | 13 | core/root: Base, Base.commit, Base.next, Msg, Out, Visit, fn; core/shared: Latest, Latest.cancel, Latest.resolve, Latest.start, Latest.value, Ticket; docs: AtBase, BaseSaid; text: Row, fn |
| `setup::config::stack` | 0.15 | 2 | 13 | setup: Layered, Layered.env, Layered.off, Layered.problems, Off, Origin, Problem, Problem.error, Raw, Raw.all, Raw.at, Raw.torn, fn |
| `text::decor::chat` | 0.15 | 2 | 13 | text: Ask, Chunks, Decor, Lit, Mark, Rendered, Rendered.code, Rendered.lines, Rendered.starts, Row, fn |
| `tea_demo::runtime::run_loop` | 0.16 | 4 | 25 | tea_demo: Cmd, Cycle, Disk, Event, Executor, Executor.board, Executor.is_writing, Executor.save, Executor.status, Executor.store, HitMap, HitMap.click, Input, Model, Msg, Saver, Saver.done, Saver.hurry, Saver.is_idle, Saver.note, Saver.start, Saver.wake, Screen, Sources, Sources.sync, Telemetry, Watch, fn |
| `agent::tool_events` | 0.17 | 1 | 6 | agent: Event, ToolInfo, ToolState, fn |
| `core::transcript::thread` | 0.17 | 1 | 6 | core/shared: Ask, Item, Items, Items.change_last, Items.last_question, Items.push, Outgoing; core/transcript: Laid, Laid.fit, Laid.follow, Laid.settle |
| `core::ui::read_window` | 0.17 | 2 | 12 | core/root: Theme, fn; text: BlockState, BlockView, BlockView.above, BlockView.code, BlockView.line, BlockView.row, BlockView.rows, BlockView.src, BlockView.starts, BlockView.state, BlockView.text, Decor, Decor.is_empty, Kept, Lit |
| `setup::config::layers` | 0.17 | 4 | 24 | atomic: fn; setup: Origin, Problem, Sources, Sources.profile, Sources.repo, Use, UserConfig, UserConfig.profiles, fn |
| `setup::config::move_old` | 0.17 | 2 | 12 | atomic: fn; setup: Block, Line, fn |
| `setup::doctor::codex_hooks` | 0.17 | 1 | 6 | setup: Answers, Out, fn |
| `tea_demo::runtime` | 0.17 | 2 | 12 | tea_demo: Config, FolderWatch, Msg, SafeFile, Telemetry, Writer, fn |
| `core::app::shown` | 0.17 | 4 | 23 | core/root: Rows, fn; core/shared: At, Item, Items; core/transcript: ItemInks, ItemInks.rows, Laid, RowPlace, fn; keys: Keymap, Pane; text: Ask, Decor, Row, fn |
| `runtime::sources` | 0.18 | 6 | 34 | board: Beat, Journal, fn; core/board_link: BoardWatch, BoardWatch.dir, BoardWatch.posts, BoardWatch.repo, BoardWatch.sessions; core/root: Cmd, Msg, Sub; docs: Look, Scan, Scanned, Seen; procs: fn; runtime: Backend, FolderWatch, fn |
| `session` | 0.18 | 3 | 17 | core/shared: fn; session: Change, Cli, Fact, News, Seen, Snap, Stopped, Tell, fn; text: fn |
| `core::app::chat_pane` | 0.18 | 4 | 22 | agent: Attachment, Command; core/chat_input: Composer, Msg, Out, fn; core/shared: Chip, fn; setup: InputDraft |
| `core::app::writes::writes_msg` | 0.18 | 2 | 11 | core/root: AfterWrite, Base; setup: Logs; text: Loglet, Shared |
| `core::docs::large::registry` | 0.18 | 4 | 22 | core/docs: Edit, Large, Large.path, LargeMsg, Move, Out, Row, View, Writing; core/root: Cmd, Effect; text: Shape |
| `tea_demo::core::app::save` | 0.18 | 2 | 11 | tea_demo: Board.snapshot, FileText, Hash, Model, Model.board, Model.store, Msg, Snapshot, Snapshot.text, Store.pending |
| `tea_demo::core::board` | 0.19 | 5 | 27 | tea_demo: Hue, Latest, Latest.edit, Latest.is_waiting, Latest.resolve, Latest.start, Latest.value, Msg, Out, Rng, Saved, Saved.seed, Saved.tiles, Seed, Sides, Sides.height, Sides.width, Snapshot, Ticket, Tile, TileId, fn |
| `setup::doctor::lsp` | 0.19 | 3 | 16 | lsp: Choice, Language, Language.command, Language.install, Language.name, Programs, Server, fn; setup: AgentEnv.sources, AgentEnv.untrusted, Out, Paths, Paths.env, Paths.locks, Paths.root, fn |
| `lsp::conn` | 0.19 | 4 | 21 | lsp: Answer, Cmd, Disk, Disk.answer, Disk.request, Encoding, Event, Incoming, Kind, Legend, Queue, Queue.close, Queue.push, Queue.remove, What, Works, Works.apply, fn |
| `core::base_pick::window` | 0.20 | 1 | 5 | core/base_pick: Label, Label.dir, Label.root, Out; docs: Ask; text: Field, Field.set, Field.text |
| `core::transcript::ask` | 0.20 | 1 | 5 | core/shared: Ask, Ask.at, Ask.cursor, Ask.done, Ask.picks, Ask.questions, Ask.request, Item; core/transcript: Out, Threads |
| `core::ui::write::write_window` | 0.20 | 4 | 20 | text: BlockState, BlockView, BlockView.line, BlockView.line_rows, BlockView.lines, BlockView.row, BlockView.starts, BlockView.state, Decor, Decor.is_empty, Hue, Ink, Kept, Kept.block_of_word, Kept.view, Lit, Live, Live.block, Live.line, Live.row, Live.rows, Live.words, Live.words_before, Rendered.lines, Rendered.words, Row, Row.text |
| `docs::tree` | 0.20 | 5 | 25 | docs: Change, ChangeKind, Changes, Changes.bases, Changes.error, Changes.fresh, Changes.kinds, Changes.known, Changes.own, Changes.shown, Entry, Entry.paths, Inputs, Listing, Listing.bare, Listing.dirs, Listing.dirs_mut, Listing.files, Listing.files_mut, Listing.full, Listing.lower, Listing.make, Listing.rev, Listing.set, Listing.set_made, Need, Node, Opened, Opened.clear, Opened.contains, Opened.extend, Opened.insert, Opened.remove, Opened.rev, Scan, Scanned, Scanned.scan, Structure, Want, fn; runtime: fn; text: Field |
| `runtime::lsp_client` | 0.20 | 1 | 5 | lsp: Cmd, Event, Start, fn |
| `runtime::uncovered` | 0.20 | 1 | 5 | docs: fn; repo: fn; text: fn |
| `session::pty_io` | 0.20 | 1 | 5 | session: Change, Shared, Tell, Teller |
| `session::teller` | 0.20 | 3 | 15 | session: Change, Inbox, Look, Message, Output, Shared, Stamp, State, Watch, Watch.look, Watch.printed, fn |
| `session::transcript` | 0.20 | 1 | 5 | session: Message, Stamp, Stamp.changed, fn |
| `setup::config::agent_env` | 0.20 | 2 | 10 | repo: Limits, fn; setup: RepoFile, Sources, UserConfig, UserConfig.profile_dirs, UserConfig.profiles, UserConfig.system_ca, fn |
| `setup::config::parts` | 0.20 | 2 | 10 | docs: fn; lsp: fn; setup: Problem, Raw, UserConfig, fn |
| `setup::doctor` | 0.20 | 2 | 10 | setup: AgentEnv, AgentEnv.vars, Answers, Kind, UserConfig, UserConfig.system_ca, fn |
| `setup::sync::git` | 0.20 | 1 | 5 | atomic: fn; setup: fn |
| `tea_demo::runtime::safe_file` | 0.20 | 2 | 10 | tea_demo: Disk, FileText, Hash, Stored, Taken, Written |
| `text::decor::text` | 0.20 | 1 | 5 | core/root: fn; text: Mark, fn |
| `text::markdown` | 0.20 | 4 | 20 | core/root: Theme, fn; text: Hue, Ink, Kind, Parse, Row, Tone, fn |
| `text::markdown::inline` | 0.20 | 1 | 5 | text: Hue, Ink, fn |
| `text::markdown::kept::view` | 0.20 | 1 | 5 | text: Annotation, Mark, Parse, Row |
| `core::app::link` | 0.21 | 3 | 14 | agent: Api, Cmd, fn; core/images: ImageNames, Msg, Out; core/root: Cmd |
| `music::synth::band` | 0.21 | 3 | 14 | music: Bass, Chime, Hit, Kick, Piano, Pool, Pool.clear, Pool.play, Pool.tick, Rng, Room, Room.clear, Room.tick, Vinyl, Vinyl.clear, Vinyl.tick, fn |
| `core::shared` | 0.22 | 2 | 9 | agent: Attachment, Pick, Question, ToolInfo, ToolState; session: Command |
| `runtime::agent_gate` | 0.22 | 2 | 9 | agent: Cmd; core/root: Cmd; runtime: Writer |
| `runtime::syntax_load` | 0.22 | 2 | 9 | runtime: fn; setup: fn; text: Config, Engine, Syntaxes, Syntaxes.install, fn |
| `runtime::terminal::frame` | 0.22 | 6 | 27 | core/root: App, App.screen, Msg, fn; runtime: Bytes, Executor, Hold, Mouse, Restore, Writer, Writer.bytes, Writer.finish_within, Writer.show, Written, Written.number, Written.shows, Written.took, fn |
| `setup::config::trust` | 0.22 | 4 | 18 | setup: AgentEnv, Origin, RepoFile, Sources, Use, UserConfig, UserConfig.repo_consents, UserConfig.trusted_dirs, fn |
| `setup::config::write` | 0.22 | 2 | 9 | setup: Block, UserConfig, fn |
| `core::app::forks::io` | 0.23 | 7 | 31 | agent: Choice; board: fn; core/agent: Agent.sides; core/chat_input: Msg, Question; core/root: App, App.agent, App.cfg, App.now, Cmd, Commands, Config.root, fn; core/shared: At.instant; core/side_chats: Msg, Out, fn |
| `core::nav` | 0.23 | 5 | 22 | core/nav: Comments, Hover, Msg, Occ, Out, Spot; lsp: CallItem, Kind |
| `tea_demo::core::app` | 0.24 | 6 | 25 | tea_demo: Board, Cmd, ConflictDialog, Keymap, Msg, StatusBar, Store, Store.subscriptions, Sub, fn |
| `board::watch` | 0.25 | 2 | 8 | board: How, Journal, Journal.alive, Journal.claim, Journal.now, Journal.state, Kind, Msg, State, fn |
| `core::app::chat_view::settle` | 0.25 | 1 | 4 | core/root: Out, Places; core/transcript: RowPlace |
| `core::app::files_state::tree_msg` | 0.25 | 2 | 8 | core/root: Cmd, Files, FilterKey, Picked; docs: Scanned, View |
| `core::app::pointer` | 0.25 | 1 | 4 | text: Region, Selection |
| `core::app::target` | 0.25 | 3 | 12 | core/codex_trust: Answer; core/root: FloatButton, Focus, KeyTarget, Overlay; core/watch_limit: Answer; docs: View; text: Region |
| `core::app::writes::base` | 0.25 | 1 | 4 | docs: fn; text: Shared |
| `core::board_link::msg` | 0.25 | 1 | 4 | board: Msg; core/board_link: BoardNews, Cmd |
| `core::chat_input::window` | 0.25 | 2 | 8 | core/chat_input: ChipMove, Composer, Msg; core/shared: Ticket; docs: Opened |
| `core::tabs` | 0.25 | 3 | 12 | core/shared: Ticket; core/tabs: Classes, Files, History, History.moved, History.rename, History.saved, History.step, Msg, Went; setup: LastDoc, LastDoc.path, Tabs, Tabs.active, Tabs.clock, Tabs.docs, Tabs.history, Tabs.used |
| `core::transcript::frozen` | 0.25 | 1 | 4 | core/shared: Items, Items.clone; core/transcript: Laid, Laid.next_cycle, Laid.settle, Thread, Thread.items |
| `keys::seq` | 0.25 | 1 | 4 | keys: Key, Pane |
| `runtime::terminal::panic` | 0.25 | 1 | 4 | runtime: Shared, fn |
| `session::facts` | 0.25 | 1 | 4 | session: Message, Output, State |
| `setup::answers` | 0.25 | 1 | 4 | atomic: fn; setup: fn |
| `setup::config::notes` | 0.25 | 1 | 4 | setup: Location, fn |
| `setup::sync::syncer` | 0.25 | 3 | 12 | atomic: fn; setup: State, SyncLock, fn |
| `text::decor` | 0.25 | 5 | 20 | core/root: fn; text: Carry, Chunks, Chunks.hashes, Chunks.lines, Diff, Highlight, Kept, Lru, Lru.contains, Lru.get, Lru.is_empty, Lru.put, Lru.touch, Mark, Runner, fn |
| `text::decor::delta` | 0.25 | 1 | 4 | text: Ink, Row |
| `text::markdown::blocks` | 0.25 | 1 | 4 | text: Finder, Mark |
| `core::transcript::laid` | 0.27 | 3 | 11 | core/shared: Items; core/transcript: ItemInks, Memory, Memory.emptied, Memory.gone, Memory.held, Memory.live, Memory.recent, Memory.spare, Memory.tick, Use, fn |
| `core::editor::geometry` | 0.28 | 5 | 18 | core/editor: Column, Comments, Comments.lines, Comments.rows, Comments.version, Moved, fn; core/root: fn; text: Annotation, Editor, Kept, Kept.anchor_rows, Kept.annotate, Kept.comment, Kept.live, Kept.remade, Kept.renders, Kept.reserve, Live, Mark, fn |
| `agent::fork` | 0.29 | 2 | 7 | agent: Cmd, Event, Shared, Shared.forks, Shared.keys, Shared.read_only, fn; mcp: fn |
| `core::app::steps::model` | 0.29 | 2 | 7 | core/root: View; core/shared: Latest, Latest.cancel, Latest.edit, Latest.resolve, Latest.start, Latest.value, Ticket |
| `core::editor::read` | 0.29 | 2 | 7 | core/editor: Geometry, Reader, TextPlace, Texts, Writer |
| `core::tabs::history` | 0.29 | 2 | 7 | core/tabs: fn; setup: History, History.at, History.places, LastDoc, Visit |
| `setup::logs` | 0.29 | 2 | 7 | setup: fn; text: Loglet, Shared |
| `tea_demo::runtime::disk` | 0.29 | 2 | 7 | tea_demo: FileText, Hash, Stored |
| `text::markdown::table_grid` | 0.29 | 2 | 7 | text: Cell, Model, Part, Source, fn |
| `text::markdown::wrap` | 0.29 | 2 | 7 | text: Ink, Row, fn |
| `runtime::find::worker` | 0.29 | 9 | 31 | docs: Ask, DirAsk, FindRules, Out, fn; runtime: Kinds, Ordered, Pager, TextFiles, TextFiles.code, TextFiles.included, fn; setup: Sources, fn; text: CodeKinds, CodeKinds.clone |
| `core::app::chat_view::frozen` | 0.30 | 3 | 10 | core/root: Shown; core/shared: At; core/transcript: Frozen, Frozen.items, Frozen.laid, Msg, Thread; text: Row |
| `core::app::writes` | 0.30 | 3 | 10 | core/root: Base, Ends, Ends.end, Ends.none_out, Ends.send, Ends.sent_of, Msg, Out; text: Shared, fn |
| `core::ui::chat_plan` | 0.30 | 3 | 10 | core/agent: Agent.cli, Agent.view; core/root: App, App.agent, App.focus, Focus, fn |
| `lsp::session` | 0.30 | 6 | 20 | lsp: Cmd, Conn, Conn.bad, Conn.encoding, Conn.legend, Encoding, End, Event, Incoming, Legend, Limits.initialize, Limits.stop, Queue, Start, Start.command, Start.language, Start.limits, Start.options, Start.root, fn; procs: fn |
| `runtime::writer` | 0.30 | 3 | 10 | core/root: Cmd, Msg |
| `tea_demo::core::app::layout` | 0.30 | 3 | 10 | tea_demo: Areas, Model, Model.overlays, Model.size, Overlay, fn |
| `text::decor::fill` | 0.30 | 3 | 10 | core/root: fn; text: Ask, Ask.every, Ask.lang, Ask.want, Carry, Decor, fn |
| `core::app::overlays` | 0.30 | 7 | 23 | core/agent: Agent.view; core/base_pick: BasePick.window; core/codex_trust: CodexTrust.asking, CodexTrust.asking_recipe; core/docs: Docs.conflicts, Docs.files, Docs.work, Docs.writer; core/picker: ThemePicker.open; core/root: App, App.agent, App.base_pick, App.docs, App.focus, App.machine, App.music, App.overlays, App.picker, App.rekey, App.state, App.syntaxes, App.tips, App.watch_limit, Facts.codex, Focus, Rekey.float, fn; core/side: Side; core/syntax_ask: SyntaxAsk.asking; core/tips: Tips.open; core/watch_limit: WatchLimit.asking; music: Music.asking; setup: State.tree |
| `core::docs::large::draft` | 0.31 | 4 | 13 | core/docs: Scan, Scan.index, Scan.stamp, Scan.sums, Stamp, Stamp.len; core/root: BaseHash; text: Edits, Edits.memory, LineIndex.block, LineIndex.lines |
| `agent::api::ask` | 0.33 | 2 | 6 | agent: Api, Image, fn |
| `agent::settings` | 0.33 | 2 | 6 | agent: Command, Event, Shared, fn |
| `atomic::lock` | 0.33 | 2 | 6 | atomic: Locked, fn; setup: fn |
| `core::app::files_state::file_prompt` | 0.33 | 1 | 3 | text: Field |
| `core::app::fonts::model` | 0.33 | 1 | 3 | setup: Font, fn |
| `core::app::held::model` | 0.33 | 3 | 9 | core/root: Msg; core/shared: At |
| `core::docs::moves` | 0.33 | 2 | 6 | core/docs: Docs, Out; core/root: Effect, Msg |
| `core::editor::geometry::column` | 0.33 | 1 | 3 | core/editor: Flags, Texts |
| `core::help` | 0.33 | 1 | 3 | keys: Pane |
| `core::shared::items` | 0.33 | 2 | 6 | core/shared: Facts, Index, Index.agents, Index.asked, Index.command_before, Index.fronted, Index.inserted, Index.mark, Index.marked, Index.moved, Index.open, Index.question, Index.set, Index.size, Index.stepping, Index.tool, Index.user, Item, fn |
| `core::terms_io::choice` | 0.33 | 1 | 3 | core/shared: fn; core/terms_io: TermCmd |
| `docs::disk` | 0.33 | 5 | 15 | atomic: fn; docs: Rev, Structure, fn; setup: Problem, fn |
| `lsp::answers` | 0.33 | 1 | 3 | lsp: Encoding, fn |
| `runtime::find::read` | 0.33 | 4 | 12 | docs: Ask, Hit, fn; runtime: fn |
| `runtime::tree_git_submodule` | 0.33 | 1 | 3 | docs: Change; runtime: fn |
| `runtime::tree_watching` | 0.33 | 2 | 6 | core/root: Msg; runtime: Backend, Backend.limit, Backend.start, Heard, Refused |
| `setup::config::trust_save` | 0.33 | 2 | 6 | setup: Trust, fn |
| `core::base_pick` | 0.35 | 6 | 17 | core/base_pick: Stage, Window, Window.field; docs: Answer, Ask, Found, fn; text: Field.key, Typed |
| `tea_demo::core::store` | 0.37 | 7 | 19 | tea_demo: FileText, FileText.hash, FileText.text, Hash, Latest, Latest.resolve, Latest.start, Latest.value, Stored, Ticket, fn |
| `core::key_seq` | 0.38 | 6 | 16 | keys: Key, Keymap, Pane |
| `tea_demo::core::status_bar::view` | 0.38 | 3 | 8 | tea_demo: Msg, Notice, Seed, StatusBar, Ui, Ui.buffer |
| `telemetry` | 0.38 | 3 | 8 | keys: Pane; setup: fn; telemetry: Roll, Writer, fn |
| `text::markdown::fence` | 0.38 | 3 | 8 | core/root: fn; text: Carry, fn |
| `runtime::find::pages` | 0.38 | 10 | 26 | docs: Ask, Ask.text, FindRules, Hit, PathQuery, fn; runtime: Compiled, TextFiles, TextFiles.code, fn |
| `core::app::conflicts::text` | 0.40 | 2 | 5 | core/root: Version, Waiting, Waiting.after_choice, Waiting.apart, Waiting.changed, Waiting.lost, Waiting.ours, Waiting.versions; text: fn |
| `core::app::link_open::model` | 0.40 | 2 | 5 | core/shared: Latest, Latest.edit, Latest.resolve, Latest.start, Latest.value, Ticket |
| `core::app::peek` | 0.40 | 4 | 10 | core/shared: At, Latest, Latest.cancel, Latest.edit, Latest.resolve, Latest.start, Latest.value, Ticket; docs: Note |
| `core::attention` | 0.40 | 2 | 5 | core/shared: fn; session: fn; setup: UserConfig, UserConfig.sound |
| `core::chat_input` | 0.40 | 2 | 5 | core/chat_input: Composer; setup: Sent; text: DateFormat |
| `core::docs::large::write` | 0.40 | 4 | 10 | core/docs: Draft, Draft.clone, Draft.edits, Draft.edits_mut, Draft.is_over, Draft.memory, Scan, Told, Written; core/shared: Latest, Latest.resolve, Latest.start, Ticket |
| `core::terms_io` | 0.40 | 4 | 10 | core/terms_io: Terminals, Terminals.pressed, Terminals.quit_asked; session: Command, Message, News, Snap |
| `lsp::client` | 0.40 | 4 | 10 | lsp: CallItem, Encoding, Occurrence, Place, Progress, Symbol |
| `text::markdown::change` | 0.40 | 2 | 5 | core/root: Fast; text: Mark |
| `core::side_chats` | 0.42 | 5 | 12 | board: fn; core/shared: Outgoing, fn; core/side_chats: fn |
| `core::lsp::msgs` | 0.43 | 6 | 14 | core/lsp: Run, Want; lsp: Choice, Kind, Language, Listed |
| `docs::grep` | 0.43 | 3 | 7 | docs: FindRules, PathQuery, fn; text: CodeKinds |
| `text::markdown::doc_comment::md` | 0.43 | 3 | 7 | text: Finder, Mark, fn |
| `core::ui::screen` | 0.43 | 10 | 23 | core/agent: Agent.cli, Agent.hold; core/docs: Docs.writer; core/editor: Pass; core/root: App, App.agent, App.docs, App.screen, Focus, Layer, Overlay, fn; core/side: Side |
| `core::lsp` | 0.44 | 16 | 36 | core/lsp: Held, LspCmd, Msg, News, Other, Out, Seen, Seen.active, Seen.allowed, Seen.held, Seen.now, Seen.root, Shows, Why, fn; core/shared: Latest; lsp: Answer, Cmd, Kind, Language, Limits, fn |
| `docs::notes` | 0.44 | 4 | 9 | atomic: fn; docs: TextHash, TextHash.clone, fn; repo: fn; text: Shared, Shared.clone, Shared.contains, Shared.split_whitespace |
| `runtime::abort` | 0.44 | 4 | 9 | core/root: Cmd, Msg, Task; core/shared: Ticket |
| `setup::sync::land` | 0.44 | 4 | 9 | atomic: fn; setup: fn |
| `session::watch` | 0.45 | 5 | 11 | session: Message, Output, State |
| `tea_demo::core::board::saved` | 0.47 | 7 | 15 | tea_demo: Hue, Seed, Tile, TileId, fn |
| `text::ink` | 0.47 | 8 | 17 | core/root: Theme, Theme.acc, Theme.acc2, Theme.add, Theme.bg, Theme.del, Theme.dim, Theme.fg, Theme.line, Theme.panel, Theme.sel, fn; docs: fn; text: Kind, fn |
| `core::app::rekey::model` | 0.47 | 9 | 19 | agent: Api; keys: Key, KeySeq, Pane |
| `agent::api` | 0.50 | 2 | 4 | agent: fn; setup: Kind |
| `board::state_posts` | 0.50 | 2 | 4 | board: Post, fn |
| `core::app::conflicts::explain` | 0.50 | 1 | 2 | core/root: fn |
| `core::app::find::model::find_symbols` | 0.50 | 2 | 4 | lsp: Symbol |
| `core::app::tab::model` | 0.50 | 2 | 4 | keys: Pane |
| `core::docs::large::view` | 0.50 | 1 | 2 | core/editor: fn |
| `docs::delta` | 0.50 | 5 | 10 | text: Hue, Ink, Row, fn |
| `docs::structure::check` | 0.50 | 3 | 6 | docs: Structure, Structure.entries, fn |
| `docs::tree::worktree` | 0.50 | 1 | 2 | repo: fn |
| `lsp::entry` | 0.50 | 2 | 4 | lsp: Listed, fn |
| `lsp::tokens` | 0.50 | 2 | 4 | lsp: Encoding, fn |
| `main::args` | 0.50 | 1 | 2 | setup: fn |
| `procs` | 0.50 | 2 | 4 | procs: fn |
| `runtime::lane` | 0.50 | 5 | 10 | core/root: Cmd, Own |
| `runtime::write_locked` | 0.50 | 1 | 2 | atomic: fn |
| `setup::config::profile` | 0.50 | 4 | 8 | session: Command; setup: Source, fn |
| `setup::config::read` | 0.50 | 8 | 16 | setup: Lists, Origin, Path, UserConfig, fn |
| `setup::config::repo_file` | 0.50 | 6 | 12 | setup: Problem, Raw, Raw.all, Raw.at, Raw.problems, Raw.torn, fn |
| `setup::config::settings_read` | 0.50 | 1 | 2 | atomic: fn |
| `setup::doc_tabs` | 0.50 | 2 | 4 | setup: LastDoc |
| `setup::sync` | 0.50 | 1 | 2 | atomic: fn |
| `setup::sync::lock` | 0.50 | 1 | 2 | setup: fn |
| `text::code_kinds` | 0.50 | 1 | 2 | text: fn |
| `text::highlight` | 0.50 | 4 | 8 | core/root: Theme, Theme.acc, Theme.acc2, Theme.add, Theme.del, Theme.dim; text: Syntaxes, fn |
| `text::loglet` | 0.50 | 3 | 6 | text: Op, Op.is_noop |
| `text::markdown::kept::notes` | 0.50 | 2 | 4 | text: Row, fn |
| `text::select` | 0.50 | 2 | 4 | text: Range, fn |
| `text::syntaxes` | 0.50 | 4 | 8 | text: Carry, Config, fn |
| `music` | 0.53 | 9 | 17 | core/music: Msg, Out; music: Synth, Teller, fn; setup: UserConfig, UserConfig.music |
| `responsiveness` | 0.53 | 8 | 15 | keys: Pane, fn; telemetry: Event, Trigger |
| `core::docs::large` | 0.55 | 11 | 20 | core/docs: Draft, Saved; core/root: Task; core/shared: Ticket; text: Kind, LineIndex, Read |
| `core::background` | 0.56 | 5 | 9 | procs: Proc, fn; session: fn |
| `core::app::conflicts` | 0.57 | 20 | 35 | core/root: BaseHash, Explain, Light, Lost, Row, fn; docs: Stamp |
| `core::app::files_state::field` | 0.57 | 4 | 7 | core/root: Files; text: Field, Typed |
| `core::recaps` | 0.57 | 4 | 7 | docs: RecapInput |
| `setup::config::sizes` | 0.57 | 4 | 7 | setup: fn |
| `text::softstop` | 0.57 | 4 | 7 | text: Table, Table.bottom, Table.lines, Table.top, fn |
| `agent::questions` | 0.60 | 3 | 5 | agent: Event, Shared, Shared.next, Shared.replies |
| `atomic::in_place` | 0.60 | 3 | 5 | atomic: fn |
| `core::board_link::cmd` | 0.60 | 3 | 5 | board: Event |
| `core::shared::items::index` | 0.60 | 3 | 5 | core/shared: Item |
| `docs::search` | 0.60 | 3 | 5 | docs: Note, fn |
| `music::synth::master` | 0.60 | 3 | 5 | music: Svf, fn |
| `text::field` | 0.60 | 3 | 5 | text: Editor, Editor.anchor, Editor.col, Editor.commit, Editor.delete_selection, Editor.end, Editor.end_group, Editor.line_move, Editor.lines, Editor.redo, Editor.selected_text, Editor.selection, Editor.set_text, Editor.type_str, Editor.undo, Editor.want_x, fn |
| `lsp::symbols` | 0.64 | 7 | 11 | lsp: Encoding, Place, fn |
| `text::windows` | 0.64 | 9 | 14 | text: Found, Found.end, Found.kind, Found.start, Found.whole, Line, LineIndex, LineIndex.block, LineIndex.bytes, LineIndex.line_at_block, LineIndex.lines, LineIndex.newline_block, LineIndex.reach, Ring, Ring.cap, Ring.held, Ring.parts, Ring.push, Ring.ranges, Ring.slice, fn |
| `core::app::find::model::find_rank` | 0.67 | 2 | 3 | docs: Ask |
| `core::picker` | 0.67 | 2 | 3 | core/root: fn |
| `core::transcript::laid::memory` | 0.67 | 2 | 3 | core/transcript: Entry, Entry.rows |
| `docs::tree::scan` | 0.67 | 4 | 6 | docs: Change, Made |
| `lsp::detect` | 0.67 | 2 | 3 | lsp: Language |
| `session::codex_hooks` | 0.67 | 2 | 3 | session: fn |
| `tea_demo::core::board::tile` | 0.67 | 6 | 9 | tea_demo: Rng, Rng.below, Seed, Seed.0 |
| `tea_demo::runtime::budget` | 0.67 | 2 | 3 | tea_demo: Telemetry |
| `tea_demo::runtime::watch` | 0.67 | 2 | 3 | tea_demo: Msg |
| `text::merge3::pairs` | 0.67 | 2 | 3 | text: Hunk |
| `agent` | 0.69 | 11 | 16 | agent: Pick, Question, Shared, fn; text: fn |
| `runtime::tree_walk` | 0.69 | 9 | 13 | atomic: fn; docs: Scan, Scan.root, Scan.want, Want, fn |
| `core::names` | 0.71 | 5 | 7 | core/shared: Item, Items |
| `core::ui::memo` | 0.75 | 3 | 4 | docs: Note, Note.modified, Note.path |
| `docs::tree::listing` | 0.75 | 6 | 8 | docs: Kind, Row |
| `setup::fonts` | 0.75 | 3 | 4 | setup: fn |
| `setup::fonts::recipe` | 0.75 | 6 | 8 | setup: fn |
| `text::merge3` | 0.75 | 3 | 4 | text: Side |
| `text::windows::edits` | 0.75 | 6 | 8 | text: Line, Windows |
| `core::tabs::whose` | 0.77 | 10 | 13 | core/shared: Latest, Latest.resolve, Latest.start, Latest.value, Latest.waiting, Ticket |
| `board::events` | 0.78 | 7 | 9 | board: End, fn |
| `text::markdown::table_find` | 0.79 | 11 | 14 | text: fn |
| `core::nav::occ` | 0.80 | 8 | 10 | lsp: Occurrence |
| `runtime::frames` | 0.80 | 16 | 20 | runtime: Hold, Shared |
| `session::messages` | 0.80 | 4 | 5 | session: Tail |
| `setup::state` | 0.80 | 8 | 10 | setup: History, Tabs |
| `tea_demo::runtime::frames` | 0.83 | 5 | 6 | tea_demo: Telemetry |
| `text::ot` | 0.88 | 7 | 8 | text: fn |
| `runtime::folder_watch` | 0.90 | 9 | 10 | atomic: fn |
| `core::nav::hover` | 0.91 | 20 | 22 | text: Row, fn |
| `bin::zendo-mock-lsp::main` | 1.00 | 2 | 2 |  |
| `bin::zendo-mock-lsp::script` | 1.00 | 4 | 4 |  |
| `board::beats` | 1.00 | 1 | 1 |  |
| `core::app::chat_view::follow` | 1.00 | 1 | 1 |  |
| `core::app::conflicts::view` | 1.00 | 1 | 1 |  |
| `core::app::files_state::place` | 1.00 | 1 | 1 |  |
| `core::chat_input::tools` | 1.00 | 2 | 2 |  |
| `core::codex_trust` | 1.00 | 1 | 1 |  |
| `core::hold` | 1.00 | 3 | 3 |  |
| `core::images` | 1.00 | 3 | 3 |  |
| `core::lsp::life` | 1.00 | 1 | 1 |  |
| `core::meta` | 1.00 | 6 | 6 |  |
| `core::nav::comments` | 1.00 | 4 | 4 |  |
| `core::reviews` | 1.00 | 4 | 4 |  |
| `core::shared::latest` | 1.00 | 1 | 1 |  |
| `core::side` | 1.00 | 6 | 6 |  |
| `core::status` | 1.00 | 2 | 2 |  |
| `core::syntax_ask` | 1.00 | 3 | 3 |  |
| `core::tips` | 1.00 | 3 | 3 |  |
| `core::titles` | 1.00 | 8 | 8 |  |
| `core::ui::theme` | 1.00 | 4 | 4 |  |
| `core::version` | 1.00 | 3 | 3 |  |
| `core::watch_limit` | 1.00 | 6 | 6 |  |
| `docs::find_rules` | 1.00 | 13 | 13 |  |
| `docs::structure` | 1.00 | 4 | 4 |  |
| `docs::tree::base` | 1.00 | 4 | 4 |  |
| `keys::key` | 1.00 | 1 | 1 |  |
| `keys::pane` | 1.00 | 2 | 2 |  |
| `lsp::choice` | 1.00 | 1 | 1 |  |
| `lsp::disk` | 1.00 | 2 | 2 |  |
| `lsp::messages` | 1.00 | 1 | 1 |  |
| `lsp::position` | 1.00 | 1 | 1 |  |
| `lsp::programs` | 1.00 | 5 | 5 |  |
| `lsp::progress` | 1.00 | 1 | 1 |  |
| `lsp::queue` | 1.00 | 5 | 5 |  |
| `lsp::wire` | 1.00 | 2 | 2 |  |
| `music::synth::dsp` | 1.00 | 4 | 4 |  |
| `music::synth::room` | 1.00 | 7 | 7 |  |
| `repo` | 1.00 | 1 | 1 |  |
| `runtime::block_sum` | 1.00 | 1 | 1 |  |
| `runtime::budget` | 1.00 | 3 | 3 |  |
| `runtime::digest` | 1.00 | 2 | 2 |  |
| `runtime::tree_watcher` | 1.00 | 8 | 8 |  |
| `runtime::tty` | 1.00 | 7 | 7 |  |
| `session::output` | 1.00 | 3 | 3 |  |
| `setup::config::cut` | 1.00 | 1 | 1 |  |
| `setup::config::merge` | 1.00 | 2 | 2 |  |
| `setup::config::scan` | 1.00 | 6 | 6 |  |
| `setup::exe` | 1.00 | 1 | 1 |  |
| `setup::fonts::remote` | 1.00 | 12 | 12 |  |
| `setup::history` | 1.00 | 7 | 7 |  |
| `tea_demo::core::board::layout` | 1.00 | 1 | 1 |  |
| `tea_demo::core::conflict_dialog` | 1.00 | 8 | 8 |  |
| `tea_demo::core::conflict_dialog::layout` | 1.00 | 1 | 1 |  |
| `tea_demo::core::file` | 1.00 | 2 | 2 |  |
| `tea_demo::core::keymap` | 1.00 | 6 | 6 |  |
| `tea_demo::core::latest` | 1.00 | 1 | 1 |  |
| `tea_demo::core::rng` | 1.00 | 1 | 1 |  |
| `tea_demo::core::sizes` | 1.00 | 1 | 1 |  |
| `tea_demo::core::status_bar` | 1.00 | 5 | 5 |  |
| `tea_demo::core::ui` | 1.00 | 1 | 1 |  |
| `telemetry::log` | 1.00 | 2 | 2 |  |
| `test_folder` | 1.00 | 1 | 1 |  |
| `text::align` | 1.00 | 2 | 2 |  |
| `text::boxtable` | 1.00 | 3 | 3 |  |
| `text::editor::date` | 1.00 | 3 | 3 |  |
| `text::editor::touched` | 1.00 | 1 | 1 |  |
| `text::link_ref` | 1.00 | 7 | 7 |  |
| `text::markdown::kept::offsets` | 1.00 | 1 | 1 |  |
| `text::markdown::kept::sums` | 1.00 | 2 | 2 |  |
| `text::markdown::spare` | 1.00 | 1 | 1 |  |
| `text::shell` | 1.00 | 1 | 1 |  |
| `text::windows::index` | 1.00 | 1 | 1 |  |
| `text::windows::ring` | 1.00 | 2 | 2 |  |

## Items of the keys

### `graph_cross_edges`

- `agent::api::Api → setup::config::profile::Kind` (uses)
- `agent::fork::fn → mcp::fn` (uses)
- `agent::fn → text::clipboard::fn` (uses)
- `agent::sessions::fn → mcp::fn` (uses)
- `atomic::lock::fn → setup::config::paths::fn` (uses)
- `bin::zendo-mock-panic::main::fn → runtime::frames::Writer` (uses)
- `bin::zendo-mock-panic::main::fn → runtime::terminal::modes::fn` (uses)
- `bin::zendo-mock-panic::main::fn → runtime::terminal::panic::Restore` (uses)
- `bin::zendo-mock-panic::main::fn → runtime::tty::fn` (uses)
- `board::ids::fn → core::shared::fn` (uses)
- `board::journal::Journal → atomic::fn` (uses)
- `board::fn → procs::fn` (uses)
- `board::state::State → core::shared::fn` (uses)
- `board::tools_posts::fn → core::shared::fn` (uses)
- `core::agent::Agent → agent::api::ask::fn` (uses)
- `core::agent::Agent → agent::Attachment` (uses)
- `core::agent::Agent → agent::Cmd` (uses)
- `core::agent::Msg → agent::Command` (has)
- `core::app::after::fn → keys::Keymap` (reads)
- `core::app::after::fn → keys::pane::Pane` (uses)
- `core::app::after::fn → setup::state::State` (reads)
- `core::app::after::fn → text::ink::Place` (uses)
- `core::app::after::fn → text::ink::Row` (uses)
- `core::app::app_config::Config → setup::config::agent_env::AgentEnv` (has, reads)
- `core::app::app_config::Config → setup::config::notes::NotesRepo` (has)
- `core::app::at_keys::fn → agent::Attachment` (uses)
- `core::app::at_keys::fn → keys::Keymap` (reads)
- `core::app::attention::fn → setup::config::agent_env::AgentEnv` (reads)
- `core::app::attention::fn → setup::state::State` (reads)
- `core::app::background::fn → procs::Proc` (uses)
- `core::app::background::fn → procs::fn` (uses)
- `core::app::background::fn → session::shells::fn` (uses)
- `core::app::base_pick::fn → docs::tree::base::fn` (uses)
- `core::app::base_pick::fn → docs::tree::base::Answer` (uses)
- `core::app::base_pick::fn → docs::tree::View` (uses)
- `core::app::base_pick::fn → keys::Keymap` (reads)
- `core::app::board::fn → board::beats::SessionInfo` (uses)
- `core::app::board_deliver::fn → agent::questions::Question` (uses)
- `core::app::board_deliver::fn → board::deliver::fn` (uses)
- `core::app::board_deliver::fn → board::events::Msg` (reads, uses)
- `core::app::board_deliver::fn → board::ids::fn` (uses)
- `core::app::board_deliver::fn → session::messages::fn` (uses)
- `core::app::board_deliver::fn → setup::state::State` (reads)
- `core::app::branch::fn → docs::tree::worktree::fn` (uses)
- `core::app::branch::fn → setup::state::State` (reads)
- `core::app::branch::fn → setup::state::LastDoc` (uses)
- `core::app::chat::fn → agent::Attachment` (uses)
- `core::app::chat::fn → keys::Keymap` (reads)
- `core::app::chat::fn → keys::pane::Pane` (uses)
- `core::app::chat::fn → setup::config::agent_env::AgentEnv` (reads)
- `core::app::chat::fn → setup::state::State` (reads)
- `core::app::chat_keys::fn → keys::Keymap` (reads)
- `core::app::chat_keys::fn → keys::act::resolve::fn` (uses)
- `core::app::chat_keys::fn → setup::history::History` (reads)
- `core::app::chat_keys::fn → setup::state::State` (reads)
- `core::app::chat_pane::ChatPane → agent::Attachment` (uses)
- `core::app::chat_pane::ChatPane → agent::Command` (has, uses)
- `core::app::chat_pane::ChatPane → setup::state::InputDraft` (has, uses)
- `core::app::chat_pane::Msg → agent::Command` (has)
- `core::app::chat_pane::Msg → setup::state::InputDraft` (has)
- `core::app::chat_view::ChatView → text::ink::Row` (has, uses)
- `core::app::chat_view::ChatView → text::select::fn` (uses)
- `core::app::chat_view::msg::Msg → text::ink::Row` (has)
- `core::app::chip_keys::fn → keys::Keymap` (reads)
- `core::app::cli::fn → keys::Keymap` (reads)
- `core::app::cli::fn → keys::pane::Pane` (uses)
- `core::app::cli::fn → session::keys::fn` (uses)
- `core::app::cli::fn → session::messages::Message` (uses)
- `core::app::cli::fn → session::messages::fn` (uses)
- `core::app::cli::fn → session::Command` (uses)
- `core::app::cli::fn → session::fn` (uses)
- `core::app::cli::fn → setup::state::State` (reads)
- `core::app::cli::forks::fn → board::ids::fn` (uses)
- `core::app::cli::forks::fn → setup::state::State` (reads)
- `core::app::cmd::Cmd → agent::api::ask::fn` (has)
- `core::app::cmd::Cmd → agent::api::Api` (has)
- `core::app::cmd::Cmd → agent::Cmd` (has)
- `core::app::cmd::Cmd → docs::disk::Look` (has)
- `core::app::cmd::Cmd → docs::disk::Source` (has)
- `core::app::cmd::Cmd → docs::tree::base::Ask` (has)
- `core::app::cmd::Cmd → docs::tree::scan::Scan` (has)
- `core::app::cmd::Cmd → keys::seq::KeySeq` (has)
- `core::app::cmd::Cmd → music::Ask` (has)
- `core::app::cmd::Cmd → setup::config::profile::Kind` (has)
- `core::app::cmd::Cmd → setup::config::repo_file::Sources` (has)
- `core::app::cmd::Cmd → telemetry::Event` (has)
- `core::app::cmd::Cmd → text::decor::delta::DiffAsk` (has)
- `core::app::cmd::Cmd → text::decor::delta::DeltaText` (has)
- `core::app::cmd::Cmd → text::decor::run::fn` (has)
- `core::app::cmd::Cmd → text::select::Selection` (has)
- `core::app::cmd::Cmd → text::shared::Shared` (has)
- `core::app::cmd::FindCmd → docs::grep::Ask` (has)
- `core::app::cmd::FindCmd → docs::grep::DirAsk` (has)
- `core::app::cmd::FindCmd → setup::config::repo_file::Sources` (has)
- `core::app::cmd::fn → setup::state::State` (reads)
- `core::app::cmd::setting::Setting → setup::config::UserConfig` (reads, uses)
- `core::app::code_nav::comments::fn → lsp::client::Answer` (uses)
- `core::app::code_nav::comments::fn → text::code::fn` (uses)
- `core::app::code_nav::comments::fn → text::link_ref::fn` (uses)
- `core::app::code_nav::comments::fn → text::select::Region` (uses)
- `core::app::code_nav::comments::fn → text::select::fn` (uses)
- `core::app::code_nav::comments::fn → text::select::Selection` (reads, uses)
- `core::app::code_nav::hover::fn → keys::pane::Pane` (uses)
- `core::app::code_nav::hover::fn → lsp::client::Kind` (uses)
- `core::app::code_nav::hover::fn → lsp::client::Answer` (uses)
- `core::app::code_nav::hover::fn → text::editor::fn` (uses)
- `core::app::code_nav::hover::fn → text::select::Region` (uses)
- `core::app::code_nav::hover::fn → text::select::fn` (uses)
- `core::app::code_nav::hover::lay::fn → text::ink::Row` (uses)
- `core::app::code_nav::hover::lay::fn → text::markdown::code::fn` (uses)
- `core::app::code_nav::hover::lay::fn → text::markdown::fn` (uses)
- `core::app::code_nav::fn → keys::Keymap` (reads)
- `core::app::code_nav::fn → keys::pane::Pane` (uses)
- `core::app::code_nav::fn → keys::act::resolve::fn` (uses)
- `core::app::code_nav::fn → lsp::answers::Place` (reads, uses)
- `core::app::code_nav::fn → lsp::client::Kind` (uses)
- `core::app::code_nav::fn → lsp::client::Answer` (uses)
- `core::app::code_nav::fn → lsp::symbols::Symbol` (reads, uses)
- `core::app::code_nav::fn → text::select::fn` (uses)
- `core::app::code_nav::occurrences::fn → lsp::client::Kind` (uses)
- `core::app::code_nav::occurrences::fn → lsp::client::Answer` (uses)
- `core::app::code_nav::occurrences::fn → lsp::symbols::Access` (uses)
- `core::app::code_nav::occurrences::fn → lsp::symbols::Occurrence` (reads, uses)
- `core::app::code_nav::search::fn → lsp::answers::Place` (reads, uses)
- `core::app::code_nav::search::fn → lsp::client::Kind` (uses)
- `core::app::code_nav::search::fn → lsp::client::Answer` (uses)
- `core::app::code_nav::search::fn → lsp::symbols::Symbol` (uses)
- `core::app::code_nav::search::fn → setup::state::State` (reads)
- `core::app::cli::codex_hooks::fn → session::codex_hooks::fn` (uses)
- `core::app::cli::codex_hooks::fn → setup::answers::fn` (uses)
- `core::app::cli::codex_keys::fn → keys::Keymap` (reads)
- `core::app::conflict::fn → agent::api::ask::fn` (uses)
- `core::app::conflict::fn → docs::disk::Stamp` (uses)
- `core::app::conflict::fn → keys::Keymap` (reads)
- `core::app::conflicts::Conflicts → docs::disk::Stamp` (has, uses)
- `core::app::conflicts::Msg → docs::disk::Stamp` (has)
- `core::app::conflicts::text::fn → text::merge3::fn` (uses)
- `core::app::count::fn → keys::pane::Pane` (uses)
- `core::app::count::fn → responsiveness::Work` (uses)
- `core::app::count::fn → responsiveness::Stamp` (uses)
- `core::app::count::fn → responsiveness::Responsiveness` (reads)
- `core::app::count::fn → telemetry::Trigger` (uses)
- `core::app::count::fn → text::select::Region` (uses)
- `core::app::cursor_map::fn → text::align::fn` (uses)
- `core::app::date_keys::fn → keys::Keymap` (reads)
- `core::app::date_keys::fn → keys::pane::Pane` (uses)
- `core::app::date_keys::fn → text::editor::date::DateKey` (uses)
- `core::app::decor_ask::fn → text::decor::fn` (uses)
- `core::app::decor_ask::fn → text::decor::run::fn` (uses)
- `core::app::delta_ask::fn → text::decor::delta::DiffAsk` (uses)
- `core::app::effect::Effect → text::shared::Shared` (has)
- `core::app::events::fn → agent::Event` (uses)
- `core::app::events::fn → setup::state::State` (reads)
- `core::app::field_keys::fn → keys::Keymap` (reads)
- `core::app::field_keys::fn → keys::pane::Pane` (uses)
- `core::app::field_keys::fn → text::field::Typed` (uses)
- `core::app::files_state::file_prompt::FilePrompt → text::field::Field` (has, uses)
- `core::app::files_state::file_prompt::fn → text::field::Field` (uses)
- `core::app::files::fn → docs::disk::Look` (uses)
- `core::app::files::fn → docs::disk::Seen` (reads, uses)
- `core::app::files::fn → docs::disk::StructureNow` (uses)
- `core::app::files::fn → docs::notes::Note` (uses)
- `core::app::files::fn → setup::state::State` (reads)
- `core::app::files::fn → text::shared::Shared` (uses)
- `core::app::files_apply::fn → keys::Keymap` (reads)
- `core::app::files_apply::fn → setup::state::State` (reads)
- `core::app::files_state::disk::Watch → docs::disk::Stamp` (uses)
- `core::app::files_state::field::fn → text::field::Field` (uses)
- `core::app::files_state::field::fn → text::field::Typed` (uses)
- `core::app::files_state::files_msg::Msg → docs::disk::Seen` (has)
- `core::app::files_state::files_msg::Msg → docs::disk::StructureNow` (has)
- `core::app::files_state::files_msg::Msg → docs::notes::Note` (has)
- `core::app::files_state::files_msg::Msg → text::shared::Shared` (has)
- `core::app::files_open::fn → docs::notes::Note` (uses)
- `core::app::files_open::fn → text::markdown::kept::Kept` (uses)
- `core::app::files_state::Files → docs::disk::Seen` (reads, uses)
- `core::app::files_state::Files → docs::disk::StructureNow` (reads, uses)
- `core::app::files_state::Files → docs::notes::Note` (has, reads, uses)
- `core::app::files_state::Files → docs::notes::Store` (has, reads, uses)
- `core::app::files_state::Files → docs::notes::fn` (uses)
- `core::app::files_state::Files → docs::structure::fn` (uses)
- `core::app::files_state::Files → docs::structure::Structure` (uses)
- `core::app::files_state::Files → docs::tree::Kind` (uses)
- `core::app::files_state::Files → docs::tree::View` (reads, uses)
- `core::app::files_state::Files → docs::tree::Row` (uses)
- `core::app::files_state::Files → docs::tree::Tree` (has, reads, uses)
- `core::app::files_state::Files → docs::tree::scan::Scan` (uses)
- `core::app::files_state::Files → docs::tree::scan::Scanned` (uses)
- `core::app::files_state::Files → docs::tree::worktree::fn` (uses)
- `core::app::files_state::Files → docs::tree::worktree::ChangeKind` (uses)
- `core::app::files_state::Files → setup::state::fn` (uses)
- `core::app::files_state::Files → text::field::Field` (uses)
- `core::app::files_state::Files → text::field::Typed` (uses)
- `core::app::files_state::Files → text::shared::Shared` (uses)
- `core::app::find::fn → docs::find_rules::FindRules` (uses)
- `core::app::find::fn → keys::Keymap` (reads)
- `core::app::find::fn → keys::act::resolve::fn` (uses)
- `core::app::find::fn → setup::config::agent_env::AgentEnv` (reads)
- `core::app::find::fn → setup::config::UserConfig` (reads, uses)
- `core::app::find::fn → setup::state::State` (reads)
- `core::app::find::fn → setup::state::Opened` (uses)
- `core::app::find::find_list::fn → docs::find_member::fn` (uses)
- `core::app::find::find_list::fn → docs::find_rules::Order` (uses)
- `core::app::find::find_list::fn → docs::grep::Out` (uses)
- `core::app::find::find_list::fn → setup::state::State` (reads)
- `core::app::find::model::FindItem → docs::grep::Snippet` (has)
- `core::app::find::model::Find → docs::find_member::fn` (uses)
- `core::app::find::model::Find → docs::find_rules::Order` (has, reads, uses)
- `core::app::find::model::Find → docs::find_rules::FindRules` (has, reads, uses)
- `core::app::find::model::Find → docs::grep::fn` (uses)
- `core::app::find::model::Find → docs::grep::Snippet` (uses)
- `core::app::find::model::Find → docs::grep::Hit` (has, uses)
- `core::app::find::model::Find → docs::grep::Ask` (uses)
- `core::app::find::model::Find → docs::grep::DirAsk` (uses)
- `core::app::find::model::Find → docs::grep::Out` (uses)
- `core::app::find::model::Find → docs::notes::Note` (has, uses)
- `core::app::find::model::Find → docs::search::fn` (uses)
- `core::app::find::model::Find → text::code_kinds::CodeKinds` (has, uses)
- `core::app::find::model::Find → text::field::Field` (has, reads, uses)
- `core::app::find::model::Find → text::markdown::kept::Kept` (has, uses)
- `core::app::find::model::find_msg::Msg → docs::find_rules::FindRules` (has)
- `core::app::find::model::find_msg::Msg → docs::grep::Out` (has)
- `core::app::find::model::find_msg::Msg → docs::notes::Note` (has)
- `core::app::find::model::find_msg::Msg → lsp::symbols::Symbol` (has)
- `core::app::find::model::find_msg::Msg → setup::config::repo_file::Sources` (has)
- `core::app::find::model::find_msg::Msg → text::markdown::kept::Kept` (has)
- `core::app::find::model::find_msg::Out → text::field::Typed` (has)
- `core::app::find::model::find_msg::fn → docs::grep::fn` (uses)
- `core::app::find::model::find_rank::Searched → docs::grep::Ask` (has)
- `core::app::find::model::find_symbols::Symbols → lsp::symbols::Symbol` (has, uses)
- `core::app::find::model::find_symbols::Msg → lsp::symbols::Symbol` (has)
- `core::app::fit::fn → setup::state::State` (reads)
- `core::app::fit::fn → text::decor::Decor` (uses)
- `core::app::fit::model::fn → text::markdown::Mark` (uses)
- `core::app::fit::model::fn → text::windows::fn` (uses)
- `core::app::float::fn → keys::Keymap` (reads)
- `core::app::float::fn → keys::pane::Pane` (uses)
- `core::app::fonts::fn → keys::Keymap` (reads)
- `core::app::fonts::model::FontTip → setup::fonts::catalog::fn` (uses)
- `core::app::fonts::model::FontTip → setup::fonts::Font` (has, uses)
- `core::app::forks::io::ForkEdit → agent::Choice` (has)
- `core::app::forks::io::fn → board::ids::fn` (uses)
- `core::app::forks::fn → agent::DiffView` (uses)
- `core::app::forks::fn → agent::Choice` (uses)
- `core::app::forks::fn → board::ids::fn` (uses)
- `core::app::forks::fn → setup::state::State` (reads)
- `core::app::fresh::fn → setup::state::State` (reads)
- `core::app::chat_view::frozen::Live → text::ink::Row` (has)
- `core::app::hold::fn → keys::Keymap` (reads)
- `core::app::hold::fn → keys::pane::Pane` (uses)
- `core::app::info::fn → docs::notes::Note` (uses)
- `core::app::info::fn → docs::tree::View` (uses)
- `core::app::info::fn → session::Command` (uses)
- `core::app::info::fn → setup::config::agent_env::AgentEnv` (reads)
- `core::app::info::fn → setup::config::profile::Profile` (uses)
- `core::app::info::fn → setup::config::profile::fn` (uses)
- `core::app::info::fn → setup::config::profile::Names` (uses)
- `core::app::info::fn → setup::state::State` (reads)
- `core::app::info::fn → text::code::fn` (uses)
- `core::app::input::fn → keys::key::Key` (uses)
- `core::app::input::fn → keys::Keymap` (reads)
- `core::app::input::fn → keys::pane::Pane` (uses)
- `core::app::input::fn → keys::act::resolve::fn` (uses)
- `core::app::input::fn → music::Music` (reads)
- `core::app::input::fn → setup::state::State` (reads)
- `core::app::jumps::fn → setup::state::LastDoc` (uses)
- `core::app::key_hints::fn → agent::api::ask::fn` (uses)
- `core::app::key_hints::fn → keys::actions::fn` (uses)
- `core::app::key_hints::fn → keys::free::fn` (uses)
- `core::app::key_hints::fn → keys::key::Key` (uses)
- `core::app::key_hints::fn → keys::Keymap` (uses)
- `core::app::key_hints::fn → keys::pane::Pane` (uses)
- `core::app::key_hints::fn → keys::seq::KeySeq` (uses)
- `core::app::key_hints::fn → setup::config::profile::Names` (uses)
- `core::app::link::AgentLink → agent::api::ask::fn` (has, uses)
- `core::app::link::AgentLink → agent::api::Api` (uses)
- `core::app::link::ApiState → agent::api::Api` (has)
- `core::app::link::Msg → agent::api::ask::fn` (has)
- `core::app::link::Msg → agent::api::Api` (has)
- `core::app::link::Msg → agent::Cmd` (has)
- `core::app::link_open::LinkAsk → text::link_ref::Found` (has)
- `core::app::link_open::fn → docs::link_find::Opening` (uses)
- `core::app::link_open::fn → keys::pane::Pane` (uses)
- `core::app::link_open::fn → lsp::client::Kind` (uses)
- `core::app::link_open::fn → setup::state::State` (reads)
- `core::app::link_open::fn → text::link_ref::Target` (uses)
- `core::app::link_open::fn → text::link_ref::Found` (uses)
- `core::app::link_open::fn → text::link_ref::fn` (uses)
- `core::app::link_open::fn → text::select::Region` (uses)
- `core::app::link_open::fn → text::select::Selection` (uses)
- `core::app::lsp::fn → lsp::client::Kind` (uses)
- `core::app::lsp::fn → lsp::client::Cmd` (uses)
- `core::app::lsp::fn → lsp::client::Answer` (uses)
- `core::app::lsp::fn → lsp::entry::fn` (uses)
- `core::app::lsp::fn → setup::config::agent_env::AgentEnv` (reads)
- `core::app::lsp::fn → setup::config::UserConfig` (reads, uses)
- `core::app::lsp::fn → setup::state::State` (reads)
- `core::app::App → keys::Keymap` (has)
- `core::app::App → music::Music` (has)
- `core::app::App → responsiveness::Responsiveness` (has)
- `core::app::App → setup::state::State` (has)
- `core::app::modes::fn → docs::tree::View` (uses)
- `core::app::modes::fn → keys::Keymap` (reads)
- `core::app::modes::fn → setup::state::State` (reads)
- `core::app::mouse::fn → keys::pane::Pane` (uses)
- `core::app::mouse::fn → setup::state::State` (reads)
- `core::app::mouse::fn → text::select::Region` (uses)
- `core::app::mouse::fn → text::select::fn` (uses)
- `core::app::mouse::fn → text::select::Selection` (uses)
- `core::app::mouse::buttons::fn → keys::pane::Pane` (uses)
- `core::app::msg::Msg → agent::api::ask::fn` (has)
- `core::app::msg::Msg → agent::api::Api` (has)
- `core::app::msg::Msg → agent::Event` (has)
- `core::app::msg::Msg → docs::disk::Seen` (has)
- `core::app::msg::Msg → docs::disk::StructureNow` (has)
- `core::app::msg::Msg → docs::disk::RecapInput` (has)
- `core::app::msg::Msg → docs::disk::Opened` (has)
- `core::app::msg::Msg → docs::grep::Out` (has)
- `core::app::msg::Msg → docs::link_find::Opening` (has)
- `core::app::msg::Msg → docs::notes::Note` (has)
- `core::app::msg::Msg → docs::tree::base::AtBase` (has)
- `core::app::msg::Msg → docs::tree::base::Answer` (has)
- `core::app::msg::Msg → docs::tree::scan::Scanned` (has)
- `core::app::msg::Msg → procs::Proc` (has)
- `core::app::msg::Msg → session::facts::News` (has)
- `core::app::msg::Msg → session::facts::Snap` (has)
- `core::app::msg::Msg → text::markdown::kept::Kept` (has)
- `core::app::msg::Msg → text::shared::Shared` (has)
- `core::app::msg::KeysNow → keys::Keymap` (has)
- `core::app::music::fn → keys::Keymap` (reads)
- `core::app::music::fn → keys::pane::Pane` (uses)
- `core::app::music::fn → music::Music` (reads)
- `core::app::music::fn → setup::config::agent_env::AgentEnv` (reads)
- `core::app::new::Saved → setup::logs::Logs` (has)
- `core::app::new::Saved → setup::state::State` (has)
- `core::app::new::fn → agent::api::Api` (uses)
- `core::app::new::fn → docs::notes::Store` (uses)
- `core::app::new::fn → music::Music` (reads, uses)
- `core::app::new::fn → responsiveness::Responsiveness` (uses)
- `core::app::new::fn → setup::answers::fn` (uses)
- `core::app::new::fn → setup::codex_trust::fn` (uses)
- `core::app::new::fn → setup::config::agent_env::AgentEnv` (reads)
- `core::app::new::fn → setup::config::UserConfig` (reads, uses)
- `core::app::new::fn → setup::config::profile::fn` (uses)
- `core::app::new::fn → setup::state::State` (reads)
- `core::app::new::Facts → text::editor::date::DateFormat` (has)
- `core::app::new::Machine → text::editor::date::DateFormat` (has)
- `core::app::note_tabs::fn → docs::disk::Source` (uses)
- `core::app::note_tabs::fn → setup::state::State` (reads, uses)
- `core::app::note_tabs::fn → setup::state::LastDoc` (uses)
- `core::app::input::overlay_keys::fn → keys::Keymap` (reads)
- `core::app::input::overlay_keys::fn → keys::pane::Pane` (uses)
- `core::app::overlays::fn → music::Music` (reads)
- `core::app::overlays::fn → setup::state::State` (reads)
- `core::app::cmd::own_text::OwnText → setup::logs::Logs` (has)
- `core::app::peek::Peek → docs::notes::Note` (has, uses)
- `core::app::peek::Msg → docs::notes::Note` (has)
- `core::app::pointer::Pointer → text::select::Region` (uses)
- `core::app::pointer::Pointer → text::select::Selection` (has, uses)
- `core::app::pointer::Msg → text::select::Selection` (has)
- `core::app::questions::fn → agent::questions::Question` (uses)
- `core::app::questions::fn → keys::Keymap` (reads)
- `core::app::read::fn → keys::pane::Pane` (uses)
- `core::app::read::fn → setup::state::State` (reads)
- `core::app::read::large::fn → text::windows::fn` (uses)
- `core::app::read::large::fn → text::windows::Shape` (uses)
- `core::app::rekey::fn → keys::free::Clash` (uses)
- `core::app::rekey::fn → keys::free::fn` (uses)
- `core::app::rekey::fn → keys::key::Key` (uses)
- `core::app::rekey::fn → keys::Keymap` (reads)
- `core::app::rekey::fn → keys::seq::KeySeq` (uses)
- `core::app::rekey::fn → setup::config::agent_env::AgentEnv` (reads)
- `core::app::rekey::model::KeyTarget → keys::pane::Pane` (has)
- `core::app::rekey::model::KeyTarget → keys::seq::KeySeq` (has)
- `core::app::rekey::model::FloatButton → keys::seq::KeySeq` (has)
- `core::app::rekey::model::KeyFloat → keys::key::Key` (has, uses)
- `core::app::rekey::model::KeyFloat → keys::seq::KeySeq` (has, uses)
- `core::app::rekey::model::Rekey → agent::api::Api` (has, uses)
- `core::app::rekey::model::Rekey → keys::seq::KeySeq` (uses)
- `core::app::rekey::model::Msg → agent::api::Api` (has)
- `core::app::rekey::model::Msg → keys::key::Key` (has)
- `core::app::rekey::model::Msg → keys::seq::KeySeq` (has)
- `core::app::say::fn → text::code::fn` (uses)
- `core::app::selection::fn → docs::search::fn` (uses)
- `core::app::selection::fn → keys::Keymap` (reads)
- `core::app::selection::fn → keys::pane::Pane` (uses)
- `core::app::selection::fn → text::select::Region` (uses)
- `core::app::shown::Shown → keys::Keymap` (has, uses)
- `core::app::shown::Shown → keys::pane::Pane` (uses)
- `core::app::shown::Shown → text::decor::Ask` (uses)
- `core::app::shown::Shown → text::decor::Decor` (has, uses)
- `core::app::shown::Shown → text::ink::Row` (has, uses)
- `core::app::shown::Shown → text::markdown::fn` (uses)
- `core::app::shown::fn → text::ink::Row` (uses)
- `core::app::side_chat::fn → agent::Attachment` (uses)
- `core::app::side_chat::fn → setup::state::State` (reads)
- `core::app::side_info::fn → setup::state::State` (reads)
- `core::app::spec::fn → keys::Keymap` (reads)
- `core::app::spec::fn → keys::pane::Pane` (uses)
- `core::app::spec::fn → setup::state::State` (reads)
- `core::app::step::fn → keys::Keymap` (reads)
- `core::app::steps::fn → docs::disk::Source` (uses)
- `core::app::steps::fn → setup::state::State` (reads)
- `core::app::sub::Sub → docs::disk::Look` (has)
- `core::app::sub::Sub → docs::tree::scan::Scan` (has)
- `core::app::sub::fn → setup::state::State` (reads)
- `core::app::syntax_question::fn → keys::Keymap` (reads)
- `core::app::syntax_question::fn → setup::config::agent_env::AgentEnv` (reads)
- `core::app::syntax_question::fn → setup::config::UserConfig` (reads, uses)
- `core::app::tab::fn → keys::pane::Pane` (uses)
- `core::app::note_tabs::colors::fn → setup::state::State` (reads)
- `core::app::tab::model::TabRun → keys::pane::Pane` (uses)
- `core::app::tab::model::Msg → keys::pane::Pane` (has)
- `core::app::target::Target → docs::tree::View` (has)
- `core::app::target::Target → text::select::Region` (has)
- `core::app::target::Pointed → text::select::Region` (uses)
- `core::app::tasks::fn → text::markdown::split::fn` (uses)
- `core::app::tasks::fn → text::select::fn` (uses)
- `core::app::terminal::fn → keys::Keymap` (reads)
- `core::app::terminal::fn → keys::pane::Pane` (uses)
- `core::app::terminal::fn → session::keys::fn` (uses)
- `core::app::terminal::fn → session::output::Output` (reads, uses)
- `core::app::terminal::fn → session::shells::fn` (uses)
- `core::app::terminal_mouse::fn → session::keys::fn` (uses)
- `core::app::terminal_mouse::fn → session::mouse::fn` (uses)
- `core::app::terminal_mouse::fn → text::select::Region` (uses)
- `core::app::terminal_mouse::fn → text::select::Selection` (uses)
- `core::app::tips::fn → keys::Keymap` (reads)
- `core::app::tips::fn → music::State` (uses)
- `core::app::tips::fn → music::Music` (reads)
- `core::app::tips::fn → setup::config::agent_env::AgentEnv` (reads)
- `core::app::chat_view::transcript::Transcript → text::boxtable::fn` (uses)
- `core::app::chat_view::transcript::Transcript → text::softstop::Dir` (uses)
- `core::app::chat_view::transcript::Transcript → text::softstop::SoftStop` (has, reads)
- `core::app::chat_view::transcript::Table → text::boxtable::Range` (has)
- `core::app::tree::fn → agent::Attachment` (uses)
- `core::app::tree::fn → docs::tree::View` (uses)
- `core::app::tree::fn → keys::Keymap` (reads)
- `core::app::tree::fn → keys::pane::Pane` (uses)
- `core::app::tree::fn → setup::state::State` (reads)
- `core::app::files_state::tree_msg::Msg → docs::tree::View` (has)
- `core::app::files_state::tree_msg::Msg → docs::tree::scan::Scanned` (has)
- `core::app::undo::fn → keys::Keymap` (reads)
- `core::app::undo::fn → keys::pane::Pane` (uses)
- `core::app::version::fn → docs::disk::Source` (uses)
- `core::app::version::fn → docs::notes::Note` (uses)
- `core::app::version::fn → docs::tree::worktree::fn` (uses)
- `core::app::version::fn → setup::state::State` (reads)
- `core::app::version::fn → setup::state::LastDoc` (uses)
- `core::app::wake::fn → session::State` (uses)
- `core::app::wake::fn → session::fn` (uses)
- `core::app::watch_limit::fn → keys::Keymap` (reads)
- `core::app::work::Work → docs::tree::base::BaseSaid` (uses)
- `core::app::work::Work → docs::tree::base::AtBase` (has, uses)
- `core::app::work::Work → text::ink::Row` (has, uses)
- `core::app::work::Work → text::markdown::fn` (uses)
- `core::app::work::work_msg::Msg → docs::tree::base::AtBase` (has)
- `core::app::worktree::fn → keys::Keymap` (reads)
- `core::app::worktree::fn → keys::pane::Pane` (uses)
- `core::app::worktree::fn → session::State` (uses)
- `core::app::worktree::fn → setup::state::State` (reads)
- `core::app::write::fn → keys::Keymap` (reads)
- `core::app::write::fn → keys::act::resolve::fn` (uses)
- `core::app::write::fn → text::code::fn` (uses)
- `core::app::write_large::fn → keys::act::resolve::fn` (uses)
- `core::app::write_rows::RowSpan → text::editor::fn` (uses)
- `core::app::writes::Waiting → text::shared::Shared` (has)
- `core::app::writes::Writes → text::merge3::fn` (uses)
- `core::app::writes::Writes → text::shared::Shared` (has, uses)
- `core::app::writes::base::BaseHash → text::shared::Shared` (has, uses)
- `core::app::writes::base::fn → docs::notes::sums::fn` (uses)
- `core::app::writes::base::Base → text::shared::Shared` (has)
- `core::app::writes::writes_msg::Msg → text::shared::Shared` (has)
- `core::app::writes::writes_msg::Out → text::shared::Shared` (has)
- `core::app::writes::writes_msg::LogsMsg → text::loglet::Loglet` (has)
- `core::app::writes::writes_msg::LogsMsg → text::shared::Shared` (has)
- `core::app::writes::writes_msg::SavedLogs → setup::logs::Logs` (has)
- `core::app::writes::writes_msg::fn → setup::logs::Logs` (uses)
- `core::attention::Attention → session::shells::fn` (uses)
- `core::attention::Attention → setup::config::UserConfig` (reads, uses)
- `core::background::Background → procs::Proc` (uses)
- `core::background::Background → procs::fn` (uses)
- `core::background::Background → session::fn` (uses)
- `core::background::Msg → procs::Proc` (has)
- `core::base_pick::BasePick → docs::tree::base::Found` (uses)
- `core::base_pick::BasePick → docs::tree::base::fn` (uses)
- `core::base_pick::BasePick → docs::tree::base::Ask` (uses)
- `core::base_pick::BasePick → docs::tree::base::Answer` (uses)
- `core::base_pick::Msg → docs::tree::base::Answer` (has)
- `core::base_pick::Out → docs::tree::base::Ask` (has)
- `core::base_pick::fn → text::field::Field` (reads)
- `core::base_pick::fn → text::field::Typed` (uses)
- `core::base_pick::window::Window → docs::tree::base::Ask` (uses)
- `core::base_pick::window::Window → text::field::Field` (has, reads, uses)
- `core::board_link::cmd::BoardAsk → board::events::Event` (has, uses)
- `core::board_link::cmd::Again → board::events::Event` (has)
- `core::board_link::msg::Out → board::events::Msg` (has)
- `core::board_link::BoardNews → board::events::Line` (has)
- `core::board_link::BoardWatch → board::beats::SessionInfo` (has)
- `core::board_link::BoardLink → board::events::Msg` (uses)
- `core::board_link::BoardLink → board::events::How` (uses)
- `core::board_link::BoardLink → board::events::Event` (uses)
- `core::board_link::BoardLink → board::fn` (uses)
- `core::board_link::BoardLink → board::state::State` (has, reads, uses)
- `core::board_link::BoardLink → board::state_posts::End` (uses)
- `core::chat_input::composer::Composer → agent::Attachment` (has, uses)
- `core::chat_input::composer::Composer → agent::Command` (uses)
- `core::chat_input::composer::Composer → docs::disk::Opened` (uses)
- `core::chat_input::composer::Composer → setup::history::Sent` (reads, uses)
- `core::chat_input::composer::Composer → setup::history::SavedChip` (uses)
- `core::chat_input::composer::Composer → setup::state::InputDraft` (reads, uses)
- `core::chat_input::composer::Composer → setup::state::DraftChip` (uses)
- `core::chat_input::composer::Composer → text::edit::fn` (uses)
- `core::chat_input::composer::Composer → text::editor::Editor` (has, reads, uses)
- `core::chat_input::composer_msg::Msg → agent::Attachment` (has)
- `core::chat_input::composer_msg::Msg → agent::Command` (has)
- `core::chat_input::composer_msg::Msg → setup::state::InputDraft` (has)
- `core::chat_input::composer_msg::Msg → text::editor::date::DateKey` (has)
- `core::chat_input::composer_msg::Out → agent::Attachment` (has)
- `core::chat_input::composer::slash::Slash → agent::Command` (has)
- `core::chat_input::composer::slash::fn → agent::Command` (uses)
- `core::chat_input::window::Msg → docs::disk::Opened` (has)
- `core::chat_input::Msg → setup::history::Sent` (has)
- `core::chat_input::Msg → text::editor::date::DateFormat` (has)
- `core::docs::large::answer::fn → text::windows::Kind` (uses)
- `core::docs::large::answer::fn → text::windows::Read` (reads, uses)
- `core::docs::large::answer::fn → text::windows::Windows` (uses)
- `core::docs::large::draft::Written → text::windows::index::LineIndex` (reads)
- `core::docs::large::draft::Draft → text::windows::edits::Edits` (has, reads, uses)
- `core::docs::large::draft::Draft → text::windows::index::LineIndex` (reads)
- `core::docs::large::editing::fn → text::windows::edits::Piece` (uses)
- `core::docs::large::editing::fn → text::windows::edits::Edits` (uses)
- `core::docs::large::owner::Scanned → text::windows::Windows` (has)
- `core::docs::large::owner::Large → text::windows::look::Line` (uses)
- `core::docs::large::owner::Large → text::windows::Shape` (has, reads, uses)
- `core::docs::large::owner::Large → text::windows::Kind` (uses)
- `core::docs::large::owner::Large → text::windows::Read` (has, reads, uses)
- `core::docs::large::owner::Large → text::windows::Refused` (uses)
- `core::docs::large::owner::Large → text::windows::Windows` (uses)
- `core::docs::large::registry::LargeEvent → text::windows::Shape` (has)
- `core::docs::large::registry::LargeDocs → text::windows::Shape` (uses)
- `core::docs::large::Part → text::windows::Kind` (uses)
- `core::docs::large::Scan → text::windows::index::LineIndex` (has)
- `core::docs::large::LargeCmd → text::windows::Read` (has)
- `core::docs::large::LargeMsg → text::windows::Read` (has)
- `core::docs::loads::Loads → text::shared::Shared` (has, uses)
- `core::docs::loads::fn → docs::notes::Note` (uses)
- `core::docs::loads::fn → text::shared::Shared` (uses)
- `core::docs::Docs → setup::logs::Logs` (has, uses)
- `core::docs::Docs → text::merge3::fn` (uses)
- `core::docs::Docs → text::shared::Shared` (uses)
- `core::docs::Msg → setup::doc_tabs::Tabs` (has)
- `core::docs::Msg → text::shared::Shared` (has)
- `core::docs::Out → text::field::Typed` (has)
- `core::docs::Out → text::shared::Shared` (has)
- `core::editor::edits::fn → text::edit::fn` (uses)
- `core::editor::edits::fn → text::editor::Editor` (reads, uses)
- `core::editor::geometry::Document → text::code::fn` (uses)
- `core::editor::geometry::Document → text::editor::Editor` (uses)
- `core::editor::geometry::Document → text::markdown::kept::Kept` (has, reads, uses)
- `core::editor::geometry::Document → text::markdown::kept::live::Live` (has, uses)
- `core::editor::geometry::Document → text::markdown::kept::notes::Annotation` (uses)
- `core::editor::geometry::Text → text::editor::Editor` (has)
- `core::editor::geometry::Text → text::markdown::Mark` (has)
- `core::editor::geometry::Change → text::markdown::Mark` (has)
- `core::editor::geometry::make::fn → text::markdown::kept::Kept` (uses)
- `core::editor::geometry::make::fn → text::markdown::kept::sums::Remade` (reads, uses)
- `core::editor::geometry::notes::Annotated → text::markdown::kept::notes::Annotation` (has)
- `core::editor::writer::pass::Seen → text::editor::Editor` (uses)
- `core::editor::reader::Reader → text::boxtable::fn` (uses)
- `core::editor::reader::Reader → text::boxtable::Range` (uses)
- `core::editor::reader::Reader → text::softstop::Dir` (uses)
- `core::editor::reader::Reader → text::softstop::SoftStop` (has, reads)
- `core::editor::reader::select::fn → text::boxtable::fn` (uses)
- `core::editor::writer::Draft → text::editor::Editor` (has)
- `core::editor::writer::fn → text::editor::Editor` (uses)
- `core::editor::writer::Writer → text::editor::Editor` (reads, uses)
- `core::editor::writer::Writer → text::markdown::kept::Kept` (uses)
- `core::editor::Msg → text::editor::date::DateFormat` (has)
- `core::editor::Msg → text::editor::date::DateKey` (has)
- `core::editor::Msg → text::loglet::Loglet` (has)
- `core::editor::Msg → text::markdown::kept::Kept` (has)
- `core::editor::Msg → text::shared::Shared` (has)
- `core::editor::Out → text::loglet::Loglet` (has)
- `core::editor::Out → text::shared::Shared` (has)
- `core::editor::fn → text::edit::fn` (uses)
- `core::editor::fn → text::editor::Editor` (uses)
- `core::help::KeyHelp → keys::pane::Pane` (has, uses)
- `core::help::Msg → keys::pane::Pane` (has)
- `core::key_seq::Waiting → keys::key::Key` (has)
- `core::key_seq::Waiting → keys::pane::Pane` (has)
- `core::key_seq::KeySeq → keys::key::Key` (uses)
- `core::key_seq::KeySeq → keys::Keymap` (uses)
- `core::key_seq::KeySeq → keys::pane::Pane` (uses)
- `core::key_seq::Msg → keys::pane::Pane` (has)
- `core::key_seq::Seq → keys::pane::Pane` (has)
- `core::key_seq::fn → keys::key::Key` (uses)
- `core::key_seq::fn → keys::Keymap` (uses)
- `core::key_seq::fn → keys::pane::Pane` (uses)
- `core::lsp::msgs::LspCmd → lsp::entry::Language` (has)
- `core::lsp::msgs::Looked → lsp::choice::Choice` (uses)
- `core::lsp::msgs::Looked → lsp::choice::Listed` (has, uses)
- `core::lsp::msgs::Msg → lsp::client::Kind` (has)
- `core::lsp::shows::fn → lsp::entry::Language` (reads, uses)
- `core::lsp::fn → lsp::client::Limits` (uses)
- `core::lsp::Wanted → lsp::client::Limits` (has)
- `core::lsp::Want → lsp::client::Kind` (uses)
- `core::lsp::Lsp → lsp::client::Cmd` (uses)
- `core::lsp::Lsp → lsp::client::Answer` (has, uses)
- `core::lsp::Lsp → lsp::entry::Language` (has, uses)
- `core::lsp::Lsp → lsp::entry::fn` (uses)
- `core::music::Msg → music::Output` (has)
- `core::music::Out → music::Ask` (has)
- `core::nav::hover::fn → text::editor::fn` (uses)
- `core::nav::hover::Shown → text::ink::Row` (has)
- `core::nav::occ::Occ → lsp::symbols::Occurrence` (has, uses)
- `core::nav::occ::Msg → lsp::symbols::Occurrence` (has)
- `core::nav::Nav → lsp::client::Kind` (uses)
- `core::nav::Asked → lsp::client::Kind` (has)
- `core::nav::Landed → lsp::symbols::CallItem` (has)
- `core::nav::Msg → lsp::client::Kind` (has)
- `core::nav::Out → lsp::client::Kind` (has)
- `core::recaps::Recaps → docs::disk::RecapInput` (uses)
- `core::recaps::Msg → docs::disk::RecapInput` (has)
- `core::recaps::Out → docs::disk::RecapInput` (has)
- `core::shared::ToolUse → agent::ToolState` (has)
- `core::shared::ToolUse → agent::ToolInfo` (has)
- `core::shared::Outgoing → agent::Attachment` (has)
- `core::shared::Chip → agent::Attachment` (has)
- `core::shared::Ask → agent::questions::Question` (has, uses)
- `core::shared::Ask → agent::questions::Pick` (has, uses)
- `core::shared::Programs → session::Command` (has)
- `core::side_chats::names::fn → board::ids::fn` (uses)
- `core::side_chats::Side → board::ids::fn` (uses)
- `core::side_chats::SideChats → board::ids::fn` (uses)
- `core::tabs::Tabs → setup::doc_tabs::Tabs` (reads, uses)
- `core::tabs::Tabs → setup::state::LastDoc` (has, reads, uses)
- `core::tabs::Msg → setup::state::LastDoc` (has)
- `core::tabs::history::History → setup::doc_tabs::History` (reads, uses)
- `core::tabs::history::History → setup::doc_tabs::Visit` (has, uses)
- `core::tabs::history::History → setup::state::LastDoc` (uses)
- `core::tabs::history::Went → setup::doc_tabs::Visit` (has)
- `core::terms_io::terminals::Slot → session::facts::Fact` (has)
- `core::terms_io::terminals::Slot → session::facts::Snap` (has)
- `core::terms_io::terminals::Terminals → session::facts::Fact` (uses)
- `core::terms_io::terminals::Terminals → session::facts::News` (reads, uses)
- `core::terms_io::terminals::Terminals → session::facts::Snap` (uses)
- `core::terms_io::terminals::Terminals → session::messages::Message` (has, uses)
- `core::terms_io::terminals::Terminals → session::Command` (has, uses)
- `core::terms_io::terminals::Terminals → session::State` (uses)
- `core::terms_io::terminals::Terminals → session::fn` (uses)
- `core::terms_io::terminals::Terminals → session::output::Output` (uses)
- `core::terms_io::terminals::Terminals → session::shells::fn` (uses)
- `core::terms_io::TermCmd → session::Command` (has)
- `core::terms_io::Msg → session::facts::News` (has)
- `core::terms_io::Msg → session::facts::Snap` (has)
- `core::terms_io::Msg → session::Command` (has)
- `core::terms_io::Out → session::messages::Message` (has)
- `core::transcript::lay::fn → text::decor::chat::Code` (uses)
- `core::transcript::lay::fn → text::ink::Hue` (uses)
- `core::transcript::lay::fn → text::ink::Ink` (uses)
- `core::transcript::lay::fn → text::ink::fn` (uses)
- `core::transcript::lay::fn → text::ink::Row` (reads, uses)
- `core::transcript::lay::fn → text::markdown::fn` (uses)
- `core::transcript::lay::fn → text::markdown::split::fn` (uses)
- `core::transcript::lay::fn → text::markdown::wrap::fn` (uses)
- `core::transcript::lay::fn → text::shell::fn` (uses)
- `core::transcript::lay::ItemInks → text::decor::chat::Code` (has, reads)
- `core::transcript::lay::ItemInks → text::decor::paint::Lit` (uses)
- `core::transcript::lay::ItemInks → text::ink::Row` (has, uses)
- `core::transcript::lay::after::fn → agent::ToolInfo` (reads)
- `core::transcript::lay::after::fn → session::State` (uses)
- `core::transcript::lay::after::fn → text::ink::Hue` (uses)
- `core::transcript::lay::after::fn → text::ink::Ink` (uses)
- `core::transcript::lay::after::fn → text::ink::fn` (uses)
- `core::transcript::lay::after::fn → text::ink::Place` (uses)
- `core::transcript::lay::after::fn → text::ink::Row` (uses)
- `core::transcript::lay::after::fn → text::markdown::wrap::fn` (uses)
- `core::transcript::lay::after::Part → text::ink::Place` (has)
- `core::transcript::lay::chips::fn → text::ink::Hue` (uses)
- `core::transcript::lay::chips::fn → text::ink::Ink` (uses)
- `core::transcript::lay::chips::fn → text::ink::fn` (uses)
- `core::transcript::lay::chips::fn → text::ink::Row` (uses)
- `core::transcript::lay::questions::fn → text::ink::Hue` (uses)
- `core::transcript::lay::questions::fn → text::ink::Ink` (uses)
- `core::transcript::lay::questions::fn → text::ink::Row` (uses)
- `core::transcript::lay::questions::fn → text::markdown::wrap::fn` (uses)
- `core::transcript::lay::steps::fn → agent::ToolState` (reads, uses)
- `core::transcript::lay::steps::fn → agent::ToolInfo` (reads)
- `core::transcript::lay::steps::fn → text::ink::Hue` (uses)
- `core::transcript::lay::steps::fn → text::ink::Ink` (uses)
- `core::transcript::lay::steps::fn → text::ink::Row` (uses)
- `core::transcript::lay::steps::fn → text::markdown::wrap::fn` (uses)
- `core::transcript::Msg → session::messages::Message` (has)
- `core::transcript::Out → agent::Attachment` (has)
- `core::transcript::Out → agent::questions::Pick` (has)
- `core::transcript::cli::fn → agent::ToolState` (uses)
- `core::transcript::cli::fn → session::messages::Message` (uses)
- `core::transcript::cli::fn → session::messages::fn` (uses)
- `core::transcript::tools::fn → agent::ToolState` (uses)
- `core::ui::back_button::fn → text::select::Region` (uses)
- `core::ui::background::fn → procs::fn` (uses)
- `core::ui::caret::fn → keys::pane::Pane` (uses)
- `core::ui::chat::fn → keys::Keymap` (reads)
- `core::ui::chat::fn → keys::pane::Pane` (uses)
- `core::ui::chat::fn → session::shells::fn` (uses)
- `core::ui::chat::fn → setup::state::State` (reads)
- `core::ui::chat::fn → text::select::Region` (uses)
- `core::ui::chip_view::fn → text::editor::fn` (uses)
- `core::ui::cli::fn → board::ids::fn` (uses)
- `core::ui::cli::fn → keys::Keymap` (reads)
- `core::ui::cli::fn → keys::pane::Pane` (uses)
- `core::ui::cli::fn → session::State` (uses)
- `core::ui::cli::fn → session::fn` (uses)
- `core::ui::cli::fn → session::shells::fn` (uses)
- `core::ui::cli::fn → text::decor::Decor` (uses)
- `core::ui::cli::fn → text::select::Region` (uses)
- `core::ui::code_hover::fn → text::select::Region` (uses)
- `core::ui::code_pane::fn → text::code::fn` (uses)
- `core::ui::codex_trust::fn → keys::Keymap` (reads)
- `core::ui::codex_trust::fn → keys::pane::Pane` (uses)
- `core::ui::delta_pane::fn → keys::pane::Pane` (uses)
- `core::ui::delta_pane::fn → text::select::Region` (uses)
- `core::ui::field::fn → text::field::Field` (uses)
- `core::ui::find::fn → docs::find_rules::Order` (uses)
- `core::ui::find::fn → docs::grep::Snippet` (reads, uses)
- `core::ui::find::fn → keys::pane::Pane` (uses)
- `core::ui::find::fn → text::decor::Decor` (uses)
- `core::ui::find_query::fn → docs::find_rules::Order` (uses)
- `core::ui::find_query::fn → keys::pane::Pane` (uses)
- `core::ui::find_symbols::fn → lsp::symbols::Symbol` (reads, uses)
- `core::ui::float::fn → keys::Keymap` (reads)
- `core::ui::float::fn → keys::pane::Pane` (uses)
- `core::ui::float::fn → text::editor::fn` (uses)
- `core::ui::frame::Frame → docs::tree::View` (has)
- `core::ui::frame::Frame → text::decor::Decor` (has, uses)
- `core::ui::frame::Frame → text::select::Region` (has)
- `core::ui::ink::fn → text::ink::Row` (uses)
- `core::ui::layout::fn → docs::notes::Note` (reads, uses)
- `core::ui::layout::fn → docs::notes::fn` (uses)
- `core::ui::layout::fn → docs::tree::worktree::fn` (uses)
- `core::ui::layout::fn → music::State` (uses)
- `core::ui::layout::fn → music::Music` (reads)
- `core::ui::layout::fn → setup::config::agent_env::AgentEnv` (reads)
- `core::ui::layout::fn → setup::state::State` (reads)
- `core::ui::memo::fn → docs::notes::Note` (reads, uses)
- `core::ui::fn → text::decor::Decor` (uses)
- `core::ui::fn → text::select::Selection` (uses)
- `core::ui::overlays::fn → keys::actions::fn` (uses)
- `core::ui::overlays::fn → keys::Keymap` (reads)
- `core::ui::overlays::fn → keys::pane::Pane` (uses)
- `core::ui::overlays::Row → keys::actions::fn` (uses)
- `core::ui::overlays::Row → keys::pane::Pane` (has)
- `core::ui::paint::fn → keys::Keymap` (reads)
- `core::ui::paint::fn → keys::pane::Pane` (uses)
- `core::ui::paint::fn → text::editor::fn` (uses)
- `core::ui::read::fn → docs::notes::Note` (reads, uses)
- `core::ui::read::fn → docs::notes::fn` (uses)
- `core::ui::read::fn → docs::tree::worktree::fn` (uses)
- `core::ui::read::fn → keys::Keymap` (reads)
- `core::ui::read::fn → keys::pane::Pane` (uses)
- `core::ui::read::fn → setup::state::State` (reads)
- `core::ui::read::fn → text::boxtable::fn` (uses)
- `core::ui::read::fn → text::select::Region` (uses)
- `core::ui::read_large::fn → text::select::Region` (uses)
- `core::ui::read_plan::fn → docs::notes::Note` (reads, uses)
- `core::ui::read_plan::fn → text::decor::Decor` (uses)
- `core::ui::read_plan::fn → text::editor::Editor` (uses)
- `core::ui::read_window::ReadOf → text::decor::Decor` (has)
- `core::ui::read_window::ReadOf → text::markdown::kept::Kept` (has)
- `core::ui::read_window::fn → text::decor::Decor` (reads)
- `core::ui::read_window::fn → text::decor::paint::Lit` (uses)
- `core::ui::read_window::fn → text::markdown::kept::Kept` (uses)
- `core::ui::read_window::fn → text::markdown::kept::view::BlockState` (uses)
- `core::ui::read_window::fn → text::markdown::kept::view::BlockView` (reads, uses)
- `core::ui::rekey::fn → keys::actions::fn` (uses)
- `core::ui::rekey::fn → keys::Keymap` (reads)
- `core::ui::rekey::fn → keys::pane::Pane` (uses)
- `core::ui::rekey::fn → keys::seq::fn` (uses)
- `core::ui::rekey::fn → keys::seq::KeySeq` (uses)
- `core::ui::review::fn → docs::notes::Note` (reads, uses)
- `core::ui::status::fn → docs::structure::fn` (uses)
- `core::ui::status::fn → keys::Keymap` (reads)
- `core::ui::status::fn → keys::pane::Pane` (uses)
- `core::ui::status::fn → setup::state::State` (reads)
- `core::ui::status::fn → text::editor::Editor` (uses)
- `core::ui::thread::fn → text::decor::Decor` (uses)
- `core::ui::tree::TreePlan → docs::tree::Row` (has)
- `core::ui::tree::fn → docs::tree::Kind` (uses)
- `core::ui::tree::fn → docs::tree::View` (uses)
- `core::ui::tree::fn → docs::tree::Row` (reads, uses)
- `core::ui::tree::fn → docs::tree::worktree::ChangeKind` (uses)
- `core::ui::tree::fn → keys::pane::Pane` (uses)
- `core::ui::tree::fn → setup::state::State` (reads)
- `core::ui::tree_strip::fn → docs::tree::View` (uses)
- `core::ui::watch_limit::fn → keys::Keymap` (reads)
- `core::ui::watch_limit::fn → keys::pane::Pane` (uses)
- `core::ui::write::fn → text::decor::Decor` (uses)
- `core::ui::write::fn → text::select::Region` (uses)
- `core::ui::write::write_shown::WriteRows → text::ink::Row` (has)
- `core::ui::write::write_shown::fn → text::decor::Decor` (uses)
- `core::ui::write::write_shown::fn → text::editor::fn` (uses)
- `core::ui::write::write_window::WindowOf → text::decor::Decor` (has)
- `core::ui::write::write_window::WindowOf → text::markdown::kept::Kept` (has)
- `core::ui::write::write_window::WindowOf → text::markdown::kept::live::Live` (has)
- `core::ui::write::write_window::Window → text::ink::Row` (has)
- `core::ui::write::write_window::fn → text::decor::Decor` (reads)
- `core::ui::write::write_window::fn → text::decor::paint::Lit` (uses)
- `core::ui::write::write_window::fn → text::ink::Hue` (uses)
- `core::ui::write::write_window::fn → text::ink::Ink` (uses)
- `core::ui::write::write_window::fn → text::ink::Row` (reads, uses)
- `core::ui::write::write_window::fn → text::markdown::kept::Kept` (reads, uses)
- `core::ui::write::write_window::fn → text::markdown::kept::live::Live` (reads, uses)
- `core::ui::write::write_window::fn → text::markdown::kept::view::BlockState` (uses)
- `core::ui::write::write_window::fn → text::markdown::kept::view::BlockView` (reads, uses)
- `core::ui::write::write_window::fn → text::markdown::Rendered` (reads)
- `core::ui::write::write_window::Part → text::markdown::kept::live::Live` (reads, uses)
- `core::ui::write::write_window::Part → text::markdown::kept::view::BlockView` (reads, uses)
- `core::work::image_names::fn → agent::Cmd` (uses)
- `core::work::image_names::fn → agent::Event` (uses)
- `core::work::meta::fn → agent::Cmd` (uses)
- `core::work::fn → docs::disk::Source` (uses)
- `core::work::fn → docs::tree::base::Rev` (uses)
- `core::work::fn → docs::tree::base::BaseSaid` (uses)
- `core::work::fn → docs::tree::base::AtBase` (uses)
- `core::work::fn → docs::tree::worktree::fn` (uses)
- `core::work::fn → setup::state::State` (reads)
- `core::work::fn → setup::state::Snapshot` (uses)
- `core::work::fn → setup::state::fn` (uses)
- `core::work::fn → text::decor::delta::DeltaText` (uses)
- `core::work::names::fn → agent::api::ask::fn` (uses)
- `core::work::names::fn → agent::Cmd` (uses)
- `core::work::names::fn → setup::state::State` (reads)
- `core::work::recap::fn → agent::Cmd` (uses)
- `core::work::recap::fn → docs::disk::RecapInput` (reads, uses)
- `core::work::recap::fn → setup::state::State` (reads)
- `core::work::recap::fn → setup::state::Recap` (uses)
- `core::work::review::fn → agent::Cmd` (uses)
- `core::work::review::fn → keys::Keymap` (reads)
- `core::work::review::fn → keys::pane::Pane` (uses)
- `core::work::title::fn → agent::api::ask::fn` (uses)
- `core::work::title::fn → agent::Cmd` (uses)
- `core::work::title::fn → docs::notes::fn` (uses)
- `docs::delta::fn → text::ink::Hue` (uses)
- `docs::delta::fn → text::ink::Ink` (uses)
- `docs::delta::fn → text::ink::fn` (uses)
- `docs::delta::fn → text::ink::Row` (uses)
- `docs::delta::fn → text::markdown::wrap::fn` (uses)
- `docs::disk::fn → atomic::in_place::fn` (uses)
- `docs::disk::fn → atomic::lock::fn` (uses)
- `docs::disk::fn → setup::doctor::fix::Problem` (uses)
- `docs::disk::fn → setup::doctor::fix::fn` (uses)
- `docs::disk::fn → setup::state::fn` (uses)
- `docs::find_member::fn → text::code_kinds::CodeKinds` (uses)
- `docs::grep::Out → text::code_kinds::CodeKinds` (has)
- `docs::notes::Note → text::shared::Shared` (has, reads, uses)
- `docs::notes::fn → atomic::lock::fn` (uses)
- `docs::notes::fn → repo::fn` (uses)
- `docs::notes::sums::fn → setup::state::fn` (uses)
- `docs::tree::Tree → runtime::tree_git::fn` (uses)
- `docs::tree::Tree → text::field::Field` (has)
- `docs::tree::worktree::fn → repo::fn` (uses)
- `lsp::session::fn → procs::fn` (uses)
- `lsp::session::Group → procs::fn` (uses)
- `main::Run → core::app::app_config::Config` (has)
- `main::Run → setup::config::agent_env::AgentEnv` (has)
- `main::Run → setup::doctor::checks::DoctorFlags` (has)
- `main::Run → setup::doctor::Paths` (has)
- `main::fn → atomic::lock::fn` (uses)
- `main::fn → board::ids::fn` (uses)
- `main::fn → board::journal::Journal` (uses)
- `main::fn → board::fn` (uses)
- `main::fn → board::watch::Watch` (uses)
- `main::fn → board::watch::fn` (uses)
- `main::fn → core::app::app_config::Config` (reads, uses)
- `main::fn → core::app::conflict::fn` (uses)
- `main::fn → core::app::info::fn` (uses)
- `main::fn → core::app::App` (uses)
- `main::fn → core::app::new::fn` (uses)
- `main::fn → core::app::new::Machine` (uses)
- `main::fn → keys::fn` (uses)
- `main::fn → mcp::fn` (uses)
- `main::fn → music::Output` (uses)
- `main::fn → repo::Limits` (uses)
- `main::fn → repo::fn` (uses)
- `main::fn → runtime::clock::fn` (uses)
- `main::fn → runtime::exit::fn` (uses)
- `main::fn → runtime::lsp_client::fn` (uses)
- `main::fn → runtime::fn` (uses)
- `main::fn → runtime::syntax_load::fn` (uses)
- `main::fn → runtime::terminal::fn` (uses)
- `main::fn → runtime::terminal::modes::fn` (uses)
- `main::fn → runtime::terminal::panic::Restore` (uses)
- `main::fn → runtime::terminal::start::fn` (uses)
- `main::fn → runtime::terminal::start::Start` (uses)
- `main::fn → setup::answers::fn` (uses)
- `main::fn → setup::answers::Answers` (uses)
- `main::fn → setup::codex_trust::fn` (uses)
- `main::fn → setup::config::agent_env::fn` (uses)
- `main::fn → setup::config::agent_env::AgentEnv` (reads, uses)
- `main::fn → setup::config::layers::fn` (uses)
- `main::fn → setup::config::fn` (uses)
- `main::fn → setup::config::UserConfig` (uses)
- `main::fn → setup::config::move_old::fn` (uses)
- `main::fn → setup::config::notes::NotesRepo` (uses)
- `main::fn → setup::config::paths::fn` (uses)
- `main::fn → setup::config::settings_read::fn` (uses)
- `main::fn → setup::config::trust::Owner` (uses)
- `main::fn → setup::config::trust::Terminal` (uses)
- `main::fn → setup::config::trust::Command` (uses)
- `main::fn → setup::config::trust::fn` (uses)
- `main::fn → setup::doctor::checks::DoctorFlags` (uses)
- `main::fn → setup::doctor::checks::fn` (uses)
- `main::fn → setup::doctor::fonts::fn` (uses)
- `main::fn → setup::doctor::Paths` (uses)
- `main::fn → setup::doctor::off::fn` (uses)
- `main::fn → setup::doctor::project::fn` (uses)
- `main::fn → setup::doctor::upgrade::fn` (uses)
- `main::fn → setup::exe::fn` (uses)
- `main::fn → setup::fonts::fn` (uses)
- `main::fn → setup::fonts::recipe::fn` (uses)
- `main::fn → setup::state::fn` (uses)
- `main::fn → setup::sync::fn` (uses)
- `main::fn → setup::sync::syncer::Syncer` (uses)
- `main::fn → tea_demo::runtime::fn` (uses)
- `main::fn → telemetry::Telemetry` (uses)
- `main::args::fn → setup::config::paths::fn` (uses)
- `mcp::fn → board::ids::fn` (uses)
- `mcp::fn → board::journal::Journal` (uses)
- `mcp::fn → board::fn` (uses)
- `mcp::fn → board::schema::fn` (uses)
- `mcp::fn → board::tools::Ctx` (uses)
- `mcp::fn → board::tools::fn` (uses)
- `mcp::fn → core::shared::fn` (uses)
- `mcp::fn → core::side_chats::names::fn` (uses)
- `mcp::fn → core::transcript::thread::fn` (uses)
- `mcp::fn → setup::exe::fn` (uses)
- `music::Music → core::music::Msg` (uses)
- `music::Music → core::music::Out` (uses)
- `music::Music → setup::config::UserConfig` (reads, uses)
- `responsiveness::Run → keys::pane::Pane` (has)
- `responsiveness::Run → telemetry::Trigger` (has)
- `responsiveness::Run → telemetry::Event` (uses)
- `responsiveness::Responsiveness → keys::actions::fn` (uses)
- `responsiveness::Responsiveness → keys::pane::Pane` (uses)
- `responsiveness::Responsiveness → telemetry::Trigger` (uses)
- `responsiveness::Responsiveness → telemetry::Event` (has, uses)
- `runtime::abort::Aborts → core::app::cmd::Cmd` (uses)
- `runtime::abort::Aborts → core::app::task::Task` (uses)
- `runtime::abort::Aborts → core::shared::latest::Ticket` (uses)
- `runtime::abort::fn → core::app::cmd::Cmd` (uses)
- `runtime::abort::fn → core::app::msg::Msg` (uses)
- `runtime::agent_gate::Release → core::app::cmd::Cmd` (has)
- `runtime::agent_gate::AgentGate → agent::Cmd` (uses)
- `runtime::agent_gate::AgentGate → core::app::cmd::Cmd` (has, uses)
- `runtime::agent_gate::fn → agent::Cmd` (uses)
- `runtime::agent_gate::fn → core::app::cmd::Cmd` (uses)
- `runtime::clock::fn → core::shared::At` (uses)
- `runtime::disk_look::fn → atomic::in_place::fn` (uses)
- `runtime::disk_look::fn → atomic::lock::fn` (uses)
- `runtime::disk_look::fn → docs::disk::Look` (reads, uses)
- `runtime::disk_look::fn → docs::disk::Stamp` (uses)
- `runtime::disk_look::fn → docs::disk::Seen` (uses)
- `runtime::disk_look::fn → docs::notes::fn` (uses)
- `runtime::disk_look::fn → docs::structure::fn` (uses)
- `runtime::disk_look::fn → docs::tree::worktree::fn` (uses)
- `runtime::disk_look::fn → repo::fn` (uses)
- `runtime::disk_look::fn → setup::state::fn` (uses)
- `runtime::driver::Driver → agent::Event` (uses)
- `runtime::driver::Driver → core::agent::Msg` (uses)
- `runtime::driver::Driver → core::app::app_config::Config` (reads, uses)
- `runtime::driver::Driver → core::app::chat::fn` (uses)
- `runtime::driver::Driver → core::app::cli::fn` (uses)
- `runtime::driver::Driver → core::app::cmd::Cmd` (has, uses)
- `runtime::driver::Driver → core::app::commands::Commands` (uses)
- `runtime::driver::Driver → core::app::count::fn` (uses)
- `runtime::driver::Driver → core::app::files_apply::fn` (uses)
- `runtime::driver::Driver → core::app::files_state::files_msg::Msg` (uses)
- `runtime::driver::Driver → core::app::find::find_list::fn` (uses)
- `runtime::driver::Driver → core::app::fit::fn` (uses)
- `runtime::driver::Driver → core::app::lsp::fn` (uses)
- `runtime::driver::Driver → core::app::App` (has, reads, uses)
- `runtime::driver::Driver → core::app::msg::Msg` (has, uses)
- `runtime::driver::Driver → core::app::new::fn` (uses)
- `runtime::driver::Driver → core::app::new::Machine` (uses)
- `runtime::driver::Driver → core::app::step::fn` (uses)
- `runtime::driver::Driver → core::app::sub::Sub` (uses)
- `runtime::driver::Driver → core::app::sub::fn` (uses)
- `runtime::driver::Driver → core::app::target::Target` (uses)
- `runtime::driver::Driver → core::app::files_state::tree_msg::Msg` (uses)
- `runtime::driver::Driver → core::background::Background` (reads)
- `runtime::driver::Driver → core::chat_input::composer_msg::Msg` (uses)
- `runtime::driver::Driver → core::chat_input::composer_msg::Out` (uses)
- `runtime::driver::Driver → core::docs::Msg` (uses)
- `runtime::driver::Driver → core::editor::read::Msg` (uses)
- `runtime::driver::Driver → core::editor::Msg` (uses)
- `runtime::driver::Driver → core::shared::At` (has, reads, uses)
- `runtime::driver::Driver → core::terms_io::choice::Msg` (uses)
- `runtime::driver::Driver → core::terms_io::TermCmd` (uses)
- `runtime::driver::Driver → core::terms_io::Msg` (uses)
- `runtime::driver::Driver → core::transcript::Msg` (uses)
- `runtime::driver::Driver → setup::config::agent_env::AgentEnv` (reads)
- `runtime::driver::Driver → setup::config::layers::fn` (uses)
- `runtime::driver::Driver → telemetry::Telemetry` (reads, uses)
- `runtime::driver::Driver → text::decor::Decor` (uses)
- `runtime::driver_screen::Screen → core::app::Focus` (uses)
- `runtime::driver_screen::Screen → core::app::rekey::model::KeyTarget` (uses)
- `runtime::driver_screen::Screen → core::app::rekey::model::FloatButton` (uses)
- `runtime::driver_screen::Screen → core::app::target::Target` (uses)
- `runtime::driver_screen::Screen → docs::tree::View` (uses)
- `runtime::driver_screen::Screen → text::select::Region` (uses)
- `runtime::driver::steps::Terminal → core::app::cmd::Cmd` (uses)
- `runtime::driver::steps::Terminal → core::app::msg::Msg` (uses)
- `runtime::executor::fn → core::app::msg::Msg` (uses)
- `runtime::executor::Executor → agent::Event` (uses)
- `runtime::executor::Executor → agent::AgentHandle` (uses)
- `runtime::executor::Executor → core::app::cmd::Cmd` (uses)
- `runtime::executor::Executor → core::app::msg::Msg` (has, uses)
- `runtime::executor::Executor → core::app::sub::Sub` (uses)
- `runtime::executor::Executor → docs::disk::Look` (uses)
- `runtime::executor::Executor → docs::disk::Seen` (uses)
- `runtime::executor::Executor → telemetry::Telemetry` (uses)
- `runtime::executor::Executor → text::decor::Decor` (uses)
- `runtime::executor::Executor → text::decor::run::fn` (uses)
- `runtime::exit::fn → core::app::cli::fn` (uses)
- `runtime::exit::fn → core::app::cmd::Cmd` (uses)
- `runtime::exit::fn → core::app::cmd::FileOp` (uses)
- `runtime::exit::fn → core::app::info::fn` (uses)
- `runtime::exit::fn → core::app::input::fn` (uses)
- `runtime::exit::fn → core::app::App` (reads, uses)
- `runtime::exit::fn → core::app::msg::Msg` (uses)
- `runtime::exit::fn → core::app::step::fn` (uses)
- `runtime::exit::fn → core::docs::Docs` (reads)
- `runtime::find::file::fn → docs::grep::Snippet` (uses)
- `runtime::find::file::fn → docs::grep::Hit` (uses)
- `runtime::find::file::fn → docs::grep::Ask` (uses)
- `runtime::find::file::fn → docs::notes::fn` (uses)
- `runtime::find::file::fn → docs::search_lines::fn` (uses)
- `runtime::find::fn → atomic::in_place::fn` (uses)
- `runtime::find::fn → docs::grep::Hit` (uses)
- `runtime::find::fn → docs::grep::Ask` (uses)
- `runtime::find::fn → text::code_kinds::CodeKinds` (reads)
- `runtime::find::TextFiles → text::code_kinds::CodeKinds` (has)
- `runtime::find::pages::Kinds → docs::find_rules::FindRules` (has)
- `runtime::find::pages::Page → docs::grep::Hit` (has)
- `runtime::find::pages::Pager → docs::find_member::PathQuery` (has)
- `runtime::find::pages::Pager → docs::grep::Ask` (has, uses)
- `runtime::find::pages::Place → docs::grep::Hit` (has)
- `runtime::find::pages::Look → docs::find_member::fn` (uses)
- `runtime::find::pages::Look → docs::find_member::PathQuery` (has)
- `runtime::find::pages::Look → docs::grep::fn` (uses)
- `runtime::find::pages::Look → docs::grep::Hit` (uses)
- `runtime::find::pages::Look → docs::grep::Ask` (has, reads)
- `runtime::find::pages::Look → docs::tree::scan::fn` (uses)
- `runtime::find::read::Compiled → docs::grep::Ask` (uses)
- `runtime::find::read::fn → docs::grep::fn` (uses)
- `runtime::find::read::fn → docs::grep::Hit` (uses)
- `runtime::find::read::fn → docs::grep::Ask` (uses)
- `runtime::find::read::Readers → docs::grep::Hit` (has, uses)
- `runtime::find::read::Answer → docs::grep::Hit` (has)
- `runtime::find::worker::fn → docs::find_rules::FindRules` (uses)
- `runtime::find::worker::fn → docs::grep::Ask` (uses)
- `runtime::find::worker::fn → docs::grep::DirAsk` (uses)
- `runtime::find::worker::fn → docs::grep::Out` (uses)
- `runtime::find::worker::fn → setup::config::layers::fn` (uses)
- `runtime::find::worker::Settings → setup::config::repo_file::Sources` (has)
- `runtime::find::worker::Job → docs::grep::Ask` (has)
- `runtime::find::worker::Job → docs::grep::DirAsk` (has)
- `runtime::find::worker::Worker → docs::grep::Ask` (uses)
- `runtime::find::worker::Worker → docs::grep::DirAsk` (uses)
- `runtime::find::worker::Worker → docs::grep::Out` (has, uses)
- `runtime::find::worker::State → docs::find_rules::FindRules` (has)
- `runtime::find::worker::State → docs::grep::fn` (uses)
- `runtime::find::worker::State → docs::grep::Out` (uses)
- `runtime::find::worker::State → text::code_kinds::CodeKinds` (reads, uses)
- `runtime::folder_watch::fn → atomic::in_place::fn` (uses)
- `runtime::guard::fn → core::app::cmd::Cmd` (uses)
- `runtime::guard::fn → core::app::msg::Msg` (uses)
- `runtime::guard::Asked → agent::api::ask::fn` (has)
- `runtime::guard::Asked → core::app::cmd::Cmd` (reads, uses)
- `runtime::guard::Asked → core::app::cmd::PasteInto` (has)
- `runtime::guard::Asked → core::app::cmd::Why` (has, uses)
- `runtime::guard::Asked → core::app::cmd::FileOp` (has)
- `runtime::guard::Asked → core::app::cmd::Refusal` (uses)
- `runtime::guard::Asked → core::app::cmd::Own` (has)
- `runtime::guard::Asked → core::app::cmd::setting::Setting` (has)
- `runtime::guard::Asked → core::app::conflicts::Found` (uses)
- `runtime::guard::Asked → core::app::msg::Msg` (uses)
- `runtime::guard::Asked → core::app::new::Saved` (uses)
- `runtime::guard::Asked → core::board_link::cmd::BoardAsk` (uses)
- `runtime::guard::Asked → core::board_link::cmd::Again` (has)
- `runtime::guard::Asked → core::board_link::BoardNews` (uses)
- `runtime::guard::Asked → core::docs::large::LargeCmd` (has)
- `runtime::guard::Asked → core::shared::latest::Ticket` (has)
- `runtime::guard::Asked → docs::disk::StructureNow` (uses)
- `runtime::guard::Asked → docs::disk::Opened` (uses)
- `runtime::guard::Asked → docs::tree::base::BaseSaid` (uses)
- `runtime::guard::Asked → docs::tree::base::AtBase` (uses)
- `runtime::guard::Asked → docs::tree::base::Ask` (has)
- `runtime::guard::Asked → docs::tree::scan::Scan` (has)
- `runtime::guard::Asked → docs::tree::scan::Scanned` (uses)
- `runtime::guard::Asked → setup::state::State` (uses)
- `runtime::lane::fn → core::app::cmd::Cmd` (uses)
- `runtime::lane::fn → core::app::cmd::Own` (uses)
- `runtime::lane::State → core::app::cmd::Cmd` (has)
- `runtime::lane::Shared → core::app::cmd::Cmd` (uses)
- `runtime::lane::Lane → core::app::cmd::Cmd` (uses)
- `runtime::large_save::fn → atomic::in_place::fn` (uses)
- `runtime::large_save::fn → atomic::lock::fn` (uses)
- `runtime::large_save::fn → core::app::writes::base::BaseHash` (uses)
- `runtime::large_save::fn → core::docs::large::draft::Saved` (uses)
- `runtime::large_save::fn → core::docs::large::draft::Written` (uses)
- `runtime::large_save::fn → core::docs::large::draft::Waiting` (uses)
- `runtime::large_save::fn → core::docs::large::draft::Sized` (uses)
- `runtime::large_save::fn → core::docs::large::draft::Base` (uses)
- `runtime::large_save::fn → core::docs::large::draft::Draft` (uses)
- `runtime::line_scan::fn → text::windows::index::LineIndex` (uses)
- `runtime::link_resolve::fn → atomic::in_place::fn` (uses)
- `runtime::link_resolve::fn → docs::link_find::Opening` (uses)
- `runtime::link_resolve::fn → docs::link_find::Bases` (reads, uses)
- `runtime::link_resolve::fn → docs::link_find::fn` (uses)
- `runtime::link_resolve::fn → text::link_ref::Target` (uses)
- `runtime::link_resolve::fn → text::link_ref::Found` (uses)
- `runtime::link_resolve::fn → text::link_ref::fn` (uses)
- `runtime::lsp_client::Server → lsp::client::Cmd` (has, uses)
- `runtime::lsp_client::fn → lsp::client::Start` (uses)
- `runtime::lsp_client::fn → lsp::client::Event` (uses)
- `runtime::lsp_client::fn → lsp::session::fn` (uses)
- `runtime::lsp_servers::Servers → core::app::msg::Msg` (has, uses)
- `runtime::lsp_servers::Servers → core::app::sub::Sub` (uses)
- `runtime::lsp_servers::Servers → core::lsp::msgs::News` (uses)
- `runtime::lsp_servers::Servers → core::lsp::Key` (reads)
- `runtime::lsp_servers::Servers → core::lsp::Run` (has, reads, uses)
- `runtime::lsp_servers::Servers → core::lsp::Wanted` (reads, uses)
- `runtime::lsp_servers::Servers → lsp::client::Start` (uses)
- `runtime::lsp_servers::Servers → lsp::client::Cmd` (uses)
- `runtime::lsp_servers::fn → core::app::msg::Msg` (uses)
- `runtime::lsp_servers::fn → core::lsp::msgs::LspCmd` (uses)
- `runtime::lsp_servers::fn → core::lsp::msgs::News` (uses)
- `runtime::lsp_servers::fn → core::lsp::msgs::Looked` (uses)
- `runtime::lsp_servers::fn → lsp::detect::fn` (uses)
- `runtime::lsp_servers::fn → lsp::entry::Language` (uses)
- `runtime::lsp_servers::fn → setup::config::agent_env::fn` (uses)
- `runtime::lsp_servers::fn → setup::config::lsp_choice::fn` (uses)
- `runtime::fn → core::app::new::Machine` (uses)
- `runtime::fn → setup::doctor::upgrade::fn` (uses)
- `runtime::fn → text::editor::date::DateFormat` (uses)
- `runtime::perform::Context → text::clipboard::fn` (uses)
- `runtime::perform::Context → text::decor::Decor` (has)
- `runtime::perform::Context → text::windows::fn` (uses)
- `runtime::perform::fn → agent::api::Api` (uses)
- `runtime::perform::fn → agent::api::fn` (uses)
- `runtime::perform::fn → core::app::cmd::Cmd` (uses)
- `runtime::perform::fn → core::app::cmd::PasteInto` (uses)
- `runtime::perform::fn → core::app::cmd::FileOp` (uses)
- `runtime::perform::fn → core::app::cmd::Own` (uses)
- `runtime::perform::fn → core::app::cmd::setting::Setting` (uses)
- `runtime::perform::fn → core::app::msg::Msg` (uses)
- `runtime::perform::fn → core::app::msg::KeysNow` (uses)
- `runtime::perform::fn → core::app::new::Saved` (uses)
- `runtime::perform::fn → core::syntax_ask::SyntaxMsg` (uses)
- `runtime::perform::fn → docs::delta::fn` (uses)
- `runtime::perform::fn → docs::disk::fn` (uses)
- `runtime::perform::fn → docs::notes::fn` (uses)
- `runtime::perform::fn → docs::notes::sums::fn` (uses)
- `runtime::perform::fn → docs::tree::scan::fn` (uses)
- `runtime::perform::fn → procs::fn` (uses)
- `runtime::perform::fn → setup::config::file_choice::fn` (uses)
- `runtime::perform::fn → setup::config::keys_write::fn` (uses)
- `runtime::perform::fn → setup::config::layers::fn` (uses)
- `runtime::perform::fn → setup::config::UserConfig` (uses)
- `runtime::perform::fn → setup::config::repo_file::Sources` (uses)
- `runtime::perform::fn → setup::fonts::catalog::fn` (uses)
- `runtime::perform::fn → setup::fonts::fn` (uses)
- `runtime::perform::fn → setup::fonts::recipe::Recipes` (uses)
- `runtime::perform::fn → setup::fonts::recipe::fn` (uses)
- `runtime::perform::fn → setup::fonts::recipe::System` (uses)
- `runtime::perform::fn → setup::logs::fn` (uses)
- `runtime::perform::fn → setup::logs::Logs` (uses)
- `runtime::perform::fn → setup::state::State` (uses)
- `runtime::perform::fn → setup::state::fn` (uses)
- `runtime::perform::fn → text::clipboard::fn` (uses)
- `runtime::perform::fn → text::shared::fn` (uses)
- `runtime::perform_backup::fn → atomic::in_place::fn` (uses)
- `runtime::perform_backup::fn → atomic::lock::fn` (uses)
- `runtime::perform_backup::fn → core::app::cmd::FileOp` (uses)
- `runtime::perform_backup::fn → core::app::cmd::Refusal` (uses)
- `runtime::perform_backup::fn → core::app::conflicts::Side` (uses)
- `runtime::perform_backup::fn → core::app::conflicts::Version` (uses)
- `runtime::perform_backup::fn → core::app::conflicts::Versions` (uses)
- `runtime::perform_backup::fn → core::app::conflicts::Found` (uses)
- `runtime::perform_backup::fn → core::app::conflicts::Reconcile` (uses)
- `runtime::perform_backup::fn → core::app::msg::Msg` (uses)
- `runtime::perform_backup::fn → core::app::writes::base::BaseHash` (uses)
- `runtime::perform_backup::fn → text::windows::fn` (uses)
- `runtime::perform_board::fn → board::events::How` (uses)
- `runtime::perform_board::fn → board::journal::Journal` (uses)
- `runtime::perform_board::fn → core::board_link::cmd::BoardAsk` (uses)
- `runtime::perform_board::fn → core::board_link::BoardNews` (uses)
- `runtime::perform_files::fn → atomic::in_place::fn` (uses)
- `runtime::perform_files::fn → core::app::cmd::Why` (uses)
- `runtime::perform_files::fn → core::app::cmd::FileOp` (uses)
- `runtime::perform_files::fn → core::app::cmd::Refusal` (uses)
- `runtime::perform_files::fn → core::app::cmd::wrap::Wrap` (uses)
- `runtime::perform_files::fn → core::app::cmd::wrap::Visible` (uses)
- `runtime::perform_files::fn → core::app::files_state::new::fn` (uses)
- `runtime::perform_files::fn → core::app::fit::fn` (uses)
- `runtime::perform_files::fn → core::app::link_open::LinkAsk` (reads, uses)
- `runtime::perform_files::fn → core::app::msg::Msg` (uses)
- `runtime::perform_files::fn → core::app::work::Diffed` (uses)
- `runtime::perform_files::fn → core::app::writes::base::BaseHash` (uses)
- `runtime::perform_files::fn → core::shared::latest::Ticket` (uses)
- `runtime::perform_files::fn → docs::delta::fn` (uses)
- `runtime::perform_files::fn → docs::disk::fn` (uses)
- `runtime::perform_files::fn → docs::disk::Source` (uses)
- `runtime::perform_files::fn → docs::link_find::Opening` (uses)
- `runtime::perform_files::fn → docs::link_find::Bases` (uses)
- `runtime::perform_files::fn → docs::notes::Store` (uses)
- `runtime::perform_files::fn → docs::notes::fn` (uses)
- `runtime::perform_files::fn → text::code::fn` (uses)
- `runtime::perform_files::fn → text::decor::delta::DiffAsk` (reads, uses)
- `runtime::perform_files::fn → text::decor::delta::Diff` (uses)
- `runtime::perform_files::fn → text::decor::fill::fn` (uses)
- `runtime::perform_files::fn → text::decor::run::fn` (uses)
- `runtime::perform_files::fn → text::markdown::kept::Kept` (uses)
- `runtime::perform_files::fn → text::markdown::fn` (uses)
- `runtime::perform_files::fn → text::shared::Shared` (uses)
- `runtime::perform_forks::fn → board::ids::fn` (uses)
- `runtime::perform_forks::fn → core::app::forks::io::ForkAsk` (uses)
- `runtime::perform_forks::fn → core::app::forks::io::Told` (uses)
- `runtime::perform_forks::fn → core::app::msg::Msg` (uses)
- `runtime::perform_forks::fn → core::codex_trust::Ask` (uses)
- `runtime::perform_forks::fn → setup::answers::fn` (uses)
- `runtime::perform_forks::fn → setup::answers::Answers` (uses)
- `runtime::perform_forks::fn → setup::codex_trust::fn` (uses)
- `runtime::perform_forks::fn → setup::fonts::recipe::fn` (uses)
- `runtime::pointer::Mouse → core::app::msg::Msg` (uses)
- `runtime::pointer::Mouse → core::app::target::Target` (has, uses)
- `runtime::pointer::Mouse → core::app::target::Under` (uses)
- `runtime::pointer::Mouse → core::app::target::Pointed` (uses)
- `runtime::pointer::fn → core::app::msg::Msg` (uses)
- `runtime::pointer::fn → core::app::target::Target` (uses)
- `runtime::pointer::fn → text::select::Selection` (reads, uses)
- `runtime::range_read::fn → core::docs::large::Stamp` (reads, uses)
- `runtime::range_read::fn → core::docs::large::Check` (reads, uses)
- `runtime::range_read::fn → core::docs::large::Failure` (uses)
- `runtime::range_read::fn → core::docs::large::LargeCmd` (uses)
- `runtime::range_read::fn → core::docs::large::LargeMsg` (uses)
- `runtime::range_scan::fn → core::docs::large::Stamp` (reads, uses)
- `runtime::range_scan::fn → core::docs::large::Scan` (reads, uses)
- `runtime::range_scan::fn → core::docs::large::Failure` (uses)
- `runtime::range_scan::fn → text::windows::index::LineIndex` (reads, uses)
- `runtime::range_scan::Going → core::docs::large::Stamp` (uses)
- `runtime::range_scan::Going → core::docs::large::Scan` (uses)
- `runtime::range_scan::Going → text::windows::index::LineIndex` (has, reads)
- `runtime::range_scan::Found → core::docs::large::Scan` (has)
- `runtime::services::Services → agent::fn` (uses)
- `runtime::services::Services → agent::Event` (uses)
- `runtime::services::Services → agent::AgentHandle` (has, uses)
- `runtime::services::Services → core::app::cmd::Cmd` (uses)
- `runtime::services::Services → core::app::cmd::FindCmd` (uses)
- `runtime::services::Services → core::app::msg::Msg` (has, uses)
- `runtime::services::Services → core::app::sub::Sub` (uses)
- `runtime::services::Services → core::lsp::msgs::LspCmd` (uses)
- `runtime::services::Services → core::terms_io::TermCmd` (uses)
- `runtime::services::Services → music::Player` (has, reads, uses)
- `runtime::services::Services → session::Resume` (uses)
- `runtime::services::Services → session::Sessions` (has, reads, uses)
- `runtime::services::Services → session::shells::fn` (uses)
- `runtime::services::Services → telemetry::Telemetry` (has, reads)
- `runtime::sources::fn → core::app::msg::Msg` (uses)
- `runtime::sources::fn → core::board_link::BoardWatch` (uses)
- `runtime::sources::fn → docs::disk::Look` (uses)
- `runtime::sources::fn → docs::disk::Seen` (uses)
- `runtime::sources::fn → docs::tree::scan::Scan` (uses)
- `runtime::sources::fn → docs::tree::scan::Scanned` (uses)
- `runtime::sources::fn → procs::fn` (uses)
- `runtime::sources::PtySubs → core::app::sub::Sub` (uses)
- `runtime::sources::Sources → core::app::cmd::Cmd` (uses)
- `runtime::sources::Sources → core::app::msg::Msg` (has, uses)
- `runtime::sources::Sources → core::app::sub::Sub` (uses)
- `runtime::sources::Sources → core::board_link::BoardWatch` (has)
- `runtime::sources::Sources → docs::disk::Look` (has, uses)
- `runtime::sources::Sources → docs::disk::Seen` (has, uses)
- `runtime::sources::Sources → docs::tree::scan::Scan` (has, uses)
- `runtime::sources::BoardEye → board::beats::Beat` (uses)
- `runtime::sources::BoardEye → board::journal::Journal` (uses)
- `runtime::sources::BoardEye → board::fn` (uses)
- `runtime::sources::BoardEye → core::app::msg::Msg` (uses)
- `runtime::sources::BoardEye → core::board_link::BoardWatch` (reads, uses)
- `runtime::syntax_load::fn → setup::config::paths::fn` (uses)
- `runtime::syntax_load::fn → text::highlight::Config` (uses)
- `runtime::syntax_load::fn → text::syntaxes::Engine` (uses)
- `runtime::syntax_load::fn → text::syntaxes::fn` (uses)
- `runtime::syntax_load::Loader → text::highlight::Config` (has, uses)
- `runtime::syntax_load::Loader → text::syntaxes::Syntaxes` (has, reads, uses)
- `runtime::syntax_watch::fn → core::app::msg::Msg` (uses)
- `runtime::tab_whose::fn → core::app::msg::Msg` (uses)
- `runtime::tab_whose::fn → core::app::version::fn` (uses)
- `runtime::tab_whose::fn → core::shared::latest::Ticket` (uses)
- `runtime::tab_whose::fn → core::tabs::whose::Facts` (uses)
- `runtime::tab_whose::fn → core::tabs::whose::Nested` (uses)
- `runtime::tab_whose::fn → core::tabs::whose::Files` (reads, uses)
- `runtime::terminal::fn → core::app::cli::fn` (uses)
- `runtime::terminal::fn → core::app::cmd::Cmd` (uses)
- `runtime::terminal::fn → core::app::commands::Commands` (uses)
- `runtime::terminal::fn → core::app::App` (reads, uses)
- `runtime::terminal::fn → core::app::msg::Msg` (uses)
- `runtime::terminal::fn → core::app::step::fn` (uses)
- `runtime::terminal::fn → core::app::sub::fn` (uses)
- `runtime::terminal::fn → core::app::wake::fn` (uses)
- `runtime::terminal::fn → core::shared::At` (uses)
- `runtime::terminal::caret::fn → core::ui::caret::Caret` (reads, uses)
- `runtime::terminal::effects::fn → core::app::cmd::Cmd` (uses)
- `runtime::terminal::effects::fn → text::clipboard::fn` (uses)
- `runtime::terminal::frame::Screen → core::app::App` (uses)
- `runtime::terminal::frame::fn → core::app::count::fn` (uses)
- `runtime::terminal::frame::fn → core::app::fit::fn` (uses)
- `runtime::terminal::frame::fn → core::app::App` (reads, uses)
- `runtime::terminal::frame::fn → core::app::msg::Msg` (uses)
- `runtime::terminal::frame::Writes → core::app::msg::Msg` (uses)
- `runtime::terminal::modes::fn → core::app::App` (uses)
- `runtime::terminal::modes::fn → core::ui::caret::Caret` (uses)
- `runtime::terminal::modes::fn → core::ui::caret::fn` (uses)
- `runtime::terminal::start::fn → atomic::lock::fn` (uses)
- `runtime::terminal::start::fn → core::app::app_config::Config` (reads)
- `runtime::terminal::start::fn → core::app::cmd::Cmd` (uses)
- `runtime::terminal::start::fn → core::app::App` (reads, uses)
- `runtime::terminal::start::fn → core::app::msg::Msg` (uses)
- `runtime::terminal::start::fn → core::app::music::fn` (uses)
- `runtime::terminal::start::fn → core::app::step::fn` (uses)
- `runtime::terminal::start::fn → core::app::tips::fn` (uses)
- `runtime::terminal::start::fn → core::music::Msg` (uses)
- `runtime::terminal::start::fn → core::tips::Msg` (uses)
- `runtime::terminal::start::fn → music::Output` (uses)
- `runtime::terminal::start::Start → core::app::cmd::Cmd` (has)
- `runtime::terminal::start::Start → music::Output` (has)
- `runtime::terminal::start::Start → setup::sync::syncer::Syncer` (has)
- `runtime::terminal::start::Start → telemetry::Telemetry` (has)
- `runtime::tree_git::fn → atomic::in_place::fn` (uses)
- `runtime::tree_git::fn → docs::tree::listing::Made` (uses)
- `runtime::tree_git::fn → docs::tree::scan::Scan` (uses)
- `runtime::tree_git::fn → docs::tree::scan::Want` (uses)
- `runtime::tree_git::fn → docs::tree::scan::Scanned` (uses)
- `runtime::tree_git::fn → docs::tree::scan::fn` (uses)
- `runtime::tree_git::fn → docs::tree::worktree::ChangeKind` (uses)
- `runtime::tree_git::fn → docs::tree::worktree::Change` (uses)
- `runtime::tree_git_base::fn → docs::tree::base::Found` (uses)
- `runtime::tree_git_base::fn → docs::tree::base::fn` (uses)
- `runtime::tree_git_base::fn → docs::tree::base::Ask` (uses)
- `runtime::tree_git_base::fn → docs::tree::base::Answer` (uses)
- `runtime::tree_git_read::fn → docs::tree::base::Found` (uses)
- `runtime::tree_git_read::fn → docs::tree::base::fn` (uses)
- `runtime::tree_git_read::fn → docs::tree::base::Rev` (uses)
- `runtime::tree_git_read::fn → docs::tree::base::BaseSaid` (uses)
- `runtime::tree_git_read::fn → docs::tree::base::AtBase` (uses)
- `runtime::tree_git_read::fn → docs::tree::worktree::fn` (uses)
- `runtime::tree_git_read::fn → repo::fn` (uses)
- `runtime::tree_git_read::fn → setup::sync::git::fn` (uses)
- `runtime::tree_git_submodule::fn → docs::tree::worktree::Change` (uses)
- `runtime::tree_walk::Walk → atomic::in_place::fn` (uses)
- `runtime::tree_walk::Walk → docs::tree::scan::Scan` (reads, uses)
- `runtime::tree_walk::Walk → docs::tree::scan::Want` (uses)
- `runtime::tree_walk::Walk → docs::tree::scan::fn` (uses)
- `runtime::tree_watch::fn → core::app::msg::Msg` (uses)
- `runtime::tree_watch::fn → docs::tree::scan::Scan` (reads, uses)
- `runtime::tree_watch::fn → docs::tree::scan::Want` (uses)
- `runtime::tree_watch::fn → docs::tree::scan::fn` (uses)
- `runtime::tree_watch::Known → core::app::msg::Msg` (uses)
- `runtime::tree_watch::Known → docs::tree::scan::Scan` (has, reads)
- `runtime::tree_watch::Known → docs::tree::scan::Want` (uses)
- `runtime::tree_watch::Known → docs::tree::scan::Scanned` (uses)
- `runtime::tree_watch::Known → docs::tree::scan::fn` (uses)
- `runtime::tree_watching::Watching → core::app::msg::Msg` (uses)
- `runtime::uncovered::fn → docs::disk::fn` (uses)
- `runtime::uncovered::fn → docs::tree::scan::fn` (uses)
- `runtime::uncovered::fn → repo::fn` (uses)
- `runtime::uncovered::fn → text::highlight::fn` (uses)
- `runtime::write_locked::fn → atomic::in_place::fn` (uses)
- `runtime::writer::Queue → core::app::cmd::Cmd` (has)
- `runtime::writer::fn → core::app::cmd::Cmd` (uses)
- `runtime::writer::fn → core::app::msg::Msg` (uses)
- `runtime::writer::Shared → core::app::cmd::Cmd` (uses)
- `runtime::writer::Shared → core::app::msg::Msg` (has, uses)
- `runtime::writer::Writer → core::app::cmd::Cmd` (uses)
- `runtime::writer::Writer → core::app::msg::Msg` (uses)
- `session::fn → core::shared::fn` (uses)
- `session::Sessions → text::shell::fn` (uses)
- `session::pty::fn → mcp::fn` (uses)
- `session::pty::fn → setup::exe::fn` (uses)
- `session::shells::fn → core::shared::fn` (uses)
- `setup::answers::fn → atomic::fn` (uses)
- `setup::answers::Answers → atomic::lock::fn` (uses)
- `setup::codex_trust::fn → session::codex_hooks::fn` (uses)
- `setup::config::agent_env::fn → repo::Limits` (uses)
- `setup::config::agent_env::fn → repo::fn` (uses)
- `setup::config::change::fn → atomic::lock::fn` (uses)
- `setup::config::keys_write::fn → keys::KeySpec` (uses)
- `setup::config::keys_write::fn → keys::pane::Pane` (uses)
- `setup::config::keys_write::fn → keys::seq::KeySeq` (uses)
- `setup::config::layers::fn → atomic::lock::fn` (uses)
- `setup::config::lsp_choice::fn → lsp::choice::Choice` (uses)
- `setup::config::lsp_choice::fn → lsp::choice::fn` (uses)
- `setup::config::lsp_choice::fn → lsp::entry::Entry` (reads, uses)
- `setup::config::lsp_choice::fn → lsp::entry::Language` (uses)
- `setup::config::lsp_write::fn → lsp::entry::Entry` (reads, uses)
- `setup::config::UserConfig → atomic::lock::fn` (uses)
- `setup::config::UserConfig → docs::find_rules::FindConfig` (has)
- `setup::config::UserConfig → keys::Keymap` (uses)
- `setup::config::UserConfig → lsp::entry::Entry` (has)
- `setup::config::UserConfig → text::highlight::Config` (has)
- `setup::config::move_old::fn → atomic::lock::fn` (uses)
- `setup::config::parts::fn → docs::find_rules::fn` (uses)
- `setup::config::parts::fn → lsp::entry::fn` (uses)
- `setup::config::paths::fn → atomic::lock::fn` (uses)
- `setup::config::profile::Profile → session::Command` (uses)
- `setup::config::settings_read::fn → atomic::lock::fn` (uses)
- `setup::doctor::agent_checks::fn → agent::Cmd` (uses)
- `setup::doctor::agent_checks::fn → agent::Event` (uses)
- `setup::doctor::agent_checks::fn → keys::pane::Pane` (uses)
- `setup::doctor::checks::fn → docs::structure::fn` (uses)
- `setup::doctor::checks::fn → docs::structure::Structure` (uses)
- `setup::doctor::checks::fn → lsp::programs::System` (uses)
- `setup::doctor::checks::fn → music::fn` (uses)
- `setup::doctor::checks::fn → repo::fn` (uses)
- `setup::doctor::checks::fn → runtime::syntax_load::fn` (uses)
- `setup::doctor::fix::Problem → docs::structure::check::Issue` (has)
- `setup::doctor::fix::fn → agent::Cmd` (uses)
- `setup::doctor::fix::fn → agent::Event` (uses)
- `setup::doctor::fix::fn → atomic::fn` (uses)
- `setup::doctor::fix::fn → docs::delta::fn` (uses)
- `setup::doctor::fix::fn → docs::structure::check::fn` (uses)
- `setup::doctor::fix::fn → docs::structure::fn` (uses)
- `setup::doctor::fix::fn → docs::structure::Structure` (uses)
- `setup::doctor::fonts::fn → keys::pane::Pane` (uses)
- `setup::doctor::lsp::Place → lsp::detect::fn` (uses)
- `setup::doctor::lsp::Place → lsp::entry::Language` (uses)
- `setup::doctor::lsp::Found → lsp::choice::Choice` (has)
- `setup::doctor::lsp::Found → lsp::entry::Language` (has)
- `setup::doctor::lsp::fn → lsp::choice::Choice` (uses)
- `setup::doctor::lsp::fn → lsp::entry::Language` (reads, uses)
- `setup::doctor::lsp::fn → lsp::entry::fn` (uses)
- `setup::doctor::lsp::fn → lsp::programs::Server` (uses)
- `setup::doctor::lsp::fn → lsp::programs::Programs` (uses)
- `setup::doctor::project::fn → docs::structure::fn` (uses)
- `setup::doctor::project::fn → lsp::programs::System` (uses)
- `setup::doctor::project::fn → repo::fn` (uses)
- `setup::doctor::release::fn → core::version::fn` (uses)
- `setup::doctor::setup::fn → repo::fn` (uses)
- `setup::doctor::upgrade::fn → repo::fn` (uses)
- `setup::logs::Logs → text::loglet::Loglet` (uses)
- `setup::logs::Logs → text::shared::Shared` (uses)
- `setup::logs::DocLog → text::loglet::Loglet` (has)
- `setup::logs::DocLog → text::shared::Shared` (has)
- `setup::sync::git::fn → atomic::lock::fn` (uses)
- `setup::sync::killed::fn → atomic::fn` (uses)
- `setup::sync::land::fn → atomic::in_place::fn` (uses)
- `setup::sync::land::fn → atomic::fn` (uses)
- `setup::sync::land::Change → atomic::in_place::fn` (uses)
- `setup::sync::mirror::fn → atomic::in_place::fn` (uses)
- `setup::sync::mirror::fn → atomic::lock::fn` (uses)
- `setup::sync::fn → atomic::fn` (uses)
- `setup::sync::stage::fn → atomic::lock::fn` (uses)
- `setup::sync::stage::Stage → atomic::fn` (uses)
- `setup::sync::syncer::Worker → atomic::lock::fn` (uses)
- `telemetry::Event → keys::pane::Pane` (has)
- `telemetry::Telemetry → setup::config::paths::fn` (uses)
- `text::clipboard::fn → setup::config::paths::fn` (uses)
- `text::code::fn → core::ui::theme::Theme` (uses)
- `text::decor::fn → core::ui::memo::fn` (uses)
- `text::decor::fill::fn → core::ui::memo::fn` (uses)
- `text::decor::last::fn → core::ui::memo::fn` (uses)
- `text::decor::text::fn → core::ui::memo::fn` (uses)
- `text::highlight::Kind → core::ui::theme::Theme` (reads, uses)
- `text::ink::Hue → core::ui::theme::Theme` (reads, uses)
- `text::ink::Hue → core::ui::theme::fn` (uses)
- `text::ink::Hue → docs::delta::fn` (uses)
- `text::ink::Ink → core::ui::theme::Theme` (uses)
- `text::ink::Row → core::ui::theme::Theme` (uses)
- `text::markdown::change::fn → core::ui::memo::Fast` (uses)
- `text::markdown::fence::Fence → core::ui::memo::fn` (uses)
- `text::markdown::kept::Kept → core::ui::memo::fn` (uses)
- `text::markdown::kept::Kept → docs::notes::fn` (uses)
- `text::markdown::kept::tags::BlockTags → docs::notes::fn` (uses)
- `text::markdown::Rendered → core::ui::ink::fn` (uses)
- `text::markdown::Rendered → core::ui::theme::Theme` (uses)
- `text::markdown::themed::fn → core::ui::ink::fn` (uses)
- `text::markdown::themed::fn → core::ui::theme::Theme` (uses)

### `graph_core_cross_edges`

- `core::agent::view::fn → core::app::chat_view::ChatView` (uses)
- `core::agent::view::fn → core::app::chat_view::msg::Msg` (uses)
- `core::agent::view::fn → core::app::chat_view::msg::Out` (uses)
- `core::agent::view::fn → core::transcript::threads::Threads` (uses)
- `core::agent::view::fn → core::transcript::Msg` (uses)
- `core::agent::view::fn → core::transcript::Out` (uses)
- `core::agent::view::fn → core::transcript::fn` (uses)
- `core::agent::Agent → core::app::chat_pane::ChatPane` (has, uses)
- `core::agent::Agent → core::app::chat_pane::Msg` (uses)
- `core::agent::Agent → core::app::chat_pane::Out` (uses)
- `core::agent::Agent → core::app::chat_view::ChatView` (has, uses)
- `core::agent::Agent → core::app::link::AgentLink` (has, reads, uses)
- `core::agent::Agent → core::app::link::Msg` (uses)
- `core::agent::Agent → core::app::link::Out` (uses)
- `core::agent::Agent → core::board_link::msg::Msg` (uses)
- `core::agent::Agent → core::board_link::msg::Out` (uses)
- `core::agent::Agent → core::board_link::fn` (uses)
- `core::agent::Agent → core::board_link::BoardLink` (has, uses)
- `core::agent::Agent → core::chat_input::composer_msg::Msg` (uses)
- `core::agent::Agent → core::hold::fn` (uses)
- `core::agent::Agent → core::hold::Hold` (has, uses)
- `core::agent::Agent → core::hold::Msg` (uses)
- `core::agent::Agent → core::hold::Out` (uses)
- `core::agent::Agent → core::images::fn` (uses)
- `core::agent::Agent → core::images::Out` (uses)
- `core::agent::Agent → core::jobs::Jobs` (has, uses)
- `core::agent::Agent → core::jobs::Out` (uses)
- `core::agent::Agent → core::names::Names` (has, uses)
- `core::agent::Agent → core::side_chats::names::fn` (uses)
- `core::agent::Agent → core::side_chats::fn` (uses)
- `core::agent::Agent → core::side_chats::SideChats` (has, uses)
- `core::agent::Agent → core::side_chats::Out` (uses)
- `core::agent::Agent → core::terms_io::terminals::Terminals` (has, reads, uses)
- `core::agent::Agent → core::terms_io::fn` (uses)
- `core::agent::Agent → core::titles::Titles` (has, uses)
- `core::agent::Agent → core::transcript::thread::fn` (uses)
- `core::agent::Agent → core::transcript::threads::Threads` (has, uses)
- `core::agent::Agent → core::transcript::Out` (uses)
- `core::agent::Agent → core::transcript::fn` (uses)
- `core::agent::Msg → core::app::chat_pane::Msg` (has)
- `core::agent::Msg → core::app::chat_view::msg::Msg` (has)
- `core::agent::Msg → core::app::link::Msg` (has)
- `core::agent::Msg → core::board_link::msg::Msg` (has)
- `core::agent::Msg → core::chat_input::composer_msg::Msg` (has)
- `core::agent::Msg → core::chat_input::window::Msg` (has)
- `core::agent::Msg → core::chat_input::Msg` (has)
- `core::agent::Msg → core::hold::Msg` (has)
- `core::agent::Msg → core::jobs::Msg` (has)
- `core::agent::Msg → core::names::Msg` (has)
- `core::agent::Msg → core::side_chats::Msg` (has)
- `core::agent::Msg → core::terms_io::choice::Msg` (has)
- `core::agent::Msg → core::terms_io::Msg` (has)
- `core::agent::Msg → core::titles::Msg` (has)
- `core::agent::Msg → core::transcript::Msg` (has)
- `core::agent::Out → core::app::chat_view::msg::Out` (has)
- `core::agent::Out → core::app::cmd::Cmd` (has)
- `core::agent::Out → core::board_link::msg::Out` (has)
- `core::agent::Out → core::chat_input::composer_msg::Out` (has)
- `core::agent::Out → core::chat_input::window::Out` (has)
- `core::agent::Out → core::chat_input::Out` (has)
- `core::agent::Out → core::jobs::Out` (has)
- `core::agent::Out → core::names::Out` (has)
- `core::agent::Out → core::side_chats::Out` (has)
- `core::agent::Out → core::terms_io::choice::Out` (has)
- `core::agent::Out → core::terms_io::Out` (has)
- `core::agent::Out → core::titles::Out` (has)
- `core::agent::Out → core::transcript::Out` (has)
- `core::agent::fn → core::app::cmd::Cmd` (uses)
- `core::agent::fn → core::terms_io::choice::Out` (uses)
- `core::agent::fn → core::terms_io::Out` (uses)
- `core::agent::fn → core::transcript::thread::fn` (uses)
- `core::app::after::fn → core::agent::Agent` (reads)
- `core::app::after::fn → core::docs::Docs` (reads)
- `core::app::after::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::after::fn → core::transcript::lay::after::fn` (uses)
- `core::app::at_keys::fn → core::agent::Msg` (uses)
- `core::app::at_keys::fn → core::chat_input::composer_msg::Msg` (uses)
- `core::app::at_keys::fn → core::chat_input::composer_msg::Out` (uses)
- `core::app::at_keys::fn → core::docs::Docs` (reads)
- `core::app::attention::fn → core::agent::Agent` (reads)
- `core::app::attention::fn → core::agent::Msg` (uses)
- `core::app::attention::fn → core::attention::Attention` (reads)
- `core::app::attention::fn → core::attention::Msg` (uses)
- `core::app::attention::fn → core::attention::Out` (uses)
- `core::app::attention::fn → core::docs::Docs` (reads)
- `core::app::attention::fn → core::editor::kinds::Mode` (uses)
- `core::app::attention::fn → core::music::Msg` (uses)
- `core::app::attention::fn → core::picker::ThemePicker` (reads)
- `core::app::attention::fn → core::terms_io::Msg` (uses)
- `core::app::attention::fn → core::transcript::thread::fn` (uses)
- `core::app::background::fn → core::agent::Agent` (reads)
- `core::app::background::fn → core::agent::Msg` (uses)
- `core::app::background::fn → core::background::Bg` (uses)
- `core::app::background::fn → core::background::Background` (reads)
- `core::app::background::fn → core::background::Msg` (uses)
- `core::app::background::fn → core::background::Out` (uses)
- `core::app::background::fn → core::transcript::thread::fn` (uses)
- `core::app::background::fn → core::transcript::thread::Thread` (reads, uses)
- `core::app::background::fn → core::transcript::Msg` (uses)
- `core::app::base_pick::fn → core::base_pick::Label` (uses)
- `core::app::base_pick::fn → core::base_pick::Msg` (uses)
- `core::app::base_pick::fn → core::base_pick::Out` (uses)
- `core::app::base_pick::fn → core::docs::Docs` (reads)
- `core::app::base_pick::fn → core::docs::Msg` (uses)
- `core::app::board::fn → core::agent::Agent` (reads)
- `core::app::board::fn → core::agent::Msg` (uses)
- `core::app::board::fn → core::agent::Out` (uses)
- `core::app::board::fn → core::board_link::msg::Msg` (uses)
- `core::app::board::fn → core::board_link::msg::Session` (uses)
- `core::app::board::fn → core::board_link::msg::Out` (uses)
- `core::app::board::fn → core::board_link::BoardWatch` (uses)
- `core::app::board_deliver::fn → core::agent::Agent` (reads)
- `core::app::board_deliver::fn → core::agent::Msg` (uses)
- `core::app::board_deliver::fn → core::attention::Msg` (uses)
- `core::app::board_deliver::fn → core::docs::Docs` (reads)
- `core::app::board_deliver::fn → core::side_chats::names::fn` (uses)
- `core::app::board_deliver::fn → core::terms_io::Msg` (uses)
- `core::app::board_deliver::fn → core::transcript::Msg` (uses)
- `core::app::branch::fn → core::docs::Docs` (reads)
- `core::app::branch::fn → core::editor::kinds::Mode` (uses)
- `core::app::branch::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::branch::fn → core::picker::ThemePicker` (reads)
- `core::app::chat::fn → core::agent::Agent` (reads)
- `core::app::chat::fn → core::agent::Msg` (uses)
- `core::app::chat::fn → core::agent::Out` (uses)
- `core::app::chat::fn → core::board_link::msg::Msg` (uses)
- `core::app::chat::fn → core::chat_input::composer::Question` (reads, uses)
- `core::app::chat::fn → core::chat_input::composer_msg::Msg` (uses)
- `core::app::chat::fn → core::chat_input::composer_msg::Out` (uses)
- `core::app::chat::fn → core::docs::Docs` (reads)
- `core::app::chat::fn → core::docs::Msg` (uses)
- `core::app::chat::fn → core::editor::kinds::Mode` (uses)
- `core::app::chat::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::chat::fn → core::editor::Msg` (uses)
- `core::app::chat::fn → core::picker::Msg` (uses)
- `core::app::chat::fn → core::side_chats::names::fn` (uses)
- `core::app::chat::fn → core::terms_io::choice::Msg` (uses)
- `core::app::chat::fn → core::transcript::Msg` (uses)
- `core::app::chat_keys::fn → core::agent::Agent` (reads)
- `core::app::chat_keys::fn → core::agent::Msg` (uses)
- `core::app::chat_keys::fn → core::agent::Out` (uses)
- `core::app::chat_keys::fn → core::chat_input::composer::Question` (uses)
- `core::app::chat_keys::fn → core::chat_input::composer_msg::Msg` (uses)
- `core::app::chat_keys::fn → core::chat_input::Msg` (uses)
- `core::app::chat_keys::fn → core::chat_input::Out` (uses)
- `core::app::chat_keys::fn → core::docs::Docs` (reads)
- `core::app::chat_keys::fn → core::docs::Msg` (uses)
- `core::app::chat_keys::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::chat_keys::fn → core::editor::Msg` (uses)
- `core::app::chat_keys::fn → core::side_chats::names::fn` (uses)
- `core::app::chat_keys::fn → core::transcript::Msg` (uses)
- `core::app::chat_pane::AgentSession → core::chat_input::composer::Composer` (has)
- `core::app::chat_pane::ChatPane → core::chat_input::composer::Composer` (has, uses)
- `core::app::chat_pane::ChatPane → core::chat_input::composer_msg::Msg` (uses)
- `core::app::chat_pane::ChatPane → core::chat_input::window::fn` (uses)
- `core::app::chat_pane::ChatPane → core::chat_input::fn` (uses)
- `core::app::chat_pane::Msg → core::chat_input::composer_msg::Msg` (has)
- `core::app::chat_pane::Msg → core::chat_input::window::Msg` (has)
- `core::app::chat_pane::Msg → core::chat_input::Msg` (has)
- `core::app::chat_pane::Out → core::chat_input::composer_msg::Out` (has)
- `core::app::chat_pane::Out → core::chat_input::window::Out` (has)
- `core::app::chat_pane::Out → core::chat_input::Out` (has)
- `core::app::chat::prompt::fn → core::agent::Agent` (reads)
- `core::app::chat::prompt::fn → core::chat_input::composer_msg::Msg` (uses)
- `core::app::chat::prompt::fn → core::chat_input::composer_msg::Out` (uses)
- `core::app::chat::prompt::fn → core::docs::Docs` (reads)
- `core::app::chat::prompt::fn → core::editor::kinds::Mode` (uses)
- `core::app::chat::prompt::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::chat::prompt::fn → core::transcript::thread::fn` (uses)
- `core::app::chat::prompt::fn → core::transcript::thread::Thread` (uses)
- `core::app::chat_view::settle::Then → core::transcript::laid::RowPlace` (has)
- `core::app::chat_view::ChatView → core::transcript::laid::RowPlace` (has, uses)
- `core::app::chat_view::ChatView → core::transcript::laid::follow::fn` (uses)
- `core::app::chat_view::ChatView → core::transcript::threads::Threads` (uses)
- `core::app::chat_view::fn → core::transcript::threads::Threads` (uses)
- `core::app::chip_keys::fn → core::agent::Msg` (uses)
- `core::app::chip_keys::fn → core::agent::Out` (uses)
- `core::app::chip_keys::fn → core::chat_input::composer::chip_view::chip_rows::ChipMove` (uses)
- `core::app::chip_keys::fn → core::chat_input::window::Msg` (uses)
- `core::app::chip_keys::fn → core::chat_input::window::Out` (uses)
- `core::app::cli::fn → core::agent::Agent` (reads)
- `core::app::cli::fn → core::agent::Msg` (uses)
- `core::app::cli::fn → core::agent::Out` (uses)
- `core::app::cli::fn → core::background::Msg` (uses)
- `core::app::cli::fn → core::board_link::msg::Msg` (uses)
- `core::app::cli::fn → core::chat_input::composer_msg::Msg` (uses)
- `core::app::cli::fn → core::chat_input::composer_msg::Out` (uses)
- `core::app::cli::fn → core::docs::Docs` (reads)
- `core::app::cli::fn → core::hold::Msg` (uses)
- `core::app::cli::fn → core::side_chats::names::fn` (uses)
- `core::app::cli::fn → core::terms_io::choice::Msg` (uses)
- `core::app::cli::fn → core::terms_io::Msg` (uses)
- `core::app::cli::fn → core::terms_io::Out` (uses)
- `core::app::cli::fn → core::transcript::Msg` (uses)
- `core::app::cli::forks::fn → core::agent::Agent` (reads)
- `core::app::cli::forks::fn → core::agent::Msg` (uses)
- `core::app::cli::forks::fn → core::agent::Out` (uses)
- `core::app::cli::forks::fn → core::side_chats::names::fn` (uses)
- `core::app::cli::forks::fn → core::terms_io::Msg` (uses)
- `core::app::cli::forks::fn → core::terms_io::Out` (uses)
- `core::app::cli::forks::fn → core::transcript::thread::fn` (uses)
- `core::app::cli::forks::fn → core::transcript::Msg` (uses)
- `core::app::cmd::Cmd → core::board_link::cmd::Cmd` (has)
- `core::app::cmd::Cmd → core::codex_trust::Ask` (has)
- `core::app::cmd::Cmd → core::docs::large::LargeCmd` (has, uses)
- `core::app::cmd::Cmd → core::lsp::msgs::LspCmd` (has)
- `core::app::cmd::Cmd → core::tabs::whose::Files` (has)
- `core::app::cmd::Cmd → core::terms_io::TermCmd` (has)
- `core::app::code_nav::comments::fn → core::docs::Docs` (reads)
- `core::app::code_nav::comments::fn → core::docs::Msg` (uses)
- `core::app::code_nav::comments::fn → core::editor::geometry::notes::Comments` (uses)
- `core::app::code_nav::comments::fn → core::editor::kinds::Mode` (uses)
- `core::app::code_nav::comments::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::code_nav::comments::fn → core::editor::Msg` (uses)
- `core::app::code_nav::comments::fn → core::lsp::msgs::Other` (uses)
- `core::app::code_nav::comments::fn → core::lsp::Want` (uses)
- `core::app::code_nav::comments::fn → core::lsp::Lsp` (reads)
- `core::app::code_nav::comments::fn → core::nav::comments::Seen` (uses)
- `core::app::code_nav::comments::fn → core::nav::comments::Msg` (uses)
- `core::app::code_nav::comments::fn → core::nav::comments::Out` (uses)
- `core::app::code_nav::comments::fn → core::nav::Nav` (reads)
- `core::app::code_nav::comments::fn → core::nav::Msg` (uses)
- `core::app::code_nav::comments::fn → core::nav::Out` (uses)
- `core::app::code_nav::hover::fn → core::agent::Agent` (reads)
- `core::app::code_nav::hover::fn → core::attention::Attention` (reads)
- `core::app::code_nav::hover::fn → core::docs::Docs` (reads)
- `core::app::code_nav::hover::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::code_nav::hover::fn → core::lsp::Want` (uses)
- `core::app::code_nav::hover::fn → core::nav::hover::Spot` (uses)
- `core::app::code_nav::hover::fn → core::nav::hover::fn` (uses)
- `core::app::code_nav::hover::fn → core::nav::hover::Name` (reads, uses)
- `core::app::code_nav::hover::fn → core::nav::hover::Here` (uses)
- `core::app::code_nav::hover::fn → core::nav::hover::Shown` (uses)
- `core::app::code_nav::hover::fn → core::nav::hover::Msg` (uses)
- `core::app::code_nav::hover::fn → core::nav::hover::Out` (uses)
- `core::app::code_nav::hover::fn → core::nav::Nav` (reads)
- `core::app::code_nav::hover::fn → core::nav::Msg` (uses)
- `core::app::code_nav::hover::fn → core::nav::Out` (uses)
- `core::app::code_nav::fn → core::docs::Docs` (reads)
- `core::app::code_nav::fn → core::docs::Msg` (uses)
- `core::app::code_nav::fn → core::editor::kinds::Mode` (uses)
- `core::app::code_nav::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::code_nav::fn → core::editor::Msg` (uses)
- `core::app::code_nav::fn → core::lsp::msgs::Other` (uses)
- `core::app::code_nav::fn → core::lsp::Want` (uses)
- `core::app::code_nav::fn → core::lsp::Lsp` (reads)
- `core::app::code_nav::fn → core::nav::hover::Spot` (uses)
- `core::app::code_nav::fn → core::nav::hover::Focused` (uses)
- `core::app::code_nav::fn → core::nav::hover::fn` (uses)
- `core::app::code_nav::fn → core::nav::Nav` (reads)
- `core::app::code_nav::fn → core::nav::Landed` (reads, uses)
- `core::app::code_nav::fn → core::nav::Msg` (uses)
- `core::app::code_nav::fn → core::nav::Out` (uses)
- `core::app::code_nav::occurrences::fn → core::agent::Agent` (reads)
- `core::app::code_nav::occurrences::fn → core::docs::Docs` (reads)
- `core::app::code_nav::occurrences::fn → core::editor::kinds::Mode` (uses)
- `core::app::code_nav::occurrences::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::code_nav::occurrences::fn → core::lsp::Want` (uses)
- `core::app::code_nav::occurrences::fn → core::nav::hover::fn` (uses)
- `core::app::code_nav::occurrences::fn → core::nav::occ::At` (uses)
- `core::app::code_nav::occurrences::fn → core::nav::occ::Msg` (uses)
- `core::app::code_nav::occurrences::fn → core::nav::occ::Out` (uses)
- `core::app::code_nav::occurrences::fn → core::nav::Nav` (reads)
- `core::app::code_nav::occurrences::fn → core::nav::Msg` (uses)
- `core::app::code_nav::occurrences::fn → core::nav::Out` (uses)
- `core::app::code_nav::search::fn → core::agent::Agent` (reads)
- `core::app::code_nav::search::fn → core::docs::Docs` (reads)
- `core::app::code_nav::search::fn → core::docs::Msg` (uses)
- `core::app::code_nav::search::fn → core::lsp::msgs::Other` (uses)
- `core::app::code_nav::search::fn → core::lsp::Want` (uses)
- `core::app::cli::codex_hooks::fn → core::agent::Msg` (uses)
- `core::app::cli::codex_hooks::fn → core::codex_trust::Start` (reads, uses)
- `core::app::cli::codex_hooks::fn → core::codex_trust::Ask` (uses)
- `core::app::cli::codex_hooks::fn → core::codex_trust::Told` (uses)
- `core::app::cli::codex_hooks::fn → core::codex_trust::Answer` (uses)
- `core::app::cli::codex_hooks::fn → core::codex_trust::CodexTrust` (reads)
- `core::app::cli::codex_hooks::fn → core::terms_io::choice::Msg` (uses)
- `core::app::cli::codex_keys::fn → core::codex_trust::Answer` (uses)
- `core::app::conflict::fn → core::agent::Agent` (reads)
- `core::app::conflict::fn → core::docs::Docs` (reads)
- `core::app::conflict::fn → core::docs::Msg` (uses)
- `core::app::conflict::fn → core::editor::kinds::Mode` (uses)
- `core::app::conflict::fn → core::status::Status` (reads)
- `core::app::count::fn → core::agent::Agent` (reads)
- `core::app::count::fn → core::docs::Docs` (reads)
- `core::app::count::fn → core::editor::kinds::Mode` (uses)
- `core::app::cursor_map::fn → core::docs::Docs` (reads)
- `core::app::cursor_map::fn → core::docs::Msg` (uses)
- `core::app::cursor_map::fn → core::editor::geometry::column::lines::Texts` (uses)
- `core::app::cursor_map::fn → core::editor::geometry::column::lines::Flags` (uses)
- `core::app::cursor_map::fn → core::editor::geometry::column::lines::LineRows` (uses)
- `core::app::cursor_map::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::cursor_map::fn → core::editor::read::Msg` (uses)
- `core::app::cursor_map::fn → core::editor::Msg` (uses)
- `core::app::date_keys::fn → core::chat_input::composer_msg::Msg` (uses)
- `core::app::date_keys::fn → core::chat_input::composer_msg::Out` (uses)
- `core::app::date_keys::fn → core::docs::Msg` (uses)
- `core::app::date_keys::fn → core::docs::Out` (uses)
- `core::app::date_keys::fn → core::editor::Msg` (uses)
- `core::app::date_keys::fn → core::editor::Out` (uses)
- `core::app::decor_ask::fn → core::agent::Agent` (reads)
- `core::app::decor_ask::fn → core::docs::Docs` (reads)
- `core::app::decor_ask::fn → core::editor::kinds::Mode` (uses)
- `core::app::decor_ask::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::delta_ask::fn → core::docs::Docs` (reads)
- `core::app::delta_ask::fn → core::docs::Msg` (uses)
- `core::app::delta_ask::fn → core::editor::kinds::Mode` (uses)
- `core::app::delta_ask::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::docs_calls::fn → core::docs::Msg` (uses)
- `core::app::docs_calls::fn → core::docs::Out` (uses)
- `core::app::events::fn → core::agent::Agent` (reads)
- `core::app::events::fn → core::agent::Msg` (uses)
- `core::app::events::fn → core::agent::Out` (uses)
- `core::app::events::fn → core::agent::fn` (uses)
- `core::app::events::fn → core::board_link::msg::Msg` (uses)
- `core::app::events::fn → core::chat_input::composer_msg::Msg` (uses)
- `core::app::events::fn → core::chat_input::composer_msg::Out` (uses)
- `core::app::events::fn → core::docs::Docs` (reads)
- `core::app::events::fn → core::docs::Msg` (uses)
- `core::app::events::fn → core::editor::Msg` (uses)
- `core::app::events::fn → core::hold::fn` (uses)
- `core::app::events::fn → core::hold::Msg` (uses)
- `core::app::events::fn → core::images::fn` (uses)
- `core::app::events::fn → core::jobs::Msg` (uses)
- `core::app::events::fn → core::jobs::Out` (uses)
- `core::app::events::fn → core::side_chats::names::fn` (uses)
- `core::app::events::fn → core::transcript::Msg` (uses)
- `core::app::events::fn → core::transcript::Out` (uses)
- `core::app::field_keys::fn → core::docs::Docs` (reads)
- `core::app::field_keys::fn → core::docs::Msg` (uses)
- `core::app::field_keys::fn → core::docs::Out` (uses)
- `core::app::field_keys::fn → core::editor::kinds::Mode` (uses)
- `core::app::field_keys::fn → core::editor::Msg` (uses)
- `core::app::files::fn → core::agent::Msg` (uses)
- `core::app::files::fn → core::docs::Docs` (reads)
- `core::app::files::fn → core::docs::Msg` (uses)
- `core::app::files::fn → core::docs::Out` (uses)
- `core::app::files::fn → core::editor::kinds::Mode` (uses)
- `core::app::files::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::files::fn → core::editor::read::Msg` (uses)
- `core::app::files::fn → core::editor::Msg` (uses)
- `core::app::files::fn → core::editor::Out` (uses)
- `core::app::files::fn → core::hold::Msg` (uses)
- `core::app::files::fn → core::jobs::Msg` (uses)
- `core::app::files::fn → core::picker::Msg` (uses)
- `core::app::files::fn → core::recaps::Msg` (uses)
- `core::app::files::fn → core::tips::Msg` (uses)
- `core::app::files::fn → core::titles::fn` (uses)
- `core::app::files_apply::fn → core::agent::Msg` (uses)
- `core::app::files_apply::fn → core::docs::moves::Follow` (uses)
- `core::app::files_apply::fn → core::docs::Docs` (reads)
- `core::app::files_apply::fn → core::docs::Msg` (uses)
- `core::app::files_apply::fn → core::docs::Out` (uses)
- `core::app::files_apply::fn → core::editor::Out` (uses)
- `core::app::files_apply::fn → core::titles::Msg` (uses)
- `core::app::files_apply::fn → core::transcript::Msg` (uses)
- `core::app::files_open::fn → core::agent::Msg` (uses)
- `core::app::files_open::fn → core::chat_input::window::Msg` (uses)
- `core::app::files_open::fn → core::docs::Docs` (reads)
- `core::app::files_open::fn → core::docs::Msg` (uses)
- `core::app::files_open::fn → core::editor::kinds::Mode` (uses)
- `core::app::files_open::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::files_open::fn → core::editor::read::Msg` (uses)
- `core::app::files_open::fn → core::editor::reader::fn` (uses)
- `core::app::files_open::fn → core::editor::reader_place::TextPlace` (uses)
- `core::app::files_open::fn → core::editor::Msg` (uses)
- `core::app::find::fn → core::agent::Agent` (reads)
- `core::app::find::fn → core::agent::Msg` (uses)
- `core::app::find::fn → core::docs::Docs` (reads)
- `core::app::find::fn → core::docs::Msg` (uses)
- `core::app::find::fn → core::editor::kinds::Mode` (uses)
- `core::app::find::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::find::fn → core::editor::Msg` (uses)
- `core::app::find::fn → core::hold::Msg` (uses)
- `core::app::find::fn → core::lsp::Want` (uses)
- `core::app::find::fn → core::picker::ThemePicker` (reads)
- `core::app::find::fn → core::picker::Msg` (uses)
- `core::app::find::fn → core::tabs::fn` (uses)
- `core::app::find::fn → core::terms_io::choice::Msg` (uses)
- `core::app::find::find_list::dir::fn → core::docs::Docs` (reads)
- `core::app::find::find_list::fn → core::docs::Docs` (reads)
- `core::app::find::find_list::fn → core::docs::Msg` (uses)
- `core::app::fit::fn → core::agent::Msg` (uses)
- `core::app::fit::fn → core::docs::Docs` (reads)
- `core::app::fit::fn → core::docs::Msg` (uses)
- `core::app::fit::fn → core::editor::geometry::Geometry` (uses)
- `core::app::fit::fn → core::editor::kinds::Mode` (uses)
- `core::app::fit::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::fit::fn → core::editor::read::Msg` (uses)
- `core::app::fit::fn → core::editor::Msg` (uses)
- `core::app::fit::fn → core::side::Msg` (uses)
- `core::app::fit::fn → core::terms_io::Msg` (uses)
- `core::app::fit::chat::fn → core::agent::Agent` (reads)
- `core::app::fit::chat::fn → core::agent::Msg` (uses)
- `core::app::fit::chat::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::fit::chat::fn → core::transcript::laid::follow::fn` (uses)
- `core::app::fit::chat::fn → core::transcript::Msg` (uses)
- `core::app::fit::model::fn → core::docs::Docs` (reads)
- `core::app::fit::model::fn → core::docs::Msg` (uses)
- `core::app::fit::model::fn → core::editor::geometry::Geometry` (uses)
- `core::app::fit::model::fn → core::editor::geometry::Body` (uses)
- `core::app::fit::model::fn → core::editor::geometry::Change` (uses)
- `core::app::fit::model::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::fit::model::fn → core::editor::read::Msg` (uses)
- `core::app::fit::model::fn → core::editor::reader_place::TextPlace` (uses)
- `core::app::fit::model::fn → core::editor::Msg` (uses)
- `core::app::fit::place::fn → core::docs::Docs` (reads)
- `core::app::fit::place::fn → core::docs::Msg` (uses)
- `core::app::fit::place::fn → core::editor::geometry::Geometry` (reads, uses)
- `core::app::fit::place::fn → core::editor::geometry::column::Column` (reads)
- `core::app::fit::place::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::fit::place::fn → core::editor::read::Msg` (uses)
- `core::app::fit::place::fn → core::editor::reader_place::TextPlace` (reads, uses)
- `core::app::float::fn → core::docs::Docs` (reads)
- `core::app::float::fn → core::docs::Msg` (uses)
- `core::app::float::fn → core::editor::kinds::Mode` (uses)
- `core::app::float::fn → core::editor::Msg` (uses)
- `core::app::forks::io::ForkAsk → core::chat_input::composer::Question` (has)
- `core::app::forks::io::Told → core::chat_input::composer::Question` (has)
- `core::app::forks::io::Then → core::chat_input::composer::Question` (has)
- `core::app::forks::io::Then → core::side_chats::names::fn` (uses)
- `core::app::forks::io::fn → core::agent::Agent` (reads)
- `core::app::forks::io::fn → core::chat_input::composer_msg::Msg` (uses)
- `core::app::forks::io::fn → core::side_chats::fn` (uses)
- `core::app::forks::io::fn → core::side_chats::Msg` (uses)
- `core::app::forks::io::fn → core::side_chats::Out` (uses)
- `core::app::forks::fn → core::agent::Agent` (reads)
- `core::app::forks::fn → core::agent::Msg` (uses)
- `core::app::forks::fn → core::chat_input::composer::Question` (reads, uses)
- `core::app::forks::fn → core::chat_input::composer_msg::Msg` (uses)
- `core::app::forks::fn → core::chat_input::composer_msg::Out` (uses)
- `core::app::forks::fn → core::side_chats::names::fn` (uses)
- `core::app::forks::fn → core::side_chats::fn` (uses)
- `core::app::forks::fn → core::side_chats::Msg` (uses)
- `core::app::forks::fn → core::side_chats::Out` (uses)
- `core::app::forks::fn → core::transcript::thread::fn` (uses)
- `core::app::forks::fn → core::transcript::Msg` (uses)
- `core::app::fresh::fn → core::agent::Msg` (uses)
- `core::app::fresh::fn → core::transcript::thread::fn` (uses)
- `core::app::fresh::fn → core::transcript::Msg` (uses)
- `core::app::chat_view::frozen::Kept → core::transcript::frozen::Msg` (uses)
- `core::app::chat_view::frozen::Kept → core::transcript::frozen::Frozen` (has, reads, uses)
- `core::app::chat_view::frozen::Kept → core::transcript::thread::Thread` (uses)
- `core::app::hold::fn → core::agent::Agent` (reads)
- `core::app::hold::fn → core::agent::Msg` (uses)
- `core::app::hold::fn → core::hold::Msg` (uses)
- `core::app::info::fn → core::agent::Agent` (reads)
- `core::app::info::fn → core::agent::Msg` (uses)
- `core::app::info::fn → core::base_pick::BasePick` (reads, uses)
- `core::app::info::fn → core::chat_input::composer::Composer` (uses)
- `core::app::info::fn → core::chat_input::composer_msg::Msg` (uses)
- `core::app::info::fn → core::docs::Docs` (reads)
- `core::app::info::fn → core::editor::kinds::Mode` (uses)
- `core::app::info::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::info::fn → core::picker::ThemePicker` (reads)
- `core::app::info::fn → core::side::SidePanels` (uses)
- `core::app::info::fn → core::status::Msg` (uses)
- `core::app::info::fn → core::transcript::thread::fn` (uses)
- `core::app::input::fn → core::agent::Agent` (reads)
- `core::app::input::fn → core::agent::Msg` (uses)
- `core::app::input::fn → core::background::fn` (uses)
- `core::app::input::fn → core::chat_input::composer_msg::Msg` (uses)
- `core::app::input::fn → core::chat_input::composer_msg::Out` (uses)
- `core::app::input::fn → core::docs::Docs` (reads)
- `core::app::input::fn → core::editor::kinds::Mode` (uses)
- `core::app::input::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::input::fn → core::help::Msg` (uses)
- `core::app::input::fn → core::jobs::Msg` (uses)
- `core::app::input::fn → core::key_seq::KeySeq` (reads)
- `core::app::input::fn → core::key_seq::Msg` (uses)
- `core::app::input::fn → core::key_seq::Seq` (uses)
- `core::app::input::fn → core::music::Msg` (uses)
- `core::app::input::fn → core::picker::ThemePicker` (reads)
- `core::app::input::fn → core::recaps::Msg` (uses)
- `core::app::input::fn → core::terms_io::choice::Msg` (uses)
- `core::app::jobs::RecapJob → core::meta::Meta` (has)
- `core::app::jobs::RecapJob → core::titles::TitleJob` (has)
- `core::app::jumps::fn → core::docs::Docs` (reads)
- `core::app::jumps::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::jumps::fn → core::tabs::Msg` (uses)
- `core::app::jumps::fn → core::tabs::Out` (uses)
- `core::app::link::AgentLink → core::images::ImageNames` (has, uses)
- `core::app::link::Msg → core::images::Msg` (has)
- `core::app::link::Out → core::images::Out` (has)
- `core::app::link_open::fn → core::agent::Agent` (reads)
- `core::app::link_open::fn → core::agent::Msg` (uses)
- `core::app::link_open::fn → core::docs::Docs` (reads)
- `core::app::link_open::fn → core::docs::Msg` (uses)
- `core::app::link_open::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::link_open::fn → core::editor::read::Msg` (uses)
- `core::app::lsp::fn → core::docs::Docs` (reads)
- `core::app::lsp::fn → core::lsp::msgs::LspCmd` (uses)
- `core::app::lsp::fn → core::lsp::msgs::News` (uses)
- `core::app::lsp::fn → core::lsp::msgs::Seen` (uses)
- `core::app::lsp::fn → core::lsp::msgs::Held` (uses)
- `core::app::lsp::fn → core::lsp::msgs::Msg` (uses)
- `core::app::lsp::fn → core::lsp::msgs::Other` (uses)
- `core::app::lsp::fn → core::lsp::msgs::Out` (uses)
- `core::app::lsp::fn → core::lsp::shows::Shows` (uses)
- `core::app::lsp::fn → core::lsp::Key` (uses)
- `core::app::lsp::fn → core::lsp::State` (uses)
- `core::app::lsp::fn → core::lsp::Want` (uses)
- `core::app::lsp::fn → core::lsp::Lsp` (reads, uses)
- `core::app::App → core::agent::Agent` (has)
- `core::app::App → core::attention::Attention` (has)
- `core::app::App → core::background::Background` (has)
- `core::app::App → core::base_pick::BasePick` (has)
- `core::app::App → core::docs::Docs` (has)
- `core::app::App → core::help::KeyHelp` (has)
- `core::app::App → core::key_seq::KeySeq` (has)
- `core::app::App → core::lsp::Lsp` (has)
- `core::app::App → core::nav::Nav` (has)
- `core::app::App → core::picker::ThemePicker` (has)
- `core::app::App → core::side::SidePanels` (has)
- `core::app::App → core::status::Status` (has)
- `core::app::App → core::syntax_ask::SyntaxAsk` (has)
- `core::app::App → core::tips::Tips` (has)
- `core::app::App → core::version::Update` (has)
- `core::app::App → core::watch_limit::WatchLimit` (has)
- `core::app::modes::fn → core::docs::Docs` (reads)
- `core::app::modes::fn → core::docs::Msg` (uses)
- `core::app::modes::fn → core::editor::kinds::Mode` (uses)
- `core::app::modes::fn → core::picker::Msg` (uses)
- `core::app::modes::fn → core::picker::Out` (uses)
- `core::app::mouse::fn → core::agent::Agent` (reads)
- `core::app::mouse::fn → core::agent::Msg` (uses)
- `core::app::mouse::fn → core::chat_input::composer::chip_view::chip_rows::ChipMove` (uses)
- `core::app::mouse::fn → core::chat_input::window::Msg` (uses)
- `core::app::mouse::fn → core::docs::Docs` (reads)
- `core::app::mouse::fn → core::docs::Msg` (uses)
- `core::app::mouse::fn → core::editor::kinds::Mode` (uses)
- `core::app::mouse::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::mouse::fn → core::editor::read::Msg` (uses)
- `core::app::mouse::fn → core::editor::Msg` (uses)
- `core::app::mouse::fn → core::jobs::Msg` (uses)
- `core::app::mouse::fn → core::key_seq::Msg` (uses)
- `core::app::mouse::fn → core::picker::ThemePicker` (reads)
- `core::app::mouse::fn → core::recaps::Msg` (uses)
- `core::app::mouse::fn → core::terms_io::Msg` (uses)
- `core::app::mouse::buttons::fn → core::agent::Msg` (uses)
- `core::app::mouse::buttons::fn → core::attention::Msg` (uses)
- `core::app::mouse::buttons::fn → core::background::Msg` (uses)
- `core::app::mouse::buttons::fn → core::music::Msg` (uses)
- `core::app::mouse::buttons::fn → core::terms_io::choice::Msg` (uses)
- `core::app::mouse::buttons::fn → core::version::Msg` (uses)
- `core::app::msg::Msg → core::board_link::BoardNews` (has)
- `core::app::msg::Msg → core::codex_trust::Told` (has)
- `core::app::msg::Msg → core::docs::large::LargeMsg` (has)
- `core::app::msg::Msg → core::editor::geometry::notes::Annotated` (has)
- `core::app::msg::Msg → core::lsp::msgs::News` (has)
- `core::app::msg::Msg → core::syntax_ask::SyntaxMsg` (has)
- `core::app::msg::Msg → core::tabs::whose::Facts` (has)
- `core::app::msg::Msg → core::tabs::whose::Files` (has)
- `core::app::music::fn → core::attention::Msg` (uses)
- `core::app::music::fn → core::music::Msg` (uses)
- `core::app::music::fn → core::music::Out` (uses)
- `core::app::new::fn → core::agent::Agent` (reads, uses)
- `core::app::new::fn → core::agent::Msg` (uses)
- `core::app::new::fn → core::attention::Attention` (uses)
- `core::app::new::fn → core::background::Background` (uses)
- `core::app::new::fn → core::board_link::msg::Msg` (uses)
- `core::app::new::fn → core::codex_trust::CodexTrust` (uses)
- `core::app::new::fn → core::docs::Docs` (reads, uses)
- `core::app::new::fn → core::docs::Msg` (uses)
- `core::app::new::fn → core::help::KeyHelp` (uses)
- `core::app::new::fn → core::jobs::Msg` (uses)
- `core::app::new::fn → core::key_seq::KeySeq` (uses)
- `core::app::new::fn → core::picker::Msg` (uses)
- `core::app::new::fn → core::recaps::Msg` (uses)
- `core::app::new::fn → core::terms_io::terminals::Terminals` (uses)
- `core::app::new::fn → core::tips::Tips` (uses)
- `core::app::new::fn → core::version::Update` (uses)
- `core::app::new::Facts → core::codex_trust::CodexTrust` (has)
- `core::app::note_tabs::fn → core::agent::Agent` (reads)
- `core::app::note_tabs::fn → core::docs::Docs` (reads)
- `core::app::note_tabs::fn → core::docs::Msg` (uses)
- `core::app::note_tabs::fn → core::docs::Out` (uses)
- `core::app::note_tabs::fn → core::editor::kinds::Mode` (uses)
- `core::app::note_tabs::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::note_tabs::fn → core::picker::ThemePicker` (reads)
- `core::app::note_tabs::fn → core::tabs::Tabs` (uses)
- `core::app::note_tabs::fn → core::tabs::Msg` (uses)
- `core::app::note_tabs::fn → core::tabs::Out` (uses)
- `core::app::overlays::fn → core::agent::Agent` (reads)
- `core::app::overlays::fn → core::base_pick::BasePick` (reads)
- `core::app::overlays::fn → core::codex_trust::CodexTrust` (reads)
- `core::app::overlays::fn → core::docs::Docs` (reads)
- `core::app::overlays::fn → core::picker::ThemePicker` (reads)
- `core::app::overlays::fn → core::side::Side` (uses)
- `core::app::overlays::fn → core::syntax_ask::SyntaxAsk` (reads)
- `core::app::overlays::fn → core::tips::Tips` (reads)
- `core::app::overlays::fn → core::watch_limit::WatchLimit` (reads)
- `core::app::questions::fn → core::agent::Agent` (reads)
- `core::app::questions::fn → core::agent::Msg` (uses)
- `core::app::questions::fn → core::chat_input::composer_msg::Msg` (uses)
- `core::app::questions::fn → core::chat_input::composer_msg::Out` (uses)
- `core::app::questions::fn → core::transcript::thread::fn` (uses)
- `core::app::questions::fn → core::transcript::thread::Thread` (uses)
- `core::app::questions::fn → core::transcript::Msg` (uses)
- `core::app::questions::fn → core::transcript::ask::Choice` (uses)
- `core::app::read::fn → core::agent::Agent` (reads)
- `core::app::read::fn → core::agent::Msg` (uses)
- `core::app::read::fn → core::docs::Docs` (reads)
- `core::app::read::fn → core::docs::Msg` (uses)
- `core::app::read::fn → core::docs::Out` (uses)
- `core::app::read::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::read::fn → core::editor::read::Msg` (uses)
- `core::app::read::fn → core::editor::read::Out` (uses)
- `core::app::read::fn → core::editor::Msg` (uses)
- `core::app::read::fn → core::picker::Msg` (uses)
- `core::app::read::fn → core::version::Msg` (uses)
- `core::app::read::large::fn → core::docs::large::registry::LargeEvent` (uses)
- `core::app::read::large::fn → core::docs::large::view::Move` (uses)
- `core::app::read::large::fn → core::docs::large::view::View` (uses)
- `core::app::read::large::fn → core::docs::Docs` (reads)
- `core::app::read::large::fn → core::docs::Msg` (uses)
- `core::app::read::large::fn → core::editor::kinds::Mode` (uses)
- `core::app::read::large::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::rekey::fn → core::docs::Docs` (reads)
- `core::app::rekey::fn → core::help::Msg` (uses)
- `core::app::say::fn → core::agent::Msg` (uses)
- `core::app::say::fn → core::chat_input::composer_msg::Msg` (uses)
- `core::app::say::fn → core::docs::Docs` (reads)
- `core::app::say::fn → core::docs::Msg` (uses)
- `core::app::say::fn → core::editor::kinds::Mode` (uses)
- `core::app::say::fn → core::editor::kinds::Say` (uses)
- `core::app::say::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::say::fn → core::editor::read::Msg` (uses)
- `core::app::say::fn → core::editor::Msg` (uses)
- `core::app::selection::fn → core::agent::Agent` (reads)
- `core::app::selection::fn → core::agent::Msg` (uses)
- `core::app::selection::fn → core::chat_input::composer_msg::Msg` (uses)
- `core::app::selection::fn → core::chat_input::composer_msg::Out` (uses)
- `core::app::selection::fn → core::docs::Docs` (reads)
- `core::app::selection::fn → core::docs::Msg` (uses)
- `core::app::selection::fn → core::docs::Out` (uses)
- `core::app::selection::fn → core::editor::kinds::Mode` (uses)
- `core::app::selection::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::selection::fn → core::editor::read::Msg` (uses)
- `core::app::selection::fn → core::editor::Msg` (uses)
- `core::app::selection::fn → core::editor::Out` (uses)
- `core::app::selection::fn → core::picker::ThemePicker` (reads)
- `core::app::shown::Shown → core::transcript::laid::RowPlace` (uses)
- `core::app::shown::Shown → core::transcript::laid::Laid` (has, uses)
- `core::app::shown::Shown → core::transcript::lay::fn` (uses)
- `core::app::shown::Shown → core::transcript::lay::ItemInks` (uses)
- `core::app::shown::Shown → core::transcript::lay::after::fn` (uses)
- `core::app::shown::Shown → core::transcript::lay::steps::fn` (uses)
- `core::app::shown::fn → core::transcript::lay::ItemInks` (reads, uses)
- `core::app::side_chat::fn → core::agent::Agent` (reads)
- `core::app::side_chat::fn → core::agent::Msg` (uses)
- `core::app::side_chat::fn → core::agent::Out` (uses)
- `core::app::side_chat::fn → core::chat_input::composer::Question` (reads, uses)
- `core::app::side_chat::fn → core::chat_input::composer_msg::Msg` (uses)
- `core::app::side_chat::fn → core::chat_input::composer_msg::Out` (uses)
- `core::app::side_chat::fn → core::side_chats::names::fn` (uses)
- `core::app::side_chat::fn → core::side_chats::fn` (uses)
- `core::app::side_chat::fn → core::side_chats::Msg` (uses)
- `core::app::side_chat::fn → core::side_chats::Out` (uses)
- `core::app::side_chat::fn → core::transcript::thread::fn` (uses)
- `core::app::side_chat::fn → core::transcript::Msg` (uses)
- `core::app::side_chat::fn → core::transcript::Out` (uses)
- `core::app::side_chat::keys::fn → core::agent::Agent` (reads)
- `core::app::side_chat::keys::fn → core::chat_input::composer::Question` (reads, uses)
- `core::app::side_chat::keys::fn → core::side_chats::names::fn` (uses)
- `core::app::side_chat::keys::fn → core::side_chats::Msg` (uses)
- `core::app::side_info::fn → core::agent::Agent` (reads)
- `core::app::side_info::fn → core::side_chats::names::fn` (uses)
- `core::app::side_info::fn → core::transcript::thread::fn` (uses)
- `core::app::spec::fn → core::agent::Agent` (reads)
- `core::app::spec::fn → core::agent::Msg` (uses)
- `core::app::spec::fn → core::chat_input::composer_msg::Msg` (uses)
- `core::app::spec::fn → core::docs::Docs` (reads)
- `core::app::spec::fn → core::docs::Msg` (uses)
- `core::app::spec::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::spec::fn → core::terms_io::choice::Msg` (uses)
- `core::app::spec::fn → core::titles::Msg` (uses)
- `core::app::spec::fn → core::transcript::thread::fn` (uses)
- `core::app::step::fn → core::agent::Msg` (uses)
- `core::app::step::fn → core::background::Msg` (uses)
- `core::app::step::fn → core::board_link::msg::Msg` (uses)
- `core::app::step::fn → core::chat_input::window::Msg` (uses)
- `core::app::step::fn → core::docs::Msg` (uses)
- `core::app::step::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::step::fn → core::editor::Msg` (uses)
- `core::app::step::fn → core::music::Msg` (uses)
- `core::app::step::fn → core::side::Msg` (uses)
- `core::app::step::fn → core::tabs::whose::Msg` (uses)
- `core::app::step::fn → core::terms_io::Msg` (uses)
- `core::app::step::fn → core::tips::Msg` (uses)
- `core::app::step::fn → core::version::Msg` (uses)
- `core::app::step::fn → core::watch_limit::Msg` (uses)
- `core::app::steps::fn → core::agent::Agent` (reads)
- `core::app::steps::fn → core::agent::Msg` (uses)
- `core::app::steps::fn → core::chat_input::composer_msg::Msg` (uses)
- `core::app::steps::fn → core::docs::Docs` (reads)
- `core::app::steps::fn → core::transcript::Msg` (uses)
- `core::app::steps::View → core::editor::kinds::Mode` (has)
- `core::app::steps::View → core::side::Side` (has)
- `core::app::sub::Sub → core::board_link::BoardWatch` (has)
- `core::app::sub::Sub → core::lsp::Wanted` (has)
- `core::app::sub::fn → core::agent::Agent` (reads)
- `core::app::sub::fn → core::docs::Docs` (reads)
- `core::app::syntax_question::fn → core::agent::Agent` (reads)
- `core::app::syntax_question::fn → core::chat_input::composer::Question` (uses)
- `core::app::syntax_question::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::syntax_question::fn → core::syntax_ask::SyntaxMsg` (uses)
- `core::app::syntax_question::fn → core::syntax_ask::SyntaxOut` (uses)
- `core::app::syntax_question::fn → core::syntax_ask::SyntaxAsk` (reads)
- `core::app::tab::fn → core::agent::Msg` (uses)
- `core::app::note_tabs::colors::fn → core::docs::Docs` (reads)
- `core::app::note_tabs::colors::fn → core::docs::Msg` (uses)
- `core::app::note_tabs::colors::fn → core::docs::Out` (uses)
- `core::app::note_tabs::colors::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::note_tabs::colors::fn → core::tabs::Msg` (uses)
- `core::app::note_tabs::colors::fn → core::tabs::Out` (uses)
- `core::app::note_tabs::colors::fn → core::tabs::whose::Whose` (uses)
- `core::app::note_tabs::colors::fn → core::tabs::whose::Files` (uses)
- `core::app::note_tabs::colors::fn → core::tabs::whose::Msg` (uses)
- `core::app::target::Target → core::codex_trust::Answer` (has)
- `core::app::target::Target → core::watch_limit::Answer` (has)
- `core::app::task::Task → core::docs::large::Part` (has)
- `core::app::tasks::fn → core::docs::Docs` (reads)
- `core::app::tasks::fn → core::docs::Msg` (uses)
- `core::app::tasks::fn → core::editor::kinds::Mode` (uses)
- `core::app::tasks::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::tasks::fn → core::editor::Msg` (uses)
- `core::app::terminal::fn → core::agent::Agent` (reads)
- `core::app::terminal::fn → core::agent::Msg` (uses)
- `core::app::terminal::fn → core::chat_input::composer_msg::Msg` (uses)
- `core::app::terminal::fn → core::chat_input::composer_msg::Out` (uses)
- `core::app::terminal::fn → core::docs::Docs` (reads)
- `core::app::terminal::fn → core::docs::Msg` (uses)
- `core::app::terminal::fn → core::editor::kinds::Mode` (uses)
- `core::app::terminal::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::terminal::fn → core::editor::Msg` (uses)
- `core::app::terminal::fn → core::picker::ThemePicker` (reads)
- `core::app::terminal::fn → core::picker::Msg` (uses)
- `core::app::terminal::fn → core::terms_io::choice::Msg` (uses)
- `core::app::terminal::fn → core::terms_io::choice::Out` (uses)
- `core::app::terminal::fn → core::terms_io::Msg` (uses)
- `core::app::terminal_mouse::fn → core::agent::Agent` (reads)
- `core::app::terminal_mouse::fn → core::agent::Msg` (uses)
- `core::app::terminal_mouse::fn → core::picker::ThemePicker` (reads)
- `core::app::terminal_mouse::fn → core::terms_io::Msg` (uses)
- `core::app::tips::fn → core::tips::Msg` (uses)
- `core::app::tips::fn → core::tips::Out` (uses)
- `core::app::chip_keys::tools::fn → core::agent::Agent` (reads)
- `core::app::chip_keys::tools::fn → core::chat_input::tools::Msg` (uses)
- `core::app::chip_keys::tools::fn → core::chat_input::window::Msg` (uses)
- `core::app::chip_keys::tools::fn → core::docs::Docs` (reads)
- `core::app::chip_keys::tools::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::chip_keys::tools::fn → core::transcript::thread::fn` (uses)
- `core::app::transcript_keys::fn → core::agent::Msg` (uses)
- `core::app::transcript_keys::fn → core::agent::Out` (uses)
- `core::app::transcript_keys::fn → core::chat_input::composer_msg::Msg` (uses)
- `core::app::transcript_mouse::fn → core::agent::Agent` (reads)
- `core::app::transcript_mouse::fn → core::agent::Msg` (uses)
- `core::app::chat_view::transcript::places::Places → core::transcript::laid::RowPlace` (has)
- `core::app::tree::fn → core::agent::Agent` (reads)
- `core::app::tree::fn → core::docs::Docs` (reads)
- `core::app::tree::fn → core::docs::Msg` (uses)
- `core::app::tree::fn → core::docs::Out` (uses)
- `core::app::undo::fn → core::background::Msg` (uses)
- `core::app::undo::fn → core::chat_input::composer_msg::Msg` (uses)
- `core::app::undo::fn → core::docs::Docs` (reads)
- `core::app::undo::fn → core::docs::Msg` (uses)
- `core::app::undo::fn → core::docs::Out` (uses)
- `core::app::undo::fn → core::editor::Msg` (uses)
- `core::app::undo::fn → core::editor::Out` (uses)
- `core::app::upgrade::fn → core::version::Msg` (uses)
- `core::app::upgrade::fn → core::version::Out` (uses)
- `core::app::version::fn → core::docs::Docs` (reads)
- `core::app::version::fn → core::docs::Msg` (uses)
- `core::app::version::fn → core::editor::kinds::Mode` (uses)
- `core::app::version::fn → core::tabs::fn` (uses)
- `core::app::wake::fn → core::agent::Agent` (reads)
- `core::app::wake::fn → core::agent::Msg` (uses)
- `core::app::wake::fn → core::attention::Attention` (reads)
- `core::app::wake::fn → core::background::Background` (reads)
- `core::app::wake::fn → core::docs::Docs` (reads)
- `core::app::wake::fn → core::editor::kinds::Mode` (uses)
- `core::app::wake::fn → core::hold::fn` (uses)
- `core::app::wake::fn → core::status::Status` (reads)
- `core::app::wake::fn → core::status::Msg` (uses)
- `core::app::wake::fn → core::transcript::lay::after::fn` (uses)
- `core::app::watch_limit::fn → core::agent::Agent` (reads)
- `core::app::watch_limit::fn → core::agent::Msg` (uses)
- `core::app::watch_limit::fn → core::terms_io::choice::Msg` (uses)
- `core::app::watch_limit::fn → core::watch_limit::Msg` (uses)
- `core::app::watch_limit::fn → core::watch_limit::Answer` (uses)
- `core::app::watch_limit::fn → core::watch_limit::Out` (uses)
- `core::app::watch_limit::fn → core::watch_limit::Ask` (uses)
- `core::app::watch_limit::fn → core::watch_limit::WatchLimit` (reads)
- `core::app::worktree::fn → core::agent::Agent` (reads)
- `core::app::worktree::fn → core::agent::Msg` (uses)
- `core::app::worktree::fn → core::docs::Docs` (reads)
- `core::app::worktree::fn → core::docs::Msg` (uses)
- `core::app::worktree::fn → core::jobs::Msg` (uses)
- `core::app::worktree::fn → core::transcript::thread::fn` (uses)
- `core::app::write::fn → core::docs::Docs` (reads)
- `core::app::write::fn → core::docs::Msg` (uses)
- `core::app::write::fn → core::docs::Out` (uses)
- `core::app::write::fn → core::editor::Msg` (uses)
- `core::app::write::fn → core::editor::Out` (uses)
- `core::app::write_large::fn → core::docs::large::draft::Saved` (uses)
- `core::app::write_large::fn → core::docs::large::draft::Waiting` (reads, uses)
- `core::app::write_large::fn → core::docs::large::draft::Sized` (uses)
- `core::app::write_large::fn → core::docs::large::editing::fn` (uses)
- `core::app::write_large::fn → core::docs::large::editing::Edit` (uses)
- `core::app::write_large::fn → core::docs::large::owner::Large` (uses)
- `core::app::write_large::fn → core::docs::large::registry::LargeEvent` (uses)
- `core::app::write_large::fn → core::docs::large::registry::Step` (uses)
- `core::app::write_large::fn → core::docs::large::view::Move` (uses)
- `core::app::write_large::fn → core::docs::large::LargeMsg` (uses)
- `core::app::write_large::fn → core::docs::Docs` (reads)
- `core::app::write_large::fn → core::docs::Msg` (uses)
- `core::app::write_large::fn → core::status::Status` (reads)
- `core::app::write_rows::fn → core::docs::Docs` (reads)
- `core::app::write_rows::fn → core::docs::Msg` (uses)
- `core::app::write_rows::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::write_rows::fn → core::editor::Msg` (uses)
- `core::docs::backups::fn → core::app::conflicts::Msg` (uses)
- `core::docs::large::draft::Sized → core::app::writes::base::BaseHash` (has)
- `core::docs::large::owner::Large → core::app::cmd::Cmd` (uses)
- `core::docs::large::owner::Large → core::app::task::Task` (uses)
- `core::docs::large::registry::LargeDocs → core::app::cmd::Cmd` (uses)
- `core::docs::large::registry::LargeDocs → core::app::effect::Effect` (uses)
- `core::docs::large::registry::fn → core::app::effect::Effect` (uses)
- `core::docs::large::view::View → core::editor::reader::fn` (uses)
- `core::docs::large::LargeCmd → core::app::task::Task` (uses)
- `core::docs::loads::Loads → core::app::writes::writes_msg::Msg` (uses)
- `core::docs::loads::fn → core::app::cmd::Cmd` (uses)
- `core::docs::loads::fn → core::app::conflicts::Msg` (uses)
- `core::docs::loads::fn → core::app::effect::Effect` (uses)
- `core::docs::loads::fn → core::app::files_state::files_msg::Msg` (uses)
- `core::docs::loads::fn → core::app::files_state::Files` (reads)
- `core::docs::loads::fn → core::app::task::Task` (uses)
- `core::docs::loads::fn → core::app::writes::Writes` (reads)
- `core::docs::loads::fn → core::app::writes::writes_msg::Msg` (uses)
- `core::docs::loads::fn → core::app::writes::writes_msg::Out` (uses)
- `core::docs::loads::fn → core::editor::Msg` (uses)
- `core::docs::loads::fn → core::editor::fn` (uses)
- `core::docs::moves::fn → core::app::effect::Effect` (uses)
- `core::docs::moves::fn → core::app::writes::writes_msg::Msg` (uses)
- `core::docs::Docs → core::app::cmd::Cmd` (uses)
- `core::docs::Docs → core::app::cmd::FileOp` (uses)
- `core::docs::Docs → core::app::conflicts::Conflicts` (has, reads, uses)
- `core::docs::Docs → core::app::conflicts::Msg` (uses)
- `core::docs::Docs → core::app::conflicts::Out` (uses)
- `core::docs::Docs → core::app::conflicts::text::fn` (uses)
- `core::docs::Docs → core::app::effect::Effect` (uses)
- `core::docs::Docs → core::app::files_state::files_msg::Msg` (uses)
- `core::docs::Docs → core::app::files_state::Files` (has, reads, uses)
- `core::docs::Docs → core::app::work::Work` (has, uses)
- `core::docs::Docs → core::app::work::work_msg::Msg` (uses)
- `core::docs::Docs → core::app::writes::Writes` (has, reads, uses)
- `core::docs::Docs → core::app::writes::base::BaseHash` (uses)
- `core::docs::Docs → core::app::writes::writes_msg::Msg` (uses)
- `core::docs::Docs → core::app::writes::writes_msg::Out` (uses)
- `core::docs::Docs → core::app::writes::writes_msg::LogsMsg` (uses)
- `core::docs::Docs → core::app::writes::writes_msg::fn` (uses)
- `core::docs::Docs → core::editor::read::fn` (uses)
- `core::docs::Docs → core::editor::writer::Writer` (has, reads, uses)
- `core::docs::Docs → core::editor::Msg` (uses)
- `core::docs::Docs → core::editor::Out` (uses)
- `core::docs::Docs → core::editor::fn` (uses)
- `core::docs::Docs → core::tabs::Tabs` (has, uses)
- `core::docs::Docs → core::tabs::Msg` (uses)
- `core::docs::Msg → core::app::conflicts::Msg` (has)
- `core::docs::Msg → core::app::files_state::files_msg::Msg` (has)
- `core::docs::Msg → core::app::find::model::find_msg::Msg` (has)
- `core::docs::Msg → core::app::files_state::tree_msg::Msg` (has)
- `core::docs::Msg → core::app::work::work_msg::Msg` (has)
- `core::docs::Msg → core::app::writes::writes_msg::Msg` (has)
- `core::docs::Msg → core::app::writes::writes_msg::LogsMsg` (has)
- `core::docs::Msg → core::editor::read::Msg` (has)
- `core::docs::Msg → core::editor::Msg` (has)
- `core::docs::Msg → core::tabs::Msg` (has)
- `core::docs::Out → core::app::cmd::Cmd` (has)
- `core::docs::Out → core::app::effect::Effect` (has)
- `core::docs::Out → core::app::find::model::find_msg::Out` (has)
- `core::docs::Out → core::app::files_state::tree_msg::Out` (has)
- `core::docs::Out → core::app::work::work_msg::Out` (has)
- `core::docs::Out → core::app::writes::writes_msg::Out` (has)
- `core::docs::Out → core::editor::read::Out` (has)
- `core::docs::Out → core::editor::Out` (has)
- `core::docs::Out → core::tabs::Out` (has)
- `core::docs::fn → core::app::files_state::tree_msg::Out` (uses)
- `core::editor::geometry::fn → core::ui::memo::fn` (uses)
- `core::editor::writer::Writer → core::ui::memo::fn` (uses)
- `core::jobs::Jobs → core::app::jobs::RecapJob` (has, uses)
- `core::jobs::Jobs → core::meta::Metadata` (has)
- `core::jobs::Jobs → core::recaps::Recaps` (has, reads, uses)
- `core::jobs::Jobs → core::reviews::Reviews` (has, uses)
- `core::jobs::Msg → core::app::jobs::RecapJob` (has)
- `core::jobs::Msg → core::meta::Msg` (has)
- `core::jobs::Msg → core::recaps::Msg` (has)
- `core::jobs::Msg → core::reviews::Msg` (has)
- `core::jobs::Out → core::app::jobs::RecapJob` (has)
- `core::jobs::Out → core::meta::Out` (has)
- `core::jobs::Out → core::recaps::Out` (has)
- `core::jobs::Out → core::reviews::Out` (has)
- `core::picker::ThemePicker → core::ui::theme::fn` (uses)
- `core::transcript::lay::fn → core::ui::memo::fn` (uses)
- `core::ui::back_button::fn → core::docs::Docs` (reads)
- `core::ui::back_button::fn → core::editor::kinds::Mode` (uses)
- `core::ui::background::fn → core::background::Bg` (uses)
- `core::ui::background::fn → core::background::Background` (reads)
- `core::ui::background::fn → core::background::fn` (uses)
- `core::ui::base_pick::fn → core::base_pick::window::Stage` (uses)
- `core::ui::base_pick::fn → core::base_pick::window::Window` (uses)
- `core::ui::caret::fn → core::docs::Docs` (reads)
- `core::ui::caret::fn → core::editor::writer::pass::Pass` (uses)
- `core::ui::chat::fn → core::agent::Agent` (reads)
- `core::ui::chat::fn → core::docs::Docs` (reads)
- `core::ui::chat::fn → core::editor::writer::pass::Pass` (uses)
- `core::ui::chat_plan::fn → core::agent::Agent` (reads)
- `core::ui::chip_view::fn → core::chat_input::composer::chip_view::ChipView` (uses)
- `core::ui::chip_view::fn → core::editor::writer::pass::Pass` (uses)
- `core::ui::cli::fn → core::agent::Agent` (reads)
- `core::ui::cli::fn → core::attention::Attention` (reads)
- `core::ui::cli::fn → core::background::Background` (reads)
- `core::ui::cli::fn → core::status::Status` (reads)
- `core::ui::cli::fn → core::transcript::thread::fn` (uses)
- `core::ui::code_hover::fn → core::docs::Docs` (reads)
- `core::ui::codex_trust::fn → core::codex_trust::Answer` (uses)
- `core::ui::conflict::fn → core::docs::Docs` (reads)
- `core::ui::delta_pane::fn → core::docs::Docs` (reads)
- `core::ui::find::fn → core::docs::Docs` (reads)
- `core::ui::find::fn → core::editor::writer::pass::Pass` (uses)
- `core::ui::find_query::fn → core::docs::Docs` (reads)
- `core::ui::find_symbols::fn → core::docs::Docs` (reads)
- `core::ui::float::fn → core::docs::Docs` (reads)
- `core::ui::float::fn → core::editor::writer::pass::Pass` (uses)
- `core::ui::frame::Frame → core::codex_trust::Answer` (has)
- `core::ui::frame::Frame → core::editor::writer::pass::Pass` (has)
- `core::ui::frame::Frame → core::watch_limit::Answer` (has)
- `core::ui::layers::fn → core::docs::Docs` (reads)
- `core::ui::layers::fn → core::editor::writer::pass::Pass` (uses)
- `core::ui::layout::fn → core::agent::Agent` (reads)
- `core::ui::layout::fn → core::attention::Attention` (reads)
- `core::ui::layout::fn → core::docs::Docs` (reads)
- `core::ui::layout::fn → core::editor::kinds::Mode` (uses)
- `core::ui::layout::fn → core::picker::ThemePicker` (reads)
- `core::ui::layout::fn → core::side::Side` (uses)
- `core::ui::layout::fn → core::side::Class` (uses)
- `core::ui::layout::fn → core::side::fn` (uses)
- `core::ui::layout::fn → core::version::Update` (reads)
- `core::ui::fn → core::docs::Docs` (reads)
- `core::ui::fn → core::editor::writer::pass::Pass` (uses)
- `core::ui::overlays::fn → core::docs::Docs` (reads)
- `core::ui::overlays::fn → core::editor::writer::pass::Pass` (uses)
- `core::ui::overlays::fn → core::help::KeyHelp` (reads)
- `core::ui::overlays::fn → core::picker::ThemePicker` (reads)
- `core::ui::read::fn → core::agent::Agent` (reads)
- `core::ui::read::fn → core::docs::Docs` (reads)
- `core::ui::read::fn → core::editor::writer::pass::Pass` (uses)
- `core::ui::read::fn → core::editor::reader::Reader` (uses)
- `core::ui::read_large::fn → core::docs::large::Row` (uses)
- `core::ui::read_large::fn → core::docs::Docs` (reads)
- `core::ui::read_large::fn → core::editor::kinds::Mode` (uses)
- `core::ui::read_plan::fn → core::docs::Docs` (reads)
- `core::ui::read_plan::fn → core::editor::geometry::Geometry` (uses)
- `core::ui::read_plan::fn → core::editor::writer::pass::Pass` (uses)
- `core::ui::review::fn → core::agent::Agent` (reads)
- `core::ui::screen::fn → core::agent::Agent` (reads)
- `core::ui::screen::fn → core::docs::Docs` (reads)
- `core::ui::screen::fn → core::editor::writer::pass::Pass` (uses)
- `core::ui::screen::fn → core::side::Side` (uses)
- `core::ui::side_tabs::fn → core::agent::Agent` (reads)
- `core::ui::status::fn → core::agent::Agent` (reads)
- `core::ui::status::fn → core::docs::Docs` (reads)
- `core::ui::status::fn → core::editor::kinds::Mode` (uses)
- `core::ui::status::fn → core::picker::ThemePicker` (reads)
- `core::ui::status::fn → core::status::Status` (reads)
- `core::ui::status::fn → core::tips::Tips` (reads)
- `core::ui::tab_row::fn → core::lsp::shows::Shows` (uses)
- `core::ui::tab_row::fn → core::tabs::whose::Whose` (uses)
- `core::ui::tab_row::fn → core::transcript::lay::after::fn` (uses)
- `core::ui::thread::fn → core::agent::Agent` (reads)
- `core::ui::thread_chips::fn → core::transcript::lay::chips::fn` (uses)
- `core::ui::tips::fn → core::tips::fn` (uses)
- `core::ui::tree::fn → core::agent::Agent` (reads)
- `core::ui::tree::fn → core::docs::Docs` (reads)
- `core::ui::tree_strip::fn → core::docs::Docs` (reads)
- `core::ui::watch_limit::fn → core::watch_limit::Answer` (uses)
- `core::ui::write::fn → core::agent::Agent` (reads)
- `core::ui::write::fn → core::docs::Docs` (reads)
- `core::ui::write::fn → core::editor::writer::pass::Pass` (uses)
- `core::ui::write::write_shown::fn → core::docs::Docs` (reads)
- `core::ui::write::write_shown::fn → core::editor::writer::pass::Pass` (uses)
- `core::work::image_names::fn → core::agent::Agent` (reads)
- `core::work::image_names::fn → core::agent::Msg` (uses)
- `core::work::image_names::fn → core::images::Msg` (uses)
- `core::work::meta::fn → core::agent::Msg` (uses)
- `core::work::meta::fn → core::docs::Docs` (reads)
- `core::work::meta::fn → core::jobs::Msg` (uses)
- `core::work::meta::fn → core::meta::fn` (uses)
- `core::work::meta::fn → core::meta::Msg` (uses)
- `core::work::meta::fn → core::meta::Out` (uses)
- `core::work::meta::fn → core::meta::Meta` (uses)
- `core::work::fn → core::agent::Msg` (uses)
- `core::work::fn → core::chat_input::composer_msg::Msg` (uses)
- `core::work::fn → core::docs::Docs` (reads)
- `core::work::fn → core::docs::Msg` (uses)
- `core::work::fn → core::editor::kinds::Mode` (uses)
- `core::work::fn → core::editor::writer::pass::Pass` (uses)
- `core::work::fn → core::jobs::Msg` (uses)
- `core::work::fn → core::recaps::Msg` (uses)
- `core::work::names::fn → core::agent::Agent` (reads)
- `core::work::names::fn → core::agent::Msg` (uses)
- `core::work::names::fn → core::images::Msg` (uses)
- `core::work::names::fn → core::jobs::Msg` (uses)
- `core::work::names::fn → core::names::fn` (uses)
- `core::work::names::fn → core::names::Msg` (uses)
- `core::work::names::fn → core::names::Out` (uses)
- `core::work::names::fn → core::titles::TitleJob` (uses)
- `core::work::names::fn → core::transcript::thread::fn` (uses)
- `core::work::names::fn → core::transcript::Msg` (uses)
- `core::work::recap::fn → core::agent::Agent` (reads)
- `core::work::recap::fn → core::agent::Msg` (uses)
- `core::work::recap::fn → core::docs::Docs` (reads)
- `core::work::recap::fn → core::docs::Msg` (uses)
- `core::work::recap::fn → core::editor::writer::pass::Pass` (uses)
- `core::work::recap::fn → core::jobs::Msg` (uses)
- `core::work::recap::fn → core::meta::Msg` (uses)
- `core::work::recap::fn → core::recaps::Msg` (uses)
- `core::work::recap::fn → core::recaps::Out` (uses)
- `core::work::recap::fn → core::reviews::Msg` (uses)
- `core::work::review::fn → core::agent::Agent` (reads)
- `core::work::review::fn → core::agent::Msg` (uses)
- `core::work::review::fn → core::docs::Docs` (reads)
- `core::work::review::fn → core::editor::kinds::Mode` (uses)
- `core::work::review::fn → core::editor::writer::pass::Pass` (uses)
- `core::work::review::fn → core::jobs::Msg` (uses)
- `core::work::review::fn → core::reviews::Review` (uses)
- `core::work::review::fn → core::reviews::Msg` (uses)
- `core::work::review::fn → core::reviews::Out` (uses)
- `core::work::title::fn → core::agent::Agent` (reads)
- `core::work::title::fn → core::agent::Msg` (uses)
- `core::work::title::fn → core::docs::Docs` (reads)
- `core::work::title::fn → core::docs::Msg` (uses)
- `core::work::title::fn → core::editor::Msg` (uses)
- `core::work::title::fn → core::jobs::Msg` (uses)
- `core::work::title::fn → core::meta::fn` (uses)
- `core::work::title::fn → core::titles::fn` (uses)
- `core::work::title::fn → core::titles::TitleJob` (reads, uses)
- `core::work::title::fn → core::titles::Msg` (uses)
- `core::work::title::fn → core::titles::Out` (uses)

### `graph_split_structs`

- `agent::acp::Shared` (LCOM4 2: {agent_commands, emit, emit_commands, forget, intercept, options, settings_of} {key_of})
- `atomic::in_place::Locked` (LCOM4 2: {back_up, choose_backup, choose_backup_with, choose_file, choose_file_with, drop_backup, half_written, keep_beside, keep_beside_with, name_backup, read, shown, versions, write, write_with} {drop})
- `bin::zendo-mock-lsp::script::Script` (LCOM4 2: {capabilities} {result})
- `board::journal::Journal` (LCOM4 3: {alive, append, append_lines, beat, beat_path, beats, claim, compact, compact_locked, dir, land, last_beat, lock, now, path, read, read_from, stamp, state, transact, transact_lines, unbeat, write_locked} {with_clock} {with_limit})
- `core::app::commands::Commands` (LCOM4 3: {copy} {into_vec} {push})
- `core::app::files_state::disk::Watch` (LCOM4 2: {again, take_again} {busy, seen})
- `core::app::find::model::find_symbols::Symbols` (LCOM4 2: {deps, from, rows, title, update, waits} {session})
- `core::app::link::AgentLink` (LCOM4 3: {api, api_asks, ask_api, can_fork, down, image_names, images, late, late_at, name, name_model, ready, running, update} {api_pending} {naming_off})
- `core::app::rekey::model::KeyFloat` (LCOM4 7: {choice} {first} {from_model} {message} {opened} {suggestions} {target})
- `core::app::shown::Shown` (LCOM4 6: {after_row, around, asks, block_at, blocks_in, clock, is_empty, item_rows, last_text, len, new_below, of, part_at, place_of, row_of, rows_of, source_at, step_at, text, texts, window, with_laid} {drawn} {keyed} {laying} {lit} {named})
- `core::app::chat_view::transcript::Transcript` (LCOM4 2: {block, cursor, drag_to, enter_at, focus, go_to_end, go_to_last_text, key, marked, move_col, move_rows, move_word, on, place, places, put, row_text, selecting, selection, set_free, show_rows, soft_stop, space, table, text, unselect} {step_at})
- `core::attention::Attention` (LCOM4 3: {bells, blinking, blinks, focused, since, sound, start, stop, update} {config} {with_config})
- `core::base_pick::window::Window` (LCOM4 3: {check, dir, fetch, stage, waits} {chosen, complete, field, loading, rows, selected, step, typed} {note})
- `core::codex_trust::CodexTrust` (LCOM4 4: {answer, ask, asking, pending, set_busy} {answer_recipe, ask_recipe, asking_recipe} {config} {take_waiting, wait})
- `core::docs::large::draft::Base` (LCOM4 3: {block} {stamp} {sums})
- `core::docs::large::view::View` (LCOM4 3: {doc} {follow, forget, lines, missed, moved, row, top, wheel} {path})
- `core::docs::moves::Moves` (LCOM4 2: {answered, any, asked, from, goes_to, goes_under, held_after, held_over, held_writes, hold, last_name, now, rebase, release, sent_source, source_of, to, writes_after, writes_back} {tree_move, tree_under})
- `core::editor::geometry::Document` (LCOM4 4: {annotate, comment, generation, geometries, geometry, head, head_rows, kept, key, live, live_renders, reannotated, relive, renders, reserve, with_live} {body} {path} {version})
- `core::editor::writer::Writer` (LCOM4 3: {active, active_mut, annotated, annotations_asked, annotations_moved, ask_annotations, change_document, commented, document, drop_document, editor_mut, end_asks, external, float, geometries, held, held_hash, hold, holding, keep_saved, live_document, live_renders, moved, not_saved, not_written, on_screen, open_float, place_float, rebase, renders, saved, set_asks_external, set_mode, start_held, start_new, start_on, take, take_blocks, take_float, touch, unsaved_of, view_mut, write_document, written_docs, written_mut} {asks_external, editor, file, float_number, idle, last_edit, mode, path, saved_at, seen, view} {end_say, say, start_say})
- `core::hold::Hold` (LCOM4 3: {n} {pressed} {stopped})
- `core::lsp::Lsp` (LCOM4 2: {animates} {answer, answered, ask, begin, cancel, cancel_ask, enough_memory, event, fail, follow, indexing, indexing_of, keep_most, key_of, lang, latest, latest_mut, look, measure, name, other, other_runs, progress, ready, run_of, running, serves, set_state, shows, start_again, state, stop, stop_idle, sync_docs, time_out, update, waiting, wake_at, want_active, wants_text})
- `core::shared::items::Items` (LCOM4 2: {append, at, change, change_last, change_sized, changed, changed_since, changes_since, command_before, fronts, get, index, insert, is_empty, iter, iter_from, last, last_change, last_question, last_user, len, name_from, new_conversation, open_tools, place, push, running_run, shared, stamp, stamps, to_vec, told, tool} {number})
- `core::shared::At` (LCOM4 2: {since} {today})
- `core::side_chats::Side` (LCOM4 4: {fork, label, name, name_by} {input} {key} {waits})
- `core::terms_io::terminals::Terminals` (LCOM4 6: {alternate, any_running, busy, choose, close_ended, count, env, failed, finished, fit, fork_slot, free_terminal, fresh_for_quit, in_pane, messages, news, open, open_shell, pane, paste, pending, pid, put, quit_decided, resize, resize_pane, result, results, running, running_fork, screens, scroll, shell_env, shown, slot, slot_of_fork, started, state, stop_all, text, tick, touch, view, with_screen, write, zendo_id} {born} {command} {pressed} {quit_asked} {with_programs})
- `core::tips::Tips` (LCOM4 5: {config} {off, open, update} {picked} {status, tip} {with_config})
- `core::transcript::laid::memory::Memory` (LCOM4 2: {emptied} {gone})
- `core::transcript::thread::Thread` (LCOM4 2: {after_new, primed_for_next, question_waits, sent_lately, sent_lately_for_next, waiting} {asking, fit, follow, laid, push, settle})
- `core::transcript::threads::Threads` (LCOM4 2: {busy, cycle, entry, entry_in_test, follow, get, get_mut, index, keys, remove, rename, values, values_mut} {number})
- `core::ui::frame::Frame` (LCOM4 3: {buttons, chips, clear_buttons, clear_pane_buttons, clear_places, cover, hits, questions} {decor} {now})
- `core::ui::screen::ScreenLayout` (LCOM4 2: {editor_area, main, note_area, pane, panes, rows, terminal_size} {layer})
- `core::ui::write::write_shown::WriteRows` (LCOM4 3: {cursor_span} {line_row} {row})
- `docs::find_rules::FindRules` (LCOM4 3: {excluded, included, verdicts} {order} {page, rank_by_path, rank_by_text})
- `docs::notes::Store` (LCOM4 2: {load_all, load_all_busy, path_for} {rel})
- `docs::tree::listing::Node` (LCOM4 2: {at} {flatten, rows})
- `docs::tree::Tree` (LCOM4 3: {ask, base_name, base_of, can_show, change, changes_dir, collapse_all, drop_changes, error, expand_all, files, filter_label, found, group_files, group_rows, inputs, make_rows, moved_here, named, need, next_view, notes_rows, own_moves, reveal, reveal_later, rows, scan, scan_in, scan_wait, scanned, section_of, section_rows, set_base, set_own_moves, settle, shown_base, stale, stale_at, structured, take_changes, toggle, views, want, watched, worktree_rows} {scanning} {walking})
- `lsp::programs::System` (LCOM4 2: {check} {install})
- `music::Control` (LCOM4 3: {chimes} {failed, open, report} {playing})
- `music::synth::dsp::Env` (LCOM4 2: {active, busy, tick} {hit, start})
- `runtime::driver::Driver` (LCOM4 6: {alone, arrange, asks_now, clip, commands_of, composer, decor, deref, docs_msg, draw, draw_alone, draw_at, drawn_at, edge_scroll, editor, end_telemetry, ended_of, files, finish_at, freeze, input, input_at, look, look_at_board, move_asked, next_message, now, on_agent, on_focus, on_key, on_mouse, on_paste, pass, perform, perform_now, place_of, poll_find, poll_terminals, reader, scan_background_now, scan_if_due, screen, send, send_at, set_opener, set_telemetry, settle, settle_at, settle_find, settle_quit, step, stop_agent, take_clip, take_messages, telemetry, telemetry_mut, terminal_printed, terminal_text, tick, tree, waiting, went_to} {open_shell} {stop_all} {term_put} {term_write} {transcript})
- `runtime::find::worker::Worker` (LCOM4 3: {close, more, search, stop, walk} {halt} {poll, wait})
- `runtime::frames::Slot` (LCOM4 2: {close, lock, put, put_bytes, take} {write})
- `runtime::frames::Bytes` (LCOM4 2: {flush} {write})
- `runtime::terminal::frame::Writes` (LCOM4 2: {built, on_way, wrote} {drawn})
- `runtime::tree_walk::Walk` (LCOM4 2: {again, all, builder, folder, keeps, walk} {dirs})
- `runtime::tty::Shared` (LCOM4 3: {give_back, hold, is_back} {is_held} {waited})
- `runtime::tty::Tty` (LCOM4 2: {flush} {write})
- `session::codex_hooks::Hook` (LCOM4 2: {arg, hash} {key})
- `session::pty::Cli` (LCOM4 6: {drop, pid, printed, resize, scroll, stop, threads, with_recorder, with_screen, write} {id} {last_output} {looks} {want_ready} {watch})
- `setup::config::agent_env::AgentEnv` (LCOM4 2: {agents_error, sources} {shell_vars})
- `setup::config::UserConfig` (LCOM4 8: {copy} {edited, save_changes} {hint_model} {keymap, keymap_file, keymap_file_in, keymap_in, keymap_path} {name_model} {notes_repo, notes_repo_mut} {save_to} {stats})
- `setup::config::profile::Profile` (LCOM4 3: {command, entry_path, install_dir, installed, installed_version} {handoff_command} {names})
- `setup::config::read::Reader` (LCOM4 2: {add_to_row, block, block_key, problem, settings, take, torn} {lines_of_settings})
- `setup::config::trust_save::Record` (LCOM4 3: {fields, is} {inline} {table})
- `setup::doctor::lsp::Place` (LCOM4 2: {detected} {show})
- `setup::doctor::Out` (LCOM4 3: {fail, hint, line, more, ok, print, text, warn} {head} {paint})
- `setup::logs::Logs` (LCOM4 3: {fmt, get, is_empty, len, put, remove, rename} {save} {text})
- `setup::state::State` (LCOM4 3: {file} {forget_note, move_note, session, set_session, take_session} {text})
- `setup::sync::syncer::Worker` (LCOM4 2: {last, set, state, step, who} {with_locks})
- `tea_demo::core::app::save::Save` (LCOM4 2: {conflict} {failed, written})
- `tea_demo::core::board::tile::Tile` (LCOM4 2: {area, hue, update} {id})
- `telemetry::Telemetry` (LCOM4 3: {dir} {due, finish, finish_until, measure, record, send, tick, waiting} {every})
- `text::decor::text::Chunks` (LCOM4 2: {fmt} {hashes, line, redo})
- `text::highlight::Carry` (LCOM4 2: {generation, line, run} {pieces, pieces_with})
- `text::ink::Ink` (LCOM4 2: {bg, bold, crossed, fg, italic, on_page, style, underlined} {chip})
- `text::ink::Row` (LCOM4 2: {filled, insert, lead, line, on_page, pieces, width, with_clock, with_kinds} {with_places})
- `text::markdown::kept::Kept` (LCOM4 2: {anchor_rows, annotate, annotation_at, annotations, apply, begin, block, block_count, block_of_line, block_of_word, block_rows, blocks_in, by_block, changed, code_part_end, code_rows, code_rows_in, code_runs, comment, comment_head, comments, count_parts, count_tail, counted, counts_changed, current_in, edges_same, edits, extend, fence_end, fences_from, finish, first_block, front_end, front_lines, is_code, keep_tail, kept_from, kept_tail, limit_now, line_count, lit_before, lit_block, live, next_changed, note_rows_in, note_tags, noted, notes_at, notes_of, now, open, own_changed, part, place_of_row, prefix, push_raw, put, put_spare, refence, rehash, rekey, rekeyed, remade, remade_now, remade_since, render, render_lit, render_stale, renders, reserve, restack, restate, resume, rewrap, row_of_line, row_of_place, rows, rows_in, run_hashes, run_of, run_text, share_owned, shift_docs, shift_notes, shifts, show_annotations, show_comments, shows_comment, skim_above, skim_before, skim_part, skim_rest, skim_to, skims, source, spared, stale, start_of, starts, state_at, sums, tags, tags_from, tags_moved, text, text_rows, text_rows_in, totals, touch, unrender, update, update_lines, view, walk, walk_change, walk_from, widened, width, window, window_at, words, wrap, wrapped_in} {id, named})
- `text::markdown::split::Parse` (LCOM4 3: {after_code, is_doc} {is_code} {light})
- `text::shared::Shared` (LCOM4 6: {and_new_line, capacity, deref, lines, place, reuse, start, trim_new_lines} {as_ref} {as_str} {eq} {fmt} {serialize})

### `graph_foreign_reads`

- `core::agent::Agent → core::app::link::AgentLink` (reads)
- `core::agent::Agent → core::terms_io::terminals::Terminals` (reads)
- `core::app::after::fn → core::agent::Agent` (reads)
- `core::app::after::fn → core::docs::Docs` (reads)
- `core::app::after::fn → keys::Keymap` (reads)
- `core::app::after::fn → setup::state::State` (reads)
- `core::app::app_config::Config → setup::config::agent_env::AgentEnv` (reads)
- `core::app::at_keys::fn → core::docs::Docs` (reads)
- `core::app::at_keys::fn → keys::Keymap` (reads)
- `core::app::attention::fn → core::agent::Agent` (reads)
- `core::app::attention::fn → core::attention::Attention` (reads)
- `core::app::attention::fn → core::docs::Docs` (reads)
- `core::app::attention::fn → core::picker::ThemePicker` (reads)
- `core::app::attention::fn → setup::config::agent_env::AgentEnv` (reads)
- `core::app::attention::fn → setup::state::State` (reads)
- `core::app::background::fn → core::agent::Agent` (reads)
- `core::app::background::fn → core::background::Background` (reads)
- `core::app::background::fn → core::transcript::thread::Thread` (reads)
- `core::app::base_pick::fn → core::docs::Docs` (reads)
- `core::app::base_pick::fn → keys::Keymap` (reads)
- `core::app::board::fn → core::agent::Agent` (reads)
- `core::app::board_deliver::fn → board::events::Msg` (reads)
- `core::app::board_deliver::fn → core::agent::Agent` (reads)
- `core::app::board_deliver::fn → core::docs::Docs` (reads)
- `core::app::board_deliver::fn → setup::state::State` (reads)
- `core::app::branch::fn → core::docs::Docs` (reads)
- `core::app::branch::fn → core::picker::ThemePicker` (reads)
- `core::app::branch::fn → setup::state::State` (reads)
- `core::app::chat::fn → core::agent::Agent` (reads)
- `core::app::chat::fn → core::chat_input::composer::Question` (reads)
- `core::app::chat::fn → core::docs::Docs` (reads)
- `core::app::chat::fn → keys::Keymap` (reads)
- `core::app::chat::fn → setup::config::agent_env::AgentEnv` (reads)
- `core::app::chat::fn → setup::state::State` (reads)
- `core::app::chat_keys::fn → core::agent::Agent` (reads)
- `core::app::chat_keys::fn → core::docs::Docs` (reads)
- `core::app::chat_keys::fn → keys::Keymap` (reads)
- `core::app::chat_keys::fn → setup::history::History` (reads)
- `core::app::chat_keys::fn → setup::state::State` (reads)
- `core::app::chat::prompt::fn → core::agent::Agent` (reads)
- `core::app::chat::prompt::fn → core::docs::Docs` (reads)
- `core::app::chip_keys::fn → keys::Keymap` (reads)
- `core::app::cli::fn → core::agent::Agent` (reads)
- `core::app::cli::fn → core::docs::Docs` (reads)
- `core::app::cli::fn → keys::Keymap` (reads)
- `core::app::cli::fn → setup::state::State` (reads)
- `core::app::cli::forks::fn → core::agent::Agent` (reads)
- `core::app::cli::forks::fn → setup::state::State` (reads)
- `core::app::cmd::fn → setup::state::State` (reads)
- `core::app::cmd::setting::Setting → setup::config::UserConfig` (reads)
- `core::app::code_nav::comments::fn → core::docs::Docs` (reads)
- `core::app::code_nav::comments::fn → core::lsp::Lsp` (reads)
- `core::app::code_nav::comments::fn → core::nav::Nav` (reads)
- `core::app::code_nav::comments::fn → text::select::Selection` (reads)
- `core::app::code_nav::hover::fn → core::agent::Agent` (reads)
- `core::app::code_nav::hover::fn → core::attention::Attention` (reads)
- `core::app::code_nav::hover::fn → core::docs::Docs` (reads)
- `core::app::code_nav::hover::fn → core::nav::hover::Name` (reads)
- `core::app::code_nav::hover::fn → core::nav::Nav` (reads)
- `core::app::code_nav::fn → core::docs::Docs` (reads)
- `core::app::code_nav::fn → core::lsp::Lsp` (reads)
- `core::app::code_nav::fn → core::nav::Nav` (reads)
- `core::app::code_nav::fn → core::nav::Landed` (reads)
- `core::app::code_nav::fn → keys::Keymap` (reads)
- `core::app::code_nav::fn → lsp::answers::Place` (reads)
- `core::app::code_nav::fn → lsp::symbols::Symbol` (reads)
- `core::app::code_nav::occurrences::fn → core::agent::Agent` (reads)
- `core::app::code_nav::occurrences::fn → core::docs::Docs` (reads)
- `core::app::code_nav::occurrences::fn → core::nav::Nav` (reads)
- `core::app::code_nav::occurrences::fn → lsp::symbols::Occurrence` (reads)
- `core::app::code_nav::search::fn → core::agent::Agent` (reads)
- `core::app::code_nav::search::fn → core::docs::Docs` (reads)
- `core::app::code_nav::search::fn → lsp::answers::Place` (reads)
- `core::app::code_nav::search::fn → setup::state::State` (reads)
- `core::app::cli::codex_hooks::fn → core::codex_trust::Start` (reads)
- `core::app::cli::codex_hooks::fn → core::codex_trust::CodexTrust` (reads)
- `core::app::cli::codex_keys::fn → keys::Keymap` (reads)
- `core::app::conflict::fn → core::agent::Agent` (reads)
- `core::app::conflict::fn → core::docs::Docs` (reads)
- `core::app::conflict::fn → core::status::Status` (reads)
- `core::app::conflict::fn → keys::Keymap` (reads)
- `core::app::count::fn → core::agent::Agent` (reads)
- `core::app::count::fn → core::docs::Docs` (reads)
- `core::app::count::fn → responsiveness::Responsiveness` (reads)
- `core::app::cursor_map::fn → core::docs::Docs` (reads)
- `core::app::date_keys::fn → keys::Keymap` (reads)
- `core::app::decor_ask::fn → core::agent::Agent` (reads)
- `core::app::decor_ask::fn → core::docs::Docs` (reads)
- `core::app::delta_ask::fn → core::docs::Docs` (reads)
- `core::app::events::fn → core::agent::Agent` (reads)
- `core::app::events::fn → core::docs::Docs` (reads)
- `core::app::events::fn → setup::state::State` (reads)
- `core::app::field_keys::fn → core::docs::Docs` (reads)
- `core::app::field_keys::fn → keys::Keymap` (reads)
- `core::app::files::fn → core::docs::Docs` (reads)
- `core::app::files::fn → docs::disk::Seen` (reads)
- `core::app::files::fn → setup::state::State` (reads)
- `core::app::files_apply::fn → core::docs::Docs` (reads)
- `core::app::files_apply::fn → keys::Keymap` (reads)
- `core::app::files_apply::fn → setup::state::State` (reads)
- `core::app::files_open::fn → core::docs::Docs` (reads)
- `core::app::files_state::Files → docs::disk::Seen` (reads)
- `core::app::files_state::Files → docs::disk::StructureNow` (reads)
- `core::app::files_state::Files → docs::notes::Note` (reads)
- `core::app::files_state::Files → docs::notes::Store` (reads)
- `core::app::files_state::Files → docs::tree::View` (reads)
- `core::app::files_state::Files → docs::tree::Tree` (reads)
- `core::app::find::fn → core::agent::Agent` (reads)
- `core::app::find::fn → core::docs::Docs` (reads)
- `core::app::find::fn → core::picker::ThemePicker` (reads)
- `core::app::find::fn → keys::Keymap` (reads)
- `core::app::find::fn → setup::config::agent_env::AgentEnv` (reads)
- `core::app::find::fn → setup::config::UserConfig` (reads)
- `core::app::find::fn → setup::state::State` (reads)
- `core::app::find::find_list::dir::fn → core::docs::Docs` (reads)
- `core::app::find::find_list::fn → core::docs::Docs` (reads)
- `core::app::find::find_list::fn → setup::state::State` (reads)
- `core::app::find::model::Find → docs::find_rules::Order` (reads)
- `core::app::find::model::Find → docs::find_rules::FindRules` (reads)
- `core::app::find::model::Find → text::field::Field` (reads)
- `core::app::fit::fn → core::docs::Docs` (reads)
- `core::app::fit::fn → setup::state::State` (reads)
- `core::app::fit::chat::fn → core::agent::Agent` (reads)
- `core::app::fit::model::fn → core::docs::Docs` (reads)
- `core::app::fit::place::fn → core::docs::Docs` (reads)
- `core::app::fit::place::fn → core::editor::geometry::Geometry` (reads)
- `core::app::fit::place::fn → core::editor::geometry::column::Column` (reads)
- `core::app::fit::place::fn → core::editor::reader_place::TextPlace` (reads)
- `core::app::float::fn → core::docs::Docs` (reads)
- `core::app::float::fn → keys::Keymap` (reads)
- `core::app::fonts::fn → keys::Keymap` (reads)
- `core::app::forks::io::fn → core::agent::Agent` (reads)
- `core::app::forks::fn → core::agent::Agent` (reads)
- `core::app::forks::fn → core::chat_input::composer::Question` (reads)
- `core::app::forks::fn → setup::state::State` (reads)
- `core::app::fresh::fn → setup::state::State` (reads)
- `core::app::chat_view::frozen::Kept → core::transcript::frozen::Frozen` (reads)
- `core::app::hold::fn → core::agent::Agent` (reads)
- `core::app::hold::fn → keys::Keymap` (reads)
- `core::app::info::fn → core::agent::Agent` (reads)
- `core::app::info::fn → core::base_pick::BasePick` (reads)
- `core::app::info::fn → core::docs::Docs` (reads)
- `core::app::info::fn → core::picker::ThemePicker` (reads)
- `core::app::info::fn → setup::config::agent_env::AgentEnv` (reads)
- `core::app::info::fn → setup::state::State` (reads)
- `core::app::input::fn → core::agent::Agent` (reads)
- `core::app::input::fn → core::docs::Docs` (reads)
- `core::app::input::fn → core::key_seq::KeySeq` (reads)
- `core::app::input::fn → core::picker::ThemePicker` (reads)
- `core::app::input::fn → keys::Keymap` (reads)
- `core::app::input::fn → music::Music` (reads)
- `core::app::input::fn → setup::state::State` (reads)
- `core::app::jumps::fn → core::docs::Docs` (reads)
- `core::app::link_open::fn → core::agent::Agent` (reads)
- `core::app::link_open::fn → core::docs::Docs` (reads)
- `core::app::link_open::fn → setup::state::State` (reads)
- `core::app::lsp::fn → core::docs::Docs` (reads)
- `core::app::lsp::fn → core::lsp::Lsp` (reads)
- `core::app::lsp::fn → setup::config::agent_env::AgentEnv` (reads)
- `core::app::lsp::fn → setup::config::UserConfig` (reads)
- `core::app::lsp::fn → setup::state::State` (reads)
- `core::app::modes::fn → core::docs::Docs` (reads)
- `core::app::modes::fn → keys::Keymap` (reads)
- `core::app::modes::fn → setup::state::State` (reads)
- `core::app::mouse::fn → core::agent::Agent` (reads)
- `core::app::mouse::fn → core::docs::Docs` (reads)
- `core::app::mouse::fn → core::picker::ThemePicker` (reads)
- `core::app::mouse::fn → setup::state::State` (reads)
- `core::app::music::fn → keys::Keymap` (reads)
- `core::app::music::fn → music::Music` (reads)
- `core::app::music::fn → setup::config::agent_env::AgentEnv` (reads)
- `core::app::new::fn → core::agent::Agent` (reads)
- `core::app::new::fn → core::docs::Docs` (reads)
- `core::app::new::fn → music::Music` (reads)
- `core::app::new::fn → setup::config::agent_env::AgentEnv` (reads)
- `core::app::new::fn → setup::config::UserConfig` (reads)
- `core::app::new::fn → setup::state::State` (reads)
- `core::app::note_tabs::fn → core::agent::Agent` (reads)
- `core::app::note_tabs::fn → core::docs::Docs` (reads)
- `core::app::note_tabs::fn → core::picker::ThemePicker` (reads)
- `core::app::note_tabs::fn → setup::state::State` (reads)
- `core::app::input::overlay_keys::fn → keys::Keymap` (reads)
- `core::app::overlays::fn → core::agent::Agent` (reads)
- `core::app::overlays::fn → core::base_pick::BasePick` (reads)
- `core::app::overlays::fn → core::codex_trust::CodexTrust` (reads)
- `core::app::overlays::fn → core::docs::Docs` (reads)
- `core::app::overlays::fn → core::picker::ThemePicker` (reads)
- `core::app::overlays::fn → core::syntax_ask::SyntaxAsk` (reads)
- `core::app::overlays::fn → core::tips::Tips` (reads)
- `core::app::overlays::fn → core::watch_limit::WatchLimit` (reads)
- `core::app::overlays::fn → music::Music` (reads)
- `core::app::overlays::fn → setup::state::State` (reads)
- `core::app::questions::fn → core::agent::Agent` (reads)
- `core::app::questions::fn → keys::Keymap` (reads)
- `core::app::read::fn → core::agent::Agent` (reads)
- `core::app::read::fn → core::docs::Docs` (reads)
- `core::app::read::fn → setup::state::State` (reads)
- `core::app::read::large::fn → core::docs::Docs` (reads)
- `core::app::rekey::fn → core::docs::Docs` (reads)
- `core::app::rekey::fn → keys::Keymap` (reads)
- `core::app::rekey::fn → setup::config::agent_env::AgentEnv` (reads)
- `core::app::say::fn → core::docs::Docs` (reads)
- `core::app::selection::fn → core::agent::Agent` (reads)
- `core::app::selection::fn → core::docs::Docs` (reads)
- `core::app::selection::fn → core::picker::ThemePicker` (reads)
- `core::app::selection::fn → keys::Keymap` (reads)
- `core::app::shown::fn → core::transcript::lay::ItemInks` (reads)
- `core::app::side_chat::fn → core::agent::Agent` (reads)
- `core::app::side_chat::fn → core::chat_input::composer::Question` (reads)
- `core::app::side_chat::fn → setup::state::State` (reads)
- `core::app::side_chat::keys::fn → core::agent::Agent` (reads)
- `core::app::side_chat::keys::fn → core::chat_input::composer::Question` (reads)
- `core::app::side_info::fn → core::agent::Agent` (reads)
- `core::app::side_info::fn → setup::state::State` (reads)
- `core::app::spec::fn → core::agent::Agent` (reads)
- `core::app::spec::fn → core::docs::Docs` (reads)
- `core::app::spec::fn → keys::Keymap` (reads)
- `core::app::spec::fn → setup::state::State` (reads)
- `core::app::step::fn → keys::Keymap` (reads)
- `core::app::steps::fn → core::agent::Agent` (reads)
- `core::app::steps::fn → core::docs::Docs` (reads)
- `core::app::steps::fn → setup::state::State` (reads)
- `core::app::sub::fn → core::agent::Agent` (reads)
- `core::app::sub::fn → core::docs::Docs` (reads)
- `core::app::sub::fn → setup::state::State` (reads)
- `core::app::syntax_question::fn → core::agent::Agent` (reads)
- `core::app::syntax_question::fn → core::syntax_ask::SyntaxAsk` (reads)
- `core::app::syntax_question::fn → keys::Keymap` (reads)
- `core::app::syntax_question::fn → setup::config::agent_env::AgentEnv` (reads)
- `core::app::syntax_question::fn → setup::config::UserConfig` (reads)
- `core::app::note_tabs::colors::fn → core::docs::Docs` (reads)
- `core::app::note_tabs::colors::fn → setup::state::State` (reads)
- `core::app::tasks::fn → core::docs::Docs` (reads)
- `core::app::terminal::fn → core::agent::Agent` (reads)
- `core::app::terminal::fn → core::docs::Docs` (reads)
- `core::app::terminal::fn → core::picker::ThemePicker` (reads)
- `core::app::terminal::fn → keys::Keymap` (reads)
- `core::app::terminal::fn → session::output::Output` (reads)
- `core::app::terminal_mouse::fn → core::agent::Agent` (reads)
- `core::app::terminal_mouse::fn → core::picker::ThemePicker` (reads)
- `core::app::tips::fn → keys::Keymap` (reads)
- `core::app::tips::fn → music::Music` (reads)
- `core::app::tips::fn → setup::config::agent_env::AgentEnv` (reads)
- `core::app::chip_keys::tools::fn → core::agent::Agent` (reads)
- `core::app::chip_keys::tools::fn → core::docs::Docs` (reads)
- `core::app::chat_view::transcript::Transcript → text::softstop::SoftStop` (reads)
- `core::app::transcript_mouse::fn → core::agent::Agent` (reads)
- `core::app::tree::fn → core::agent::Agent` (reads)
- `core::app::tree::fn → core::docs::Docs` (reads)
- `core::app::tree::fn → keys::Keymap` (reads)
- `core::app::tree::fn → setup::state::State` (reads)
- `core::app::undo::fn → core::docs::Docs` (reads)
- `core::app::undo::fn → keys::Keymap` (reads)
- `core::app::version::fn → core::docs::Docs` (reads)
- `core::app::version::fn → setup::state::State` (reads)
- `core::app::wake::fn → core::agent::Agent` (reads)
- `core::app::wake::fn → core::attention::Attention` (reads)
- `core::app::wake::fn → core::background::Background` (reads)
- `core::app::wake::fn → core::docs::Docs` (reads)
- `core::app::wake::fn → core::status::Status` (reads)
- `core::app::watch_limit::fn → core::agent::Agent` (reads)
- `core::app::watch_limit::fn → core::watch_limit::WatchLimit` (reads)
- `core::app::watch_limit::fn → keys::Keymap` (reads)
- `core::app::worktree::fn → core::agent::Agent` (reads)
- `core::app::worktree::fn → core::docs::Docs` (reads)
- `core::app::worktree::fn → keys::Keymap` (reads)
- `core::app::worktree::fn → setup::state::State` (reads)
- `core::app::write::fn → core::docs::Docs` (reads)
- `core::app::write::fn → keys::Keymap` (reads)
- `core::app::write_large::fn → core::docs::large::draft::Waiting` (reads)
- `core::app::write_large::fn → core::docs::Docs` (reads)
- `core::app::write_large::fn → core::status::Status` (reads)
- `core::app::write_rows::fn → core::docs::Docs` (reads)
- `core::attention::Attention → setup::config::UserConfig` (reads)
- `core::base_pick::fn → text::field::Field` (reads)
- `core::base_pick::window::Window → text::field::Field` (reads)
- `core::board_link::BoardLink → board::state::State` (reads)
- `core::chat_input::composer::Composer → setup::history::Sent` (reads)
- `core::chat_input::composer::Composer → setup::state::InputDraft` (reads)
- `core::chat_input::composer::Composer → text::editor::Editor` (reads)
- `core::docs::large::answer::fn → text::windows::Read` (reads)
- `core::docs::large::draft::Written → text::windows::index::LineIndex` (reads)
- `core::docs::large::draft::Draft → text::windows::edits::Edits` (reads)
- `core::docs::large::draft::Draft → text::windows::index::LineIndex` (reads)
- `core::docs::large::owner::Large → text::windows::Shape` (reads)
- `core::docs::large::owner::Large → text::windows::Read` (reads)
- `core::docs::loads::fn → core::app::files_state::Files` (reads)
- `core::docs::loads::fn → core::app::writes::Writes` (reads)
- `core::docs::Docs → core::app::conflicts::Conflicts` (reads)
- `core::docs::Docs → core::app::files_state::Files` (reads)
- `core::docs::Docs → core::app::writes::Writes` (reads)
- `core::docs::Docs → core::editor::writer::Writer` (reads)
- `core::editor::edits::fn → text::editor::Editor` (reads)
- `core::editor::geometry::Document → text::markdown::kept::Kept` (reads)
- `core::editor::geometry::make::fn → text::markdown::kept::sums::Remade` (reads)
- `core::editor::reader::Reader → text::softstop::SoftStop` (reads)
- `core::editor::writer::Writer → text::editor::Editor` (reads)
- `core::jobs::Jobs → core::recaps::Recaps` (reads)
- `core::lsp::shows::fn → lsp::entry::Language` (reads)
- `core::tabs::Tabs → setup::doc_tabs::Tabs` (reads)
- `core::tabs::Tabs → setup::state::LastDoc` (reads)
- `core::tabs::history::History → setup::doc_tabs::History` (reads)
- `core::terms_io::terminals::Terminals → session::facts::News` (reads)
- `core::transcript::lay::fn → text::ink::Row` (reads)
- `core::transcript::lay::ItemInks → text::decor::chat::Code` (reads)
- `core::transcript::lay::after::fn → agent::ToolInfo` (reads)
- `core::transcript::lay::steps::fn → agent::ToolState` (reads)
- `core::transcript::lay::steps::fn → agent::ToolInfo` (reads)
- `core::ui::back_button::fn → core::docs::Docs` (reads)
- `core::ui::background::fn → core::background::Background` (reads)
- `core::ui::caret::fn → core::docs::Docs` (reads)
- `core::ui::chat::fn → core::agent::Agent` (reads)
- `core::ui::chat::fn → core::docs::Docs` (reads)
- `core::ui::chat::fn → keys::Keymap` (reads)
- `core::ui::chat::fn → setup::state::State` (reads)
- `core::ui::chat_plan::fn → core::agent::Agent` (reads)
- `core::ui::cli::fn → core::agent::Agent` (reads)
- `core::ui::cli::fn → core::attention::Attention` (reads)
- `core::ui::cli::fn → core::background::Background` (reads)
- `core::ui::cli::fn → core::status::Status` (reads)
- `core::ui::cli::fn → keys::Keymap` (reads)
- `core::ui::code_hover::fn → core::docs::Docs` (reads)
- `core::ui::codex_trust::fn → keys::Keymap` (reads)
- `core::ui::conflict::fn → core::docs::Docs` (reads)
- `core::ui::delta_pane::fn → core::docs::Docs` (reads)
- `core::ui::find::fn → core::docs::Docs` (reads)
- `core::ui::find::fn → docs::grep::Snippet` (reads)
- `core::ui::find_query::fn → core::docs::Docs` (reads)
- `core::ui::find_symbols::fn → core::docs::Docs` (reads)
- `core::ui::find_symbols::fn → lsp::symbols::Symbol` (reads)
- `core::ui::float::fn → core::docs::Docs` (reads)
- `core::ui::float::fn → keys::Keymap` (reads)
- `core::ui::layers::fn → core::docs::Docs` (reads)
- `core::ui::layout::fn → core::agent::Agent` (reads)
- `core::ui::layout::fn → core::attention::Attention` (reads)
- `core::ui::layout::fn → core::docs::Docs` (reads)
- `core::ui::layout::fn → core::picker::ThemePicker` (reads)
- `core::ui::layout::fn → core::version::Update` (reads)
- `core::ui::layout::fn → docs::notes::Note` (reads)
- `core::ui::layout::fn → music::Music` (reads)
- `core::ui::layout::fn → setup::config::agent_env::AgentEnv` (reads)
- `core::ui::layout::fn → setup::state::State` (reads)
- `core::ui::memo::fn → docs::notes::Note` (reads)
- `core::ui::fn → core::docs::Docs` (reads)
- `core::ui::overlays::fn → core::docs::Docs` (reads)
- `core::ui::overlays::fn → core::help::KeyHelp` (reads)
- `core::ui::overlays::fn → core::picker::ThemePicker` (reads)
- `core::ui::overlays::fn → keys::Keymap` (reads)
- `core::ui::paint::fn → keys::Keymap` (reads)
- `core::ui::read::fn → core::agent::Agent` (reads)
- `core::ui::read::fn → core::docs::Docs` (reads)
- `core::ui::read::fn → docs::notes::Note` (reads)
- `core::ui::read::fn → keys::Keymap` (reads)
- `core::ui::read::fn → setup::state::State` (reads)
- `core::ui::read_large::fn → core::docs::Docs` (reads)
- `core::ui::read_plan::fn → core::docs::Docs` (reads)
- `core::ui::read_plan::fn → docs::notes::Note` (reads)
- `core::ui::read_window::fn → text::decor::Decor` (reads)
- `core::ui::read_window::fn → text::markdown::kept::view::BlockView` (reads)
- `core::ui::rekey::fn → keys::Keymap` (reads)
- `core::ui::review::fn → core::agent::Agent` (reads)
- `core::ui::review::fn → docs::notes::Note` (reads)
- `core::ui::screen::fn → core::agent::Agent` (reads)
- `core::ui::screen::fn → core::docs::Docs` (reads)
- `core::ui::side_tabs::fn → core::agent::Agent` (reads)
- `core::ui::status::fn → core::agent::Agent` (reads)
- `core::ui::status::fn → core::docs::Docs` (reads)
- `core::ui::status::fn → core::picker::ThemePicker` (reads)
- `core::ui::status::fn → core::status::Status` (reads)
- `core::ui::status::fn → core::tips::Tips` (reads)
- `core::ui::status::fn → keys::Keymap` (reads)
- `core::ui::status::fn → setup::state::State` (reads)
- `core::ui::thread::fn → core::agent::Agent` (reads)
- `core::ui::tree::fn → core::agent::Agent` (reads)
- `core::ui::tree::fn → core::docs::Docs` (reads)
- `core::ui::tree::fn → docs::tree::Row` (reads)
- `core::ui::tree::fn → setup::state::State` (reads)
- `core::ui::tree_strip::fn → core::docs::Docs` (reads)
- `core::ui::watch_limit::fn → keys::Keymap` (reads)
- `core::ui::write::fn → core::agent::Agent` (reads)
- `core::ui::write::fn → core::docs::Docs` (reads)
- `core::ui::write::write_shown::fn → core::docs::Docs` (reads)
- `core::ui::write::write_window::fn → text::decor::Decor` (reads)
- `core::ui::write::write_window::fn → text::ink::Row` (reads)
- `core::ui::write::write_window::fn → text::markdown::kept::Kept` (reads)
- `core::ui::write::write_window::fn → text::markdown::kept::live::Live` (reads)
- `core::ui::write::write_window::fn → text::markdown::kept::view::BlockView` (reads)
- `core::ui::write::write_window::fn → text::markdown::Rendered` (reads)
- `core::ui::write::write_window::Part → text::markdown::kept::live::Live` (reads)
- `core::ui::write::write_window::Part → text::markdown::kept::view::BlockView` (reads)
- `core::work::image_names::fn → core::agent::Agent` (reads)
- `core::work::meta::fn → core::docs::Docs` (reads)
- `core::work::fn → core::docs::Docs` (reads)
- `core::work::fn → setup::state::State` (reads)
- `core::work::names::fn → core::agent::Agent` (reads)
- `core::work::names::fn → setup::state::State` (reads)
- `core::work::recap::fn → core::agent::Agent` (reads)
- `core::work::recap::fn → core::docs::Docs` (reads)
- `core::work::recap::fn → docs::disk::RecapInput` (reads)
- `core::work::recap::fn → setup::state::State` (reads)
- `core::work::review::fn → core::agent::Agent` (reads)
- `core::work::review::fn → core::docs::Docs` (reads)
- `core::work::review::fn → keys::Keymap` (reads)
- `core::work::title::fn → core::agent::Agent` (reads)
- `core::work::title::fn → core::docs::Docs` (reads)
- `core::work::title::fn → core::titles::TitleJob` (reads)
- `docs::notes::Note → text::shared::Shared` (reads)
- `main::fn → core::app::app_config::Config` (reads)
- `main::fn → setup::config::agent_env::AgentEnv` (reads)
- `music::Music → setup::config::UserConfig` (reads)
- `runtime::disk_look::fn → docs::disk::Look` (reads)
- `runtime::driver::Driver → core::app::app_config::Config` (reads)
- `runtime::driver::Driver → core::app::App` (reads)
- `runtime::driver::Driver → core::background::Background` (reads)
- `runtime::driver::Driver → core::shared::At` (reads)
- `runtime::driver::Driver → setup::config::agent_env::AgentEnv` (reads)
- `runtime::driver::Driver → telemetry::Telemetry` (reads)
- `runtime::exit::fn → core::app::App` (reads)
- `runtime::exit::fn → core::docs::Docs` (reads)
- `runtime::find::fn → text::code_kinds::CodeKinds` (reads)
- `runtime::find::pages::Look → docs::grep::Ask` (reads)
- `runtime::find::worker::State → text::code_kinds::CodeKinds` (reads)
- `runtime::guard::Asked → core::app::cmd::Cmd` (reads)
- `runtime::link_resolve::fn → docs::link_find::Bases` (reads)
- `runtime::lsp_servers::Servers → core::lsp::Key` (reads)
- `runtime::lsp_servers::Servers → core::lsp::Run` (reads)
- `runtime::lsp_servers::Servers → core::lsp::Wanted` (reads)
- `runtime::perform_files::fn → core::app::link_open::LinkAsk` (reads)
- `runtime::perform_files::fn → text::decor::delta::DiffAsk` (reads)
- `runtime::pointer::fn → text::select::Selection` (reads)
- `runtime::range_read::fn → core::docs::large::Stamp` (reads)
- `runtime::range_read::fn → core::docs::large::Check` (reads)
- `runtime::range_scan::fn → core::docs::large::Stamp` (reads)
- `runtime::range_scan::fn → core::docs::large::Scan` (reads)
- `runtime::range_scan::fn → text::windows::index::LineIndex` (reads)
- `runtime::range_scan::Going → text::windows::index::LineIndex` (reads)
- `runtime::services::Services → music::Player` (reads)
- `runtime::services::Services → session::Sessions` (reads)
- `runtime::services::Services → telemetry::Telemetry` (reads)
- `runtime::sources::BoardEye → core::board_link::BoardWatch` (reads)
- `runtime::syntax_load::Loader → text::syntaxes::Syntaxes` (reads)
- `runtime::tab_whose::fn → core::tabs::whose::Files` (reads)
- `runtime::terminal::fn → core::app::App` (reads)
- `runtime::terminal::caret::fn → core::ui::caret::Caret` (reads)
- `runtime::terminal::frame::fn → core::app::App` (reads)
- `runtime::terminal::start::fn → core::app::app_config::Config` (reads)
- `runtime::terminal::start::fn → core::app::App` (reads)
- `runtime::tree_walk::Walk → docs::tree::scan::Scan` (reads)
- `runtime::tree_watch::fn → docs::tree::scan::Scan` (reads)
- `runtime::tree_watch::Known → docs::tree::scan::Scan` (reads)
- `setup::config::lsp_choice::fn → lsp::entry::Entry` (reads)
- `setup::config::lsp_write::fn → lsp::entry::Entry` (reads)
- `setup::doctor::lsp::fn → lsp::entry::Language` (reads)
- `text::highlight::Kind → core::ui::theme::Theme` (reads)
- `text::ink::Hue → core::ui::theme::Theme` (reads)

### `graph_core_to_io`

- `core::agent::Agent → agent::api::ask::fn` (uses)
- `core::agent::Agent → agent::Attachment` (uses)
- `core::agent::Agent → agent::Cmd` (uses)
- `core::agent::Msg → agent::Command` (has)
- `core::app::after::fn → setup::state::State` (reads)
- `core::app::app_config::Config → setup::config::agent_env::AgentEnv` (has, reads)
- `core::app::app_config::Config → setup::config::notes::NotesRepo` (has)
- `core::app::at_keys::fn → agent::Attachment` (uses)
- `core::app::attention::fn → setup::config::agent_env::AgentEnv` (reads)
- `core::app::attention::fn → setup::state::State` (reads)
- `core::app::background::fn → procs::Proc` (uses)
- `core::app::background::fn → procs::fn` (uses)
- `core::app::background::fn → session::shells::fn` (uses)
- `core::app::base_pick::fn → docs::tree::base::fn` (uses)
- `core::app::base_pick::fn → docs::tree::base::Answer` (uses)
- `core::app::base_pick::fn → docs::tree::View` (uses)
- `core::app::board::fn → board::beats::SessionInfo` (uses)
- `core::app::board_deliver::fn → agent::questions::Question` (uses)
- `core::app::board_deliver::fn → board::deliver::fn` (uses)
- `core::app::board_deliver::fn → board::events::Msg` (reads, uses)
- `core::app::board_deliver::fn → board::ids::fn` (uses)
- `core::app::board_deliver::fn → session::messages::fn` (uses)
- `core::app::board_deliver::fn → setup::state::State` (reads)
- `core::app::branch::fn → docs::tree::worktree::fn` (uses)
- `core::app::branch::fn → setup::state::State` (reads)
- `core::app::branch::fn → setup::state::LastDoc` (uses)
- `core::app::chat::fn → agent::Attachment` (uses)
- `core::app::chat::fn → setup::config::agent_env::AgentEnv` (reads)
- `core::app::chat::fn → setup::state::State` (reads)
- `core::app::chat_keys::fn → setup::history::History` (reads)
- `core::app::chat_keys::fn → setup::state::State` (reads)
- `core::app::chat_pane::ChatPane → agent::Attachment` (uses)
- `core::app::chat_pane::ChatPane → agent::Command` (has, uses)
- `core::app::chat_pane::ChatPane → setup::state::InputDraft` (has, uses)
- `core::app::chat_pane::Msg → agent::Command` (has)
- `core::app::chat_pane::Msg → setup::state::InputDraft` (has)
- `core::app::cli::fn → session::keys::fn` (uses)
- `core::app::cli::fn → session::messages::Message` (uses)
- `core::app::cli::fn → session::messages::fn` (uses)
- `core::app::cli::fn → session::Command` (uses)
- `core::app::cli::fn → session::fn` (uses)
- `core::app::cli::fn → setup::state::State` (reads)
- `core::app::cli::forks::fn → board::ids::fn` (uses)
- `core::app::cli::forks::fn → setup::state::State` (reads)
- `core::app::cmd::Cmd → agent::api::ask::fn` (has)
- `core::app::cmd::Cmd → agent::api::Api` (has)
- `core::app::cmd::Cmd → agent::Cmd` (has)
- `core::app::cmd::Cmd → docs::disk::Look` (has)
- `core::app::cmd::Cmd → docs::disk::Source` (has)
- `core::app::cmd::Cmd → docs::tree::base::Ask` (has)
- `core::app::cmd::Cmd → docs::tree::scan::Scan` (has)
- `core::app::cmd::Cmd → music::Ask` (has)
- `core::app::cmd::Cmd → setup::config::profile::Kind` (has)
- `core::app::cmd::Cmd → setup::config::repo_file::Sources` (has)
- `core::app::cmd::Cmd → telemetry::Event` (has)
- `core::app::cmd::FindCmd → docs::grep::Ask` (has)
- `core::app::cmd::FindCmd → docs::grep::DirAsk` (has)
- `core::app::cmd::FindCmd → setup::config::repo_file::Sources` (has)
- `core::app::cmd::fn → setup::state::State` (reads)
- `core::app::cmd::setting::Setting → setup::config::UserConfig` (reads, uses)
- `core::app::code_nav::comments::fn → lsp::client::Answer` (uses)
- `core::app::code_nav::hover::fn → lsp::client::Kind` (uses)
- `core::app::code_nav::hover::fn → lsp::client::Answer` (uses)
- `core::app::code_nav::fn → lsp::answers::Place` (reads, uses)
- `core::app::code_nav::fn → lsp::client::Kind` (uses)
- `core::app::code_nav::fn → lsp::client::Answer` (uses)
- `core::app::code_nav::fn → lsp::symbols::Symbol` (reads, uses)
- `core::app::code_nav::occurrences::fn → lsp::client::Kind` (uses)
- `core::app::code_nav::occurrences::fn → lsp::client::Answer` (uses)
- `core::app::code_nav::occurrences::fn → lsp::symbols::Access` (uses)
- `core::app::code_nav::occurrences::fn → lsp::symbols::Occurrence` (reads, uses)
- `core::app::code_nav::search::fn → lsp::answers::Place` (reads, uses)
- `core::app::code_nav::search::fn → lsp::client::Kind` (uses)
- `core::app::code_nav::search::fn → lsp::client::Answer` (uses)
- `core::app::code_nav::search::fn → lsp::symbols::Symbol` (uses)
- `core::app::code_nav::search::fn → setup::state::State` (reads)
- `core::app::cli::codex_hooks::fn → session::codex_hooks::fn` (uses)
- `core::app::cli::codex_hooks::fn → setup::answers::fn` (uses)
- `core::app::conflict::fn → agent::api::ask::fn` (uses)
- `core::app::conflict::fn → docs::disk::Stamp` (uses)
- `core::app::conflicts::Conflicts → docs::disk::Stamp` (has, uses)
- `core::app::conflicts::Msg → docs::disk::Stamp` (has)
- `core::app::count::fn → telemetry::Trigger` (uses)
- `core::app::events::fn → agent::Event` (uses)
- `core::app::events::fn → setup::state::State` (reads)
- `core::app::files::fn → docs::disk::Look` (uses)
- `core::app::files::fn → docs::disk::Seen` (reads, uses)
- `core::app::files::fn → docs::disk::StructureNow` (uses)
- `core::app::files::fn → docs::notes::Note` (uses)
- `core::app::files::fn → setup::state::State` (reads)
- `core::app::files_apply::fn → setup::state::State` (reads)
- `core::app::files_state::disk::Watch → docs::disk::Stamp` (uses)
- `core::app::files_state::files_msg::Msg → docs::disk::Seen` (has)
- `core::app::files_state::files_msg::Msg → docs::disk::StructureNow` (has)
- `core::app::files_state::files_msg::Msg → docs::notes::Note` (has)
- `core::app::files_open::fn → docs::notes::Note` (uses)
- `core::app::files_state::Files → docs::disk::Seen` (reads, uses)
- `core::app::files_state::Files → docs::disk::StructureNow` (reads, uses)
- `core::app::files_state::Files → docs::notes::Note` (has, reads, uses)
- `core::app::files_state::Files → docs::notes::Store` (has, reads, uses)
- `core::app::files_state::Files → docs::notes::fn` (uses)
- `core::app::files_state::Files → docs::structure::fn` (uses)
- `core::app::files_state::Files → docs::structure::Structure` (uses)
- `core::app::files_state::Files → docs::tree::Kind` (uses)
- `core::app::files_state::Files → docs::tree::View` (reads, uses)
- `core::app::files_state::Files → docs::tree::Row` (uses)
- `core::app::files_state::Files → docs::tree::Tree` (has, reads, uses)
- `core::app::files_state::Files → docs::tree::scan::Scan` (uses)
- `core::app::files_state::Files → docs::tree::scan::Scanned` (uses)
- `core::app::files_state::Files → docs::tree::worktree::fn` (uses)
- `core::app::files_state::Files → docs::tree::worktree::ChangeKind` (uses)
- `core::app::files_state::Files → setup::state::fn` (uses)
- `core::app::find::fn → docs::find_rules::FindRules` (uses)
- `core::app::find::fn → setup::config::agent_env::AgentEnv` (reads)
- `core::app::find::fn → setup::config::UserConfig` (reads, uses)
- `core::app::find::fn → setup::state::State` (reads)
- `core::app::find::fn → setup::state::Opened` (uses)
- `core::app::find::find_list::fn → docs::find_member::fn` (uses)
- `core::app::find::find_list::fn → docs::find_rules::Order` (uses)
- `core::app::find::find_list::fn → docs::grep::Out` (uses)
- `core::app::find::find_list::fn → setup::state::State` (reads)
- `core::app::find::model::FindItem → docs::grep::Snippet` (has)
- `core::app::find::model::Find → docs::find_member::fn` (uses)
- `core::app::find::model::Find → docs::find_rules::Order` (has, reads, uses)
- `core::app::find::model::Find → docs::find_rules::FindRules` (has, reads, uses)
- `core::app::find::model::Find → docs::grep::fn` (uses)
- `core::app::find::model::Find → docs::grep::Snippet` (uses)
- `core::app::find::model::Find → docs::grep::Hit` (has, uses)
- `core::app::find::model::Find → docs::grep::Ask` (uses)
- `core::app::find::model::Find → docs::grep::DirAsk` (uses)
- `core::app::find::model::Find → docs::grep::Out` (uses)
- `core::app::find::model::Find → docs::notes::Note` (has, uses)
- `core::app::find::model::Find → docs::search::fn` (uses)
- `core::app::find::model::find_msg::Msg → docs::find_rules::FindRules` (has)
- `core::app::find::model::find_msg::Msg → docs::grep::Out` (has)
- `core::app::find::model::find_msg::Msg → docs::notes::Note` (has)
- `core::app::find::model::find_msg::Msg → lsp::symbols::Symbol` (has)
- `core::app::find::model::find_msg::Msg → setup::config::repo_file::Sources` (has)
- `core::app::find::model::find_msg::fn → docs::grep::fn` (uses)
- `core::app::find::model::find_rank::Searched → docs::grep::Ask` (has)
- `core::app::find::model::find_symbols::Symbols → lsp::symbols::Symbol` (has, uses)
- `core::app::find::model::find_symbols::Msg → lsp::symbols::Symbol` (has)
- `core::app::fit::fn → setup::state::State` (reads)
- `core::app::fonts::model::FontTip → setup::fonts::catalog::fn` (uses)
- `core::app::fonts::model::FontTip → setup::fonts::Font` (has, uses)
- `core::app::forks::io::ForkEdit → agent::Choice` (has)
- `core::app::forks::io::fn → board::ids::fn` (uses)
- `core::app::forks::fn → agent::DiffView` (uses)
- `core::app::forks::fn → agent::Choice` (uses)
- `core::app::forks::fn → board::ids::fn` (uses)
- `core::app::forks::fn → setup::state::State` (reads)
- `core::app::fresh::fn → setup::state::State` (reads)
- `core::app::info::fn → docs::notes::Note` (uses)
- `core::app::info::fn → docs::tree::View` (uses)
- `core::app::info::fn → session::Command` (uses)
- `core::app::info::fn → setup::config::agent_env::AgentEnv` (reads)
- `core::app::info::fn → setup::config::profile::Profile` (uses)
- `core::app::info::fn → setup::config::profile::fn` (uses)
- `core::app::info::fn → setup::config::profile::Names` (uses)
- `core::app::info::fn → setup::state::State` (reads)
- `core::app::input::fn → music::Music` (reads)
- `core::app::input::fn → setup::state::State` (reads)
- `core::app::jumps::fn → setup::state::LastDoc` (uses)
- `core::app::key_hints::fn → agent::api::ask::fn` (uses)
- `core::app::key_hints::fn → setup::config::profile::Names` (uses)
- `core::app::link::AgentLink → agent::api::ask::fn` (has, uses)
- `core::app::link::AgentLink → agent::api::Api` (uses)
- `core::app::link::ApiState → agent::api::Api` (has)
- `core::app::link::Msg → agent::api::ask::fn` (has)
- `core::app::link::Msg → agent::api::Api` (has)
- `core::app::link::Msg → agent::Cmd` (has)
- `core::app::link_open::fn → docs::link_find::Opening` (uses)
- `core::app::link_open::fn → lsp::client::Kind` (uses)
- `core::app::link_open::fn → setup::state::State` (reads)
- `core::app::lsp::fn → lsp::client::Kind` (uses)
- `core::app::lsp::fn → lsp::client::Cmd` (uses)
- `core::app::lsp::fn → lsp::client::Answer` (uses)
- `core::app::lsp::fn → lsp::entry::fn` (uses)
- `core::app::lsp::fn → setup::config::agent_env::AgentEnv` (reads)
- `core::app::lsp::fn → setup::config::UserConfig` (reads, uses)
- `core::app::lsp::fn → setup::state::State` (reads)
- `core::app::App → music::Music` (has)
- `core::app::App → setup::state::State` (has)
- `core::app::modes::fn → docs::tree::View` (uses)
- `core::app::modes::fn → setup::state::State` (reads)
- `core::app::mouse::fn → setup::state::State` (reads)
- `core::app::msg::Msg → agent::api::ask::fn` (has)
- `core::app::msg::Msg → agent::api::Api` (has)
- `core::app::msg::Msg → agent::Event` (has)
- `core::app::msg::Msg → docs::disk::Seen` (has)
- `core::app::msg::Msg → docs::disk::StructureNow` (has)
- `core::app::msg::Msg → docs::disk::RecapInput` (has)
- `core::app::msg::Msg → docs::disk::Opened` (has)
- `core::app::msg::Msg → docs::grep::Out` (has)
- `core::app::msg::Msg → docs::link_find::Opening` (has)
- `core::app::msg::Msg → docs::notes::Note` (has)
- `core::app::msg::Msg → docs::tree::base::AtBase` (has)
- `core::app::msg::Msg → docs::tree::base::Answer` (has)
- `core::app::msg::Msg → docs::tree::scan::Scanned` (has)
- `core::app::msg::Msg → procs::Proc` (has)
- `core::app::msg::Msg → session::facts::News` (has)
- `core::app::msg::Msg → session::facts::Snap` (has)
- `core::app::music::fn → music::Music` (reads)
- `core::app::music::fn → setup::config::agent_env::AgentEnv` (reads)
- `core::app::new::Saved → setup::logs::Logs` (has)
- `core::app::new::Saved → setup::state::State` (has)
- `core::app::new::fn → agent::api::Api` (uses)
- `core::app::new::fn → docs::notes::Store` (uses)
- `core::app::new::fn → music::Music` (reads, uses)
- `core::app::new::fn → setup::answers::fn` (uses)
- `core::app::new::fn → setup::codex_trust::fn` (uses)
- `core::app::new::fn → setup::config::agent_env::AgentEnv` (reads)
- `core::app::new::fn → setup::config::UserConfig` (reads, uses)
- `core::app::new::fn → setup::config::profile::fn` (uses)
- `core::app::new::fn → setup::state::State` (reads)
- `core::app::note_tabs::fn → docs::disk::Source` (uses)
- `core::app::note_tabs::fn → setup::state::State` (reads, uses)
- `core::app::note_tabs::fn → setup::state::LastDoc` (uses)
- `core::app::overlays::fn → music::Music` (reads)
- `core::app::overlays::fn → setup::state::State` (reads)
- `core::app::cmd::own_text::OwnText → setup::logs::Logs` (has)
- `core::app::peek::Peek → docs::notes::Note` (has, uses)
- `core::app::peek::Msg → docs::notes::Note` (has)
- `core::app::questions::fn → agent::questions::Question` (uses)
- `core::app::read::fn → setup::state::State` (reads)
- `core::app::rekey::fn → setup::config::agent_env::AgentEnv` (reads)
- `core::app::rekey::model::Rekey → agent::api::Api` (has, uses)
- `core::app::rekey::model::Msg → agent::api::Api` (has)
- `core::app::selection::fn → docs::search::fn` (uses)
- `core::app::side_chat::fn → agent::Attachment` (uses)
- `core::app::side_chat::fn → setup::state::State` (reads)
- `core::app::side_info::fn → setup::state::State` (reads)
- `core::app::spec::fn → setup::state::State` (reads)
- `core::app::steps::fn → docs::disk::Source` (uses)
- `core::app::steps::fn → setup::state::State` (reads)
- `core::app::sub::Sub → docs::disk::Look` (has)
- `core::app::sub::Sub → docs::tree::scan::Scan` (has)
- `core::app::sub::fn → setup::state::State` (reads)
- `core::app::syntax_question::fn → setup::config::agent_env::AgentEnv` (reads)
- `core::app::syntax_question::fn → setup::config::UserConfig` (reads, uses)
- `core::app::note_tabs::colors::fn → setup::state::State` (reads)
- `core::app::target::Target → docs::tree::View` (has)
- `core::app::terminal::fn → session::keys::fn` (uses)
- `core::app::terminal::fn → session::output::Output` (reads, uses)
- `core::app::terminal::fn → session::shells::fn` (uses)
- `core::app::terminal_mouse::fn → session::keys::fn` (uses)
- `core::app::terminal_mouse::fn → session::mouse::fn` (uses)
- `core::app::tips::fn → music::State` (uses)
- `core::app::tips::fn → music::Music` (reads)
- `core::app::tips::fn → setup::config::agent_env::AgentEnv` (reads)
- `core::app::tree::fn → agent::Attachment` (uses)
- `core::app::tree::fn → docs::tree::View` (uses)
- `core::app::tree::fn → setup::state::State` (reads)
- `core::app::files_state::tree_msg::Msg → docs::tree::View` (has)
- `core::app::files_state::tree_msg::Msg → docs::tree::scan::Scanned` (has)
- `core::app::version::fn → docs::disk::Source` (uses)
- `core::app::version::fn → docs::notes::Note` (uses)
- `core::app::version::fn → docs::tree::worktree::fn` (uses)
- `core::app::version::fn → setup::state::State` (reads)
- `core::app::version::fn → setup::state::LastDoc` (uses)
- `core::app::wake::fn → session::State` (uses)
- `core::app::wake::fn → session::fn` (uses)
- `core::app::work::Work → docs::tree::base::BaseSaid` (uses)
- `core::app::work::Work → docs::tree::base::AtBase` (has, uses)
- `core::app::work::work_msg::Msg → docs::tree::base::AtBase` (has)
- `core::app::worktree::fn → session::State` (uses)
- `core::app::worktree::fn → setup::state::State` (reads)
- `core::app::writes::base::fn → docs::notes::sums::fn` (uses)
- `core::app::writes::writes_msg::SavedLogs → setup::logs::Logs` (has)
- `core::app::writes::writes_msg::fn → setup::logs::Logs` (uses)
- `core::attention::Attention → session::shells::fn` (uses)
- `core::attention::Attention → setup::config::UserConfig` (reads, uses)
- `core::background::Background → procs::Proc` (uses)
- `core::background::Background → procs::fn` (uses)
- `core::background::Background → session::fn` (uses)
- `core::background::Msg → procs::Proc` (has)
- `core::base_pick::BasePick → docs::tree::base::Found` (uses)
- `core::base_pick::BasePick → docs::tree::base::fn` (uses)
- `core::base_pick::BasePick → docs::tree::base::Ask` (uses)
- `core::base_pick::BasePick → docs::tree::base::Answer` (uses)
- `core::base_pick::Msg → docs::tree::base::Answer` (has)
- `core::base_pick::Out → docs::tree::base::Ask` (has)
- `core::base_pick::window::Window → docs::tree::base::Ask` (uses)
- `core::board_link::cmd::BoardAsk → board::events::Event` (has, uses)
- `core::board_link::cmd::Again → board::events::Event` (has)
- `core::board_link::msg::Out → board::events::Msg` (has)
- `core::board_link::BoardNews → board::events::Line` (has)
- `core::board_link::BoardWatch → board::beats::SessionInfo` (has)
- `core::board_link::BoardLink → board::events::Msg` (uses)
- `core::board_link::BoardLink → board::events::How` (uses)
- `core::board_link::BoardLink → board::events::Event` (uses)
- `core::board_link::BoardLink → board::fn` (uses)
- `core::board_link::BoardLink → board::state::State` (has, reads, uses)
- `core::board_link::BoardLink → board::state_posts::End` (uses)
- `core::chat_input::composer::Composer → agent::Attachment` (has, uses)
- `core::chat_input::composer::Composer → agent::Command` (uses)
- `core::chat_input::composer::Composer → docs::disk::Opened` (uses)
- `core::chat_input::composer::Composer → setup::history::Sent` (reads, uses)
- `core::chat_input::composer::Composer → setup::history::SavedChip` (uses)
- `core::chat_input::composer::Composer → setup::state::InputDraft` (reads, uses)
- `core::chat_input::composer::Composer → setup::state::DraftChip` (uses)
- `core::chat_input::composer_msg::Msg → agent::Attachment` (has)
- `core::chat_input::composer_msg::Msg → agent::Command` (has)
- `core::chat_input::composer_msg::Msg → setup::state::InputDraft` (has)
- `core::chat_input::composer_msg::Out → agent::Attachment` (has)
- `core::chat_input::composer::slash::Slash → agent::Command` (has)
- `core::chat_input::composer::slash::fn → agent::Command` (uses)
- `core::chat_input::window::Msg → docs::disk::Opened` (has)
- `core::chat_input::Msg → setup::history::Sent` (has)
- `core::docs::loads::fn → docs::notes::Note` (uses)
- `core::docs::Docs → setup::logs::Logs` (has, uses)
- `core::docs::Msg → setup::doc_tabs::Tabs` (has)
- `core::lsp::msgs::LspCmd → lsp::entry::Language` (has)
- `core::lsp::msgs::Looked → lsp::choice::Choice` (uses)
- `core::lsp::msgs::Looked → lsp::choice::Listed` (has, uses)
- `core::lsp::msgs::Msg → lsp::client::Kind` (has)
- `core::lsp::shows::fn → lsp::entry::Language` (reads, uses)
- `core::lsp::fn → lsp::client::Limits` (uses)
- `core::lsp::Wanted → lsp::client::Limits` (has)
- `core::lsp::Want → lsp::client::Kind` (uses)
- `core::lsp::Lsp → lsp::client::Cmd` (uses)
- `core::lsp::Lsp → lsp::client::Answer` (has, uses)
- `core::lsp::Lsp → lsp::entry::Language` (has, uses)
- `core::lsp::Lsp → lsp::entry::fn` (uses)
- `core::music::Msg → music::Output` (has)
- `core::music::Out → music::Ask` (has)
- `core::nav::occ::Occ → lsp::symbols::Occurrence` (has, uses)
- `core::nav::occ::Msg → lsp::symbols::Occurrence` (has)
- `core::nav::Nav → lsp::client::Kind` (uses)
- `core::nav::Asked → lsp::client::Kind` (has)
- `core::nav::Landed → lsp::symbols::CallItem` (has)
- `core::nav::Msg → lsp::client::Kind` (has)
- `core::nav::Out → lsp::client::Kind` (has)
- `core::recaps::Recaps → docs::disk::RecapInput` (uses)
- `core::recaps::Msg → docs::disk::RecapInput` (has)
- `core::recaps::Out → docs::disk::RecapInput` (has)
- `core::shared::ToolUse → agent::ToolState` (has)
- `core::shared::ToolUse → agent::ToolInfo` (has)
- `core::shared::Outgoing → agent::Attachment` (has)
- `core::shared::Chip → agent::Attachment` (has)
- `core::shared::Ask → agent::questions::Question` (has, uses)
- `core::shared::Ask → agent::questions::Pick` (has, uses)
- `core::shared::Programs → session::Command` (has)
- `core::side_chats::names::fn → board::ids::fn` (uses)
- `core::side_chats::Side → board::ids::fn` (uses)
- `core::side_chats::SideChats → board::ids::fn` (uses)
- `core::tabs::Tabs → setup::doc_tabs::Tabs` (reads, uses)
- `core::tabs::Tabs → setup::state::LastDoc` (has, reads, uses)
- `core::tabs::Msg → setup::state::LastDoc` (has)
- `core::tabs::history::History → setup::doc_tabs::History` (reads, uses)
- `core::tabs::history::History → setup::doc_tabs::Visit` (has, uses)
- `core::tabs::history::History → setup::state::LastDoc` (uses)
- `core::tabs::history::Went → setup::doc_tabs::Visit` (has)
- `core::terms_io::terminals::Slot → session::facts::Fact` (has)
- `core::terms_io::terminals::Slot → session::facts::Snap` (has)
- `core::terms_io::terminals::Terminals → session::facts::Fact` (uses)
- `core::terms_io::terminals::Terminals → session::facts::News` (reads, uses)
- `core::terms_io::terminals::Terminals → session::facts::Snap` (uses)
- `core::terms_io::terminals::Terminals → session::messages::Message` (has, uses)
- `core::terms_io::terminals::Terminals → session::Command` (has, uses)
- `core::terms_io::terminals::Terminals → session::State` (uses)
- `core::terms_io::terminals::Terminals → session::fn` (uses)
- `core::terms_io::terminals::Terminals → session::output::Output` (uses)
- `core::terms_io::terminals::Terminals → session::shells::fn` (uses)
- `core::terms_io::TermCmd → session::Command` (has)
- `core::terms_io::Msg → session::facts::News` (has)
- `core::terms_io::Msg → session::facts::Snap` (has)
- `core::terms_io::Msg → session::Command` (has)
- `core::terms_io::Out → session::messages::Message` (has)
- `core::transcript::lay::after::fn → agent::ToolInfo` (reads)
- `core::transcript::lay::after::fn → session::State` (uses)
- `core::transcript::lay::steps::fn → agent::ToolState` (reads, uses)
- `core::transcript::lay::steps::fn → agent::ToolInfo` (reads)
- `core::transcript::Msg → session::messages::Message` (has)
- `core::transcript::Out → agent::Attachment` (has)
- `core::transcript::Out → agent::questions::Pick` (has)
- `core::transcript::cli::fn → agent::ToolState` (uses)
- `core::transcript::cli::fn → session::messages::Message` (uses)
- `core::transcript::cli::fn → session::messages::fn` (uses)
- `core::transcript::tools::fn → agent::ToolState` (uses)
- `core::ui::background::fn → procs::fn` (uses)
- `core::ui::chat::fn → session::shells::fn` (uses)
- `core::ui::chat::fn → setup::state::State` (reads)
- `core::ui::cli::fn → board::ids::fn` (uses)
- `core::ui::cli::fn → session::State` (uses)
- `core::ui::cli::fn → session::fn` (uses)
- `core::ui::cli::fn → session::shells::fn` (uses)
- `core::ui::find::fn → docs::find_rules::Order` (uses)
- `core::ui::find::fn → docs::grep::Snippet` (reads, uses)
- `core::ui::find_query::fn → docs::find_rules::Order` (uses)
- `core::ui::find_symbols::fn → lsp::symbols::Symbol` (reads, uses)
- `core::ui::frame::Frame → docs::tree::View` (has)
- `core::ui::layout::fn → docs::notes::Note` (reads, uses)
- `core::ui::layout::fn → docs::notes::fn` (uses)
- `core::ui::layout::fn → docs::tree::worktree::fn` (uses)
- `core::ui::layout::fn → music::State` (uses)
- `core::ui::layout::fn → music::Music` (reads)
- `core::ui::layout::fn → setup::config::agent_env::AgentEnv` (reads)
- `core::ui::layout::fn → setup::state::State` (reads)
- `core::ui::memo::fn → docs::notes::Note` (reads, uses)
- `core::ui::read::fn → docs::notes::Note` (reads, uses)
- `core::ui::read::fn → docs::notes::fn` (uses)
- `core::ui::read::fn → docs::tree::worktree::fn` (uses)
- `core::ui::read::fn → setup::state::State` (reads)
- `core::ui::read_plan::fn → docs::notes::Note` (reads, uses)
- `core::ui::review::fn → docs::notes::Note` (reads, uses)
- `core::ui::status::fn → docs::structure::fn` (uses)
- `core::ui::status::fn → setup::state::State` (reads)
- `core::ui::tree::TreePlan → docs::tree::Row` (has)
- `core::ui::tree::fn → docs::tree::Kind` (uses)
- `core::ui::tree::fn → docs::tree::View` (uses)
- `core::ui::tree::fn → docs::tree::Row` (reads, uses)
- `core::ui::tree::fn → docs::tree::worktree::ChangeKind` (uses)
- `core::ui::tree::fn → setup::state::State` (reads)
- `core::ui::tree_strip::fn → docs::tree::View` (uses)
- `core::work::image_names::fn → agent::Cmd` (uses)
- `core::work::image_names::fn → agent::Event` (uses)
- `core::work::meta::fn → agent::Cmd` (uses)
- `core::work::fn → docs::disk::Source` (uses)
- `core::work::fn → docs::tree::base::Rev` (uses)
- `core::work::fn → docs::tree::base::BaseSaid` (uses)
- `core::work::fn → docs::tree::base::AtBase` (uses)
- `core::work::fn → docs::tree::worktree::fn` (uses)
- `core::work::fn → setup::state::State` (reads)
- `core::work::fn → setup::state::Snapshot` (uses)
- `core::work::fn → setup::state::fn` (uses)
- `core::work::names::fn → agent::api::ask::fn` (uses)
- `core::work::names::fn → agent::Cmd` (uses)
- `core::work::names::fn → setup::state::State` (reads)
- `core::work::recap::fn → agent::Cmd` (uses)
- `core::work::recap::fn → docs::disk::RecapInput` (reads, uses)
- `core::work::recap::fn → setup::state::State` (reads)
- `core::work::recap::fn → setup::state::Recap` (uses)
- `core::work::review::fn → agent::Cmd` (uses)
- `core::work::title::fn → agent::api::ask::fn` (uses)
- `core::work::title::fn → agent::Cmd` (uses)
- `core::work::title::fn → docs::notes::fn` (uses)
