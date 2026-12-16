# The type graph of the app

Written by `tests/governance/app_graph.rs` with `ZENDO_UPDATE_GRAPH=1` (ADR 0040); do not change it by hand. The test compares the summary with the code, and `tests/graph-baseline.toml` holds the numbers that only go down. The full graph is `tests/app-graph.dot`.

## Summary

<!-- summary -->
| Key | Count |
| --- | ---: |
| `graph_cross_edges` | 1230 |
| `graph_core_cross_edges` | 630 |
| `graph_split_structs` | 64 |
| `graph_foreign_reads` | 416 |
| `graph_core_to_io` | 371 |
| `tea_components_without_shape` | 23 |
| `tea_edges_past_the_parent` | 183 |
| `tea_flat_messages` | 27 |
| `tea_components_without_alone_test` | 5 |
| `tea_runtime_past_update` | 38 |
| `tea_tests_past_update` | 217 |
| `governance_exceptions` | 102 |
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
    core[core] -->|55| agent[agent]
    core[core] -->|22| board[board]
    core[core] -->|104| docs[docs]
    core[core] -->|133| keys[keys]
    core[core] -->|44| lsp[lsp]
    core[core] -->|3| procs[procs]
    core[core] -->|5| responsiveness[responsiveness]
    core[core] -->|43| session[session]
    core[core] -->|98| setup[setup]
    core[core] -->|2| telemetry[telemetry]
    core[core] -->|264| text[text]
    docs[docs] -->|3| atomic[atomic]
    docs[docs] -->|1| core[core]
    docs[docs] -->|2| repo[repo]
    docs[docs] -->|4| setup[setup]
    docs[docs] -->|9| text[text]
    lsp[lsp] -->|2| procs[procs]
    main[main] -->|1| atomic[atomic]
    main[main] -->|5| board[board]
    main[main] -->|7| core[core]
    main[main] -->|1| keys[keys]
    main[main] -->|1| mcp[mcp]
    main[main] -->|2| repo[repo]
    main[main] -->|10| runtime[runtime]
    main[main] -->|33| setup[setup]
    main[main] -->|1| tea_demo[tea_demo]
    main[main] -->|1| telemetry[telemetry]
    mcp[mcp] -->|6| board[board]
    mcp[mcp] -->|3| core[core]
    mcp[mcp] -->|1| setup[setup]
    responsiveness[responsiveness] -->|3| keys[keys]
    responsiveness[responsiveness] -->|4| telemetry[telemetry]
    runtime[runtime] -->|10| agent[agent]
    runtime[runtime] -->|17| atomic[atomic]
    runtime[runtime] -->|6| board[board]
    runtime[runtime] -->|390| core[core]
    runtime[runtime] -->|93| docs[docs]
    runtime[runtime] -->|8| lsp[lsp]
    runtime[runtime] -->|2| music[music]
    runtime[runtime] -->|2| procs[procs]
    runtime[runtime] -->|3| repo[repo]
    runtime[runtime] -->|3| session[session]
    runtime[runtime] -->|32| setup[setup]
    runtime[runtime] -->|4| telemetry[telemetry]
    runtime[runtime] -->|35| text[text]
    session[session] -->|2| core[core]
    session[session] -->|1| mcp[mcp]
    session[session] -->|1| setup[setup]
    session[session] -->|1| text[text]
    setup[setup] -->|4| agent[agent]
    setup[setup] -->|20| atomic[atomic]
    setup[setup] -->|2| core[core]
    setup[setup] -->|10| docs[docs]
    setup[setup] -->|6| keys[keys]
    setup[setup] -->|18| lsp[lsp]
    setup[setup] -->|1| music[music]
    setup[setup] -->|6| repo[repo]
    setup[setup] -->|1| runtime[runtime]
    setup[setup] -->|2| session[session]
    setup[setup] -->|2| text[text]
    telemetry[telemetry] -->|1| keys[keys]
    telemetry[telemetry] -->|1| setup[setup]
    text[text] -->|17| core[core]
    text[text] -->|3| docs[docs]
    text[text] -->|1| setup[setup]
```

## Components of `src/core`

```mermaid
graph LR
    agent[agent] -->|7| board_link[board_link]
    agent[agent] -->|12| chat_input[chat_input]
    agent[agent] -->|5| hold[hold]
    agent[agent] -->|5| images[images]
    agent[agent] -->|6| jobs[jobs]
    agent[agent] -->|9| link[link]
    agent[agent] -->|3| names[names]
    agent[agent] -->|6| root[root]
    agent[agent] -->|10| shared[shared]
    agent[agent] -->|10| side_chats[side_chats]
    agent[agent] -->|9| terms_io[terms_io]
    agent[agent] -->|3| titles[titles]
    agent[agent] -->|14| transcript[transcript]
    agent_log[agent_log] -->|1| shared[shared]
    background[background] -->|2| shared[shared]
    base_pick[base_pick] -->|3| shared[shared]
    board_link[board_link] -->|1| shared[shared]
    chat_input[chat_input] -->|23| shared[shared]
    conflicts[conflicts] -->|4| shared[shared]
    docs[docs] -->|12| conflicts[conflicts]
    docs[docs] -->|14| editor[editor]
    docs[docs] -->|9| find[find]
    docs[docs] -->|19| library[library]
    docs[docs] -->|4| logs[logs]
    docs[docs] -->|5| root[root]
    docs[docs] -->|21| shared[shared]
    docs[docs] -->|8| tabs[tabs]
    docs[docs] -->|11| tree[tree]
    docs[docs] -->|7| work[work]
    docs[docs] -->|18| writes[writes]
    editor[editor] -->|2| root[root]
    editor[editor] -->|6| shared[shared]
    find[find] -->|4| shared[shared]
    jobs[jobs] -->|3| meta[meta]
    jobs[jobs] -->|6| recaps[recaps]
    jobs[jobs] -->|3| reviews[reviews]
    jobs[jobs] -->|3| root[root]
    jobs[jobs] -->|1| shared[shared]
    library[library] -->|35| shared[shared]
    link_open[link_open] -->|5| shared[shared]
    lsp[lsp] -->|1| shared[shared]
    names[names] -->|2| shared[shared]
    pointer[pointer] -->|1| shared[shared]
    recaps[recaps] -->|3| shared[shared]
    root[root] -->|126| agent[agent]
    root[root] -->|6| agent_log[agent_log]
    root[root] -->|13| attention[attention]
    root[root] -->|15| background[background]
    root[root] -->|11| base_pick[base_pick]
    root[root] -->|9| board_link[board_link]
    root[root] -->|33| chat_input[chat_input]
    root[root] -->|12| codex_trust[codex_trust]
    root[root] -->|6| conflicts[conflicts]
    root[root] -->|5| copies[copies]
    root[root] -->|168| docs[docs]
    root[root] -->|146| editor[editor]
    root[root] -->|3| find[find]
    root[root] -->|11| fonts[fonts]
    root[root] -->|5| help[help]
    root[root] -->|7| hold[hold]
    root[root] -->|1| images[images]
    root[root] -->|13| jobs[jobs]
    root[root] -->|6| key_seq[key_seq]
    root[root] -->|5| library[library]
    root[root] -->|6| link[link]
    root[root] -->|11| link_open[link_open]
    root[root] -->|2| logs[logs]
    root[root] -->|26| lsp[lsp]
    root[root] -->|7| meta[meta]
    root[root] -->|10| music[music]
    root[root] -->|3| names[names]
    root[root] -->|27| nav[nav]
    root[root] -->|24| picker[picker]
    root[root] -->|16| pointer[pointer]
    root[root] -->|6| recaps[recaps]
    root[root] -->|18| rekey[rekey]
    root[root] -->|4| reviews[reviews]
    root[root] -->|223| shared[shared]
    root[root] -->|8| side[side]
    root[root] -->|21| side_chats[side_chats]
    root[root] -->|9| status[status]
    root[root] -->|7| syntax_ask[syntax_ask]
    root[root] -->|12| tabs[tabs]
    root[root] -->|20| terms_io[terms_io]
    root[root] -->|10| tips[tips]
    root[root] -->|8| titles[titles]
    root[root] -->|56| transcript[transcript]
    root[root] -->|3| tree[tree]
    root[root] -->|8| version[version]
    root[root] -->|10| watch_limit[watch_limit]
    root[root] -->|3| work[work]
    root[root] -->|6| writes[writes]
    side_chats[side_chats] -->|4| shared[shared]
    tabs[tabs] -->|8| shared[shared]
    terms_io[terms_io] -->|3| shared[shared]
    transcript[transcript] -->|1| root[root]
    transcript[transcript] -->|34| shared[shared]
    work[work] -->|5| shared[shared]
    writes[writes] -->|6| shared[shared]
```

## Component tree

Read it before you add or move a component: each component of `src/core` under its parent, with its model, its messages and its out-messages. The parent of a component is the deepest component that holds a model of it in a field; a component that no other one holds is a child of the root.

- **root**: model `App`, `ChatView`, `Held`, `Overlays`, `StepWait`, `TabRun`, `Waits`; messages `Msg`, `StepMsg`, `WaitMsg`; out-messages `Out`, `StepOut`, `WaitOut`; parent none
  - **agent**: model `Agent`; messages `Msg`; out-messages `Out`; parent `root`
    - **board_link**: model `BoardLink`; messages `Msg`; out-messages `Out`; parent `agent`
    - **chat_input**: model `ChatPane`, `Composer`, `Tools`; messages `EditMsg`, `Msg`; out-messages `EditOut`, `Out`; parent `agent`
    - **hold**: model `Hold`; messages `Msg`; out-messages `Out`; parent `agent`
    - **images**: model `ImageNames`; messages `Msg`; out-messages `Out`; parent `agent`
    - **jobs**: model `Jobs`; messages `Msg`; out-messages `Out`; parent `agent`
      - **meta**: model `Metadata`; messages `Msg`; out-messages `Out`; parent `jobs`
      - **recaps**: model `Recaps`; messages `Msg`; out-messages `Out`; parent `jobs`
      - **reviews**: model `Reviews`; messages `Msg`; out-messages `Out`; parent `jobs`
    - **link**: model `AgentLink`; messages `Msg`; out-messages `Out`; parent `agent`
    - **names**: model `Names`; messages `Msg`; out-messages `Out`; parent `agent`
    - **side_chats**: model `SideChats`; messages `Msg`; out-messages `Out`; parent `agent`
    - **terms_io**: model `Terminals`; messages `Msg`; out-messages `Out`; parent `agent`
    - **titles**: model `Titles`; messages `Msg`; out-messages `Out`; parent `agent`
    - **transcript**: model `Frozen`, `Threads`; messages `Msg`; out-messages `Out`; parent `agent`
  - **agent_log**: model `AgentLog`; messages `Msg`; out-messages `Out`; parent `root`
  - **attention**: model `Attention`; messages `Msg`; out-messages `Out`; parent `root`
  - **background**: model `Background`; messages `Msg`; out-messages `Out`; parent `root`
  - **base_pick**: model `BasePick`; messages `Msg`; out-messages `Out`; parent `root`
  - **codex_trust**: model `CodexTrust`; messages `Msg`; out-messages `Out`; parent `root`
  - **copies**: model `Copies`; messages `Msg`; out-messages `Out`; parent `root`
  - **docs**: model `Docs`, `LargeDocs`; messages `FieldMsg`, `Msg`; out-messages `Out`; parent `root`
    - **conflicts**: model `Conflicts`; messages `Msg`; out-messages `Out`; parent `docs`
    - **editor**: model `Document`, `Writer`; messages `Msg`; out-messages `Out`; parent `docs`
    - **find**: model `Find`, `Symbols`; messages `Msg`; out-messages `Out`; parent `docs`
    - **library**: model `Library`, `Peek`; messages `Msg`; out-messages `Out`; parent `docs`
    - **logs**: model `Logs`; messages `Msg`; out-messages `Out`; parent `docs`
    - **tabs**: model `Classes`, `Sessions`, `Tabs`; messages `Msg`, `SessionMsg`; out-messages `Out`; parent `docs`
    - **tree**: model `FileTree`; messages `Msg`; out-messages `Out`; parent `docs`
    - **work**: model `Work`; messages `Msg`; out-messages `Out`; parent `docs`
    - **writes**: model `Writes`; messages `Msg`; out-messages `Out`; parent `docs`
  - **fonts**: model `FontTip`; messages `Msg`; out-messages `Out`; parent `root`
  - **help**: model `KeyHelp`; messages `Msg`; out-messages none; parent `root`
  - **key_seq**: model `KeySeq`; messages `Msg`; out-messages none; parent `root`
  - **link_open**: model `LinkOpen`; messages `Msg`; out-messages `Out`; parent `root`
  - **lsp**: model `Lsp`; messages `Msg`; out-messages `Out`; parent `root`
  - **music**: model `Music`; messages `Msg`; out-messages `Out`; parent `root`
  - **nav**: model `Comments`, `Hover`, `Nav`, `Occ`; messages `Msg`; out-messages `Out`; parent `root`
  - **picker**: model `ThemePicker`; messages `Msg`; out-messages `Out`; parent `root`
  - **pointer**: model `Gesture`, `Pointer`; messages `Msg`; out-messages `Out`; parent `root`
  - **rekey**: model `Rekey`; messages `Msg`; out-messages `Out`; parent `root`
  - **side**: model `SidePanels`; messages `Msg`; out-messages none; parent `root`
  - **status**: model `Status`; messages `Msg`; out-messages none; parent `root`
  - **syntax_ask**: model `SyntaxAsk`; messages `Msg`; out-messages `Out`; parent `root`
  - **tips**: model `Tips`; messages `Msg`; out-messages `Out`; parent `root`
  - **version**: model `Update`; messages `Msg`; out-messages `Out`; parent `root`
  - **watch_limit**: model `WatchLimit`; messages `Msg`; out-messages `Out`; parent `root`

## Fan-out

The 20 types with the largest fan-out.

| Type | Fan-out | Fan-in | Instability |
| --- | ---: | ---: | ---: |
| `runtime::driver::Driver` | 66 | 0 | 1.00 |
| `core::docs::Docs` | 63 | 91 | 0.41 |
| `core::agent::Agent` | 56 | 64 | 0.47 |
| `runtime::guard::Asked` | 54 | 1 | 0.98 |
| `core::library::Library` | 38 | 2 | 0.95 |
| `core::app::App` | 37 | 156 | 0.19 |
| `text::markdown::kept::Kept` | 36 | 16 | 0.69 |
| `core::chat_input::composer::Composer` | 35 | 5 | 0.88 |
| `core::find::Find` | 35 | 4 | 0.90 |
| `runtime::executor::Executor` | 31 | 6 | 0.84 |
| `runtime::services::Services` | 31 | 2 | 0.94 |
| `core::app::cmd::Cmd` | 29 | 64 | 0.31 |
| `core::app::msg::Msg` | 27 | 45 | 0.38 |
| `core::lsp::Lsp` | 27 | 4 | 0.87 |
| `core::docs::large::owner::Large` | 26 | 3 | 0.90 |
| `docs::tree::Tree` | 23 | 1 | 0.96 |
| `text::editor::Editor` | 22 | 13 | 0.63 |
| `core::agent::Msg` | 21 | 55 | 0.28 |
| `core::app::chat_view::ChatView` | 21 | 2 | 0.91 |
| `core::app::shown::Shown` | 20 | 7 | 0.74 |

## Cohesion of the top modules

| Group | Cohesion | Inner | All | Leaving edges by target |
| --- | ---: | ---: | ---: | --- |
| `mcp` | 0.00 | 0 | 10 | board: Ctx, Journal, board::fn, board::ids::fn, board::schema::fn, board::tools::fn; core/shared: core::shared::fn; core/side_chats: core::side_chats::names::fn; core/transcript: core::transcript::thread::fn; setup: setup::exe::fn |
| `main` | 0.05 | 3 | 65 | atomic: atomic::lock::fn; board: Journal, Watch, board::fn, board::ids::fn, board::watch::fn; core/root: App, Config, Config.agent_env, Config.notes_repo, Config.offline, Config.root, Config.user_config, Machine, core::app::conflict::fn, core::app::info::fn, core::app::new::fn; keys: keys::fn; mcp: mcp::fn; repo: Limits, repo::fn; runtime: Restore, Start, runtime::clock::fn, runtime::exit::fn, runtime::fn, runtime::lsp_client::fn, runtime::syntax_load::fn, runtime::terminal::fn, runtime::terminal::modes::fn, runtime::terminal::start::fn; setup: AgentEnv, AgentEnv.off, AgentEnv.sources, Answers, Command, DoctorFlags, NotesRepo, Owner, Paths, Syncer, Terminal, UserConfig, setup::answers::fn, setup::codex_trust::fn, setup::config::agent_env::fn, setup::config::fn, setup::config::layers::fn, setup::config::move_old::fn, setup::config::paths::fn, setup::config::settings_read::fn, setup::config::trust::fn, setup::doctor::checks::fn, setup::doctor::fonts::fn, setup::doctor::off::fn, setup::doctor::project::fn, setup::doctor::upgrade::fn, setup::exe::fn, setup::fonts::fn, setup::fonts::recipe::fn, setup::state::fn, setup::sync::fn; tea_demo: tea_demo::runtime::fn; telemetry: Telemetry |
| `runtime` | 0.35 | 325 | 930 | agent: AgentHandle, Api, Cmd, Event, Question, agent::api::fn, agent::fn; atomic: Locked, Step, atomic::in_place::fn, atomic::lock::fn; board: Beat, How, Journal, board::fn, board::ids::fn; core/agent: Cmd, Msg; core/agent_log: Cmd, Msg; core/attention: Msg, SafeCmd; core/background: Background.list, Cmd, Msg; core/base_pick: Answer, Cmd, Found, Msg; core/board_link: BoardAsk, BoardWatch, BoardWatch.dir, BoardWatch.posts, BoardWatch.repo, BoardWatch.sessions, Cmd, Msg; core/chat_input: Cmd, Msg, News, Out; core/codex_trust: Cmd, Msg, Question; core/conflicts: Cmd, Found, News, Side, Version, Versions; core/copies: Cmd, Msg; core/docs: Base, Check, Check.block, Check.first, Check.stamp, Check.sums, Cmd, Docs.moves_waiting, Docs.texts_in_no_file, Docs.writes, Docs.writes_held_by_moves, Draft, Failure, LargeCmd, Msg, News, Saved, Scan, Scan.index, Scan.stamp, Scan.sums, Sized, Stamp, Stamp.file, Stamp.len, Waiting, Written; core/editor: Cmd, Msg, News; core/find: Cmd, News, WorkerCmd; core/fonts: Cmd, Font, Msg, SafeCmd; core/jobs: Cmd, Msg; core/library: Cmd, Msg, News, core::library::new::fn; core/link: Cmd, Find, News, Question; core/link_open: Cmd, LinkAsk, LinkAsk.dirs, LinkAsk.doc, LinkAsk.found, LinkAsk.notes, News, Opening; core/lsp: Key.checkout, Key.language, Looked, LspCmd, News, Run, Run.clone, Run.key, Wanted, Wanted.command, Wanted.limits, Wanted.options, Wanted.run; core/music: Cmd, Msg, Output; core/pointer: Cmd, Msg; core/recaps: Cmd, News; core/rekey: Cmd, FloatButton, KeyTarget, KeysNow, Msg; core/root: App, App.bg, App.cfg, App.docs, App.quit, App.screen, Caret, Caret.block, Caret.color, Cmd, Commands, Config, Config.agent_env, Config.root, Config.user_config, Machine, Msg, Own, PasteInto, Pointed, SafeCmd, Saved, Setting, Sub, Target, Task, Under, Why, core::app::chat::fn, core::app::cli::fn, core::app::count::fn, core::app::files_apply::fn, core::app::find::fn, core::app::fit::fn, core::app::info::fn, core::app::input::fn, core::app::lsp::fn, core::app::new::fn, core::app::step::fn, core::app::sub::fn, core::app::version::fn, core::app::wake::fn, core::ui::caret::fn; core/shared: At, At.instant, BaseHash, FileOp, Focus, LogFailure, RecapInput, Refusal, Ticket, Visible, Wrap; core/side_chats: Cmd, ForkEdit, Told; core/status: Msg; core/syntax_ask: Cmd, Msg; core/tabs: Cmd, Facts, Files, Files.checkout, Files.tabs, Nested, News; core/terms_io: Msg, News, TermCmd; core/tips: Cmd, Msg; core/transcript: Msg; core/tree: Cmd, Msg, News; core/version: Msg; core/watch_limit: Msg; core/work: Cmd, Diffed, News; core/writes: Cmd, News; docs: Ask, Ask.text, AtBase, BaseSaid, Bases, Bases.dirs, Bases.doc, Bases.home, Bases.notes, Change, ChangeKind, DirAsk, FindRules, Hit, Look, Look.branches, Look.exist, Look.notes, Look.number, Look.open, Look.root, Look.sessions, Look.stamp, Made, Opened, Out, PathQuery, RecapInput, Rev, Scan, Scan.clone, Scan.root, Scan.want, Scanned, Seen, Snippet, Source, Stamp, Store, StructureNow, View, Want, docs::delta::fn, docs::disk::fn, docs::find_member::fn, docs::grep::fn, docs::link_find::fn, docs::notes::fn, docs::notes::sums::fn, docs::search_lines::fn, docs::structure::fn, docs::tree::scan::fn, docs::tree::worktree::fn; lsp: Cmd, Event, Language, Start, lsp::detect::fn, lsp::session::fn; music: Speaker; procs: procs::fn; repo: repo::fn; session: Resume, Sessions, Sessions.finish, Sessions.news, Sessions.notify, Sessions.open, Sessions.open_shell, Sessions.paste, Sessions.printed, Sessions.put, Sessions.screens, Sessions.scroll, Sessions.size, Sessions.stop_all, Sessions.tell, Sessions.text, Sessions.watch, Sessions.write, session::shells::fn; setup: AgentEnv.sources, Answers, Recipes, Sources, Sources.profile, State, Syncer, System, UserConfig, setup::answers::fn, setup::codex_trust::fn, setup::config::agent_env::fn, setup::config::file_choice::fn, setup::config::keys_write::fn, setup::config::layers::fn, setup::config::lsp_choice::fn, setup::config::paths::fn, setup::doctor::upgrade::fn, setup::fonts::catalog::fn, setup::fonts::fn, setup::fonts::recipe::fn, setup::logs::fn, setup::state::fn, setup::sync::git::fn; telemetry: Telemetry, Telemetry.finish, Telemetry.finish_until, Telemetry.record, Telemetry.tick; text: CodeKinds, CodeKinds.clone, CodeKinds.is_code, Config, DateFormat, Decor, Diff, DiffAsk, DiffAsk.key, DiffAsk.label, DiffAsk.new, DiffAsk.old, DiffAsk.path, DiffAsk.width, Engine, Filled, Found, Highlight, Kept, LineIndex, LineIndex.block, LineIndex.bytes, LineIndex.push, LineIndex.shrink_to_fit, Region, Selection, Selection.chat, Selection.region, Syntaxes, Syntaxes.install, Target, text::clipboard::fn, text::code::fn, text::decor::run::fn, text::highlight::fn, text::link_ref::fn, text::markdown::fn, text::shared::fn, text::syntaxes::fn, text::windows::fn |
| `responsiveness` | 0.53 | 8 | 15 | keys: Pane, keys::actions::fn; telemetry: Event, Trigger |
| `bin` | 0.67 | 8 | 12 | runtime: Restore, Writer, runtime::terminal::modes::fn, runtime::tty::fn |
| `telemetry` | 0.80 | 8 | 10 | keys: Pane; setup: setup::config::paths::fn |
| `docs` | 0.85 | 105 | 124 | atomic: atomic::in_place::fn, atomic::lock::fn; core/base_pick: Found; repo: repo::fn; setup: Problem, setup::doctor::fix::fn, setup::state::fn; text: CodeKinds, Field, Hue, Ink, Row, Shared, Shared.clone, Shared.contains, Shared.split_whitespace, text::ink::fn, text::markdown::wrap::fn |
| `core` | 0.85 | 4333 | 5106 | agent: Api, Attachment, Choice, Cmd, Command, DiffView, Event, Pick, Question, ToolInfo, ToolInfo.error, ToolInfo.exit, ToolInfo.input, ToolInfo.output, ToolInfo.place, ToolState, ToolState.ended; board: End, Event, How, Line, Msg, Msg.from, SessionInfo, State, State.apply, State.choice, State.history, State.live_posts, State.msg, State.msgs, State.pending, State.taken, State.taken_as, board::deliver::fn, board::fn, board::ids::fn; docs: Ask, AtBase, BaseSaid, ChangeKind, DirAsk, FindRules, FindRules.order, FindRules.page, Hit, Kind, Look, Note, Note.created, Note.modified, Note.path, Note.title, Opened, Order, Order.name, Order.other, Out, Rev, Row, Row.depth, Row.kind, Row.name, Row.rel, Row.section, Scan, Scanned, Seen, Seen.absent, Seen.backups, Seen.branches, Seen.git, Seen.notes, Seen.number, Seen.open, Seen.prompt, Seen.repo, Seen.stamps, Seen.structure, Seen.worktrees, Snippet, Source, Stamp, Store, Store.dir, Store.rel, Store.root, Structure, StructureNow, StructureNow.issues, StructureNow.seen, StructureNow.structure, Tree, Tree.base_name, Tree.base_names, Tree.base_of, Tree.can_show, Tree.change, Tree.changes, Tree.changes_dir, Tree.collapse_all, Tree.deleted, Tree.error, Tree.expand_all, Tree.files, Tree.filter_label, Tree.find, Tree.find_regex, Tree.hint_until, Tree.main_checkout, Tree.moved_here, Tree.next_view, Tree.notes, Tree.notes_view, Tree.own_moves, Tree.project_head, Tree.reveal, Tree.root, Tree.rows, Tree.said_of_selected, Tree.scan, Tree.scan_in, Tree.scanned, Tree.scanning, Tree.scroll, Tree.sel, Tree.set_base, Tree.set_own_moves, Tree.settle, Tree.shown_base, Tree.stale, Tree.structure, Tree.toggle, Tree.view, Tree.views, Tree.walking, Tree.watched, Tree.worktree, View, View.is_worktree, View.name, docs::find_member::fn, docs::grep::fn, docs::notes::fn, docs::notes::sums::fn, docs::search::fn, docs::structure::fn, docs::tree::worktree::fn; keys: Clash, Key, KeySeq, Keymap, Keymap.act, Keymap.first, Keymap.get, Keymap.get_or_plain, Keymap.has_default_key, Keymap.hint, Keymap.key, Keymap.keys_of, Keymap.legacy, Pane, keys::act::resolve::fn, keys::actions::fn, keys::free::fn, keys::seq::fn; lsp: Access, Answer, CallItem, Choice, Cmd, Kind, Language, Language.command, Limits, Listed, Occurrence, Place, Place.column, Place.line, Place.path, Place.text, Symbol, Symbol.container, Symbol.item, Symbol.name, Symbol.place, lsp::entry::fn; procs: Proc, procs::fn; responsiveness: Responsiveness, Responsiveness.drawn, Responsiveness.end, Responsiveness.framed, Responsiveness.frames, Responsiveness.input, Responsiveness.ran, Responsiveness.take, Stamp, Work; session: Command, Fact, Message, News, News.ended, News.facts, News.finished, News.messages, Output, Output.done, Output.dropped, Output.exit, Snap, State, session::codex_hooks::fn, session::fn, session::keys::fn, session::messages::fn, session::mouse::fn, session::shells::fn; setup: AgentEnv, AgentEnv.agents_error, AgentEnv.off, AgentEnv.profile, AgentEnv.shell_vars, AgentEnv.sources, AgentEnv.trusted, AgentEnv.untrusted, AgentEnv.vars, DraftChip, History.list, History.merge, History.push, InputDraft, InputDraft.about, InputDraft.chips, InputDraft.context, InputDraft.default, InputDraft.text, Kind, LastDoc, LastDoc.path, Names, NotesRepo, Opened, Profile, Recap, SavedChip, Sent, Sent.chips, Sent.text, Snapshot, Sources, State, State.code_column, State.column, State.drafts, State.file, State.files, State.forget_note, State.fork_numbers, State.history, State.move_note, State.moves, State.names, State.recent, State.session, State.session_docs, State.session_tabs, State.set_session, State.show_recap, State.take_session, State.text, State.theme, State.threads, State.tree, State.tree_all, State.tree_view, State.widths, UserConfig, UserConfig.auto_recap, UserConfig.find, UserConfig.highlight, UserConfig.keymap, UserConfig.lsp, UserConfig.music, UserConfig.sound, UserConfig.tips, UserConfig.width, setup::answers::fn, setup::codex_trust::fn, setup::config::profile::fn, setup::state::fn; telemetry: Event, Trigger; text: Annotation, Ask, BlockState, BlockView, BlockView.above, BlockView.code, BlockView.line, BlockView.line_rows, BlockView.lines, BlockView.row, BlockView.rows, BlockView.src, BlockView.starts, BlockView.state, BlockView.text, Code, Code.paint, CodeKinds, DateFormat, DateKey, Decor, Decor.is_empty, DeltaText, DiffAsk, Dir, DocLog, Editor, Editor.anchor, Editor.as_own_document, Editor.clone, Editor.col, Editor.date, Editor.dirty, Editor.in_fence, Editor.is_empty, Editor.lines, Editor.logged_again, Editor.move_to_end, Editor.opens_fence, Editor.row, Editor.take, Editor.text, Editor.trim_text_end, Editor.type_str, Editor.version, Editor.want_x, Edits, Edits.memory, Field, Field.key, Field.set, Field.starts_with, Field.strip_prefix, Field.text, Field.trim, Found, Highlight, Hue, Ink, Kept, Kept.anchor_rows, Kept.annotate, Kept.block_of_word, Kept.comment, Kept.live, Kept.remade, Kept.renders, Kept.reserve, Kept.view, Kind, Line, LineIndex, LineIndex.block, LineIndex.lines, Lit, Live, Live.block, Live.line, Live.row, Live.rows, Live.words, Live.words_before, Loglet, Loglets, Mark, Piece, Place, Range, Read, Read.bytes, Read.kind, Refused, Region, Remade, Remade.from, Remade.to, Rendered.lines, Rendered.words, Row, Row.clock, Row.fill, Row.text, Selection, Selection.anchor, Selection.chat, Selection.head, Selection.rect, Selection.region, Shape, Shape.budget, Shared, SharedLog, SoftStop, SoftStop.step, Target, Typed, Windows, text::align::fn, text::boxtable::fn, text::code::fn, text::decor::fn, text::edit::fn, text::editor::fn, text::ink::fn, text::link_ref::fn, text::markdown::blocks::fn, text::markdown::code::fn, text::markdown::fn, text::markdown::split::fn, text::markdown::wrap::fn, text::merge3::fn, text::select::fn, text::shell::fn, text::windows::fn |
| `setup` | 0.86 | 438 | 510 | agent: Cmd, Event; atomic: Locked, atomic::fn, atomic::in_place::fn, atomic::lock::fn; core/tabs: Saved; core/version: core::version::fn; docs: FindConfig, Issue, Structure, docs::delta::fn, docs::find_rules::fn, docs::structure::check::fn, docs::structure::fn; keys: KeySeq, KeySpec, Keymap, Pane; lsp: Choice, Entry, Entry.off, Entry.on, Language, Language.command, Language.install, Language.name, Programs, Server, System, lsp::choice::fn, lsp::detect::fn, lsp::entry::fn; music: music::fn; repo: Limits, repo::fn; runtime: runtime::syntax_load::fn; session: Command, session::codex_hooks::fn; text: Config, Loglets |
| `atomic` | 0.92 | 12 | 13 | setup: setup::config::paths::fn |
| `board` | 0.94 | 77 | 82 | atomic: atomic::fn; core/shared: core::shared::fn; procs: procs::fn |
| `agent` | 0.95 | 72 | 76 | mcp: mcp::fn; setup: Kind; text: text::clipboard::fn |
| `session` | 0.95 | 90 | 95 | core/shared: core::shared::fn; mcp: mcp::fn; setup: setup::exe::fn; text: text::shell::fn |
| `text` | 0.96 | 459 | 480 | core/root: Fast, Theme, Theme.acc, Theme.acc2, Theme.add, Theme.bg, Theme.del, Theme.dim, Theme.fg, Theme.line, Theme.panel, Theme.sel, core::ui::ink::fn, core::ui::memo::fn, core::ui::theme::fn; docs: docs::delta::fn, docs::notes::fn; setup: setup::config::paths::fn |
| `lsp` | 0.98 | 92 | 94 | procs: procs::fn |
| `keys` | 1.00 | 50 | 50 |  |
| `music` | 1.00 | 82 | 82 |  |
| `procs` | 1.00 | 6 | 6 |  |
| `repo` | 1.00 | 1 | 1 |  |
| `tea_demo` | 1.00 | 321 | 321 |  |
| `test_folder` | 1.00 | 1 | 1 |  |

## Cohesion of the components of `src/core`

| Group | Cohesion | Inner | All | Leaving edges by target |
| --- | ---: | ---: | ---: | --- |
| `agent` | 0.12 | 15 | 122 | agent: Api, Attachment, Choice, Cmd, DiffView, Event; core/board_link: BoardLink, Cmd, Msg, Out, core::board_link::fn; core/chat_input: ChatPane, Cmd, EditMsg, EditOut, Msg, News, Out; core/hold: Hold, Msg, Out, core::hold::fn; core/images: ImageNames, Msg, Out, core::images::fn; core/jobs: Cmd, Jobs, Msg, Out; core/link: AgentLink, AgentLink.view, Cmd, Msg, News, Out, Question, View; core/names: Msg, Names, Out; core/root: ChatView, Msg, Out; core/shared: Ask, At, At.instant, Item, Ticket, ToolUse, core::shared::fn; core/side_chats: Cmd, ForkEdit, Msg, Out, SideChats, Told, core::side_chats::fn, core::side_chats::names::fn; core/terms_io: Msg, News, Out, Said, TermCmd, Terminals, Terminals.choose, Terminals.slot_of_fork, Terminals.zendo_id, core::terms_io::fn; core/titles: Msg, Out, Titles; core/transcript: Msg, Out, Threads, core::transcript::fn, core::transcript::thread::fn |
| `jobs` | 0.27 | 6 | 22 | core/meta: Metadata, Msg, Out; core/recaps: Cmd, Msg, News, Out, Recaps, Recaps.reads; core/reviews: Msg, Out, Reviews; core/root: RecapJob; core/shared: RecapInput |
| `logs` | 0.27 | 3 | 11 | text: DocLog, Loglet, Loglets, Shared, SharedLog |
| `library` | 0.29 | 26 | 89 | core/shared: At, At.instant, At.local, Changed, FileOp, Latest, Latest.cancel, Latest.edit, Latest.is_waiting, Latest.resolve, Latest.start, Latest.value, Latest.waiting, Other, Place, Refusal, Ticket, Visible, Wrap, core::shared::rank::fn; docs: Look, Note, Note.path, Seen, Seen.absent, Seen.backups, Seen.branches, Seen.git, Seen.notes, Seen.number, Seen.open, Seen.prompt, Seen.repo, Seen.stamps, Seen.structure, Seen.worktrees, Stamp, Store, Store.dir, Store.rel, Store.root, Structure, StructureNow, StructureNow.issues, StructureNow.seen, StructureNow.structure, docs::notes::fn, docs::structure::fn, docs::tree::worktree::fn; setup: setup::state::fn; text: Field, Kept, Shared, Typed |
| `help` | 0.33 | 1 | 3 | keys: Pane |
| `key_seq` | 0.38 | 6 | 16 | keys: Key, Keymap, Pane |
| `transcript` | 0.39 | 49 | 126 | agent: Attachment, Pick, ToolInfo.error, ToolInfo.exit, ToolInfo.input, ToolInfo.output, ToolInfo.place, ToolState, ToolState.ended; core/root: core::ui::memo::fn; core/shared: Ask, Ask.at, Ask.cursor, Ask.done, Ask.picks, Ask.questions, Ask.request, At, At.instant, Item, Items, Items.change_last, Items.clone, Items.get, Items.last_question, Items.push, Items.running_run, Outgoing, Outgoing.attach, Outgoing.command, Outgoing.n, Outgoing.question, Outgoing.reads, Outgoing.sent, Outgoing.text, ToolUse, ToolUse.id, ToolUse.info, ToolUse.kind, ToolUse.open, ToolUse.started, ToolUse.state, ToolUse.title, core::shared::chip_text::fn, core::shared::fn; session: Message, State, session::messages::fn; text: Code, Code.paint, Hue, Ink, Lit, Place, Row, Row.clock, Row.fill, text::ink::fn, text::markdown::fn, text::markdown::split::fn, text::markdown::wrap::fn, text::shell::fn |
| `docs` | 0.43 | 120 | 278 | core/conflicts: Cmd, Conflicts, Conflicts.holds, Conflicts.text_of_zendo, Conflicts.view, Msg, News, Out, Version, Versions, View; core/editor: Cmd, Msg, News, Out, Writer, Writer.unsaved_of, Writer.written_docs, core::editor::fn, core::editor::read::fn, core::editor::reader::fn; core/find: Cmd, Find, Find.view, Msg, News, Out, View; core/library: Answer, Asked, Cmd, Library, Library.as_is, Library.body_of, Library.branch_at, Library.chosen, Library.complete_folder, Library.confirm_text, Library.current, Library.current_rel, Library.follows, Library.free_path, Library.head_moved, Library.in_root, Library.is_there, Library.last_look, Library.note, Library.note_index, Library.notes_of_folder, Library.notes_rev, Library.open_in_repo, Library.open_note, Library.prompt_waits, Library.recap_next, Library.rule_stamps, Library.rules_for, Library.shared_body_of, Library.shows, Library.tag_patterns, Library.templates, Library.text_of, Library.titles, Library.today, Library.view, Library.waiting_load, Library.words_for, Library.worktree_of, Msg, News, Out, View; core/logs: Logs, Msg, Out; core/root: Cmd, Task; core/shared: At, At.instant, At.local, BaseHash, FileOp, Latest, Latest.cancel, Latest.edit, Latest.is_waiting, Latest.resolve, Latest.start, Latest.value, Ticket, Visible; core/tabs: Cmd, Msg, News, Out, Sessions, Sessions.all, Sessions.of, Tabs; core/tree: Cmd, FileTree, FileTree.view, Msg, News, Note, Open, Out, View; core/work: Cmd, Msg, News, Out, View, Work, Work.view; core/writes: Cmd, Msg, News, Out, Writes, Writes.held_paths, Writes.new_again, Writes.runs, Writes.text_of, Writes.unsaved, Writes.waiting_paths, Writes.waits; docs: Note; text: Edits, Edits.memory, Kept, Kind, Line, LineIndex, LineIndex.block, LineIndex.lines, Piece, Read, Read.bytes, Read.kind, Refused, Shape, Shape.budget, Shared, Typed, Windows, text::merge3::fn |
| `writes` | 0.44 | 11 | 25 | core/shared: AfterWrite, BaseHash; text: Shared, text::merge3::fn |
| `tree` | 0.46 | 16 | 35 | docs: ChangeKind, Kind, Row, Scan, Scanned, StructureNow, StructureNow.structure, Tree, Tree.base_name, Tree.base_names, Tree.base_of, Tree.can_show, Tree.change, Tree.changes, Tree.changes_dir, Tree.collapse_all, Tree.deleted, Tree.error, Tree.expand_all, Tree.files, Tree.filter_label, Tree.find, Tree.find_regex, Tree.hint_until, Tree.main_checkout, Tree.moved_here, Tree.next_view, Tree.notes, Tree.notes_view, Tree.own_moves, Tree.project_head, Tree.reveal, Tree.root, Tree.rows, Tree.said_of_selected, Tree.scan, Tree.scan_in, Tree.scanned, Tree.scanning, Tree.scroll, Tree.sel, Tree.set_base, Tree.set_own_moves, Tree.settle, Tree.shown_base, Tree.stale, Tree.structure, Tree.toggle, Tree.view, Tree.views, Tree.walking, Tree.watched, Tree.worktree, View, View.is_worktree, View.name; text: Field, Typed |
| `terms_io` | 0.47 | 17 | 36 | core/shared: Programs, Programs.handoff, Programs.home, Programs.shell, core::shared::fn; session: Command, Fact, Message, News, News.ended, News.facts, News.finished, News.messages, Output, Snap, State, session::fn, session::shells::fn |
| `work` | 0.50 | 17 | 34 | core/shared: Latest, Latest.cancel, Latest.resolve, Latest.start, Latest.value, Ticket; docs: AtBase, BaseSaid, Rev; text: DeltaText, DiffAsk, Row, text::markdown::fn |
| `rekey` | 0.52 | 27 | 52 | agent: Api; keys: Clash, Key, KeySeq, Keymap, Keymap.legacy, Pane, keys::actions::fn, keys::free::fn, keys::seq::fn; setup: Names |
| `board_link` | 0.52 | 13 | 25 | board: End, Event, How, Line, Msg, SessionInfo, State, State.apply, State.choice, State.history, State.live_posts, State.msg, State.msgs, State.pending, State.taken, State.taken_as, board::fn; core/shared: core::shared::fn |
| `chat_input` | 0.54 | 56 | 104 | agent: Attachment, Command; core/shared: At, At.instant, Chip, Chip.attach, Chip.context, Chip.label, Latest, Latest.cancel, Latest.resolve, Latest.start, Question, Ticket, core::shared::chip_text::fn, core::shared::fn, core::shared::rank::fn; docs: Opened; setup: DraftChip, InputDraft, InputDraft.about, InputDraft.chips, InputDraft.context, InputDraft.default, InputDraft.text, SavedChip, Sent, Sent.chips, Sent.text; text: DateFormat, DateKey, Editor, Editor.clone, Editor.col, Editor.dirty, Editor.in_fence, Editor.is_empty, Editor.lines, Editor.move_to_end, Editor.opens_fence, Editor.row, Editor.take, Editor.text, Editor.type_str, text::edit::fn |
| `root` | 0.54 | 1855 | 3407 | agent: Api, Attachment, Cmd, Event, Question; board: Msg, Msg.from, SessionInfo, board::deliver::fn, board::ids::fn; core/agent: Agent, Agent.board, Agent.chat, Agent.cli, Agent.hold, Agent.jobs, Agent.link_view, Agent.names, Agent.sides, Agent.threads, Agent.titles, Agent.view, Cmd, Heard, Msg, Out, core::agent::fn; core/agent_log: AgentLog, Cmd, Msg, Out; core/attention: Attention, Attention.blinking, Attention.blinks, Attention.focused, Attention.fork_since, Attention.forks, Attention.forks_since, Attention.since, Attention.sound, Msg, Out, SafeCmd; core/background: Background, Background.draw, Background.height, Background.list, Background.of, Bg, Cmd, Group, Msg, Out; core/base_pick: BasePick, BasePick.armed, BasePick.window, Cmd, Found, Label, Msg, Out, Stage, Window; core/board_link: BoardWatch, Msg, Out, Session; core/chat_input: ChipMove, ChipView, Cmd, Composer, EditMsg, EditOut, Msg, Out; core/codex_trust: Answer, Cmd, CodexTrust, CodexTrust.asking, CodexTrust.asking_recipe, Msg, Out; core/conflicts: Light, Msg, Row, Side, Versions, core::conflicts::view::fn; core/copies: Cmd, Copies, Msg, Out; core/docs: Cmd, Docs, Docs.all_tabs, Docs.as_is, Docs.as_now, Docs.backup_holds, Docs.body_of, Docs.branch_at, Docs.chosen_document, Docs.complete_folder, Docs.confirm_text, Docs.conflicts_view, Docs.find_view, Docs.follows, Docs.free_path, Docs.head_moved, Docs.held_after, Docs.in_root, Docs.is_there, Docs.large, Docs.large_view, Docs.last_look, Docs.library_view, Docs.logs, Docs.moves_from, Docs.moves_into, Docs.moves_refused, Docs.moves_under, Docs.moves_wait, Docs.note, Docs.note_index, Docs.prompt_waits, Docs.recap_next, Docs.rule_stamps, Docs.rules_for, Docs.shows, Docs.tabs, Docs.tag_patterns, Docs.templates, Docs.text_of, Docs.texts_in_no_file, Docs.titles, Docs.tree_moves_under, Docs.tree_view, Docs.words_for, Docs.work, Docs.work_view, Docs.worktree_of, Docs.writer, Docs.writes, Edit, FieldAt, FieldMsg, Follow, Large, LargeCmd, Move, Msg, News, Out, Part, Row, Saved, Step, View, Waiting, Waiting.path, core::docs::large::editing::fn; core/editor: Body, Change, Column.get, Comments, Flags, Geometry, Geometry.code, Geometry.head, Geometry.kept, Geometry.key, Geometry.note, Geometry.rows, Geometry.text, LineRows, Mode, Msg, Out, Pass, Reader, Say, TextPlace, TextPlace.anchor, TextPlace.cursor, TextPlace.in_head, TextPlace.lead, Texts, core::editor::reader::fn; core/find: Msg, Out, Row, Row.at, Row.path, Row.path_hits, Row.title; core/fonts: Cmd, FontTip, FontTip.view, Key, Msg, Out, SafeCmd; core/help: KeyHelp, KeyHelp.draw, KeyHelp.view, Msg; core/hold: Msg, core::hold::fn; core/images: Msg; core/jobs: Msg, Out; core/key_seq: KeySeq, KeySeq.follows, Msg, Seq; core/library: FilePrompt, Msg, News, Out; core/link: Msg, Question; core/link_open: Cmd, CodeLine, LinkOpen, Msg, News, NoLink, Out; core/logs: Msg; core/lsp: Held, Key, Lsp, Lsp.ready, Lsp.running, Lsp.serves, Lsp.state, Lsp.view, Lsp.wake_at, Lsp.wants_text, LspCmd, Msg, News, Other, Out, Seen, Shows, State, Want, Wanted; core/meta: Meta, Msg, Out, core::meta::fn; core/music: Cmd, Msg, Music, Music.view, Out; core/names: Msg, Out, core::names::fn; core/nav: At, Focused, Here, Landed, Landed.item, Landed.name, Msg, Name, Nav, Nav.hover, Nav.occ, Nav.view, Nav.waits, Out, Seen, Shown, Spot; core/picker: Msg, Out, ThemePicker, ThemePicker.open, ThemePicker.view; core/pointer: Cmd, Context, Msg, Out, Pointer, Pointer.view; core/recaps: Msg; core/rekey: Cmd, FloatButton, KeyTarget, Look, Msg, Out, Rekey, Rekey.draw, Rekey.view; core/reviews: Msg, Out, Review; core/shared: AfterWrite, Ask, At, At.instant, At.local, At.since, At.today, Changed, Changed.absent, Changed.follow, Changed.git, Changed.notes, Changed.structure, Changed.worktree, Chip, FileOp, Focus, Item, Items, Items.command_before, Latest, Latest.cancel, Latest.edit, Latest.resolve, Latest.start, Latest.value, Other, Outgoing, Outgoing.fresh, Outgoing.question, Outgoing.text, Place, Programs, Programs.clone, Question, Question.doc, Question.shown, Question.text, Question.with_doc, RecapInput, RecapInput.commit, RecapInput.head, RecapInput.rel, RecapInput.text, Refusal, StepOutput, StepOutput.lines, Ticket, ToolUse, Visible, Wrap, core::shared::fn; core/side: Msg, Side, SidePanels; core/side_chats: Msg, Out, core::side_chats::fn, core::side_chats::names::fn; core/status: Msg, Status, Status.ends_at, Status.view; core/syntax_ask: Cmd, Msg, Out, SyntaxAsk, SyntaxAsk.asking, SyntaxAsk.due, SyntaxAsk.view; core/tabs: Files, Msg, Out, SessionMsg, Tabs, View, Whose; core/terms_io: Msg, Said, Terminals; core/tips: Cmd, Msg, Out, Tips, Tips.open, Tips.status, core::tips::fn; core/titles: Msg, Out, TitleJob, TitleJob.old, TitleJob.opened, core::titles::fn; core/transcript: Choice, Frozen, Frozen.items, Frozen.laid, ItemInks, ItemInks.rows, Laid, Msg, Out, RowPlace, Thread, Thread.items, Threads, Threads.get, core::transcript::laid::follow::fn, core::transcript::lay::after::fn, core::transcript::lay::chips::fn, core::transcript::lay::fn, core::transcript::lay::steps::fn, core::transcript::thread::fn; core/tree: Msg, Out, View, View.base, View.changes, View.changes_dir, View.changes_shown, View.error, View.filter, View.label, View.main_checkout, View.project, View.regex, View.scanning, View.view, View.walking, View.worktree; core/version: Msg, Out, Update, Update.latest; core/watch_limit: Answer, Msg, Out, WatchLimit, WatchLimit.asking, WatchLimit.view; core/work: Msg, Out; core/writes: Msg, Out; docs: FindRules, Kind, Look, Note, Note.created, Note.modified, Note.path, Note.title, Row, Row.depth, Row.kind, Row.name, Row.rel, Row.section, Scan, Seen, Seen.backups, Source, Stamp, View, docs::notes::fn, docs::search::fn, docs::structure::fn, docs::tree::worktree::fn; keys: Key, KeySeq, Keymap, Keymap.act, Keymap.first, Keymap.get, Keymap.get_or_plain, Keymap.has_default_key, Keymap.hint, Keymap.key, Keymap.keys_of, Keymap.legacy, Pane, keys::act::resolve::fn, keys::actions::fn, keys::seq::fn; lsp: Answer, Kind, Place, Place.column, Place.line, Place.path, Place.text, Symbol, Symbol.container, Symbol.item, Symbol.name, Symbol.place, lsp::entry::fn; responsiveness: Responsiveness, Responsiveness.drawn, Responsiveness.end, Responsiveness.framed, Responsiveness.frames, Responsiveness.input, Responsiveness.ran, Responsiveness.take, Stamp, Work; session: Command, Message, Output, Output.done, Output.dropped, Output.exit, State, session::codex_hooks::fn, session::fn, session::keys::fn, session::messages::fn, session::mouse::fn, session::shells::fn; setup: AgentEnv, AgentEnv.agents_error, AgentEnv.off, AgentEnv.profile, AgentEnv.shell_vars, AgentEnv.sources, AgentEnv.trusted, AgentEnv.untrusted, AgentEnv.vars, History.list, History.merge, History.push, LastDoc, Names, NotesRepo, Opened, Profile, Recap, Snapshot, Sources, State, State.code_column, State.column, State.drafts, State.file, State.files, State.forget_note, State.fork_numbers, State.history, State.move_note, State.moves, State.names, State.recent, State.session, State.session_docs, State.session_tabs, State.set_session, State.show_recap, State.take_session, State.text, State.theme, State.threads, State.tree, State.tree_all, State.tree_view, State.widths, UserConfig, UserConfig.auto_recap, UserConfig.find, UserConfig.highlight, UserConfig.keymap, UserConfig.lsp, UserConfig.music, UserConfig.sound, UserConfig.tips, UserConfig.width, setup::answers::fn, setup::codex_trust::fn, setup::config::profile::fn, setup::state::fn; telemetry: Event, Trigger; text: Ask, BlockState, BlockView, BlockView.above, BlockView.code, BlockView.line, BlockView.line_rows, BlockView.lines, BlockView.row, BlockView.rows, BlockView.src, BlockView.starts, BlockView.state, BlockView.text, DateFormat, DateKey, Decor, Decor.is_empty, DeltaText, DiffAsk, Dir, Editor, Field, Highlight, Hue, Ink, Kept, Kept.block_of_word, Kept.view, Lit, Live, Live.block, Live.line, Live.row, Live.rows, Live.words, Live.words_before, Loglets, Mark, Place, Range, Region, Rendered.lines, Rendered.words, Row, Row.text, Selection, Selection.anchor, Selection.chat, Selection.head, Selection.rect, Selection.region, Shape, Shared, SoftStop, SoftStop.step, Typed, text::align::fn, text::boxtable::fn, text::code::fn, text::decor::fn, text::editor::fn, text::link_ref::fn, text::markdown::blocks::fn, text::markdown::code::fn, text::markdown::fn, text::select::fn, text::windows::fn |
| `find` | 0.55 | 48 | 88 | core/shared: Latest, Latest.resolve, Latest.start, Latest.value, Ticket; docs: Ask, DirAsk, FindRules, FindRules.order, FindRules.page, Hit, Note, Order, Order.name, Order.other, Out, Snippet, docs::find_member::fn, docs::grep::fn, docs::search::fn; lsp: Symbol; setup: Sources; text: CodeKinds, Field, Field.set, Field.starts_with, Field.strip_prefix, Field.trim, Kept, Typed |
| `link` | 0.57 | 16 | 28 | agent: Api, Attachment, Cmd; setup: Kind |
| `pointer` | 0.61 | 11 | 18 | core/shared: Focus; text: Region, Selection |
| `shared` | 0.63 | 17 | 27 | agent: Attachment, Pick, Question, ToolInfo, ToolState; docs: docs::notes::sums::fn; session: Command; text: Shared, text::code::fn |
| `editor` | 0.64 | 70 | 110 | core/root: core::ui::memo::fn; core/shared: At, At.instant, At.local, Latest, Latest.cancel, Latest.is_waiting, Latest.resolve, Latest.start, Ticket; text: Annotation, DateFormat, DateKey, Dir, Editor, Editor.anchor, Editor.as_own_document, Editor.col, Editor.date, Editor.dirty, Editor.lines, Editor.logged_again, Editor.row, Editor.trim_text_end, Editor.version, Editor.want_x, Kept, Kept.anchor_rows, Kept.annotate, Kept.comment, Kept.live, Kept.remade, Kept.renders, Kept.reserve, Live, Loglet, Mark, Range, Remade, Remade.from, Remade.to, Shared, SoftStop, SoftStop.step, text::boxtable::fn, text::code::fn, text::edit::fn |
| `background` | 0.67 | 12 | 18 | core/shared: LogFailure; procs: Proc, procs::fn; session: session::fn |
| `side_chats` | 0.68 | 17 | 25 | agent: Choice; board: board::ids::fn; core/shared: Outgoing, core::shared::fn |
| `names` | 0.71 | 5 | 7 | core/shared: Item, Items |
| `link_open` | 0.73 | 24 | 33 | core/shared: Latest, Latest.edit, Latest.resolve, Latest.start, Latest.value, Latest.waiting, Ticket; text: Found, Target, text::link_ref::fn |
| `recaps` | 0.73 | 8 | 11 | core/shared: RecapInput |
| `tabs` | 0.75 | 40 | 53 | core/shared: Latest, Latest.resolve, Latest.start, Latest.value, Latest.waiting, Ticket, core::shared::renamed::fn; setup: LastDoc, LastDoc.path |
| `lsp` | 0.76 | 44 | 58 | core/shared: Latest; lsp: Answer, Choice, Cmd, Kind, Language, Language.command, Limits, Listed, lsp::entry::fn |
| `base_pick` | 0.78 | 21 | 27 | core/shared: Latest, Latest.resolve, Latest.start, Ticket; text: Field, Field.key, Field.set, Field.text, Typed |
| `agent_log` | 0.83 | 5 | 6 | core/shared: LogFailure |
| `conflicts` | 0.83 | 40 | 48 | agent: Api; core/shared: BaseHash; docs: Stamp |
| `nav` | 0.86 | 55 | 64 | lsp: Access, CallItem, Kind, Occurrence; text: Row |
| `attention` | 1.00 | 4 | 4 |  |
| `codex_trust` | 1.00 | 11 | 11 |  |
| `copies` | 1.00 | 5 | 5 |  |
| `fonts` | 1.00 | 13 | 13 |  |
| `hold` | 1.00 | 3 | 3 |  |
| `images` | 1.00 | 3 | 3 |  |
| `meta` | 1.00 | 6 | 6 |  |
| `music` | 1.00 | 9 | 9 |  |
| `picker` | 1.00 | 3 | 3 |  |
| `reviews` | 1.00 | 4 | 4 |  |
| `side` | 1.00 | 7 | 7 |  |
| `status` | 1.00 | 3 | 3 |  |
| `syntax_ask` | 1.00 | 6 | 6 |  |
| `tips` | 1.00 | 5 | 5 |  |
| `titles` | 1.00 | 8 | 8 |  |
| `version` | 1.00 | 3 | 3 |  |
| `watch_limit` | 1.00 | 7 | 7 |  |

## Cohesion of the modules

Lowest first; a target is a type, or `Type.member` for a read.

| Group | Cohesion | Inner | All | Leaving edges by target |
| --- | ---: | ---: | ---: | --- |
| `agent::api::cli` | 0.00 | 0 | 3 | agent: Api, Api.effort, Api.env, Api.model, Api.path, Image, agent::api::fn |
| `agent::sessions` | 0.00 | 0 | 4 | agent: Event, Shared, Shared.keys, Shared.loading, agent::model::fn; mcp: mcp::fn |
| `bin::zendo-mock-agent::turn` | 0.00 | 0 | 1 | bin: bin::zendo-mock-agent::tasks::fn |
| `bin::zendo-mock-panic::main` | 0.00 | 0 | 4 | runtime: Restore, Writer, runtime::terminal::modes::fn, runtime::tty::fn |
| `board` | 0.00 | 0 | 1 | procs: procs::fn |
| `board::compact` | 0.00 | 0 | 6 | board: Event, Line, Msg, State, State.msgs, State.posts, board::events::fn, board::state_posts::fn |
| `board::deliver` | 0.00 | 0 | 3 | board: Kind.initiation, Kind.name, Msg, Msg.from, Msg.in_reply_to, Msg.kind, Msg.status, Msg.to, board::ids::fn |
| `board::ids` | 0.00 | 0 | 1 | core/shared: core::shared::fn |
| `board::state` | 0.00 | 0 | 11 | board: End, Event, How, Kind.initiation, Line, Line.at, Line.ev, Msg, Msg.from, Msg.id, Msg.kind, Msg.reply_to, Msg.repo, Msg.to, PostState, board::events::fn, board::ids::fn, board::state_posts::fn; core/shared: core::shared::fn |
| `board::tools_posts` | 0.00 | 0 | 11 | board: Ctx, Ctx.journal, Ctx.repo, Ctx.session, Event, Journal.beats, Journal.last_beat, Journal.now, Journal.state, Post, PostState, PostState.end, State, board::events::fn, board::fn, board::ids::fn, board::tools::fn; core/shared: core::shared::fn |
| `core::agent::cmd` | 0.00 | 0 | 6 | core/board_link: Cmd; core/chat_input: Cmd; core/jobs: Cmd; core/link: Cmd; core/side_chats: Cmd; core/terms_io: TermCmd |
| `core::agent::view` | 0.00 | 0 | 8 | core/root: ChatView, Msg, Out; core/shared: At; core/transcript: Msg, Out, Threads, core::transcript::fn |
| `core::app` | 0.00 | 0 | 37 | core/agent: Agent; core/agent_log: AgentLog; core/attention: Attention; core/background: Background; core/base_pick: BasePick; core/copies: Copies; core/docs: Docs; core/fonts: FontTip; core/help: KeyHelp; core/key_seq: KeySeq; core/link_open: LinkOpen; core/lsp: Lsp; core/music: Music; core/nav: Nav; core/picker: ThemePicker; core/pointer: Pointer; core/rekey: Rekey; core/root: Config, Facts, Held, Overlays, Own, StepWait, TabRun, Waits, Wakes; core/shared: At, Focus; core/side: SidePanels; core/status: Status; core/syntax_ask: SyntaxAsk; core/tips: Tips; core/version: Update; core/watch_limit: WatchLimit; keys: Keymap; responsiveness: Responsiveness; setup: State |
| `core::app::after` | 0.00 | 0 | 15 | core/agent: Agent.cli, Agent.link_view, Agent.threads; core/docs: Docs.writer; core/editor: Pass; core/root: App, App.agent, App.cfg, App.docs, App.keys, App.now, App.state, Config.agent, core::app::fn, core::app::info::fn; core/shared: At.instant, core::shared::fn; core/transcript: core::transcript::lay::after::fn; keys: Keymap.key, Pane; setup: State.session; text: Place, Row |
| `core::app::app_config` | 0.00 | 0 | 3 | core/shared: Programs; setup: AgentEnv, AgentEnv.profile, NotesRepo |
| `core::app::at_keys` | 0.00 | 0 | 13 | agent: Attachment; core/agent: Msg; core/chat_input: Msg; core/docs: Docs.templates; core/root: App, App.cfg, App.docs, App.keys, Commands, Config.root, core::app::chat::fn, core::app::events::fn, core::app::info::fn, core::app::library::fn, core::app::side_info::fn; keys: Keymap.get, Keymap.get_or_plain |
| `core::app::attention` | 0.00 | 0 | 26 | core/agent: Agent.cli, Agent.sides, Agent.view, Msg; core/attention: Attention.blinks, Attention.focused, Attention.fork_since, Attention.forks, Attention.forks_since, Attention.since, Msg, Out; core/docs: Docs.writer; core/editor: Mode; core/music: Msg; core/picker: ThemePicker.open; core/root: App, App.agent, App.attention, App.cfg, App.docs, App.now, App.picker, App.state, Cmd, Commands, Config.agent_env, SafeCmd, Setting, core::app::events::fn, core::app::files::fn, core::app::music::fn, core::app::side_info::fn, core::app::terminal::fn, core::ui::cli::fn; core/shared: At.instant, core::shared::fn; core/terms_io: Msg; setup: AgentEnv.sources, State.session |
| `core::app::background` | 0.00 | 0 | 24 | core/agent: Agent.cli, Agent.threads, Msg; core/agent_log: Msg; core/background: Background.list, Bg, Group, Msg, Out; core/root: App, App.agent, App.bg, App.now, App.quit, Cmd, Commands, Sub, core::app::events::fn, core::app::info::fn, core::app::new::fn, core::app::side_info::fn; core/shared: At.instant, Item, Items.command_before, core::shared::fn; core/transcript: Msg, Thread, Thread.items, core::transcript::thread::fn; session: session::shells::fn |
| `core::app::base_pick` | 0.00 | 0 | 24 | core/base_pick: Found, Label, Msg, Out; core/rekey: Msg; core/root: App, App.base_pick, App.cfg, App.held, App.keys, App.now, App.overlays, Ask, Cmd, Commands, Config.root, Overlay, Overlays.top, PasteInto, Pointed, Target, core::app::info::fn, core::app::input::fn, core::app::library::fn, core::app::rekey::fn, core::app::tree::fn, core::app::work::fn; core/shared: At.instant, Focus; keys: Keymap.get |
| `core::app::board` | 0.00 | 0 | 19 | board: SessionInfo; core/agent: Agent.board, Agent.cli, Agent.threads, Msg, Out; core/board_link: BoardWatch, Msg, Out, Session; core/root: App, App.agent, App.cfg, App.now, Cmd, Commands, Config.offline, Sub, core::app::board_deliver::fn, core::app::cli::fn, core::app::events::fn, core::app::side_info::fn; core/shared: At.local, core::shared::fn |
| `core::app::board_deliver` | 0.00 | 0 | 27 | agent: Question; board: Msg, Msg.from, board::deliver::fn, board::ids::fn; core/agent: Agent.threads, Msg; core/attention: Msg; core/docs: Docs.library_view; core/root: App, App.agent, App.cfg, App.docs, App.now, App.state, Commands, Config.threads_key, core::app::attention::fn, core::app::board::fn, core::app::chat::fn, core::app::events::fn, core::app::side_info::fn, core::app::work::names::fn; core/shared: Ask, At.instant, Item, Outgoing, core::shared::fn; core/side_chats: core::side_chats::names::fn; core/terms_io: Msg; core/transcript: Msg; session: session::messages::fn; setup: State.session |
| `core::app::branch` | 0.00 | 0 | 13 | core/docs: Docs.all_tabs, Docs.branch_at, Docs.library_view, Docs.tree_view, Docs.worktree_of, Docs.writer; core/editor: Mode, Pass; core/picker: ThemePicker.open; core/root: App, App.cfg, App.docs, App.focus, App.picker, App.state, Config.root, core::app::info::fn; core/shared: Focus, Other, core::shared::fn; docs: docs::tree::worktree::fn; setup: LastDoc, State.recent, State.session, State.session_docs, State.tree |
| `core::app::chat` | 0.00 | 0 | 62 | agent: Attachment; core/agent: Agent.chat, Agent.cli, Agent.hold, Agent.link_view, Agent.threads, Agent.view, Msg, Out; core/board_link: Msg; core/chat_input: Msg, Out; core/docs: Docs.library_view, Docs.writer, Msg; core/editor: Mode, Msg, Pass; core/link: Msg; core/picker: Msg; core/root: App, App.agent, App.cfg, App.docs, App.focus, App.held, App.keys, App.now, App.state, App.tab_run, Ask, Commands, Config.agent, Config.agent_env, Config.offline, Config.root, Config.threads_key, Msg, Overlay, Panel, Told, core::app::chat::prompt::fn, core::app::chip_keys::tools::fn, core::app::cli::fn, core::app::cmd::fn, core::app::events::fn, core::app::field_keys::fn, core::app::files::fn, core::app::files_apply::fn, core::app::find::fn, core::app::float::fn, core::app::forks::fn, core::app::fresh::fn, core::app::held::fn, core::app::info::fn, core::app::library::fn, core::app::modes::fn, core::app::overlays::fn, core::app::side_chat::fn, core::app::side_chat::keys::fn, core::app::side_info::fn, core::app::steps::fn, core::app::terminal::fn, core::app::undo::fn, core::app::work::image_names::fn; core/shared: At.instant, Chip, Focus, Outgoing, Outgoing.fresh, Outgoing.text, Question, Question.doc, Question.shown, Question.text, Question.with_doc, core::shared::fn; core/side_chats: core::side_chats::names::fn; core/terms_io: Msg; core/transcript: Msg; keys: Keymap.hint, Pane; setup: AgentEnv.vars, State.drafts, State.session, State.tree; text: DateKey |
| `core::app::chat::prompt` | 0.00 | 0 | 14 | core/agent: Agent.threads; core/docs: Docs.library_view, Docs.rules_for, Docs.writer; core/editor: Mode, Pass; core/root: App, App.agent, App.docs, Commands, core::app::board::fn, core::app::chat::fn, core::app::fn, core::app::info::fn, core::app::side_info::fn, core::app::version::fn; core/transcript: Thread, core::transcript::thread::fn |
| `core::app::chat_keys` | 0.00 | 0 | 46 | core/agent: Agent.cli, Agent.threads, Msg, Out; core/chat_input: EditMsg, EditOut, Msg; core/docs: Docs.writer, Msg; core/editor: Msg, Pass; core/root: App, App.agent, App.docs, App.focus, App.held, App.keys, App.machine, App.now, App.state, Ask, Cmd, Commands, Facts.dates, Msg, PasteInto, Then, core::app::at_keys::fn, core::app::chat::fn, core::app::chip_keys::tools::fn, core::app::cli::fn, core::app::cmd::fn, core::app::events::fn, core::app::files_apply::fn, core::app::fit::fn, core::app::forks::fn, core::app::forks::io::fn, core::app::fresh::fn, core::app::info::fn, core::app::questions::fn, core::app::side_chat::fn, core::app::side_chat::keys::fn, core::app::side_info::fn, core::app::steps::fn, core::app::terminal::fn; core/shared: At.instant, At.local, Focus, Question, core::shared::fn; core/side_chats: core::side_chats::names::fn; core/transcript: Msg; keys: Keymap.get, keys::act::resolve::fn; setup: History.list, History.merge, History.push, State.history, State.session |
| `core::app::chat_view::msg` | 0.00 | 0 | 3 | core/root: Refreeze; core/shared: At; text: Row |
| `core::app::chat_view::transcript::places` | 0.00 | 0 | 1 | core/transcript: RowPlace |
| `core::app::chip_keys` | 0.00 | 0 | 10 | core/agent: Msg; core/chat_input: ChipMove, Msg; core/root: App, App.keys, Commands, core::app::events::fn, core::app::info::fn, core::app::side_info::fn, core::ui::chip_view::fn; keys: Keymap.get |
| `core::app::chip_keys::tools` | 0.00 | 0 | 15 | core/agent: Agent.sides; core/chat_input: Msg; core/docs: Docs.as_is, Docs.body_of, Docs.library_view; core/editor: Pass; core/root: App, App.agent, App.cfg, App.docs, Commands, Config.root, core::app::chip_keys::fn, core::app::fn, core::app::info::fn, core::app::side_info::fn, core::app::version::fn; core/shared: core::shared::fn; core/transcript: core::transcript::thread::fn |
| `core::app::cli` | 0.00 | 0 | 41 | core/agent: Agent.cli, Agent.threads, Msg, Out; core/background: Msg; core/board_link: Msg; core/docs: Docs.large, Docs.library_view, Docs.moves_wait, Docs.writes; core/hold: Msg; core/root: App, App.agent, App.cfg, App.docs, App.keys, App.now, App.quit, App.state, Commands, Config.root, Config.threads_key, Msg, core::app::attention::fn, core::app::background::fn, core::app::chat::fn, core::app::cli::codex_hooks::fn, core::app::cli::forks::fn, core::app::count::fn, core::app::events::fn, core::app::find::fn, core::app::info::fn, core::app::side_chat::keys::fn, core::app::side_info::fn, core::app::work::fn, core::app::work::names::fn; core/shared: At.instant, At.since, Chip, Item, core::shared::fn; core/side_chats: core::side_chats::names::fn; core/terms_io: Msg, Said; core/transcript: Msg; keys: Keymap.get, Keymap.key, Pane; session: Command, Message, session::fn, session::keys::fn, session::messages::fn; setup: State.session |
| `core::app::cli::codex_hooks` | 0.00 | 0 | 12 | core/agent: Msg; core/codex_trust: Msg, Out; core/root: App, App.machine, Cmd, Commands, Facts.codex, core::app::cli::fn, core::app::events::fn, core::app::info::fn; core/terms_io: Msg; session: session::codex_hooks::fn |
| `core::app::cli::codex_keys` | 0.00 | 0 | 10 | core/codex_trust: Answer, Msg; core/root: App, App.keys, Commands, Overlay, Pointed, Target, core::app::cli::codex_hooks::fn, core::app::syntax_question::fn; keys: Keymap.get |
| `core::app::cli::forks` | 0.00 | 0 | 19 | board: board::ids::fn; core/agent: Agent.cli, Agent.hold, Agent.view, Msg, Out; core/root: App, App.agent, App.cfg, App.state, Commands, Config.threads_key, core::app::chat::fn, core::app::cmd::fn, core::app::events::fn, core::app::forks::fn, core::app::info::fn; core/shared: core::shared::fn; core/side_chats: core::side_chats::names::fn; core/terms_io: Msg, Said; core/transcript: Msg, core::transcript::thread::fn; setup: State.set_session |
| `core::app::cmd::own_text` | 0.00 | 0 | 1 | text: Loglets |
| `core::app::cmd::setting` | 0.00 | 0 | 1 | setup: UserConfig, UserConfig.highlight, UserConfig.music, UserConfig.sound, UserConfig.tips |
| `core::app::code_nav` | 0.00 | 0 | 45 | core/docs: Docs.library_view, Docs.writer, Msg; core/editor: Mode, Msg, Pass; core/link_open: NoLink; core/lsp: Lsp.serves, Other, Want; core/nav: Focused, Landed, Landed.item, Landed.name, Msg, Nav.waits, Out, Spot; core/root: App, App.docs, App.focus, App.keys, App.lsp, App.nav, App.overlays, Asked, Asked.indexing, Commands, Overlay, Overlays.has, core::app::code_nav::comments::fn, core::app::code_nav::hover::fn, core::app::code_nav::occurrences::fn, core::app::code_nav::search::fn, core::app::count::fn, core::app::files::fn, core::app::files_apply::fn, core::app::fit::fn, core::app::info::fn, core::app::input::fn, core::app::jumps::fn, core::app::link_open::fn, core::app::lsp::fn, core::app::read::large::fn, core::app::write_large::fn; core/shared: Focus, Place; keys: Keymap.act, Keymap.get, Pane, keys::act::resolve::fn; lsp: Answer, Kind, Place, Place.column, Place.line, Place.path, Symbol, Symbol.item, Symbol.name, Symbol.place; text: text::select::fn |
| `core::app::code_nav::hover` | 0.00 | 0 | 39 | core/agent: Agent.cli; core/attention: Attention.focused; core/docs: Docs.library_view, Docs.writer; core/editor: Pass; core/lsp: Want; core/nav: Here, Msg, Name, Nav.hover, Nav.view, Out, Shown, Spot; core/pointer: Msg; core/root: App, App.agent, App.attention, App.docs, App.focus, App.nav, App.now, App.overlays, Commands, Overlays.top, Pointed, Pointed.under, Target, core::app::code_nav::fn, core::app::code_nav::hover::lay::fn, core::app::cursor_map::fn, core::app::fit::fn, core::app::info::fn, core::app::link_open::fn, core::app::lsp::fn, core::app::pointer::fn, core::app::write_rows::fn, core::ui::code_hover::fn, core::ui::read_plan::fn; core/shared: At.instant, Focus; keys: Pane; lsp: Answer, Kind; text: Region, text::editor::fn, text::select::fn |
| `core::app::code_nav::hover::lay` | 0.00 | 0 | 3 | text: Row, text::markdown::code::fn, text::markdown::fn |
| `core::app::code_nav::occurrences` | 0.00 | 0 | 28 | core/agent: Agent.cli; core/docs: Docs.library_view, Docs.writer; core/editor: Mode, Pass; core/lsp: Want; core/nav: At, Msg, Nav.occ, Nav.view, Out; core/root: App, App.agent, App.docs, App.focus, App.nav, App.now, App.overlays, Commands, Overlays.top, RowSpan, core::app::code_nav::fn, core::app::code_nav::hover::fn, core::app::cursor_map::fn, core::app::fit::fn, core::app::info::fn, core::app::link_open::fn, core::app::lsp::fn, core::app::write_rows::fn, core::ui::read_plan::fn; core/shared: At.instant, Focus; lsp: Answer, Kind |
| `core::app::code_nav::search` | 0.00 | 0 | 17 | core/docs: Docs.find_view, Docs.library_view; core/lsp: Other, Want; core/root: App, App.docs, App.focus, App.overlays, App.state, Commands, Overlay, Overlays.has, core::app::code_nav::fn, core::app::find::fn, core::app::info::fn, core::app::lsp::fn; core/shared: Focus; lsp: Answer, Kind, Place, Place.text, Symbol; setup: State.session |
| `core::app::commands` | 0.00 | 0 | 1 | core/root: Cmd |
| `core::app::conflict` | 0.00 | 0 | 23 | core/agent: Agent.link_view; core/conflicts: Light, Msg, Side, Versions; core/docs: Docs.backup_holds, Docs.conflicts_view, Docs.moves_refused, Docs.texts_in_no_file, Docs.writer, Docs.writes, Msg; core/editor: Mode; core/root: App, App.agent, App.docs, App.keys, App.now, App.quit, App.status, Commands, Pointed, Target, core::app::files::fn, core::app::files_apply::fn, core::app::info::fn, core::app::write_large::fn, core::ui::conflict::fn; core/shared: At.instant, FileOp; core/status: Msg; core/writes: Msg; docs: Stamp; keys: Keymap.get |
| `core::app::count` | 0.00 | 0 | 15 | core/agent: Agent.threads; core/docs: Docs.find_view, Docs.writer; core/editor: Mode; core/root: App, App.agent, App.docs, App.now, App.responsiveness, Cmd, Commands, Commands.root, SafeCmd; core/shared: At.instant, At.local, core::shared::fn; keys: Pane; responsiveness: Responsiveness.drawn, Responsiveness.end, Responsiveness.framed, Responsiveness.frames, Responsiveness.input, Responsiveness.ran, Responsiveness.take, Stamp, Work; telemetry: Trigger; text: Region |
| `core::app::cursor_map` | 0.00 | 0 | 15 | core/docs: Docs.writer, Msg; core/editor: Flags, LineRows, Msg, Pass, Texts; core/root: App, App.docs, Commands, core::app::files_apply::fn, core::app::fit::fn, core::app::info::fn, core::ui::read_plan::fn; text: text::align::fn |
| `core::app::date_keys` | 0.00 | 0 | 12 | core/docs: Msg, Out; core/editor: Msg, Out; core/root: App, App.keys, Commands, core::app::chat::fn, core::app::docs_calls::fn, core::app::files_apply::fn; keys: Keymap.get, Pane; text: DateKey |
| `core::app::decor_ask` | 0.00 | 0 | 12 | core/agent: Agent.threads, Agent.view; core/docs: Docs.find_view, Docs.writer; core/editor: Mode, Pass; core/root: App, App.agent, App.docs, App.focus, App.now, App.screen, Base, Cmd, Commands, core::app::info::fn; core/shared: Focus; text: Highlight, text::decor::fn |
| `core::app::delta` | 0.00 | 0 | 16 | core/docs: Docs.library_view, Docs.work, Docs.writer, Msg; core/editor: Mode, Pass; core/root: App, App.docs, App.focus, App.now, Commands, core::app::files::fn, core::app::fit::fn, core::app::info::fn, core::app::work::fn, core::app::work::recap::fn, core::ui::delta_pane::fn, core::ui::memo::fn; core/shared: Focus; core/work: Msg; text: DiffAsk |
| `core::app::docs_calls` | 0.00 | 0 | 6 | core/docs: Cmd, Msg, Out; core/root: App, App.docs, App.now, Commands, core::app::files_apply::fn |
| `core::app::events` | 0.00 | 0 | 51 | agent: Event; core/agent: Agent.threads, Heard, Msg, Out, core::agent::fn; core/board_link: Msg; core/chat_input: Msg; core/docs: Docs.writer, Msg; core/editor: Msg; core/hold: Msg, core::hold::fn; core/jobs: Msg, Out; core/link: Msg, Question; core/root: App, App.agent, App.cfg, App.docs, App.now, App.state, Cmd, Commands, Commands.link, Commands.terms, Config.threads_key, SafeCmd, Task, core::app::at_keys::fn, core::app::attention::fn, core::app::board::fn, core::app::chat::fn, core::app::chat_keys::fn, core::app::cli::fn, core::app::cmd::fn, core::app::files::fn, core::app::files_apply::fn, core::app::forks::fn, core::app::hold::fn, core::app::info::fn, core::app::new::fn, core::app::questions::fn, core::app::side_chat::fn, core::app::side_info::fn, core::app::terminal::fn, core::app::work::meta::fn, core::app::work::names::fn, core::app::work::recap::fn, core::app::work::review::fn, core::app::work::title::fn; core/shared: Item, core::shared::fn; core/side_chats: core::side_chats::names::fn; core/transcript: Msg, Out; setup: State.session, State.set_session |
| `core::app::field_keys` | 0.00 | 0 | 32 | core/docs: Docs.tree_view, Docs.writer, FieldAt, FieldMsg, Msg, Out; core/editor: Mode, Msg; core/root: App, App.docs, App.held, App.keys, App.now, Ask, Cmd, Commands, Overlay, Panel, PasteInto, Told, core::app::base_pick::fn, core::app::chat::fn, core::app::count::fn, core::app::docs_calls::fn, core::app::files_apply::fn, core::app::find::fn, core::app::held::fn, core::app::info::fn, core::app::input::fn, core::app::overlays::fn, core::app::pointer::fn, core::app::tree::fn, core::app::undo::fn; core/shared: At.instant; keys: Keymap.get, Pane; text: Typed |
| `core::app::files` | 0.00 | 0 | 65 | core/agent: Msg; core/docs: Docs.last_look, Docs.library_view, Docs.writer, Msg, News, Out; core/editor: Mode, Msg, Out, Pass; core/hold: Msg; core/jobs: Msg; core/library: News; core/picker: Msg; core/recaps: Msg; core/root: App, App.cfg, App.docs, App.focus, App.now, App.overlays, App.quit, App.state, Commands, Config.root, Msg, Overlay, Overlays.has, core::app::attention::fn, core::app::board::fn, core::app::branch::fn, core::app::chip_keys::tools::fn, core::app::conflict::fn, core::app::cursor_map::fn, core::app::events::fn, core::app::files_apply::fn, core::app::files_open::fn, core::app::find::fn, core::app::float::fn, core::app::info::fn, core::app::library::fn, core::app::modes::fn, core::app::new::fn, core::app::note_tabs::colors::fn, core::app::note_tabs::fn, core::app::read::large::fn, core::app::steps::fn, core::app::tips::fn, core::app::tree::fn, core::app::undo::fn, core::app::version::fn, core::app::wake::fn, core::app::work::fn, core::app::work::meta::fn, core::app::work::names::fn, core::app::work::recap::fn, core::app::worktree::fn, core::app::write_large::fn, core::ui::read_plan::fn; core/shared: AfterWrite, At.instant, Changed, Changed.absent, Changed.follow, Changed.git, Changed.notes, Changed.structure, Changed.worktree, Focus, Place, core::shared::fn; core/tips: Msg; core/titles: core::titles::fn; core/writes: Msg, Out; docs: Look, Seen, Seen.backups; setup: State.session, State.tree |
| `core::app::files_apply` | 0.00 | 0 | 41 | core/agent: Msg; core/docs: Cmd, Docs.as_now, Docs.complete_folder, Docs.held_after, Docs.logs, Docs.moves_into, Docs.moves_under, Docs.prompt_waits, Docs.tree_moves_under, FieldAt, Follow, Msg, Out; core/editor: Out; core/logs: Msg; core/root: App, App.cfg, App.docs, App.focus, App.keys, App.now, App.quit, App.state, Cmd, Commands, Commands.files, Config.root, Own, OwnText, SafeCmd, Task, core::app::chip_keys::tools::fn, core::app::cmd::fn, core::app::conflict::fn, core::app::events::fn, core::app::field_keys::fn, core::app::files::fn, core::app::files_open::fn, core::app::find::fn, core::app::info::fn, core::app::library::fn, core::app::library_said::fn, core::app::new::fn, core::app::tree::fn, core::app::version::fn, core::app::work::fn, core::app::write_large::fn; core/shared: FileOp, Focus, Refusal; core/titles: Msg; core/transcript: Msg; core/writes: Msg; keys: Keymap.get; setup: State.files, State.forget_note, State.move_note, State.moves, State.recent |
| `core::app::files_open` | 0.00 | 0 | 33 | core/agent: Msg; core/chat_input: Msg; core/docs: Docs.library_view, Docs.writer, Msg; core/editor: Mode, Msg, Pass, TextPlace, core::editor::reader::fn; core/root: App, App.docs, Cmd, Commands, Commands.files, Msg, core::app::chip_keys::fn, core::app::cursor_map::fn, core::app::delta::fn, core::app::events::fn, core::app::files::fn, core::app::files_apply::fn, core::app::fit::fn, core::app::fit::model::fn, core::app::info::fn, core::app::library::fn, core::app::read::large::fn, core::app::side_info::fn, core::app::tree::fn, core::ui::layout::fn, core::ui::read::fn, core::ui::read_plan::fn; core/shared: Place, StepOutput, StepOutput.lines, Visible, Wrap |
| `core::app::find` | 0.00 | 0 | 55 | core/agent: Agent.cli, Msg; core/docs: Docs.find_view, Docs.is_there, Docs.library_view, Docs.tag_patterns, Docs.titles, Docs.writer, FieldAt, Msg, Out; core/editor: Mode, Msg, Pass; core/find: Msg, Out; core/hold: Msg; core/lsp: Want; core/picker: Msg, ThemePicker.open; core/root: App, App.agent, App.cfg, App.docs, App.find_back, App.focus, App.keys, App.now, App.overlays, App.picker, App.state, Cmd, Commands, Config.agent_env, Config.notes_dir, Config.root, Config.user_config, Msg, Overlay, Overlays.has, SafeCmd, Task, core::app::chat::fn, core::app::cmd::fn, core::app::code_nav::search::fn, core::app::events::fn, core::app::field_keys::fn, core::app::files::fn, core::app::files_apply::fn, core::app::fn, core::app::info::fn, core::app::jumps::fn, core::app::lsp::fn, core::app::modes::fn, core::app::note_tabs::fn, core::app::pointer::fn, core::app::selection::fn, core::app::tree::fn, core::app::version::fn, core::ui::find::fn; core/shared: At.local, Focus, Place; core/terms_io: Msg; docs: FindRules; keys: Keymap.get, keys::act::resolve::fn; lsp: Symbol; setup: AgentEnv.sources, Opened, State.recent, State.session, UserConfig, UserConfig.find |
| `core::app::fit` | 0.00 | 0 | 43 | core/agent: Msg; core/docs: Docs.writer, Msg; core/editor: Geometry, Mode, Msg, Pass; core/rekey: Msg; core/root: App, App.docs, App.focus, App.now, App.overlays, App.screen, App.side, App.sized, App.state, Commands, Msg, Overlays.top, ScreenLayout, Target, WritePlan, core::app::delta::fn, core::app::events::fn, core::app::files_open::fn, core::app::find::fn, core::app::fit::chat::fn, core::app::fit::model::fn, core::app::fit::place::fn, core::app::input::fn, core::app::overlays::fn, core::app::read::large::fn, core::app::rekey::fn, core::app::tree::fn, core::app::work::fn, core::app::work::review::fn, core::ui::chat_plan::fn, core::ui::delta_pane::fn, core::ui::float::fn, core::ui::fn, core::ui::read_plan::fn, core::ui::tree::fn, core::ui::write::fn; core/shared: At, Focus; core/side: Msg; core/terms_io: Msg; setup: State.tree; text: Decor |
| `core::app::fit::model` | 0.00 | 0 | 19 | core/docs: Docs.library_view, Docs.text_of, Docs.writer, Msg; core/editor: Body, Change, Geometry, Msg, Pass, TextPlace; core/root: App, App.docs, App.machine, App.sized, Commands, Facts.plain_past, core::app::files_apply::fn, core::app::fit::fn, core::app::info::fn, core::ui::read_plan::fn, core::ui::write::fn; text: Mark, text::windows::fn |
| `core::app::fit::place` | 0.00 | 0 | 14 | core/docs: Docs.writer, Msg; core/editor: Column.get, Geometry, Geometry.code, Geometry.head, Geometry.kept, Geometry.key, Geometry.note, Geometry.rows, Geometry.text, Msg, Pass, TextPlace, TextPlace.anchor, TextPlace.cursor, TextPlace.in_head, TextPlace.lead; core/root: App, App.docs, Commands, core::app::cursor_map::fn, core::app::files_apply::fn, core::app::fit::fn, core::app::info::fn, core::ui::read_plan::fn |
| `core::app::float` | 0.00 | 0 | 20 | core/docs: Docs.writer, Msg; core/editor: Mode, Msg; core/root: App, App.cfg, App.docs, App.keys, Commands, Config.notes_off, core::app::count::fn, core::app::date_keys::fn, core::app::files::fn, core::app::files_apply::fn, core::app::files_open::fn, core::app::find::fn, core::app::input::fn, core::app::selection::fn, core::app::steps::fn, core::app::work::title::fn, core::app::write::fn; keys: Keymap.get, Pane |
| `core::app::fonts` | 0.00 | 0 | 10 | core/fonts: Key, Msg, Out; core/root: App, App.font_tip, Cmd, Commands, Pointed, SafeCmd, Target, core::app::info::fn |
| `core::app::forks` | 0.00 | 0 | 31 | board: board::ids::fn; core/agent: Agent.cli, Agent.link_view, Agent.sides, Msg; core/chat_input: Msg; core/root: App, App.agent, App.cfg, App.fork_waits, App.state, Commands, Config.threads_key, Then, WaitMsg, WaitOut, Waiting, core::app::chat::fn, core::app::cli::fn, core::app::cmd::fn, core::app::events::fn, core::app::forks::io::fn, core::app::info::fn, core::app::questions::fn, core::app::side_chat::fn, core::app::side_info::fn; core/shared: Ask, Item, Question, Question.shown, Question.text, core::shared::fn; core/side_chats: Msg, Out, core::side_chats::fn, core::side_chats::names::fn; core/transcript: Msg, core::transcript::thread::fn; setup: State.fork_numbers, State.session, State.take_session, State.threads |
| `core::app::fresh` | 0.00 | 0 | 13 | core/agent: Msg; core/root: App, App.cfg, App.state, Commands, Config.threads_key, core::app::chat::fn, core::app::cmd::fn, core::app::events::fn, core::app::side_chat::keys::fn; core/shared: Outgoing, Outgoing.question, Outgoing.text, core::shared::fn; core/transcript: Msg, core::transcript::thread::fn; setup: State.names, State.take_session |
| `core::app::held` | 0.00 | 0 | 7 | core/root: App, App.held, App.now, Ask, Commands, Commands.root, Held.waits, Told, core::app::step::fn; core/shared: At.instant |
| `core::app::hold` | 0.00 | 0 | 13 | core/agent: Agent.hold, Msg; core/hold: Msg; core/root: App, App.agent, App.keys, App.now, Commands, core::app::cli::forks::fn, core::app::count::fn, core::app::events::fn, core::app::info::fn, core::app::undo::fn; core/shared: At.instant; keys: Keymap.get, Keymap.key, Pane |
| `core::app::info` | 0.00 | 0 | 36 | core/agent: Agent.chat, Agent.cli, Agent.link_view, Agent.sides, Agent.view, Msg; core/base_pick: BasePick, BasePick.armed; core/chat_input: Composer, Msg; core/docs: Docs.library_view, Docs.note, Docs.note_index, Docs.words_for, Docs.worktree_of, Docs.writer; core/editor: Mode, Pass; core/picker: ThemePicker.open, ThemePicker.view; core/root: App, App.agent, App.base_pick, App.cfg, App.docs, App.identity, App.now, App.picker, App.red, App.side, App.sized, App.start_waits, App.state, App.status, App.width_default, Commands, Config.agent, Config.agent_env, Config.notes_dir, Config.notes_repo, Config.root, Theme, core::app::chat::fn, core::app::cmd::fn, core::app::events::fn, core::app::fit::fn, core::app::fn, core::app::new::fn, core::app::side_info::fn, core::app::tree::fn, core::app::version::fn, core::ui::theme::fn; core/shared: At.instant, core::shared::fn; core/side: SidePanels; core/status: Msg; core/transcript: core::transcript::thread::fn; docs: Note; session: Command; setup: AgentEnv.agents_error, Names, Profile, State.code_column, State.column, State.session, setup::config::profile::fn; text: text::code::fn |
| `core::app::input` | 0.00 | 0 | 65 | core/agent: Agent.cli, Agent.hold, Agent.view, Msg; core/chat_input: Msg; core/docs: Docs.library_view, Docs.tree_view, Docs.work_view, Docs.writer; core/editor: Mode, Pass; core/help: Msg; core/jobs: Msg; core/key_seq: KeySeq.follows, Msg, Seq; core/music: Msg; core/picker: ThemePicker.open; core/pointer: Msg; core/recaps: Msg; core/root: App, App.agent, App.docs, App.focus, App.key_help, App.key_seq, App.keys, App.now, App.overlays, App.picker, App.state, App.tab_run, Commands, Msg, Overlay, Overlays.has, Panel, core::app::at_keys::fn, core::app::chat::fn, core::app::chat_keys::fn, core::app::chip_keys::tools::fn, core::app::cli::fn, core::app::code_nav::fn, core::app::code_nav::hover::fn, core::app::conflict::fn, core::app::count::fn, core::app::date_keys::fn, core::app::delta::fn, core::app::events::fn, core::app::find::fn, core::app::fit::fn, core::app::float::fn, core::app::hold::fn, core::app::info::fn, core::app::input::overlay_keys::fn, core::app::modes::fn, core::app::mouse::fn, core::app::music::fn, core::app::note_tabs::fn, core::app::overlays::fn, core::app::pointer::fn, core::app::read::fn, core::app::selection::fn, core::app::side_info::fn, core::app::tab::fn, core::app::terminal::fn, core::app::transcript_keys::fn, core::app::tree::fn, core::app::version::fn, core::app::write::fn, core::app::write_large::fn; core/shared: At.instant, Focus; core/terms_io: Msg; keys: Key, Keymap.act, Keymap.get, Keymap.get_or_plain, Pane, keys::act::resolve::fn; setup: State.session, State.tree |
| `core::app::input::overlay_keys` | 0.00 | 0 | 21 | core/root: App, App.keys, App.overlays, Commands, Overlay, Overlays.has, core::app::base_pick::fn, core::app::chip_keys::fn, core::app::cli::codex_keys::fn, core::app::conflict::fn, core::app::count::fn, core::app::files_apply::fn, core::app::find::fn, core::app::float::fn, core::app::input::fn, core::app::music::fn, core::app::rekey::fn, core::app::tips::fn, core::app::undo::fn, core::app::watch_limit::fn, core::app::worktree::fn; keys: Keymap.act, Keymap.get, Pane |
| `core::app::jobs` | 0.00 | 0 | 2 | core/meta: Meta; core/titles: TitleJob |
| `core::app::jumps` | 0.00 | 0 | 18 | core/docs: Docs.is_there, Docs.library_view, Docs.writer; core/editor: Pass; core/root: App, App.cfg, App.docs, App.focus, Commands, Config.root, Pointed, Target, core::app::cmd::fn, core::app::files::fn, core::app::fit::fn, core::app::info::fn, core::app::note_tabs::fn, core::app::version::fn; core/shared: Focus, Place; core/tabs: Out, SessionMsg; setup: LastDoc |
| `core::app::library` | 0.00 | 0 | 18 | core/docs: Msg, Out; core/library: Msg, Out; core/root: App, App.cfg, Commands, Config.root, core::app::docs_calls::fn, core::app::files::fn, core::app::files_apply::fn; core/shared: FileOp, Other, Place, Refusal, Ticket, Visible, Wrap; text: Shared |
| `core::app::library_said` | 0.00 | 0 | 14 | core/library: Out; core/root: App, App.cfg, Cmd, Commands, Config.root, SafeCmd, core::app::files::fn, core::app::files_apply::fn, core::app::files_open::fn, core::app::info::fn, core::app::library::fn, core::app::read::large::fn, core::app::tree::fn, core::app::worktree::fn |
| `core::app::link_open` | 0.00 | 0 | 37 | core/agent: Agent.threads, Agent.view, Msg; core/docs: Docs.library_view, Docs.worktree_of, Docs.writer, Msg; core/editor: Msg, Pass; core/link_open: CodeLine, Msg, NoLink, Out; core/root: App, App.agent, App.cfg, App.docs, App.focus, App.link_open, App.state, Cmd, Commands, Config.root, Msg, SafeCmd, TabChange, Task, core::app::code_nav::comments::fn, core::app::code_nav::fn, core::app::cursor_map::fn, core::app::events::fn, core::app::files::fn, core::app::files_apply::fn, core::app::fit::fn, core::app::info::fn, core::app::input::fn, core::app::jumps::fn, core::app::note_tabs::fn, core::app::steps::fn, core::app::transcript_keys::fn, core::app::version::fn, core::ui::read_plan::fn; core/shared: Focus; keys: Pane; lsp: Kind; setup: State.session |
| `core::app::modes` | 0.00 | 0 | 14 | core/fonts: Msg; core/picker: Msg, Out; core/root: App, App.focus, App.keys, App.picker, App.state, Commands, core::app::cmd::fn, core::app::fonts::fn, core::app::info::fn, core::app::tree::fn, core::app::work::fn, core::ui::theme::fn; core/shared: Focus; keys: Keymap.get; setup: State.theme, State.tree |
| `core::app::mouse` | 0.00 | 0 | 67 | core/agent: Agent.cli, Agent.hold, Msg; core/chat_input: ChipMove, Msg; core/docs: Docs.writer, Msg; core/editor: Mode, Msg, Pass; core/fonts: Msg; core/jobs: Msg; core/key_seq: Msg; core/picker: ThemePicker.open; core/pointer: Msg; core/recaps: Msg; core/root: App, App.agent, App.docs, App.focus, App.key_seq, App.keys, App.now, App.overlays, App.picker, App.state, App.tab_run, Commands, Msg, Overlay, Overlays.top, Pointed, Pointed.kind, Pointed.mods, Target, core::app::base_pick::fn, core::app::chip_keys::fn, core::app::chip_keys::tools::fn, core::app::cli::codex_keys::fn, core::app::cmd::fn, core::app::code_nav::hover::fn, core::app::conflict::fn, core::app::count::fn, core::app::delta::fn, core::app::events::fn, core::app::files_apply::fn, core::app::find::fn, core::app::fit::fn, core::app::float::fn, core::app::fonts::fn, core::app::info::fn, core::app::input::fn, core::app::jumps::fn, core::app::mouse::buttons::fn, core::app::music::fn, core::app::note_tabs::fn, core::app::pointer::fn, core::app::read::fn, core::app::rekey::fn, core::app::selection::fn, core::app::side_info::fn, core::app::steps::fn, core::app::tasks::fn, core::app::terminal_mouse::fn, core::app::tips::fn, core::app::transcript_mouse::fn, core::app::tree::fn, core::app::undo::fn, core::app::watch_limit::fn, core::app::work::fn; core/shared: At.instant, Focus; core/terms_io: Msg; keys: Pane; setup: State.widths; text: Region, Selection, text::select::fn |
| `core::app::mouse::buttons` | 0.00 | 0 | 23 | core/agent: Msg; core/attention: Msg; core/background: Msg; core/music: Msg; core/root: App, Commands, Pointed, Target, core::app::attention::fn, core::app::background::fn, core::app::chat::fn, core::app::count::fn, core::app::events::fn, core::app::find::fn, core::app::music::fn, core::app::side_chat::keys::fn, core::app::spec::fn, core::app::terminal::fn, core::app::upgrade::fn; core/shared: core::shared::fn; core/terms_io: Msg; core/version: Msg; keys: Pane |
| `core::app::msg` | 0.00 | 0 | 27 | core/agent: Msg; core/agent_log: Msg; core/attention: Msg; core/background: Msg; core/base_pick: Msg; core/codex_trust: Msg; core/copies: Msg; core/docs: News; core/fonts: Msg; core/link_open: News; core/lsp: News; core/music: Msg; core/pointer: Msg; core/rekey: Msg; core/root: Own, PasteInto, Pointed, Saved, Setting, Why; core/shared: FileOp, Refusal; core/status: Msg; core/syntax_ask: Msg; core/tips: Msg; core/version: Msg; core/watch_limit: Msg |
| `core::app::music` | 0.00 | 0 | 17 | core/attention: Msg; core/music: Msg, Out; core/root: App, App.cfg, App.keys, App.music, App.overlays, Cmd, Commands, Commands.music, Config.agent_env, Msg, Overlay, Pointed, Setting, Target, core::app::attention::fn, core::app::info::fn; keys: Keymap.get, Pane; setup: AgentEnv.sources |
| `core::app::note_tabs::colors` | 0.00 | 0 | 22 | core/docs: Docs.all_tabs, Docs.as_is, Docs.head_moved, Docs.is_there, Docs.library_view, Docs.rule_stamps, Docs.tabs, Docs.tree_view, Msg, News, Out; core/editor: Pass; core/root: App, App.cfg, App.docs, App.state, Cmd, Commands, Config.root, SafeCmd, Task, core::app::docs_calls::fn, core::app::files_apply::fn, core::app::lsp::fn, core::app::new::fn, core::app::note_tabs::fn, core::app::version::fn; core/tabs: Files, Msg, SessionMsg, Whose; setup: State.session |
| `core::app::pointer` | 0.00 | 0 | 14 | core/agent: Msg; core/pointer: Msg, Out; core/root: App, App.now, App.pointer, Cmd, Commands, Msg, core::app::cmd::fn, core::app::events::fn, core::app::link_open::fn, core::app::mouse::fn, core::app::selection::fn, core::app::wake::fn; core/shared: At.instant |
| `core::app::questions` | 0.00 | 0 | 16 | core/agent: Agent.threads, Msg; core/root: App, App.agent, App.keys, Commands, core::app::attention::fn, core::app::chat::fn, core::app::events::fn, core::app::info::fn; core/shared: Ask, Item, core::shared::fn; core/transcript: Choice, Msg, Thread, core::transcript::thread::fn; keys: Keymap.get |
| `core::app::read` | 0.00 | 0 | 47 | core/agent: Agent.view, Msg; core/docs: Docs.work_view, Docs.writer, Msg, Out; core/editor: Msg, Out, Pass; core/link_open: NoLink; core/picker: Msg; core/pointer: Msg; core/root: App, App.agent, App.docs, App.state, Commands, Msg, core::app::chat::fn, core::app::cmd::fn, core::app::conflict::fn, core::app::delta::fn, core::app::docs_calls::fn, core::app::events::fn, core::app::files::fn, core::app::files_apply::fn, core::app::fit::fn, core::app::float::fn, core::app::info::fn, core::app::input::fn, core::app::jumps::fn, core::app::library::fn, core::app::link_open::fn, core::app::modes::fn, core::app::note_tabs::fn, core::app::pointer::fn, core::app::read::large::fn, core::app::say::fn, core::app::selection::fn, core::app::spec::fn, core::app::steps::fn, core::app::upgrade::fn, core::app::version::fn, core::app::work::fn, core::app::work::recap::fn, core::app::work::review::fn; core/shared: Other; core/version: Msg; keys: Pane; setup: State.show_recap |
| `core::app::read::large` | 0.00 | 0 | 17 | core/docs: Docs.large, Docs.large_view, Docs.library_view, Docs.writer, Move, Msg, View; core/editor: Mode, Pass; core/root: App, App.docs, Commands, core::app::files_apply::fn, core::app::files_open::fn, core::app::info::fn, core::app::library::fn, core::app::work::fn, core::ui::read_plan::fn; text: Shape, text::windows::fn |
| `core::app::rekey` | 0.00 | 0 | 16 | core/help: Msg; core/rekey: Cmd, Msg, Out; core/root: App, App.cfg, App.key_help, App.keys, App.now, App.overlays, App.rekey, Cmd, Commands, Config.agent_env, Msg, Overlay, Pointed, Target, core::app::fit::fn, core::app::info::fn; core/shared: At.instant; setup: AgentEnv.sources |
| `core::app::selection` | 0.00 | 0 | 41 | core/agent: Agent.cli, Agent.threads, Agent.view, Msg; core/chat_input: Msg; core/copies: Msg, Out; core/docs: Docs.library_view, Docs.writer, Msg, Out; core/editor: Mode, Msg, Out, Pass; core/picker: ThemePicker.open; core/pointer: Context, Msg; core/root: App, App.agent, App.copies, App.docs, App.focus, App.keys, App.now, App.picker, Cmd, Commands, Commands.clip, Msg, Pointed, Pointed.mods, Pointed.moved, ScreenCells, core::app::chat::fn, core::app::code_nav::comments::fn, core::app::code_nav::fn, core::app::count::fn, core::app::docs_calls::fn, core::app::events::fn, core::app::files_apply::fn, core::app::fit::fn, core::app::info::fn, core::app::pointer::fn, core::app::side_info::fn, core::app::work::fn, core::ui::read_plan::fn; core/shared: Focus; docs: docs::search::fn; keys: Keymap.get, Pane; text: Region, Selection, Selection.anchor, Selection.chat, Selection.head, Selection.rect, Selection.region |
| `core::app::side_chat` | 0.00 | 0 | 26 | core/agent: Agent.link_view, Agent.sides, Agent.threads, Msg, Out; core/chat_input: Msg; core/root: App, App.agent, App.cfg, App.focus, App.state, Commands, Config.threads_key, Msg, core::app::chat::fn, core::app::events::fn, core::app::forks::fn, core::app::info::fn, core::app::side_info::fn; core/shared: Focus, Item, Outgoing, Outgoing.question, Question, Question.shown, Question.text, core::shared::fn; core/side_chats: Msg, Out, core::side_chats::fn, core::side_chats::names::fn; core/transcript: Msg, Out, core::transcript::thread::fn; setup: State.session |
| `core::app::side_chat::keys` | 0.00 | 0 | 14 | core/agent: Agent.sides; core/root: App, App.agent, App.focus, Commands, Then, core::app::cli::fn, core::app::forks::fn, core::app::forks::io::fn, core::app::info::fn, core::app::side_chat::fn, core::app::side_info::fn; core/shared: Focus, Question, Question.shown, Question.text; core/side_chats: Msg, core::side_chats::names::fn |
| `core::app::side_info` | 0.00 | 0 | 7 | core/agent: Agent.sides; core/root: App, App.agent, App.state, core::app::work::names::fn; core/shared: core::shared::fn; core/side_chats: core::side_chats::names::fn; core/transcript: core::transcript::thread::fn; setup: State.session |
| `core::app::spec` | 0.00 | 0 | 24 | core/agent: Agent.chat, Agent.cli, Agent.threads, Agent.view, Msg; core/chat_input: Msg; core/docs: Docs.library_view, Docs.writer; core/editor: Pass; core/root: App, App.agent, App.cfg, App.docs, App.keys, App.state, Commands, Config.offline, Config.threads_key, core::app::chat::fn, core::app::cli::fn, core::app::events::fn, core::app::files::fn, core::app::float::fn, core::app::info::fn, core::app::library::fn, core::app::side_info::fn, core::app::version::fn; core/shared: core::shared::fn; core/terms_io: Msg; core/titles: Msg; core/transcript: core::transcript::thread::fn; keys: Keymap.key, Pane; setup: State.session |
| `core::app::step` | 0.00 | 0 | 58 | core/agent: Msg; core/docs: Msg, News; core/editor: Pass; core/link_open: Msg; core/root: App, App.held, App.keys, App.now, App.overlays, App.screen, App.side, App.sized, App.status, App.unfit, App.write_failed, Ask, Cmd, Commands, Msg, Own, Setting, Told, Why, core::app::at_keys::fn, core::app::attention::fn, core::app::background::fn, core::app::base_pick::fn, core::app::cli::codex_hooks::fn, core::app::cli::fn, core::app::code_nav::hover::fn, core::app::count::fn, core::app::decor_ask::fn, core::app::delta::fn, core::app::events::fn, core::app::field_keys::fn, core::app::files::fn, core::app::files_apply::fn, core::app::fit::chat::fn, core::app::fit::fn, core::app::fonts::fn, core::app::info::fn, core::app::library::fn, core::app::link_open::fn, core::app::lsp::fn, core::app::music::fn, core::app::new::fn, core::app::note_tabs::colors::fn, core::app::note_tabs::fn, core::app::overlays::fn, core::app::pointer::fn, core::app::rekey::fn, core::app::selection::fn, core::app::steps::fn, core::app::syntax_question::fn, core::app::tips::fn, core::app::tree::fn, core::app::undo::fn, core::app::upgrade::fn, core::app::version::fn, core::app::wake::fn, core::app::watch_limit::fn, core::app::work::fn, core::app::write_large::fn; core/shared: At, At.instant; core/side: Msg; keys: Keymap.legacy |
| `core::app::syntax_question` | 0.00 | 0 | 22 | core/agent: Agent.view; core/editor: Pass; core/root: App, App.agent, App.cfg, App.keys, App.now, App.overlays, App.syntaxes, Cmd, Commands, Config.agent_env, Config.offline, Config.root, Config.user_config, Overlay, Overlays.has, Pointed, Setting, Target, core::app::chat::fn, core::app::info::fn, core::app::overlays::fn; core/shared: At.instant, Question; core/syntax_ask: Msg, Out, SyntaxAsk.due, SyntaxAsk.view; keys: Keymap.get; setup: AgentEnv.sources, UserConfig, UserConfig.highlight |
| `core::app::tab` | 0.00 | 0 | 11 | core/agent: Msg; core/root: App, App.focus, App.now, App.tab_run, Commands, Msg, TabRun.from_transcript, core::app::events::fn, core::app::input::fn; core/shared: At.instant, Focus; keys: Pane |
| `core::app::task` | 0.00 | 0 | 1 | core/docs: Part |
| `core::app::tasks` | 0.00 | 0 | 14 | core/docs: Docs.writer, Msg; core/editor: Mode, Msg, Pass; core/root: App, App.docs, Commands, core::app::files::fn, core::app::files_apply::fn, core::app::fit::fn, core::app::info::fn, core::ui::read_plan::fn; text: text::markdown::blocks::fn, text::select::fn |
| `core::app::terminal` | 0.00 | 0 | 32 | core/agent: Agent.cli, Agent.threads, Agent.view, Msg; core/chat_input: Msg; core/docs: Docs.writer, Msg; core/editor: Mode, Msg, Pass; core/picker: Msg, ThemePicker.open; core/root: App, App.agent, App.cfg, App.docs, App.focus, App.keys, App.picker, Commands, Config.offline, Config.root, Msg, core::app::chat::fn, core::app::count::fn, core::app::events::fn, core::app::files_apply::fn, core::app::info::fn, core::app::input::fn, core::app::modes::fn, core::app::side_info::fn, core::ui::cli::fn; core/shared: Focus, core::shared::fn; core/terms_io: Msg; keys: Keymap.get, Pane; session: Output, Output.done, Output.dropped, Output.exit, session::keys::fn, session::shells::fn |
| `core::app::terminal_mouse` | 0.00 | 0 | 17 | core/agent: Agent.cli, Msg; core/picker: ThemePicker.open; core/pointer: Msg; core/root: App, App.agent, App.focus, App.picker, Commands, Pointed, Pointed.kind, Pointed.mods, Pointed.moved, Under, core::app::events::fn, core::app::pointer::fn, core::app::selection::fn; core/shared: Focus; core/terms_io: Msg; session: session::keys::fn, session::mouse::fn; text: Region, Selection |
| `core::app::tips` | 0.00 | 0 | 13 | core/root: App, App.cfg, App.keys, App.overlays, App.tips, Cmd, Commands, Config.agent_env, Overlay, Overlays.has, Pointed, Setting, Target; core/tips: Msg, Out; keys: Keymap.get; setup: AgentEnv.sources |
| `core::app::transcript_keys` | 0.00 | 0 | 17 | core/agent: Msg, Out; core/chat_input: Msg; core/link_open: NoLink; core/root: App, App.now, Commands, Msg, Out, Refreeze, core::app::chat::fn, core::app::events::fn, core::app::fit::fn, core::app::info::fn, core::app::link_open::fn, core::app::selection::fn, core::app::steps::fn; core/shared: At.instant |
| `core::app::transcript_mouse` | 0.00 | 0 | 9 | core/agent: Agent.view, Msg; core/pointer: Msg; core/root: App, App.agent, Commands, Msg, core::app::events::fn, core::app::pointer::fn, core::ui::chat_plan::fn |
| `core::app::undo` | 0.00 | 0 | 24 | core/background: Msg; core/chat_input: Msg; core/docs: Docs.logs, Docs.writer, Msg, Out; core/editor: Msg, Out; core/root: App, App.docs, App.keys, Commands, Pointed, Target, core::app::background::fn, core::app::chat::fn, core::app::docs_calls::fn, core::app::files::fn, core::app::files_apply::fn, core::app::info::fn, core::app::input::fn, core::app::mouse::fn; core/shared: AfterWrite; core/writes: Msg, Out; keys: Keymap.get, Keymap.key, Pane |
| `core::app::upgrade` | 0.00 | 0 | 6 | core/root: App, App.update, Commands, core::app::conflict::fn, core::app::info::fn; core/version: Msg, Out |
| `core::app::version` | 0.00 | 0 | 21 | core/docs: Docs.all_tabs, Docs.as_is, Docs.body_of, Docs.chosen_document, Docs.follows, Docs.free_path, Docs.is_there, Docs.library_view, Docs.logs, Docs.moves_from, Docs.shows, Docs.worktree_of, Docs.writer; core/editor: Mode; core/root: App, App.cfg, App.docs, App.now, App.state, Cmd, Commands, Config.root, Config.threads_key, Why, core::app::cmd::fn, core::app::files::fn, core::app::fit::fn, core::app::info::fn, core::app::library::fn, core::app::note_tabs::fn; core/shared: At.today, Other, Place, Ticket; docs: Source, docs::tree::worktree::fn; setup: LastDoc, State.session, State.session_docs |
| `core::app::watch_limit` | 0.00 | 0 | 15 | core/agent: Agent.cli, Msg; core/root: App, App.agent, App.keys, App.now, App.watch_limit, Commands, Pointed, Target, core::app::events::fn, core::app::info::fn; core/shared: At.instant; core/terms_io: Msg; core/watch_limit: Answer, Msg, Out, WatchLimit.view; keys: Keymap.get |
| `core::app::work` | 0.00 | 0 | 37 | core/agent: Msg; core/chat_input: Msg; core/docs: Docs.body_of, Docs.find_view, Docs.library_view, Docs.tree_view, Docs.work, Docs.work_view, Docs.writer, Msg; core/editor: Mode, Pass; core/jobs: Msg; core/recaps: Msg; core/root: App, App.cfg, App.docs, App.focus, App.now, App.overlays, App.state, Cmd, Commands, Config.root, Overlay, Overlays.has, Overlays.over, SafeCmd, Task, core::app::chat::fn, core::app::cmd::fn, core::app::events::fn, core::app::files_apply::fn, core::app::fit::fn, core::app::info::fn, core::app::library::fn, core::app::side_info::fn, core::app::tree::fn, core::ui::memo::fn, core::ui::read_plan::fn; core/shared: At.local, Focus, core::shared::fn; core/work: Msg, Out; docs: docs::tree::worktree::fn; setup: Snapshot, State.file, State.files, State.show_recap, setup::state::fn; text: DeltaText |
| `core::app::work::image_names` | 0.00 | 0 | 6 | core/agent: Agent.link_view, Msg; core/images: Msg; core/root: App, App.agent, Commands, core::app::events::fn |
| `core::app::work::meta` | 0.00 | 0 | 17 | agent: Cmd; core/agent: Msg; core/docs: Docs.body_of, Docs.library_view, Docs.writer; core/jobs: Msg; core/meta: Meta, Msg, Out, core::meta::fn; core/root: App, App.cfg, App.docs, App.now, Commands, Config.offline, Config.root, RecapJob, RecapJob.buf, RecapJob.failed, RecapJob.meta, RecapJob.rel, core::app::chat::fn, core::app::events::fn, core::app::files::fn, core::app::info::fn; core/shared: At.local |
| `core::app::work::names` | 0.00 | 0 | 19 | core/agent: Agent.link_view, Agent.names, Agent.threads, Msg; core/jobs: Msg; core/link: Question; core/names: Msg, Out, core::names::fn; core/root: App, App.agent, App.cfg, App.now, App.state, Commands, Config.threads_key, RecapJob, core::app::cmd::fn, core::app::events::fn, core::app::work::title::fn; core/shared: At.instant, core::shared::fn; core/transcript: Msg, core::transcript::thread::fn; setup: State.names, State.session, State.set_session |
| `core::app::work::recap` | 0.00 | 0 | 24 | agent: Cmd; core/agent: Agent.jobs, Agent.link_view, Agent.threads, Msg; core/docs: Docs.library_view, Docs.titles, Docs.work; core/jobs: Msg; core/meta: Msg; core/recaps: Msg; core/reviews: Msg; core/root: App, App.agent, App.cfg, App.docs, App.now, App.state, Commands, Config.offline, Config.root, RecapJob, RecapJob.auto, RecapJob.buf, RecapJob.failed, RecapJob.hash, RecapJob.meta, RecapJob.name, RecapJob.rel, RecapJob.review, RecapJob.text, RecapJob.title, core::app::chat::fn, core::app::cmd::fn, core::app::events::fn, core::app::info::fn, core::app::work::fn, core::app::work::meta::fn, core::app::work::names::fn, core::app::work::title::fn; core/shared: At.instant, At.local, RecapInput, RecapInput.commit, RecapInput.head, RecapInput.rel, RecapInput.text; setup: Recap, State.file, State.files, State.show_recap |
| `core::app::work::review` | 0.00 | 0 | 21 | agent: Cmd; core/agent: Agent.jobs, Msg; core/docs: Docs.body_of, Docs.library_view, Docs.writer; core/editor: Mode, Pass; core/jobs: Msg; core/reviews: Msg, Out, Review; core/root: App, App.agent, App.cfg, App.docs, App.keys, App.now, Commands, Config.offline, Config.root, RecapJob, core::app::chat::fn, core::app::events::fn, core::app::files::fn, core::app::info::fn; core/shared: At.instant; keys: Keymap.key, Pane |
| `core::app::work::title` | 0.00 | 0 | 24 | core/agent: Agent.jobs, Agent.link_view, Agent.titles, Msg; core/docs: Docs.body_of, Docs.free_path, Docs.writer, Msg; core/editor: Msg; core/jobs: Msg; core/link: Question; core/meta: core::meta::fn; core/root: App, App.agent, App.cfg, App.docs, App.now, Commands, Config.offline, RecapJob, core::app::chat::fn, core::app::events::fn, core::app::files::fn, core::app::files_apply::fn, core::app::info::fn, core::app::version::fn; core/shared: At.local, At.today; core/titles: Msg, Out, TitleJob, TitleJob.old, TitleJob.opened, core::titles::fn; docs: docs::notes::fn |
| `core::app::worktree` | 0.00 | 0 | 17 | core/agent: Agent.cli, Agent.jobs, Agent.link_view, Agent.threads, Msg; core/docs: Docs.confirm_text, Docs.recap_next, Docs.tree_view; core/jobs: Msg; core/root: App, App.agent, App.cfg, App.docs, App.keys, App.now, App.state, Commands, Config.offline, RecapJob, core::app::events::fn, core::app::library::fn, core::app::tree::fn; core/shared: At.instant; core/transcript: core::transcript::thread::fn; keys: Keymap.get, Keymap.key, Pane; session: State; setup: State.files, State.session, State.tree |
| `core::app::write` | 0.00 | 0 | 30 | core/docs: Docs.writer, Msg, Out; core/editor: Msg, Out; core/root: App, App.docs, App.focus, App.held, App.keys, App.machine, App.now, Ask, Cmd, Commands, Facts.dates, PasteInto, core::app::chat::fn, core::app::docs_calls::fn, core::app::files::fn, core::app::files_apply::fn, core::app::fit::fn, core::app::link_open::fn, core::app::modes::fn, core::app::say::fn, core::app::selection::fn, core::app::undo::fn, core::app::work::fn, core::app::work::review::fn, core::app::write_large::fn, core::app::write_rows::fn; core/shared: At.instant, Focus; keys: Keymap.get, keys::act::resolve::fn; text: text::code::fn |
| `core::app::write_large` | 0.00 | 0 | 30 | core/docs: Docs.large, Docs.large_view, Docs.library_view, Edit, Large, Move, Msg, News, Out, Saved, Step, Waiting, Waiting.path, core::docs::large::editing::fn; core/root: App, App.docs, App.focus, App.now, App.quit, App.status, App.wakes, Cmd, Commands, Commands.files, SafeCmd, Task, Wakes.large_edited, core::app::chat::fn, core::app::conflict::fn, core::app::files_apply::fn, core::app::info::fn, core::app::modes::fn, core::app::read::large::fn, core::app::work::fn; core/shared: At.instant, Focus; core/status: Msg; keys: keys::act::resolve::fn |
| `core::chat_input::cmd` | 0.00 | 0 | 3 | core/shared: Ticket; docs: Opened |
| `core::chat_input::composer::chip_view` | 0.00 | 0 | 3 | core/chat_input: ChipMove, RowStarts, RowStarts.kept, RowStarts.made, core::chat_input::composer::chip_view::chip_rows::fn |
| `core::chat_input::composer::chips` | 0.00 | 0 | 2 | core/shared: Chip, core::shared::chip_text::fn |
| `core::chat_input::composer::slash` | 0.00 | 0 | 2 | agent: Command |
| `core::chat_input::composer_msg` | 0.00 | 0 | 8 | agent: Attachment, Command; core/chat_input: AtKey; core/shared: Chip, Question; setup: InputDraft; text: DateKey |
| `core::docs::backups` | 0.00 | 0 | 8 | core/conflicts: Msg, News; core/docs: Docs, Out; core/shared: At; core/writes: Msg, News, Out |
| `core::docs::cmd` | 0.00 | 0 | 12 | core/conflicts: Cmd; core/docs: core::docs::loads::fn; core/editor: Cmd; core/find: Cmd; core/library: Cmd; core/root: Task; core/shared: Ticket, Visible; core/tabs: Cmd; core/tree: Cmd; core/work: Cmd; core/writes: Cmd |
| `core::docs::large::answer` | 0.00 | 0 | 3 | text: Kind, Read, Read.bytes, Windows |
| `core::docs::large::editing` | 0.00 | 0 | 3 | core/docs: Written; text: Edits, Piece |
| `core::docs::library_feed` | 0.00 | 0 | 5 | core/docs: Docs, Out; core/library: Msg, News; core/shared: At |
| `core::docs::tree_feed` | 0.00 | 0 | 5 | core/docs: Docs, FieldMsg, Out; core/shared: At; core/tree: Msg |
| `core::editor::edits` | 0.00 | 0 | 3 | core/editor: Out; text: Editor, Editor.anchor, Editor.col, Editor.dirty, Editor.lines, Editor.row, text::edit::fn |
| `core::editor::float` | 0.00 | 0 | 3 | core/editor: Document, Draft, Reader |
| `core::editor::geometry::make` | 0.00 | 0 | 4 | core/editor: Column.len, Column.range, Geometry, Geometry.code, Geometry.head, Geometry.note, Geometry.rows, Geometry.text; text: Kept, Remade, Remade.from, Remade.to |
| `core::editor::geometry::notes` | 0.00 | 0 | 2 | core/shared: Ticket; text: Annotation |
| `core::editor::reader::select` | 0.00 | 0 | 2 | core/editor: Texts; text: text::boxtable::fn |
| `core::editor::writer::notes` | 0.00 | 0 | 2 | core/shared: Latest, Ticket |
| `core::find::list::dir` | 0.00 | 0 | 5 | core/find: Find.dir_paths, Find.modes_of, Find.rel, Find.searched, Find.shown, Find.text_hits, FindMode, Of, Of.find, Row, core::find::list::fn |
| `core::find::query` | 0.00 | 0 | 1 | docs: docs::grep::fn |
| `core::library` | 0.00 | 0 | 38 | core/library: Answer, Asked, Cmd, FilePrompt, Msg, Opening, Out, Peek, Peek.ends, Peek.note, Peek.on, TreeAct, View, Watch, Watch.again, Watch.busy, Watch.seen, Watch.take_again, WorktreeUi, WorktreeUi.confirm, WorktreeUi.recap_check, core::library::new::fn, core::library::opening::fn, core::library::ops::fn, core::library::worktree::fn; core/shared: At, At.instant, At.local, Changed, FileOp, Latest, Latest.edit, Latest.is_waiting, Latest.resolve, Latest.start, Latest.value, Latest.waiting, Other, Place, Refusal, Ticket, Visible, Wrap; docs: Look, Note, Note.path, Seen, Seen.absent, Seen.backups, Seen.branches, Seen.git, Seen.notes, Seen.number, Seen.open, Seen.prompt, Seen.repo, Seen.stamps, Seen.structure, Seen.worktrees, Store, Store.dir, Store.rel, Store.root, Structure, StructureNow, StructureNow.issues, StructureNow.seen, StructureNow.structure, docs::notes::fn, docs::structure::fn, docs::tree::worktree::fn; setup: setup::state::fn; text: Shared |
| `core::library::disk` | 0.00 | 0 | 1 | docs: Stamp |
| `core::library::opening` | 0.00 | 0 | 1 | core/shared: Wrap |
| `core::library::ops` | 0.00 | 0 | 1 | core/shared: core::shared::rank::fn |
| `core::library::out` | 0.00 | 0 | 8 | core/library: Asked, Cmd; core/shared: Changed, FileOp, Place, Refusal, Ticket; text: Typed |
| `core::library::view` | 0.00 | 0 | 3 | core/library: FilePrompt; core/shared: Other, Place |
| `core::link::view` | 0.00 | 0 | 2 | agent: Api; core/link: Question |
| `core::lsp::sync` | 0.00 | 0 | 3 | core/lsp: Server, State, Want |
| `core::music::model` | 0.00 | 0 | 6 | core/music: Cmd, Msg, Out, Output, Shown, State |
| `core::rekey::hints` | 0.00 | 0 | 6 | core/rekey: KeyTarget; keys: Key, KeySeq, Keymap, Pane, keys::actions::fn |
| `core::side_chats::names` | 0.00 | 0 | 1 | board: board::ids::fn |
| `core::tabs::sessions` | 0.00 | 0 | 6 | core/tabs: Msg, News, Out, SessionMsg, Tabs |
| `core::transcript::cli` | 0.00 | 0 | 8 | agent: ToolState; core/shared: Item, ToolUse; core/transcript: Out, Threads, core::transcript::tools::fn; session: Message, session::messages::fn |
| `core::transcript::laid::follow` | 0.00 | 0 | 3 | core/shared: Item; core/transcript: Entry, core::transcript::lay::fn |
| `core::transcript::lay::chips` | 0.00 | 0 | 6 | core/shared: core::shared::chip_text::fn, core::shared::fn; text: Hue, Ink, Row, text::ink::fn |
| `core::transcript::lay::questions` | 0.00 | 0 | 5 | core/shared: Ask, Ask.at, Ask.cursor, Ask.done, Ask.picks, Ask.questions; text: Hue, Ink, Row, text::markdown::wrap::fn |
| `core::transcript::lay::steps` | 0.00 | 0 | 7 | agent: ToolInfo.error, ToolInfo.exit, ToolInfo.input, ToolInfo.output, ToolInfo.place, ToolState, ToolState.ended; core/shared: ToolUse, ToolUse.info, ToolUse.kind, ToolUse.open, ToolUse.state, ToolUse.title; text: Hue, Ink, Row, text::markdown::wrap::fn |
| `core::transcript::life` | 0.00 | 0 | 6 | core/shared: Item, Items; core/transcript: Msg, Out, Threads, core::transcript::ask::fn |
| `core::transcript::threads` | 0.00 | 0 | 4 | core/shared: Items; core/transcript: Msg, Out, Thread |
| `core::transcript::tools` | 0.00 | 0 | 7 | agent: ToolState; core/shared: Item, Items.change_last, ToolUse, ToolUse.id, ToolUse.info, ToolUse.kind, ToolUse.started, ToolUse.state, ToolUse.title; core/transcript: Out, Thread, Thread.items, Threads |
| `core::tree::msg` | 0.00 | 0 | 7 | core/tree: Cmd, News, Note, Open; docs: StructureNow, View; text: Typed |
| `core::ui` | 0.00 | 0 | 30 | core/docs: Docs.writer; core/editor: Pass; core/pointer: Pointer.view; core/root: App, App.docs, App.pointer, Base, Body, Frame, Frame.pane_rects, Frame.pass, Frame.regions, Frame.screen, Frame.view_height, Frame.visible, Overlay, Theme, Theme.acc2, Theme.bg, Theme.line, core::app::cli::fn, core::app::fn, core::app::info::fn, core::app::selection::fn, core::app::wake::fn, core::ui::back_button::fn, core::ui::chat::fn, core::ui::cli::fn, core::ui::code_hover::fn, core::ui::delta_pane::fn, core::ui::float::fn, core::ui::layout::fn, core::ui::overlays::fn, core::ui::screen::fn, core::ui::status::fn, core::ui::tab_row::fn, core::ui::tree::fn; core/shared: At, Focus; text: Decor, Selection |
| `core::ui::back_button` | 0.00 | 0 | 9 | core/docs: Docs.writer; core/editor: Mode; core/root: App, App.docs, Frame, Frame.back_button, Frame.pane_rects, Frame.pass, Frame.regions, Theme, Theme.add, Theme.bg, core::app::jumps::fn, core::ui::read_plan::fn; core/shared: Focus; text: Region |
| `core::ui::background` | 0.00 | 0 | 5 | core/background: Background.draw, Background.height; core/root: App, App.bg, Frame, Frame.bg_buttons, Frame.bg_toggle, Theme, Theme.dim, core::app::side_info::fn |
| `core::ui::base_pick` | 0.00 | 0 | 8 | core/base_pick: Stage, Window; core/root: App, Frame, Frame.base_rows, Theme, Theme.acc, Theme.acc2, Theme.bg, Theme.dim, Theme.fg, Theme.panel, Theme.sel, core::app::info::fn, core::ui::field::fn, core::ui::layers::fn |
| `core::ui::chat` | 0.00 | 0 | 22 | core/agent: Agent.cli, Agent.threads, Agent.view; core/editor: Pass; core/root: App, App.agent, App.focus, App.keys, App.state, Frame, Frame.doc_line, Frame.input_rect, Frame.input_width, Frame.new_terminal_button, Frame.pass, Frame.regions, Frame.session_buttons, Frame.transcript_chips, Theme, Theme.acc, Theme.bg, Theme.dim, Theme.fg, Theme.panel, core::app::fn, core::app::info::fn, core::ui::background::fn, core::ui::chat_buttons::fn, core::ui::chat_input::fn, core::ui::chat_plan::fn, core::ui::chip_view::fn, core::ui::cli::fn, core::ui::side_tabs::fn, core::ui::thread::fn; core/shared: Focus, core::shared::fn; keys: Keymap.key, Pane; session: session::shells::fn; setup: State.session; text: Region |
| `core::ui::chat_buttons` | 0.00 | 0 | 7 | core/root: App, Frame, Frame.session_buttons, Theme, Theme.acc, Theme.bg, core::app::work::names::fn, core::ui::cli::fn; core/shared: At, core::shared::fn |
| `core::ui::chat_input` | 0.00 | 0 | 8 | core/docs: Docs.library_view; core/root: App, App.docs, Frame, Frame.chip_rects, Theme, Theme.acc, Theme.bg, Theme.dim, Theme.fg, Theme.sel, core::app::chip_keys::tools::fn, core::app::info::fn, core::ui::chip_view::fn, core::ui::thread_chips::themed::fn |
| `core::ui::chip_view` | 0.00 | 0 | 11 | core/chat_input: ChipView; core/editor: Pass; core/root: App, Frame, Frame.chip_view_rect, Overlay, Theme, Theme.acc, Theme.acc2, Theme.bg, Theme.dim, Theme.fg, Theme.panel, core::app::chip_keys::tools::fn, core::app::info::fn, core::ui::chat_plan::fn, core::ui::thread_chips::themed::fn; text: text::editor::fn |
| `core::ui::cli` | 0.00 | 0 | 25 | board: board::ids::fn; core/agent: Agent.cli; core/background: Background.of; core/root: App, App.agent, App.bg, App.focus, App.keys, App.status, Frame, Frame.regions, Theme, Theme.acc, Theme.acc2, Theme.acc3, Theme.bg, Theme.dim, Theme.fg, core::app::attention::fn, core::app::hold::fn, core::app::side_info::fn, core::app::work::names::fn, core::ui::side_tabs::fn, core::ui::theme::fn, core::ui::thread::fn; core/shared: At, At.instant, Focus, core::shared::fn; core/status: Status.view; core/transcript: core::transcript::thread::fn; keys: Keymap.first, Keymap.has_default_key, Keymap.hint, Keymap.key, Pane; session: State, session::fn, session::shells::fn; text: Decor, Region |
| `core::ui::code_hover` | 0.00 | 0 | 8 | core/docs: Docs.writer; core/root: App, App.docs, Frame, Frame.hover, Frame.pane_rects, Frame.regions, Theme, Theme.acc2, Theme.fg, Theme.panel, core::app::code_nav::hover::fn, core::ui::ink::fn; core/shared: Focus; text: Region |
| `core::ui::code_pane` | 0.00 | 0 | 3 | core/root: Theme, Theme.dim, Theme.fg, core::ui::layout::fn; text: text::code::fn |
| `core::ui::codex_trust` | 0.00 | 0 | 7 | core/codex_trust: Answer; core/root: App, App.keys, Ext.doc, Theme, Theme.dim, Theme.ext, Theme.fg, Theme.panel, core::ui::layers::fn; keys: Keymap.key, Pane |
| `core::ui::field` | 0.00 | 0 | 2 | core/root: Theme, Theme.sel; text: Field |
| `core::ui::find` | 0.00 | 0 | 20 | core/docs: Docs.find_view; core/editor: Pass; core/find: Row, Row.at, Row.path, Row.path_hits, Row.title; core/root: App, App.docs, Frame, Frame.find_deps, Frame.find_list, Frame.find_rows, Frame.pass, Overlay, ReadOf, Theme, Theme.acc, Theme.acc2, Theme.bg, Theme.dim, Theme.panel, Theme.sel, core::app::info::fn, core::ui::find_marks::fn, core::ui::find_query::fn, core::ui::find_symbols::fn, core::ui::paint::fn, core::ui::read::fn, core::ui::read_head::fn, core::ui::read_window::fn, core::ui::screen::fn; core/shared: At; keys: Pane; text: Decor |
| `core::ui::find_marks` | 0.00 | 0 | 1 | core/root: Theme, Theme.acc, Theme.dim |
| `core::ui::find_query` | 0.00 | 0 | 7 | core/docs: Docs.find_view; core/root: App, App.docs, Frame, Frame.find_order, Frame.find_regex, Theme, Theme.acc, Theme.acc2, Theme.del, Theme.dim, core::app::info::fn, core::ui::field::fn; keys: Pane |
| `core::ui::find_symbols` | 0.00 | 0 | 7 | core/docs: Docs.find_view; core/root: App, App.docs, Theme, Theme.acc, Theme.dim, Theme.sel, core::app::code_nav::search::fn, core::app::info::fn, core::ui::field::fn; lsp: Symbol, Symbol.container, Symbol.name |
| `core::ui::float` | 0.00 | 0 | 14 | core/docs: Docs.writer; core/editor: Pass; core/root: App, App.docs, App.keys, Frame, Frame.float, Frame.pass, ScreenLayout, ScreenLayout.area, Theme, Theme.bg, Theme.dim, Theme.line, core::app::branch::fn, core::app::info::fn, core::ui::fn, core::ui::write::fn; core/shared: Focus; keys: Keymap.first, Pane; text: text::editor::fn |
| `core::ui::frame` | 0.00 | 0 | 12 | core/codex_trust: Answer; core/editor: Pass; core/rekey: FloatButton, KeyTarget; core/root: Overlay, Target; core/shared: At, Focus; core/watch_limit: Answer; docs: View; text: Decor, Region |
| `core::ui::ink` | 0.00 | 0 | 2 | core/root: Theme; text: Row |
| `core::ui::layout` | 0.00 | 0 | 28 | core/agent: Agent.view; core/attention: Attention.sound; core/docs: Docs.library_view, Docs.work_view, Docs.writer; core/editor: Mode; core/music: Music.view; core/picker: ThemePicker.view; core/root: App, App.agent, App.attention, App.cfg, App.docs, App.music, App.picker, App.state, App.update, Config.agent_env, Config.notes_dir, Ext.doc, Frame, Frame.music_button, Frame.pass, Frame.session_buttons, Frame.sound_button, Frame.upgrade_button, Theme, Theme.bg, Theme.dim, Theme.ext, Theme.fg, core::app::attention::fn, core::app::branch::fn, core::app::info::fn, core::app::mouse::fn, core::app::version::fn, core::ui::cli::fn, core::ui::read::fn, core::ui::write::fn; core/shared: Focus, core::shared::fn; core/side: Side; core/version: Update.latest; docs: Note, Note.created, Note.modified, docs::notes::fn, docs::tree::worktree::fn; setup: AgentEnv.profile, State.tree, State.widths |
| `core::ui::overlays` | 0.00 | 0 | 26 | core/docs: Docs.writer; core/editor: Pass; core/fonts: FontTip.view; core/picker: ThemePicker.view; core/root: App, App.docs, App.font_tip, App.overlays, App.picker, Ext.doc, Frame, Frame.codex_answers, Frame.conflict_answers, Frame.conflict_explain, Frame.external_answers, Frame.float, Frame.font_button, Frame.font_items, Frame.layers, Frame.music_answers, Frame.recipe_answers, Frame.syntax_answers, Frame.watch_limit_answers, Layer, Overlay, Overlays.over, ScreenLayout, ScreenLayout.float, ScreenLayout.layers, Theme, Theme.acc, Theme.acc2, Theme.dim, Theme.ext, Theme.fg, Theme.panel, Theme.sel, core::app::info::fn, core::app::undo::fn, core::app::worktree::fn, core::ui::base_pick::fn, core::ui::chip_view::fn, core::ui::codex_trust::fn, core::ui::conflict::fn, core::ui::find::fn, core::ui::layers::fn, core::ui::overlay_keys::fn, core::ui::rekey::fn, core::ui::theme::fn, core::ui::tips::fn, core::ui::watch_limit::fn |
| `core::ui::paint` | 0.00 | 0 | 7 | core/root: App, App.keys, Frame, Theme, Theme.acc2, Theme.bg, Theme.del, Theme.fg, core::app::info::fn; keys: Keymap.first, Pane; text: text::editor::fn |
| `core::ui::read` | 0.00 | 0 | 28 | core/docs: Docs.library_view, Docs.work, Docs.writer; core/editor: Pass; core/root: App, App.docs, App.focus, Frame, Frame.over_limit, Frame.pass, Frame.regions, Frame.text_width, Frame.word_count, Frame.word_limit, ReadShown, Theme, Theme.acc2, Theme.dim, Theme.fg, core::app::code_nav::occurrences::fn, core::app::info::fn, core::app::spec::fn, core::app::version::fn, core::ui::code_pane::fn, core::ui::ink::fn, core::ui::layout::fn, core::ui::memo::fn, core::ui::paint::fn, core::ui::read_head::fn, core::ui::read_hints::fn, core::ui::read_large::fn, core::ui::read_marks::fn, core::ui::read_plan::fn, core::ui::read_window::fn, core::ui::review::fn; core/shared: Focus; docs: Note, Note.path, docs::notes::fn, docs::tree::worktree::fn; text: Region, text::boxtable::fn |
| `core::ui::read_head` | 0.00 | 0 | 4 | core/agent: Agent.jobs; core/root: App, App.agent, App.state, Theme, Theme.acc, Theme.dim; setup: State.files, State.show_recap |
| `core::ui::read_hints` | 0.00 | 0 | 6 | core/root: App, App.cfg, App.keys, Config.notes_dir, Theme, Theme.dim, core::app::info::fn; keys: Keymap.key, Pane |
| `core::ui::read_large` | 0.00 | 0 | 9 | core/docs: Docs.large, Docs.large_view, Docs.writer, Row; core/editor: Mode; core/root: App, App.docs, App.focus, Frame, Frame.regions, Theme, Theme.del, Theme.dim, core::ui::paint::fn; core/shared: Focus; text: Region |
| `core::ui::read_marks` | 0.00 | 0 | 7 | core/editor: Reader; core/root: Frame, Frame.spec_button, ReadShown, ReadShown.first, ReadShown.lines, Theme, Theme.acc, Theme.acc2, Theme.bg, core::app::spec::fn, core::ui::paint::fn, core::ui::review::fn |
| `core::ui::rekey` | 0.00 | 0 | 12 | core/rekey: KeyTarget, Look, Rekey.draw, Rekey.view; core/root: App, App.keys, App.rekey, Frame, Frame.float_buttons, Theme, Theme.acc, Theme.acc2, Theme.bg, Theme.del, Theme.dim, Theme.fg, Theme.panel, core::app::info::fn, core::ui::layers::fn; keys: KeySeq, Keymap.keys_of, Pane, keys::seq::fn |
| `core::ui::review` | 0.00 | 0 | 6 | core/agent: Agent.jobs; core/root: App, App.agent, Theme, Theme.bg, Theme.del, Theme.dim, core::app::info::fn, core::app::work::review::fn; docs: Note, Note.path |
| `core::ui::side_tabs` | 0.00 | 0 | 10 | core/agent: Agent.sides, Agent.threads; core/root: App, App.agent, Frame, Frame.side_tabs, Theme, Theme.acc, Theme.acc2, Theme.bg, core::app::attention::fn, core::app::side_info::fn, core::app::work::names::fn, core::ui::theme::fn; core/shared: At, core::shared::fn |
| `core::ui::status` | 0.00 | 0 | 33 | core/agent: Agent.link_view, Agent.threads, Agent.view; core/docs: Docs.library_view, Docs.work_view, Docs.writer; core/editor: Mode; core/library: FilePrompt; core/picker: ThemePicker.view; core/pointer: Pointer.view; core/rekey: Rekey.view; core/root: App, App.agent, App.docs, App.focus, App.overlays, App.picker, App.pointer, App.red, App.rekey, App.state, App.status, App.tips, Frame, Frame.key_targets, Frame.pass, Frame.word_count, Frame.word_limit, KeysOf, NoteKeys, Overlay, Overlays.has, Theme, Theme.acc2, Theme.bg, Theme.del, Theme.dim, Theme.fg, Theme.panel, Theme.sel, core::app::files_apply::fn, core::app::info::fn, core::app::selection::fn, core::app::terminal::fn, core::app::wake::fn, core::app::write_large::fn, core::ui::field::fn, core::ui::fn, core::ui::rekey::fn, core::ui::status_keys::fn, core::ui::theme::fn; core/shared: At, At.instant, Focus, core::shared::fn; core/status: Status.view; core/tips: Tips.status; docs: docs::structure::fn; setup: State.tree; text: Editor |
| `core::ui::status_seq` | 0.00 | 0 | 3 | core/root: App, Theme, Theme.acc2, core::app::input::fn |
| `core::ui::tab_row` | 0.00 | 0 | 10 | core/lsp: Shows; core/root: App, Frame, Frame.pane_rects, Frame.pass, Frame.tab_buttons, Theme, Theme.acc, Theme.acc2, Theme.bg, Theme.danger, Theme.dim, Theme.foreign, core::app::lsp::fn, core::app::note_tabs::colors::fn, core::app::note_tabs::fn; core/shared: Focus; core/tabs: Whose; core/transcript: core::transcript::lay::after::fn |
| `core::ui::thread` | 0.00 | 0 | 11 | core/agent: Agent.threads, Agent.view; core/root: App, App.agent, App.focus, App.keys, Frame, Frame.play_buttons, Rows, Shown, Theme, Theme.acc2, Theme.bg, core::app::info::fn, core::ui::paint::fn; core/shared: At, Focus; text: Decor |
| `core::ui::thread_chips::themed` | 0.00 | 0 | 4 | core/root: ChipPart, Theme, core::ui::thread_chips::fn; core/transcript: core::transcript::lay::chips::fn |
| `core::ui::tips` | 0.00 | 0 | 6 | core/root: App, Ext.doc, Frame, Frame.tip_buttons, Theme, Theme.ext, Theme.panel, core::ui::layers::fn; core/tips: core::tips::fn |
| `core::ui::tree_strip` | 0.00 | 0 | 5 | core/docs: Docs.tree_view; core/root: App, App.docs, Frame, Frame.view_buttons, Theme, Theme.acc, Theme.acc2, Theme.bg, Theme.dim, Theme.panel; docs: View |
| `core::ui::watch_limit` | 0.00 | 0 | 8 | core/root: App, App.keys, Ext.doc, Theme, Theme.dim, Theme.ext, Theme.panel, core::app::watch_limit::fn, core::ui::layers::fn; core/watch_limit: Answer; keys: Keymap.key, Pane |
| `core::work::label` | 0.00 | 0 | 2 | core/work: Base; docs: BaseSaid |
| `core::work::view` | 0.00 | 0 | 1 | core/work: Base |
| `core::writes::base` | 0.00 | 0 | 1 | text: Shared |
| `docs::find_member` | 0.00 | 0 | 3 | docs: FindRules, Verdict; text: CodeKinds |
| `docs::notes::sums` | 0.00 | 0 | 1 | setup: setup::state::fn |
| `docs::search_lines` | 0.00 | 0 | 4 | docs: Group, Note, Snippet, docs::search::fn |
| `docs::tree::changes` | 0.00 | 0 | 2 | docs: ChangeKind |
| `docs::tree::sections` | 0.00 | 0 | 1 | docs: Entry |
| `docs::tree::shown` | 0.00 | 0 | 3 | docs: Row, Structure, View |
| `keys::actions` | 0.00 | 0 | 6 | keys: Action, Group, Pane, keys::actions::edit::fn, keys::actions::last::fn, keys::actions::later::fn |
| `keys::actions::edit` | 0.00 | 0 | 4 | keys: Action, Group, Pane, keys::actions::fn |
| `keys::actions::last` | 0.00 | 0 | 4 | keys: Action, Group, Pane, keys::actions::fn |
| `keys::actions::later` | 0.00 | 0 | 4 | keys: Action, Group, Pane, keys::actions::fn |
| `mcp` | 0.00 | 0 | 10 | board: Ctx, Journal, board::fn, board::ids::fn, board::schema::fn, board::tools::fn; core/shared: core::shared::fn; core/side_chats: core::side_chats::names::fn; core/transcript: core::transcript::thread::fn; setup: setup::exe::fn |
| `music::output` | 0.00 | 0 | 3 | music: Control, Synth, music::fn |
| `procs::linux` | 0.00 | 0 | 1 | procs: Proc |
| `procs::macos` | 0.00 | 0 | 1 | procs: Proc |
| `runtime` | 0.00 | 0 | 3 | core/root: Machine; setup: setup::doctor::upgrade::fn; text: DateFormat |
| `runtime::clock` | 0.00 | 0 | 1 | core/shared: At |
| `runtime::disk_look` | 0.00 | 0 | 10 | atomic: atomic::in_place::fn, atomic::lock::fn; docs: Look, Look.branches, Look.exist, Look.notes, Look.number, Look.open, Look.root, Look.sessions, Look.stamp, Seen, Stamp, docs::notes::fn, docs::structure::fn, docs::tree::worktree::fn; repo: repo::fn; setup: setup::state::fn |
| `runtime::driver` | 0.00 | 0 | 66 | agent: Event; core/agent: Cmd, Msg; core/attention: Msg; core/background: Background.list, Msg; core/chat_input: Msg, Out; core/conflicts: Cmd; core/docs: Cmd, Msg; core/editor: Msg; core/find: Cmd; core/library: Msg, News; core/link: Cmd; core/music: Msg; core/pointer: Msg; core/rekey: Cmd; core/root: App, App.bg, App.quit, App.screen, Cmd, Commands, Config, Config.agent_env, Config.root, Config.user_config, Machine, Msg, SafeCmd, Sub, Target, core::app::chat::fn, core::app::cli::fn, core::app::count::fn, core::app::files_apply::fn, core::app::find::fn, core::app::fit::fn, core::app::lsp::fn, core::app::new::fn, core::app::step::fn, core::app::sub::fn; core/shared: At, At.instant; core/terms_io: Msg, TermCmd; core/transcript: Msg; core/tree: Msg; core/writes: News; runtime: BoardEye, BoardEye.look, Context, Context.clone, Context.decor, Context.opener, Cursor, Cursor.batch, Mouse.message, Mouse.place_of, Mouse.show, PtySubs, PtySubs.sync, Screen, Services, Services.poll, Services.screens, Services.servers, Services.stop_agent, Services.take, Services.telemetry, Services.tell_terms, Services.term_news, Services.terminal_printed, Services.terminal_text, Services.wait, Terminal, Terminal.copied, Terminal.frame, Terminal.mouse, Terminal.take, runtime::clock::fn, runtime::disk_look::fn, runtime::fn, runtime::perform::fn, runtime::sources::fn, runtime::syntax_load::fn, runtime::terminal::fn, runtime::writer::fn; setup: AgentEnv.sources, setup::config::layers::fn; telemetry: Telemetry, Telemetry.finish; text: Decor |
| `runtime::driver::steps` | 0.00 | 0 | 6 | core/copies: Cmd; core/root: Cmd, Msg, SafeCmd; runtime: Mouse, runtime::pointer::fn |
| `runtime::driver_screen` | 0.00 | 0 | 7 | core/rekey: FloatButton, KeyTarget; core/root: Target; core/shared: Focus; docs: View; runtime: Mouse, Mouse.place_of, Mouse.places; text: Region |
| `runtime::find::file` | 0.00 | 0 | 5 | docs: Ask, Hit, Snippet, docs::notes::fn, docs::search_lines::fn |
| `runtime::large_save` | 0.00 | 0 | 14 | atomic: Step, atomic::in_place::fn, atomic::lock::fn; core/docs: Base, Draft, Saved, Sized, Waiting, Written; core/shared: BaseHash; runtime: Over, Sum, runtime::perform_files::fn, runtime::write_locked::fn |
| `runtime::line_scan` | 0.00 | 0 | 1 | text: LineIndex |
| `runtime::link_resolve` | 0.00 | 0 | 7 | atomic: atomic::in_place::fn; core/link_open: Opening; docs: Bases, Bases.dirs, Bases.doc, Bases.home, Bases.notes, docs::link_find::fn; text: Found, Target, text::link_ref::fn |
| `runtime::lsp_servers` | 0.00 | 0 | 18 | core/lsp: Key.checkout, Key.language, Looked, LspCmd, News, Run, Run.clone, Run.key, Wanted, Wanted.command, Wanted.limits, Wanted.options, Wanted.run; core/root: Msg, Sub; lsp: Cmd, Language, Start, lsp::detect::fn; runtime: Server, runtime::lsp_client::fn; setup: setup::config::agent_env::fn, setup::config::lsp_choice::fn |
| `runtime::perform_backup` | 0.00 | 0 | 15 | atomic: Locked, atomic::lock::fn; core/conflicts: Cmd, Found, News, Side, Version, Versions; core/root: Msg; core/shared: BaseHash, FileOp, Refusal; core/writes: News; runtime: Context, Context.locks, runtime::perform::fn |
| `runtime::perform_files` | 0.00 | 0 | 37 | atomic: Locked, atomic::in_place::fn; core/find: News; core/library: News, core::library::new::fn; core/root: Msg, Why, core::app::fit::fn; core/shared: BaseHash, FileOp, Refusal, Ticket, Visible, Wrap; core/work: Cmd, Diffed, News; core/writes: Cmd, News; docs: Source, Store, docs::delta::fn, docs::disk::fn, docs::notes::fn; runtime: Context, Context.decor, Context.large, Context.locks, Context.placed, Over, runtime::perform_backup::fn, runtime::tree_git_read::fn, runtime::write_locked::fn; text: Diff, DiffAsk, DiffAsk.key, DiffAsk.label, DiffAsk.new, DiffAsk.old, DiffAsk.path, DiffAsk.width, Filled, Highlight, Kept, text::code::fn, text::decor::run::fn, text::markdown::fn |
| `runtime::perform_fonts` | 0.00 | 0 | 9 | core/fonts: Cmd, Font, Msg; core/root: Msg; setup: Recipes, System, setup::fonts::catalog::fn, setup::fonts::fn, setup::fonts::recipe::fn |
| `runtime::perform_forks` | 0.00 | 0 | 11 | board: board::ids::fn; core/codex_trust: Cmd, Msg, Question; core/root: Msg; core/side_chats: Cmd, Told; setup: Answers, setup::answers::fn, setup::codex_trust::fn, setup::fonts::recipe::fn |
| `runtime::perform_link` | 0.00 | 0 | 8 | core/link_open: Cmd, LinkAsk, LinkAsk.dirs, LinkAsk.doc, LinkAsk.found, LinkAsk.notes, News, Opening; core/root: Msg; docs: Bases; runtime: Context, Context.decor, Context.opener, runtime::link_resolve::fn |
| `runtime::perform_music` | 0.00 | 0 | 3 | core/music: Cmd, Output; music: Speaker |
| `runtime::range_read` | 0.00 | 0 | 10 | core/docs: Check, Check.block, Check.first, Check.stamp, Check.sums, Failure, LargeCmd, News, Stamp, Stamp.file, Stamp.len; core/root: Msg; runtime: Sum, runtime::abort::fn, runtime::large_save::fn, runtime::range_scan::fn |
| `runtime::services` | 0.00 | 0 | 31 | agent: AgentHandle, Event, agent::fn; core/agent: Cmd; core/docs: Cmd; core/find: Cmd, News, WorkerCmd; core/link: Cmd; core/lsp: LspCmd; core/music: Msg; core/root: Cmd, Msg, SafeCmd, Sub; core/terms_io: News, TermCmd; music: Speaker; runtime: Copying, Copying.take, JournalWorker, Ptys, Servers, Servers.finish, Servers.send, Servers.sync, Settings, Worker, runtime::find::fn, runtime::guard::fn, runtime::perform_music::fn; session: Resume, Sessions, Sessions.finish, Sessions.news, Sessions.notify, Sessions.open, Sessions.open_shell, Sessions.paste, Sessions.printed, Sessions.put, Sessions.screens, Sessions.scroll, Sessions.size, Sessions.stop_all, Sessions.tell, Sessions.text, Sessions.watch, Sessions.write, session::shells::fn; telemetry: Telemetry, Telemetry.finish_until, Telemetry.record, Telemetry.tick |
| `runtime::syntax_watch` | 0.00 | 0 | 4 | core/root: Msg; core/syntax_ask: Msg; runtime: runtime::sources::fn, runtime::syntax_load::fn |
| `runtime::tab_whose` | 0.00 | 0 | 7 | core/root: Msg, core::app::version::fn; core/shared: Ticket; core/tabs: Facts, Files, Files.checkout, Files.tabs, Nested, News |
| `runtime::terminal` | 0.00 | 0 | 27 | core/root: App, App.quit, Cmd, Commands, Msg, core::app::cli::fn, core::app::step::fn, core::app::sub::fn, core::app::wake::fn; core/shared: At; runtime: Executor, Exit, Hold, Input, Input.event, Input.read, Mouse, Redraw, Restore, Screen, Start, Start.given_up, Start.music, Writes, Written, runtime::budget::fn, runtime::clock::fn, runtime::executor::fn, runtime::exit::fn, runtime::terminal::frame::fn, runtime::terminal::start::fn, runtime::tty::fn |
| `runtime::terminal::caret` | 0.00 | 0 | 1 | core/root: Caret, Caret.block, Caret.color |
| `runtime::terminal::effects` | 0.00 | 0 | 10 | core/attention: SafeCmd; core/copies: Cmd; core/fonts: SafeCmd; core/root: Cmd, SafeCmd; runtime: Bytes, Executor, runtime::pointer::fn, runtime::terminal::sound::fn; text: text::clipboard::fn |
| `runtime::terminal::modes` | 0.00 | 0 | 4 | core/root: App, Caret, core::ui::caret::fn; runtime: runtime::terminal::caret::fn |
| `runtime::tree_git` | 0.00 | 0 | 12 | atomic: atomic::in_place::fn; docs: Change, ChangeKind, Made, Scan, Scanned, Want, docs::tree::scan::fn; runtime: Link, Walk, Walked; setup: setup::sync::git::fn |
| `runtime::tree_git_base` | 0.00 | 0 | 6 | core/base_pick: Answer, Cmd, Found, Msg; core/root: Msg; setup: setup::sync::git::fn |
| `session::hooks` | 0.00 | 0 | 1 | session: State |
| `session::screen` | 0.00 | 0 | 1 | session: Replies |
| `session::shells` | 0.00 | 0 | 1 | core/shared: core::shared::fn |
| `session::stops` | 0.00 | 0 | 1 | session: session::teller::fn |
| `setup::codex_trust` | 0.00 | 0 | 2 | session: session::codex_hooks::fn; setup: setup::answers::fn |
| `setup::config::change` | 0.00 | 0 | 5 | atomic: atomic::lock::fn; setup: Recipes, UserConfig, setup::config::fn, setup::config::repo_file::fn |
| `setup::config::consent_ask` | 0.00 | 0 | 10 | setup: Answer, Origin, Owner, Owner.config, Owner.locks, Owner.user, RepoFile, RepoFile.allowed, RepoFile.home, RepoFile.root, Terminal, Terminal.input, Terminal.out, setup::config::consent_save::fn, setup::config::parts::fn, setup::config::read::fn, setup::config::repo_file::fn, setup::config::settings_read::fn |
| `setup::config::file_choice` | 0.00 | 0 | 6 | setup: Sources, Sources.profile, UserConfig, setup::config::layers::fn, setup::config::read::fn, setup::config::repo_file::fn, setup::config::settings_read::fn |
| `setup::config::keys_write` | 0.00 | 0 | 7 | keys: KeySeq, KeySpec, Pane; setup: UserConfig, setup::config::change::fn, setup::config::paths::fn, setup::config::settings_read::fn |
| `setup::config::lsp_choice` | 0.00 | 0 | 4 | lsp: Choice, Entry, Entry.off, Entry.on, Language, lsp::choice::fn |
| `setup::config::lsp_write` | 0.00 | 0 | 9 | lsp: Entry, Entry.off, Entry.on; setup: Sources, UserConfig, setup::config::change::fn, setup::config::file_choice::fn, setup::config::layers::fn, setup::config::lsp_choice::fn, setup::config::read::fn, setup::config::settings_read::fn |
| `setup::config::models` | 0.00 | 0 | 1 | setup: Kind |
| `setup::config::paths` | 0.00 | 0 | 3 | atomic: atomic::lock::fn; setup: UserConfig, setup::config::fn |
| `setup::doctor::agent_checks` | 0.00 | 0 | 10 | agent: Cmd, Event; keys: Pane; setup: AgentEnv.untrusted, Out, Paths, Paths.env, Paths.root, Source, setup::config::agent_env::fn, setup::doctor::checks::fn, setup::doctor::fn |
| `setup::doctor::notes` | 0.00 | 0 | 12 | setup: Location, Out, Paths, Paths.repo_notes, Paths.root, State, SyncLock, UserConfig, setup::doctor::fix::fn, setup::doctor::fn, setup::sync::fn, setup::sync::git::fn, setup::sync::lock::fn, setup::sync::stage::fn |
| `setup::doctor::off` | 0.00 | 0 | 6 | setup: AgentEnv.agents_error, AgentEnv.off, Answers, Out, Out.origin, Out.problem, Paths, Paths.agents_off, Paths.env, Terminal, setup::answers::fn |
| `setup::doctor::release` | 0.00 | 0 | 3 | core/version: core::version::fn; setup: Build, Out |
| `setup::doctor::setup` | 0.00 | 0 | 15 | repo: repo::fn; setup: AgentEnv.clone, AgentEnv.sources, AgentEnv.vars, Out, Out.color, Paths, Paths.env, Paths.locks, Paths.repo_notes, Paths.root, Paths.settings, Place, UserConfig, UserConfig.agent, UserConfig.notes, UserConfig.system_ca, setup::config::agent_env::fn, setup::doctor::checks::fn, setup::doctor::fn, setup::doctor::fonts::fn, setup::doctor::notes::fn, setup::doctor::project::fn, setup::sync::fn, setup::sync::git::fn, setup::sync::lock::fn |
| `setup::doctor::upgrade` | 0.00 | 0 | 6 | repo: repo::fn; setup: Build, Out, Out.stdout, setup::doctor::fn, setup::doctor::release::fn, setup::exe::fn |
| `setup::fonts::catalog` | 0.00 | 0 | 3 | setup: Font, Origin, Part |
| `setup::logs` | 0.00 | 0 | 2 | setup: setup::state::fn; text: Loglets |
| `setup::sync::conflict` | 0.00 | 0 | 2 | setup: Stage, State |
| `setup::sync::killed` | 0.00 | 0 | 1 | atomic: atomic::fn |
| `setup::sync::mirror` | 0.00 | 0 | 2 | atomic: atomic::in_place::fn, atomic::lock::fn |
| `setup::sync::pull` | 0.00 | 0 | 4 | setup: Stage, State, setup::sync::git::fn, setup::sync::killed::fn |
| `tea_demo::core::app::keys` | 0.00 | 0 | 13 | tea_demo: Action, Choice, Cmd, Keymap.action, Keymap.hint, Layout, Model, Model.keymap, Model.overlays, Msg, Overlay, Panel, tea_demo::core::app::fn, tea_demo::core::app::layout::fn |
| `tea_demo::core::app::links` | 0.00 | 0 | 16 | tea_demo: Choice, Cmd, ConflictDialog, Disk, Model, Model.board, Model.overlays, Model.size, Model.status, Model.store, Msg, Notice, Out, Overlay, Saved, tea_demo::core::app::layout::fn |
| `tea_demo::core::app::view` | 0.00 | 0 | 16 | tea_demo: Action, Board.is_seeding, Board.seed, Labels, Layer, Layout, Line, Model, Model.backup, Model.board, Model.overlays, Model.size, Model.status, Model.store, Msg, Overlay, Panel, SaveState, State, Store.is_saving, Store.state, Ui, tea_demo::core::app::keys::fn, tea_demo::core::app::layout::fn |
| `tea_demo::core::board::tile::view` | 0.00 | 0 | 5 | tea_demo: Hue.0, Msg, Tile, Tile.area, Tile.hue, Ui, Ui.buffer, tea_demo::core::board::tile::fn |
| `tea_demo::core::board::view` | 0.00 | 0 | 5 | tea_demo: Areas, Areas.button, Areas.field, Board, Msg, Ui, Ui.buffer, tea_demo::core::board::layout::fn |
| `tea_demo::core::store::update` | 0.00 | 0 | 1 | tea_demo: Out |
| `tea_demo::runtime::hit_map` | 0.00 | 0 | 2 | tea_demo: Hit, Msg |
| `tea_demo::runtime::input` | 0.00 | 0 | 2 | tea_demo: Event, Input |
| `tea_demo::runtime::keys` | 0.00 | 0 | 5 | tea_demo: Action, Binding, Chord, Keymap, Panel |
| `text::clipboard` | 0.00 | 0 | 1 | setup: setup::config::paths::fn |
| `text::code` | 0.00 | 0 | 8 | text: Hue, Ink, Kind, Rendered, Row, Tone, text::editor::fn, text::highlight::fn |
| `text::code::themed` | 0.00 | 0 | 3 | core/root: Theme; text: Rendered, text::code::fn |
| `text::decor::comments` | 0.00 | 0 | 1 | text: Kind |
| `text::decor::last` | 0.00 | 0 | 1 | core/root: core::ui::memo::fn |
| `text::decor::paint` | 0.00 | 0 | 6 | text: Decor, Kept, Kind, Mark, Row, text::editor::fn |
| `text::edit` | 0.00 | 0 | 2 | text: DateKey, Editor, Editor.date |
| `text::editor::history` | 0.00 | 0 | 5 | text: Known, Loglet, Mark, Op, Shared |
| `text::markdown::code` | 0.00 | 0 | 9 | text: Fence, Logical, Mark, Parse, Parse.doc, Rendered, text::code::fn, text::highlight::fn, text::markdown::doc_comment::fn, text::markdown::fence::fn |
| `text::markdown::doc_comment` | 0.00 | 0 | 16 | text: Fence, Hue, Ink, Logical, Mark, Md, Parse, Parse.doc, Rendered, Rendered.code, Rendered.lines, Rendered.rows, Rendered.starts, Renderer, Row, text::ink::fn, text::markdown::blocks::fn, text::markdown::code::fn, text::markdown::doc_comment::md::fn, text::markdown::fence::fn, text::markdown::split::fn |
| `text::markdown::kept::lines` | 0.00 | 0 | 1 | text: Mark |
| `text::markdown::kept::live` | 0.00 | 0 | 1 | text: Rendered, Rendered.lines |
| `text::markdown::kept::tags` | 0.00 | 0 | 2 | docs: docs::notes::fn; text: Mark |
| `text::markdown::kept::walk` | 0.00 | 0 | 4 | text: Block, BlockTags, Mark, Parse |
| `text::markdown::kept::words` | 0.00 | 0 | 2 | text: Parse |
| `text::markdown::starts` | 0.00 | 0 | 6 | text: Mark, Renderer, Renderer.code_rows, Renderer.front_rows, Renderer.out, Renderer.width, ToSource, text::align::fn, text::editor::fn, text::markdown::fn |
| `text::markdown::table_dash` | 0.00 | 0 | 8 | text: Cell, Finder, Model, Part, Source, text::markdown::blocks::fn, text::markdown::fence::fn, text::markdown::table_find::fn |
| `text::markdown::table_line` | 0.00 | 0 | 4 | text: Finder, Part, text::markdown::fence::fn, text::markdown::table_dash::fn |
| `text::markdown::themed` | 0.00 | 0 | 8 | core/root: Theme, core::ui::ink::fn; text: Mark, Parse, Rendered, text::markdown::fn, text::markdown::split::fn, text::markdown::wrap::fn |
| `text::windows::look` | 0.00 | 0 | 1 | text: Kind |
| `main` | 0.02 | 1 | 63 | atomic: atomic::lock::fn; board: Journal, Watch, board::fn, board::ids::fn, board::watch::fn; core/root: App, Config, Config.agent_env, Config.notes_repo, Config.offline, Config.root, Config.user_config, Machine, core::app::conflict::fn, core::app::info::fn, core::app::new::fn; keys: keys::fn; main: main::args::fn; mcp: mcp::fn; repo: Limits, repo::fn; runtime: Restore, Start, runtime::clock::fn, runtime::exit::fn, runtime::fn, runtime::lsp_client::fn, runtime::syntax_load::fn, runtime::terminal::fn, runtime::terminal::modes::fn, runtime::terminal::start::fn; setup: AgentEnv, AgentEnv.off, AgentEnv.sources, Answers, Command, DoctorFlags, NotesRepo, Owner, Paths, Syncer, Terminal, UserConfig, setup::answers::fn, setup::codex_trust::fn, setup::config::agent_env::fn, setup::config::fn, setup::config::layers::fn, setup::config::move_old::fn, setup::config::paths::fn, setup::config::settings_read::fn, setup::config::trust::fn, setup::doctor::checks::fn, setup::doctor::fonts::fn, setup::doctor::off::fn, setup::doctor::project::fn, setup::doctor::upgrade::fn, setup::exe::fn, setup::fonts::fn, setup::fonts::recipe::fn, setup::state::fn, setup::sync::fn; tea_demo: tea_demo::runtime::fn; telemetry: Telemetry |
| `text::markdown::kept` | 0.02 | 1 | 45 | core/root: core::ui::memo::fn; docs: docs::notes::fn; text: Annotation, BlockState, BlockTags, BlockView, Change, Change.held, Change.new_end, Change.old_end, Chunks, Chunks.hashes, Docs, Docs.lines, Docs.of, Docs.on, Docs.span, Docs.version, Light, Lines, Lines.len, Live, Mark, Notes, Notes.all, Notes.changed, Notes.of, Notes.on, Notes.put, Notes.rows, Offsets, Offsets.add_rows, Offsets.extend, Offsets.get, Offsets.last, Offsets.len, Offsets.range, Offsets.search, Offsets.shift_from, Offsets.splice, Offsets.truncate, Old, Old.next, Parse, Parse.clone, Parse.front, Parse.is_code, Parse.light, Pass, Pass.count, Pass.counted, Pass.dirty, Pass.kept, Pass.owned, Pass.remade, Pass.resized, Pass.shift, Pass.since, Pass.skim, Pass.skim_row, Pass.stale, Pass.tail, Pass.walked, Pass.window, Pass.wrapped, Place, Place.at, Place.fenced, Place.next, Remade, Remade.from, Remade.number, Remade.to, Row, Run, Run.first, Run.len, Since, Spare, Spare.put, Spare.take, Spare.trim, Spared, Spliced, Splits, Stop, Walk, Walk.at, Walk.fenced, Walk.line, text::decor::fn, text::markdown::change::fn, text::markdown::fence::fn, text::markdown::fn, text::markdown::kept::code::fn, text::markdown::kept::docs::fn, text::markdown::kept::offsets::fn, text::markdown::spare::fn, text::markdown::split::fn |
| `core::app::wake` | 0.02 | 1 | 41 | core/agent: Agent.chat, Agent.cli, Agent.hold, Agent.link_view, Agent.threads, Agent.view, Msg; core/attention: Attention.blinking; core/background: Background.list; core/chat_input: Msg; core/docs: Docs.library_view, Docs.tree_view, Docs.writer; core/editor: Mode; core/hold: core::hold::fn; core/pointer: Msg; core/root: App, App.agent, App.attention, App.bg, App.docs, App.held, App.now, App.overlays, App.quit, App.status, App.wakes, Ask, Commands, Held.until, Msg, Overlay, Overlays.has, Told, core::app::cli::fn, core::app::code_nav::hover::fn, core::app::code_nav::occurrences::fn, core::app::events::fn, core::app::files::fn, core::app::fit::chat::fn, core::app::held::fn, core::app::info::fn, core::app::lsp::fn, core::app::pointer::fn, core::app::syntax_question::fn, core::app::tree::fn, core::app::version::fn, core::app::work::names::fn, core::app::work::recap::fn, core::app::worktree::fn, core::app::write_large::fn; core/shared: At.instant; core/status: Msg, Status.ends_at; core/transcript: core::transcript::lay::after::fn; session: State, session::fn |
| `runtime::perform` | 0.03 | 2 | 78 | agent: Api, Question, agent::api::fn; core/agent: Cmd; core/agent_log: Cmd, Msg; core/background: Cmd, Msg; core/chat_input: Cmd; core/conflicts: News; core/copies: Msg; core/docs: Cmd; core/editor: Cmd, News; core/find: Cmd, News; core/jobs: Cmd, Msg; core/library: Cmd, News; core/link: Cmd, Find, Question; core/rekey: Cmd, KeysNow, Msg; core/root: Cmd, Msg, Own, PasteInto, SafeCmd, Saved, Setting; core/shared: FileOp, LogFailure, RecapInput; core/syntax_ask: Cmd, Msg; core/tabs: Cmd; core/tips: Cmd, Msg; core/tree: Cmd, News; docs: RecapInput, docs::disk::fn, docs::notes::fn, docs::notes::sums::fn, docs::tree::scan::fn; procs: procs::fn; runtime: Placed, runtime::disk_look::fn, runtime::lsp_servers::fn, runtime::perform_backup::fn, runtime::perform_files::fn, runtime::perform_fonts::fn, runtime::perform_forks::fn, runtime::perform_link::fn, runtime::range_read::fn, runtime::syntax_load::fn, runtime::tab_whose::fn, runtime::tree_git::fn, runtime::tree_git_base::fn, runtime::uncovered::fn; setup: Sources, Sources.profile, State, UserConfig, setup::config::file_choice::fn, setup::config::keys_write::fn, setup::config::layers::fn, setup::logs::fn, setup::state::fn; text: Decor, text::clipboard::fn, text::shared::fn, text::windows::fn |
| `core::chat_input::composer` | 0.03 | 1 | 38 | agent: Attachment, Command; core/chat_input: AtKey, AtPick, ChipMove, ChipView, EditMsg, EditOut, Msg, Out, Slash, Slash.commands, Slash.hits, Slash.open, Slash.sel, Tools, core::chat_input::composer::at::fn, core::chat_input::composer::chip_view::fn, core::chat_input::composer::chips::fn, core::chat_input::composer::draft::fn, core::chat_input::composer::slash::fn; core/shared: At, Chip, Chip.attach, Chip.context, Chip.label, Latest, Latest.cancel, Latest.resolve, Latest.start, Question, Ticket, core::shared::chip_text::fn, core::shared::fn, core::shared::rank::fn; docs: Opened; setup: DraftChip, InputDraft, InputDraft.about, InputDraft.chips, InputDraft.context, InputDraft.default, InputDraft.text, SavedChip, Sent, Sent.chips, Sent.text; text: Editor, Editor.clone, Editor.col, Editor.dirty, Editor.in_fence, Editor.is_empty, Editor.lines, Editor.move_to_end, Editor.opens_fence, Editor.row, Editor.take, Editor.text, Editor.type_str, text::edit::fn |
| `core::find` | 0.03 | 1 | 36 | core/find: Cmd, FindMode, FindMode.step_in, Library, Match, Msg, News, Out, PathMatch, Preview, Ranked, Ranked.lower, Ranked.paths, Ranked.text, Row, Searched, Searched.ask, Searched.blank, Symbols, Tab, TextMatch, View, WorkerCmd, core::find::query::fn; core/shared: Latest, Latest.resolve, Latest.start, Latest.value; docs: Ask, DirAsk, FindRules, FindRules.order, FindRules.page, Hit, Note, Order, Order.name, Order.other, Out, Snippet, docs::find_member::fn, docs::grep::fn, docs::search::fn; text: CodeKinds, Field, Field.set, Field.starts_with, Field.strip_prefix, Field.trim, Kept |
| `runtime::guard` | 0.03 | 2 | 68 | core/agent: Cmd; core/base_pick: Cmd, Msg; core/chat_input: Cmd, News; core/conflicts: Cmd, Found, News; core/docs: Cmd, LargeCmd; core/find: Cmd, News; core/fonts: Cmd, Msg; core/jobs: Cmd, Msg; core/library: Cmd, News; core/link: Cmd, News, Question; core/recaps: Cmd, News; core/rekey: Cmd, Msg; core/root: Cmd, Msg, Own, PasteInto, SafeCmd, Saved, Setting, Why; core/shared: FileOp, Refusal, Ticket; core/side_chats: Cmd, ForkEdit, Told; core/status: Msg; core/tree: Cmd, News; core/work: Cmd, News; core/writes: Cmd, News; docs: AtBase, BaseSaid, Opened, Scan, Scanned, StructureNow; runtime: Context, Restore, runtime::perform_forks::fn, runtime::range_read::fn; setup: State |
| `core::app::note_tabs` | 0.03 | 1 | 33 | core/agent: Agent.cli; core/docs: Docs.all_tabs, Docs.body_of, Docs.follows, Docs.is_there, Docs.library_view, Docs.shows, Docs.tabs, Docs.writer, Msg, Out; core/editor: Mode, Pass; core/picker: ThemePicker.open; core/root: App, App.agent, App.cfg, App.docs, App.focus, App.now, App.picker, App.state, Cmd, Commands, Config.root, Pointed, Target, Why, core::app::cmd::fn, core::app::docs_calls::fn, core::app::files::fn, core::app::files_apply::fn, core::app::find::fn, core::app::info::fn, core::app::jumps::fn, core::app::version::fn; core/shared: Focus, Place; core/tabs: Msg, Out, SessionMsg, Tabs, View; docs: Source; setup: LastDoc, State, State.session, State.session_docs, State.session_tabs |
| `core::app::steps` | 0.03 | 1 | 33 | core/agent: Agent.cli, Agent.threads, Agent.view, Msg; core/chat_input: Msg; core/docs: Docs.library_view, Docs.writer; core/editor: Mode; core/root: App, App.agent, App.cfg, App.docs, App.focus, App.overlays, App.state, App.step_read, Cmd, Commands, Config.root, Msg, Overlay, Overlays.bottom_up, Refreeze, StepMsg, StepOut, Task, Why, core::app::chat::fn, core::app::events::fn, core::app::files::fn, core::app::info::fn, core::app::overlays::fn; core/shared: Focus, Item, Place, StepOutput, Ticket, ToolUse; core/side: Side; core/transcript: Msg; docs: Source; setup: State.session, State.tree_view |
| `runtime::executor` | 0.03 | 1 | 32 | agent: Event; core/agent: Cmd, Msg; core/docs: Cmd; core/library: Cmd; core/link: Cmd; core/root: Cmd, Msg, SafeCmd, Sub; core/tree: Cmd; core/writes: Cmd; runtime: Aborts, Aborts.abort, Aborts.clone, Aborts.keep, AgentGate, Budget, Context, Context.copy_tools, Context.decor, Context.locks, Lane, Lane.close, Lane.push, Lane.queued_writes, Minutes, Release, Services, Sources, Writer, Writer.expect, Writer.push, Writer.settle, runtime::abort::fn, runtime::digest::fn, runtime::guard::fn, runtime::perform::fn, runtime::writer::fn; telemetry: Telemetry; text: Decor, Highlight |
| `core::app::tree` | 0.03 | 1 | 31 | core/docs: Docs.in_root, Docs.tree_view, FieldAt, Msg, Out; core/root: App, App.cfg, App.docs, App.focus, App.keys, App.now, App.state, Commands, Config.root, Sub, core::app::base_pick::fn, core::app::chat::fn, core::app::cmd::fn, core::app::count::fn, core::app::field_keys::fn, core::app::files::fn, core::app::files_apply::fn, core::app::float::fn, core::app::info::fn, core::app::jumps::fn, core::app::library::fn, core::app::modes::fn, core::app::work::fn, core::app::worktree::fn; core/shared: At.instant, Focus; core/tree: Msg, Out; docs: View; keys: Keymap.get, Pane; setup: State.tree, State.tree_all, State.tree_view |
| `core::app::lsp` | 0.03 | 1 | 30 | core/docs: Docs.library_view, Docs.worktree_of, Docs.writer; core/lsp: Held, Key, Lsp, Lsp.ready, Lsp.running, Lsp.state, Lsp.view, Lsp.wake_at, Lsp.wants_text, Msg, News, Other, Out, Seen, Shows, State, Want; core/root: App, App.cfg, App.docs, App.lsp, App.now, App.state, Cmd, Commands, Config.agent_env, Config.root, Sub, core::app::code_nav::comments::fn, core::app::code_nav::fn, core::app::code_nav::hover::fn, core::app::code_nav::occurrences::fn, core::app::info::fn, core::app::new::fn; core/shared: At.instant; lsp: Kind, lsp::entry::fn; setup: AgentEnv.off, AgentEnv.untrusted, State.session, UserConfig, UserConfig.lsp |
| `core::docs::loads` | 0.04 | 1 | 28 | core/conflicts: Msg; core/docs: Cmd, Docs, Docs.library, Docs.load_before, Docs.moving, Docs.writer, Docs.writes, Moves.from, Moves.held_over, Moves.hold, Moves.last_name, Moves.sent_source, Moves.source_of, Moves.to, Msg, Out, core::docs::backups::fn; core/editor: Msg, core::editor::fn; core/library: Asked, Cmd, Library.open_note, Library.shared_body_of, Library.waiting_load, Msg, Out; core/root: Task; core/shared: At, Ticket; core/writes: Msg, News, Out, Writes.new_again, Writes.unsaved; docs: Note; text: Shared |
| `core::app::code_nav::comments` | 0.04 | 1 | 27 | core/docs: Docs.library_view, Docs.writer, Msg; core/editor: Comments, Mode, Msg, Pass; core/lsp: Lsp.ready, Lsp.serves, Other; core/nav: Msg, Out, Seen; core/root: App, App.docs, App.lsp, App.nav, Commands, core::app::cursor_map::fn, core::app::files_apply::fn, core::app::fit::fn, core::app::info::fn, core::app::lsp::fn, core::app::read::large::fn, core::ui::read_plan::fn; lsp: Answer; text: text::code::fn, text::link_ref::fn, text::select::fn |
| `core::ui::write` | 0.04 | 1 | 26 | core/agent: Agent.view; core/docs: Docs.writer; core/editor: Pass; core/root: App, App.agent, App.docs, App.focus, Frame, Frame.over_limit, Frame.pass, Frame.regions, Frame.text_width, Frame.word_count, Frame.word_limit, RowSpan, Theme, Theme.acc2, Theme.bg, Theme.fg, WriteRows, core::app::code_nav::occurrences::fn, core::app::fn, core::app::info::fn, core::app::spec::fn, core::ui::code_pane::fn, core::ui::float::fn, core::ui::layout::fn, core::ui::memo::fn, core::ui::paint::fn, core::ui::read::fn, core::ui::read_marks::fn, core::ui::review::fn, core::ui::write::write_shown::fn; core/shared: Focus; text: Decor, Region |
| `core::app::chat_view` | 0.04 | 1 | 25 | core/root: Asked, Follow, Freeze, Freeze.again, Freeze.holds, Freeze.key, Freeze.moved, Freeze.peek, Freeze.refreeze, Freeze.rows, Freeze.take, Kept, Live, Live.after, Live.at, Live.names, Msg, Out, Places, Refreeze, Round, Shown, Then, Transcript, Transcript.cursor, Transcript.drag_to, Transcript.enter_at, Transcript.focus, Transcript.go_to_end, Transcript.go_to_last_text, Transcript.key, Transcript.move_rows, Transcript.on, Transcript.place, Transcript.places, Transcript.put, Transcript.selection, Transcript.set_free, Transcript.show_rows, Transcript.unselect, core::app::chat_view::follow::fn; core/shared: At; core/transcript: RowPlace, Threads, Threads.get, core::transcript::laid::follow::fn; text: Row, text::select::fn |
| `setup::doctor::checks` | 0.04 | 1 | 25 | docs: Structure, docs::structure::fn; lsp: System; music: music::fn; repo: repo::fn; runtime: runtime::syntax_load::fn; setup: AgentEnv.off, AgentEnv.vars, Change, Fix, Out, Out.failed, Paths, Paths.agents_off, Paths.answers, Paths.env, Paths.locks, Paths.notes_dir, Paths.root, Place, Problem, Source, UserConfig, UserConfig.highlight, UserConfig.keymap, UserConfig.keys, UserConfig.music, UserConfig.profiles, setup::doctor::agent_checks::fn, setup::doctor::codex_hooks::fn, setup::doctor::fix::fn, setup::doctor::fn, setup::doctor::fonts::fn, setup::doctor::lsp::fn, setup::doctor::off::fn, setup::doctor::project::fn, setup::doctor::setup::fn |
| `core::agent` | 0.04 | 4 | 98 | agent: Api, Attachment, Choice, Cmd, Event; core/agent: Cmd, Heard, To, core::agent::event::fn, core::agent::view::fn; core/board_link: BoardLink, Msg, Out, core::board_link::fn; core/chat_input: ChatPane, EditMsg, EditOut, Msg, News, Out; core/hold: Hold, Msg, Out, core::hold::fn; core/images: ImageNames, Msg, Out, core::images::fn; core/jobs: Jobs, Msg, Out; core/link: AgentLink, AgentLink.view, Cmd, Msg, News, Out, Question, View; core/names: Msg, Names, Out; core/root: ChatView, Msg, Out; core/shared: Ask, At, At.instant, Ticket, ToolUse, core::shared::fn; core/side_chats: ForkEdit, Msg, Out, SideChats, Told, core::side_chats::fn, core::side_chats::names::fn; core/terms_io: Msg, News, Out, Said, Terminals, Terminals.choose, Terminals.slot_of_fork, Terminals.zendo_id, core::terms_io::fn; core/titles: Msg, Out, Titles; core/transcript: Msg, Out, Threads, core::transcript::fn, core::transcript::thread::fn |
| `core::app::say` | 0.04 | 1 | 23 | core/agent: Msg; core/chat_input: Msg; core/docs: Docs.writer, Msg; core/editor: Mode, Msg, Pass, Say; core/root: App, App.docs, App.focus, Commands, core::app::chat::fn, core::app::cursor_map::fn, core::app::events::fn, core::app::files_apply::fn, core::app::fit::fn, core::app::info::fn, core::app::selection::fn, core::app::side_info::fn, core::ui::read_plan::fn; core/shared: Focus; text: text::code::fn |
| `core::ui::layers` | 0.04 | 1 | 23 | core/docs: Docs.writer; core/editor: Pass; core/root: App, App.docs, App.overlays, Body, Overlay, Overlays.bottom_up, Overlays.over, Rows, core::app::info::fn, core::app::syntax_question::fn, core::app::undo::fn, core::ui::base_pick::fn, core::ui::chip_view::fn, core::ui::codex_trust::fn, core::ui::conflict::fn, core::ui::find::fn, core::ui::overlay_keys::fn, core::ui::overlays::fn, core::ui::rekey::fn, core::ui::tips::fn, core::ui::watch_limit::fn; core/shared: Focus |
| `core::app::new` | 0.04 | 3 | 67 | agent: Api; core/agent: Agent, Msg; core/agent_log: Msg, Out; core/attention: Attention; core/background: Background; core/board_link: Msg; core/chat_input: Msg; core/codex_trust: CodexTrust; core/docs: Docs, Docs.library_view, Msg; core/fonts: Msg; core/help: KeyHelp; core/jobs: Msg; core/key_seq: KeySeq; core/link: Msg; core/logs: Msg; core/music: Music; core/picker: Msg, ThemePicker; core/recaps: Msg; core/rekey: Msg; core/root: App, App.agent_log, App.cfg, App.docs, App.focus, App.now, App.picker, App.start_waits, App.state, Cmd, Commands, Config, Config.agent, Config.agent_env, Config.notes_dir, Config.programs, Config.root, Config.user_config, core::app::chat::fn, core::app::cli::codex_hooks::fn, core::app::events::fn, core::app::files::fn, core::app::find::fn, core::app::fonts::fn, core::app::forks::fn, core::app::info::fn, core::app::library::fn, core::app::lsp::fn, core::app::note_tabs::colors::fn, core::app::note_tabs::fn, core::app::rekey::fn, core::app::step::fn, core::app::syntax_question::fn, core::app::terminal::fn, core::app::tree::fn, core::ui::fn, core::ui::theme::fn; core/shared: At, At.instant, At.local, Focus, Programs.clone; core/terms_io: Terminals; core/tips: Tips; core/version: Update; responsiveness: Responsiveness; setup: AgentEnv.agents_error, AgentEnv.off, AgentEnv.shell_vars, AgentEnv.trusted, AgentEnv.vars, State, State.drafts, State.moves, State.tree, UserConfig, UserConfig.auto_recap, UserConfig.keymap, UserConfig.music, UserConfig.sound, UserConfig.width, setup::answers::fn, setup::codex_trust::fn, setup::config::profile::fn; text: DateFormat, Loglets |
| `tea_demo::runtime::executor` | 0.05 | 1 | 21 | tea_demo: Cmd, Disk, Event, FileText, Msg, Resolution, Save, Save.base, Save.text, Seed, Taken, Ticket, Written |
| `core::ui::tree` | 0.05 | 1 | 20 | core/agent: Agent.jobs; core/docs: Docs.library_view, Docs.tree_view; core/root: App, App.agent, App.docs, App.focus, App.state, FilterOf, Frame, Frame.tree_fold, Frame.tree_moves, Frame.tree_rows, HeadNames, RowsOf, Theme, Theme.dim, Theme.fg, Theme.panel, Theme.sel, core::app::info::fn, core::ui::field::fn, core::ui::tree_head::fn, core::ui::tree_rows::fn, core::ui::tree_strip::fn; core/shared: Focus; core/tree: View, View.base, View.changes, View.changes_dir, View.changes_shown, View.error, View.filter, View.label, View.main_checkout, View.project, View.regex, View.scanning, View.view, View.walking, View.worktree; docs: Row, View; keys: Pane; setup: State.files, State.session |
| `core::ui::write::write_shown` | 0.05 | 1 | 20 | core/docs: Docs.writer; core/editor: Pass; core/root: App, App.docs, RowSpan, Theme, Window, Window.line0, Window.line_rows, Window.starts, WindowOf, core::app::info::fn, core::app::write_rows::fn, core::ui::float::fn, core::ui::read::fn, core::ui::write::fn, core::ui::write::write_window::fn; text: Decor, Row, text::editor::fn |
| `agent::acp` | 0.05 | 1 | 19 | agent: Action, Can, Choice, Cmd, Command, DiffView, Event, Fork, Setting, agent::fn, agent::fork::fn, agent::questions::fn, agent::sessions::fn, agent::settings::fn, agent::tool_events::fn |
| `core::transcript::lay` | 0.05 | 1 | 19 | core/root: core::ui::memo::fn; core/shared: Item, Items; core/transcript: core::transcript::lay::chips::fn, core::transcript::lay::questions::fn, core::transcript::lay::steps::fn; text: Code, Code.paint, Hue, Ink, Lit, Row, Row.clock, Row.fill, text::ink::fn, text::markdown::fn, text::markdown::split::fn, text::markdown::wrap::fn, text::shell::fn |
| `core::ui::read_plan` | 0.05 | 1 | 19 | core/docs: Docs.library_view, Docs.writer; core/editor: Geometry, Pass; core/root: App, App.docs, ReadOf, ReadShown, core::app::fn, core::app::info::fn, core::ui::code_pane::fn, core::ui::layout::fn, core::ui::memo::fn, core::ui::read::fn, core::ui::read_head::fn, core::ui::read_window::fn; docs: Note, Note.path, Note.title; text: Decor, Editor |
| `text::markdown::table_draw` | 0.05 | 1 | 19 | text: Cell, Cell.blocks, Cell.col, Cell.cols, Cell.row, Cell.text, Hue, Ink, Model, Model.align, Model.bands, Model.caption, Model.cells, Model.cols, Model.head, Model.parts, Part, Row, text::ink::fn, text::markdown::inline::fn, text::markdown::table::fn, text::markdown::wrap::fn |
| `core::docs` | 0.06 | 6 | 108 | core/conflicts: Conflicts, Conflicts.holds, Conflicts.text_of_zendo, Conflicts.view, Msg, News, Out, View; core/docs: Cmd, FieldAt, FieldMsg, Follow, LargeDocs, LargeDocs.shown, Loads, Loads.answered, Loads.asked, Loads.before, Loads.forget, Moves, Moves.0, Moves.2, Moves.answered, Moves.any, Moves.asked, Moves.from, Moves.goes_to, Moves.goes_under, Moves.held_after, Moves.held_writes, Moves.now, Moves.rebase, Moves.release, Moves.tree_move, Moves.tree_under, Moves.writes_after, Moves.writes_back, Msg, News, Out, View, core::docs::backups::fn, core::docs::field::fn, core::docs::library_feed::fn, core::docs::loads::fn, core::docs::moves::fn, core::docs::tree_feed::fn; core/editor: Msg, News, Out, Writer, Writer.unsaved_of, Writer.written_docs, core::editor::fn, core::editor::read::fn; core/find: Find, Find.view, Msg, News, Out, View; core/library: Answer, Library, Library.as_is, Library.body_of, Library.branch_at, Library.chosen, Library.complete_folder, Library.confirm_text, Library.current, Library.current_rel, Library.follows, Library.free_path, Library.head_moved, Library.in_root, Library.is_there, Library.last_look, Library.note, Library.note_index, Library.notes_of_folder, Library.notes_rev, Library.open_in_repo, Library.prompt_waits, Library.recap_next, Library.rule_stamps, Library.rules_for, Library.shows, Library.tag_patterns, Library.templates, Library.text_of, Library.titles, Library.today, Library.view, Library.waiting_load, Library.words_for, Library.worktree_of, Msg, News, Out, View; core/logs: Logs, Msg, Out; core/root: Cmd, Task; core/shared: At, At.instant, At.local, FileOp, Ticket; core/tabs: Msg, News, Out, Sessions, Sessions.all, Sessions.of, Tabs; core/tree: FileTree, FileTree.view, Msg, News, Note, Open, Out, View; core/work: Msg, News, Out, View, Work, Work.view; core/writes: Msg, News, Out, Writes, Writes.held_paths, Writes.runs, Writes.text_of, Writes.waiting_paths, Writes.waits; docs: Note; text: Kept, Shared, Typed, text::merge3::fn |
| `core::ui::overlay_keys` | 0.06 | 1 | 18 | core/help: KeyHelp, KeyHelp.draw, KeyHelp.view; core/rekey: KeyTarget; core/root: App, App.key_help, App.keys, App.machine, Facts.version, Frame, Frame.key_targets, Theme, Theme.acc2, Theme.dim, Theme.fg, Theme.panel, core::app::code_nav::fn, core::app::info::fn, core::ui::layers::fn, core::ui::rekey::fn; keys: Keymap.key, Pane, keys::actions::fn |
| `core::app::fit::chat` | 0.07 | 1 | 15 | core/agent: Agent.threads, Agent.view, Msg; core/editor: Pass; core/root: App, App.agent, App.now, App.sized, Base, Msg, ScreenLayout, ScreenLayout.area, core::app::after::fn, core::app::info::fn, core::ui::chat_plan::fn, core::ui::cli::fn; core/shared: Focus; core/transcript: Msg, core::transcript::laid::follow::fn |
| `core::board_link` | 0.07 | 1 | 15 | board: End, Event, How, Msg, SessionInfo, State, State.apply, State.choice, State.history, State.live_posts, State.msg, State.msgs, State.pending, State.taken, State.taken_as, board::fn; core/board_link: Again, BoardAsk, Cmd, Msg, Out, Session; core/shared: core::shared::fn |
| `core::transcript::lay::after` | 0.07 | 1 | 15 | agent: ToolInfo.place; core/shared: Item, Items.get, Items.running_run, ToolUse, ToolUse.info, ToolUse.kind, ToolUse.title, core::shared::chip_text::fn; core/transcript: Thread, Thread.busy, Thread.items, Thread.news, Thread.queue; session: State; text: Hue, Ink, Place, Row, text::ink::fn, text::markdown::wrap::fn |
| `core::docs::large::owner` | 0.07 | 2 | 29 | core/docs: Check, Edit, Failure, LargeCmd, News, Op, Out, Part, Row, Saved, Scan, Stamp, Told, Writing, core::docs::large::answer::fn, core::docs::large::editing::fn, core::docs::large::fn; core/shared: Latest, Latest.cancel, Latest.edit, Latest.is_waiting, Latest.resolve, Latest.start, Latest.value, Ticket; text: Kind, Line, Read, Read.bytes, Read.kind, Refused, Shape, Shape.budget, Windows |
| `core::app::sub` | 0.07 | 1 | 14 | core/agent: Agent.cli; core/board_link: BoardWatch; core/lsp: Wanted; core/root: App, App.agent, core::app::background::fn, core::app::board::fn, core::app::branch::fn, core::app::files::fn, core::app::lsp::fn, core::app::syntax_question::fn, core::app::tree::fn; docs: Look, Scan |
| `core::writes` | 0.07 | 1 | 14 | core/shared: AfterWrite, BaseHash; core/writes: Base, Cmd, Ends, Ends.end, Ends.none_out, Ends.send, Msg, News, Out, View; text: Shared, text::merge3::fn |
| `setup::doctor::fix` | 0.07 | 1 | 14 | agent: Cmd, Event; atomic: atomic::fn; docs: Issue, Structure, docs::delta::fn, docs::structure::check::fn, docs::structure::fn; setup: AgentEnv.untrusted, Out, Paths, Paths.agents_off, Paths.env, Paths.locks, Paths.root, UserConfig, setup::doctor::fn |
| `core::find::msg` | 0.08 | 1 | 13 | core/find: Cmd, FindItem; core/shared: Ticket; docs: FindRules, Note, Out; lsp: Symbol; setup: Sources; text: Kept, Typed |
| `core::app::forks::io` | 0.08 | 2 | 25 | board: board::ids::fn; core/agent: Agent.sides; core/chat_input: Msg; core/root: App, App.agent, App.cfg, App.fork_waits, App.now, Commands, Config.root, WaitMsg, WaitOut, Waiting, core::app::chat::fn, core::app::chat_keys::fn, core::app::cli::fn, core::app::forks::fn, core::app::info::fn, core::app::side_chat::fn, core::app::side_info::fn; core/shared: At.instant, Question; core/side_chats: Msg, Out, core::side_chats::fn, core::side_chats::names::fn |
| `board::tools` | 0.08 | 1 | 12 | board: Event, Journal, Journal.state, Journal.transact, Kind, Msg, Msg.kind, State, Status, board::events::fn, board::fn, board::ids::fn, board::tools_posts::fn |
| `core::library::msg` | 0.08 | 2 | 24 | core/shared: FileOp, Other, Place, Refusal, Ticket, Visible, Wrap; docs: Look, Note, Seen, StructureNow; text: Kept, Shared |
| `setup::doctor::project` | 0.08 | 1 | 12 | docs: docs::structure::fn; lsp: System; repo: repo::fn; setup: AgentEnv.problems, Asker, Out, Paths, Paths.env, Paths.locks, Paths.root, Place, UserConfig, setup::doctor::fn, setup::doctor::lsp::fn |
| `text::decor::chat` | 0.08 | 1 | 12 | text: Ask, Chunks, Decor, Lit, Mark, Rendered, Rendered.code, Rendered.lines, Rendered.starts, Row, text::decor::fn, text::markdown::fence::fn |
| `core::editor::reader` | 0.09 | 1 | 11 | core/editor: Flags, TextPlace, Texts, core::editor::reader::select::fn, core::editor::reader_place::fn; text: Dir, Range, SoftStop, SoftStop.step, text::boxtable::fn |
| `core::ui::conflict` | 0.09 | 1 | 11 | core/conflicts: Row, core::conflicts::view::fn; core/docs: Docs.conflicts_view; core/root: App, App.docs, App.screen, Ext.doc, Theme, Theme.add, Theme.del, Theme.dim, Theme.ext, Theme.fg, Theme.panel, core::app::conflict::fn, core::app::info::fn, core::ui::layers::fn, core::ui::overlay_keys::fn |
| `runtime::perform_board` | 0.09 | 1 | 11 | board: How, Journal; core/board_link: BoardAsk, Cmd, Msg; core/root: Cmd, Msg; runtime: runtime::guard::fn |
| `runtime::terminal::start` | 0.09 | 2 | 22 | atomic: atomic::lock::fn; core/library: News; core/music: Msg, Output; core/root: App, App.cfg, Cmd, Config.root, Msg; core/tips: Msg; core/version: Msg; runtime: Context, Executor, Hold, Screen, runtime::terminal::effects::fn, runtime::terminal::fn, runtime::terminal::modes::fn; setup: Syncer; telemetry: Telemetry |
| `runtime::tree_git_read` | 0.09 | 1 | 11 | core/base_pick: Found; docs: AtBase, BaseSaid, Rev, docs::tree::worktree::fn; repo: repo::fn; runtime: runtime::tree_git::fn, runtime::tree_git_base::fn, runtime::tree_git_submodule::fn; setup: setup::sync::git::fn |
| `text::editor` | 0.09 | 2 | 22 | text: DateFormat, DateFormat.format, DateKey, DatePick, DatePick.col, DatePick.date, DatePick.fmt, DatePick.row, History, History.at, History.document, History.fold, History.known, History.log, History.logged, History.logged_at, History.mark, History.open, History.renumber, History.spare, Known, Loglet, Loglet.clone, Loglet.external_next, Loglet.keep_external, Loglet.last, Loglet.record, Loglet.record_external, Loglet.redo, Loglet.replace_last, Loglet.undo, Mark, Mark.after, Mark.lines, Mark.same, Op, Shared, Shared.and_new_line, Shared.capacity, Shared.clone, Shared.len, Shared.place, Shared.split, Shared.trim_end, Since, Step, Step.after, Step.same, Touched, Touched.lines, Touched.steps, text::editor::date::fn, text::editor::fence::fn, text::editor::history::fn, text::editor::history::save::fn, text::editor::list::fn, text::editor::touched::fn, text::editor::wrap::fn, text::merge3::fn |
| `session::pty` | 0.10 | 2 | 21 | mcp: mcp::fn; session: Command, Hooks, Inbox, Recorder, Resume, Resume.id, Resume.prompt, Shared, Shared.lock, Stopped, Tell, Teller, Threads, Threads.alive, Threads.input, Threads.reaped, Threads.stop, session::codex_hooks::fn, session::hooks::fn, session::pty_io::fn, session::screen::fn, session::shells::fn, session::teller::fn; setup: setup::exe::fn |
| `core::agent::event` | 0.10 | 1 | 10 | agent: DiffView, Event; core/agent: Agent, Out; core/shared: Ask, At, Item; core/transcript: Msg |
| `core::app::write_rows` | 0.10 | 1 | 10 | core/docs: Docs.writer, Msg; core/editor: Msg, Pass; core/root: App, App.docs, Commands, core::app::files_apply::fn, core::app::fit::fn; text: text::editor::fn |
| `runtime::pointer` | 0.10 | 1 | 10 | core/pointer: Cmd, Msg; core/root: Msg, Pointed, Target, Under; text: Selection, Selection.chat, Selection.region |
| `runtime::tree_watch` | 0.10 | 2 | 20 | core/root: Msg; docs: Scan, Scan.clone, Scan.root, Scanned, Want, docs::tree::scan::fn; runtime: Backend, Walk, Walked, Walked.files, Walked.folder_of, Walked.folders, Walked.folders_of, Watching, Woke, runtime::sources::fn, runtime::tree_git::fn |
| `tea_demo::runtime::sources` | 0.10 | 1 | 10 | tea_demo: Event, Msg, Sub, Watch |
| `core::terms_io::terminals` | 0.11 | 2 | 19 | core/shared: Programs, Programs.handoff, Programs.home, Programs.shell, core::shared::fn; core/terms_io: Msg, Out, TermCmd, core::terms_io::choice::fn; session: Command, Fact, Message, News, News.ended, News.facts, News.finished, News.messages, Output, Snap, State, session::fn, session::shells::fn |
| `music::synth::piano` | 0.11 | 2 | 19 | music: Env, Env.active, Env.busy, Env.start, Env.tick, Osc, Osc.step, Rng, Svf, Svf.tick, Svf.tune, Voice, music::synth::dsp::fn |
| `text::markdown::split` | 0.11 | 2 | 19 | text: Cuts, DocAt, Fence, Finder, Finder.find, Logical, Mark, Rendered, Renderer, text::markdown::blocks::fn, text::markdown::code::fn, text::markdown::fn, text::markdown::starts::fn, text::markdown::table::fn, text::markdown::table_find::fn |
| `text::markdown::table` | 0.11 | 2 | 19 | text: Canvas, Canvas.every_line, Logical, Mark, Model, Model.bands, Model.parts, Parse, Part, Row, text::editor::fn, text::markdown::blocks::fn, text::markdown::fn, text::markdown::split::fn, text::markdown::table_find::fn |
| `core::editor::writer::pass` | 0.11 | 1 | 9 | core/editor: Document, Draft, Float, Mode, Reader, Say, Writer, Writer.document, Writer.draft, Writer.float, Writer.floats, Writer.held, Writer.held_hash, Writer.mode, Writer.say, Writer.view; text: Editor |
| `core::rekey::view` | 0.11 | 1 | 9 | core/rekey: Choice, FloatButton, KeyFloat, KeyFloat.choice, KeyFloat.first, KeyFloat.from_model, KeyFloat.message, KeyFloat.suggestions, KeyFloat.target, KeyTarget, KeyTarget.action, KeyTarget.key, KeyTarget.pane; keys: KeySeq, Keymap, keys::seq::fn |
| `core::ui::delta_pane` | 0.11 | 1 | 9 | core/docs: Docs.library_view, Docs.work, Docs.work_view; core/root: App, App.docs, App.focus, Frame, Frame.regions, Theme, Theme.acc, Theme.dim, Theme.fg, Theme.line, core::app::work::fn; core/shared: Focus; keys: Pane; text: Region |
| `keys::free` | 0.11 | 1 | 9 | keys: Key, Key.alt, Key.code, Key.ctrl, KeySeq, KeySeq.first, Keymap, Pane, keys::seq::fn |
| `runtime::copy_worker` | 0.11 | 1 | 9 | core/copies: Cmd; core/root: Cmd, Msg; runtime: runtime::guard::fn, runtime::perform::fn |
| `core::transcript` | 0.12 | 2 | 17 | agent: Attachment, Pick; core/shared: At, At.instant, Item, Outgoing, Outgoing.attach, Outgoing.command, Outgoing.n, Outgoing.question, Outgoing.reads, Outgoing.sent, Outgoing.text, ToolUse; core/transcript: Choice, Threads, core::transcript::cli::fn, core::transcript::life::fn, core::transcript::tools::fn; session: Message |
| `runtime::exit` | 0.12 | 2 | 17 | core/docs: Cmd, Docs.moves_waiting, Docs.texts_in_no_file, Docs.writes, Docs.writes_held_by_moves; core/root: App, App.docs, App.quit, Cmd, Msg, SafeCmd, core::app::cli::fn, core::app::info::fn, core::app::input::fn, core::app::step::fn; core/shared: FileOp; runtime: Executor, runtime::clock::fn, runtime::executor::fn, runtime::writer::fn |
| `core::app::chat_view::transcript` | 0.12 | 1 | 8 | core/root: Local, Places, Places.anchor, Places.press, Places.row, Shown; text: Dir, Range, SoftStop, SoftStop.step, text::boxtable::fn |
| `core::ui::caret` | 0.12 | 1 | 8 | core/docs: Docs.writer; core/editor: Pass; core/root: App, App.docs, core::app::info::fn, core::app::input::fn, core::ui::theme::fn; keys: Pane |
| `keys` | 0.12 | 2 | 16 | keys: Action, Action.name, Action.pane, Input, Key, Key.ctrl, Key.shift, KeySeq, Pane, Pane.name, PaneAct, keys::act::resolve::fn, keys::actions::fn, keys::seq::fn |
| `music::synth` | 0.12 | 1 | 8 | music: Band, Band.chime, Band.clear, Band.play, Band.tick, Beat, Beat.bar, Beat.step, Master, Master.clear, Master.playing, Master.set_playing, Master.silent, Master.tick, Rng, music::synth::band::fn |
| `runtime::find` | 0.12 | 1 | 8 | atomic: atomic::in_place::fn; docs: Ask, Hit; runtime: Compiled, runtime::find::read::fn; text: CodeKinds, CodeKinds.is_code |
| `setup::config::consent_save` | 0.12 | 1 | 8 | setup: Record, Record.fields, setup::config::agent_env::fn, setup::config::change::fn, setup::config::read::fn, setup::config::trust::fn, setup::config::trust_save::fn, setup::config::write::fn |
| `setup::sync::meet` | 0.12 | 1 | 8 | setup: Change, Landed, State, setup::sync::git::fn, setup::sync::land::fn, setup::sync::stage::fn |
| `setup::sync::stage` | 0.12 | 2 | 16 | atomic: atomic::fn, atomic::lock::fn; setup: Change, Change.new, Landed, State, setup::sync::conflict::fn, setup::sync::git::fn, setup::sync::killed::fn, setup::sync::land::fn, setup::sync::meet::fn, setup::sync::mirror::fn, setup::sync::pull::fn |
| `tea_demo::core::conflict_dialog::view` | 0.12 | 1 | 8 | tea_demo: Areas, Areas.error, Areas.frame, Areas.keep, Areas.take, Areas.text, Areas.veil, Choice, ConflictDialog, ConflictDialog.disk, ConflictDialog.phase, Disk, Msg, Phase, Ui, Ui.buffer |
| `text::decor::run` | 0.12 | 1 | 8 | text: Ask, Ask.doc, Ask.hashes, Ask.want, Decor, Filled, text::decor::fill::fn |
| `setup::config` | 0.13 | 3 | 23 | atomic: atomic::lock::fn; docs: FindConfig; keys: Keymap; lsp: Entry; setup: Consent, Kind, Notes, NotesRepo, Problem, Profile, Trust, setup::config::change::fn, setup::config::layers::fn, setup::config::models::fn, setup::config::paths::fn, setup::config::profile::fn, setup::config::read::fn, setup::config::settings_read::fn, setup::config::write::fn; text: Config |
| `core::editor::writer` | 0.14 | 3 | 22 | core/editor: Annotated, Annotated.annotations, Annotated.path, Annotated.ticket, Annotated.version, Asks, Asks.asked, Asks.latest, Change, Change.body, Change.path, Comments, Comments.path, Comments.version, Document, Float, Mode, Moved, Moved.keys, Pass, Reader, Reader.anchor, Reader.rekey, Reader.row, Reader.rows_moved, Reader.scroll, Reader.text_changed, Say, Seen; core/root: core::ui::memo::fn; core/shared: Latest.cancel, Latest.is_waiting, Latest.resolve, Latest.start, Ticket; text: Editor, Editor.anchor, Editor.as_own_document, Editor.col, Editor.date, Editor.dirty, Editor.lines, Editor.logged_again, Editor.row, Editor.trim_text_end, Editor.version, Editor.want_x, Kept |
| `core::app::cmd` | 0.14 | 6 | 42 | core/agent: Cmd; core/agent_log: Cmd; core/attention: SafeCmd; core/background: Cmd; core/base_pick: Cmd; core/chat_input: Cmd; core/codex_trust: Cmd; core/copies: Cmd; core/docs: Cmd, LargeCmd; core/fonts: Cmd, SafeCmd; core/link_open: Cmd; core/lsp: LspCmd; core/music: Cmd; core/pointer: Cmd; core/rekey: Cmd; core/root: App, App.state, Commands, OwnText, Setting, Task; core/shared: FileOp, Other, StepOutput, Ticket; core/syntax_ask: Cmd; core/tips: Cmd; docs: Source; setup: Sources, State.text; telemetry: Event; text: Highlight |
| `core::editor::read` | 0.14 | 1 | 7 | core/editor: Geometry, Out, Reader, TextPlace, Texts, Writer |
| `core::work::msg` | 0.14 | 2 | 14 | core/shared: Ticket; core/work: Base, Diffed; docs: AtBase, Rev; text: DeltaText, DiffAsk |
| `music::synth::drums` | 0.14 | 2 | 14 | music: Env, Env.active, Env.busy, Env.hit, Env.tick, Osc, Osc.set, Osc.step, Rng, Svf, Svf.clear, Svf.tick, Voice, music::synth::dsp::fn |
| `runtime::range_scan` | 0.14 | 2 | 14 | core/docs: Failure, Scan, Scan.index, Scan.stamp, Scan.sums, Stamp, Stamp.len; runtime: Sum, Sum.end, runtime::abort::fn, runtime::range_read::fn; text: LineIndex, LineIndex.block, LineIndex.bytes, LineIndex.push, LineIndex.shrink_to_fit |
| `setup::doctor::fonts` | 0.14 | 3 | 21 | keys: Pane; setup: Answers, Answers.drop_retry, Answers.forget, Answers.mark_retry, Answers.remember, Answers.said_no, Curl, Out, Outcome, Recipes, UserConfig, setup::answers::fn, setup::doctor::checks::fn, setup::doctor::fn, setup::doctor::off::fn, setup::fonts::catalog::fn, setup::fonts::fn, setup::fonts::recipe::fn |
| `setup::fonts::install` | 0.14 | 1 | 7 | setup: Font, Font.parts, Net, Origin, Part, Part.file, Part.origin, Part.sha256, Zip, setup::fonts::fn |
| `text::markdown::table_grid` | 0.14 | 1 | 7 | text: Cell, Model, Part, Source, text::markdown::blocks::fn, text::markdown::table_find::fn |
| `runtime::sources` | 0.15 | 6 | 41 | board: Beat, Journal, board::fn; core/background: Msg; core/board_link: BoardWatch, BoardWatch.dir, BoardWatch.posts, BoardWatch.repo, BoardWatch.sessions, Msg; core/library: Cmd, News; core/root: Cmd, Msg, Sub; core/status: Msg; core/tree: Cmd, News; docs: Look, Scan, Scanned, Seen; procs: procs::fn; runtime: Backend, FolderWatch, runtime::disk_look::fn, runtime::folder_watch::fn, runtime::guard::fn, runtime::syntax_watch::fn, runtime::tree_git::fn, runtime::tree_watch::fn |
| `setup::config::stack` | 0.15 | 2 | 13 | setup: Layered, Layered.env, Layered.off, Layered.problems, Off, Origin, Problem, Problem.error, Raw, Raw.all, Raw.at, Raw.torn, setup::config::parts::fn |
| `tea_demo::runtime` | 0.15 | 2 | 13 | tea_demo: Config, FolderWatch, Msg, SafeFile, Services, Telemetry, Writer, tea_demo::core::app::fn, tea_demo::runtime::input::fn, tea_demo::runtime::keys::fn, tea_demo::runtime::run_loop::fn |
| `core::chat_input::pane` | 0.16 | 5 | 32 | agent: Attachment, Command; core/chat_input: Cmd, Composer, EditMsg, EditOut, Msg, News, Out, core::chat_input::fn, core::chat_input::window::fn; core/shared: At, At.instant, Chip, Ticket, core::shared::fn; setup: InputDraft |
| `core::link` | 0.16 | 3 | 19 | agent: Api, Attachment, Cmd; core/link: Cmd, Find, News, Question, View; setup: Kind |
| `tea_demo::runtime::run_loop` | 0.16 | 4 | 25 | tea_demo: Cmd, Cycle, Disk, Event, Executor, Executor.board, Executor.is_writing, Executor.save, Executor.status, Executor.store, HitMap, HitMap.click, Input, Model, Msg, Saver, Saver.done, Saver.hurry, Saver.is_idle, Saver.note, Saver.start, Saver.wake, Screen, Sources, Sources.sync, Telemetry, Watch, tea_demo::core::app::fn, tea_demo::core::app::save::fn |
| `agent::tool_events` | 0.17 | 1 | 6 | agent: Event, ToolInfo, ToolState, agent::acp::fn |
| `core::pointer` | 0.17 | 2 | 12 | core/pointer: Cmd, Context, Context.note, Context.transcript, Msg, Out; text: Region, Selection |
| `core::transcript::thread` | 0.17 | 1 | 6 | core/shared: Ask, Item, Items, Items.change_last, Items.last_question, Items.push, Outgoing; core/transcript: Laid, Laid.fit, Laid.follow, Laid.settle |
| `core::ui::read_window` | 0.17 | 2 | 12 | core/root: Theme, core::app::cursor_map::fn, core::ui::ink::fn; text: BlockState, BlockView, BlockView.above, BlockView.code, BlockView.line, BlockView.row, BlockView.rows, BlockView.src, BlockView.starts, BlockView.state, BlockView.text, Decor, Decor.is_empty, Kept, Lit |
| `core::ui::tree_rows` | 0.17 | 1 | 6 | core/root: Frame, Frame.tree_moves, Frame.tree_rows, Theme, Theme.dim, Theme.fg, Theme.sel, core::ui::theme::fn; docs: Kind, Row, Row.depth, Row.kind, Row.name, Row.rel, Row.section |
| `setup::config::move_old` | 0.17 | 2 | 12 | atomic: atomic::lock::fn; setup: Block, Line, setup::config::change::fn, setup::config::cut::fn, setup::config::layers::fn, setup::config::paths::fn, setup::config::read::fn, setup::config::scan::fn, setup::config::settings_read::fn |
| `setup::doctor::codex_hooks` | 0.17 | 1 | 6 | setup: Answers, Out, setup::answers::fn, setup::codex_trust::fn, setup::doctor::fn |
| `core::app::shown` | 0.17 | 4 | 23 | core/root: Rows, core::app::cursor_map::fn; core/shared: At, Item, Items; core/transcript: ItemInks, ItemInks.rows, Laid, RowPlace, core::transcript::lay::after::fn, core::transcript::lay::fn, core::transcript::lay::steps::fn; keys: Keymap, Pane; text: Ask, Decor, Row, text::markdown::fn |
| `setup::config::layers` | 0.17 | 4 | 23 | atomic: atomic::lock::fn; setup: Origin, Problem, Sources, Sources.profile, Sources.repo, Use, UserConfig, UserConfig.profiles, setup::config::change::fn, setup::config::move_old::fn, setup::config::parts::fn, setup::config::read::fn, setup::config::repo_file::fn, setup::config::settings_read::fn, setup::config::stack::fn |
| `core::work` | 0.18 | 3 | 17 | core/shared: Latest, Latest.cancel, Latest.resolve, Latest.start, Latest.value, Ticket; core/work: Base, Base.commit, Base.next, Cmd, Msg, News, Out, View, core::work::label::fn, core::work::msg::fn; docs: AtBase, BaseSaid; text: Row, text::markdown::fn |
| `runtime::agent_gate` | 0.18 | 2 | 11 | agent: Cmd; core/agent: Cmd; core/link: Cmd; core/root: Cmd; runtime: Writer |
| `tea_demo::core::app::save` | 0.18 | 2 | 11 | tea_demo: Board.snapshot, FileText, Hash, Model, Model.board, Model.store, Msg, Snapshot, Snapshot.text, Store.pending |
| `text::markdown` | 0.18 | 4 | 22 | core/root: Theme, core::ui::ink::fn; text: Hue, Ink, Kind, Logical, Logical.mark, Logical.text, Logical.verbatim, Parse, Row, Tone, text::editor::fn, text::ink::fn, text::markdown::blocks::fn, text::markdown::inline::fn, text::markdown::split::fn, text::markdown::wrap::fn |
| `tea_demo::core::board` | 0.19 | 5 | 27 | tea_demo: Hue, Latest, Latest.edit, Latest.is_waiting, Latest.resolve, Latest.start, Latest.value, Msg, Out, Rng, Saved, Saved.seed, Saved.tiles, Seed, Sides, Sides.height, Sides.width, Snapshot, Ticket, Tile, TileId, tea_demo::core::sizes::fn |
| `lsp::conn` | 0.19 | 4 | 21 | lsp: Answer, Cmd, Disk, Disk.answer, Disk.request, Encoding, Event, Incoming, Kind, Legend, Queue, Queue.close, Queue.push, Queue.remove, What, Works, Works.apply, lsp::answers::fn, lsp::messages::fn, lsp::position::fn, lsp::symbols::fn, lsp::tokens::fn, lsp::wire::fn |
| `core::base_pick::window` | 0.20 | 1 | 5 | core/base_pick: Cmd, Label, Label.dir, Label.root, Out; text: Field, Field.set, Field.text |
| `core::board_link::msg` | 0.20 | 1 | 5 | board: Line, Msg; core/board_link: Again, Cmd |
| `core::find::cmd` | 0.20 | 1 | 5 | core/shared: Ticket; docs: Ask, DirAsk; setup: Sources |
| `core::rekey::msg` | 0.20 | 2 | 10 | agent: Api; core/rekey: FloatButton, KeyTarget; keys: KeySeq, Keymap |
| `core::transcript::ask` | 0.20 | 1 | 5 | core/shared: Ask, Ask.at, Ask.cursor, Ask.done, Ask.picks, Ask.questions, Ask.request, Item; core/transcript: Out, Threads |
| `core::tree::view` | 0.20 | 1 | 5 | docs: Row, Scan, View; text: Field |
| `core::ui::write::write_window` | 0.20 | 4 | 20 | text: BlockState, BlockView, BlockView.line, BlockView.line_rows, BlockView.lines, BlockView.row, BlockView.starts, BlockView.state, Decor, Decor.is_empty, Hue, Ink, Kept, Kept.block_of_word, Kept.view, Lit, Live, Live.block, Live.line, Live.row, Live.rows, Live.words, Live.words_before, Rendered.lines, Rendered.words, Row, Row.text |
| `core::writes::msg` | 0.20 | 2 | 10 | core/shared: AfterWrite, BaseHash; core/writes: Base; text: Shared |
| `runtime::board_worker` | 0.20 | 1 | 5 | core/board_link: Cmd; core/root: Msg; runtime: Cursor |
| `runtime::lsp_client` | 0.20 | 1 | 5 | lsp: Cmd, Event, Start, lsp::session::fn |
| `runtime::uncovered` | 0.20 | 1 | 5 | docs: docs::disk::fn, docs::tree::scan::fn; repo: repo::fn; text: text::highlight::fn |
| `runtime::writer` | 0.20 | 3 | 15 | core/docs: Cmd, News; core/root: Cmd, Msg; core/writes: Cmd, News |
| `session::pty_io` | 0.20 | 1 | 5 | session: Change, Shared, Tell, Teller |
| `session::teller` | 0.20 | 3 | 15 | session: Change, Inbox, Look, Message, Output, Shared, Stamp, State, Watch, Watch.look, Watch.printed, session::hooks::fn |
| `session::transcript` | 0.20 | 1 | 5 | session: Message, Stamp, Stamp.changed, session::messages::fn |
| `setup::config::agent_env` | 0.20 | 2 | 10 | repo: Limits, repo::fn; setup: RepoFile, Sources, UserConfig, UserConfig.profile_dirs, UserConfig.profiles, UserConfig.system_ca, setup::config::envrc::fn, setup::config::layers::fn, setup::config::trust::fn |
| `setup::config::parts` | 0.20 | 2 | 10 | docs: docs::find_rules::fn; lsp: lsp::entry::fn; setup: Problem, Raw, UserConfig, setup::config::repo_file::fn |
| `setup::doctor` | 0.20 | 2 | 10 | setup: AgentEnv, AgentEnv.vars, Answers, Kind, UserConfig, UserConfig.system_ca, setup::config::agent_env::fn, setup::config::profile::fn, setup::doctor::upgrade::fn |
| `setup::doctor::lsp` | 0.20 | 3 | 15 | lsp: Choice, Language, Language.command, Language.install, Language.name, Programs, Server, lsp::detect::fn, lsp::entry::fn; setup: AgentEnv.sources, AgentEnv.untrusted, Out, Paths, Paths.env, Paths.locks, Paths.root |
| `setup::sync::git` | 0.20 | 1 | 5 | atomic: atomic::lock::fn; setup: setup::sync::conflict::fn, setup::sync::killed::fn, setup::sync::pull::fn |
| `tea_demo::runtime::safe_file` | 0.20 | 2 | 10 | tea_demo: Disk, FileText, Hash, Stored, Taken, Written |
| `text::decor::text` | 0.20 | 1 | 5 | core/root: core::ui::memo::fn; text: Mark, text::decor::fn |
| `text::markdown::inline` | 0.20 | 1 | 5 | text: Hue, Ink, text::ink::fn, text::markdown::fn |
| `text::markdown::kept::view` | 0.20 | 1 | 5 | text: Annotation, Mark, Parse, Row |
| `docs::tree` | 0.21 | 5 | 24 | core/base_pick: Found; docs: Change, ChangeKind, Changes, Changes.bases, Changes.error, Changes.fresh, Changes.kinds, Changes.known, Changes.own, Changes.shown, Entry, Entry.paths, Inputs, Listing, Listing.bare, Listing.dirs, Listing.dirs_mut, Listing.files, Listing.files_mut, Listing.full, Listing.lower, Listing.make, Listing.rev, Listing.set, Listing.set_made, Need, Node, Opened, Opened.clear, Opened.contains, Opened.extend, Opened.insert, Opened.remove, Opened.rev, Scan, Scanned, Scanned.scan, Structure, Want, docs::structure::fn, docs::tree::changes::fn, docs::tree::fold::fn, docs::tree::sections::fn; text: Field |
| `core::docs::large::registry` | 0.21 | 4 | 19 | core/docs: Edit, Large, Large.path, Move, News, Out, Row, View, Writing; text: Shape |
| `session` | 0.21 | 4 | 19 | core/shared: core::shared::fn; session: Change, Cli, Fact, News, Seen, Snap, Stopped, Tell, session::keys::fn, session::shells::fn, session::stops::fn; text: text::shell::fn |
| `music::synth::band` | 0.21 | 3 | 14 | music: Bass, Chime, Hit, Kick, Piano, Pool, Pool.clear, Pool.play, Pool.tick, Rng, Room, Room.clear, Room.tick, Vinyl, Vinyl.clear, Vinyl.tick, music::synth::dsp::fn |
| `core::library::peek` | 0.22 | 2 | 9 | core/shared: Latest, Latest.cancel, Latest.edit, Latest.resolve, Latest.start, Latest.value, Other, Ticket; docs: Note |
| `core::shared` | 0.22 | 2 | 9 | agent: Attachment, Pick, Question, ToolInfo, ToolState; session: Command |
| `runtime::syntax_load` | 0.22 | 2 | 9 | runtime: runtime::syntax_watch::fn; setup: setup::config::paths::fn; text: Config, Engine, Syntaxes, Syntaxes.install, text::syntaxes::fn |
| `runtime::terminal::frame` | 0.22 | 6 | 27 | core/root: App, App.screen, Msg, core::app::count::fn, core::app::fit::fn; runtime: Bytes, Executor, Hold, Mouse, Restore, Writer, Writer.bytes, Writer.finish_within, Writer.show, Written, Written.number, Written.shows, Written.took, runtime::budget::fn, runtime::clock::fn, runtime::digest::fn, runtime::terminal::fn, runtime::terminal::modes::fn |
| `setup::config::trust` | 0.22 | 4 | 18 | setup: AgentEnv, Origin, RepoFile, Sources, Use, UserConfig, UserConfig.repo_consents, UserConfig.trusted_dirs, setup::config::agent_env::fn, setup::config::consent_ask::fn, setup::config::envrc::fn, setup::config::layers::fn, setup::config::paths::fn, setup::config::repo_file::fn, setup::config::settings_read::fn, setup::config::trust_save::fn |
| `setup::config::write` | 0.22 | 2 | 9 | setup: Block, UserConfig, setup::config::read::fn, setup::config::scan::fn, setup::config::sizes::fn |
| `tea_demo::core::app` | 0.24 | 6 | 25 | tea_demo: Board, Cmd, ConflictDialog, Keymap, Msg, StatusBar, Store, Store.subscriptions, Sub, tea_demo::core::app::keys::fn, tea_demo::core::app::links::fn |
| `board::watch` | 0.25 | 2 | 8 | board: How, Journal, Journal.alive, Journal.claim, Journal.now, Journal.state, Kind, Msg, State, board::ids::fn |
| `core::app::chat_view::settle` | 0.25 | 1 | 4 | core/root: Out, Places; core/transcript: RowPlace |
| `core::app::target` | 0.25 | 3 | 12 | core/codex_trust: Answer; core/rekey: FloatButton, KeyTarget; core/root: Overlay; core/shared: Focus; core/watch_limit: Answer; docs: View; text: Region |
| `core::chat_input::window` | 0.25 | 2 | 8 | core/chat_input: ChipMove, Composer, Msg; core/shared: Ticket; docs: Opened |
| `core::editor` | 0.25 | 6 | 24 | core/editor: Annotated, Change, Comments, Float, Mode, Say, Writer, core::editor::edits::fn; core/shared: At, At.instant, At.local; text: DateFormat, DateKey, Editor, Kept, Loglet, Shared, text::edit::fn |
| `core::transcript::frozen` | 0.25 | 1 | 4 | core/shared: Items, Items.clone; core/transcript: Laid, Laid.next_cycle, Laid.settle, Thread, Thread.items |
| `core::ui::status_keys` | 0.25 | 3 | 12 | core/root: App, App.keys, App.overlays, Frame, Frame.over_limit, Overlay, Overlays.has, Theme, Theme.acc, Theme.acc2, core::app::info::fn, core::ui::status_seq::fn; keys: Keymap.first, Keymap.key, Pane |
| `keys::seq` | 0.25 | 1 | 4 | keys: Key, Pane |
| `runtime::tree_git_submodule` | 0.25 | 1 | 4 | docs: Change; runtime: runtime::tree_git::fn; setup: setup::sync::git::fn |
| `runtime::tree_watching` | 0.25 | 2 | 8 | core/root: Msg; core/status: Msg; core/watch_limit: Msg; runtime: Backend, Backend.limit, Backend.start, Heard, Refused |
| `session::facts` | 0.25 | 1 | 4 | session: Message, Output, State |
| `setup::answers` | 0.25 | 1 | 4 | atomic: atomic::fn, atomic::lock::fn; setup: setup::config::paths::fn |
| `setup::config::notes` | 0.25 | 1 | 4 | setup: Location, setup::sync::fn |
| `setup::sync::syncer` | 0.25 | 3 | 12 | atomic: atomic::lock::fn; setup: State, SyncLock, setup::sync::conflict::fn, setup::sync::git::fn, setup::sync::lock::fn, setup::sync::stage::fn |
| `text::decor::delta` | 0.25 | 1 | 4 | text: Ink, Row |
| `text::markdown::blocks` | 0.25 | 1 | 4 | text: Finder, Mark |
| `core::rekey` | 0.26 | 7 | 27 | agent: Api; core/rekey: Cmd, KeysNow, Look, Look.acc2, Look.panel, Msg, Out, Shown, core::rekey::hints::fn, core::rekey::view::fn; keys: Clash, Key, KeySeq, Keymap, Keymap.legacy, Pane, keys::free::fn; setup: Names |
| `core::tree` | 0.26 | 6 | 23 | core/tree: Change, Msg, Out, View, core::tree::scan::fn; docs: ChangeKind, Kind, Row, Scan, Scanned, StructureNow, StructureNow.structure, Tree, Tree.base_name, Tree.base_names, Tree.base_of, Tree.can_show, Tree.change, Tree.changes, Tree.changes_dir, Tree.collapse_all, Tree.deleted, Tree.error, Tree.expand_all, Tree.files, Tree.filter_label, Tree.find, Tree.find_regex, Tree.hint_until, Tree.main_checkout, Tree.moved_here, Tree.next_view, Tree.notes, Tree.notes_view, Tree.own_moves, Tree.project_head, Tree.reveal, Tree.root, Tree.rows, Tree.said_of_selected, Tree.scan, Tree.scan_in, Tree.scanned, Tree.scanning, Tree.scroll, Tree.sel, Tree.set_base, Tree.set_own_moves, Tree.settle, Tree.shown_base, Tree.stale, Tree.structure, Tree.toggle, Tree.view, Tree.views, Tree.walking, Tree.watched, Tree.worktree, View, View.is_worktree, View.name; text: Field, Typed |
| `text::decor` | 0.26 | 5 | 19 | core/root: core::ui::memo::fn; text: Carry, Chunks, Chunks.hashes, Chunks.lines, Diff, Highlight, Kept, Lru, Lru.contains, Lru.get, Lru.is_empty, Lru.put, Lru.touch, Mark, Runner, text::decor::comments::fn, text::decor::delta::fn, text::decor::last::fn, text::decor::text::fn |
| `board::journal` | 0.27 | 4 | 15 | atomic: atomic::fn; board: Beat, Beat.pid, Event, How, Line, State, board::compact::fn, board::events::fn, board::fn |
| `core::docs::large::draft` | 0.27 | 4 | 15 | core/conflicts: Version, Versions; core/docs: Scan, Scan.index, Scan.stamp, Scan.sums, Stamp, Stamp.len; core/shared: BaseHash; text: Edits, Edits.memory, LineIndex.block, LineIndex.lines |
| `core::nav` | 0.27 | 7 | 26 | core/nav: Comments, Hover, Hover.shown, Mark, Msg, Occ, Occ.marks, Out, Shown, Spot; lsp: CallItem, Kind |
| `core::jobs` | 0.27 | 6 | 22 | core/meta: Metadata, Msg, Out; core/recaps: Cmd, Msg, News, Out, Recaps, Recaps.reads; core/reviews: Msg, Out, Reviews; core/root: RecapJob; core/shared: RecapInput |
| `core::logs` | 0.27 | 3 | 11 | text: DocLog, Loglet, Loglets, Shared, SharedLog |
| `core::transcript::laid` | 0.27 | 3 | 11 | core/shared: Items; core/transcript: ItemInks, Memory, Memory.emptied, Memory.gone, Memory.held, Memory.live, Memory.recent, Memory.tick, Use, core::transcript::laid::follow::fn, core::transcript::laid::memory::fn, core::transcript::lay::fn |
| `core::editor::geometry` | 0.28 | 5 | 18 | core/editor: Column, Comments, Comments.lines, Comments.rows, Comments.version, Moved, core::editor::geometry::make::fn; core/root: core::ui::memo::fn; text: Annotation, Editor, Kept, Kept.anchor_rows, Kept.annotate, Kept.comment, Kept.live, Kept.remade, Kept.renders, Kept.reserve, Live, Mark, text::code::fn |
| `runtime::lane` | 0.28 | 5 | 18 | core/agent: Cmd; core/chat_input: Cmd; core/docs: Cmd; core/library: Cmd; core/rekey: Cmd; core/root: Cmd, Own, SafeCmd; core/tree: Cmd; runtime: runtime::writer::fn |
| `agent::fork` | 0.29 | 2 | 7 | agent: Cmd, Event, Shared, Shared.forks, Shared.keys, Shared.read_only, agent::sessions::fn; mcp: mcp::fn |
| `core::app::steps::model` | 0.29 | 2 | 7 | core/root: View; core/shared: Latest, Latest.cancel, Latest.edit, Latest.resolve, Latest.start, Latest.value, Ticket |
| `core::docs::moves` | 0.29 | 2 | 7 | core/docs: Docs, Out; core/library: Out; core/shared: At; core/writes: Msg |
| `core::tabs::history` | 0.29 | 2 | 7 | core/shared: core::shared::renamed::fn; core/tabs: History, History.at, History.places, Visit; setup: LastDoc |
| `tea_demo::runtime::disk` | 0.29 | 2 | 7 | tea_demo: FileText, Hash, Stored |
| `runtime::find::worker` | 0.29 | 9 | 31 | docs: Ask, DirAsk, FindRules, Out, docs::grep::fn; runtime: Kinds, Ordered, Pager, TextFiles, TextFiles.code, TextFiles.included, runtime::find::fn, runtime::syntax_load::fn; setup: Sources, setup::config::layers::fn; text: CodeKinds, CodeKinds.clone |
| `core::side_chats` | 0.29 | 5 | 17 | board: board::ids::fn; core/shared: Outgoing, core::shared::fn; core/side_chats: Cmd, ForkEdit, Told, core::side_chats::forks::fn, core::side_chats::names::fn |
| `core::app::chat_view::frozen` | 0.30 | 3 | 10 | core/root: Shown; core/shared: At; core/transcript: Frozen, Frozen.items, Frozen.laid, Msg, Thread; text: Row |
| `core::ui::chat_plan` | 0.30 | 3 | 10 | core/agent: Agent.cli, Agent.view; core/root: App, App.agent, App.focus, core::app::info::fn, core::ui::background::fn, core::ui::chat_buttons::fn, core::ui::side_tabs::fn; core/shared: Focus |
| `lsp::session` | 0.30 | 6 | 20 | lsp: Cmd, Conn, Conn.bad, Conn.encoding, Conn.legend, Encoding, End, Event, Incoming, Legend, Limits.initialize, Limits.stop, Queue, Start, Start.command, Start.language, Start.limits, Start.options, Start.root, lsp::messages::fn, lsp::wire::fn; procs: procs::fn |
| `tea_demo::core::app::layout` | 0.30 | 3 | 10 | tea_demo: Areas, Model, Model.overlays, Model.size, Overlay, tea_demo::core::board::layout::fn, tea_demo::core::conflict_dialog::layout::fn, tea_demo::core::sizes::fn |
| `text::decor::fill` | 0.30 | 3 | 10 | core/root: core::ui::memo::fn; text: Ask, Ask.every, Ask.lang, Ask.want, Carry, Decor, text::decor::fn, text::highlight::fn, text::syntaxes::fn |
| `agent::api::ask` | 0.33 | 2 | 6 | agent: Api, Image, agent::api::cli::fn, agent::api::fn |
| `agent::settings` | 0.33 | 2 | 6 | agent: Command, Event, Shared, agent::model::fn |
| `atomic::lock` | 0.33 | 2 | 6 | atomic: Locked, atomic::fn, atomic::in_place::fn; setup: setup::config::paths::fn |
| `core::app::held::model` | 0.33 | 3 | 9 | core/root: Msg; core/shared: At |
| `core::app::overlays` | 0.33 | 7 | 21 | core/agent: Agent.view; core/base_pick: BasePick.window; core/codex_trust: CodexTrust.asking, CodexTrust.asking_recipe; core/docs: Docs.conflicts_view, Docs.library_view, Docs.work_view, Docs.writer; core/picker: ThemePicker.open; core/root: App, App.agent, App.base_pick, App.docs, App.focus, App.machine, App.overlays, App.picker, App.state, App.syntaxes, App.tips, App.watch_limit, Facts.codex, core::app::info::fn; core/shared: Focus; core/side: Side; core/syntax_ask: SyntaxAsk.asking; core/tips: Tips.open; core/watch_limit: WatchLimit.asking; setup: State.tree |
| `core::chat_input` | 0.33 | 2 | 6 | core/chat_input: Composer; core/shared: At; setup: Sent; text: DateFormat |
| `core::editor::geometry::column` | 0.33 | 1 | 3 | core/editor: Flags, Texts |
| `core::find::list` | 0.33 | 4 | 12 | core/find: Find, Find.blank, Find.meta_of, Find.modes_of, Find.path_matches, Find.rules, Find.searched, Find.shown, Find.text_matches, FindItem, FindMode, Msg, core::find::list::dir::fn; docs: Order, docs::find_member::fn |
| `core::help` | 0.33 | 1 | 3 | keys: Pane |
| `core::library::prompt` | 0.33 | 1 | 3 | text: Field |
| `core::pointer::msg` | 0.33 | 2 | 6 | core/shared: Focus; text: Selection |
| `core::shared::base_hash` | 0.33 | 1 | 3 | docs: docs::notes::sums::fn; text: Shared |
| `core::shared::items` | 0.33 | 2 | 6 | core/shared: Facts, Index, Index.agents, Index.asked, Index.command_before, Index.fronted, Index.inserted, Index.mark, Index.marked, Index.moved, Index.open, Index.question, Index.set, Index.size, Index.stepping, Index.tool, Index.user, Item, core::shared::items::index::fn |
| `core::terms_io::choice` | 0.33 | 1 | 3 | core/shared: core::shared::fn; core/terms_io: TermCmd |
| `docs::disk` | 0.33 | 5 | 15 | atomic: atomic::in_place::fn, atomic::lock::fn; docs: Rev, Structure, docs::structure::fn, docs::tree::worktree::fn; setup: Problem, setup::doctor::fix::fn, setup::state::fn |
| `lsp::answers` | 0.33 | 1 | 3 | lsp: Encoding, lsp::position::fn |
| `runtime::find::read` | 0.33 | 4 | 12 | docs: Ask, Hit, docs::grep::fn; runtime: runtime::find::file::fn, runtime::find::fn |
| `runtime::write_locked` | 0.33 | 1 | 3 | atomic: Locked, Step |
| `setup::config::trust_save` | 0.33 | 2 | 6 | setup: Trust, setup::config::change::fn, setup::config::read::fn, setup::config::write::fn |
| `core::tabs` | 0.35 | 8 | 23 | core/shared: Ticket, core::shared::renamed::fn; core/tabs: Classes, Facts, Files, History, History.moved, History.rename, History.saved, History.step, Msg, Saved, Saved.active, Saved.clock, Saved.docs, Saved.history, Saved.used, Went; setup: LastDoc, LastDoc.path |
| `core::base_pick` | 0.35 | 6 | 17 | core/base_pick: Answer, Cmd, Found, Stage, Window, Window.field; core/shared: Latest, Latest.resolve, Latest.start; text: Field.key, Typed |
| `tea_demo::core::store` | 0.37 | 7 | 19 | tea_demo: FileText, FileText.hash, FileText.text, Hash, Latest, Latest.resolve, Latest.start, Latest.value, Stored, Ticket, tea_demo::core::store::update::fn |
| `core::key_seq` | 0.38 | 6 | 16 | keys: Key, Keymap, Pane |
| `music` | 0.38 | 3 | 8 | music: Synth, Teller, music::output::fn |
| `tea_demo::core::status_bar::view` | 0.38 | 3 | 8 | tea_demo: Msg, Notice, Seed, StatusBar, Ui, Ui.buffer |
| `telemetry` | 0.38 | 3 | 8 | keys: Pane; setup: setup::config::paths::fn; telemetry: Roll, Writer, telemetry::log::fn |
| `text::markdown::doc_comment::md` | 0.38 | 3 | 8 | text: Finder, Mark, text::markdown::blocks::fn, text::markdown::doc_comment::fn, text::markdown::fence::fn |
| `text::markdown::fence` | 0.38 | 3 | 8 | core/root: core::ui::memo::fn; text: Carry, text::highlight::fn, text::markdown::code::fn, text::markdown::table_find::fn |
| `runtime::find::pages` | 0.38 | 10 | 26 | docs: Ask, Ask.text, FindRules, Hit, PathQuery, docs::find_member::fn, docs::grep::fn, docs::tree::scan::fn; runtime: Compiled, TextFiles, TextFiles.code, runtime::find::fn, runtime::find::read::fn |
| `core::docs::large::write` | 0.40 | 4 | 10 | core/docs: Draft, Draft.clone, Draft.edits, Draft.edits_mut, Draft.is_over, Draft.memory, Scan, Told, Written; core/shared: Latest, Latest.resolve, Latest.start, Ticket |
| `core::lsp::msgs` | 0.40 | 6 | 15 | core/lsp: Run, Want; lsp: Answer, Choice, Kind, Language, Listed |
| `core::ui::tree_head` | 0.40 | 2 | 5 | core/root: Frame, Frame.find_regex, Frame.tree_base, Theme, Theme.acc, Theme.acc2, Theme.bg, Theme.dim, core::ui::find_query::fn |
| `lsp::client` | 0.40 | 4 | 10 | lsp: CallItem, Encoding, Occurrence, Place, Progress, Symbol |
| `runtime::terminal::panic` | 0.40 | 2 | 5 | runtime: Shared, runtime::terminal::modes::fn |
| `text::markdown::change` | 0.40 | 2 | 5 | core/root: Fast; text: Mark |
| `text::markdown::wrap` | 0.40 | 2 | 5 | text: Ink, Row, text::ink::fn |
| `core::ui::screen` | 0.41 | 9 | 22 | core/agent: Agent.cli, Agent.hold; core/docs: Docs.writer; core/editor: Pass; core/root: App, App.agent, App.docs, App.screen, Layer, Overlay, core::ui::float::fn, core::ui::layers::fn, core::ui::layout::fn; core/shared: Focus; core/side: Side |
| `atomic::in_place` | 0.43 | 3 | 7 | atomic: atomic::fn, atomic::lock::fn |
| `core::link::cmd` | 0.43 | 3 | 7 | agent: Api, Cmd; setup: Kind |
| `docs::grep` | 0.43 | 3 | 7 | docs: FindRules, PathQuery, docs::search::fn; text: CodeKinds |
| `setup::sync::land` | 0.43 | 3 | 7 | atomic: Locked, atomic::fn, atomic::in_place::fn; setup: setup::sync::git::fn |
| `tea_demo::core::board::saved` | 0.43 | 6 | 14 | tea_demo: Hue, Seed, Tile, TileId, tea_demo::core::board::fn |
| `core::lsp` | 0.43 | 16 | 37 | core/lsp: Held, LspCmd, Msg, News, Other, Out, Seen, Seen.active, Seen.allowed, Seen.held, Seen.now, Seen.root, Shows, View, Why, core::lsp::life::fn, core::lsp::shows::fn, core::lsp::sync::fn; core/shared: Latest; lsp: Answer, Cmd, Kind, Language, Limits, lsp::entry::fn |
| `core::find::view` | 0.44 | 4 | 9 | core/find: FindMode; docs: Note; lsp: Symbol; text: Field, Kept |
| `docs::notes` | 0.44 | 4 | 9 | atomic: atomic::lock::fn; docs: TextHash, TextHash.clone, docs::notes::sums::fn; repo: repo::fn; text: Shared, Shared.clone, Shared.contains, Shared.split_whitespace |
| `runtime::abort` | 0.44 | 4 | 9 | core/root: Cmd, Msg, Task; core/shared: Ticket |
| `session::watch` | 0.45 | 5 | 11 | session: Message, Output, State |
| `text::ink` | 0.47 | 8 | 17 | core/root: Theme, Theme.acc, Theme.acc2, Theme.add, Theme.bg, Theme.del, Theme.dim, Theme.fg, Theme.line, Theme.panel, Theme.sel, core::ui::theme::fn; docs: docs::delta::fn; text: Kind, text::markdown::table::fn |
| `agent::api` | 0.50 | 2 | 4 | agent: agent::api::cli::fn; setup: Kind |
| `board::state_posts` | 0.50 | 2 | 4 | board: Post, board::fn |
| `core::app::tab::model` | 0.50 | 2 | 4 | keys: Pane |
| `core::conflicts::explain` | 0.50 | 1 | 2 | agent: Api |
| `core::conflicts::text` | 0.50 | 2 | 4 | core/conflicts: Version, Waiting, Waiting.after_choice, Waiting.apart, Waiting.changed, Waiting.lost, Waiting.ours, Waiting.versions |
| `core::conflicts::view` | 0.50 | 1 | 2 | core/conflicts: Row |
| `core::docs::field` | 0.50 | 1 | 2 | core/library: Msg |
| `core::docs::large::view` | 0.50 | 1 | 2 | core/editor: core::editor::reader::fn |
| `core::find::symbols` | 0.50 | 2 | 4 | lsp: Symbol |
| `core::lsp::shows` | 0.50 | 1 | 2 | lsp: Language, Language.command |
| `core::shared::wrap` | 0.50 | 1 | 2 | text: text::code::fn |
| `core::tabs::saved` | 0.50 | 2 | 4 | setup: LastDoc |
| `core::ui::thread_chips` | 0.50 | 1 | 2 | core/shared: core::shared::fn |
| `docs::delta` | 0.50 | 5 | 10 | text: Hue, Ink, Row, text::ink::fn, text::markdown::wrap::fn |
| `docs::structure::check` | 0.50 | 3 | 6 | docs: Structure, Structure.entries, docs::structure::fn |
| `docs::tree::worktree` | 0.50 | 1 | 2 | repo: repo::fn |
| `lsp::entry` | 0.50 | 2 | 4 | lsp: Listed, lsp::choice::fn |
| `lsp::tokens` | 0.50 | 2 | 4 | lsp: Encoding, lsp::position::fn |
| `main::args` | 0.50 | 1 | 2 | setup: setup::config::paths::fn |
| `procs` | 0.50 | 2 | 4 | procs: procs::linux::fn, procs::macos::fn |
| `setup::config::profile` | 0.50 | 4 | 8 | session: Command; setup: Source, setup::config::fn, setup::config::paths::fn |
| `setup::config::read` | 0.50 | 8 | 16 | setup: Lists, Origin, Path, UserConfig, setup::config::merge::fn, setup::config::parts::fn, setup::config::scan::fn, setup::config::sizes::fn |
| `setup::config::repo_file` | 0.50 | 6 | 12 | setup: Problem, Raw, Raw.all, Raw.at, Raw.problems, Raw.torn, setup::config::agent_env::fn, setup::config::read::fn, setup::config::settings_read::fn, setup::config::trust::fn |
| `setup::config::settings_read` | 0.50 | 1 | 2 | atomic: atomic::lock::fn |
| `setup::sync` | 0.50 | 1 | 2 | atomic: atomic::fn |
| `setup::sync::lock` | 0.50 | 1 | 2 | setup: setup::config::paths::fn |
| `text::code_kinds` | 0.50 | 1 | 2 | text: text::syntaxes::fn |
| `text::highlight` | 0.50 | 4 | 8 | core/root: Theme, Theme.acc, Theme.acc2, Theme.add, Theme.del, Theme.dim; text: Syntaxes, text::syntaxes::fn |
| `text::loglet` | 0.50 | 3 | 6 | text: Op, Op.is_noop |
| `text::select` | 0.50 | 2 | 4 | text: Range, text::boxtable::fn |
| `text::syntaxes` | 0.50 | 4 | 8 | text: Carry, Config, text::highlight::fn, text::syntax_refs::fn |
| `responsiveness` | 0.53 | 8 | 15 | keys: Pane, keys::actions::fn; telemetry: Event, Trigger |
| `core::side_chats::forks` | 0.57 | 4 | 7 | agent: Choice; core/side_chats: Out, core::side_chats::fn |
| `core::terms_io` | 0.57 | 8 | 14 | core/terms_io: Terminals, Terminals.pressed, Terminals.quit_asked; session: Command, Message, News, Snap |
| `text::softstop` | 0.57 | 4 | 7 | text: Table, Table.bottom, Table.lines, Table.top, text::boxtable::fn |
| `core::conflicts` | 0.57 | 23 | 40 | agent: Api; core/conflicts: Explain, Light, Lost, Row, View, core::conflicts::explain::fn, core::conflicts::text::fn, core::conflicts::view::fn; core/shared: BaseHash; docs: Stamp |
| `core::docs::large` | 0.59 | 13 | 22 | core/docs: Draft, Saved; core/shared: Ticket; text: Kind, LineIndex, Read |
| `agent::questions` | 0.60 | 3 | 5 | agent: Event, Shared, Shared.next, Shared.replies |
| `core::base_pick::git` | 0.60 | 3 | 5 | core/shared: Ticket |
| `core::board_link::cmd` | 0.60 | 3 | 5 | board: Event |
| `core::shared::items::index` | 0.60 | 3 | 5 | core/shared: Item |
| `docs::search` | 0.60 | 3 | 5 | docs: Note, docs::search_lines::fn |
| `music::synth::master` | 0.60 | 3 | 5 | music: Svf, music::synth::dsp::fn |
| `text::field` | 0.60 | 3 | 5 | text: Editor, Editor.anchor, Editor.col, Editor.commit, Editor.delete_selection, Editor.end, Editor.end_group, Editor.line_move, Editor.lines, Editor.redo, Editor.selected_text, Editor.selection, Editor.set_text, Editor.type_str, Editor.undo, Editor.want_x, text::editor::fn |
| `text::loglets` | 0.60 | 3 | 5 | text: Loglet, Shared |
| `core::background` | 0.61 | 11 | 18 | core/background: core::background::view::fn; core/shared: LogFailure; procs: Proc, procs::fn; session: session::fn |
| `lsp::symbols` | 0.64 | 7 | 11 | lsp: Encoding, Place, lsp::position::fn |
| `text::windows` | 0.64 | 9 | 14 | text: Found, Found.end, Found.kind, Found.start, Found.whole, Line, LineIndex, LineIndex.block, LineIndex.bytes, LineIndex.line_at_block, LineIndex.lines, LineIndex.newline_block, LineIndex.reach, Ring, Ring.cap, Ring.held, Ring.parts, Ring.push, Ring.ranges, Ring.slice, text::windows::look::fn |
| `core::find::rank` | 0.67 | 2 | 3 | docs: Ask |
| `core::transcript::laid::memory` | 0.67 | 2 | 3 | core/transcript: Entry, Entry.rows |
| `docs::tree::scan` | 0.67 | 4 | 6 | docs: Change, Made |
| `lsp::detect` | 0.67 | 2 | 3 | lsp: Language |
| `session::codex_hooks` | 0.67 | 2 | 3 | session: session::hooks::fn |
| `setup::config::sizes` | 0.67 | 4 | 6 | setup: setup::config::scan::fn |
| `tea_demo::core::board::tile` | 0.67 | 6 | 9 | tea_demo: Rng, Rng.below, Seed, Seed.0 |
| `tea_demo::runtime::budget` | 0.67 | 2 | 3 | tea_demo: Telemetry |
| `tea_demo::runtime::watch` | 0.67 | 2 | 3 | tea_demo: Msg |
| `text::markdown::kept::notes` | 0.67 | 2 | 3 | text: Row |
| `text::merge3::pairs` | 0.67 | 2 | 3 | text: Hunk |
| `agent` | 0.69 | 11 | 16 | agent: Pick, Question, Shared, agent::acp::fn; text: text::clipboard::fn |
| `runtime::tree_walk` | 0.69 | 9 | 13 | atomic: atomic::in_place::fn; docs: Scan, Scan.root, Scan.want, Want, docs::tree::scan::fn |
| `core::app::forks::pending` | 0.71 | 5 | 7 | core/root: Then; core/shared: Question |
| `core::names` | 0.71 | 5 | 7 | core/shared: Item, Items |
| `core::link_open` | 0.73 | 24 | 33 | core/shared: Latest, Latest.edit, Latest.resolve, Latest.start, Latest.value, Latest.waiting, Ticket; text: Found, Target, text::link_ref::fn |
| `core::recaps` | 0.73 | 8 | 11 | core/shared: RecapInput |
| `text::markdown::table_find` | 0.73 | 11 | 15 | text: text::markdown::blocks::fn, text::markdown::fence::fn, text::markdown::table_dash::fn, text::markdown::table_grid::fn |
| `core::nav::occ` | 0.75 | 9 | 12 | lsp: Access, Occurrence |
| `core::ui::memo` | 0.75 | 3 | 4 | docs: Note, Note.modified, Note.path |
| `docs::tree::listing` | 0.75 | 6 | 8 | docs: Kind, Row |
| `setup::fonts` | 0.75 | 3 | 4 | setup: setup::config::paths::fn |
| `setup::fonts::recipe` | 0.75 | 6 | 8 | setup: setup::config::change::fn, setup::config::paths::fn |
| `text::merge3` | 0.75 | 3 | 4 | text: Side |
| `text::windows::edits` | 0.75 | 6 | 8 | text: Line, Windows |
| `core::tabs::whose` | 0.77 | 10 | 13 | core/shared: Latest, Latest.resolve, Latest.start, Latest.value, Latest.waiting, Ticket |
| `board::events` | 0.78 | 7 | 9 | board: End, board::ids::fn |
| `runtime::frames` | 0.80 | 16 | 20 | runtime: Hold, Shared |
| `session::messages` | 0.80 | 4 | 5 | session: Tail |
| `setup::state` | 0.80 | 8 | 10 | core/tabs: Saved; setup: History |
| `core::agent_log` | 0.83 | 5 | 6 | core/shared: LogFailure |
| `tea_demo::runtime::frames` | 0.83 | 5 | 6 | tea_demo: Telemetry |
| `text::ot` | 0.88 | 7 | 8 | text: text::ot::scan::fn |
| `runtime::folder_watch` | 0.89 | 8 | 9 | atomic: atomic::in_place::fn |
| `core::nav::hover` | 0.95 | 21 | 22 | text: Row |
| `bin::zendo-mock-agent::tasks` | 1.00 | 1 | 1 |  |
| `bin::zendo-mock-lsp::main` | 1.00 | 2 | 2 |  |
| `bin::zendo-mock-lsp::script` | 1.00 | 4 | 4 |  |
| `board::beats` | 1.00 | 1 | 1 |  |
| `core::app::chat_view::follow` | 1.00 | 1 | 1 |  |
| `core::attention` | 1.00 | 4 | 4 |  |
| `core::chat_input::tools` | 1.00 | 2 | 2 |  |
| `core::codex_trust` | 1.00 | 11 | 11 |  |
| `core::copies` | 1.00 | 5 | 5 |  |
| `core::fonts` | 1.00 | 13 | 13 |  |
| `core::hold` | 1.00 | 3 | 3 |  |
| `core::images` | 1.00 | 3 | 3 |  |
| `core::library::worktree` | 1.00 | 1 | 1 |  |
| `core::lsp::life` | 1.00 | 1 | 1 |  |
| `core::meta` | 1.00 | 6 | 6 |  |
| `core::music` | 1.00 | 3 | 3 |  |
| `core::nav::comments` | 1.00 | 4 | 4 |  |
| `core::picker` | 1.00 | 3 | 3 |  |
| `core::reviews` | 1.00 | 4 | 4 |  |
| `core::shared::latest` | 1.00 | 1 | 1 |  |
| `core::shared::place` | 1.00 | 1 | 1 |  |
| `core::side` | 1.00 | 7 | 7 |  |
| `core::status` | 1.00 | 3 | 3 |  |
| `core::syntax_ask` | 1.00 | 6 | 6 |  |
| `core::tips` | 1.00 | 5 | 5 |  |
| `core::titles` | 1.00 | 8 | 8 |  |
| `core::ui::theme` | 1.00 | 4 | 4 |  |
| `core::version` | 1.00 | 3 | 3 |  |
| `core::watch_limit` | 1.00 | 7 | 7 |  |
| `docs::find_rules` | 1.00 | 13 | 13 |  |
| `docs::structure` | 1.00 | 4 | 4 |  |
| `docs::tree::base` | 1.00 | 1 | 1 |  |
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
| `text::link_ref` | 1.00 | 6 | 6 |  |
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
- `core::agent::event::fn → agent::DiffView` (uses)
- `core::agent::event::fn → agent::Event` (uses)
- `core::agent::Agent → agent::Attachment` (uses)
- `core::agent::Agent → agent::Cmd` (uses)
- `core::agent::Agent → agent::Choice` (uses)
- `core::agent::Agent → agent::Event` (uses)
- `core::agent::Msg → agent::Event` (has, uses)
- `core::agent::Out → agent::api::Api` (has)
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
- `core::app::background::fn → session::shells::fn` (uses)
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
- `core::app::chat::fn → text::editor::date::DateKey` (uses)
- `core::app::chat_keys::fn → keys::Keymap` (reads)
- `core::app::chat_keys::fn → keys::act::resolve::fn` (uses)
- `core::app::chat_keys::fn → setup::history::History` (reads)
- `core::app::chat_keys::fn → setup::state::State` (reads)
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
- `core::app::cmd::Cmd → docs::disk::Source` (has)
- `core::app::cmd::Cmd → setup::config::repo_file::Sources` (has)
- `core::app::cmd::Cmd → text::decor::run::Highlight` (has)
- `core::app::cmd::SafeCmd → telemetry::Event` (has)
- `core::app::cmd::fn → setup::state::State` (reads)
- `core::app::cmd::setting::Setting → setup::config::UserConfig` (reads, uses)
- `core::app::code_nav::comments::fn → lsp::client::Answer` (uses)
- `core::app::code_nav::comments::fn → text::code::fn` (uses)
- `core::app::code_nav::comments::fn → text::link_ref::fn` (uses)
- `core::app::code_nav::comments::fn → text::select::fn` (uses)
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
- `core::app::code_nav::search::fn → lsp::answers::Place` (reads, uses)
- `core::app::code_nav::search::fn → lsp::client::Kind` (uses)
- `core::app::code_nav::search::fn → lsp::client::Answer` (uses)
- `core::app::code_nav::search::fn → lsp::symbols::Symbol` (uses)
- `core::app::code_nav::search::fn → setup::state::State` (reads)
- `core::app::cli::codex_hooks::fn → session::codex_hooks::fn` (uses)
- `core::app::cli::codex_keys::fn → keys::Keymap` (reads)
- `core::app::conflict::fn → docs::disk::Stamp` (uses)
- `core::app::conflict::fn → keys::Keymap` (reads)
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
- `core::app::decor_ask::fn → text::decor::run::Highlight` (uses)
- `core::app::delta::fn → text::decor::delta::DiffAsk` (uses)
- `core::app::events::fn → agent::Event` (uses)
- `core::app::events::fn → setup::state::State` (reads)
- `core::app::field_keys::fn → keys::Keymap` (reads)
- `core::app::field_keys::fn → keys::pane::Pane` (uses)
- `core::app::field_keys::fn → text::field::Typed` (uses)
- `core::app::files::fn → docs::disk::Look` (uses)
- `core::app::files::fn → docs::disk::Seen` (reads, uses)
- `core::app::files::fn → setup::state::State` (reads)
- `core::app::files_apply::fn → keys::Keymap` (reads)
- `core::app::files_apply::fn → setup::state::State` (reads)
- `core::app::find::fn → docs::find_rules::FindRules` (uses)
- `core::app::find::fn → keys::Keymap` (reads)
- `core::app::find::fn → keys::act::resolve::fn` (uses)
- `core::app::find::fn → lsp::symbols::Symbol` (uses)
- `core::app::find::fn → setup::config::agent_env::AgentEnv` (reads)
- `core::app::find::fn → setup::config::UserConfig` (reads, uses)
- `core::app::find::fn → setup::state::State` (reads)
- `core::app::find::fn → setup::state::Opened` (uses)
- `core::app::fit::fn → setup::state::State` (reads)
- `core::app::fit::fn → text::decor::Decor` (uses)
- `core::app::fit::model::fn → text::markdown::Mark` (uses)
- `core::app::fit::model::fn → text::windows::fn` (uses)
- `core::app::float::fn → keys::Keymap` (reads)
- `core::app::float::fn → keys::pane::Pane` (uses)
- `core::app::forks::io::fn → board::ids::fn` (uses)
- `core::app::forks::fn → board::ids::fn` (uses)
- `core::app::forks::fn → setup::state::State` (reads)
- `core::app::fresh::fn → setup::state::State` (reads)
- `core::app::chat_view::frozen::Live → text::ink::Row` (has)
- `core::app::hold::fn → keys::Keymap` (reads)
- `core::app::hold::fn → keys::pane::Pane` (uses)
- `core::app::info::fn → docs::notes::Note` (uses)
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
- `core::app::input::fn → setup::state::State` (reads)
- `core::app::jumps::fn → setup::state::LastDoc` (uses)
- `core::app::library::fn → text::shared::Shared` (uses)
- `core::app::link_open::fn → keys::pane::Pane` (uses)
- `core::app::link_open::fn → lsp::client::Kind` (uses)
- `core::app::link_open::fn → setup::state::State` (reads)
- `core::app::lsp::fn → lsp::client::Kind` (uses)
- `core::app::lsp::fn → lsp::entry::fn` (uses)
- `core::app::lsp::fn → setup::config::agent_env::AgentEnv` (reads)
- `core::app::lsp::fn → setup::config::UserConfig` (reads, uses)
- `core::app::lsp::fn → setup::state::State` (reads)
- `core::app::App → keys::Keymap` (has)
- `core::app::App → responsiveness::Responsiveness` (has)
- `core::app::App → setup::state::State` (has)
- `core::app::modes::fn → keys::Keymap` (reads)
- `core::app::modes::fn → setup::state::State` (reads)
- `core::app::mouse::fn → keys::pane::Pane` (uses)
- `core::app::mouse::fn → setup::state::State` (reads)
- `core::app::mouse::fn → text::select::Region` (uses)
- `core::app::mouse::fn → text::select::fn` (uses)
- `core::app::mouse::fn → text::select::Selection` (uses)
- `core::app::mouse::buttons::fn → keys::pane::Pane` (uses)
- `core::app::music::fn → keys::Keymap` (reads)
- `core::app::music::fn → keys::pane::Pane` (uses)
- `core::app::music::fn → setup::config::agent_env::AgentEnv` (reads)
- `core::app::new::Saved → setup::state::State` (has)
- `core::app::new::Saved → text::loglets::Loglets` (has)
- `core::app::new::fn → agent::api::Api` (uses)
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
- `core::app::overlays::fn → setup::state::State` (reads)
- `core::app::cmd::own_text::OwnText → text::loglets::Loglets` (has)
- `core::app::questions::fn → keys::Keymap` (reads)
- `core::app::read::fn → keys::pane::Pane` (uses)
- `core::app::read::fn → setup::state::State` (reads)
- `core::app::read::large::fn → text::windows::fn` (uses)
- `core::app::read::large::fn → text::windows::Shape` (uses)
- `core::app::rekey::fn → setup::config::agent_env::AgentEnv` (reads)
- `core::app::say::fn → text::code::fn` (uses)
- `core::app::selection::fn → docs::search::fn` (uses)
- `core::app::selection::fn → keys::Keymap` (reads)
- `core::app::selection::fn → keys::pane::Pane` (uses)
- `core::app::selection::fn → text::select::Region` (uses)
- `core::app::selection::fn → text::select::Selection` (reads, uses)
- `core::app::shown::Shown → keys::Keymap` (has, uses)
- `core::app::shown::Shown → keys::pane::Pane` (uses)
- `core::app::shown::Shown → text::decor::Ask` (uses)
- `core::app::shown::Shown → text::decor::Decor` (has, uses)
- `core::app::shown::Shown → text::ink::Row` (has, uses)
- `core::app::shown::Shown → text::markdown::fn` (uses)
- `core::app::shown::fn → text::ink::Row` (uses)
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
- `core::app::tasks::fn → text::markdown::blocks::fn` (uses)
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
- `core::app::tips::fn → setup::config::agent_env::AgentEnv` (reads)
- `core::app::chat_view::transcript::Transcript → text::boxtable::fn` (uses)
- `core::app::chat_view::transcript::Transcript → text::softstop::Dir` (uses)
- `core::app::chat_view::transcript::Transcript → text::softstop::SoftStop` (has, reads)
- `core::app::chat_view::transcript::Table → text::boxtable::Range` (has)
- `core::app::tree::fn → docs::tree::View` (uses)
- `core::app::tree::fn → keys::Keymap` (reads)
- `core::app::tree::fn → keys::pane::Pane` (uses)
- `core::app::tree::fn → setup::state::State` (reads)
- `core::app::undo::fn → keys::Keymap` (reads)
- `core::app::undo::fn → keys::pane::Pane` (uses)
- `core::app::version::fn → docs::disk::Source` (uses)
- `core::app::version::fn → docs::tree::worktree::fn` (uses)
- `core::app::version::fn → setup::state::State` (reads)
- `core::app::version::fn → setup::state::LastDoc` (uses)
- `core::app::wake::fn → session::State` (uses)
- `core::app::wake::fn → session::fn` (uses)
- `core::app::watch_limit::fn → keys::Keymap` (reads)
- `core::app::work::fn → docs::tree::worktree::fn` (uses)
- `core::app::work::fn → setup::state::State` (reads)
- `core::app::work::fn → setup::state::Snapshot` (uses)
- `core::app::work::fn → setup::state::fn` (uses)
- `core::app::work::fn → text::decor::delta::DeltaText` (uses)
- `core::app::work::meta::fn → agent::Cmd` (uses)
- `core::app::work::names::fn → setup::state::State` (reads)
- `core::app::work::recap::fn → agent::Cmd` (uses)
- `core::app::work::recap::fn → setup::state::State` (reads)
- `core::app::work::recap::fn → setup::state::Recap` (uses)
- `core::app::work::review::fn → agent::Cmd` (uses)
- `core::app::work::review::fn → keys::Keymap` (reads)
- `core::app::work::review::fn → keys::pane::Pane` (uses)
- `core::app::work::title::fn → docs::notes::fn` (uses)
- `core::app::worktree::fn → keys::Keymap` (reads)
- `core::app::worktree::fn → keys::pane::Pane` (uses)
- `core::app::worktree::fn → session::State` (uses)
- `core::app::worktree::fn → setup::state::State` (reads)
- `core::app::write::fn → keys::Keymap` (reads)
- `core::app::write::fn → keys::act::resolve::fn` (uses)
- `core::app::write::fn → text::code::fn` (uses)
- `core::app::write_large::fn → keys::act::resolve::fn` (uses)
- `core::app::write_rows::RowSpan → text::editor::fn` (uses)
- `core::background::Background → procs::Proc` (uses)
- `core::background::Background → procs::fn` (uses)
- `core::background::Background → session::fn` (uses)
- `core::background::Msg → procs::Proc` (has)
- `core::base_pick::fn → text::field::Field` (reads)
- `core::base_pick::fn → text::field::Typed` (uses)
- `core::base_pick::window::Window → text::field::Field` (has, reads, uses)
- `core::board_link::cmd::BoardAsk → board::events::Event` (has, uses)
- `core::board_link::cmd::Again → board::events::Event` (has)
- `core::board_link::msg::Msg → board::events::Line` (has)
- `core::board_link::msg::Out → board::events::Msg` (has)
- `core::board_link::BoardWatch → board::beats::SessionInfo` (has)
- `core::board_link::BoardLink → board::events::Msg` (uses)
- `core::board_link::BoardLink → board::events::How` (uses)
- `core::board_link::BoardLink → board::events::Event` (uses)
- `core::board_link::BoardLink → board::fn` (uses)
- `core::board_link::BoardLink → board::state::State` (has, reads, uses)
- `core::board_link::BoardLink → board::state_posts::End` (uses)
- `core::chat_input::cmd::News → docs::disk::Opened` (has)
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
- `core::chat_input::pane::ChatPane → agent::Attachment` (uses)
- `core::chat_input::pane::ChatPane → agent::Command` (has, uses)
- `core::chat_input::pane::ChatPane → setup::state::InputDraft` (has, uses)
- `core::chat_input::pane::Msg → agent::Command` (has)
- `core::chat_input::pane::Msg → setup::state::InputDraft` (has)
- `core::chat_input::composer::slash::Slash → agent::Command` (has)
- `core::chat_input::composer::slash::fn → agent::Command` (uses)
- `core::chat_input::window::Msg → docs::disk::Opened` (has)
- `core::chat_input::EditMsg → setup::history::Sent` (has)
- `core::chat_input::EditMsg → text::editor::date::DateFormat` (has)
- `core::conflicts::explain::Light → agent::api::Api` (has)
- `core::conflicts::Cmd → agent::api::Api` (has)
- `core::conflicts::Conflicts → docs::disk::Stamp` (has, uses)
- `core::conflicts::Msg → docs::disk::Stamp` (has)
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
- `core::docs::large::registry::Msg → text::windows::Shape` (has)
- `core::docs::large::registry::LargeDocs → text::windows::Shape` (uses)
- `core::docs::large::Part → text::windows::Kind` (uses)
- `core::docs::large::Scan → text::windows::index::LineIndex` (has)
- `core::docs::large::LargeCmd → text::windows::Read` (has)
- `core::docs::large::News → text::windows::Read` (has)
- `core::docs::loads::Loads → text::shared::Shared` (has, uses)
- `core::docs::loads::fn → docs::notes::Note` (uses)
- `core::docs::loads::fn → text::shared::Shared` (uses)
- `core::docs::Docs → docs::notes::Note` (uses)
- `core::docs::Docs → text::markdown::kept::Kept` (uses)
- `core::docs::Docs → text::merge3::fn` (uses)
- `core::docs::Docs → text::shared::Shared` (uses)
- `core::docs::Msg → text::shared::Shared` (has)
- `core::docs::Out → text::field::Typed` (has)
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
- `core::find::cmd::WorkerCmd → docs::grep::Ask` (has)
- `core::find::cmd::WorkerCmd → docs::grep::DirAsk` (has)
- `core::find::cmd::WorkerCmd → setup::config::repo_file::Sources` (has)
- `core::find::list::fn → docs::find_member::fn` (uses)
- `core::find::list::fn → docs::find_rules::Order` (uses)
- `core::find::msg::Msg → docs::find_rules::FindRules` (has)
- `core::find::msg::Msg → lsp::symbols::Symbol` (has)
- `core::find::msg::Msg → setup::config::repo_file::Sources` (has)
- `core::find::msg::News → docs::grep::Out` (has)
- `core::find::msg::News → docs::notes::Note` (has)
- `core::find::msg::News → text::markdown::kept::Kept` (has)
- `core::find::msg::Out → lsp::symbols::Symbol` (has)
- `core::find::msg::Out → text::field::Typed` (has)
- `core::find::query::fn → docs::grep::fn` (uses)
- `core::find::rank::Searched → docs::grep::Ask` (has)
- `core::find::symbols::Symbols → lsp::symbols::Symbol` (has, uses)
- `core::find::symbols::Msg → lsp::symbols::Symbol` (has)
- `core::find::view::View → text::field::Field` (has)
- `core::find::view::Preview → docs::notes::Note` (has)
- `core::find::view::Preview → text::markdown::kept::Kept` (has)
- `core::find::view::Tab → lsp::symbols::Symbol` (has)
- `core::find::FindItem → docs::grep::Snippet` (has)
- `core::find::Find → docs::find_member::fn` (uses)
- `core::find::Find → docs::find_rules::Order` (has, reads, uses)
- `core::find::Find → docs::find_rules::FindRules` (has, reads, uses)
- `core::find::Find → docs::grep::fn` (uses)
- `core::find::Find → docs::grep::Snippet` (uses)
- `core::find::Find → docs::grep::Hit` (has, uses)
- `core::find::Find → docs::grep::Ask` (uses)
- `core::find::Find → docs::grep::DirAsk` (uses)
- `core::find::Find → docs::grep::Out` (uses)
- `core::find::Find → docs::notes::Note` (has, uses)
- `core::find::Find → docs::search::fn` (uses)
- `core::find::Find → text::code_kinds::CodeKinds` (has, uses)
- `core::find::Find → text::field::Field` (has, reads, uses)
- `core::find::Find → text::markdown::kept::Kept` (has, uses)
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
- `core::library::disk::Watch → docs::disk::Stamp` (uses)
- `core::library::msg::Msg → docs::disk::Look` (has)
- `core::library::msg::Msg → docs::disk::Seen` (has)
- `core::library::msg::Msg → docs::disk::StructureNow` (has)
- `core::library::msg::Msg → docs::notes::Note` (has)
- `core::library::msg::Msg → text::shared::Shared` (has)
- `core::library::msg::Cmd → docs::disk::Look` (has)
- `core::library::msg::Cmd → text::shared::Shared` (has)
- `core::library::msg::News → docs::disk::Seen` (has)
- `core::library::msg::News → docs::notes::Note` (has)
- `core::library::msg::News → text::markdown::kept::Kept` (has)
- `core::library::msg::News → text::shared::Shared` (has)
- `core::library::out::Out → text::field::Typed` (has)
- `core::library::peek::Peek → docs::notes::Note` (has, uses)
- `core::library::peek::Msg → docs::notes::Note` (has)
- `core::library::prompt::FilePrompt → text::field::Field` (has, uses)
- `core::library::prompt::fn → text::field::Field` (uses)
- `core::library::Library → docs::disk::Look` (uses)
- `core::library::Library → docs::disk::Seen` (reads, uses)
- `core::library::Library → docs::disk::StructureNow` (reads, uses)
- `core::library::Library → docs::notes::Note` (has, reads, uses)
- `core::library::Library → docs::notes::Store` (has, reads, uses)
- `core::library::Library → docs::notes::fn` (uses)
- `core::library::Library → docs::structure::fn` (uses)
- `core::library::Library → docs::structure::Structure` (has, uses)
- `core::library::Library → docs::tree::worktree::fn` (uses)
- `core::library::Library → setup::state::fn` (uses)
- `core::library::Library → text::shared::Shared` (uses)
- `core::link::cmd::Cmd → agent::api::Api` (has)
- `core::link::cmd::Cmd → agent::Cmd` (has)
- `core::link::cmd::Find → setup::config::profile::Kind` (has)
- `core::link::cmd::News → agent::api::Api` (has)
- `core::link::view::View → agent::api::Api` (has)
- `core::link::AgentLink → agent::Attachment` (uses)
- `core::link::AgentLink → agent::Cmd` (uses)
- `core::link::ApiState → agent::api::Api` (has)
- `core::link::Msg → agent::Attachment` (has)
- `core::link::Msg → agent::Cmd` (has)
- `core::link::Msg → setup::config::profile::Kind` (has)
- `core::link::Out → agent::api::Api` (has)
- `core::link_open::LinkAsk → text::link_ref::Target` (uses)
- `core::link_open::LinkAsk → text::link_ref::Found` (has, uses)
- `core::link_open::fn → text::link_ref::Found` (uses)
- `core::link_open::fn → text::link_ref::fn` (uses)
- `core::logs::Logs → text::loglet::Loglet` (uses)
- `core::logs::Logs → text::loglets::DocLog` (uses)
- `core::logs::Logs → text::loglets::SharedLog` (has, uses)
- `core::logs::Logs → text::loglets::Loglets` (uses)
- `core::logs::Logs → text::shared::Shared` (uses)
- `core::logs::Msg → text::loglet::Loglet` (has)
- `core::logs::Msg → text::loglets::Loglets` (has)
- `core::logs::Msg → text::shared::Shared` (has)
- `core::lsp::msgs::LspCmd → lsp::entry::Language` (has)
- `core::lsp::msgs::Looked → lsp::choice::Choice` (uses)
- `core::lsp::msgs::Looked → lsp::choice::Listed` (has, uses)
- `core::lsp::msgs::Msg → lsp::client::Kind` (has)
- `core::lsp::msgs::Out → lsp::client::Answer` (has)
- `core::lsp::shows::fn → lsp::entry::Language` (reads, uses)
- `core::lsp::fn → lsp::client::Limits` (uses)
- `core::lsp::Wanted → lsp::client::Limits` (has)
- `core::lsp::Want → lsp::client::Kind` (uses)
- `core::lsp::Lsp → lsp::client::Cmd` (uses)
- `core::lsp::Lsp → lsp::client::Answer` (uses)
- `core::lsp::Lsp → lsp::entry::Language` (has, uses)
- `core::lsp::Lsp → lsp::entry::fn` (uses)
- `core::nav::hover::Shown → text::ink::Row` (has)
- `core::nav::occ::Occ → lsp::symbols::Access` (uses)
- `core::nav::occ::Occ → lsp::symbols::Occurrence` (uses)
- `core::nav::occ::Msg → lsp::symbols::Occurrence` (has)
- `core::nav::Nav → lsp::client::Kind` (uses)
- `core::nav::Asked → lsp::client::Kind` (has)
- `core::nav::Landed → lsp::symbols::CallItem` (has)
- `core::nav::Msg → lsp::client::Kind` (has)
- `core::nav::Out → lsp::client::Kind` (has)
- `core::pointer::msg::Msg → text::select::Selection` (has)
- `core::pointer::msg::Cmd → text::select::Selection` (has)
- `core::pointer::msg::Out → text::select::Selection` (has)
- `core::pointer::Shown → text::select::Selection` (has)
- `core::pointer::Gesture → text::select::Region` (uses)
- `core::pointer::Gesture → text::select::Selection` (has, uses)
- `core::rekey::hints::fn → keys::actions::fn` (uses)
- `core::rekey::hints::fn → keys::key::Key` (uses)
- `core::rekey::hints::fn → keys::Keymap` (uses)
- `core::rekey::hints::fn → keys::pane::Pane` (uses)
- `core::rekey::hints::fn → keys::seq::KeySeq` (uses)
- `core::rekey::msg::Msg → agent::api::Api` (has)
- `core::rekey::msg::KeysNow → keys::Keymap` (has)
- `core::rekey::msg::Cmd → agent::api::Api` (has)
- `core::rekey::msg::Cmd → keys::seq::KeySeq` (has)
- `core::rekey::msg::Out → keys::Keymap` (has)
- `core::rekey::view::fn → keys::Keymap` (uses)
- `core::rekey::view::fn → keys::seq::fn` (uses)
- `core::rekey::view::fn → keys::seq::KeySeq` (uses)
- `core::rekey::KeyTarget → keys::pane::Pane` (has)
- `core::rekey::KeyTarget → keys::seq::KeySeq` (has)
- `core::rekey::FloatButton → keys::seq::KeySeq` (has)
- `core::rekey::KeyFloat → keys::key::Key` (has, uses)
- `core::rekey::KeyFloat → keys::seq::KeySeq` (has, uses)
- `core::rekey::Rekey → agent::api::Api` (has, uses)
- `core::rekey::Rekey → keys::free::Clash` (uses)
- `core::rekey::Rekey → keys::free::fn` (uses)
- `core::rekey::Rekey → keys::key::Key` (uses)
- `core::rekey::Rekey → keys::Keymap` (reads, uses)
- `core::rekey::Rekey → keys::seq::KeySeq` (uses)
- `core::rekey::Rekey → setup::config::profile::Names` (uses)
- `core::shared::base_hash::BaseHash → text::shared::Shared` (has, uses)
- `core::shared::base_hash::fn → docs::notes::sums::fn` (uses)
- `core::shared::wrap::fn → text::code::fn` (uses)
- `core::shared::ToolUse → agent::ToolState` (has)
- `core::shared::ToolUse → agent::ToolInfo` (has)
- `core::shared::Outgoing → agent::Attachment` (has)
- `core::shared::Chip → agent::Attachment` (has)
- `core::shared::Ask → agent::questions::Question` (has, uses)
- `core::shared::Ask → agent::questions::Pick` (has, uses)
- `core::shared::Programs → session::Command` (has)
- `core::side_chats::forks::ForkEdit → agent::Choice` (has)
- `core::side_chats::names::fn → board::ids::fn` (uses)
- `core::side_chats::Side → board::ids::fn` (uses)
- `core::side_chats::SideChats → board::ids::fn` (uses)
- `core::tabs::Tabs → setup::state::LastDoc` (has, reads, uses)
- `core::tabs::SessionMsg → setup::state::LastDoc` (has)
- `core::tabs::history::History → setup::state::LastDoc` (uses)
- `core::tabs::saved::Saved → setup::state::LastDoc` (has)
- `core::tabs::saved::Visit → setup::state::LastDoc` (has)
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
- `core::terms_io::Msg → session::Command` (has)
- `core::terms_io::News → session::facts::News` (has)
- `core::terms_io::News → session::facts::Snap` (has)
- `core::terms_io::Said → session::messages::Message` (has)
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
- `core::tree::msg::Msg → docs::tree::View` (has)
- `core::tree::msg::Out → docs::disk::StructureNow` (has)
- `core::tree::msg::Out → text::field::Typed` (has)
- `core::tree::view::View → docs::tree::View` (has)
- `core::tree::view::View → docs::tree::Row` (has)
- `core::tree::view::View → docs::tree::scan::Scan` (has)
- `core::tree::view::View → text::field::Field` (has)
- `core::tree::FileTree → docs::disk::StructureNow` (reads, uses)
- `core::tree::FileTree → docs::tree::Kind` (uses)
- `core::tree::FileTree → docs::tree::View` (reads, uses)
- `core::tree::FileTree → docs::tree::Row` (uses)
- `core::tree::FileTree → docs::tree::Tree` (has, reads)
- `core::tree::FileTree → docs::tree::scan::Scanned` (uses)
- `core::tree::FileTree → docs::tree::worktree::ChangeKind` (uses)
- `core::tree::FileTree → text::field::Field` (uses)
- `core::tree::FileTree → text::field::Typed` (uses)
- `core::tree::Cmd → docs::tree::scan::Scan` (has)
- `core::tree::News → docs::disk::StructureNow` (has)
- `core::tree::News → docs::tree::scan::Scanned` (has)
- `core::ui::back_button::fn → text::select::Region` (uses)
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
- `core::ui::find::fn → keys::pane::Pane` (uses)
- `core::ui::find::fn → text::decor::Decor` (uses)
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
- `core::ui::layout::fn → setup::config::agent_env::AgentEnv` (reads)
- `core::ui::layout::fn → setup::state::State` (reads)
- `core::ui::memo::fn → docs::notes::Note` (reads, uses)
- `core::ui::fn → text::decor::Decor` (uses)
- `core::ui::fn → text::select::Selection` (uses)
- `core::ui::overlay_keys::fn → keys::actions::fn` (uses)
- `core::ui::overlay_keys::fn → keys::Keymap` (reads)
- `core::ui::overlay_keys::fn → keys::pane::Pane` (uses)
- `core::ui::overlay_keys::Row → keys::actions::fn` (uses)
- `core::ui::overlay_keys::Row → keys::pane::Pane` (has)
- `core::ui::paint::fn → keys::Keymap` (reads)
- `core::ui::paint::fn → keys::pane::Pane` (uses)
- `core::ui::paint::fn → text::editor::fn` (uses)
- `core::ui::read::fn → docs::notes::Note` (reads, uses)
- `core::ui::read::fn → docs::notes::fn` (uses)
- `core::ui::read::fn → docs::tree::worktree::fn` (uses)
- `core::ui::read::fn → text::boxtable::fn` (uses)
- `core::ui::read::fn → text::select::Region` (uses)
- `core::ui::read_head::fn → setup::state::State` (reads)
- `core::ui::read_hints::fn → keys::Keymap` (reads)
- `core::ui::read_hints::fn → keys::pane::Pane` (uses)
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
- `core::ui::rekey::fn → keys::Keymap` (reads)
- `core::ui::rekey::fn → keys::pane::Pane` (uses)
- `core::ui::rekey::fn → keys::seq::fn` (uses)
- `core::ui::rekey::fn → keys::seq::KeySeq` (uses)
- `core::ui::review::fn → docs::notes::Note` (reads, uses)
- `core::ui::status::fn → docs::structure::fn` (uses)
- `core::ui::status::fn → setup::state::State` (reads)
- `core::ui::status::fn → text::editor::Editor` (uses)
- `core::ui::status_keys::fn → keys::Keymap` (reads)
- `core::ui::status_keys::fn → keys::pane::Pane` (uses)
- `core::ui::thread::fn → text::decor::Decor` (uses)
- `core::ui::tree::TreePlan → docs::tree::Row` (has)
- `core::ui::tree::fn → docs::tree::View` (uses)
- `core::ui::tree::fn → keys::pane::Pane` (uses)
- `core::ui::tree::fn → setup::state::State` (reads)
- `core::ui::tree_rows::fn → docs::tree::Kind` (uses)
- `core::ui::tree_rows::fn → docs::tree::Row` (reads, uses)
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
- `core::work::label::fn → docs::tree::base::BaseSaid` (uses)
- `core::work::msg::Msg → text::decor::delta::DiffAsk` (has)
- `core::work::msg::Msg → text::decor::delta::DeltaText` (has)
- `core::work::msg::News → docs::tree::base::AtBase` (has)
- `core::work::msg::Cmd → docs::tree::base::Rev` (has)
- `core::work::msg::Cmd → text::decor::delta::DiffAsk` (has)
- `core::work::msg::Cmd → text::decor::delta::DeltaText` (has)
- `core::work::msg::fn → docs::tree::base::Rev` (uses)
- `core::work::Work → docs::tree::base::BaseSaid` (uses)
- `core::work::Work → docs::tree::base::AtBase` (has, uses)
- `core::work::Work → text::ink::Row` (has, uses)
- `core::work::Work → text::markdown::fn` (uses)
- `core::writes::base::Base → text::shared::Shared` (has)
- `core::writes::msg::Cmd → text::shared::Shared` (has)
- `core::writes::msg::News → text::shared::Shared` (has)
- `core::writes::msg::Msg → text::shared::Shared` (has)
- `core::writes::msg::Out → text::shared::Shared` (has)
- `core::writes::Waiting → text::shared::Shared` (has, uses)
- `core::writes::Writes → text::merge3::fn` (uses)
- `core::writes::Writes → text::shared::Shared` (has, uses)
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
- `docs::tree::Tree → core::base_pick::git::Found` (uses)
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
- `responsiveness::Run → keys::pane::Pane` (has)
- `responsiveness::Run → telemetry::Trigger` (has)
- `responsiveness::Run → telemetry::Event` (uses)
- `responsiveness::Responsiveness → keys::actions::fn` (uses)
- `responsiveness::Responsiveness → keys::pane::Pane` (uses)
- `responsiveness::Responsiveness → telemetry::Trigger` (uses)
- `responsiveness::Responsiveness → telemetry::Event` (has, uses)
- `runtime::agent_gate::AgentGate → agent::Cmd` (uses)
- `runtime::agent_gate::fn → agent::Cmd` (uses)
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
- `runtime::driver::Driver → core::app::chat::fn` (uses)
- `runtime::driver::Driver → core::app::cli::fn` (uses)
- `runtime::driver::Driver → core::app::commands::Commands` (uses)
- `runtime::driver::Driver → core::app::count::fn` (uses)
- `runtime::driver::Driver → core::app::files_apply::fn` (uses)
- `runtime::driver::Driver → core::app::find::fn` (uses)
- `runtime::driver::Driver → core::app::fit::fn` (uses)
- `runtime::driver::Driver → core::app::lsp::fn` (uses)
- `runtime::driver::Driver → core::app::new::fn` (uses)
- `runtime::driver::Driver → core::app::step::fn` (uses)
- `runtime::driver::Driver → core::app::sub::fn` (uses)
- `runtime::driver::Driver → core::background::Background` (reads)
- `runtime::driver::Driver → core::chat_input::composer_msg::Out` (uses)
- `runtime::driver::Driver → setup::config::agent_env::AgentEnv` (reads)
- `runtime::driver::Driver → setup::config::layers::fn` (uses)
- `runtime::driver::Driver → telemetry::Telemetry` (reads, uses)
- `runtime::driver::Driver → text::decor::Decor` (uses)
- `runtime::driver_screen::Screen → docs::tree::View` (uses)
- `runtime::driver_screen::Screen → text::select::Region` (uses)
- `runtime::executor::Executor → agent::Event` (uses)
- `runtime::executor::Executor → telemetry::Telemetry` (uses)
- `runtime::executor::Executor → text::decor::Decor` (uses)
- `runtime::executor::Executor → text::decor::run::Highlight` (uses)
- `runtime::exit::fn → core::app::cli::fn` (uses)
- `runtime::exit::fn → core::app::info::fn` (uses)
- `runtime::exit::fn → core::app::input::fn` (uses)
- `runtime::exit::fn → core::app::step::fn` (uses)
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
- `runtime::guard::Asked → docs::disk::StructureNow` (uses)
- `runtime::guard::Asked → docs::disk::Opened` (uses)
- `runtime::guard::Asked → docs::tree::base::BaseSaid` (uses)
- `runtime::guard::Asked → docs::tree::base::AtBase` (uses)
- `runtime::guard::Asked → docs::tree::scan::Scan` (has)
- `runtime::guard::Asked → docs::tree::scan::Scanned` (uses)
- `runtime::guard::Asked → setup::state::State` (uses)
- `runtime::large_save::fn → atomic::in_place::Step` (uses)
- `runtime::large_save::fn → atomic::in_place::fn` (uses)
- `runtime::large_save::fn → atomic::lock::fn` (uses)
- `runtime::line_scan::fn → text::windows::index::LineIndex` (uses)
- `runtime::link_resolve::fn → atomic::in_place::fn` (uses)
- `runtime::link_resolve::fn → docs::link_find::Bases` (reads, uses)
- `runtime::link_resolve::fn → docs::link_find::fn` (uses)
- `runtime::link_resolve::fn → text::link_ref::Target` (uses)
- `runtime::link_resolve::fn → text::link_ref::Found` (uses)
- `runtime::link_resolve::fn → text::link_ref::fn` (uses)
- `runtime::lsp_client::Server → lsp::client::Cmd` (has, uses)
- `runtime::lsp_client::fn → lsp::client::Start` (uses)
- `runtime::lsp_client::fn → lsp::client::Event` (uses)
- `runtime::lsp_client::fn → lsp::session::fn` (uses)
- `runtime::lsp_servers::Servers → lsp::client::Start` (uses)
- `runtime::lsp_servers::Servers → lsp::client::Cmd` (uses)
- `runtime::lsp_servers::fn → lsp::detect::fn` (uses)
- `runtime::lsp_servers::fn → lsp::entry::Language` (uses)
- `runtime::lsp_servers::fn → setup::config::agent_env::fn` (uses)
- `runtime::lsp_servers::fn → setup::config::lsp_choice::fn` (uses)
- `runtime::fn → setup::doctor::upgrade::fn` (uses)
- `runtime::fn → text::editor::date::DateFormat` (uses)
- `runtime::perform::Context → text::clipboard::fn` (uses)
- `runtime::perform::Context → text::decor::Decor` (has)
- `runtime::perform::Context → text::windows::fn` (uses)
- `runtime::perform::fn → agent::api::ask::Question` (uses)
- `runtime::perform::fn → agent::api::Api` (uses)
- `runtime::perform::fn → agent::api::fn` (uses)
- `runtime::perform::fn → docs::disk::fn` (uses)
- `runtime::perform::fn → docs::disk::RecapInput` (uses)
- `runtime::perform::fn → docs::notes::fn` (uses)
- `runtime::perform::fn → docs::notes::sums::fn` (uses)
- `runtime::perform::fn → docs::tree::scan::fn` (uses)
- `runtime::perform::fn → procs::fn` (uses)
- `runtime::perform::fn → setup::config::file_choice::fn` (uses)
- `runtime::perform::fn → setup::config::keys_write::fn` (uses)
- `runtime::perform::fn → setup::config::layers::fn` (uses)
- `runtime::perform::fn → setup::config::UserConfig` (uses)
- `runtime::perform::fn → setup::config::repo_file::Sources` (reads, uses)
- `runtime::perform::fn → setup::logs::fn` (uses)
- `runtime::perform::fn → setup::state::State` (uses)
- `runtime::perform::fn → setup::state::fn` (uses)
- `runtime::perform::fn → text::clipboard::fn` (uses)
- `runtime::perform::fn → text::shared::fn` (uses)
- `runtime::perform_backup::fn → atomic::in_place::Locked` (uses)
- `runtime::perform_backup::fn → atomic::lock::fn` (uses)
- `runtime::perform_board::fn → board::events::How` (uses)
- `runtime::perform_board::fn → board::journal::Journal` (uses)
- `runtime::perform_files::fn → atomic::in_place::Locked` (uses)
- `runtime::perform_files::fn → atomic::in_place::fn` (uses)
- `runtime::perform_files::fn → core::app::fit::fn` (uses)
- `runtime::perform_files::fn → core::library::new::fn` (uses)
- `runtime::perform_files::fn → docs::delta::fn` (uses)
- `runtime::perform_files::fn → docs::disk::fn` (uses)
- `runtime::perform_files::fn → docs::disk::Source` (uses)
- `runtime::perform_files::fn → docs::notes::Store` (uses)
- `runtime::perform_files::fn → docs::notes::fn` (uses)
- `runtime::perform_files::fn → text::code::fn` (uses)
- `runtime::perform_files::fn → text::decor::delta::DiffAsk` (reads, uses)
- `runtime::perform_files::fn → text::decor::delta::Diff` (uses)
- `runtime::perform_files::fn → text::decor::fill::Filled` (uses)
- `runtime::perform_files::fn → text::decor::run::Highlight` (uses)
- `runtime::perform_files::fn → text::decor::run::fn` (uses)
- `runtime::perform_files::fn → text::markdown::kept::Kept` (uses)
- `runtime::perform_files::fn → text::markdown::fn` (uses)
- `runtime::perform_fonts::fn → setup::fonts::catalog::fn` (uses)
- `runtime::perform_fonts::fn → setup::fonts::fn` (uses)
- `runtime::perform_fonts::fn → setup::fonts::recipe::Recipes` (uses)
- `runtime::perform_fonts::fn → setup::fonts::recipe::fn` (uses)
- `runtime::perform_fonts::fn → setup::fonts::recipe::System` (uses)
- `runtime::perform_forks::fn → board::ids::fn` (uses)
- `runtime::perform_forks::fn → setup::answers::fn` (uses)
- `runtime::perform_forks::fn → setup::answers::Answers` (uses)
- `runtime::perform_forks::fn → setup::codex_trust::fn` (uses)
- `runtime::perform_forks::fn → setup::fonts::recipe::fn` (uses)
- `runtime::perform_link::fn → docs::link_find::Bases` (uses)
- `runtime::perform_music::fn → music::Speaker` (uses)
- `runtime::pointer::fn → text::select::Selection` (reads, uses)
- `runtime::range_scan::fn → text::windows::index::LineIndex` (reads, uses)
- `runtime::range_scan::Going → text::windows::index::LineIndex` (has, reads)
- `runtime::services::Services → agent::fn` (uses)
- `runtime::services::Services → agent::Event` (uses)
- `runtime::services::Services → agent::AgentHandle` (has, uses)
- `runtime::services::Services → music::Speaker` (has, uses)
- `runtime::services::Services → session::Resume` (uses)
- `runtime::services::Services → session::Sessions` (has, reads, uses)
- `runtime::services::Services → session::shells::fn` (uses)
- `runtime::services::Services → telemetry::Telemetry` (has, reads)
- `runtime::sources::fn → docs::disk::Look` (uses)
- `runtime::sources::fn → docs::disk::Seen` (uses)
- `runtime::sources::fn → docs::tree::scan::Scan` (uses)
- `runtime::sources::fn → docs::tree::scan::Scanned` (uses)
- `runtime::sources::fn → procs::fn` (uses)
- `runtime::sources::Sources → docs::disk::Look` (has, uses)
- `runtime::sources::Sources → docs::disk::Seen` (has)
- `runtime::sources::Sources → docs::tree::scan::Scan` (has, uses)
- `runtime::sources::BoardEye → board::beats::Beat` (uses)
- `runtime::sources::BoardEye → board::journal::Journal` (uses)
- `runtime::sources::BoardEye → board::fn` (uses)
- `runtime::syntax_load::fn → setup::config::paths::fn` (uses)
- `runtime::syntax_load::fn → text::highlight::Config` (uses)
- `runtime::syntax_load::fn → text::syntaxes::Engine` (uses)
- `runtime::syntax_load::fn → text::syntaxes::fn` (uses)
- `runtime::syntax_load::Loader → text::highlight::Config` (has, uses)
- `runtime::syntax_load::Loader → text::syntaxes::Syntaxes` (has, reads, uses)
- `runtime::tab_whose::fn → core::app::version::fn` (uses)
- `runtime::terminal::fn → core::app::cli::fn` (uses)
- `runtime::terminal::fn → core::app::commands::Commands` (uses)
- `runtime::terminal::fn → core::app::step::fn` (uses)
- `runtime::terminal::fn → core::app::sub::fn` (uses)
- `runtime::terminal::fn → core::app::wake::fn` (uses)
- `runtime::terminal::effects::fn → text::clipboard::fn` (uses)
- `runtime::terminal::frame::fn → core::app::count::fn` (uses)
- `runtime::terminal::frame::fn → core::app::fit::fn` (uses)
- `runtime::terminal::modes::fn → core::ui::caret::fn` (uses)
- `runtime::terminal::start::fn → atomic::lock::fn` (uses)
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
- `runtime::tree_git::fn → setup::sync::git::fn` (uses)
- `runtime::tree_git_base::fn → setup::sync::git::fn` (uses)
- `runtime::tree_git_read::fn → docs::tree::base::Rev` (uses)
- `runtime::tree_git_read::fn → docs::tree::base::BaseSaid` (uses)
- `runtime::tree_git_read::fn → docs::tree::base::AtBase` (uses)
- `runtime::tree_git_read::fn → docs::tree::worktree::fn` (uses)
- `runtime::tree_git_read::fn → repo::fn` (uses)
- `runtime::tree_git_read::fn → setup::sync::git::fn` (uses)
- `runtime::tree_git_submodule::fn → docs::tree::worktree::Change` (uses)
- `runtime::tree_git_submodule::fn → setup::sync::git::fn` (uses)
- `runtime::tree_walk::Walk → atomic::in_place::fn` (uses)
- `runtime::tree_walk::Walk → docs::tree::scan::Scan` (reads, uses)
- `runtime::tree_walk::Walk → docs::tree::scan::Want` (uses)
- `runtime::tree_walk::Walk → docs::tree::scan::fn` (uses)
- `runtime::tree_watch::fn → docs::tree::scan::Scan` (reads, uses)
- `runtime::tree_watch::fn → docs::tree::scan::Want` (uses)
- `runtime::tree_watch::fn → docs::tree::scan::fn` (uses)
- `runtime::tree_watch::Known → docs::tree::scan::Scan` (has, reads)
- `runtime::tree_watch::Known → docs::tree::scan::Want` (uses)
- `runtime::tree_watch::Known → docs::tree::scan::Scanned` (uses)
- `runtime::tree_watch::Known → docs::tree::scan::fn` (uses)
- `runtime::uncovered::fn → docs::disk::fn` (uses)
- `runtime::uncovered::fn → docs::tree::scan::fn` (uses)
- `runtime::uncovered::fn → repo::fn` (uses)
- `runtime::uncovered::fn → text::highlight::fn` (uses)
- `runtime::write_locked::fn → atomic::in_place::Locked` (uses)
- `runtime::write_locked::fn → atomic::in_place::Step` (uses)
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
- `setup::logs::fn → text::loglets::Loglets` (uses)
- `setup::state::State → core::tabs::saved::Saved` (has)
- `setup::sync::git::fn → atomic::lock::fn` (uses)
- `setup::sync::killed::fn → atomic::fn` (uses)
- `setup::sync::land::fn → atomic::in_place::Locked` (uses)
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
- `text::code::themed::fn → core::ui::theme::Theme` (uses)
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
- `core::agent::view::fn → core::transcript::fn` (uses)
- `core::agent::Agent → core::app::chat_view::ChatView` (has, uses)
- `core::agent::Agent → core::board_link::fn` (uses)
- `core::agent::Agent → core::hold::fn` (uses)
- `core::agent::Agent → core::images::fn` (uses)
- `core::agent::Agent → core::link::view::View` (uses)
- `core::agent::Agent → core::side_chats::names::fn` (uses)
- `core::agent::Agent → core::side_chats::fn` (uses)
- `core::agent::Agent → core::terms_io::terminals::Terminals` (reads)
- `core::agent::Agent → core::terms_io::fn` (uses)
- `core::agent::Agent → core::transcript::thread::fn` (uses)
- `core::agent::Agent → core::transcript::fn` (uses)
- `core::agent::Msg → core::app::chat_view::msg::Msg` (has)
- `core::agent::Msg → core::terms_io::choice::Msg` (has)
- `core::agent::Out → core::app::chat_view::msg::Out` (has)
- `core::agent::fn → core::terms_io::choice::Out` (uses)
- `core::agent::fn → core::transcript::thread::fn` (uses)
- `core::app::after::fn → core::agent::Agent` (reads)
- `core::app::after::fn → core::docs::Docs` (reads)
- `core::app::after::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::after::fn → core::transcript::lay::after::fn` (uses)
- `core::app::at_keys::fn → core::chat_input::composer_msg::Msg` (uses)
- `core::app::at_keys::fn → core::docs::Docs` (reads)
- `core::app::attention::fn → core::agent::Agent` (reads)
- `core::app::attention::fn → core::attention::Attention` (reads)
- `core::app::attention::fn → core::docs::Docs` (reads)
- `core::app::attention::fn → core::editor::kinds::Mode` (uses)
- `core::app::attention::fn → core::picker::ThemePicker` (reads)
- `core::app::attention::fn → core::terms_io::Msg` (uses)
- `core::app::background::fn → core::agent::Agent` (reads)
- `core::app::background::fn → core::background::Background` (reads)
- `core::app::background::fn → core::transcript::thread::fn` (uses)
- `core::app::background::fn → core::transcript::thread::Thread` (reads, uses)
- `core::app::background::fn → core::transcript::Msg` (uses)
- `core::app::board::fn → core::agent::Agent` (reads)
- `core::app::board::fn → core::board_link::msg::Msg` (uses)
- `core::app::board::fn → core::board_link::msg::Session` (uses)
- `core::app::board::fn → core::board_link::msg::Out` (uses)
- `core::app::board::fn → core::board_link::BoardWatch` (uses)
- `core::app::board_deliver::fn → core::agent::Agent` (reads)
- `core::app::board_deliver::fn → core::docs::Docs` (reads)
- `core::app::board_deliver::fn → core::side_chats::names::fn` (uses)
- `core::app::board_deliver::fn → core::terms_io::Msg` (uses)
- `core::app::board_deliver::fn → core::transcript::Msg` (uses)
- `core::app::branch::fn → core::docs::Docs` (reads)
- `core::app::branch::fn → core::editor::kinds::Mode` (uses)
- `core::app::branch::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::branch::fn → core::picker::ThemePicker` (reads)
- `core::app::chat::fn → core::agent::Agent` (reads)
- `core::app::chat::fn → core::board_link::msg::Msg` (uses)
- `core::app::chat::fn → core::chat_input::composer_msg::Msg` (uses)
- `core::app::chat::fn → core::chat_input::composer_msg::Out` (uses)
- `core::app::chat::fn → core::chat_input::pane::Msg` (uses)
- `core::app::chat::fn → core::docs::Docs` (reads)
- `core::app::chat::fn → core::editor::kinds::Mode` (uses)
- `core::app::chat::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::chat::fn → core::editor::Msg` (uses)
- `core::app::chat::fn → core::link::Msg` (uses)
- `core::app::chat::fn → core::side_chats::names::fn` (uses)
- `core::app::chat::fn → core::terms_io::choice::Msg` (uses)
- `core::app::chat::fn → core::transcript::Msg` (uses)
- `core::app::chat_keys::fn → core::agent::Agent` (reads)
- `core::app::chat_keys::fn → core::chat_input::composer_msg::Msg` (uses)
- `core::app::chat_keys::fn → core::chat_input::EditMsg` (uses)
- `core::app::chat_keys::fn → core::chat_input::EditOut` (uses)
- `core::app::chat_keys::fn → core::docs::Docs` (reads)
- `core::app::chat_keys::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::chat_keys::fn → core::editor::Msg` (uses)
- `core::app::chat_keys::fn → core::side_chats::names::fn` (uses)
- `core::app::chat_keys::fn → core::transcript::Msg` (uses)
- `core::app::chat::prompt::fn → core::agent::Agent` (reads)
- `core::app::chat::prompt::fn → core::docs::Docs` (reads)
- `core::app::chat::prompt::fn → core::editor::kinds::Mode` (uses)
- `core::app::chat::prompt::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::chat::prompt::fn → core::transcript::thread::fn` (uses)
- `core::app::chat::prompt::fn → core::transcript::thread::Thread` (uses)
- `core::app::chat_view::settle::Then → core::transcript::laid::RowPlace` (has)
- `core::app::chat_view::ChatView → core::transcript::laid::RowPlace` (has, uses)
- `core::app::chat_view::ChatView → core::transcript::laid::follow::fn` (uses)
- `core::app::chat_view::ChatView → core::transcript::threads::Threads` (reads, uses)
- `core::app::chat_view::fn → core::transcript::threads::Threads` (reads, uses)
- `core::app::chip_keys::fn → core::chat_input::composer::chip_view::chip_rows::ChipMove` (uses)
- `core::app::chip_keys::fn → core::chat_input::window::Msg` (uses)
- `core::app::cli::fn → core::agent::Agent` (reads)
- `core::app::cli::fn → core::board_link::msg::Msg` (uses)
- `core::app::cli::fn → core::docs::Docs` (reads)
- `core::app::cli::fn → core::hold::Msg` (uses)
- `core::app::cli::fn → core::side_chats::names::fn` (uses)
- `core::app::cli::fn → core::terms_io::choice::Msg` (uses)
- `core::app::cli::fn → core::terms_io::Msg` (uses)
- `core::app::cli::fn → core::terms_io::Said` (uses)
- `core::app::cli::fn → core::transcript::Msg` (uses)
- `core::app::cli::forks::fn → core::agent::Agent` (reads)
- `core::app::cli::forks::fn → core::side_chats::names::fn` (uses)
- `core::app::cli::forks::fn → core::terms_io::Msg` (uses)
- `core::app::cli::forks::fn → core::terms_io::Said` (uses)
- `core::app::cli::forks::fn → core::transcript::thread::fn` (uses)
- `core::app::cli::forks::fn → core::transcript::Msg` (uses)
- `core::app::cmd::Cmd → core::chat_input::cmd::Cmd` (uses)
- `core::app::code_nav::comments::fn → core::docs::Docs` (reads)
- `core::app::code_nav::comments::fn → core::editor::geometry::notes::Comments` (uses)
- `core::app::code_nav::comments::fn → core::editor::kinds::Mode` (uses)
- `core::app::code_nav::comments::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::code_nav::comments::fn → core::editor::Msg` (uses)
- `core::app::code_nav::comments::fn → core::lsp::Lsp` (reads)
- `core::app::code_nav::hover::fn → core::agent::Agent` (reads)
- `core::app::code_nav::hover::fn → core::attention::Attention` (reads)
- `core::app::code_nav::hover::fn → core::docs::Docs` (reads)
- `core::app::code_nav::hover::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::code_nav::hover::fn → core::nav::hover::Shown` (uses)
- `core::app::code_nav::hover::fn → core::nav::Nav` (reads)
- `core::app::code_nav::fn → core::docs::Docs` (reads)
- `core::app::code_nav::fn → core::editor::kinds::Mode` (uses)
- `core::app::code_nav::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::code_nav::fn → core::editor::Msg` (uses)
- `core::app::code_nav::fn → core::lsp::Lsp` (reads)
- `core::app::code_nav::fn → core::nav::Nav` (reads)
- `core::app::code_nav::fn → core::nav::Landed` (reads)
- `core::app::code_nav::occurrences::fn → core::agent::Agent` (reads)
- `core::app::code_nav::occurrences::fn → core::docs::Docs` (reads)
- `core::app::code_nav::occurrences::fn → core::editor::kinds::Mode` (uses)
- `core::app::code_nav::occurrences::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::code_nav::occurrences::fn → core::nav::Nav` (reads)
- `core::app::code_nav::search::fn → core::docs::Docs` (reads)
- `core::app::cli::codex_hooks::fn → core::terms_io::choice::Msg` (uses)
- `core::app::conflict::fn → core::agent::Agent` (reads)
- `core::app::conflict::fn → core::conflicts::explain::Light` (uses)
- `core::app::conflict::fn → core::conflicts::Side` (uses)
- `core::app::conflict::fn → core::conflicts::Versions` (uses)
- `core::app::conflict::fn → core::conflicts::Msg` (uses)
- `core::app::conflict::fn → core::docs::Docs` (reads)
- `core::app::conflict::fn → core::editor::kinds::Mode` (uses)
- `core::app::conflict::fn → core::writes::msg::Msg` (uses)
- `core::app::count::fn → core::agent::Agent` (reads)
- `core::app::count::fn → core::docs::Docs` (reads)
- `core::app::count::fn → core::editor::kinds::Mode` (uses)
- `core::app::cursor_map::fn → core::docs::Docs` (reads)
- `core::app::cursor_map::fn → core::editor::geometry::column::lines::Texts` (uses)
- `core::app::cursor_map::fn → core::editor::geometry::column::lines::Flags` (uses)
- `core::app::cursor_map::fn → core::editor::geometry::column::lines::LineRows` (uses)
- `core::app::cursor_map::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::cursor_map::fn → core::editor::read::Msg` (uses)
- `core::app::cursor_map::fn → core::editor::Msg` (uses)
- `core::app::date_keys::fn → core::editor::Msg` (uses)
- `core::app::date_keys::fn → core::editor::Out` (uses)
- `core::app::decor_ask::fn → core::agent::Agent` (reads)
- `core::app::decor_ask::fn → core::docs::Docs` (reads)
- `core::app::decor_ask::fn → core::editor::kinds::Mode` (uses)
- `core::app::decor_ask::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::delta::fn → core::docs::Docs` (reads)
- `core::app::delta::fn → core::editor::kinds::Mode` (uses)
- `core::app::delta::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::delta::fn → core::work::msg::Msg` (uses)
- `core::app::events::fn → core::agent::Agent` (reads)
- `core::app::events::fn → core::agent::fn` (uses)
- `core::app::events::fn → core::board_link::msg::Msg` (uses)
- `core::app::events::fn → core::chat_input::composer_msg::Msg` (uses)
- `core::app::events::fn → core::docs::Docs` (reads)
- `core::app::events::fn → core::editor::Msg` (uses)
- `core::app::events::fn → core::hold::fn` (uses)
- `core::app::events::fn → core::hold::Msg` (uses)
- `core::app::events::fn → core::jobs::Msg` (uses)
- `core::app::events::fn → core::jobs::Out` (uses)
- `core::app::events::fn → core::link::cmd::Question` (uses)
- `core::app::events::fn → core::link::Msg` (uses)
- `core::app::events::fn → core::side_chats::names::fn` (uses)
- `core::app::events::fn → core::transcript::Msg` (uses)
- `core::app::events::fn → core::transcript::Out` (uses)
- `core::app::field_keys::fn → core::docs::Docs` (reads)
- `core::app::field_keys::fn → core::editor::kinds::Mode` (uses)
- `core::app::field_keys::fn → core::editor::Msg` (uses)
- `core::app::files::fn → core::docs::Docs` (reads)
- `core::app::files::fn → core::editor::kinds::Mode` (uses)
- `core::app::files::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::files::fn → core::editor::read::Msg` (uses)
- `core::app::files::fn → core::editor::Msg` (uses)
- `core::app::files::fn → core::editor::Out` (uses)
- `core::app::files::fn → core::hold::Msg` (uses)
- `core::app::files::fn → core::jobs::Msg` (uses)
- `core::app::files::fn → core::library::msg::News` (uses)
- `core::app::files::fn → core::recaps::Msg` (uses)
- `core::app::files::fn → core::titles::fn` (uses)
- `core::app::files::fn → core::writes::msg::Msg` (uses)
- `core::app::files::fn → core::writes::msg::Out` (uses)
- `core::app::files_apply::fn → core::docs::Docs` (reads)
- `core::app::files_apply::fn → core::editor::Out` (uses)
- `core::app::files_apply::fn → core::logs::Msg` (uses)
- `core::app::files_apply::fn → core::titles::Msg` (uses)
- `core::app::files_apply::fn → core::transcript::Msg` (uses)
- `core::app::files_apply::fn → core::writes::msg::Msg` (uses)
- `core::app::files_open::fn → core::chat_input::window::Msg` (uses)
- `core::app::files_open::fn → core::docs::Docs` (reads)
- `core::app::files_open::fn → core::editor::kinds::Mode` (uses)
- `core::app::files_open::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::files_open::fn → core::editor::read::Msg` (uses)
- `core::app::files_open::fn → core::editor::reader::fn` (uses)
- `core::app::files_open::fn → core::editor::reader_place::TextPlace` (uses)
- `core::app::find::fn → core::agent::Agent` (reads)
- `core::app::find::fn → core::docs::Docs` (reads)
- `core::app::find::fn → core::editor::kinds::Mode` (uses)
- `core::app::find::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::find::fn → core::editor::Msg` (uses)
- `core::app::find::fn → core::find::msg::Msg` (uses)
- `core::app::find::fn → core::find::msg::Out` (uses)
- `core::app::find::fn → core::hold::Msg` (uses)
- `core::app::find::fn → core::picker::ThemePicker` (reads)
- `core::app::find::fn → core::terms_io::choice::Msg` (uses)
- `core::app::fit::fn → core::docs::Docs` (reads)
- `core::app::fit::fn → core::editor::geometry::Geometry` (uses)
- `core::app::fit::fn → core::editor::kinds::Mode` (uses)
- `core::app::fit::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::fit::fn → core::editor::read::Msg` (uses)
- `core::app::fit::fn → core::editor::Msg` (uses)
- `core::app::fit::fn → core::terms_io::Msg` (uses)
- `core::app::fit::chat::fn → core::agent::Agent` (reads)
- `core::app::fit::chat::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::fit::chat::fn → core::transcript::laid::follow::fn` (uses)
- `core::app::fit::chat::fn → core::transcript::Msg` (uses)
- `core::app::fit::model::fn → core::docs::Docs` (reads)
- `core::app::fit::model::fn → core::editor::geometry::Geometry` (uses)
- `core::app::fit::model::fn → core::editor::geometry::Body` (uses)
- `core::app::fit::model::fn → core::editor::geometry::Change` (uses)
- `core::app::fit::model::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::fit::model::fn → core::editor::read::Msg` (uses)
- `core::app::fit::model::fn → core::editor::reader_place::TextPlace` (uses)
- `core::app::fit::model::fn → core::editor::Msg` (uses)
- `core::app::fit::place::fn → core::docs::Docs` (reads)
- `core::app::fit::place::fn → core::editor::geometry::Geometry` (reads, uses)
- `core::app::fit::place::fn → core::editor::geometry::column::Column` (reads)
- `core::app::fit::place::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::fit::place::fn → core::editor::read::Msg` (uses)
- `core::app::fit::place::fn → core::editor::reader_place::TextPlace` (reads, uses)
- `core::app::float::fn → core::docs::Docs` (reads)
- `core::app::float::fn → core::editor::kinds::Mode` (uses)
- `core::app::float::fn → core::editor::Msg` (uses)
- `core::app::forks::io::Then → core::side_chats::names::fn` (uses)
- `core::app::forks::io::fn → core::agent::Agent` (reads)
- `core::app::forks::io::fn → core::chat_input::composer_msg::Msg` (uses)
- `core::app::forks::io::fn → core::side_chats::fn` (uses)
- `core::app::forks::io::fn → core::side_chats::Msg` (uses)
- `core::app::forks::io::fn → core::side_chats::Out` (uses)
- `core::app::forks::fn → core::agent::Agent` (reads)
- `core::app::forks::fn → core::chat_input::composer_msg::Msg` (uses)
- `core::app::forks::fn → core::side_chats::names::fn` (uses)
- `core::app::forks::fn → core::side_chats::fn` (uses)
- `core::app::forks::fn → core::side_chats::Msg` (uses)
- `core::app::forks::fn → core::side_chats::Out` (uses)
- `core::app::forks::fn → core::transcript::thread::fn` (uses)
- `core::app::forks::fn → core::transcript::Msg` (uses)
- `core::app::fresh::fn → core::transcript::thread::fn` (uses)
- `core::app::fresh::fn → core::transcript::Msg` (uses)
- `core::app::chat_view::frozen::Kept → core::transcript::frozen::Msg` (uses)
- `core::app::chat_view::frozen::Kept → core::transcript::frozen::Frozen` (has, reads, uses)
- `core::app::chat_view::frozen::Kept → core::transcript::thread::Thread` (uses)
- `core::app::hold::fn → core::agent::Agent` (reads)
- `core::app::hold::fn → core::hold::Msg` (uses)
- `core::app::info::fn → core::agent::Agent` (reads)
- `core::app::info::fn → core::base_pick::BasePick` (reads)
- `core::app::info::fn → core::chat_input::composer::Composer` (uses)
- `core::app::info::fn → core::chat_input::composer_msg::Msg` (uses)
- `core::app::info::fn → core::docs::Docs` (reads)
- `core::app::info::fn → core::editor::kinds::Mode` (uses)
- `core::app::info::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::info::fn → core::picker::ThemePicker` (reads)
- `core::app::info::fn → core::transcript::thread::fn` (uses)
- `core::app::input::fn → core::agent::Agent` (reads)
- `core::app::input::fn → core::chat_input::composer_msg::Msg` (uses)
- `core::app::input::fn → core::docs::Docs` (reads)
- `core::app::input::fn → core::editor::kinds::Mode` (uses)
- `core::app::input::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::input::fn → core::jobs::Msg` (uses)
- `core::app::input::fn → core::key_seq::KeySeq` (reads)
- `core::app::input::fn → core::key_seq::Seq` (uses)
- `core::app::input::fn → core::picker::ThemePicker` (reads)
- `core::app::input::fn → core::recaps::Msg` (uses)
- `core::app::input::fn → core::terms_io::choice::Msg` (uses)
- `core::app::jobs::RecapJob → core::meta::Meta` (has)
- `core::app::jobs::RecapJob → core::titles::TitleJob` (has)
- `core::app::jumps::fn → core::docs::Docs` (reads)
- `core::app::jumps::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::jumps::fn → core::tabs::SessionMsg` (uses)
- `core::app::jumps::fn → core::tabs::Out` (uses)
- `core::app::library::fn → core::library::msg::Msg` (uses)
- `core::app::library::fn → core::library::out::Out` (uses)
- `core::app::library_said::fn → core::library::out::Out` (uses)
- `core::app::link_open::fn → core::agent::Agent` (reads)
- `core::app::link_open::fn → core::docs::Docs` (reads)
- `core::app::link_open::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::link_open::fn → core::editor::read::Msg` (uses)
- `core::app::lsp::fn → core::docs::Docs` (reads)
- `core::app::lsp::fn → core::lsp::shows::Shows` (uses)
- `core::app::lsp::fn → core::lsp::State` (uses)
- `core::app::lsp::fn → core::lsp::Lsp` (reads)
- `core::app::mouse::fn → core::agent::Agent` (reads)
- `core::app::mouse::fn → core::chat_input::composer::chip_view::chip_rows::ChipMove` (uses)
- `core::app::mouse::fn → core::chat_input::window::Msg` (uses)
- `core::app::mouse::fn → core::docs::Docs` (reads)
- `core::app::mouse::fn → core::editor::kinds::Mode` (uses)
- `core::app::mouse::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::mouse::fn → core::editor::read::Msg` (uses)
- `core::app::mouse::fn → core::editor::Msg` (uses)
- `core::app::mouse::fn → core::jobs::Msg` (uses)
- `core::app::mouse::fn → core::picker::ThemePicker` (reads)
- `core::app::mouse::fn → core::recaps::Msg` (uses)
- `core::app::mouse::fn → core::terms_io::Msg` (uses)
- `core::app::mouse::buttons::fn → core::terms_io::choice::Msg` (uses)
- `core::app::new::fn → core::board_link::msg::Msg` (uses)
- `core::app::new::fn → core::chat_input::pane::Msg` (uses)
- `core::app::new::fn → core::docs::Docs` (reads)
- `core::app::new::fn → core::jobs::Msg` (uses)
- `core::app::new::fn → core::link::Msg` (uses)
- `core::app::new::fn → core::logs::Msg` (uses)
- `core::app::new::fn → core::recaps::Msg` (uses)
- `core::app::new::fn → core::terms_io::terminals::Terminals` (uses)
- `core::app::note_tabs::fn → core::agent::Agent` (reads)
- `core::app::note_tabs::fn → core::docs::Docs` (reads)
- `core::app::note_tabs::fn → core::editor::kinds::Mode` (uses)
- `core::app::note_tabs::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::note_tabs::fn → core::picker::ThemePicker` (reads)
- `core::app::note_tabs::fn → core::tabs::Tabs` (uses)
- `core::app::note_tabs::fn → core::tabs::Msg` (uses)
- `core::app::note_tabs::fn → core::tabs::SessionMsg` (uses)
- `core::app::note_tabs::fn → core::tabs::Out` (uses)
- `core::app::note_tabs::fn → core::tabs::View` (uses)
- `core::app::overlays::fn → core::agent::Agent` (reads)
- `core::app::overlays::fn → core::base_pick::BasePick` (reads)
- `core::app::overlays::fn → core::codex_trust::CodexTrust` (reads)
- `core::app::overlays::fn → core::docs::Docs` (reads)
- `core::app::overlays::fn → core::picker::ThemePicker` (reads)
- `core::app::overlays::fn → core::syntax_ask::SyntaxAsk` (reads)
- `core::app::overlays::fn → core::tips::Tips` (reads)
- `core::app::overlays::fn → core::watch_limit::WatchLimit` (reads)
- `core::app::questions::fn → core::agent::Agent` (reads)
- `core::app::questions::fn → core::transcript::thread::fn` (uses)
- `core::app::questions::fn → core::transcript::thread::Thread` (uses)
- `core::app::questions::fn → core::transcript::Msg` (uses)
- `core::app::questions::fn → core::transcript::ask::Choice` (uses)
- `core::app::read::fn → core::agent::Agent` (reads)
- `core::app::read::fn → core::docs::Docs` (reads)
- `core::app::read::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::read::fn → core::editor::read::Msg` (uses)
- `core::app::read::fn → core::editor::Msg` (uses)
- `core::app::read::fn → core::editor::Out` (uses)
- `core::app::read::large::fn → core::docs::large::view::View` (uses)
- `core::app::read::large::fn → core::docs::Docs` (reads)
- `core::app::read::large::fn → core::editor::kinds::Mode` (uses)
- `core::app::read::large::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::say::fn → core::chat_input::composer_msg::Msg` (uses)
- `core::app::say::fn → core::docs::Docs` (reads)
- `core::app::say::fn → core::editor::kinds::Mode` (uses)
- `core::app::say::fn → core::editor::kinds::Say` (uses)
- `core::app::say::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::say::fn → core::editor::read::Msg` (uses)
- `core::app::say::fn → core::editor::Msg` (uses)
- `core::app::selection::fn → core::agent::Agent` (reads)
- `core::app::selection::fn → core::chat_input::composer_msg::Msg` (uses)
- `core::app::selection::fn → core::docs::Docs` (reads)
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
- `core::app::side_chat::fn → core::chat_input::composer_msg::Msg` (uses)
- `core::app::side_chat::fn → core::side_chats::names::fn` (uses)
- `core::app::side_chat::fn → core::side_chats::fn` (uses)
- `core::app::side_chat::fn → core::side_chats::Msg` (uses)
- `core::app::side_chat::fn → core::side_chats::Out` (uses)
- `core::app::side_chat::fn → core::transcript::thread::fn` (uses)
- `core::app::side_chat::fn → core::transcript::Msg` (uses)
- `core::app::side_chat::fn → core::transcript::Out` (uses)
- `core::app::side_chat::keys::fn → core::agent::Agent` (reads)
- `core::app::side_chat::keys::fn → core::side_chats::names::fn` (uses)
- `core::app::side_chat::keys::fn → core::side_chats::Msg` (uses)
- `core::app::side_info::fn → core::agent::Agent` (reads)
- `core::app::side_info::fn → core::side_chats::names::fn` (uses)
- `core::app::side_info::fn → core::transcript::thread::fn` (uses)
- `core::app::spec::fn → core::agent::Agent` (reads)
- `core::app::spec::fn → core::chat_input::composer_msg::Msg` (uses)
- `core::app::spec::fn → core::docs::Docs` (reads)
- `core::app::spec::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::spec::fn → core::terms_io::choice::Msg` (uses)
- `core::app::spec::fn → core::titles::Msg` (uses)
- `core::app::spec::fn → core::transcript::thread::fn` (uses)
- `core::app::step::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::steps::fn → core::agent::Agent` (reads)
- `core::app::steps::fn → core::chat_input::composer_msg::Msg` (uses)
- `core::app::steps::fn → core::docs::Docs` (reads)
- `core::app::steps::fn → core::transcript::Msg` (uses)
- `core::app::steps::View → core::editor::kinds::Mode` (has)
- `core::app::sub::Sub → core::board_link::BoardWatch` (has)
- `core::app::sub::Sub → core::lsp::Wanted` (has)
- `core::app::sub::fn → core::agent::Agent` (reads)
- `core::app::syntax_question::fn → core::agent::Agent` (reads)
- `core::app::syntax_question::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::syntax_question::fn → core::syntax_ask::SyntaxAsk` (reads)
- `core::app::note_tabs::colors::fn → core::docs::Docs` (reads)
- `core::app::note_tabs::colors::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::note_tabs::colors::fn → core::tabs::SessionMsg` (uses)
- `core::app::note_tabs::colors::fn → core::tabs::whose::Whose` (uses)
- `core::app::note_tabs::colors::fn → core::tabs::whose::Files` (uses)
- `core::app::note_tabs::colors::fn → core::tabs::whose::Msg` (uses)
- `core::app::tasks::fn → core::docs::Docs` (reads)
- `core::app::tasks::fn → core::editor::kinds::Mode` (uses)
- `core::app::tasks::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::tasks::fn → core::editor::Msg` (uses)
- `core::app::terminal::fn → core::agent::Agent` (reads)
- `core::app::terminal::fn → core::chat_input::composer_msg::Msg` (uses)
- `core::app::terminal::fn → core::docs::Docs` (reads)
- `core::app::terminal::fn → core::editor::kinds::Mode` (uses)
- `core::app::terminal::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::terminal::fn → core::editor::Msg` (uses)
- `core::app::terminal::fn → core::picker::ThemePicker` (reads)
- `core::app::terminal::fn → core::terms_io::choice::Msg` (uses)
- `core::app::terminal::fn → core::terms_io::Msg` (uses)
- `core::app::terminal_mouse::fn → core::agent::Agent` (reads)
- `core::app::terminal_mouse::fn → core::picker::ThemePicker` (reads)
- `core::app::terminal_mouse::fn → core::terms_io::Msg` (uses)
- `core::app::chip_keys::tools::fn → core::agent::Agent` (reads)
- `core::app::chip_keys::tools::fn → core::chat_input::tools::Msg` (uses)
- `core::app::chip_keys::tools::fn → core::chat_input::window::Msg` (uses)
- `core::app::chip_keys::tools::fn → core::docs::Docs` (reads)
- `core::app::chip_keys::tools::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::chip_keys::tools::fn → core::transcript::thread::fn` (uses)
- `core::app::transcript_keys::fn → core::chat_input::composer_msg::Msg` (uses)
- `core::app::transcript_mouse::fn → core::agent::Agent` (reads)
- `core::app::chat_view::transcript::places::Places → core::transcript::laid::RowPlace` (has)
- `core::app::tree::fn → core::docs::Docs` (reads)
- `core::app::tree::fn → core::tree::msg::Msg` (uses)
- `core::app::tree::fn → core::tree::msg::Out` (uses)
- `core::app::undo::fn → core::chat_input::composer_msg::Msg` (uses)
- `core::app::undo::fn → core::docs::Docs` (reads)
- `core::app::undo::fn → core::editor::Msg` (uses)
- `core::app::undo::fn → core::editor::Out` (uses)
- `core::app::undo::fn → core::writes::msg::Msg` (uses)
- `core::app::undo::fn → core::writes::msg::Out` (uses)
- `core::app::version::fn → core::docs::Docs` (reads)
- `core::app::version::fn → core::editor::kinds::Mode` (uses)
- `core::app::wake::fn → core::agent::Agent` (reads)
- `core::app::wake::fn → core::attention::Attention` (reads)
- `core::app::wake::fn → core::background::Background` (reads)
- `core::app::wake::fn → core::chat_input::pane::Msg` (uses)
- `core::app::wake::fn → core::docs::Docs` (reads)
- `core::app::wake::fn → core::editor::kinds::Mode` (uses)
- `core::app::wake::fn → core::hold::fn` (uses)
- `core::app::wake::fn → core::status::Status` (reads)
- `core::app::wake::fn → core::transcript::lay::after::fn` (uses)
- `core::app::watch_limit::fn → core::agent::Agent` (reads)
- `core::app::watch_limit::fn → core::terms_io::choice::Msg` (uses)
- `core::app::work::fn → core::chat_input::composer_msg::Msg` (uses)
- `core::app::work::fn → core::docs::Docs` (reads)
- `core::app::work::fn → core::editor::kinds::Mode` (uses)
- `core::app::work::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::work::fn → core::jobs::Msg` (uses)
- `core::app::work::fn → core::recaps::Msg` (uses)
- `core::app::work::fn → core::work::msg::Msg` (uses)
- `core::app::work::fn → core::work::msg::Out` (uses)
- `core::app::work::image_names::fn → core::agent::Agent` (reads)
- `core::app::work::image_names::fn → core::images::Msg` (uses)
- `core::app::work::meta::fn → core::docs::Docs` (reads)
- `core::app::work::meta::fn → core::jobs::Msg` (uses)
- `core::app::work::meta::fn → core::meta::fn` (uses)
- `core::app::work::meta::fn → core::meta::Msg` (uses)
- `core::app::work::meta::fn → core::meta::Out` (uses)
- `core::app::work::meta::fn → core::meta::Meta` (uses)
- `core::app::work::names::fn → core::agent::Agent` (reads)
- `core::app::work::names::fn → core::jobs::Msg` (uses)
- `core::app::work::names::fn → core::link::cmd::Question` (uses)
- `core::app::work::names::fn → core::names::fn` (uses)
- `core::app::work::names::fn → core::names::Msg` (uses)
- `core::app::work::names::fn → core::names::Out` (uses)
- `core::app::work::names::fn → core::transcript::thread::fn` (uses)
- `core::app::work::names::fn → core::transcript::Msg` (uses)
- `core::app::work::recap::fn → core::agent::Agent` (reads)
- `core::app::work::recap::fn → core::docs::Docs` (reads)
- `core::app::work::recap::fn → core::jobs::Msg` (uses)
- `core::app::work::recap::fn → core::meta::Msg` (uses)
- `core::app::work::recap::fn → core::recaps::Msg` (uses)
- `core::app::work::recap::fn → core::reviews::Msg` (uses)
- `core::app::work::review::fn → core::agent::Agent` (reads)
- `core::app::work::review::fn → core::docs::Docs` (reads)
- `core::app::work::review::fn → core::editor::kinds::Mode` (uses)
- `core::app::work::review::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::work::review::fn → core::jobs::Msg` (uses)
- `core::app::work::review::fn → core::reviews::Review` (uses)
- `core::app::work::review::fn → core::reviews::Msg` (uses)
- `core::app::work::review::fn → core::reviews::Out` (uses)
- `core::app::work::title::fn → core::agent::Agent` (reads)
- `core::app::work::title::fn → core::docs::Docs` (reads)
- `core::app::work::title::fn → core::editor::Msg` (uses)
- `core::app::work::title::fn → core::jobs::Msg` (uses)
- `core::app::work::title::fn → core::link::cmd::Question` (uses)
- `core::app::work::title::fn → core::meta::fn` (uses)
- `core::app::work::title::fn → core::titles::fn` (uses)
- `core::app::work::title::fn → core::titles::TitleJob` (reads, uses)
- `core::app::work::title::fn → core::titles::Msg` (uses)
- `core::app::work::title::fn → core::titles::Out` (uses)
- `core::app::worktree::fn → core::agent::Agent` (reads)
- `core::app::worktree::fn → core::docs::Docs` (reads)
- `core::app::worktree::fn → core::jobs::Msg` (uses)
- `core::app::worktree::fn → core::transcript::thread::fn` (uses)
- `core::app::write::fn → core::docs::Docs` (reads)
- `core::app::write::fn → core::editor::Msg` (uses)
- `core::app::write::fn → core::editor::Out` (uses)
- `core::app::write_large::fn → core::docs::large::draft::Waiting` (reads)
- `core::app::write_large::fn → core::docs::large::editing::fn` (uses)
- `core::app::write_large::fn → core::docs::large::owner::Large` (uses)
- `core::app::write_large::fn → core::docs::Docs` (reads)
- `core::app::write_rows::fn → core::docs::Docs` (reads)
- `core::app::write_rows::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::write_rows::fn → core::editor::Msg` (uses)
- `core::docs::cmd::Cmd → core::app::task::Task` (uses)
- `core::docs::large::view::View → core::editor::reader::fn` (uses)
- `core::docs::library_feed::fn → core::library::msg::News` (uses)
- `core::docs::loads::fn → core::app::task::Task` (uses)
- `core::docs::loads::fn → core::editor::fn` (uses)
- `core::docs::loads::fn → core::library::Library` (reads)
- `core::docs::loads::fn → core::writes::Writes` (reads)
- `core::docs::Docs → core::app::cmd::Cmd` (uses)
- `core::docs::Docs → core::conflicts::view::View` (uses)
- `core::docs::Docs → core::conflicts::Conflicts` (reads)
- `core::docs::Docs → core::editor::read::fn` (uses)
- `core::docs::Docs → core::editor::writer::Writer` (reads)
- `core::docs::Docs → core::editor::fn` (uses)
- `core::docs::Docs → core::find::view::View` (uses)
- `core::docs::Docs → core::library::msg::News` (uses)
- `core::docs::Docs → core::library::view::View` (uses)
- `core::docs::Docs → core::library::Library` (reads)
- `core::docs::Docs → core::tabs::sessions::Sessions` (reads)
- `core::docs::Docs → core::tree::view::View` (uses)
- `core::docs::Docs → core::work::view::View` (uses)
- `core::docs::Docs → core::writes::Writes` (reads)
- `core::docs::Msg → core::editor::read::Msg` (has)
- `core::docs::News → core::library::msg::News` (has, uses)
- `core::docs::Out → core::app::cmd::Cmd` (has)
- `core::docs::Out → core::app::task::Task` (has)
- `core::editor::geometry::fn → core::ui::memo::fn` (uses)
- `core::editor::writer::Writer → core::ui::memo::fn` (uses)
- `core::jobs::Jobs → core::app::jobs::RecapJob` (has, uses)
- `core::jobs::Jobs → core::recaps::Recaps` (reads)
- `core::jobs::Msg → core::app::jobs::RecapJob` (has)
- `core::jobs::Out → core::app::jobs::RecapJob` (has)
- `core::transcript::lay::fn → core::ui::memo::fn` (uses)
- `core::ui::back_button::fn → core::docs::Docs` (reads)
- `core::ui::back_button::fn → core::editor::kinds::Mode` (uses)
- `core::ui::background::fn → core::background::Background` (reads)
- `core::ui::base_pick::fn → core::base_pick::window::Stage` (uses)
- `core::ui::base_pick::fn → core::base_pick::window::Window` (uses)
- `core::ui::caret::fn → core::docs::Docs` (reads)
- `core::ui::caret::fn → core::editor::writer::pass::Pass` (uses)
- `core::ui::chat::fn → core::agent::Agent` (reads)
- `core::ui::chat::fn → core::editor::writer::pass::Pass` (uses)
- `core::ui::chat_input::fn → core::docs::Docs` (reads)
- `core::ui::chat_plan::fn → core::agent::Agent` (reads)
- `core::ui::chip_view::fn → core::chat_input::composer::chip_view::ChipView` (uses)
- `core::ui::chip_view::fn → core::editor::writer::pass::Pass` (uses)
- `core::ui::cli::fn → core::agent::Agent` (reads)
- `core::ui::cli::fn → core::background::Background` (reads)
- `core::ui::cli::fn → core::transcript::thread::fn` (uses)
- `core::ui::code_hover::fn → core::docs::Docs` (reads)
- `core::ui::conflict::fn → core::conflicts::text::Row` (uses)
- `core::ui::conflict::fn → core::conflicts::view::fn` (uses)
- `core::ui::conflict::fn → core::docs::Docs` (reads)
- `core::ui::delta_pane::fn → core::docs::Docs` (reads)
- `core::ui::find::fn → core::docs::Docs` (reads)
- `core::ui::find::fn → core::editor::writer::pass::Pass` (uses)
- `core::ui::find::fn → core::find::view::Row` (reads, uses)
- `core::ui::find_query::fn → core::docs::Docs` (reads)
- `core::ui::find_symbols::fn → core::docs::Docs` (reads)
- `core::ui::float::fn → core::docs::Docs` (reads)
- `core::ui::float::fn → core::editor::writer::pass::Pass` (uses)
- `core::ui::frame::Frame → core::editor::writer::pass::Pass` (has)
- `core::ui::layers::fn → core::docs::Docs` (reads)
- `core::ui::layers::fn → core::editor::writer::pass::Pass` (uses)
- `core::ui::layout::fn → core::agent::Agent` (reads)
- `core::ui::layout::fn → core::attention::Attention` (reads)
- `core::ui::layout::fn → core::docs::Docs` (reads)
- `core::ui::layout::fn → core::editor::kinds::Mode` (uses)
- `core::ui::layout::fn → core::version::Update` (reads)
- `core::ui::fn → core::docs::Docs` (reads)
- `core::ui::fn → core::editor::writer::pass::Pass` (uses)
- `core::ui::overlays::fn → core::docs::Docs` (reads)
- `core::ui::overlays::fn → core::editor::writer::pass::Pass` (uses)
- `core::ui::read::fn → core::docs::Docs` (reads)
- `core::ui::read::fn → core::editor::writer::pass::Pass` (uses)
- `core::ui::read_head::fn → core::agent::Agent` (reads)
- `core::ui::read_large::fn → core::docs::large::Row` (uses)
- `core::ui::read_large::fn → core::docs::Docs` (reads)
- `core::ui::read_large::fn → core::editor::kinds::Mode` (uses)
- `core::ui::read_marks::fn → core::editor::reader::Reader` (uses)
- `core::ui::read_plan::fn → core::docs::Docs` (reads)
- `core::ui::read_plan::fn → core::editor::geometry::Geometry` (uses)
- `core::ui::read_plan::fn → core::editor::writer::pass::Pass` (uses)
- `core::ui::rekey::fn → core::rekey::view::Look` (uses)
- `core::ui::review::fn → core::agent::Agent` (reads)
- `core::ui::screen::fn → core::agent::Agent` (reads)
- `core::ui::screen::fn → core::docs::Docs` (reads)
- `core::ui::screen::fn → core::editor::writer::pass::Pass` (uses)
- `core::ui::side_tabs::fn → core::agent::Agent` (reads)
- `core::ui::status::fn → core::agent::Agent` (reads)
- `core::ui::status::fn → core::docs::Docs` (reads)
- `core::ui::status::fn → core::editor::kinds::Mode` (uses)
- `core::ui::status::fn → core::library::prompt::FilePrompt` (uses)
- `core::ui::status::fn → core::tips::Tips` (reads)
- `core::ui::tab_row::fn → core::lsp::shows::Shows` (uses)
- `core::ui::tab_row::fn → core::tabs::whose::Whose` (uses)
- `core::ui::tab_row::fn → core::transcript::lay::after::fn` (uses)
- `core::ui::thread::fn → core::agent::Agent` (reads)
- `core::ui::thread_chips::themed::fn → core::transcript::lay::chips::fn` (uses)
- `core::ui::tips::fn → core::tips::fn` (uses)
- `core::ui::tree::fn → core::agent::Agent` (reads)
- `core::ui::tree::fn → core::docs::Docs` (reads)
- `core::ui::tree::fn → core::tree::view::View` (reads, uses)
- `core::ui::tree_strip::fn → core::docs::Docs` (reads)
- `core::ui::write::fn → core::agent::Agent` (reads)
- `core::ui::write::fn → core::docs::Docs` (reads)
- `core::ui::write::fn → core::editor::writer::pass::Pass` (uses)
- `core::ui::write::write_shown::fn → core::docs::Docs` (reads)
- `core::ui::write::write_shown::fn → core::editor::writer::pass::Pass` (uses)

### `graph_split_structs`

- `agent::acp::Shared` (LCOM4 2: {agent_commands, emit, emit_commands, forget, intercept, options, settings_of} {key_of})
- `atomic::in_place::Locked` (LCOM4 2: {back_up, backup_there, choose_backup, choose_backup_with, choose_file, choose_file_with, drop_backup, half_written, keep_beside, keep_beside_with, name_backup, read, shown, versions, write, write_with} {drop})
- `bin::zendo-mock-lsp::script::Script` (LCOM4 2: {capabilities} {result})
- `board::journal::Journal` (LCOM4 2: {alive, append, append_lines, beat, beat_path, beats, claim, compact, compact_locked, dir, land, last_beat, lock, now, path, read, read_from, read_since, stamp, state, transact, transact_lines, unbeat, write_locked} {with_limit})
- `core::app::commands::Commands` (LCOM4 3: {copy} {into_vec} {push})
- `core::app::shown::Shown` (LCOM4 6: {after_row, around, asks, block_at, blocks_in, clock, is_empty, item_rows, last_text, len, new_below, of, part_at, place_of, row_of, rows_of, source_at, step_at, text, texts, window, with_laid} {drawn} {keyed} {laying} {lit} {named})
- `core::app::chat_view::transcript::Transcript` (LCOM4 2: {block, cursor, drag_to, enter_at, focus, go_to_end, go_to_last_text, key, marked, move_col, move_rows, move_word, on, place, places, put, row_text, selecting, selection, set_free, show_rows, soft_stop, space, table, text, unselect} {step_at})
- `core::base_pick::window::Window` (LCOM4 3: {check, dir, fetch, stage, waits} {chosen, complete, field, loading, rows, selected, step, typed} {note})
- `core::docs::large::draft::Base` (LCOM4 3: {block} {stamp} {sums})
- `core::docs::large::view::View` (LCOM4 3: {doc} {follow, forget, lines, missed, moved, row, top, wheel} {path})
- `core::docs::moves::Moves` (LCOM4 2: {answered, any, asked, from, goes_to, goes_under, held_after, held_over, held_writes, hold, last_name, now, rebase, release, sent_source, source_of, to, writes_after, writes_back} {tree_move, tree_under})
- `core::editor::geometry::Document` (LCOM4 4: {annotate, comment, generation, geometries, geometry, head, head_rows, kept, key, live, live_renders, reannotated, relive, renders, reserve, with_live} {body} {path} {version})
- `core::editor::writer::Writer` (LCOM4 3: {active, active_mut, annotated, annotations_asked, annotations_moved, ask_annotations, change_document, commented, document, drop_document, editor_mut, end_asks, external, float, geometries, held, held_hash, hold, holding, keep_saved, live_document, live_renders, moved, not_saved, not_written, on_screen, open_float, place_float, rebase, renders, saved, set_asks_external, set_mode, start_held, start_new, start_on, take, take_blocks, take_float, touch, unsaved_of, view_mut, write_document, written_docs, written_mut} {asks_external, editor, file, float_number, idle, last_edit, mode, path, saved_at, seen, view} {end_say, say, start_say})
- `core::find::symbols::Symbols` (LCOM4 2: {deps, from, rows, title, update, waits} {session})
- `core::hold::Hold` (LCOM4 3: {n} {pressed} {stopped})
- `core::library::disk::Watch` (LCOM4 2: {again, take_again} {busy, seen})
- `core::rekey::KeyFloat` (LCOM4 7: {choice} {first} {from_model} {message} {opened} {suggestions} {target})
- `core::shared::items::Items` (LCOM4 2: {append, at, change, change_last, change_sized, changed, changed_since, changes_since, command_before, fronts, get, index, insert, is_empty, iter, iter_from, last, last_change, last_question, last_user, len, name_from, new_conversation, open_tools, place, push, running_run, shared, stamp, stamps, to_vec, told, tool} {number})
- `core::shared::At` (LCOM4 2: {since} {today})
- `core::side_chats::Side` (LCOM4 4: {fork, label, name, name_by} {input} {key} {waits})
- `core::terms_io::terminals::Terminals` (LCOM4 6: {alternate, answered, busy, choose, close_ended, count, env, failed, finished, fit, forget_ask, fork_slot, free_terminal, fresh_for_quit, in_pane, messages, news, open, open_shell, pane, paste, pending, pid, put, quit_waits, resize, resize_pane, result, results, running, running_fork, screens, scroll, shell_env, shown, slot, slot_of_fork, started, state, stop_all, text, tick, touch, view, with_screen, write, zendo_id} {born} {command} {pressed} {quit_asked} {with_programs})
- `core::tips::Tips` (LCOM4 5: {config} {off, open, update} {picked} {status, tip} {with_config})
- `core::transcript::laid::memory::Memory` (LCOM4 2: {emptied} {gone})
- `core::transcript::thread::Thread` (LCOM4 2: {after_new, primed_for_next, question_waits, sent_lately, sent_lately_for_next, waiting} {asking, fit, follow, laid, push, settle})
- `core::transcript::threads::Threads` (LCOM4 2: {busy, cycle, entry, follow, get, get_mut, index, keys, remove, rename, values, values_mut} {number})
- `core::ui::frame::Frame` (LCOM4 3: {buttons, chips, clear_buttons, clear_pane_buttons, clear_places, cover, hits, questions} {decor} {now})
- `core::ui::screen::ScreenLayout` (LCOM4 2: {editor_area, main, note_area, pane, panes, rows, terminal_size} {layer})
- `core::ui::write::write_shown::WriteRows` (LCOM4 3: {cursor_span} {line_row} {row})
- `docs::find_rules::FindRules` (LCOM4 3: {excluded, included, verdicts} {order} {page, rank_by_path, rank_by_text})
- `docs::notes::Store` (LCOM4 2: {load_all, load_all_busy, path_for} {rel})
- `docs::tree::listing::Node` (LCOM4 2: {at} {flatten, rows})
- `docs::tree::Tree` (LCOM4 3: {ask, base_name, base_names, base_of, can_show, change, changes, changes_dir, collapse_all, drop_changes, error, expand_all, files, filter_label, found, group_files, group_rows, inputs, make_rows, moved_here, named, need, next_view, notes_rows, own_moves, project_head, reveal, reveal_later, rows, said_of_selected, scan, scan_in, scanned, section_of, section_rows, set_base, set_own_moves, settle, shown_base, stale, stale_at, structured, take_changes, toggle, views, want, watched, worktree_rows} {scanning} {walking})
- `lsp::programs::System` (LCOM4 2: {check} {install})
- `music::Control` (LCOM4 3: {chimes} {failed, open, report} {playing})
- `music::synth::dsp::Env` (LCOM4 2: {active, busy, tick} {hit, start})
- `runtime::driver::Driver` (LCOM4 6: {alone, arrange, asks_now, attention_msg, bg_msg, clip, commands_of, composer, decor, deref, docs_msg, draw, draw_alone, draw_at, drawn_at, edge_scroll, editor, end_telemetry, ended_of, files, finish_at, freeze, input, input_at, look, look_at_board, move_asked, music_msg, next_message, now, on_agent, on_focus, on_key, on_mouse, on_paste, pass, perform, perform_now, place_of, poll_find, poll_terminals, reader, scan_background_now, scan_if_due, screen, send, send_at, set_opener, set_telemetry, settle, settle_at, settle_find, settle_quit, step, stop_agent, take_clip, take_messages, telemetry, telemetry_mut, terminal_printed, terminal_text, tick, titles_read, tree, waiting, went_to} {open_shell} {stop_all} {term_put} {term_write} {transcript})
- `runtime::find::worker::Worker` (LCOM4 3: {close, more, search, stop, walk} {halt} {poll, wait})
- `runtime::frames::Slot` (LCOM4 2: {close, lock, put, put_bytes, take} {write})
- `runtime::frames::Bytes` (LCOM4 2: {flush} {write})
- `runtime::terminal::frame::Writes` (LCOM4 2: {built, wrote} {drawn})
- `runtime::tree_walk::Walk` (LCOM4 2: {again, all, builder, folder, keeps, walk} {dirs})
- `runtime::tty::Tty` (LCOM4 2: {flush} {write})
- `session::codex_hooks::Hook` (LCOM4 2: {arg, hash} {key})
- `session::pty::Cli` (LCOM4 5: {busy_now, drop, foreground, master_file, pid, printed, resize, scroll, stop, with_recorder, with_screen, write} {id} {last_output} {want_ready} {watch})
- `setup::config::agent_env::AgentEnv` (LCOM4 2: {agents_error, sources} {shell_vars})
- `setup::config::UserConfig` (LCOM4 8: {copy} {edited, save_changes} {hint_model} {keymap, keymap_file, keymap_file_in, keymap_in, keymap_path} {name_model} {notes_repo, notes_repo_mut} {save_to} {stats})
- `setup::config::profile::Profile` (LCOM4 3: {command, entry_path, install_dir, installed, installed_version} {handoff_command} {names})
- `setup::config::read::Reader` (LCOM4 2: {add_to_row, block, block_key, problem, settings, take, torn} {lines_of_settings})
- `setup::config::trust_save::Record` (LCOM4 3: {fields, is} {inline} {table})
- `setup::doctor::lsp::Place` (LCOM4 2: {detected} {show})
- `setup::doctor::Out` (LCOM4 3: {fail, hint, line, more, ok, print, warn} {head} {paint})
- `setup::state::State` (LCOM4 3: {file} {forget_note, move_note, session, set_session, take_session} {text})
- `setup::sync::syncer::Worker` (LCOM4 2: {last, set, state, step, who} {with_locks})
- `tea_demo::core::app::save::Save` (LCOM4 2: {conflict} {failed, written})
- `tea_demo::core::board::tile::Tile` (LCOM4 2: {area, hue, update} {id})
- `telemetry::Telemetry` (LCOM4 3: {dir} {due, finish, finish_until, measure, record, send, tick, waiting} {every})
- `text::decor::text::Chunks` (LCOM4 2: {fmt} {hashes, line, redo})
- `text::highlight::Carry` (LCOM4 2: {generation, line, run} {pieces, pieces_with})
- `text::ink::Ink` (LCOM4 2: {bg, bold, crossed, fg, italic, on_page, style, underlined} {chip})
- `text::ink::Row` (LCOM4 2: {filled, insert, lead, line, on_page, pieces, width, with_clock, with_kinds} {with_places})
- `text::loglets::Loglets` (LCOM4 2: {fmt, get, into_docs, is_empty, len} {text})
- `text::markdown::kept::Kept` (LCOM4 2: {anchor_rows, annotate, annotation_at, annotations, apply, begin, block, block_count, block_of_line, block_of_word, block_rows, blocks_in, by_block, changed, code_part_end, code_rows, code_rows_in, code_runs, comment, comment_head, comments, count_parts, count_tail, counted, counts_changed, current_in, edges_same, edits, extend, fence_end, fences_from, finish, first_block, front_end, front_lines, is_code, keep_tail, kept_from, kept_tail, limit_now, line_count, line_run, lit_before, lit_block, live, next_changed, note_rows_in, note_tags, noted, notes_at, notes_of, now, open, own_changed, part, place_of_row, prefix, push_raw, put, put_spare, refence, rehash, rekey, rekeyed, remade, remade_now, remade_since, render, render_lit, render_stale, renders, reserve, restack, restate, resume, rewrap, row_of_line, row_of_place, rows, rows_in, run_hashes, run_of, run_text, share_owned, shift_docs, shift_notes, shifts, show_annotations, show_comments, shows_comment, skim_above, skim_before, skim_part, skim_rest, skim_to, skims, source, spared, stale, start_of, starts, state_at, sums, tags, tags_from, tags_moved, text, text_rows, text_rows_in, totals, touch, unrender, update, update_lines, view, walk, walk_change, walk_from, widened, width, window, window_at, words, wrap, wrapped_in} {id, named})
- `text::markdown::split::Parse` (LCOM4 3: {after_code, is_doc} {is_code} {light})
- `text::shared::Shared` (LCOM4 6: {and_new_line, capacity, deref, lines, place, reuse, start, trim_new_lines} {as_ref} {as_str} {eq} {fmt} {serialize})

### `graph_foreign_reads`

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
- `core::app::chat_view::ChatView → core::transcript::threads::Threads` (reads)
- `core::app::chat_view::fn → core::transcript::threads::Threads` (reads)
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
- `core::app::code_nav::hover::fn → core::agent::Agent` (reads)
- `core::app::code_nav::hover::fn → core::attention::Attention` (reads)
- `core::app::code_nav::hover::fn → core::docs::Docs` (reads)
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
- `core::app::code_nav::search::fn → core::docs::Docs` (reads)
- `core::app::code_nav::search::fn → lsp::answers::Place` (reads)
- `core::app::code_nav::search::fn → setup::state::State` (reads)
- `core::app::cli::codex_keys::fn → keys::Keymap` (reads)
- `core::app::conflict::fn → core::agent::Agent` (reads)
- `core::app::conflict::fn → core::docs::Docs` (reads)
- `core::app::conflict::fn → keys::Keymap` (reads)
- `core::app::count::fn → core::agent::Agent` (reads)
- `core::app::count::fn → core::docs::Docs` (reads)
- `core::app::count::fn → responsiveness::Responsiveness` (reads)
- `core::app::cursor_map::fn → core::docs::Docs` (reads)
- `core::app::date_keys::fn → keys::Keymap` (reads)
- `core::app::decor_ask::fn → core::agent::Agent` (reads)
- `core::app::decor_ask::fn → core::docs::Docs` (reads)
- `core::app::delta::fn → core::docs::Docs` (reads)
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
- `core::app::find::fn → core::agent::Agent` (reads)
- `core::app::find::fn → core::docs::Docs` (reads)
- `core::app::find::fn → core::picker::ThemePicker` (reads)
- `core::app::find::fn → keys::Keymap` (reads)
- `core::app::find::fn → setup::config::agent_env::AgentEnv` (reads)
- `core::app::find::fn → setup::config::UserConfig` (reads)
- `core::app::find::fn → setup::state::State` (reads)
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
- `core::app::forks::io::fn → core::agent::Agent` (reads)
- `core::app::forks::fn → core::agent::Agent` (reads)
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
- `core::app::modes::fn → keys::Keymap` (reads)
- `core::app::modes::fn → setup::state::State` (reads)
- `core::app::mouse::fn → core::agent::Agent` (reads)
- `core::app::mouse::fn → core::docs::Docs` (reads)
- `core::app::mouse::fn → core::picker::ThemePicker` (reads)
- `core::app::mouse::fn → setup::state::State` (reads)
- `core::app::music::fn → keys::Keymap` (reads)
- `core::app::music::fn → setup::config::agent_env::AgentEnv` (reads)
- `core::app::new::fn → core::docs::Docs` (reads)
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
- `core::app::overlays::fn → setup::state::State` (reads)
- `core::app::questions::fn → core::agent::Agent` (reads)
- `core::app::questions::fn → keys::Keymap` (reads)
- `core::app::read::fn → core::agent::Agent` (reads)
- `core::app::read::fn → core::docs::Docs` (reads)
- `core::app::read::fn → setup::state::State` (reads)
- `core::app::read::large::fn → core::docs::Docs` (reads)
- `core::app::rekey::fn → setup::config::agent_env::AgentEnv` (reads)
- `core::app::say::fn → core::docs::Docs` (reads)
- `core::app::selection::fn → core::agent::Agent` (reads)
- `core::app::selection::fn → core::docs::Docs` (reads)
- `core::app::selection::fn → core::picker::ThemePicker` (reads)
- `core::app::selection::fn → keys::Keymap` (reads)
- `core::app::selection::fn → text::select::Selection` (reads)
- `core::app::shown::fn → core::transcript::lay::ItemInks` (reads)
- `core::app::side_chat::fn → core::agent::Agent` (reads)
- `core::app::side_chat::fn → setup::state::State` (reads)
- `core::app::side_chat::keys::fn → core::agent::Agent` (reads)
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
- `core::app::tips::fn → setup::config::agent_env::AgentEnv` (reads)
- `core::app::chip_keys::tools::fn → core::agent::Agent` (reads)
- `core::app::chip_keys::tools::fn → core::docs::Docs` (reads)
- `core::app::chat_view::transcript::Transcript → text::softstop::SoftStop` (reads)
- `core::app::transcript_mouse::fn → core::agent::Agent` (reads)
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
- `core::app::watch_limit::fn → keys::Keymap` (reads)
- `core::app::work::fn → core::docs::Docs` (reads)
- `core::app::work::fn → setup::state::State` (reads)
- `core::app::work::image_names::fn → core::agent::Agent` (reads)
- `core::app::work::meta::fn → core::docs::Docs` (reads)
- `core::app::work::names::fn → core::agent::Agent` (reads)
- `core::app::work::names::fn → setup::state::State` (reads)
- `core::app::work::recap::fn → core::agent::Agent` (reads)
- `core::app::work::recap::fn → core::docs::Docs` (reads)
- `core::app::work::recap::fn → setup::state::State` (reads)
- `core::app::work::review::fn → core::agent::Agent` (reads)
- `core::app::work::review::fn → core::docs::Docs` (reads)
- `core::app::work::review::fn → keys::Keymap` (reads)
- `core::app::work::title::fn → core::agent::Agent` (reads)
- `core::app::work::title::fn → core::docs::Docs` (reads)
- `core::app::work::title::fn → core::titles::TitleJob` (reads)
- `core::app::worktree::fn → core::agent::Agent` (reads)
- `core::app::worktree::fn → core::docs::Docs` (reads)
- `core::app::worktree::fn → keys::Keymap` (reads)
- `core::app::worktree::fn → setup::state::State` (reads)
- `core::app::write::fn → core::docs::Docs` (reads)
- `core::app::write::fn → keys::Keymap` (reads)
- `core::app::write_large::fn → core::docs::large::draft::Waiting` (reads)
- `core::app::write_large::fn → core::docs::Docs` (reads)
- `core::app::write_rows::fn → core::docs::Docs` (reads)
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
- `core::docs::loads::fn → core::library::Library` (reads)
- `core::docs::loads::fn → core::writes::Writes` (reads)
- `core::docs::Docs → core::conflicts::Conflicts` (reads)
- `core::docs::Docs → core::editor::writer::Writer` (reads)
- `core::docs::Docs → core::library::Library` (reads)
- `core::docs::Docs → core::tabs::sessions::Sessions` (reads)
- `core::docs::Docs → core::writes::Writes` (reads)
- `core::editor::edits::fn → text::editor::Editor` (reads)
- `core::editor::geometry::Document → text::markdown::kept::Kept` (reads)
- `core::editor::geometry::make::fn → text::markdown::kept::sums::Remade` (reads)
- `core::editor::reader::Reader → text::softstop::SoftStop` (reads)
- `core::editor::writer::Writer → text::editor::Editor` (reads)
- `core::find::Find → docs::find_rules::Order` (reads)
- `core::find::Find → docs::find_rules::FindRules` (reads)
- `core::find::Find → text::field::Field` (reads)
- `core::jobs::Jobs → core::recaps::Recaps` (reads)
- `core::library::Library → docs::disk::Seen` (reads)
- `core::library::Library → docs::disk::StructureNow` (reads)
- `core::library::Library → docs::notes::Note` (reads)
- `core::library::Library → docs::notes::Store` (reads)
- `core::lsp::shows::fn → lsp::entry::Language` (reads)
- `core::rekey::Rekey → keys::Keymap` (reads)
- `core::tabs::Tabs → setup::state::LastDoc` (reads)
- `core::terms_io::terminals::Terminals → session::facts::News` (reads)
- `core::transcript::lay::fn → text::ink::Row` (reads)
- `core::transcript::lay::ItemInks → text::decor::chat::Code` (reads)
- `core::transcript::lay::after::fn → agent::ToolInfo` (reads)
- `core::transcript::lay::steps::fn → agent::ToolState` (reads)
- `core::transcript::lay::steps::fn → agent::ToolInfo` (reads)
- `core::tree::FileTree → docs::disk::StructureNow` (reads)
- `core::tree::FileTree → docs::tree::View` (reads)
- `core::tree::FileTree → docs::tree::Tree` (reads)
- `core::ui::back_button::fn → core::docs::Docs` (reads)
- `core::ui::background::fn → core::background::Background` (reads)
- `core::ui::caret::fn → core::docs::Docs` (reads)
- `core::ui::chat::fn → core::agent::Agent` (reads)
- `core::ui::chat::fn → keys::Keymap` (reads)
- `core::ui::chat::fn → setup::state::State` (reads)
- `core::ui::chat_input::fn → core::docs::Docs` (reads)
- `core::ui::chat_plan::fn → core::agent::Agent` (reads)
- `core::ui::cli::fn → core::agent::Agent` (reads)
- `core::ui::cli::fn → core::background::Background` (reads)
- `core::ui::cli::fn → keys::Keymap` (reads)
- `core::ui::code_hover::fn → core::docs::Docs` (reads)
- `core::ui::codex_trust::fn → keys::Keymap` (reads)
- `core::ui::conflict::fn → core::docs::Docs` (reads)
- `core::ui::delta_pane::fn → core::docs::Docs` (reads)
- `core::ui::find::fn → core::docs::Docs` (reads)
- `core::ui::find::fn → core::find::view::Row` (reads)
- `core::ui::find_query::fn → core::docs::Docs` (reads)
- `core::ui::find_symbols::fn → core::docs::Docs` (reads)
- `core::ui::find_symbols::fn → lsp::symbols::Symbol` (reads)
- `core::ui::float::fn → core::docs::Docs` (reads)
- `core::ui::float::fn → keys::Keymap` (reads)
- `core::ui::layers::fn → core::docs::Docs` (reads)
- `core::ui::layout::fn → core::agent::Agent` (reads)
- `core::ui::layout::fn → core::attention::Attention` (reads)
- `core::ui::layout::fn → core::docs::Docs` (reads)
- `core::ui::layout::fn → core::version::Update` (reads)
- `core::ui::layout::fn → docs::notes::Note` (reads)
- `core::ui::layout::fn → setup::config::agent_env::AgentEnv` (reads)
- `core::ui::layout::fn → setup::state::State` (reads)
- `core::ui::memo::fn → docs::notes::Note` (reads)
- `core::ui::fn → core::docs::Docs` (reads)
- `core::ui::overlay_keys::fn → keys::Keymap` (reads)
- `core::ui::overlays::fn → core::docs::Docs` (reads)
- `core::ui::paint::fn → keys::Keymap` (reads)
- `core::ui::read::fn → core::docs::Docs` (reads)
- `core::ui::read::fn → docs::notes::Note` (reads)
- `core::ui::read_head::fn → core::agent::Agent` (reads)
- `core::ui::read_head::fn → setup::state::State` (reads)
- `core::ui::read_hints::fn → keys::Keymap` (reads)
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
- `core::ui::status::fn → core::tips::Tips` (reads)
- `core::ui::status::fn → setup::state::State` (reads)
- `core::ui::status_keys::fn → keys::Keymap` (reads)
- `core::ui::thread::fn → core::agent::Agent` (reads)
- `core::ui::tree::fn → core::agent::Agent` (reads)
- `core::ui::tree::fn → core::docs::Docs` (reads)
- `core::ui::tree::fn → core::tree::view::View` (reads)
- `core::ui::tree::fn → setup::state::State` (reads)
- `core::ui::tree_rows::fn → docs::tree::Row` (reads)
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
- `docs::notes::Note → text::shared::Shared` (reads)
- `main::fn → core::app::app_config::Config` (reads)
- `main::fn → setup::config::agent_env::AgentEnv` (reads)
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
- `runtime::link_resolve::fn → docs::link_find::Bases` (reads)
- `runtime::lsp_servers::Servers → core::lsp::Key` (reads)
- `runtime::lsp_servers::Servers → core::lsp::Run` (reads)
- `runtime::lsp_servers::Servers → core::lsp::Wanted` (reads)
- `runtime::perform::fn → setup::config::repo_file::Sources` (reads)
- `runtime::perform_files::fn → text::decor::delta::DiffAsk` (reads)
- `runtime::perform_link::fn → core::link_open::LinkAsk` (reads)
- `runtime::pointer::fn → text::select::Selection` (reads)
- `runtime::range_read::fn → core::docs::large::Stamp` (reads)
- `runtime::range_read::fn → core::docs::large::Check` (reads)
- `runtime::range_scan::fn → core::docs::large::Stamp` (reads)
- `runtime::range_scan::fn → core::docs::large::Scan` (reads)
- `runtime::range_scan::fn → text::windows::index::LineIndex` (reads)
- `runtime::range_scan::Going → text::windows::index::LineIndex` (reads)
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

- `core::agent::event::fn → agent::DiffView` (uses)
- `core::agent::event::fn → agent::Event` (uses)
- `core::agent::Agent → agent::Attachment` (uses)
- `core::agent::Agent → agent::Cmd` (uses)
- `core::agent::Agent → agent::Choice` (uses)
- `core::agent::Agent → agent::Event` (uses)
- `core::agent::Msg → agent::Event` (has, uses)
- `core::agent::Out → agent::api::Api` (has)
- `core::app::after::fn → setup::state::State` (reads)
- `core::app::app_config::Config → setup::config::agent_env::AgentEnv` (has, reads)
- `core::app::app_config::Config → setup::config::notes::NotesRepo` (has)
- `core::app::at_keys::fn → agent::Attachment` (uses)
- `core::app::attention::fn → setup::config::agent_env::AgentEnv` (reads)
- `core::app::attention::fn → setup::state::State` (reads)
- `core::app::background::fn → session::shells::fn` (uses)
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
- `core::app::cli::fn → session::keys::fn` (uses)
- `core::app::cli::fn → session::messages::Message` (uses)
- `core::app::cli::fn → session::messages::fn` (uses)
- `core::app::cli::fn → session::Command` (uses)
- `core::app::cli::fn → session::fn` (uses)
- `core::app::cli::fn → setup::state::State` (reads)
- `core::app::cli::forks::fn → board::ids::fn` (uses)
- `core::app::cli::forks::fn → setup::state::State` (reads)
- `core::app::cmd::Cmd → docs::disk::Source` (has)
- `core::app::cmd::Cmd → setup::config::repo_file::Sources` (has)
- `core::app::cmd::SafeCmd → telemetry::Event` (has)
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
- `core::app::code_nav::search::fn → lsp::answers::Place` (reads, uses)
- `core::app::code_nav::search::fn → lsp::client::Kind` (uses)
- `core::app::code_nav::search::fn → lsp::client::Answer` (uses)
- `core::app::code_nav::search::fn → lsp::symbols::Symbol` (uses)
- `core::app::code_nav::search::fn → setup::state::State` (reads)
- `core::app::cli::codex_hooks::fn → session::codex_hooks::fn` (uses)
- `core::app::conflict::fn → docs::disk::Stamp` (uses)
- `core::app::count::fn → telemetry::Trigger` (uses)
- `core::app::events::fn → agent::Event` (uses)
- `core::app::events::fn → setup::state::State` (reads)
- `core::app::files::fn → docs::disk::Look` (uses)
- `core::app::files::fn → docs::disk::Seen` (reads, uses)
- `core::app::files::fn → setup::state::State` (reads)
- `core::app::files_apply::fn → setup::state::State` (reads)
- `core::app::find::fn → docs::find_rules::FindRules` (uses)
- `core::app::find::fn → lsp::symbols::Symbol` (uses)
- `core::app::find::fn → setup::config::agent_env::AgentEnv` (reads)
- `core::app::find::fn → setup::config::UserConfig` (reads, uses)
- `core::app::find::fn → setup::state::State` (reads)
- `core::app::find::fn → setup::state::Opened` (uses)
- `core::app::fit::fn → setup::state::State` (reads)
- `core::app::forks::io::fn → board::ids::fn` (uses)
- `core::app::forks::fn → board::ids::fn` (uses)
- `core::app::forks::fn → setup::state::State` (reads)
- `core::app::fresh::fn → setup::state::State` (reads)
- `core::app::info::fn → docs::notes::Note` (uses)
- `core::app::info::fn → session::Command` (uses)
- `core::app::info::fn → setup::config::agent_env::AgentEnv` (reads)
- `core::app::info::fn → setup::config::profile::Profile` (uses)
- `core::app::info::fn → setup::config::profile::fn` (uses)
- `core::app::info::fn → setup::config::profile::Names` (uses)
- `core::app::info::fn → setup::state::State` (reads)
- `core::app::input::fn → setup::state::State` (reads)
- `core::app::jumps::fn → setup::state::LastDoc` (uses)
- `core::app::link_open::fn → lsp::client::Kind` (uses)
- `core::app::link_open::fn → setup::state::State` (reads)
- `core::app::lsp::fn → lsp::client::Kind` (uses)
- `core::app::lsp::fn → lsp::entry::fn` (uses)
- `core::app::lsp::fn → setup::config::agent_env::AgentEnv` (reads)
- `core::app::lsp::fn → setup::config::UserConfig` (reads, uses)
- `core::app::lsp::fn → setup::state::State` (reads)
- `core::app::App → setup::state::State` (has)
- `core::app::modes::fn → setup::state::State` (reads)
- `core::app::mouse::fn → setup::state::State` (reads)
- `core::app::music::fn → setup::config::agent_env::AgentEnv` (reads)
- `core::app::new::Saved → setup::state::State` (has)
- `core::app::new::fn → agent::api::Api` (uses)
- `core::app::new::fn → setup::answers::fn` (uses)
- `core::app::new::fn → setup::codex_trust::fn` (uses)
- `core::app::new::fn → setup::config::agent_env::AgentEnv` (reads)
- `core::app::new::fn → setup::config::UserConfig` (reads, uses)
- `core::app::new::fn → setup::config::profile::fn` (uses)
- `core::app::new::fn → setup::state::State` (reads)
- `core::app::note_tabs::fn → docs::disk::Source` (uses)
- `core::app::note_tabs::fn → setup::state::State` (reads, uses)
- `core::app::note_tabs::fn → setup::state::LastDoc` (uses)
- `core::app::overlays::fn → setup::state::State` (reads)
- `core::app::read::fn → setup::state::State` (reads)
- `core::app::rekey::fn → setup::config::agent_env::AgentEnv` (reads)
- `core::app::selection::fn → docs::search::fn` (uses)
- `core::app::side_chat::fn → setup::state::State` (reads)
- `core::app::side_info::fn → setup::state::State` (reads)
- `core::app::spec::fn → setup::state::State` (reads)
- `core::app::steps::fn → docs::disk::Source` (uses)
- `core::app::steps::fn → setup::state::State` (reads)
- `core::app::sub::Sub → docs::disk::Look` (has)
- `core::app::sub::Sub → docs::tree::scan::Scan` (has)
- `core::app::syntax_question::fn → setup::config::agent_env::AgentEnv` (reads)
- `core::app::syntax_question::fn → setup::config::UserConfig` (reads, uses)
- `core::app::note_tabs::colors::fn → setup::state::State` (reads)
- `core::app::target::Target → docs::tree::View` (has)
- `core::app::terminal::fn → session::keys::fn` (uses)
- `core::app::terminal::fn → session::output::Output` (reads, uses)
- `core::app::terminal::fn → session::shells::fn` (uses)
- `core::app::terminal_mouse::fn → session::keys::fn` (uses)
- `core::app::terminal_mouse::fn → session::mouse::fn` (uses)
- `core::app::tips::fn → setup::config::agent_env::AgentEnv` (reads)
- `core::app::tree::fn → docs::tree::View` (uses)
- `core::app::tree::fn → setup::state::State` (reads)
- `core::app::version::fn → docs::disk::Source` (uses)
- `core::app::version::fn → docs::tree::worktree::fn` (uses)
- `core::app::version::fn → setup::state::State` (reads)
- `core::app::version::fn → setup::state::LastDoc` (uses)
- `core::app::wake::fn → session::State` (uses)
- `core::app::wake::fn → session::fn` (uses)
- `core::app::work::fn → docs::tree::worktree::fn` (uses)
- `core::app::work::fn → setup::state::State` (reads)
- `core::app::work::fn → setup::state::Snapshot` (uses)
- `core::app::work::fn → setup::state::fn` (uses)
- `core::app::work::meta::fn → agent::Cmd` (uses)
- `core::app::work::names::fn → setup::state::State` (reads)
- `core::app::work::recap::fn → agent::Cmd` (uses)
- `core::app::work::recap::fn → setup::state::State` (reads)
- `core::app::work::recap::fn → setup::state::Recap` (uses)
- `core::app::work::review::fn → agent::Cmd` (uses)
- `core::app::work::title::fn → docs::notes::fn` (uses)
- `core::app::worktree::fn → session::State` (uses)
- `core::app::worktree::fn → setup::state::State` (reads)
- `core::background::Background → procs::Proc` (uses)
- `core::background::Background → procs::fn` (uses)
- `core::background::Background → session::fn` (uses)
- `core::background::Msg → procs::Proc` (has)
- `core::board_link::cmd::BoardAsk → board::events::Event` (has, uses)
- `core::board_link::cmd::Again → board::events::Event` (has)
- `core::board_link::msg::Msg → board::events::Line` (has)
- `core::board_link::msg::Out → board::events::Msg` (has)
- `core::board_link::BoardWatch → board::beats::SessionInfo` (has)
- `core::board_link::BoardLink → board::events::Msg` (uses)
- `core::board_link::BoardLink → board::events::How` (uses)
- `core::board_link::BoardLink → board::events::Event` (uses)
- `core::board_link::BoardLink → board::fn` (uses)
- `core::board_link::BoardLink → board::state::State` (has, reads, uses)
- `core::board_link::BoardLink → board::state_posts::End` (uses)
- `core::chat_input::cmd::News → docs::disk::Opened` (has)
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
- `core::chat_input::pane::ChatPane → agent::Attachment` (uses)
- `core::chat_input::pane::ChatPane → agent::Command` (has, uses)
- `core::chat_input::pane::ChatPane → setup::state::InputDraft` (has, uses)
- `core::chat_input::pane::Msg → agent::Command` (has)
- `core::chat_input::pane::Msg → setup::state::InputDraft` (has)
- `core::chat_input::composer::slash::Slash → agent::Command` (has)
- `core::chat_input::composer::slash::fn → agent::Command` (uses)
- `core::chat_input::window::Msg → docs::disk::Opened` (has)
- `core::chat_input::EditMsg → setup::history::Sent` (has)
- `core::conflicts::explain::Light → agent::api::Api` (has)
- `core::conflicts::Cmd → agent::api::Api` (has)
- `core::conflicts::Conflicts → docs::disk::Stamp` (has, uses)
- `core::conflicts::Msg → docs::disk::Stamp` (has)
- `core::docs::loads::fn → docs::notes::Note` (uses)
- `core::docs::Docs → docs::notes::Note` (uses)
- `core::find::cmd::WorkerCmd → docs::grep::Ask` (has)
- `core::find::cmd::WorkerCmd → docs::grep::DirAsk` (has)
- `core::find::cmd::WorkerCmd → setup::config::repo_file::Sources` (has)
- `core::find::list::fn → docs::find_member::fn` (uses)
- `core::find::list::fn → docs::find_rules::Order` (uses)
- `core::find::msg::Msg → docs::find_rules::FindRules` (has)
- `core::find::msg::Msg → lsp::symbols::Symbol` (has)
- `core::find::msg::Msg → setup::config::repo_file::Sources` (has)
- `core::find::msg::News → docs::grep::Out` (has)
- `core::find::msg::News → docs::notes::Note` (has)
- `core::find::msg::Out → lsp::symbols::Symbol` (has)
- `core::find::query::fn → docs::grep::fn` (uses)
- `core::find::rank::Searched → docs::grep::Ask` (has)
- `core::find::symbols::Symbols → lsp::symbols::Symbol` (has, uses)
- `core::find::symbols::Msg → lsp::symbols::Symbol` (has)
- `core::find::view::Preview → docs::notes::Note` (has)
- `core::find::view::Tab → lsp::symbols::Symbol` (has)
- `core::find::FindItem → docs::grep::Snippet` (has)
- `core::find::Find → docs::find_member::fn` (uses)
- `core::find::Find → docs::find_rules::Order` (has, reads, uses)
- `core::find::Find → docs::find_rules::FindRules` (has, reads, uses)
- `core::find::Find → docs::grep::fn` (uses)
- `core::find::Find → docs::grep::Snippet` (uses)
- `core::find::Find → docs::grep::Hit` (has, uses)
- `core::find::Find → docs::grep::Ask` (uses)
- `core::find::Find → docs::grep::DirAsk` (uses)
- `core::find::Find → docs::grep::Out` (uses)
- `core::find::Find → docs::notes::Note` (has, uses)
- `core::find::Find → docs::search::fn` (uses)
- `core::library::disk::Watch → docs::disk::Stamp` (uses)
- `core::library::msg::Msg → docs::disk::Look` (has)
- `core::library::msg::Msg → docs::disk::Seen` (has)
- `core::library::msg::Msg → docs::disk::StructureNow` (has)
- `core::library::msg::Msg → docs::notes::Note` (has)
- `core::library::msg::Cmd → docs::disk::Look` (has)
- `core::library::msg::News → docs::disk::Seen` (has)
- `core::library::msg::News → docs::notes::Note` (has)
- `core::library::peek::Peek → docs::notes::Note` (has, uses)
- `core::library::peek::Msg → docs::notes::Note` (has)
- `core::library::Library → docs::disk::Look` (uses)
- `core::library::Library → docs::disk::Seen` (reads, uses)
- `core::library::Library → docs::disk::StructureNow` (reads, uses)
- `core::library::Library → docs::notes::Note` (has, reads, uses)
- `core::library::Library → docs::notes::Store` (has, reads, uses)
- `core::library::Library → docs::notes::fn` (uses)
- `core::library::Library → docs::structure::fn` (uses)
- `core::library::Library → docs::structure::Structure` (has, uses)
- `core::library::Library → docs::tree::worktree::fn` (uses)
- `core::library::Library → setup::state::fn` (uses)
- `core::link::cmd::Cmd → agent::api::Api` (has)
- `core::link::cmd::Cmd → agent::Cmd` (has)
- `core::link::cmd::Find → setup::config::profile::Kind` (has)
- `core::link::cmd::News → agent::api::Api` (has)
- `core::link::view::View → agent::api::Api` (has)
- `core::link::AgentLink → agent::Attachment` (uses)
- `core::link::AgentLink → agent::Cmd` (uses)
- `core::link::ApiState → agent::api::Api` (has)
- `core::link::Msg → agent::Attachment` (has)
- `core::link::Msg → agent::Cmd` (has)
- `core::link::Msg → setup::config::profile::Kind` (has)
- `core::link::Out → agent::api::Api` (has)
- `core::lsp::msgs::LspCmd → lsp::entry::Language` (has)
- `core::lsp::msgs::Looked → lsp::choice::Choice` (uses)
- `core::lsp::msgs::Looked → lsp::choice::Listed` (has, uses)
- `core::lsp::msgs::Msg → lsp::client::Kind` (has)
- `core::lsp::msgs::Out → lsp::client::Answer` (has)
- `core::lsp::shows::fn → lsp::entry::Language` (reads, uses)
- `core::lsp::fn → lsp::client::Limits` (uses)
- `core::lsp::Wanted → lsp::client::Limits` (has)
- `core::lsp::Want → lsp::client::Kind` (uses)
- `core::lsp::Lsp → lsp::client::Cmd` (uses)
- `core::lsp::Lsp → lsp::client::Answer` (uses)
- `core::lsp::Lsp → lsp::entry::Language` (has, uses)
- `core::lsp::Lsp → lsp::entry::fn` (uses)
- `core::nav::occ::Occ → lsp::symbols::Access` (uses)
- `core::nav::occ::Occ → lsp::symbols::Occurrence` (uses)
- `core::nav::occ::Msg → lsp::symbols::Occurrence` (has)
- `core::nav::Nav → lsp::client::Kind` (uses)
- `core::nav::Asked → lsp::client::Kind` (has)
- `core::nav::Landed → lsp::symbols::CallItem` (has)
- `core::nav::Msg → lsp::client::Kind` (has)
- `core::nav::Out → lsp::client::Kind` (has)
- `core::rekey::msg::Msg → agent::api::Api` (has)
- `core::rekey::msg::Cmd → agent::api::Api` (has)
- `core::rekey::Rekey → agent::api::Api` (has, uses)
- `core::rekey::Rekey → setup::config::profile::Names` (uses)
- `core::shared::base_hash::fn → docs::notes::sums::fn` (uses)
- `core::shared::ToolUse → agent::ToolState` (has)
- `core::shared::ToolUse → agent::ToolInfo` (has)
- `core::shared::Outgoing → agent::Attachment` (has)
- `core::shared::Chip → agent::Attachment` (has)
- `core::shared::Ask → agent::questions::Question` (has, uses)
- `core::shared::Ask → agent::questions::Pick` (has, uses)
- `core::shared::Programs → session::Command` (has)
- `core::side_chats::forks::ForkEdit → agent::Choice` (has)
- `core::side_chats::names::fn → board::ids::fn` (uses)
- `core::side_chats::Side → board::ids::fn` (uses)
- `core::side_chats::SideChats → board::ids::fn` (uses)
- `core::tabs::Tabs → setup::state::LastDoc` (has, reads, uses)
- `core::tabs::SessionMsg → setup::state::LastDoc` (has)
- `core::tabs::history::History → setup::state::LastDoc` (uses)
- `core::tabs::saved::Saved → setup::state::LastDoc` (has)
- `core::tabs::saved::Visit → setup::state::LastDoc` (has)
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
- `core::terms_io::Msg → session::Command` (has)
- `core::terms_io::News → session::facts::News` (has)
- `core::terms_io::News → session::facts::Snap` (has)
- `core::terms_io::Said → session::messages::Message` (has)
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
- `core::tree::msg::Msg → docs::tree::View` (has)
- `core::tree::msg::Out → docs::disk::StructureNow` (has)
- `core::tree::view::View → docs::tree::View` (has)
- `core::tree::view::View → docs::tree::Row` (has)
- `core::tree::view::View → docs::tree::scan::Scan` (has)
- `core::tree::FileTree → docs::disk::StructureNow` (reads, uses)
- `core::tree::FileTree → docs::tree::Kind` (uses)
- `core::tree::FileTree → docs::tree::View` (reads, uses)
- `core::tree::FileTree → docs::tree::Row` (uses)
- `core::tree::FileTree → docs::tree::Tree` (has, reads)
- `core::tree::FileTree → docs::tree::scan::Scanned` (uses)
- `core::tree::FileTree → docs::tree::worktree::ChangeKind` (uses)
- `core::tree::Cmd → docs::tree::scan::Scan` (has)
- `core::tree::News → docs::disk::StructureNow` (has)
- `core::tree::News → docs::tree::scan::Scanned` (has)
- `core::ui::chat::fn → session::shells::fn` (uses)
- `core::ui::chat::fn → setup::state::State` (reads)
- `core::ui::cli::fn → board::ids::fn` (uses)
- `core::ui::cli::fn → session::State` (uses)
- `core::ui::cli::fn → session::fn` (uses)
- `core::ui::cli::fn → session::shells::fn` (uses)
- `core::ui::find_symbols::fn → lsp::symbols::Symbol` (reads, uses)
- `core::ui::frame::Frame → docs::tree::View` (has)
- `core::ui::layout::fn → docs::notes::Note` (reads, uses)
- `core::ui::layout::fn → docs::notes::fn` (uses)
- `core::ui::layout::fn → docs::tree::worktree::fn` (uses)
- `core::ui::layout::fn → setup::config::agent_env::AgentEnv` (reads)
- `core::ui::layout::fn → setup::state::State` (reads)
- `core::ui::memo::fn → docs::notes::Note` (reads, uses)
- `core::ui::read::fn → docs::notes::Note` (reads, uses)
- `core::ui::read::fn → docs::notes::fn` (uses)
- `core::ui::read::fn → docs::tree::worktree::fn` (uses)
- `core::ui::read_head::fn → setup::state::State` (reads)
- `core::ui::read_plan::fn → docs::notes::Note` (reads, uses)
- `core::ui::review::fn → docs::notes::Note` (reads, uses)
- `core::ui::status::fn → docs::structure::fn` (uses)
- `core::ui::status::fn → setup::state::State` (reads)
- `core::ui::tree::TreePlan → docs::tree::Row` (has)
- `core::ui::tree::fn → docs::tree::View` (uses)
- `core::ui::tree::fn → setup::state::State` (reads)
- `core::ui::tree_rows::fn → docs::tree::Kind` (uses)
- `core::ui::tree_rows::fn → docs::tree::Row` (reads, uses)
- `core::ui::tree_strip::fn → docs::tree::View` (uses)
- `core::work::label::fn → docs::tree::base::BaseSaid` (uses)
- `core::work::msg::News → docs::tree::base::AtBase` (has)
- `core::work::msg::Cmd → docs::tree::base::Rev` (has)
- `core::work::msg::fn → docs::tree::base::Rev` (uses)
- `core::work::Work → docs::tree::base::BaseSaid` (uses)
- `core::work::Work → docs::tree::base::AtBase` (has, uses)

### `tea_components_without_shape`

- `core/agent` (no view)
- `core/attention` (no view)
- `core/base_pick` (no view)
- `core/board_link` (no view)
- `core/chat_input` (no view)
- `core/codex_trust` (no view)
- `core/docs` (no view)
- `core/editor` (no view)
- `core/hold` (no view)
- `core/images` (no view)
- `core/jobs` (no view)
- `core/key_seq` (no view)
- `core/link_open` (no view)
- `core/meta` (no view)
- `core/names` (no view)
- `core/recaps` (no view)
- `core/reviews` (no view)
- `core/side_chats` (no view)
- `core/terms_io` (no view)
- `core/tips` (no view)
- `core/titles` (no view)
- `core/transcript` (no view)
- `core/version` (no view)

### `tea_edges_past_the_parent`

- `core::agent::view::fn → core::app::chat_view::ChatView` (uses)
- `core::agent::view::fn → core::app::chat_view::msg::Msg` (uses)
- `core::agent::view::fn → core::app::chat_view::msg::Out` (uses)
- `core::agent::Agent → core::app::chat_view::ChatView` (has, uses)
- `core::agent::Msg → core::app::chat_view::msg::Msg` (has)
- `core::agent::Out → core::app::chat_view::msg::Out` (has)
- `core::app::after::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::after::fn → core::transcript::lay::after::fn` (uses)
- `core::app::background::fn → core::transcript::thread::fn` (uses)
- `core::app::background::fn → core::transcript::thread::Thread` (reads, uses)
- `core::app::board::fn → core::board_link::msg::Out` (uses)
- `core::app::board::fn → core::board_link::BoardWatch` (uses)
- `core::app::board_deliver::fn → core::side_chats::names::fn` (uses)
- `core::app::branch::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::chat::fn → core::chat_input::composer_msg::Out` (uses)
- `core::app::chat::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::chat::fn → core::side_chats::names::fn` (uses)
- `core::app::chat_keys::fn → core::chat_input::EditOut` (uses)
- `core::app::chat_keys::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::chat_keys::fn → core::side_chats::names::fn` (uses)
- `core::app::chat::prompt::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::chat::prompt::fn → core::transcript::thread::fn` (uses)
- `core::app::chat::prompt::fn → core::transcript::thread::Thread` (uses)
- `core::app::chat_view::settle::Then → core::transcript::laid::RowPlace` (has)
- `core::app::chat_view::ChatView → core::transcript::laid::RowPlace` (has, uses)
- `core::app::chat_view::ChatView → core::transcript::laid::follow::fn` (uses)
- `core::app::chat_view::ChatView → core::transcript::threads::Threads` (reads, uses)
- `core::app::chat_view::fn → core::transcript::threads::Threads` (reads, uses)
- `core::app::cli::fn → core::side_chats::names::fn` (uses)
- `core::app::cli::fn → core::terms_io::Said` (uses)
- `core::app::cli::forks::fn → core::side_chats::names::fn` (uses)
- `core::app::cli::forks::fn → core::terms_io::Said` (uses)
- `core::app::cli::forks::fn → core::transcript::thread::fn` (uses)
- `core::app::code_nav::comments::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::code_nav::hover::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::code_nav::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::code_nav::occurrences::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::cursor_map::fn → core::editor::geometry::column::lines::Texts` (uses)
- `core::app::cursor_map::fn → core::editor::geometry::column::lines::Flags` (uses)
- `core::app::cursor_map::fn → core::editor::geometry::column::lines::LineRows` (uses)
- `core::app::cursor_map::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::date_keys::fn → core::editor::Out` (uses)
- `core::app::decor_ask::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::delta::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::events::fn → core::hold::fn` (uses)
- `core::app::events::fn → core::jobs::Out` (uses)
- `core::app::events::fn → core::side_chats::names::fn` (uses)
- `core::app::events::fn → core::transcript::Out` (uses)
- `core::app::files::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::files::fn → core::editor::Out` (uses)
- `core::app::files::fn → core::library::msg::News` (uses)
- `core::app::files::fn → core::titles::fn` (uses)
- `core::app::files::fn → core::writes::msg::Out` (uses)
- `core::app::files_apply::fn → core::editor::Out` (uses)
- `core::app::files_open::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::files_open::fn → core::editor::reader::fn` (uses)
- `core::app::find::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::find::fn → core::find::msg::Out` (uses)
- `core::app::fit::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::fit::chat::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::fit::chat::fn → core::transcript::laid::follow::fn` (uses)
- `core::app::fit::model::fn → core::editor::geometry::Body` (uses)
- `core::app::fit::model::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::fit::place::fn → core::editor::geometry::column::Column` (reads)
- `core::app::fit::place::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::forks::io::Then → core::side_chats::names::fn` (uses)
- `core::app::forks::io::fn → core::side_chats::fn` (uses)
- `core::app::forks::io::fn → core::side_chats::Out` (uses)
- `core::app::forks::fn → core::side_chats::names::fn` (uses)
- `core::app::forks::fn → core::side_chats::fn` (uses)
- `core::app::forks::fn → core::side_chats::Out` (uses)
- `core::app::forks::fn → core::transcript::thread::fn` (uses)
- `core::app::fresh::fn → core::transcript::thread::fn` (uses)
- `core::app::chat_view::frozen::Kept → core::transcript::frozen::Msg` (uses)
- `core::app::chat_view::frozen::Kept → core::transcript::frozen::Frozen` (has, reads, uses)
- `core::app::chat_view::frozen::Kept → core::transcript::thread::Thread` (uses)
- `core::app::info::fn → core::chat_input::composer::Composer` (uses)
- `core::app::info::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::info::fn → core::transcript::thread::fn` (uses)
- `core::app::input::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::jumps::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::jumps::fn → core::tabs::Out` (uses)
- `core::app::library::fn → core::library::out::Out` (uses)
- `core::app::library_said::fn → core::library::out::Out` (uses)
- `core::app::link_open::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::mouse::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::new::fn → core::terms_io::terminals::Terminals` (uses)
- `core::app::note_tabs::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::note_tabs::fn → core::tabs::Tabs` (uses)
- `core::app::note_tabs::fn → core::tabs::Out` (uses)
- `core::app::note_tabs::fn → core::tabs::View` (uses)
- `core::app::questions::fn → core::transcript::thread::fn` (uses)
- `core::app::questions::fn → core::transcript::thread::Thread` (uses)
- `core::app::read::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::read::fn → core::editor::Out` (uses)
- `core::app::read::large::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::say::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::selection::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::selection::fn → core::editor::Out` (uses)
- `core::app::shown::Shown → core::transcript::laid::RowPlace` (uses)
- `core::app::shown::Shown → core::transcript::laid::Laid` (has, uses)
- `core::app::shown::Shown → core::transcript::lay::fn` (uses)
- `core::app::shown::Shown → core::transcript::lay::ItemInks` (uses)
- `core::app::shown::Shown → core::transcript::lay::after::fn` (uses)
- `core::app::shown::Shown → core::transcript::lay::steps::fn` (uses)
- `core::app::shown::fn → core::transcript::lay::ItemInks` (reads, uses)
- `core::app::side_chat::fn → core::side_chats::names::fn` (uses)
- `core::app::side_chat::fn → core::side_chats::fn` (uses)
- `core::app::side_chat::fn → core::side_chats::Out` (uses)
- `core::app::side_chat::fn → core::transcript::thread::fn` (uses)
- `core::app::side_chat::fn → core::transcript::Out` (uses)
- `core::app::side_chat::keys::fn → core::side_chats::names::fn` (uses)
- `core::app::side_info::fn → core::side_chats::names::fn` (uses)
- `core::app::side_info::fn → core::transcript::thread::fn` (uses)
- `core::app::spec::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::spec::fn → core::transcript::thread::fn` (uses)
- `core::app::step::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::sub::Sub → core::board_link::BoardWatch` (has)
- `core::app::syntax_question::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::note_tabs::colors::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::note_tabs::colors::fn → core::tabs::whose::Whose` (uses)
- `core::app::tasks::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::terminal::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::chip_keys::tools::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::chip_keys::tools::fn → core::transcript::thread::fn` (uses)
- `core::app::chat_view::transcript::places::Places → core::transcript::laid::RowPlace` (has)
- `core::app::tree::fn → core::tree::msg::Out` (uses)
- `core::app::undo::fn → core::editor::Out` (uses)
- `core::app::undo::fn → core::writes::msg::Out` (uses)
- `core::app::wake::fn → core::hold::fn` (uses)
- `core::app::wake::fn → core::transcript::lay::after::fn` (uses)
- `core::app::work::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::work::fn → core::work::msg::Out` (uses)
- `core::app::work::meta::fn → core::meta::fn` (uses)
- `core::app::work::meta::fn → core::meta::Out` (uses)
- `core::app::work::names::fn → core::names::fn` (uses)
- `core::app::work::names::fn → core::names::Out` (uses)
- `core::app::work::names::fn → core::transcript::thread::fn` (uses)
- `core::app::work::review::fn → core::editor::writer::pass::Pass` (uses)
- `core::app::work::review::fn → core::reviews::Review` (uses)
- `core::app::work::review::fn → core::reviews::Out` (uses)
- `core::app::work::title::fn → core::meta::fn` (uses)
- `core::app::work::title::fn → core::titles::fn` (uses)
- `core::app::work::title::fn → core::titles::Out` (uses)
- `core::app::worktree::fn → core::transcript::thread::fn` (uses)
- `core::app::write::fn → core::editor::Out` (uses)
- `core::app::write_rows::fn → core::editor::writer::pass::Pass` (uses)
- `core::docs::cmd::Cmd → core::app::task::Task` (uses)
- `core::docs::loads::fn → core::app::task::Task` (uses)
- `core::docs::Docs → core::app::cmd::Cmd` (uses)
- `core::docs::Out → core::app::cmd::Cmd` (has)
- `core::docs::Out → core::app::task::Task` (has)
- `core::editor::geometry::fn → core::ui::memo::fn` (uses)
- `core::editor::writer::Writer → core::ui::memo::fn` (uses)
- `core::jobs::Jobs → core::app::jobs::RecapJob` (has, uses)
- `core::jobs::Msg → core::app::jobs::RecapJob` (has)
- `core::jobs::Out → core::app::jobs::RecapJob` (has)
- `core::transcript::lay::fn → core::ui::memo::fn` (uses)
- `core::ui::caret::fn → core::editor::writer::pass::Pass` (uses)
- `core::ui::chat::fn → core::editor::writer::pass::Pass` (uses)
- `core::ui::chip_view::fn → core::chat_input::composer::chip_view::ChipView` (uses)
- `core::ui::chip_view::fn → core::editor::writer::pass::Pass` (uses)
- `core::ui::cli::fn → core::transcript::thread::fn` (uses)
- `core::ui::conflict::fn → core::conflicts::text::Row` (uses)
- `core::ui::conflict::fn → core::conflicts::view::fn` (uses)
- `core::ui::find::fn → core::editor::writer::pass::Pass` (uses)
- `core::ui::find::fn → core::find::view::Row` (reads, uses)
- `core::ui::float::fn → core::editor::writer::pass::Pass` (uses)
- `core::ui::frame::Frame → core::editor::writer::pass::Pass` (has)
- `core::ui::layers::fn → core::editor::writer::pass::Pass` (uses)
- `core::ui::fn → core::editor::writer::pass::Pass` (uses)
- `core::ui::overlays::fn → core::editor::writer::pass::Pass` (uses)
- `core::ui::read::fn → core::editor::writer::pass::Pass` (uses)
- `core::ui::read_marks::fn → core::editor::reader::Reader` (uses)
- `core::ui::read_plan::fn → core::editor::writer::pass::Pass` (uses)
- `core::ui::screen::fn → core::editor::writer::pass::Pass` (uses)
- `core::ui::status::fn → core::library::prompt::FilePrompt` (uses)
- `core::ui::tab_row::fn → core::tabs::whose::Whose` (uses)
- `core::ui::tab_row::fn → core::transcript::lay::after::fn` (uses)
- `core::ui::thread_chips::themed::fn → core::transcript::lay::chips::fn` (uses)
- `core::ui::tree::fn → core::tree::view::View` (reads, uses)
- `core::ui::write::fn → core::editor::writer::pass::Pass` (uses)
- `core::ui::write::write_shown::fn → core::editor::writer::pass::Pass` (uses)

### `tea_flat_messages`

- `core::agent::Msg::View` (flat)
- `core::agent::Msg::Event` (flat)
- `core::agent::Msg::QuestionNotSent` (flat)
- `core::agent::cmd::Cmd::Board` (flat)
- `core::docs::Msg::MoveRefused` (flat)
- `core::docs::Msg::Large` (flat)
- `core::docs::Msg::News` (flat)
- `core::docs::Msg::TreeMove` (flat)
- `core::docs::Msg::Field` (flat)
- `core::docs::Msg::Write` (flat)
- `core::docs::Msg::KeepLog` (flat)
- `core::docs::Msg::Moved` (flat)
- `core::jobs::Msg::Start` (flat)
- `core::jobs::Msg::Text` (flat)
- `core::jobs::Msg::Failed` (flat)
- `core::jobs::Msg::Ended` (flat)
- `core::jobs::Msg::Drop` (flat)
- `core::jobs::Msg::AgentUp` (flat)
- `core::app::msg::Msg::Wrote` (flat)
- `core::app::msg::Msg::WasRead` (flat)
- `core::app::msg::Msg::FileDone` (flat)
- `core::app::msg::Msg::ConfigSet` (flat)
- `core::app::cmd::Cmd::Write` (flat)
- `core::app::cmd::Cmd::Safe` (flat)
- `core::app::cmd::Cmd::Read` (flat)
- `core::app::cmd::Cmd::File` (flat)
- `core::app::cmd::Cmd::SetConfig` (flat)

### `tea_components_without_alone_test`

- `core/agent` (names `core::app::chat_view::msg::Msg`, `core::app::jobs::RecapJob`, `core::recaps::Cmd`, `core::recaps::Msg`, `core::recaps::News`)
- `core/docs` (names `core::app::cmd::Cmd`, `core::app::msg::Msg`, `core::app::task::Task`)
- `core/editor` (names `core::app::commands::Commands`, `core::app::msg::Msg`, `core::docs::Msg`)
- `core/jobs` (names `core::app::jobs::RecapJob`)
- `core/root` (names `core::board_link::msg::Msg`, `core::chat_input::cmd::Cmd`, `core::chat_input::cmd::News`, `core::chat_input::composer::chip_view::ChipView`, `core::chat_input::composer::chip_view::chip_rows::ChipMove`, `core::chat_input::composer_msg::Msg`, `core::chat_input::pane::Msg`, `core::chat_input::window::Msg`, `core::conflicts::Cmd`, `core::conflicts::Found`, `core::conflicts::Msg`, `core::conflicts::News`, `core::conflicts::Side`, `core::conflicts::Version`, `core::conflicts::Versions`, `core::editor::Cmd`, `core::editor::Msg`, `core::editor::News`, `core::editor::Out`, `core::editor::kinds::Mode`, `core::editor::writer::pass::Pass`, `core::find::cmd::Cmd`, `core::find::cmd::WorkerCmd`, `core::find::msg::Out`, `core::hold::Msg`, `core::images::Msg`, `core::jobs::Msg`, `core::jobs::Out`, `core::library::msg::Cmd`, `core::library::msg::Msg`, `core::library::msg::News`, `core::library::out::Out`, `core::library::worktree::TreeAct`, `core::link::Msg`, `core::link::cmd::Cmd`, `core::link::cmd::News`, `core::side_chats::Msg`, `core::side_chats::forks::Cmd`, `core::side_chats::forks::Told`, `core::tabs::Cmd`, `core::tabs::Msg`, `core::tabs::SessionMsg`, `core::tabs::whose::Files`, `core::tabs::whose::Msg`, `core::tabs::whose::Whose`, `core::terms_io::Msg`, `core::terms_io::News`, `core::terms_io::TermCmd`, `core::terms_io::choice::Msg`, `core::transcript::Msg`, `core::transcript::ask::Choice`, `core::transcript::frozen::Frozen`, `core::transcript::frozen::Msg`, `core::transcript::laid::Laid`, `core::transcript::laid::Work`, `core::transcript::thread::Thread`, `core::transcript::threads::Threads`, `core::tree::msg::Msg`, `core::work::msg::Cmd`, `core::work::msg::Msg`, `core::work::msg::News`, `core::writes::msg::Cmd`, `core::writes::msg::News`)

### `tea_runtime_past_update`

- `runtime::driver → core::app::commands::Commands` (path)
- `runtime::driver_msgs → core::app::chat::input` (path)
- `runtime::driver_msgs → core::app::files_apply::docs_msg` (path)
- `runtime::driver_msgs → core::app::step::finish` (path)
- `runtime::driver_msgs → core::chat_input::composer_msg::Out` (path)
- `runtime::driver::steps → core::app::chat::open_panel` (path)
- `runtime::driver::steps → core::app::chat::switch_session` (path)
- `runtime::driver::steps → core::app::cli::settle_quit` (path)
- `runtime::driver::steps → core::app::commands::Commands` (path)
- `runtime::driver::steps → core::app::count::end_actions` (path)
- `runtime::driver::steps → core::app::events::agent_msg` (path)
- `runtime::driver::steps → core::app::files::open_file` (path)
- `runtime::driver::steps → core::app::files::reload` (path)
- `runtime::driver::steps → core::app::files::save` (path)
- `runtime::driver::steps → core::app::files_apply::move_file` (path)
- `runtime::driver::steps → core::app::find::open_find` (path)
- `runtime::driver::steps → core::app::fit::fit` (path)
- `runtime::driver::steps → core::app::info::scan_tree` (path)
- `runtime::driver::steps → core::app::input::focus_on` (path)
- `runtime::driver::steps → core::app::input::quit` (path)
- `runtime::driver::steps → core::app::modes::toggle_tree` (path)
- `runtime::driver::steps → core::app::note_tabs::open_in_tab` (path)
- `runtime::driver::steps → core::app::step::finish` (path)
- `runtime::driver::steps → core::app::step::run` (path)
- `runtime::driver::steps → core::app::tips::tips_msg` (path)
- `runtime::driver::steps → core::app::tree::load_structure` (path)
- `runtime::driver::steps → core::app::work::end_visit` (path)
- `runtime::driver::steps → core::app::work::sync_visit` (path)
- `runtime::exit → core::app::info::flash` (path)
- `runtime::exit → core::app::input::quit` (path)
- `runtime::exit → core::app::step::run` (path)
- `runtime::perform_files → core::app::fit::margin` (path)
- `runtime::perform_files → core::library::new::new_text` (path)
- `runtime::tab_whose → core::app::version::lexical` (path)
- `runtime::terminal → core::app::cli::settle_quit` (path)
- `runtime::terminal → core::app::commands::Commands` (path)
- `runtime::terminal → core::app::step::finish` (path)
- `runtime::terminal → core::app::step::run` (path)

### `tea_tests_past_update`

- `runtime::driver_screen::tests → core::app::work::toggle_delta` (path)
- `runtime::driver::tests → core::shared::latest::Latest` (path)
- `runtime::executor::tests → core::shared::latest::Latest` (path)
- `runtime::exit::tests → core::app::cli::settle_quit` (path)
- `runtime::exit::tests → core::app::commands::Commands` (path)
- `runtime::exit::tests → core::app::conflict::quit` (path)
- `runtime::exit::tests → core::app::files::finish_write` (path)
- `runtime::exit::tests → core::app::files::reload` (path)
- `runtime::exit::tests → core::app::files::start_write` (path)
- `runtime::exit::tests → core::app::files::write_doc` (path)
- `runtime::exit::tests → core::app::files_apply::move_file` (path)
- `runtime::exit::tests → core::app::find::open_find` (path)
- `runtime::exit::tests → core::app::float::open_float` (path)
- `runtime::exit::tests → core::app::info::flash` (path)
- `runtime::exit::tests → core::app::input::quit` (path)
- `runtime::exit::tests → core::app::library_said::library_said` (path)
- `runtime::exit::tests → core::app::modes::picker_msg` (path)
- `runtime::exit::tests → core::app::step::run` (path)
- `runtime::guard::tests → core::shared::latest::Latest` (path)
- `runtime::large_save::tests → core::app::commands::Commands` (path)
- `runtime::large_save::tests → core::app::files::open_file` (path)
- `runtime::large_save::tests → core::app::step::finish` (path)
- `runtime::perform::tests → core::app::attention::attention_msg` (path)
- `runtime::perform::tests → core::app::commands::Commands` (path)
- `runtime::perform::tests → core::shared::latest::Latest` (path)
- `runtime::range_read::tests → core::app::commands::Commands` (path)
- `runtime::range_read::tests → core::app::files::open_file` (path)
- `runtime::range_read::tests → core::app::step::finish` (path)
- `runtime::range_read::tests → core::docs::large::registry::LargeDocs` (path)
- `runtime::range_read::tests → core::shared::latest::Latest` (path)
- `runtime::tab_whose::tests → core::shared::latest::Latest` (path)
- `runtime::terminal::caret::tests → core::ui::theme::CARET` (path)
- `runtime::terminal::frame::tests → core::app::chat::toggle_chat` (path)
- `runtime::terminal::frame::tests → core::app::step::run` (path)
- `runtime::terminal::measure → core::app::files::open_file` (path)
- `runtime::terminal::measure → core::app::step::run` (path)
- `runtime::terminal::scenario → core::app::chat::toggle_chat` (path)
- `runtime::terminal::scenario → core::app::files::reload` (path)
- `runtime::terminal::scenario → core::app::info::scan_tree` (path)
- `runtime::terminal::scenario → core::app::music::music_msg` (path)
- `runtime::terminal::scenario → core::app::step::run` (path)
- `runtime::terminal::tests → core::app::events::agent_update` (path)
- `runtime::terminal::tests → core::app::files::open_file` (path)
- `runtime::terminal::tests → core::app::files::reload` (path)
- `runtime::terminal::tests → core::app::files::write_doc` (path)
- `runtime::terminal::tests → core::app::music::music_msg` (path)
- `runtime::terminal::tests → core::app::step::run` (path)
- `runtime::writer::tests → core::app::commands::Commands` (path)
- `runtime::writer::tests → core::app::files::reload` (path)
- `runtime::writer::tests → core::app::files_apply::docs_msg` (path)
- `runtime::writer::tests → core::app::files_apply::move_file` (path)
- `runtime::writer::tests → core::app::step::finish` (path)
- `runtime::writer::tests → core::app::step::run` (path)
- `tests::chat::agent_env → core::app::info::flash_each` (path)
- `tests::chat::agent_env → core::transcript::thread::session_key` (path)
- `tests::chat::board → core::app::board::board_posts_context` (path)
- `tests::chat::board → core::transcript::thread::session_key` (path)
- `tests::chat::chat_flows → core::app::chat::attach_pasted_image` (path)
- `tests::chat::chat_flows → core::app::say::SAY_HERE` (path)
- `tests::chat::chat_flows → core::app::tab::model::TAB_PAUSE` (path)
- `tests::chat::chat_flows → core::transcript::thread::CHAT_KEY` (path)
- `tests::chat::chat_history → core::transcript::thread::session_key` (path)
- `tests::chat::chat_queue → core::transcript::thread::CHAT_KEY` (path)
- `tests::chat::chat_tools → core::app::files::start_write` (path)
- `tests::chat::chat_tools → core::transcript::thread::CHAT_KEY` (path)
- `tests::chat::chip_view → core::transcript::thread::CHAT_KEY` (path)
- `tests::chat::chip_view → core::ui::chip_view::CHIP_DIM` (path)
- `tests::chat::codex_hooks → core::transcript::thread::session_key` (path)
- `tests::chat::side_chats → core::transcript::thread::CHAT_KEY` (path)
- `tests::chat::side_chats → core::transcript::thread::session_key` (path)
- `tests::cli_ops::mcp → core::transcript::thread::session_key` (path)
- `tests::cli_ops::user_config → core::music::State` (path)
- `tests::code_nav::code_comments → core::transcript::thread::CHAT_KEY` (path)
- `tests::code_nav::code_navigation → core::find::mode::FindMode` (path)
- `tests::code_nav::code_search → core::find::mode::FindMode` (path)
- `tests::code_nav::code_search → core::lsp::SETTLE` (path)
- `tests::code_nav::code_search → core::ui::paint::occurrence_bg` (path)
- `tests::code_nav::code_search → core::ui::paint::selection_bg` (path)
- `tests::code_nav::language_servers → core::lsp::LIMITS` (path)
- `tests::code_nav::language_servers → core::transcript::thread::CHAT_KEY` (path)
- `tests::common::lsp → core::app::cursor_map::shown_to_source_in` (path)
- `tests::common → core::app::steps::open_step_file` (path)
- `tests::common → core::transcript::thread::session_key` (path)
- `tests::editor::delta_pane → core::app::delta::switch_base` (path)
- `tests::editor::document_text → core::app::files::open_file` (path)
- `tests::editor::document_text → core::app::info::flash` (path)
- `tests::editor::document_text → core::ui::ink::rows_colored` (path)
- `tests::editor::document_text → core::ui::memo::bytes_hashed` (path)
- `tests::editor::document_text → core::ui::memo::lines_hashed` (path)
- `tests::editor::document_text → core::ui::memo::made` (path)
- `tests::editor::document_text → core::ui::theme::THEMES` (path)
- `tests::editor::float → core::app::chat::toggle_chat` (path)
- `tests::editor::float → core::app::files::start_write` (path)
- `tests::editor::float → core::transcript::thread::NEW_KEY` (path)
- `tests::editor::new_note → core::app::files::finish_write` (path)
- `tests::editor::new_note → core::app::files::start_write` (path)
- `tests::editor::note_to_spec → core::app::files::start_write` (path)
- `tests::editor::note_to_spec → core::chat_input::composer_msg::Out` (path)
- `tests::editor::note_to_spec → core::shared::Chip` (path)
- `tests::editor::note_to_spec → core::transcript::thread::session_key` (path)
- `tests::editor::read_window_marks → core::app::events::agent_msg` (path)
- `tests::editor::write_conflicts → core::app::conflict::holds_op` (path)
- `tests::editor::write_conflicts → core::app::wake::SAVING_AFTER` (path)
- `tests::evidence::snapshots → core::side_chats::names::fork_key` (path)
- `tests::find::find → core::app::files::open_file` (path)
- `tests::find::find_code → core::find::mode::FindMode` (path)
- `tests::find::find_list → core::find::mode::FindMode` (path)
- `tests::find::find_modes → core::find::mode::FindMode` (path)
- `tests::find::find_pages → core::find::mode::FindMode` (path)
- `tests::find::find_rules → core::app::spec::SPEC_BUTTON` (path)
- `tests::find::find_rules → core::find::mode::FindMode` (path)
- `tests::find::find_search → core::find::mode::FindMode` (path)
- `tests::find::find_sort → core::find::mode::FindMode` (path)
- `tests::lsp_end_all → core::lsp::LIMITS` (path)
- `tests::sessions_term::activity → core::transcript::thread::session_key` (path)
- `tests::sessions_term::attention → core::side_chats::names::fork_key` (path)
- `tests::sessions_term::attention → core::transcript::thread::session_key` (path)
- `tests::sessions_term::background → core::transcript::thread::session_key` (path)
- `tests::sessions_term::cli_messages → core::transcript::thread::session_key` (path)
- `tests::sessions_term::core_messages → core::app::events::agent_msg` (path)
- `tests::sessions_term::core_messages → core::app::files::reload` (path)
- `tests::sessions_term::core_messages → core::app::files::start_write` (path)
- `tests::sessions_term::core_messages → core::app::info::flash` (path)
- `tests::sessions_term::core_messages → core::app::modes::toggle_tree` (path)
- `tests::sessions_term::core_messages → core::app::step::run` (path)
- `tests::sessions_term::core_messages → core::app::tree::show_tree_view` (path)
- `tests::sessions_term::core_messages → core::transcript::thread::session_key` (path)
- `tests::sessions_term::handoff → core::hold::HOLD_AGAIN` (path)
- `tests::sessions_term::handoff → core::transcript::thread::session_key` (path)
- `tests::sessions_term::session_names → core::app::chat::attach_pasted_image` (path)
- `tests::sessions_term::session_names → core::names::STEP_TIME` (path)
- `tests::sessions_term::session_names → core::transcript::thread::session_key` (path)
- `tests::sessions_term::sessions → core::transcript::thread::session_key` (path)
- `tests::sessions_term::terminal → core::shared::SESSIONS` (path)
- `tests::sessions_term::terminal → core::transcript::thread::session_key` (path)
- `tests::sessions_term::terminal_output → core::transcript::thread::session_key` (path)
- `tests::tree_worktrees::branch → core::app::float::open_float` (path)
- `tests::tree_worktrees::branch → core::ui::memo::bytes_hashed` (path)
- `tests::tree_worktrees::doc_tabs → core::app::files::start_write` (path)
- `tests::tree_worktrees::doc_tabs → core::app::float::open_float` (path)
- `tests::tree_worktrees::doc_tabs → core::app::modes::toggle_tree` (path)
- `tests::tree_worktrees::forks → core::app::chat::ask` (path)
- `tests::tree_worktrees::forks → core::shared::SESSIONS` (path)
- `tests::tree_worktrees::forks → core::transcript::thread::CHAT_KEY` (path)
- `tests::tree_worktrees::forks → core::transcript::thread::session_key` (path)
- `tests::tree_worktrees::rename → core::app::files::finish_write` (path)
- `tests::tree_worktrees::rename → core::app::files::start_write` (path)
- `tests::tree_worktrees::tree_open → core::transcript::thread::CHAT_KEY` (path)
- `tests::tree_worktrees::tree_text → core::app::tree::show_tree_view` (path)
- `tests::tree_worktrees::tree_views → core::app::tree::apply_tree_view` (path)
- `tests::tree_worktrees::tree_views → core::app::tree::show_tree_view` (path)
- `tests::tree_worktrees::watch_limit → core::watch_limit::GRACE` (path)
- `tests::tree_worktrees::work → core::app::chat::ensure_agent` (path)
- `tests::tree_worktrees::work → core::app::delta::switch_base` (path)
- `tests::tree_worktrees::work → core::app::work::interact` (path)
- `tests::tree_worktrees::work → core::app::work::recap::recap_now` (path)
- `tests::tree_worktrees::work → core::work::ENGAGED` (path)
- `tests::tree_worktrees::worktree → core::app::chat::ensure_agent` (path)
- `tests::tree_worktrees::worktree → core::app::chat::switch_session` (path)
- `tests::tree_worktrees::worktree → core::app::files::start_write` (path)
- `tests::tree_worktrees::worktree → core::app::tree::show_tree_view` (path)
- `tests::tree_worktrees::worktree → core::library::prompt::FilePrompt` (path)
- `tests::tree_worktrees::worktree → core::transcript::thread::session_key` (path)
- `tests::tree_worktrees::worktree_base → core::app::delta::switch_base` (path)
- `tests::tree_worktrees::worktree_base → core::app::tree::show_tree_view` (path)
- `tests::tree_worktrees::worktree_base → core::app::work::toggle_delta` (path)
- `tests::tree_worktrees::worktree_base → core::base_pick::window::Stage` (path)
- `tests::tree_worktrees::worktree_base → core::work::base::Base` (path)
- `tests::tree_worktrees::worktree_moves → core::app::tree::show_tree_view` (path)
- `tests::ui_panes::active_panel → core::app::chat::toggle_chat` (path)
- `tests::ui_panes::active_panel → core::app::files::open_file` (path)
- `tests::ui_panes::active_panel → core::app::files::start_write` (path)
- `tests::ui_panes::active_panel → core::app::input::open_help` (path)
- `tests::ui_panes::active_panel → core::app::modes::picker_msg` (path)
- `tests::ui_panes::box_keys → core::app::modes::picker_msg` (path)
- `tests::ui_panes::driver_draw → core::app::files::open_file` (path)
- `tests::ui_panes::driver_draw → core::app::fit::fit` (path)
- `tests::ui_panes::fonts_tip → core::transcript::thread::CHAT_KEY` (path)
- `tests::ui_panes::help_keys → core::app::modes::open_notes` (path)
- `tests::ui_panes::interactivity → core::app::chat::open_panel` (path)
- `tests::ui_panes::interactivity → core::app::chat::switch_session` (path)
- `tests::ui_panes::interactivity → core::app::chat::toggle_chat` (path)
- `tests::ui_panes::interactivity → core::app::files::open_file` (path)
- `tests::ui_panes::interactivity → core::app::files::start_write` (path)
- `tests::ui_panes::interactivity → core::app::float::open_float` (path)
- `tests::ui_panes::interactivity → core::app::input::open_help` (path)
- `tests::ui_panes::interactivity → core::app::modes::open_notes` (path)
- `tests::ui_panes::interactivity → core::app::modes::picker_msg` (path)
- `tests::ui_panes::interactivity → core::app::modes::toggle_tree` (path)
- `tests::ui_panes::interactivity → core::app::step::run` (path)
- `tests::ui_panes::interactivity → core::app::steps::open_step_file` (path)
- `tests::ui_panes::interactivity → core::app::tree::show_tree_view` (path)
- `tests::ui_panes::interactivity → core::app::work::toggle_delta` (path)
- `tests::ui_panes::interactivity → core::transcript::thread::session_key` (path)
- `tests::ui_panes::jumps → core::app::float::open_float` (path)
- `tests::ui_panes::jumps → core::transcript::thread::session_key` (path)
- `tests::ui_panes::key_change → core::app::modes::picker_msg` (path)
- `tests::ui_panes::keymap_hints → core::app::modes::open_notes` (path)
- `tests::ui_panes::keymap_hints → core::app::tree::show_tree_view` (path)
- `tests::ui_panes::keymap_hints → core::app::work::review::review_key` (path)
- `tests::ui_panes::keymap_hints → core::find::mode::FindMode` (path)
- `tests::ui_panes::layout → core::app::input::open_help` (path)
- `tests::ui_panes::layout → core::app::modes::picker_msg` (path)
- `tests::ui_panes::links → core::app::steps::open_step_file` (path)
- `tests::ui_panes::links → core::transcript::thread::session_key` (path)
- `tests::ui_panes::lofi → core::music::State` (path)
- `tests::ui_panes::lofi → core::transcript::thread::session_key` (path)
- `tests::ui_panes::pane_click → core::app::input::open_help` (path)
- `tests::ui_panes::side_panels → core::app::chat::toggle_chat` (path)
- `tests::ui_panes::side_panels → core::app::modes::picker_msg` (path)
- `tests::ui_panes::side_panels → core::app::work::toggle_delta` (path)
- `tests::ui_panes::tips → core::app::info::flash` (path)
- `tests::ui_panes::ui_flows → core::library::prompt::FilePrompt` (path)
- `tests::ui_panes::upgrade_button → core::version::RELEASE_BUILD` (path)
- `tests::ui_panes::wakes → core::app::files::open_file` (path)
- `tests::ui_panes::wakes → core::app::wake::SETTLE_EVERY` (path)
- `tests::write_mode_copies → core::app::files::save` (path)

### `governance_exceptions`

- `numbers.frame_reads` (issue 160)
- `numbers.model_cells` (issue 160)
- `numbers.model_changers` (issue 160)
- `numbers.parent_doors` (issue 188)
- `numbers.test_arrange` (issue 160)
- `numbers.graph_core_cross_edges` (issue 187)
- `numbers.graph_core_to_io` (issue 188)
- `numbers.graph_cross_edges` (by design 2026-12-13)
- `numbers.graph_foreign_reads` (by design 2026-12-13)
- `numbers.graph_split_structs` (by design 2026-12-13)
- `numbers.tea_components_without_alone_test` (issue 187)
- `numbers.tea_components_without_shape` (issue 187)
- `numbers.tea_edges_past_the_parent` (issue 187)
- `numbers.tea_flat_messages` (issue 187)
- `numbers.tea_runtime_past_update` (issue 188)
- `numbers.tea_tests_past_update` (by design 2026-12-16)
- `tea_flat_messages_kept.core::app::cmd::Cmd::Highlight` (issue 187)
- `tea_flat_messages_kept.core::app::cmd::Cmd::LoadState` (issue 187)
- `tea_flat_messages_kept.core::app::cmd::Cmd::ReadClipboard` (issue 187)
- `tea_flat_messages_kept.core::app::msg::Msg::Clipboard` (issue 187)
- `tea_flat_messages_kept.core::app::msg::Msg::Drawn` (issue 187)
- `tea_flat_messages_kept.core::app::msg::Msg::Focus` (issue 187)
- `tea_flat_messages_kept.core::app::msg::Msg::Frame` (issue 187)
- `tea_flat_messages_kept.core::app::msg::Msg::Highlighted` (issue 187)
- `tea_flat_messages_kept.core::app::msg::Msg::Key` (issue 187)
- `tea_flat_messages_kept.core::app::msg::Msg::Keyboard` (issue 187)
- `tea_flat_messages_kept.core::app::msg::Msg::Paste` (issue 187)
- `tea_flat_messages_kept.core::app::msg::Msg::Pointer` (issue 187)
- `tea_flat_messages_kept.core::app::msg::Msg::Resize` (issue 187)
- `tea_flat_messages_kept.core::app::msg::Msg::StateLoaded` (issue 187)
- `tea_flat_messages_kept.core::app::msg::Msg::Tick` (issue 187)
- `alone_programs.lsp_end_all` (by design 2026-12-12)
- `alone_programs.project_structure` (by design 2026-12-12)
- `alone_programs.write_mode_copies` (by design 2026-12-12)
- `alone_programs.zz_scan` (by design 2026-12-12)
- `burn_down_lists.tests/unformatted-files.txt` (issue 210)
- `external_programs.src/agent/acp.rs` (by design 2026-11-20)
- `external_programs.src/agent/api/cli.rs` (by design 2026-11-20)
- `external_programs.src/bin/` (by design 2026-11-20)
- `external_programs.src/board/mod.rs` (by design 2026-11-20)
- `external_programs.src/board/tools_posts.rs` (by design 2026-11-20)
- `external_programs.src/docs/disk.rs` (by design 2026-11-20)
- `external_programs.src/lsp/programs.rs` (by design 2026-12-10)
- `external_programs.src/lsp/session.rs` (by design 2026-12-10)
- `external_programs.src/main.rs` (by design 2026-11-20)
- `external_programs.src/music/output.rs` (by design 2026-11-20)
- `external_programs.src/runtime/perform_forks.rs` (by design 2026-11-20)
- `external_programs.src/runtime/terminal_sound.rs` (by design 2026-11-20)
- `external_programs.src/session/pty.rs` (by design 2026-11-20)
- `external_programs.src/setup/doctor/agent_checks.rs` (by design 2026-11-20)
- `external_programs.src/setup/doctor/fonts.rs` (by design 2026-11-20)
- `external_programs.src/setup/doctor/mod.rs` (by design 2026-11-20)
- `external_programs.src/setup/doctor/setup.rs` (by design 2026-11-20)
- `external_programs.src/setup/doctor/upgrade.rs` (by design 2026-11-20)
- `external_programs.src/setup/fonts/recipe.rs` (by design 2026-11-20)
- `external_programs.src/setup/fonts/remote.rs` (by design 2026-11-20)
- `external_programs.src/setup/sync/git.rs` (by design 2026-11-20)
- `external_programs.src/setup/sync/mod.rs` (by design 2026-11-20)
- `external_programs.src/text/clipboard.rs` (by design 2026-11-20)
- `own_writes.src/agent/acp.rs` (by design 2026-11-18)
- `own_writes.src/atomic.rs` (by design 2026-11-18)
- `own_writes.src/atomic/in_place.rs` (by design 2026-12-13)
- `own_writes.src/atomic/lock.rs` (by design 2026-12-13)
- `own_writes.src/bin/` (by design 2026-11-18)
- `own_writes.src/board/journal.rs` (by design 2026-11-18)
- `own_writes.src/runtime/perform.rs` (by design 2026-11-18)
- `own_writes.src/runtime/tty.rs` (by design 2026-12-13)
- `own_writes.src/session/pty.rs` (by design 2026-11-18)
- `own_writes.src/setup/doctor/upgrade.rs` (by design 2026-11-18)
- `own_writes.src/setup/fonts/install.rs` (by design 2026-11-18)
- `own_writes.src/setup/fonts/mod.rs` (by design 2026-11-18)
- `own_writes.src/setup/state.rs` (by design 2026-11-18)
- `own_writes.src/setup/sync/lock.rs` (by design 2026-12-13)
- `own_writes.src/setup/sync/mirror.rs` (by design 2026-12-13)
- `own_writes.src/setup/sync/pull.rs` (by design 2026-12-13)
- `own_writes.src/tea_demo/runtime/safe_file.rs` (by design 2026-12-13)
- `own_writes.src/tea_demo/runtime/telemetry.rs` (by design 2026-12-13)
- `own_writes.src/tea_demo/runtime/test_folder.rs` (by design 2026-12-13)
- `own_writes.src/telemetry/log.rs` (by design 2026-12-13)
- `own_writes.src/test_folder.rs` (by design 2026-12-13)
- `own_writes.src/text/clipboard.rs` (by design 2026-11-18)
- `rename_writes.src/atomic.rs` (by design 2026-11-29)
- `rename_writes.src/atomic/backup.rs` (by design 2026-11-29)
- `rename_writes.src/board/beats.rs` (by design 2026-11-29)
- `rename_writes.src/board/journal.rs` (by design 2026-11-29)
- `rename_writes.src/runtime/perform.rs` (by design 2026-11-29)
- `rename_writes.src/runtime/perform_files.rs` (by design 2026-11-29)
- `rename_writes.src/setup/answers.rs` (by design 2026-11-29)
- `rename_writes.src/setup/doctor/fix.rs` (by design 2026-11-29)
- `rename_writes.src/setup/fonts/install.rs` (by design 2026-11-29)
- `rename_writes.src/setup/sync/` (by design 2026-12-13)
- `system_calls.src/bin/zendo-mock-panic/main.rs` (by design 2026-12-13)
- `system_calls.src/board/mod.rs` (by design 2026-12-13)
- `system_calls.src/procs/macos.rs` (by design 2026-12-13)
- `system_calls.src/procs/mod.rs` (by design 2026-12-13)
- `system_calls.src/runtime/tty.rs` (by design 2026-12-13)
- `system_calls.src/session/pty.rs` (by design 2026-12-13)
- `system_calls.src/session/pty_io.rs` (by design 2026-12-13)
- `system_calls.src/session/stops.rs` (by design 2026-12-13)
- `system_calls.src/session/teller.rs` (by design 2026-12-13)
- `system_calls.src/setup/config/change.rs` (by design 2026-12-13)
- `system_calls.src/testing/waits.rs` (by design 2026-12-13)
