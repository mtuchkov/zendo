# The type graph of the app

Written by `tests/governance/app_graph.rs` with `ZENDO_UPDATE_GRAPH=1` (ADR 0040); do not change it by hand. The test compares the summary with the code, and `tests/graph-baseline.toml` holds the numbers that only go down. The full graph `tests/app-graph.dot` is for reading as text and for diffs; it has hundreds of clusters, Graphviz does not render it, and no test compares it, so only a run with `ZENDO_UPDATE_GRAPH=1` keeps it current. `tests/app-graph-top.dot` has one node per top module or core component, renders, and the test compares it whole, as the summary.

## Summary

<!-- summary -->
| Key | Count |
| --- | ---: |
| `graph_cross_edges` | 1060 |
| `graph_core_cross_edges` | 715 |
| `graph_split_structs` | 56 |
| `graph_foreign_reads` | 585 |
| `graph_core_to_io` | 0 |
| `graph_component_cycle_cut` | 17 |
| `graph_top_cycle_cut` | 32 |
| `tea_components_without_shape` | 19 |
| `tea_edges_past_the_parent` | 343 |
| `tea_flat_messages` | 26 |
| `tea_components_without_alone_test` | 4 |
| `tea_runtime_past_update` | 0 |
| `tea_tests_past_update` | 0 |
| `tea_edges_through_the_root` | 62 |
| `governance_exceptions` | 101 |
<!-- end of summary -->

## Top modules of `src/`

An edge is the number of distinct pairs of nodes, of all kinds.

```mermaid
graph LR
    agent[agent] -->|28| core[core]
    agent[agent] -->|2| mcp[mcp]
    agent[agent] -->|1| text[text]
    atomic[atomic] -->|1| setup[setup]
    bin[bin] -->|4| runtime[runtime]
    board[board] -->|1| atomic[atomic]
    board[board] -->|23| core[core]
    board[board] -->|1| procs[procs]
    board[board] -->|3| text[text]
    core[core] -->|143| keys[keys]
    core[core] -->|5| responsiveness[responsiveness]
    core[core] -->|349| text[text]
    docs[docs] -->|3| atomic[atomic]
    docs[docs] -->|13| core[core]
    docs[docs] -->|2| repo[repo]
    docs[docs] -->|2| setup[setup]
    docs[docs] -->|10| text[text]
    lsp[lsp] -->|28| core[core]
    lsp[lsp] -->|2| procs[procs]
    main[main] -->|1| atomic[atomic]
    main[main] -->|4| board[board]
    main[main] -->|13| core[core]
    main[main] -->|1| keys[keys]
    main[main] -->|1| mcp[mcp]
    main[main] -->|2| repo[repo]
    main[main] -->|10| runtime[runtime]
    main[main] -->|35| setup[setup]
    main[main] -->|1| tea_demo[tea_demo]
    main[main] -->|1| telemetry[telemetry]
    main[main] -->|2| text[text]
    mcp[mcp] -->|5| board[board]
    mcp[mcp] -->|3| core[core]
    mcp[mcp] -->|1| setup[setup]
    mcp[mcp] -->|1| text[text]
    procs[procs] -->|3| core[core]
    responsiveness[responsiveness] -->|4| core[core]
    responsiveness[responsiveness] -->|3| keys[keys]
    runtime[runtime] -->|5| agent[agent]
    runtime[runtime] -->|21| atomic[atomic]
    runtime[runtime] -->|6| board[board]
    runtime[runtime] -->|447| core[core]
    runtime[runtime] -->|22| docs[docs]
    runtime[runtime] -->|1| keys[keys]
    runtime[runtime] -->|4| lsp[lsp]
    runtime[runtime] -->|2| procs[procs]
    runtime[runtime] -->|3| repo[repo]
    runtime[runtime] -->|2| session[session]
    runtime[runtime] -->|32| setup[setup]
    runtime[runtime] -->|4| telemetry[telemetry]
    runtime[runtime] -->|56| text[text]
    session[session] -->|21| core[core]
    session[session] -->|1| mcp[mcp]
    session[session] -->|1| setup[setup]
    session[session] -->|4| text[text]
    setup[setup] -->|28| atomic[atomic]
    setup[setup] -->|54| core[core]
    setup[setup] -->|6| docs[docs]
    setup[setup] -->|7| keys[keys]
    setup[setup] -->|5| lsp[lsp]
    setup[setup] -->|6| repo[repo]
    setup[setup] -->|2| runtime[runtime]
    setup[setup] -->|9| text[text]
    telemetry[telemetry] -->|3| core[core]
    telemetry[telemetry] -->|1| setup[setup]
    text[text] -->|21| core[core]
    text[text] -->|1| docs[docs]
    text[text] -->|1| setup[setup]
```

## Components of `src/core`

```mermaid
graph LR
    agent[agent] -->|9| board_link[board_link]
    agent[agent] -->|13| chat_input[chat_input]
    agent[agent] -->|5| hold[hold]
    agent[agent] -->|5| images[images]
    agent[agent] -->|6| jobs[jobs]
    agent[agent] -->|11| link[link]
    agent[agent] -->|3| names[names]
    agent[agent] -->|6| root[root]
    agent[agent] -->|36| shared[shared]
    agent[agent] -->|10| side_chats[side_chats]
    agent[agent] -->|7| terms_io[terms_io]
    agent[agent] -->|3| titles[titles]
    agent[agent] -->|14| transcript[transcript]
    agent_log[agent_log] -->|2| shared[shared]
    background[background] -->|6| shared[shared]
    base_pick[base_pick] -->|3| shared[shared]
    board_link[board_link] -->|12| shared[shared]
    chat_input[chat_input] -->|51| shared[shared]
    codenav[codenav] -->|16| lsp[lsp]
    codenav[codenav] -->|18| nav[nav]
    codenav[codenav] -->|19| shared[shared]
    conflicts[conflicts] -->|8| shared[shared]
    docs[docs] -->|12| conflicts[conflicts]
    docs[docs] -->|17| editor[editor]
    docs[docs] -->|10| find[find]
    docs[docs] -->|6| large[large]
    docs[docs] -->|20| library[library]
    docs[docs] -->|5| logs[logs]
    docs[docs] -->|5| root[root]
    docs[docs] -->|26| shared[shared]
    docs[docs] -->|8| tabs[tabs]
    docs[docs] -->|12| tree[tree]
    docs[docs] -->|8| work[work]
    docs[docs] -->|18| writes[writes]
    editor[editor] -->|2| root[root]
    editor[editor] -->|8| shared[shared]
    find[find] -->|34| shared[shared]
    jobs[jobs] -->|3| meta[meta]
    jobs[jobs] -->|6| recaps[recaps]
    jobs[jobs] -->|4| reviews[reviews]
    jobs[jobs] -->|3| root[root]
    jobs[jobs] -->|2| shared[shared]
    large[large] -->|26| shared[shared]
    leaving[leaving] -->|5| agent_log[agent_log]
    leaving[leaving] -->|5| background[background]
    leaving[leaving] -->|6| ending[ending]
    library[library] -->|56| shared[shared]
    link[link] -->|12| shared[shared]
    link_open[link_open] -->|5| shared[shared]
    look[look] -->|9| fonts[fonts]
    look[look] -->|7| picker[picker]
    lsp[lsp] -->|20| shared[shared]
    names[names] -->|3| shared[shared]
    nav[nav] -->|32| shared[shared]
    pointer[pointer] -->|4| shared[shared]
    recaps[recaps] -->|3| shared[shared]
    rekey[rekey] -->|4| shared[shared]
    reviews[reviews] -->|1| shared[shared]
    root[root] -->|145| agent[agent]
    root[root] -->|11| base_pick[base_pick]
    root[root] -->|2| board_link[board_link]
    root[root] -->|29| chat_input[chat_input]
    root[root] -->|21| codenav[codenav]
    root[root] -->|12| codex_trust[codex_trust]
    root[root] -->|9| conflicts[conflicts]
    root[root] -->|5| copies[copies]
    root[root] -->|161| docs[docs]
    root[root] -->|207| editor[editor]
    root[root] -->|12| find[find]
    root[root] -->|6| help[help]
    root[root] -->|7| hold[hold]
    root[root] -->|16| jobs[jobs]
    root[root] -->|6| key_seq[key_seq]
    root[root] -->|2| large[large]
    root[root] -->|15| leaving[leaving]
    root[root] -->|48| library[library]
    root[root] -->|11| link_open[link_open]
    root[root] -->|2| logs[logs]
    root[root] -->|34| look[look]
    root[root] -->|6| meta[meta]
    root[root] -->|4| names[names]
    root[root] -->|21| pointer[pointer]
    root[root] -->|6| recaps[recaps]
    root[root] -->|21| rekey[rekey]
    root[root] -->|6| reviews[reviews]
    root[root] -->|434| shared[shared]
    root[root] -->|9| side[side]
    root[root] -->|27| side_chats[side_chats]
    root[root] -->|17| sound[sound]
    root[root] -->|7| status[status]
    root[root] -->|8| syntax_ask[syntax_ask]
    root[root] -->|13| tabs[tabs]
    root[root] -->|15| terms_io[terms_io]
    root[root] -->|12| tips[tips]
    root[root] -->|9| titles[titles]
    root[root] -->|73| transcript[transcript]
    root[root] -->|11| tree[tree]
    root[root] -->|11| version[version]
    root[root] -->|11| watch_limit[watch_limit]
    root[root] -->|7| work[work]
    root[root] -->|9| writes[writes]
    side_chats[side_chats] -->|8| shared[shared]
    sound[sound] -->|5| attention[attention]
    sound[sound] -->|6| music[music]
    tabs[tabs] -->|16| shared[shared]
    terms_io[terms_io] -->|19| shared[shared]
    transcript[transcript] -->|1| root[root]
    transcript[transcript] -->|47| shared[shared]
    tree[tree] -->|15| shared[shared]
    work[work] -->|11| shared[shared]
    writes[writes] -->|6| shared[shared]
```

## Component tree

Read it before you add or move a component: each component of `src/core` under its parent, with its model, its messages and its out-messages. The parent of a component is the deepest component that holds a model of it in a field; a component that no other one holds is a child of the root.

- **root**: model `App`, `ChatView`, `Held`, `Overlays`, `StepWait`, `TabRun`, `Waits`; messages `Msg`, `StepMsg`, `WaitMsg`; out-messages `Out`, `StepOut`, `WaitOut`; parent none
  - **agent**: model `Agent`; messages `Msg`; out-messages `InputOut`, `Out`; parent `root`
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
  - **base_pick**: model `BasePick`; messages `Msg`; out-messages `Out`; parent `root`
  - **codenav**: model `CodeNav`; messages `Msg`; out-messages `Out`; parent `root`
    - **lsp**: model `Lsp`; messages `Msg`; out-messages `Out`; parent `codenav`
    - **nav**: model `Comments`, `Hover`, `Nav`, `Occ`; messages `Msg`; out-messages `Out`; parent `codenav`
  - **codex_trust**: model `CodexTrust`; messages `Msg`; out-messages `Out`; parent `root`
  - **copies**: model `Copies`; messages `Msg`; out-messages `Out`; parent `root`
  - **docs**: model `Docs`; messages `FieldMsg`, `Msg`, `PlainMsg`; out-messages `Out`; parent `root`
    - **conflicts**: model `Conflicts`; messages `Msg`; out-messages `Out`; parent `docs`
    - **editor**: model `Document`, `Writer`; messages `Msg`, `PlainMsg`; out-messages `Out`; parent `docs`
    - **find**: model `Find`, `Symbols`; messages `Msg`; out-messages `Out`; parent `docs`
    - **large**: model `LargeDocs`; messages `Msg`; out-messages `Out`; parent `docs`
    - **library**: model `Library`, `Peek`; messages `Msg`; out-messages `Out`; parent `docs`
    - **logs**: model `Logs`; messages `Msg`; out-messages `Out`; parent `docs`
    - **tabs**: model `Classes`, `Sessions`, `Tabs`; messages `Msg`, `SessionMsg`; out-messages `Out`; parent `docs`
    - **tree**: model `FileTree`; messages `Msg`; out-messages `Out`; parent `docs`
    - **work**: model `Work`; messages `Msg`; out-messages `Out`; parent `docs`
    - **writes**: model `Writes`; messages `Msg`; out-messages `Out`; parent `docs`
  - **help**: model `KeyHelp`; messages `Msg`; out-messages none; parent `root`
  - **key_seq**: model `KeySeq`; messages `Msg`; out-messages none; parent `root`
  - **leaving**: model `Leaving`; messages `Msg`; out-messages `Out`; parent `root`
    - **agent_log**: model `AgentLog`; messages `Msg`; out-messages `Out`; parent `leaving`
    - **background**: model `Background`; messages `Msg`; out-messages `Out`; parent `leaving`
    - **ending**: model `Ending`; messages `Msg`; out-messages `Out`; parent `leaving`
  - **link_open**: model `LinkOpen`; messages `Msg`; out-messages `Out`; parent `root`
  - **look**: model `Look`; messages `Msg`; out-messages `Out`; parent `root`
    - **fonts**: model `FontTip`; messages `Msg`; out-messages `Out`; parent `look`
    - **picker**: model `ThemePicker`; messages `Msg`; out-messages `Out`; parent `look`
  - **pointer**: model `Gesture`, `Pointer`; messages `Msg`; out-messages `Out`; parent `root`
  - **rekey**: model `Rekey`; messages `Msg`; out-messages `Out`; parent `root`
  - **side**: model `SidePanels`; messages `Msg`; out-messages none; parent `root`
  - **sound**: model `Sound`; messages `Msg`; out-messages `Out`; parent `root`
    - **attention**: model `Attention`; messages `Msg`; out-messages `Out`; parent `sound`
    - **music**: model `Music`; messages `Msg`; out-messages `Out`; parent `sound`
  - **status**: model `Status`; messages `Msg`; out-messages none; parent `root`
  - **syntax_ask**: model `SyntaxAsk`; messages `Msg`; out-messages `Out`; parent `root`
  - **tips**: model `Tips`; messages `Msg`; out-messages `Out`; parent `root`
  - **version**: model `Update`; messages `Msg`; out-messages `Out`; parent `root`
  - **watch_limit**: model `WatchLimit`; messages `Msg`; out-messages `Out`; parent `root`

## Fan-out

The 20 types with the largest fan-out.

| Type | Fan-out | Fan-in | Instability |
| --- | ---: | ---: | ---: |
| `runtime::driver::Driver` | 77 | 0 | 1.00 |
| `core::docs::Docs` | 70 | 95 | 0.42 |
| `core::agent::Agent` | 67 | 70 | 0.49 |
| `core::library::Library` | 39 | 2 | 0.95 |
| `text::markdown::kept::Kept` | 38 | 16 | 0.70 |
| `core::chat_input::composer::Composer` | 36 | 4 | 0.90 |
| `core::find::Find` | 35 | 4 | 0.90 |
| `core::app::App` | 34 | 169 | 0.17 |
| `runtime::executor::Executor` | 34 | 6 | 0.85 |
| `core::codenav::CodeNav` | 32 | 7 | 0.82 |
| `runtime::services::Services` | 32 | 2 | 0.94 |
| `core::lsp::Lsp` | 29 | 1 | 0.97 |
| `core::app::cmd::Cmd` | 27 | 60 | 0.31 |
| `core::app::msg::Msg` | 27 | 25 | 0.52 |
| `core::large::owner::Large` | 27 | 2 | 0.93 |
| `core::agent::Msg` | 25 | 63 | 0.28 |
| `core::chat_input::pane::ChatPane` | 25 | 1 | 0.96 |
| `core::shared::tree::Tree` | 23 | 1 | 0.96 |
| `core::docs::msg::Msg` | 22 | 44 | 0.33 |
| `setup::config::UserConfig` | 22 | 27 | 0.45 |

## Cohesion of the top modules

| Group | Cohesion | Inner | All | Leaving edges by target |
| --- | ---: | ---: | ---: | --- |
| `mcp` | 0.00 | 0 | 10 | board: Ctx, Journal, board::fn, board::schema::fn, board::tools::fn; core/shared: core::shared::fn; core/side_chats: core::side_chats::names::fn; core/transcript: core::transcript::thread::fn; setup: setup::exe::fn; text: text::session_ids::fn |
| `main` | 0.08 | 6 | 77 | atomic: atomic::lock::fn; board: Journal, Watch, board::fn, board::watch::fn; core/root: App, Config, Config.agent_env, Config.notes_repo, Config.offline, Config.root, Config.user_config, Machine, core::app::info::fn, core::app::new::fn, core::app::query::fn; core/shared: AgentEnv, AgentEnv.off, AgentEnv.problems, AgentEnv.untrusted, NotesRepo, Settings, core::shared::codex_home::fn; keys: keys::fn; mcp: mcp::fn; repo: Limits, repo::fn; runtime: Restore, Start, runtime::clock::fn, runtime::exit::fn, runtime::fn, runtime::lsp_client::fn, runtime::syntax_load::fn, runtime::terminal::fn, runtime::terminal::modes::fn, runtime::terminal::start::fn; setup: Answers, Command, DoctorFlags, Layered.cfg, Owner, Paths, Syncer, Terminal, UserConfig, UserConfig.highlight, setup::answers::fn, setup::config::agent_env::fn, setup::config::fn, setup::config::layers::fn, setup::config::move_old::fn, setup::config::notes::fn, setup::config::paths::fn, setup::config::settings_read::fn, setup::config::trust::fn, setup::doctor::checks::fn, setup::doctor::fonts::fn, setup::doctor::notes::fn, setup::doctor::off::fn, setup::doctor::project::fn, setup::doctor::setup::fn, setup::doctor::upgrade::fn, setup::exe::fn, setup::fonts::fn, setup::fonts::recipe::fn, setup::state::fn, setup::sync::fn; tea_demo: tea_demo::runtime::fn; telemetry: Telemetry; text: text::session_ids::fn, text::zendo_dir::fn |
| `docs` | 0.35 | 16 | 46 | atomic: atomic::in_place::fn, atomic::lock::fn; core/shared: Note, Opened, RecapInput, Scan, Scan.named, Scan.notes, Scan.root, Source, Structure, Structure.entries, StructureNow, core::shared::structure::fn; repo: repo::fn; setup: Problem, setup::doctor::fix::fn; text: Hue, Ink, Row, Tone, text::find_member::fn, text::fnv::fn, text::ink::fn, text::markdown::wrap::fn, text::worktree::fn |
| `board` | 0.39 | 18 | 46 | atomic: atomic::fn; core/shared: Event, How, Kind, Lease.live, Line, Msg, Msg.kind, Post, Post.repo, PostState, PostState.end, PostState.post, SessionInfo, State, State.channels_of, State.choice, State.claimed, State.live_posts, State.msgs, Status, core::shared::board::compact::fn, core::shared::board::fn, core::shared::fn; procs: procs::fn; text: text::session_ids::fn |
| `procs` | 0.40 | 2 | 5 | core/shared: Proc |
| `runtime` | 0.43 | 459 | 1064 | agent: AgentHandle, LightAsk, agent::api::ask::fn, agent::api::fn, agent::fn; atomic: Locked, Step, atomic::fn, atomic::in_place::fn, atomic::lock::fn, atomic::stop::fn; board: Beat, Journal, Place, board::fn; core/agent: Cmd, Msg; core/agent_log: Cmd, Msg; core/attention: Msg, SafeCmd; core/background: Cmd, Msg; core/base_pick: Answer, Cmd, Found, Msg; core/board_link: BoardAsk, BoardWatch, BoardWatch.clone, BoardWatch.dir, BoardWatch.posts, BoardWatch.repo, BoardWatch.sessions, Cmd, Msg; core/chat_input: Cmd, Msg, News, News.into; core/codenav: Cmd, Sub; core/codex_trust: Cmd, Msg, Question, Told; core/conflicts: Cmd, Cmd.path, Found, News, News.into, Side, Version, Version.hash, Versions, Versions.backup, Versions.file; core/copies: Cmd, Msg; core/docs: Cmd, Docs.moves_waiting, Docs.texts_in_no_file, Docs.writes, Docs.writes_held_by_moves, EditorPlain, FindPlain, LibraryPlain, News, PlainMsg, TreePlain, WorkPlain; core/editor: Cmd, Msg, News, News.into, PlainMsg; core/find: Cmd, News, WorkerCmd; core/fonts: Cmd, Font, Msg, SafeCmd; core/jobs: Cmd, Msg, Msg.into; core/large: Base, Base.block, Check, Check.block, Check.first, Check.stamp, Check.sums, Cmd, Draft, Failure, News, News.into, Saved, Scan, Scan.index, Scan.stamp, Scan.sums, Stamp, Stamp.file, Stamp.len, Written; core/leaving: Cmd, Leaving.pgids, Msg; core/library: Cmd, Msg, News, News.into; core/link: Cmd, Find, Find.env, Find.hints, Find.kind, Find.names, News, Question; core/link_open: Cmd, CodeLine.every, CodeLine.hashes, CodeLine.lang, CodeLine.line, LinkAsk, LinkAsk.dirs, LinkAsk.doc, LinkAsk.found, LinkAsk.notes, News, Opening; core/look: Cmd, SafeCmd; core/lsp: Key.checkout, Key.language, Looked, LspCmd, News, Run, Run.clone, Run.key, Wanted, Wanted.command, Wanted.limits, Wanted.options, Wanted.run; core/music: Cmd, Msg, Output; core/pointer: Cmd, Msg; core/rekey: Cmd, FloatButton, KeyTarget, KeyTarget.action, KeyTarget.pane, KeysNow, Msg; core/root: App, Caret, Caret.block, Caret.color, Cmd, Config, Config.agent_env, Config.root, Config.user_config, Machine, Msg, Own, PasteInto, Pointed, SafeCmd, Saved, Setting, Sub, Target, Task, Under, core::app::cli::fn, core::app::count::fn, core::app::find::fn, core::app::fit::fn, core::app::lsp::fn, core::app::new::fn, core::app::query::fn, core::app::side_info::fn, core::app::step::fn, core::app::sub::fn, core::app::wake::fn, core::ui::caret::fn; core/shared: AgentEnv.sources, Api, Ask, Ask.text, At, At.instant, At.local, AtBase, AtBase.said, AtBase.text, BaseHash, BaseSaid, BaseSaid.unread, Change, ChangeKind, Cmd, DirAsk, Event, FileOp, FileRequest, FindRules, Focus, Hit, Hit.count, Hit.exact, Hit.snippets, How, Language, LogFailure, Look, Look.branches, Look.clone, Look.exist, Look.notes, Look.number, Look.open, Look.root, Look.sessions, Look.stamp, Made, Note, Out, OwnText.made, Refusal, Rev, Scan, Scan.clone, Scan.root, Scan.want, Scanned, Scanned.against, Scanned.changes, Scanned.scan, Scanned.with_made, Seen, Sized, Snippet, Source, Sources, Sources.profile, Stamp, Ticket, View, Visible, Waiting, Want, Wrap; core/side_chats: Cmd, ForkEdit.blind, ForkEdit.paths, ForkEdit.tree, Told, Told.into; core/sound: Cmd, SafeCmd; core/status: Msg; core/syntax_ask: Cmd, Msg; core/tabs: Cmd, Facts, Files, Files.checkout, Files.tabs, Nested, News, News.into; core/terms_io: Msg, News, TermCmd; core/tips: Cmd, Msg; core/transcript: Msg; core/tree: Cmd, Msg, News, News.into; core/version: Msg; core/watch_limit: Msg; core/work: Cmd, Diffed, News, News.into; core/writes: Cmd, News, View.failed, View.running, Writes.view; docs: Bases, Bases.dirs, Bases.doc, Bases.home, Bases.notes, Delta.added, Delta.is_empty, Delta.removed, docs::delta::fn, docs::disk::fn, docs::link_find::fn, docs::notes::fn, docs::search_lines::fn, docs::structure::fn, docs::tree::fn, docs::tree::worktree::fn; keys: Pane.name; lsp: Start, lsp::detect::fn, lsp::session::fn; procs: procs::fn; repo: repo::fn; session: Resume, Sessions, Sessions.finish, Sessions.news, Sessions.notify, Sessions.open, Sessions.open_shell, Sessions.paste, Sessions.printed, Sessions.put, Sessions.screens, Sessions.scroll, Sessions.size, Sessions.stop_all, Sessions.tell, Sessions.text, Sessions.watch, Sessions.write; setup: Answers, Layered.cfg, Recipes, Syncer, System, UserConfig, UserConfig.find, UserConfig.highlight, UserConfig.keymap, UserConfig.keymap_in, UserConfig.tips, setup::codex_trust::fn, setup::config::agent_env::fn, setup::config::file_choice::fn, setup::config::fn, setup::config::keys_write::fn, setup::config::layers::fn, setup::config::lsp_choice::fn, setup::config::paths::fn, setup::doctor::version::fn, setup::fonts::catalog::fn, setup::fonts::fn, setup::fonts::recipe::fn, setup::logs::fn, setup::state::fn, setup::sync::git::fn; telemetry: Telemetry, Telemetry.finish, Telemetry.finish_until, Telemetry.record, Telemetry.tick; text: CodeKinds, CodeKinds.clone, CodeKinds.is_code, Config, DateFormat, Decor, DeltaText.label, DeltaText.new, DeltaText.old, DeltaText.rel, Diff, DiffAsk, DiffAsk.key, DiffAsk.label, DiffAsk.new, DiffAsk.old, DiffAsk.path, DiffAsk.width, Edits.apply, Engine, Engine.on, Engine.problems, Filled, Found, Highlight, Kept, LineIndex, LineIndex.block, LineIndex.bytes, LineIndex.push, LineIndex.shrink_to_fit, PathQuery, Read.bytes, Region, Selection, Selection.chat, Selection.region, Shared.clone, Syntaxes, Syntaxes.install, Target, text::answers::fn, text::clipboard::fn, text::code::fn, text::decor::run::fn, text::find_member::fn, text::fnv::fn, text::git_ref::fn, text::highlight::fn, text::link_ref::fn, text::markdown::fn, text::note_hash::fn, text::note_names::fn, text::paths::fn, text::session_ids::fn, text::shared::fn, text::syntaxes::fn, text::windows::fn, text::worktree::fn, text::zendo_dir::fn |
| `responsiveness` | 0.53 | 8 | 15 | core/shared: Event, Trigger; keys: Pane, keys::actions::fn |
| `telemetry` | 0.60 | 6 | 10 | core/shared: Event, Event.wait, Trigger; setup: setup::config::paths::fn |
| `agent` | 0.60 | 47 | 78 | core/shared: Api, Api.effort, Api.env, Api.model, Api.path, Attachment, Choice, Cmd, Command, DiffView, Event, Kind, Pick, Question, ToolInfo, ToolState, core::shared::agent::attach::fn; mcp: mcp::fn; text: text::clipboard::fn |
| `lsp` | 0.62 | 49 | 79 | core/shared: Access, Answer, CallItem, Cmd, Encoding, End, Event, Kind, Language, Language.name, Limits, Limits.initialize, Limits.stop, Occurrence, Place, Progress, Symbol, Token, Token.kind, Token.modifiers, core::shared::lsp::position::fn; procs: procs::fn |
| `bin` | 0.67 | 8 | 12 | runtime: Restore, Writer, runtime::terminal::modes::fn, runtime::tty::fn |
| `session` | 0.68 | 58 | 85 | core/shared: Command, Fact, Message, News, Output, Snap, State, core::shared::session::fn; mcp: mcp::fn; setup: setup::exe::fn; text: text::codex_hooks::fn, text::hooks::fn, text::shell::fn, text::terminal::fn |
| `setup` | 0.79 | 431 | 548 | atomic: Locked, atomic::fn, atomic::in_place::fn, atomic::lock::fn, atomic::update::fn; core/root: Setting; core/shared: AgentEnv, AgentEnv.agents_error, AgentEnv.clone, AgentEnv.off, AgentEnv.problems, AgentEnv.profile, AgentEnv.sources, AgentEnv.untrusted, AgentEnv.vars, Choice, Cmd, Entry, Entry.off, Entry.on, Event, FindConfig, Kind, Language, Language.command, Language.install, Language.name, Listed.choice, Listed.through, NotesRepo, NotesRepo.serialize, Profile, Profile.dir, Profile.entry, Profile.package, Profile.version, RepoFile, RepoFile.allowed, RepoFile.home, RepoFile.root, RepoFile.user, Settings, Sources, Sources.profile, Sources.repo, State, Structure, Structure.entries, core::shared::find_rules::problems::fn, core::shared::lsp::choice::fn, core::shared::lsp::entry::fn, core::shared::profile::fn, core::shared::settings::fn; core/version: core::version::fn; docs: Issue, Report.issues, Report.parsed, docs::delta::fn, docs::structure::check::fn, docs::structure::fn; keys: KeySeq, KeySpec, Keymap, Pane; lsp: Programs, Server, System, lsp::detect::fn; repo: Limits, repo::fn; runtime: runtime::music::fn, runtime::syntax_load::fn; text: Config, Loglets, text::answers::fn, text::codex_hooks::fn, text::zendo_dir::fn |
| `core` | 0.92 | 5566 | 6063 | keys: Clash, Key, KeySeq, KeySeq.label, KeySeq.spec, KeySpec, Keymap, Keymap.act, Keymap.first, Keymap.get, Keymap.get_or_plain, Keymap.has_default_key, Keymap.hint, Keymap.key, Keymap.keys_of, Keymap.legacy, Pane, Pane.name, keys::act::resolve::fn, keys::actions::fn, keys::free::fn, keys::seq::fn; responsiveness: Responsiveness, Responsiveness.drawn, Responsiveness.end, Responsiveness.framed, Responsiveness.frames, Responsiveness.input, Responsiveness.ran, Responsiveness.take, Stamp, Work; text: Annotation, Ask, BlockState, BlockView, BlockView.above, BlockView.code, BlockView.line, BlockView.line_rows, BlockView.lines, BlockView.row, BlockView.rows, BlockView.src, BlockView.starts, BlockView.state, BlockView.text, Code, Code.paint, CodeKinds, CodeKinds.is_code, DateFormat, DateKey, Decor, Decor.diff, Decor.is_empty, DeltaText, DiffAsk, DiffAsk.key, Dir, DocLog, Editor, Editor.after, Editor.anchor, Editor.as_own_document, Editor.backspace, Editor.clear_text, Editor.clone, Editor.col, Editor.commit, Editor.cursor_visual, Editor.date, Editor.delete, Editor.delete_selection_or, Editor.dirty, Editor.enter, Editor.external_next, Editor.flush, Editor.in_fence, Editor.is_empty, Editor.keep_external, Editor.left, Editor.lines, Editor.logged_again, Editor.move_to_end, Editor.on_edge, Editor.opens_fence, Editor.resume, Editor.right, Editor.row, Editor.segments, Editor.select_with, Editor.selected_text, Editor.selection, Editor.set_line, Editor.slashes_to_date, Editor.spare_wanted, Editor.take, Editor.take_spare, Editor.text, Editor.touched_since, Editor.trim_text_end, Editor.type_over, Editor.type_str, Editor.version, Editor.vertical, Editor.want_x, Edits, Edits.edited, Edits.lines, Edits.memory, Edits.replace, Field, Field.chars, Field.cursor, Field.is_empty, Field.key, Field.paste, Field.replace_at, Field.set, Field.starts_with, Field.strip_prefix, Field.text, Field.trim, Found, Found.end, Found.start, Found.target, Highlight, Hue, Ink, Kept, Kept.anchor_rows, Kept.annotate, Kept.block_of_line, Kept.block_of_word, Kept.blocks_in, Kept.comment, Kept.is_code, Kept.live, Kept.remade, Kept.renders, Kept.reserve, Kept.totals, Kept.view, Kind, Line, LineIndex, LineIndex.block, LineIndex.lines, Lit, Live, Live.block, Live.cursor, Live.gain, Live.line, Live.row, Live.rows, Live.words, Live.words_before, Loglet, Loglets, Loglets.text, Mark, PathQuery, Piece, Place, Range, Read, Read.bytes, Read.kind, Refused, Region, Remade, Remade.from, Remade.number, Remade.to, Rendered.code, Rendered.lines, Rendered.rows, Rendered.starts, Rendered.words, Row, Row.clock, Row.fill, Row.filled, Row.text, Selection, Selection.anchor, Selection.chat, Selection.head, Selection.rect, Selection.region, Shape, Shape.budget, Shared, Shared.as_bytes, Shared.clone, Shared.contains, Shared.len, Shared.place, Shared.split_whitespace, SharedLog, SoftStop, SoftStop.step, Target, Tone, Typed, Windows, Windows.first_reads, Windows.held, text::align::fn, text::answers::fn, text::boxtable::fn, text::code::fn, text::codex_hooks::fn, text::counts::fn, text::decor::fn, text::edit::fn, text::editor::fn, text::find_member::fn, text::fnv::fn, text::git_ref::fn, text::ink::fn, text::link_ref::fn, text::markdown::blocks::fn, text::markdown::code::fn, text::markdown::fn, text::markdown::split::fn, text::markdown::wrap::fn, text::merge3::fn, text::note_hash::fn, text::note_names::fn, text::paths::fn, text::select::fn, text::session_ids::fn, text::shell::fn, text::terminal::fn, text::windows::fn, text::worktree::fn, text::zendo_dir::fn |
| `atomic` | 0.94 | 16 | 17 | setup: setup::config::paths::fn |
| `text` | 0.96 | 501 | 524 | core/root: Fast, Theme, Theme.acc, Theme.acc2, Theme.add, Theme.bg, Theme.del, Theme.dim, Theme.fg, Theme.line, Theme.panel, Theme.sel, core::ui::ink::fn, core::ui::memo::fn, core::ui::theme::fn; core/shared: FindRules, Verdict, core::shared::fn; docs: docs::delta::fn; setup: setup::config::paths::fn |
| `keys` | 1.00 | 52 | 52 |  |
| `repo` | 1.00 | 1 | 1 |  |
| `tea_demo` | 1.00 | 338 | 338 |  |
| `test_folder` | 1.00 | 1 | 1 |  |

## Cohesion of the components of `src/core`

| Group | Cohesion | Inner | All | Leaving edges by target |
| --- | ---: | ---: | ---: | --- |
| `agent` | 0.15 | 23 | 151 | core/board_link: BoardLink, BoardLink.holds, BoardLink.opened, BoardLink.watch, BoardWatch, Cmd, Msg, Out, Session, core::board_link::fn; core/chat_input: AtKey, ChatPane, ChatPane.at_open, ChatPane.chip_file, ChatPane.chip_files, ChatPane.chip_labels, ChatPane.chip_text, ChatPane.chip_window, ChatPane.chip_window_lines, ChatPane.chip_window_open, ChatPane.chip_window_rows, ChatPane.chip_window_scroll, ChatPane.context_about, ChatPane.date_open, ChatPane.doc_selected, ChatPane.due_at, ChatPane.history_entry, ChatPane.in_code, ChatPane.input_blank, ChatPane.input_cursor, ChatPane.input_empty, ChatPane.input_rows, ChatPane.input_selected, ChatPane.input_selection, ChatPane.input_text, ChatPane.input_view, ChatPane.pick_rows, ChatPane.picks, ChatPane.sends_image, ChatPane.slash_commands, ChatPane.slash_open, ChatPane.tools_cursor, Cmd, EditMsg, EditOut, Msg, News, Out; core/hold: Hold, Msg, Out, core::hold::fn; core/images: ImageNames, Msg, Out, core::images::fn; core/jobs: Cmd, Jobs, Jobs.has_no_job, Jobs.recap_at, Jobs.takes_job, Jobs.writes_recap_of, Msg, Out; core/link: AgentLink, AgentLink.api_pending, AgentLink.api_ready, AgentLink.asks, AgentLink.asks_title, AgentLink.cannot_fork, AgentLink.down, AgentLink.name, AgentLink.naming_off, AgentLink.ready, AgentLink.running, AgentLink.starting, AgentLink.takes_images, AgentLink.waits_since, Cmd, Msg, Need, News, Out, Question; core/names: Msg, Names, Out; core/root: ChatView, Msg, Out; core/shared: Api, Ask, At, At.instant, Attachment, Chip, ChipHead, Choice, Cmd, Event, InputDraft, InputView, Item, Kind, Message, Msg, Outgoing, Pick, Picks, Programs, Question, SavedChip, SessionInfo, State, Ticket, ToolInfo.error, ToolInfo.place, ToolUse, core::shared::fn; core/side_chats: Cmd, Msg, Out, Permission, SideChats, Told, core::side_chats::fn, core::side_chats::names::fn; core/terms_io: Msg, News, Out, Said, TermCmd, Terminals, Terminals.born, Terminals.busy, Terminals.draw, Terminals.free_terminal, Terminals.full_screen, Terminals.pane_slot, Terminals.pid, Terminals.quit_waits, Terminals.result_text, Terminals.results, Terminals.running, Terminals.running_fork, Terminals.shown, Terminals.slot_of_fork, Terminals.state, Terminals.text, Terminals.zendo_id, core::terms_io::fn; core/titles: Msg, Out, Titles; core/transcript: Msg, Out, Threads, Threads.any_busy, core::transcript::fn, core::transcript::thread::fn |
| `codenav` | 0.16 | 10 | 64 | core/lsp: Held, Key, Lsp, Lsp.ready, Lsp.running, Lsp.serves, Lsp.state, Lsp.view, Lsp.wake_at, Lsp.wants_text, LspCmd, Msg, News, Other, Out, Seen, State, View.indexing, View.server, Want, Wanted; core/nav: Landed, Msg, Nav, Nav.hover_due_at, Nav.occ_due_at, Nav.view, Nav.waits, Out, Seen, View.hover, View.marks; core/shared: Answer, At, At.from, At.line, Here, Kind, Language, Mark, Name, Place.column, Place.line, Place.path, Shown, Shows, Spot, Spot.doc, Symbol, Symbol.item, Symbol.name, Symbol.place; text: Row |
| `leaving` | 0.20 | 4 | 20 | core/agent_log: AgentLog, Cmd, Msg, Out; core/background: Background, Background.count, Background.draw, Background.height, Background.pgids, Cmd, Msg, Out; core/ending: Decided, Ending, Ending.view, Msg, Out, Shown.ends |
| `jobs` | 0.25 | 6 | 24 | core/meta: Metadata, Msg, Out; core/recaps: Cmd, Msg, News, Out, Recaps, Recaps.auto_at, Recaps.reads; core/reviews: Msg, Out, Reviews; core/root: RecapJob, RecapJob.auto, RecapJob.buf, RecapJob.failed, RecapJob.hash, RecapJob.meta, RecapJob.name, RecapJob.rel, RecapJob.review, RecapJob.text, RecapJob.title; core/shared: At, At.instant, RecapInput |
| `docs` | 0.27 | 59 | 216 | core/conflicts: Cmd, Cmd.path, Conflicts, Conflicts.holds, Conflicts.text_of_zendo, Conflicts.view, Msg, News, Out, Version, Versions, View; core/editor: Change, Cmd, Mode, Msg, News, Out, PlainMsg, Writer, Writer.asks_external, Writer.edit_anchor, Writer.edit_cursor, Writer.edit_dirty, Writer.edit_line, Writer.edit_lines, Writer.edit_selected_text, Writer.edit_selection, Writer.edit_text, Writer.edit_version, Writer.edit_want_x, Writer.float_failed, Writer.float_open, Writer.float_opened, Writer.held_text, Writer.held_version, Writer.idle, Writer.last_edit, Writer.path, Writer.read_cursor, Writer.read_last_row, Writer.read_place, Writer.read_scroll, Writer.read_selection, Writer.read_selects, Writer.say_key, Writer.undoes_external, Writer.unsaved_of, Writer.writing, Writer.written_docs, core::editor::read::fn, core::editor::step::fn; core/find: Cmd, Find, Find.view, Msg, News, Out, View; core/large: Cmd, LargeDocs, LargeDocs.autosave_waits, LargeDocs.counted, LargeDocs.draw, LargeDocs.saving, LargeDocs.shows, LargeDocs.viewing, LargeDocs.writes, Msg, News, Out; core/library: Answer, Asked, Cmd, Cmd.in_order, Cmd.see_from, Cmd.ticket, Cmd.with_root, Library, Library.as_is, Library.body_of, Library.branch_at, Library.chosen, Library.complete_folder, Library.confirm_text, Library.current, Library.current_rel, Library.follows, Library.free_path, Library.head_moved, Library.in_root, Library.is_there, Library.last_look, Library.note_facts, Library.note_index, Library.notes_of_folder, Library.notes_rev, Library.open_in_repo, Library.open_note, Library.prompt_waits, Library.recap_next, Library.rule_stamps, Library.rules_for, Library.shared_body_of, Library.shows, Library.tag_patterns, Library.templates, Library.text_of, Library.titles, Library.today, Library.view, Library.waiting_load, Library.words_for, Library.worktree_of, Msg, News, Out, View; core/logs: Kept, Kept.log, Kept.text, Logs, Logs.has, Logs.view, Msg, Out; core/root: Cmd, Task; core/shared: At, At.instant, At.local, Draw, Facts, FileOp, FileRequest, LastDoc, Note, OwnText, Part, Sized, Ticket, Visible, Waiting, Waiting.file, Waiting.kept, Waiting.path; core/tabs: Cmd, Msg, News, Out, Sessions, Sessions.all, Sessions.of, Tabs; core/tree: Cmd, FileTree, FileTree.base_name, FileTree.view, Msg, News, Note, Open, Out, View; core/work: Cmd, Msg, News, Out, View, View.counts, View.open, Work, Work.base_label, Work.base_with_text, Work.diff_of, Work.recap_rows, Work.recaps_laid, Work.view; core/writes: Cmd, Msg, News, Out, Writes, Writes.held_paths, Writes.new_again, Writes.runs, Writes.text_of, Writes.unsaved, Writes.waiting_paths, Writes.waits; text: Kept, Row, Shared, Typed, text::merge3::fn |
| `library` | 0.28 | 26 | 93 | core/shared: At, At.instant, At.local, Changed, Changed.came, Facts, FileOp, FileRequest, Latest, Latest.cancel, Latest.edit, Latest.is_waiting, Latest.resolve, Latest.start, Latest.value, Latest.waiting, Look, Note, Note.path, Other, Place, Refusal, Seen, Seen.absent, Seen.backups, Seen.branches, Seen.git, Seen.notes, Seen.number, Seen.open, Seen.prompt, Seen.repo, Seen.stamps, Seen.structure, Seen.worktrees, Stamp, Store, Store.dir, Store.rel, Store.root, Structure, StructureNow, StructureNow.issues, StructureNow.seen, StructureNow.structure, Ticket, Visible, Wrap, core::shared::rank::fn, core::shared::state::fn; text: Field, Field.cursor, Field.replace_at, Field.text, Kept, Shared, Typed, text::note_names::fn, text::worktree::fn |
| `help` | 0.33 | 1 | 3 | keys: Pane |
| `key_seq` | 0.38 | 6 | 16 | keys: Key, Keymap, Pane |
| `look` | 0.38 | 10 | 26 | core/fonts: Cmd, FontTip, FontTip.view, Key, Msg, Out, SafeCmd, Shown.button, Shown.items, Shown.selected, Shown.tip; core/picker: Hit, Key, Msg, Out, Shown.list, Shown.theme, ThemePicker, ThemePicker.open, ThemePicker.view |
| `transcript` | 0.39 | 54 | 139 | core/root: core::ui::memo::fn; core/shared: Ask, Ask.as_ref, Ask.at, Ask.cursor, Ask.done, Ask.picks, Ask.questions, Ask.request, At, At.instant, Attachment, Item, Items, Items.append, Items.change, Items.change_last, Items.clone, Items.get, Items.insert, Items.last, Items.last_question, Items.last_user, Items.len, Items.new_conversation, Items.number, Items.open_tools, Items.push, Items.running_run, Items.tool, Message, Outgoing, Outgoing.attach, Outgoing.command, Outgoing.n, Outgoing.question, Outgoing.reads, Outgoing.sent, Outgoing.text, Pick, State, ToolInfo.error, ToolInfo.exit, ToolInfo.input, ToolInfo.output, ToolInfo.place, ToolState, ToolState.ended, ToolUse, ToolUse.id, ToolUse.info, ToolUse.kind, ToolUse.open, ToolUse.started, ToolUse.state, ToolUse.title, core::shared::chip_text::fn, core::shared::fn, core::shared::session::message::fn; text: Code, Code.paint, Hue, Ink, Lit, Place, Rendered.lines, Rendered.rows, Row, Row.clock, Row.fill, Row.filled, Tone, text::ink::fn, text::markdown::fn, text::markdown::split::fn, text::markdown::wrap::fn, text::shell::fn |
| `sound` | 0.39 | 7 | 18 | core/attention: Attention, Attention.blinking, Attention.blinks, Attention.focused, Attention.fork_since, Attention.forks, Attention.forks_since, Attention.since, Attention.sound, Msg, Out, SafeCmd; core/music: Cmd, Msg, Music, Music.view, Out, Shown.lit |
| `logs` | 0.43 | 6 | 14 | text: DocLog, Loglet, Loglets, Shared, SharedLog |
| `writes` | 0.44 | 11 | 25 | core/shared: AfterWrite, BaseHash; text: Shared, text::merge3::fn |
| `tree` | 0.46 | 16 | 35 | core/shared: ChangeKind, Kind, Row, Scan, Scanned, StructureNow, StructureNow.structure, Tree, Tree.base_name, Tree.base_of, Tree.can_show, Tree.change, Tree.changes, Tree.changes_dir, Tree.collapse_all, Tree.deleted, Tree.error, Tree.expand_all, Tree.files, Tree.filter_label, Tree.find, Tree.find_regex, Tree.hint_until, Tree.main_checkout, Tree.moved_here, Tree.next_view, Tree.notes, Tree.notes_view, Tree.own_moves, Tree.project_head, Tree.reveal, Tree.root, Tree.rows, Tree.said_of_selected, Tree.scan, Tree.scan_in, Tree.scanned, Tree.scanning, Tree.scroll, Tree.sel, Tree.set_base, Tree.set_own_moves, Tree.settle, Tree.shown_base, Tree.stale, Tree.structure, Tree.toggle, Tree.view, Tree.views, Tree.walking, Tree.watched, Tree.worktree, View, View.is_worktree, View.name; text: Field, Typed |
| `nav` | 0.46 | 29 | 63 | core/shared: Access, At, CallItem, Here, Kind, Mark, Name, Occurrence, Occurrence.access, Occurrence.from, Occurrence.line, Occurrence.to, Shown, Spot; text: Row |
| `board_link` | 0.48 | 11 | 23 | core/shared: End, Event, How, Line, Msg, SessionInfo, State, State.apply, State.choice, State.history, State.live_posts, State.msg, State.msgs, State.pending, State.taken, State.taken_as, core::shared::board::fn, core::shared::fn |
| `work` | 0.50 | 19 | 38 | core/shared: AtBase, BaseSaid, Latest, Latest.cancel, Latest.resolve, Latest.start, Latest.value, Rev, Ticket; text: DeltaText, DiffAsk, DiffAsk.key, Rendered.lines, Row, text::markdown::fn |
| `rekey` | 0.51 | 27 | 53 | core/shared: Api, Names; keys: Clash, Key, KeySeq, KeySeq.label, KeySeq.spec, Keymap, Keymap.legacy, Pane, Pane.name, keys::actions::fn, keys::free::fn, keys::seq::fn |
| `terms_io` | 0.51 | 21 | 41 | core/shared: Command, Fact, Message, News, News.ended, News.facts, News.finished, News.messages, Output, Output.command, Output.done, Output.dropped, Output.exit, Output.text, Programs, Programs.home, Programs.shell, Snap, State, core::shared::fn, core::shared::session::fn; text: text::terminal::fn |
| `find` | 0.52 | 48 | 92 | core/shared: Ask, DirAsk, FindRules, FindRules.included, FindRules.order, FindRules.page, FindRules.rank_by_path, FindRules.rank_by_text, Hit, Latest, Latest.resolve, Latest.start, Latest.value, Note, Order, Order.name, Order.other, Out, Snippet, Sources, Symbol, Ticket; text: CodeKinds, CodeKinds.is_code, Field, Field.key, Field.paste, Field.set, Field.starts_with, Field.strip_prefix, Field.trim, Kept, Typed, text::find_member::fn |
| `pointer` | 0.52 | 11 | 21 | core/shared: Focus; text: Region, Selection, Selection.region |
| `chat_input` | 0.53 | 61 | 116 | core/shared: At, At.instant, Attachment, Chip, Chip.attach, Chip.context, Chip.label, ChipHead, Command, Command.description, Command.name, DraftChip, DraftChip.file, DraftChip.image, InputDraft, InputDraft.about, InputDraft.chips, InputDraft.context, InputDraft.default, InputDraft.text, InputView, Latest, Latest.cancel, Latest.resolve, Latest.start, Opened, Picks, Question, SavedChip, Sent, Sent.chips, Sent.text, Ticket, core::shared::chip_text::fn, core::shared::fn, core::shared::rank::fn; text: DateFormat, DateKey, Editor, Editor.backspace, Editor.clear_text, Editor.clone, Editor.col, Editor.commit, Editor.cursor_visual, Editor.date, Editor.delete, Editor.delete_selection_or, Editor.dirty, Editor.enter, Editor.in_fence, Editor.is_empty, Editor.left, Editor.lines, Editor.move_to_end, Editor.on_edge, Editor.opens_fence, Editor.right, Editor.row, Editor.segments, Editor.select_with, Editor.selected_text, Editor.selection, Editor.slashes_to_date, Editor.take, Editor.text, Editor.type_over, Editor.type_str, Editor.vertical, text::edit::fn |
| `root` | 0.55 | 2120 | 3884 | core/agent: Agent, Agent.agent_down, Agent.agent_name, Agent.agent_ready, Agent.agent_running, Agent.agent_starts, Agent.agent_waits_since, Agent.answers, Agent.at_open, Agent.board_holds, Agent.board_watch, Agent.born, Agent.cannot_fork, Agent.chip_files, Agent.chip_labels, Agent.chip_window, Agent.chip_window_lines, Agent.chip_window_open, Agent.chip_window_rows, Agent.context_about, Agent.doc_selected, Agent.drafts_due_at, Agent.draw, Agent.free_terminal, Agent.full_screen, Agent.has_board, Agent.history_entry, Agent.hold, Agent.idle, Agent.input_blank, Agent.input_empty, Agent.input_rows, Agent.input_selected, Agent.input_text, Agent.input_view, Agent.jobs, Agent.light_pending, Agent.light_ready, Agent.names, Agent.naming_off, Agent.pane_slot, Agent.pick_rows, Agent.picks, Agent.quit_waits, Agent.recap_at, Agent.result_text, Agent.running_fork, Agent.sends_image, Agent.shown_slots, Agent.sides, Agent.slash_open, Agent.slot_pid, Agent.slot_runs, Agent.slot_state, Agent.takes_images, Agent.takes_job, Agent.takes_worktree_recap, Agent.terminal_results, Agent.threads, Agent.title_asked, Agent.titles, Agent.tools_cursor, Agent.view, Agent.writes_recap_of, Agent.zendo_id, Cmd, Heard, InputOut, Msg, Out, Start, core::agent::fn; core/base_pick: BasePick, BasePick.armed, BasePick.window, Cmd, Label, Msg, Out, Stage, Window; core/board_link: BoardWatch, Session; core/chat_input: ChipMove, Cmd, EditMsg, Msg; core/codenav: Cmd, CodeNav, CodeNav.hover_due_at, CodeNav.indexing, CodeNav.occ_due_at, CodeNav.ready, CodeNav.server, CodeNav.serves, CodeNav.subs, CodeNav.view, CodeNav.waits, CodeNav.wake_at, CodeNav.wants_text, Msg, Out, Sub, View.hover, View.marks; core/codex_trust: Answer, Cmd, CodexTrust, CodexTrust.asking, CodexTrust.asking_recipe, Msg, Out; core/conflicts: Light, Msg, Row, Side, View.can_explain, View.explanation, View.name, View.rows, View.scroll, View.shows, View.words, Window.above, Window.below, Window.len, Window.start, core::conflicts::view::fn; core/copies: Cmd, Copies, Msg, Out; core/docs: Cmd, Cmd.backup_in_order, Cmd.large_in_order, Cmd.library_in_order, Cmd.see_from, Cmd.structure_read, Cmd.task, Cmd.with_root, Docs, Docs.all_tabs, Docs.as_is, Docs.as_now, Docs.asks_external, Docs.backup_holds, Docs.base_name, Docs.body_of, Docs.branch_at, Docs.chosen_document, Docs.complete_folder, Docs.confirm_text, Docs.conflicts_view, Docs.delta_base_label, Docs.delta_base_text, Docs.delta_diff, Docs.delta_open, Docs.edit_anchor, Docs.edit_cursor, Docs.edit_dirty, Docs.edit_line, Docs.edit_lines, Docs.edit_path, Docs.edit_selected_text, Docs.edit_selection, Docs.edit_text, Docs.edit_version, Docs.edit_want_x, Docs.find_view, Docs.float_failed, Docs.float_open, Docs.float_opened, Docs.follows, Docs.free_path, Docs.has_log, Docs.head_moved, Docs.held_after, Docs.held_text, Docs.held_version, Docs.idle, Docs.in_root, Docs.is_there, Docs.large_autosave_waits, Docs.large_draw, Docs.large_lines, Docs.large_open, Docs.large_saving, Docs.large_shows, Docs.large_writes, Docs.last_edit, Docs.last_look, Docs.library_view, Docs.moves_from, Docs.moves_into, Docs.moves_refused, Docs.moves_under, Docs.moves_wait, Docs.note_facts, Docs.note_index, Docs.prompt_waits, Docs.read_cursor, Docs.read_last_row, Docs.read_place, Docs.read_scroll, Docs.read_selection, Docs.read_selects, Docs.recap_next, Docs.recap_rows, Docs.rule_stamps, Docs.rules_for, Docs.say_key, Docs.shows, Docs.tabs, Docs.tag_patterns, Docs.templates, Docs.text_of, Docs.texts_in_no_file, Docs.titles, Docs.tree_moves_under, Docs.tree_view, Docs.undoes_external, Docs.visit_counts, Docs.words_for, Docs.work_view, Docs.worktree_of, Docs.writer, Docs.writes, Docs.writing, FieldAt, FieldMsg, Follow, Msg, News, Out; core/editor: Body, Change, Column.get, Comments, Flags, Geometry, Geometry.code, Geometry.head, Geometry.kept, Geometry.key, Geometry.note, Geometry.rows, Geometry.text, LineRows, Mode, Msg, Out, Pass, Reader.anchor, Reader.at, Reader.cursor, Reader.row, Reader.scroll, Reader.selected_text, Reader.selection_rows, Reader.selection_text, Reader.table, Say, Screen, Screen.anchor, Screen.col, Screen.dirty, Screen.file, Screen.mode, Screen.row, Screen.saved_at, Screen.scroll, Screen.selection, Screen.text_selected, Seen, Seen.document, Seen.editor, Seen.file, Seen.float, Seen.held, Seen.held_hash, Seen.last_edit, Seen.mode, Seen.path, Seen.reader, Seen.say, Seen.written_document, TextPlace, TextPlace.anchor, TextPlace.cursor, TextPlace.in_head, TextPlace.lead, Texts, Writer.document, Writer.editor, Writer.float, Writer.held, Writer.mode, Writer.reader, Writer.seen, Writer.view; core/find: Msg, Out, Row, Row.at, Row.path, Row.path_hits, Row.title, View.bad_regex, View.mark, View.modes, View.more, View.notes, View.order, View.preview, View.query, View.rank, View.regex, View.rows, View.searching, View.sel, View.symbols, View.tab, View.walking; core/help: KeyHelp, KeyHelp.draw, KeyHelp.problems, KeyHelp.view, Msg; core/hold: Msg, core::hold::fn; core/jobs: Jobs.job, Jobs.reviews, Msg, Out; core/key_seq: KeySeq, KeySeq.follows, Msg, Seq; core/large: Msg; core/leaving: Cmd, Leaving, Leaving.count, Leaving.draw, Leaving.ends, Leaving.height, Leaving.pgids, Leaving.runs, Msg, Out; core/library: FilePrompt, Msg, News, Out, View.absent, View.confirm, View.current, View.has_structure, View.has_structure_file, View.in_repo, View.loading, View.marked, View.notes_dir, View.open_missing, View.opening, View.peek, View.peek_ends, View.place, View.prompt, View.prompt_text, View.refused, View.rewrap_at, View.root, View.structure_error, View.sync_label; core/link_open: Cmd, CodeLine, LinkOpen, Msg, News, NoLink, Out; core/logs: Msg; core/look: Cmd, Fonts.button, Fonts.items, Fonts.selected, Fonts.tip, Look, Look.fonts, Look.open, Look.view, Msg, Out, SafeCmd, Shown.list, Shown.theme; core/meta: Meta, Msg, core::meta::fn; core/names: Msg, Names.next_at, Out, core::names::fn; core/pointer: Cmd, Context, Msg, Out, Pointer, Pointer.view, Shown.grabbed, Shown.rows, Shown.sel, Shown.selects; core/recaps: Msg; core/rekey: Cmd, FloatButton, KeyTarget, Look, Msg, Out, Rekey, Rekey.draw, Rekey.view, Shown.button, Shown.rows; core/reviews: Msg, Review, Reviews.shown, Reviews.waits, core::reviews::fn; core/shared: AfterWrite, AgentEnv, AgentEnv.agents_error, AgentEnv.off, AgentEnv.profile, AgentEnv.shell_vars, AgentEnv.sources, AgentEnv.trusted, AgentEnv.untrusted, AgentEnv.vars, Answer, Api, Ask, At, At.instant, At.local, At.since, At.today, Attachment, Changed, Changed.absent, Changed.follow, Changed.git, Changed.notes, Changed.structure, Changed.worktree, Chip, Chip.attach, Chip.context, Chip.label, Cmd, Command, Edit, Event, Facts, Facts.body, Facts.created, Facts.hash, Facts.key, Facts.modified, Facts.path, Facts.title, FileOp, FileRequest, FileState.edits, FileState.interactions, FileState.recap, FileState.seen, FileState.visits, FileState.worked_at, FindRules, Focus, Here, Here.width, History.list, History.merge, History.push, InputView, InputView.cursor, InputView.gone, InputView.hot, InputView.lines, InputView.rows, Item, Items, Items.command_before, Kind, LastDoc, LastDoc.path, Latest, Latest.cancel, Latest.edit, Latest.resolve, Latest.start, Latest.value, Look, Message, Move, Msg, Msg.from, Msg.text, Name, Names, Names.agent, Names.cli, Names.fill, NotesRepo, Opened, Other, Outgoing, Outgoing.fresh, Outgoing.question, Outgoing.text, OwnText, Part, Picks, Place, Place.clone, Place.column, Place.line, Place.path, Place.text, Profile, Profile.cli, Profile.handoff, Profile.kind, Programs, Programs.clone, Programs.handoff, Question, Question.doc, Question.shown, Question.text, Question.with_doc, Recap, RecapInput, RecapInput.commit, RecapInput.head, RecapInput.rel, RecapInput.text, Refusal, Row, Row.depth, Row.kind, Row.name, Row.rel, Row.section, Scan, SessionInfo, Settings, Settings.auto_recap, Settings.declined, Settings.find, Settings.hint_models, Settings.keymap, Settings.keymap_file, Settings.lsp, Settings.music, Settings.name_models, Settings.sound, Settings.width, Shown, Shows, Snapshot, Source, Sources, Spot, State, State.code_column, State.column, State.drafts, State.file, State.files, State.forget_note, State.fork_numbers, State.history, State.move_note, State.moves, State.names, State.recent, State.session, State.session_docs, State.session_tabs, State.set_session, State.show_recap, State.take_session, State.text, State.theme, State.threads, State.tree, State.tree_all, State.tree_view, State.widths, Step, StepOutput, StepOutput.lines, StepOutput.title, Structure, Symbol, Symbol.container, Symbol.kind, Symbol.name, Symbol.place, Ticket, ToolUse, Trigger, View, View.is_worktree, Visible, Wrap, core::shared::board::deliver::fn, core::shared::board::fn, core::shared::codex_home::fn, core::shared::fn, core::shared::lsp::entry::fn, core::shared::profile::fn, core::shared::renamed::fn, core::shared::session::fn, core::shared::session::message::fn, core::shared::settings::fn; core/side: Msg, Side, SidePanels, SidePanels.view; core/side_chats: Msg, SideChats.forks, SideChats.get, SideChats.of, SideChats.session_of, SideChats.shown, core::side_chats::fn, core::side_chats::names::fn; core/sound: Cmd, Msg, Out, SafeCmd, Shown.music, Shown.sound, Sound, Sound.blinking, Sound.blinks, Sound.focused, Sound.fork_since, Sound.forks, Sound.forks_since, Sound.since, Sound.view; core/status: Msg, Status, Status.ends_at; core/syntax_ask: Cmd, Msg, Out, Shown.question, SyntaxAsk, SyntaxAsk.asking, SyntaxAsk.due, SyntaxAsk.view; core/tabs: Files, Msg, Out, SessionMsg, Tabs, Tabs.active, View, View.active, View.paths, Went.gone, Went.to, Whose; core/terms_io: Msg; core/tips: Cmd, Msg, Out, Tips, Tips.off, Tips.open, Tips.status, core::tips::fn; core/titles: Msg, Out, TitleJob, TitleJob.old, TitleJob.opened, Titles.live, Titles.waits, core::titles::fn; core/transcript: Choice, Frozen, Frozen.items, Frozen.laid, ItemInks, ItemInks.rows, Laid, Msg, RowPlace, Thread, Thread.items, Threads, Threads.get, Threads.values, core::transcript::laid::follow::fn, core::transcript::lay::after::fn, core::transcript::lay::chips::fn, core::transcript::lay::fn, core::transcript::lay::steps::fn, core::transcript::thread::fn; core/tree: Msg, Out, View, View.about, View.base, View.changes, View.changes_dir, View.changes_shown, View.current, View.deleted, View.error, View.extensions, View.files, View.filter, View.folder, View.hint_until, View.label, View.main_checkout, View.project, View.regex, View.rows, View.rules, View.scanning, View.scroll, View.sel, View.stale, View.view, View.views, View.walking, View.walks, View.watched, View.worktree, View.worktree_view; core/version: Msg, Out, Update, Update.view, View.latest, View.upgrades; core/watch_limit: Answer, Msg, Out, Shown.question, WatchLimit, WatchLimit.asking, WatchLimit.view; core/work: Base.name, Base.next, Msg, Out, View.base, View.open, View.scroll; core/writes: Msg, Out, View.again, Writes.none_runs, Writes.stopped_for, Writes.unsaved, Writes.view; keys: Key, KeySeq, Keymap, Keymap.act, Keymap.first, Keymap.get, Keymap.get_or_plain, Keymap.has_default_key, Keymap.hint, Keymap.key, Keymap.keys_of, Keymap.legacy, Pane, keys::act::resolve::fn, keys::actions::fn, keys::seq::fn; responsiveness: Responsiveness, Responsiveness.drawn, Responsiveness.end, Responsiveness.framed, Responsiveness.frames, Responsiveness.input, Responsiveness.ran, Responsiveness.take, Stamp, Work; text: Ask, BlockState, BlockView, BlockView.above, BlockView.code, BlockView.line, BlockView.line_rows, BlockView.lines, BlockView.row, BlockView.rows, BlockView.src, BlockView.starts, BlockView.state, BlockView.text, DateFormat, DateKey, Decor, Decor.diff, Decor.is_empty, DeltaText, DiffAsk, Dir, Editor, Editor.col, Editor.lines, Editor.row, Editor.selection, Editor.text, Editor.version, Field, Field.chars, Field.is_empty, Field.text, Field.trim, Highlight, Hue, Ink, Kept, Kept.block_of_line, Kept.block_of_word, Kept.blocks_in, Kept.is_code, Kept.totals, Kept.view, Lit, Live, Live.block, Live.cursor, Live.gain, Live.line, Live.row, Live.rows, Live.words, Live.words_before, Loglets, Mark, Place, Range, Region, Rendered.code, Rendered.lines, Rendered.rows, Rendered.starts, Rendered.words, Row, Row.text, Selection, Selection.anchor, Selection.chat, Selection.head, Selection.rect, Selection.region, Shared, SoftStop, SoftStop.step, Typed, text::align::fn, text::answers::fn, text::boxtable::fn, text::code::fn, text::codex_hooks::fn, text::counts::fn, text::decor::fn, text::editor::fn, text::find_member::fn, text::fnv::fn, text::git_ref::fn, text::ink::fn, text::link_ref::fn, text::markdown::blocks::fn, text::markdown::code::fn, text::markdown::fn, text::note_names::fn, text::paths::fn, text::select::fn, text::session_ids::fn, text::terminal::fn, text::windows::fn, text::worktree::fn, text::zendo_dir::fn |
| `large` | 0.57 | 63 | 111 | core/shared: Draw, Edit, Latest, Latest.cancel, Latest.edit, Latest.is_waiting, Latest.resolve, Latest.start, Latest.value, Move, Part, Row, Step, Ticket, Waiting, Waiting.clone, core::shared::fn; text: Edits, Edits.edited, Edits.lines, Edits.memory, Edits.replace, Kind, Line, LineIndex, LineIndex.block, LineIndex.lines, Piece, Read, Read.bytes, Read.kind, Refused, Shape, Shape.budget, Windows, Windows.first_reads, Windows.held, text::windows::fn |
| `link` | 0.60 | 18 | 30 | core/shared: Api, Attachment, Cmd, Kind |
| `names` | 0.62 | 5 | 8 | core/shared: Item, Items, Told.asked, Told.complete, Told.size |
| `side_chats` | 0.63 | 19 | 30 | core/shared: Choice, DiffView, Outgoing, Outgoing.question, core::shared::fn; text: text::session_ids::fn |
| `editor` | 0.64 | 78 | 121 | core/root: core::ui::memo::fn; core/shared: At, At.instant, At.local, LastDoc, Latest, Latest.cancel, Latest.is_waiting, Latest.resolve, Latest.start, Ticket, core::shared::fn; text: Annotation, DateFormat, DateKey, Dir, Editor, Editor.after, Editor.anchor, Editor.as_own_document, Editor.col, Editor.date, Editor.dirty, Editor.external_next, Editor.flush, Editor.keep_external, Editor.lines, Editor.logged_again, Editor.resume, Editor.row, Editor.selected_text, Editor.selection, Editor.set_line, Editor.spare_wanted, Editor.take_spare, Editor.text, Editor.touched_since, Editor.trim_text_end, Editor.version, Editor.want_x, Kept, Kept.anchor_rows, Kept.annotate, Kept.comment, Kept.live, Kept.remade, Kept.renders, Kept.reserve, Live, Loglet, Mark, Range, Remade, Remade.from, Remade.number, Remade.to, Shared, SoftStop, SoftStop.step, text::boxtable::fn, text::code::fn, text::edit::fn |
| `background` | 0.67 | 12 | 18 | core/shared: LogFailure, Proc, core::shared::procs::fn, core::shared::session::fn |
| `tabs` | 0.67 | 33 | 49 | core/shared: History, History.at, History.places, LastDoc, LastDoc.path, Latest, Latest.resolve, Latest.start, Latest.value, Latest.waiting, Saved, Saved.active, Saved.clock, Saved.docs, Saved.history, Saved.used, Ticket, Visit, core::shared::renamed::fn |
| `lsp` | 0.68 | 43 | 63 | core/shared: Answer, CallItem, Choice, Cmd, Event, Kind, Language, Language.command, Latest, Latest.cancel, Latest.resolve, Latest.start, Latest.waiting, Limits, Listed, Shows, core::shared::lsp::entry::fn, core::shared::lsp::shows::fn |
| `agent_log` | 0.71 | 5 | 7 | core/shared: LogFailure, LogFailure.words |
| `link_open` | 0.73 | 24 | 33 | core/shared: Latest, Latest.edit, Latest.resolve, Latest.start, Latest.value, Latest.waiting, Ticket; text: Found, Found.end, Found.start, Found.target, Target, text::link_ref::fn |
| `recaps` | 0.73 | 8 | 11 | core/shared: RecapInput |
| `base_pick` | 0.75 | 21 | 28 | core/shared: Latest, Latest.resolve, Latest.start, Ticket; text: Field, Field.key, Field.set, Field.text, Typed, text::git_ref::fn |
| `reviews` | 0.80 | 4 | 5 | core/shared: At, At.instant, At.local |
| `conflicts` | 0.84 | 41 | 49 | core/shared: Api, BaseHash, BaseHash.clone, Stamp |
| `shared` | 0.90 | 198 | 219 | keys: KeySpec, Keymap, Pane; text: CodeKinds, Field, Kind, Loglets, Loglets.text, PathQuery, Row, Shared, Shared.as_bytes, Shared.clone, Shared.contains, Shared.len, Shared.place, Shared.split_whitespace, text::code::fn, text::find_member::fn, text::git_ref::fn, text::note_hash::fn, text::note_names::fn, text::session_ids::fn |
| `attention` | 1.00 | 4 | 4 |  |
| `codex_trust` | 1.00 | 11 | 11 |  |
| `copies` | 1.00 | 5 | 5 |  |
| `ending` | 1.00 | 5 | 5 |  |
| `fonts` | 1.00 | 11 | 11 |  |
| `hold` | 1.00 | 3 | 3 |  |
| `images` | 1.00 | 3 | 3 |  |
| `meta` | 1.00 | 6 | 6 |  |
| `music` | 1.00 | 9 | 9 |  |
| `picker` | 1.00 | 8 | 8 |  |
| `side` | 1.00 | 7 | 7 |  |
| `status` | 1.00 | 3 | 3 |  |
| `syntax_ask` | 1.00 | 6 | 6 |  |
| `tips` | 1.00 | 5 | 5 |  |
| `titles` | 1.00 | 8 | 8 |  |
| `version` | 1.00 | 4 | 4 |  |
| `watch_limit` | 1.00 | 8 | 8 |  |

## Cohesion of the modules

Lowest first; a target is a type, or `Type.member` for a read.

| Group | Cohesion | Inner | All | Leaving edges by target |
| --- | ---: | ---: | ---: | --- |
| `agent::api::cli` | 0.00 | 0 | 3 | agent: Image, agent::api::fn; core/shared: Api, Api.effort, Api.env, Api.model, Api.path |
| `agent::sessions` | 0.00 | 0 | 4 | agent: Shared, Shared.keys, Shared.loading, agent::model::fn; core/shared: Event; mcp: mcp::fn |
| `atomic` | 0.00 | 0 | 1 | atomic: atomic::stop::fn |
| `atomic::update` | 0.00 | 0 | 1 | atomic: atomic::lock::fn |
| `bin::zendo-mock-agent::turn` | 0.00 | 0 | 1 | bin: bin::zendo-mock-agent::tasks::fn |
| `bin::zendo-mock-panic::main` | 0.00 | 0 | 4 | runtime: Restore, Writer, runtime::terminal::modes::fn, runtime::tty::fn |
| `board` | 0.00 | 0 | 1 | procs: procs::fn |
| `board::beats` | 0.00 | 0 | 1 | core/shared: SessionInfo |
| `board::tools_posts` | 0.00 | 0 | 10 | board: Ctx, Ctx.journal, Ctx.repo, Ctx.session, Journal.beats, Journal.last_beat, Journal.now, Journal.state, board::fn, board::tools::fn; core/shared: Event, Lease.live, Post, Post.repo, PostState, PostState.end, PostState.post, State, core::shared::fn |
| `core::agent::cmd` | 0.00 | 0 | 6 | core/board_link: Cmd; core/chat_input: Cmd; core/jobs: Cmd; core/link: Cmd; core/side_chats: Cmd; core/terms_io: TermCmd |
| `core::agent::lift` | 0.00 | 0 | 11 | core/agent: Agent, Cmd, InputOut, Out; core/board_link: Out; core/chat_input: EditOut, Out; core/shared: At; core/side_chats: Msg; core/transcript: Out |
| `core::agent::start` | 0.00 | 0 | 1 | core/shared: Programs |
| `core::agent::view` | 0.00 | 0 | 8 | core/root: ChatView, Msg, Out; core/shared: At; core/transcript: Msg, Out, Threads, core::transcript::fn |
| `core::app` | 0.00 | 0 | 34 | core/agent: Agent; core/base_pick: BasePick; core/codenav: CodeNav; core/copies: Copies; core/docs: Docs; core/help: KeyHelp; core/key_seq: KeySeq; core/leaving: Leaving; core/link_open: LinkOpen; core/look: Look; core/pointer: Pointer; core/rekey: Rekey; core/root: Config, Facts, Held, Overlay, Overlays, Own, StepWait, TabRun, Waits, Wakes; core/shared: At, Focus, State; core/side: SidePanels; core/sound: Sound; core/status: Status; core/syntax_ask: SyntaxAsk; core/tips: Tips; core/version: Update; core/watch_limit: WatchLimit; keys: Keymap; responsiveness: Responsiveness |
| `core::app::after` | 0.00 | 0 | 19 | core/agent: Agent.agent_down, Agent.agent_starts, Agent.born, Agent.slot_state, Agent.threads; core/docs: Docs.writer; core/editor: Pass, Seen.last_edit, Writer.seen; core/root: App, App.agent, App.cfg, App.docs, App.keys, App.now, App.state, Config.agent, core::app::fn, core::app::info::fn; core/shared: At.instant, Names.cli, State.session, core::shared::fn; core/transcript: Threads.get, core::transcript::lay::after::fn; keys: Keymap.key, Pane; text: Place, Row |
| `core::app::app_config` | 0.00 | 0 | 3 | core/shared: AgentEnv, AgentEnv.profile, NotesRepo, Programs |
| `core::app::at_keys` | 0.00 | 0 | 13 | core/agent: Msg; core/chat_input: Msg; core/docs: Docs.templates; core/root: App, App.cfg, App.docs, App.keys, Commands, Config.root, core::app::chat::inputs::fn, core::app::events::fn, core::app::info::fn, core::app::library::fn, core::app::side_info::fn; core/shared: Attachment; keys: Keymap.get, Keymap.get_or_plain |
| `core::app::attention` | 0.00 | 0 | 20 | core/agent: Agent.full_screen, Agent.pane_slot, Agent.sides, Agent.view, Agent.zendo_id, Msg; core/docs: Docs.writing; core/look: Look.open; core/root: App, App.agent, App.docs, App.look, App.now, App.sound, App.state, ChatView.shown, Commands, core::app::events::fn, core::app::files::fn, core::app::side_info::fn, core::app::sound::fn, core::app::terminal::fn, core::ui::cli::fn; core/shared: At.instant, State.session, core::shared::fn; core/side_chats: SideChats.get, SideChats.session_of, SideChats.shown; core/sound: Msg, Sound.blinks, Sound.focused, Sound.fork_since, Sound.forks, Sound.forks_since, Sound.since; core/terms_io: Msg |
| `core::app::background` | 0.00 | 0 | 19 | core/agent: Agent.slot_pid, Agent.threads, Msg; core/leaving: Leaving.pgids, Msg; core/root: App, App.agent, App.leaving, App.now, Commands, Sub, core::app::events::fn, core::app::leaving::fn, core::app::side_info::fn; core/shared: At.instant, Item, Items.command_before, core::shared::fn, core::shared::session::fn; core/transcript: Msg, Thread, Thread.items, Threads.get, Threads.values, core::transcript::thread::fn |
| `core::app::base_pick` | 0.00 | 0 | 24 | core/base_pick: Label, Msg, Out; core/rekey: Msg; core/root: App, App.base_pick, App.cfg, App.held, App.keys, App.now, App.overlays, Ask, Cmd, Commands, Config.root, Overlay, Overlays.top, PasteInto, Pointed, Target, core::app::info::fn, core::app::input::focus::fn, core::app::library::fn, core::app::rekey::fn, core::app::tree::fn, core::app::work::fn; core/shared: At.instant, Focus; keys: Keymap.get; text: text::git_ref::fn |
| `core::app::board` | 0.00 | 0 | 17 | core/agent: Agent.board_watch, Agent.has_board, Agent.slot_runs, Agent.threads, Msg, Out; core/board_link: Session; core/root: App, App.agent, App.cfg, App.now, Cmd, Commands, Config.offline, Sub, core::app::board_deliver::fn, core::app::cli::forks::fn, core::app::events::fn, core::app::side_info::fn; core/shared: At.local, SessionInfo, core::shared::fn; core/transcript: Threads.get |
| `core::app::board_deliver` | 0.00 | 0 | 32 | core/agent: Agent.threads, Msg; core/docs: Docs.library_view; core/library: View.prompt_text; core/root: App, App.agent, App.cfg, App.docs, App.now, App.state, Commands, Config.threads_key, core::app::attention::fn, core::app::board::fn, core::app::chat::asks::fn, core::app::chat::fn, core::app::events::fn, core::app::side_info::fn, core::app::sound::fn, core::app::work::names::fn; core/shared: Ask, At.instant, Item, Msg, Msg.from, Msg.text, Outgoing, Question, State.session, core::shared::board::deliver::fn, core::shared::board::fn, core::shared::fn, core::shared::session::message::fn; core/side_chats: core::side_chats::names::fn; core/sound: Msg; core/terms_io: Msg; core/transcript: Msg, Threads.get; text: text::session_ids::fn |
| `core::app::branch` | 0.00 | 0 | 19 | core/agent: Agent.chip_files; core/docs: Docs.all_tabs, Docs.branch_at, Docs.edit_path, Docs.library_view, Docs.tree_view, Docs.worktree_of, Docs.writer; core/editor: Mode, Pass, Seen.mode, Seen.path, Writer.seen; core/library: View.current, View.peek; core/look: Look.open; core/root: App, App.agent, App.cfg, App.docs, App.focus, App.look, App.state, Config.root, core::app::side_info::fn; core/shared: Focus, LastDoc, LastDoc.path, Other, State.recent, State.session, State.session_docs, State.tree, View.is_worktree, core::shared::fn; core/tree: View.view, View.worktree; text: text::worktree::fn |
| `core::app::chat` | 0.00 | 0 | 45 | core/agent: Agent.full_screen, Agent.hold, Agent.sends_image, Agent.takes_images, Agent.threads, Agent.view, Msg; core/docs: Docs.edit_dirty, Docs.edit_path, Docs.float_open, Docs.library_view, Docs.writing, Msg; core/editor: Mode, Msg, Pass; core/library: View.absent; core/look: Msg; core/root: App, App.agent, App.cfg, App.docs, App.focus, App.keys, App.state, App.tab_run, ChatView.shown, Commands, Config.agent, Config.agent_env, Config.offline, Config.root, Msg, Overlay, Panel, core::app::chat::asks::fn, core::app::chat::inputs::fn, core::app::chip_keys::tools::fn, core::app::cli::fn, core::app::events::fn, core::app::field_keys::fn, core::app::files::fn, core::app::files_apply::fn, core::app::find::fn, core::app::float::fn, core::app::info::fn, core::app::library::fn, core::app::modes::fn, core::app::overlays::fn, core::app::side_info::fn, core::app::steps::fn, core::app::terminal::fn; core/shared: AgentEnv.vars, Attachment, Focus, Question, State.session, State.tree, core::shared::fn; core/terms_io: Msg; core/transcript: Threads.get; keys: Keymap.hint, Pane; text: text::zendo_dir::fn |
| `core::app::chat::asks` | 0.00 | 0 | 22 | core/agent: Msg; core/root: App, App.cfg, App.state, Commands, Config.offline, Config.threads_key, Msg, core::app::chat::fn, core::app::chat::inputs::fn, core::app::chat::prompt::fn, core::app::cli::fn, core::app::events::fn, core::app::forks::fn, core::app::fresh::fn, core::app::info::fn, core::app::side_chat::fn, core::app::side_chat::keys::fn, core::app::side_info::fn; core/shared: Attachment, Outgoing, Outgoing.fresh, Outgoing.text, Question, Question.doc, Question.shown, Question.text, Question.with_doc, State.session; core/side_chats: core::side_chats::names::fn; core/transcript: Msg |
| `core::app::chat::inputs` | 0.00 | 0 | 21 | core/agent: Agent.chip_labels, InputOut, Msg, Out; core/chat_input: Msg; core/root: App, App.agent, App.held, App.now, Ask, Commands, Told, core::app::events::fn, core::app::held::fn, core::app::info::fn, core::app::side_info::fn, core::app::undo::fn, core::app::work::image_names::fn; core/shared: At.instant, Attachment, Chip, Question; text: DateKey |
| `core::app::chat::prompt` | 0.00 | 0 | 20 | core/agent: Agent.threads; core/docs: Docs.library_view, Docs.rules_for, Docs.writer; core/editor: Mode, Pass, Seen.editor, Seen.mode, Writer.seen; core/library: View.current, View.open_missing, View.prompt_text, View.root; core/root: App, App.agent, App.cfg, App.docs, Commands, Config.notes_dir, core::app::board::fn, core::app::chat::inputs::fn, core::app::fn, core::app::info::fn, core::app::side_info::fn, core::app::version::fn; core/transcript: Thread, Threads.get, core::transcript::thread::fn; text: Editor.lines, Editor.row, Editor.text |
| `core::app::chat_keys` | 0.00 | 0 | 49 | core/agent: Agent.history_entry, Agent.input_empty, Agent.input_text, Agent.slot_runs, Agent.threads, InputOut, Msg, Out; core/chat_input: EditMsg, Msg; core/docs: Docs.say_key, Msg; core/editor: Msg, Pass; core/root: App, App.agent, App.docs, App.focus, App.held, App.keys, App.machine, App.now, App.state, Ask, Cmd, Commands, Facts.dates, Msg, PasteInto, Then, core::app::at_keys::fn, core::app::chat::fn, core::app::chat::inputs::fn, core::app::chip_keys::tools::fn, core::app::cli::fn, core::app::cli::forks::fn, core::app::cmd::fn, core::app::events::fn, core::app::files_apply::fn, core::app::fit::fn, core::app::forks::fn, core::app::forks::io::fn, core::app::fresh::fn, core::app::info::fn, core::app::questions::fn, core::app::side_chat::fn, core::app::side_chat::keys::fn, core::app::side_info::fn, core::app::steps::fn, core::app::terminal::fn; core/shared: At.instant, At.local, Focus, History.list, History.merge, History.push, Question, State.history, State.session, core::shared::fn; core/side_chats: core::side_chats::names::fn; core/transcript: Msg, Threads.get; keys: Keymap.get, keys::act::resolve::fn |
| `core::app::chat_view::msg` | 0.00 | 0 | 3 | core/root: Refreeze; core/shared: At; text: Row |
| `core::app::chat_view::transcript::places` | 0.00 | 0 | 1 | core/transcript: RowPlace |
| `core::app::chip_keys` | 0.00 | 0 | 10 | core/agent: Msg; core/chat_input: ChipMove, Msg; core/root: App, App.keys, Commands, core::app::events::fn, core::app::info::fn, core::app::side_info::fn, core::ui::chip_view::fn; keys: Keymap.get |
| `core::app::chip_keys::tools` | 0.00 | 0 | 17 | core/agent: Agent.doc_selected, Agent.input_text, Agent.sides, Agent.tools_cursor; core/chat_input: Msg; core/docs: Docs.as_is, Docs.body_of, Docs.library_view; core/editor: Pass; core/library: View.current; core/root: App, App.agent, App.cfg, App.docs, Commands, Config.root, core::app::chip_keys::fn, core::app::fn, core::app::info::fn, core::app::side_info::fn, core::app::version::fn; core/shared: core::shared::fn; core/side_chats: SideChats.of; core/transcript: core::transcript::thread::fn |
| `core::app::cli` | 0.00 | 0 | 35 | core/agent: Agent.quit_waits, Agent.slot_runs, Agent.threads, Msg, Out; core/docs: Docs.large_saving, Docs.library_view, Docs.moves_wait, Docs.writes; core/hold: Msg; core/leaving: Msg; core/library: View.absent; core/root: App, App.agent, App.cfg, App.docs, App.keys, App.now, App.quit, App.state, Commands, Config.root, Config.threads_key, Msg, core::app::chat::fn, core::app::chat::inputs::fn, core::app::cli::codex_hooks::fn, core::app::cli::forks::fn, core::app::count::fn, core::app::events::fn, core::app::find::fn, core::app::info::fn, core::app::leaving::fn, core::app::side_info::fn, core::app::work::fn; core/shared: At.instant, Chip, Chip.attach, Chip.context, Chip.label, Item, Names.cli, State.session, core::shared::session::message::fn; core/side_chats: core::side_chats::names::fn; core/terms_io: Msg; core/transcript: Msg, Threads.get; core/writes: Writes.none_runs; keys: Keymap.get, Keymap.key, Pane |
| `core::app::cli::codex_hooks` | 0.00 | 0 | 12 | core/agent: Msg; core/codex_trust: Msg, Out; core/root: App, App.machine, Cmd, Commands, Facts.codex, core::app::cli::forks::fn, core::app::events::fn, core::app::info::fn; core/terms_io: Msg; text: text::codex_hooks::fn |
| `core::app::cli::codex_keys` | 0.00 | 0 | 10 | core/codex_trust: Answer, Msg; core/root: App, App.keys, Commands, Overlay, Pointed, Target, core::app::cli::codex_hooks::fn, core::app::syntax_question::fn; keys: Keymap.get |
| `core::app::cli::forks` | 0.00 | 0 | 25 | core/agent: Agent.hold, Agent.running_fork, Agent.view, Agent.zendo_id, Msg, Out; core/root: App, App.agent, App.cfg, App.state, ChatView.shown, Commands, Config.root, Config.threads_key, core::app::chat::asks::fn, core::app::cli::fn, core::app::cmd::fn, core::app::events::fn, core::app::forks::fn, core::app::info::fn, core::app::side_chat::keys::fn, core::app::work::names::fn; core/shared: Command, Message, Names.cli, State.session, State.set_session, core::shared::fn; core/side_chats: core::side_chats::names::fn; core/terms_io: Msg; core/transcript: Msg, core::transcript::thread::fn; text: text::session_ids::fn |
| `core::app::code_nav` | 0.00 | 0 | 41 | core/codenav: CodeNav.serves, CodeNav.waits, Msg; core/docs: Docs.edit_cursor, Docs.edit_line, Docs.edit_path, Docs.edit_version, Docs.float_open, Docs.library_view, Docs.read_scroll, Docs.writing, Msg; core/editor: Column.get, Geometry.text, Msg, Pass; core/library: View.current, View.opening; core/link_open: NoLink; core/root: App, App.codenav, App.docs, App.focus, App.keys, App.now, App.overlays, Commands, Overlay, Overlays.has, Taken, Taken.asked, Taken.cancelled, WritePlan.shown, WriteRows.spans, core::app::code_nav::comments::fn, core::app::code_nav::hover::fn, core::app::code_nav::search::fn, core::app::codenav::fn, core::app::count::fn, core::app::files::fn, core::app::files_apply::fn, core::app::fit::fn, core::app::info::fn, core::app::input::fn, core::app::jumps::fn, core::app::link_open::fn, core::app::lsp::fn, core::app::read::large::fn, core::app::write_large::fn; core/shared: At.instant, Kind, Place, Place.column, Place.line, Place.path, Spot; keys: Keymap.act, Keymap.get, Pane, keys::act::resolve::fn; text: text::select::fn |
| `core::app::code_nav::hover` | 0.00 | 0 | 40 | core/agent: Agent.full_screen; core/codenav: CodeNav.hover_due_at, CodeNav.view, Msg, View.hover; core/docs: Docs.edit_cursor, Docs.edit_line, Docs.library_view, Docs.read_cursor, Docs.read_scroll, Docs.writer; core/editor: Column.get, Geometry.code, Geometry.note, Geometry.rows, Geometry.text, Pass, Writer.editor; core/library: View.current, View.peek; core/root: App, App.agent, App.codenav, App.docs, App.focus, App.now, App.overlays, App.sound, Commands, Overlays.top, Pointed, Pointed.under, Taken.closed, Taken.locate, Taken.scrolled, Target, WritePlan.shown, WriteRows.spans, core::app::code_nav::fn, core::app::code_nav::hover::lay::fn, core::app::codenav::fn, core::app::cursor_map::fn, core::app::fit::fn, core::app::info::fn, core::app::link_open::fn, core::app::write_rows::fn, core::ui::code_hover::fn, core::ui::read_plan::fn; core/shared: At.instant, Focus, Here, Here.width, Name, Shown, Spot; core/sound: Sound.focused; keys: Pane; text: Editor.lines, Editor.version, Region, text::editor::fn, text::select::fn |
| `core::app::code_nav::hover::lay` | 0.00 | 0 | 4 | text: Rendered.lines, Rendered.rows, Row, text::markdown::code::fn, text::markdown::fn |
| `core::app::code_nav::occurrences` | 0.00 | 0 | 26 | core/agent: Agent.full_screen; core/codenav: CodeNav.occ_due_at, CodeNav.view, Msg, View.marks; core/docs: Docs.edit_cursor, Docs.edit_line, Docs.edit_path, Docs.edit_version, Docs.library_view, Docs.read_cursor, Docs.writing; core/editor: Geometry.code, Geometry.note, Geometry.rows, Geometry.text, Pass; core/library: View.current, View.peek; core/root: App, App.agent, App.codenav, App.docs, App.focus, App.now, App.overlays, Commands, Overlays.top, RowSpan, Taken.look, core::app::code_nav::fn, core::app::code_nav::hover::fn, core::app::codenav::fn, core::app::cursor_map::fn, core::app::fit::fn, core::app::info::fn, core::app::link_open::fn, core::app::lsp::fn, core::app::write_rows::fn, core::ui::read_plan::fn; core/shared: At, At.instant, Focus |
| `core::app::code_nav::places` | 0.00 | 0 | 13 | core/codenav: Msg; core/root: App, App.overlays, Commands, Overlay, Overlays.has, core::app::code_nav::fn, core::app::code_nav::search::fn, core::app::codenav::fn, core::app::info::fn; core/shared: Answer, Kind, Place.clone, Symbol, Symbol.place |
| `core::app::code_nav::search` | 0.00 | 0 | 21 | core/codenav: Msg; core/docs: Docs.find_view, Docs.library_view; core/find: View.tab; core/library: View.current; core/root: App, App.docs, App.focus, App.now, App.overlays, App.state, Commands, Overlay, Overlays.has, Taken.asked, core::app::code_nav::places::fn, core::app::codenav::fn, core::app::find::fn, core::app::info::fn, core::app::lsp::fn; core/shared: Answer, At.instant, Focus, Kind, Place, Place.text, State.session, Symbol |
| `core::app::commands` | 0.00 | 0 | 1 | core/root: Cmd |
| `core::app::conflict` | 0.00 | 0 | 24 | core/conflicts: Light, Msg, Side, View.explanation, View.name, View.words; core/docs: Docs.backup_holds, Docs.conflicts_view, Docs.moves_refused, Docs.texts_in_no_file, Docs.writes, Docs.writing, Msg; core/root: App, App.docs, App.keys, App.now, App.quit, App.status, Commands, Pointed, Target, core::app::files::fn, core::app::files_apply::fn, core::app::info::fn, core::app::write_large::fn, core::ui::conflict::fn; core/shared: Api, At.instant, FileOp, Names.agent; core/status: Msg; core/writes: Msg, View.again, Writes.stopped_for, Writes.unsaved, Writes.view; keys: Keymap.get |
| `core::app::count` | 0.00 | 0 | 16 | core/agent: Agent.threads; core/docs: Docs.find_view, Docs.writing; core/find: View.searching, View.walking; core/root: App, App.agent, App.docs, App.now, App.responsiveness, Cmd, Commands, Commands.root, SafeCmd; core/shared: At.instant, At.local, Trigger, core::shared::fn; core/transcript: Threads.values; keys: Pane; responsiveness: Responsiveness.drawn, Responsiveness.end, Responsiveness.framed, Responsiveness.frames, Responsiveness.input, Responsiveness.ran, Responsiveness.take, Stamp, Work; text: Region |
| `core::app::cursor_map` | 0.00 | 0 | 16 | core/docs: Docs.edit_cursor, Docs.edit_lines, Docs.read_cursor, Msg; core/editor: Flags, Geometry.code, Geometry.note, Geometry.rows, Geometry.text, LineRows, Msg, Pass, Texts; core/root: App, App.docs, Commands, core::app::files_apply::fn, core::app::fit::fn, core::app::info::fn, core::ui::read_plan::fn; text: text::align::fn |
| `core::app::date_keys` | 0.00 | 0 | 12 | core/docs: Msg, Out; core/editor: Msg, Out; core/root: App, App.keys, Commands, core::app::chat::inputs::fn, core::app::docs_calls::fn, core::app::files_apply::fn; keys: Keymap.get, Pane; text: DateKey |
| `core::app::decor_ask` | 0.00 | 0 | 21 | core/agent: Agent.threads, Agent.view; core/docs: Docs.find_view, Docs.float_open, Docs.writer; core/editor: Mode, Pass, Reader.scroll, Seen.document, Seen.mode, Seen.reader, Seen.written_document, Writer.seen; core/find: View.preview; core/root: App, App.agent, App.docs, App.focus, App.now, App.screen, Base, ChatView.rows, ChatView.shown, ChatView.start_rows, ChatView.tail, ChatView.transcript, Cmd, Commands, ScreenLayout.base, Shown.asks, Shown.drawn, Shown.len, Transcript.on, core::app::info::fn, core::ui::screen::fn; core/shared: Focus; text: Highlight, text::decor::fn |
| `core::app::delta` | 0.00 | 0 | 23 | core/docs: Docs.library_view, Docs.writer, Docs.writing, Msg; core/editor: Mode, Pass, Seen.editor, Seen.mode, Seen.path, Writer.seen; core/library: View.current; core/root: App, App.docs, App.focus, App.now, Commands, DeltaPlan.inner, ScreenLayout.pane, core::app::files::fn, core::app::fit::fn, core::app::info::fn, core::app::work::fn, core::app::work::recap::fn, core::ui::delta_pane::fn, core::ui::memo::fn, core::ui::screen::fn; core/shared: Focus; core/work: Msg; text: DiffAsk, Editor.version |
| `core::app::docs_calls` | 0.00 | 0 | 6 | core/docs: Cmd, Msg, Out; core/root: App, App.docs, App.now, Commands, core::app::files_apply::fn |
| `core::app::events` | 0.00 | 0 | 33 | core/agent: Agent.threads, Heard, Msg, Out, core::agent::fn; core/chat_input: Msg; core/docs: Docs.say_key, Msg; core/editor: Msg; core/hold: Msg; core/jobs: Msg; core/root: App, App.agent, App.cfg, App.docs, App.now, App.state, Cmd, Commands, Commands.link, Commands.terms, Config.threads_key, SafeCmd, Task, core::app::chat_keys::fn, core::app::cmd::fn, core::app::events::said::fn, core::app::files_apply::fn, core::app::forks::fn, core::app::hold::fn, core::app::info::fn, core::app::questions::fn, core::app::side_chat::fn, core::app::side_info::fn; core/shared: Event, Item, State.session, State.set_session; core/side_chats: core::side_chats::names::fn; core/transcript: Msg, Threads.get |
| `core::app::events::said` | 0.00 | 0 | 38 | core/agent: Msg, Out; core/hold: core::hold::fn; core/jobs: Out; core/root: App, App.cfg, App.state, Cmd, Commands, Commands.link, Commands.terms, Config.threads_key, Out, SafeCmd, Task, core::app::at_keys::fn, core::app::attention::fn, core::app::board::fn, core::app::chat::asks::fn, core::app::chat::fn, core::app::chat::inputs::fn, core::app::cli::fn, core::app::cli::forks::fn, core::app::cmd::fn, core::app::conflict::fn, core::app::events::fn, core::app::files::fn, core::app::forks::fn, core::app::info::fn, core::app::new::fn, core::app::side_info::fn, core::app::steps::fn, core::app::terminal::fn, core::app::work::meta::fn, core::app::work::names::fn, core::app::work::recap::fn, core::app::work::review::fn, core::app::work::title::fn; core/shared: Names.fill, Outgoing, State.drafts, State.session, core::shared::fn |
| `core::app::field_keys` | 0.00 | 0 | 32 | core/docs: Docs.float_open, Docs.tree_view, Docs.writing, FieldAt, FieldMsg, Msg, Out; core/editor: Msg; core/root: App, App.docs, App.held, App.keys, App.now, Ask, Cmd, Commands, Overlay, Panel, PasteInto, Told, core::app::base_pick::fn, core::app::chat::inputs::fn, core::app::count::fn, core::app::docs_calls::fn, core::app::files_apply::fn, core::app::find::fn, core::app::held::fn, core::app::info::fn, core::app::input::fn, core::app::overlays::fn, core::app::pointer::fn, core::app::tree::fn, core::app::undo::fn; core/shared: At.instant; core/tree: View.filter; keys: Keymap.get, Pane; text: Typed |
| `core::app::files` | 0.00 | 0 | 42 | core/agent: Msg; core/docs: Docs.edit_path, Docs.float_open, Docs.last_look, Docs.library_view, Docs.writing, Msg, Out; core/editor: Mode, Msg, Out, Pass; core/library: View.current, View.notes_dir; core/look: Msg; core/root: App, App.cfg, App.docs, App.focus, App.now, App.state, Commands, Config.root, Msg, core::app::branch::fn, core::app::chip_keys::tools::fn, core::app::conflict::fn, core::app::cursor_map::fn, core::app::events::fn, core::app::files_apply::fn, core::app::files_open::fn, core::app::float::fn, core::app::info::fn, core::app::library::fn, core::app::modes::fn, core::app::note_tabs::colors::fn, core::app::note_tabs::fn, core::app::steps::fn, core::app::undo::fn, core::app::version::fn, core::app::work::fn, core::app::work::meta::fn, core::app::write_large::fn, core::ui::read_plan::fn; core/shared: Focus, Look, Place, State.session, core::shared::fn; core/titles: core::titles::fn; text: text::note_names::fn |
| `core::app::files::news` | 0.00 | 0 | 41 | core/agent: Msg; core/docs: Msg, News, Out; core/hold: Msg; core/jobs: Msg; core/library: News; core/recaps: Msg; core/root: App, App.docs, App.now, App.overlays, App.quit, App.state, Commands, Overlay, Overlays.has, core::app::attention::fn, core::app::board::fn, core::app::branch::fn, core::app::chip_keys::tools::fn, core::app::events::fn, core::app::files::fn, core::app::files_apply::fn, core::app::files_apply::moves::fn, core::app::find::fn, core::app::info::fn, core::app::library::fn, core::app::new::loaded::fn, core::app::read::large::fn, core::app::tips::fn, core::app::tree::fn, core::app::undo::fn, core::app::version::fn, core::app::wake::fn, core::app::work::fn, core::app::work::names::fn, core::app::work::recap::fn, core::app::worktree::fn; core/shared: AfterWrite, At.instant, Changed, Changed.absent, Changed.follow, Changed.git, Changed.notes, Changed.structure, Changed.worktree, State.tree; core/tips: Msg; core/writes: Msg, Out |
| `core::app::files_apply` | 0.00 | 0 | 31 | core/docs: Cmd, Cmd.with_root, Docs.as_now, Docs.complete_folder, Docs.moves_under, Docs.prompt_waits, Docs.tree_moves_under, FieldAt, Msg, Out; core/editor: Out; core/root: App, App.cfg, App.docs, App.focus, App.keys, App.now, App.state, Cmd, Commands, Commands.files, Config.root, Own, SafeCmd, Task, core::app::cmd::fn, core::app::conflict::fn, core::app::field_keys::fn, core::app::files::fn, core::app::files_apply::moves::fn, core::app::files_open::fn, core::app::find::fn, core::app::info::fn, core::app::library::fn, core::app::library_said::fn, core::app::new::loaded::fn, core::app::tree::fn, core::app::work::fn; core/shared: FileOp, Focus, Refusal, State.moves; keys: Keymap.get |
| `core::app::files_apply::moves` | 0.00 | 0 | 25 | core/agent: Msg; core/docs: Docs.held_after, Docs.moves_into, Docs.moves_under, Docs.tree_moves_under, Follow, Msg; core/logs: Msg; core/root: App, App.cfg, App.docs, App.quit, App.state, Cmd, Commands, Config.root, SafeCmd, core::app::chip_keys::tools::fn, core::app::cmd::fn, core::app::conflict::fn, core::app::events::fn, core::app::files_apply::fn, core::app::find::fn, core::app::info::fn, core::app::library::fn, core::app::tree::fn, core::app::version::fn; core/shared: FileOp, State.files, State.forget_note, State.move_note, State.recent; core/titles: Msg; core/transcript: Msg; core/writes: Msg |
| `core::app::files_open` | 0.00 | 0 | 37 | core/agent: Msg; core/chat_input: Msg; core/docs: Cmd.see_from, Docs.float_open, Docs.library_view, Docs.writing, Msg; core/editor: Geometry.code, Geometry.note, Geometry.rows, Geometry.text, Msg, Pass, TextPlace; core/library: View.opening, View.place; core/root: App, App.docs, Cmd, Commands, Commands.files, Msg, ScreenLayout.main, ScreenLayout.note_area, core::app::chip_keys::fn, core::app::cursor_map::fn, core::app::delta::fn, core::app::events::fn, core::app::files::fn, core::app::files_apply::fn, core::app::fit::fn, core::app::fit::model::fn, core::app::info::fn, core::app::library::fn, core::app::read::large::fn, core::app::side_info::fn, core::app::tree::fn, core::ui::layout::fn, core::ui::read::fn, core::ui::read_plan::fn, core::ui::screen::fn; core/shared: Place, StepOutput, StepOutput.lines, StepOutput.title, Visible, Wrap, core::shared::fn |
| `core::app::find` | 0.00 | 0 | 57 | core/agent: Agent.full_screen, Msg; core/docs: Docs.find_view, Docs.float_open, Docs.is_there, Docs.library_view, Docs.tag_patterns, Docs.titles, Docs.writing, FieldAt, Msg, Out; core/editor: Mode, Msg, Pass; core/find: Msg, Out, View.searching, View.walking; core/hold: Msg; core/library: View.current; core/look: Look.open, Msg; core/root: App, App.agent, App.cfg, App.docs, App.find_back, App.focus, App.keys, App.look, App.now, App.overlays, App.state, Cmd, Commands, Config.agent_env, Config.notes_dir, Config.root, Config.user_config, Msg, Overlay, Overlays.has, SafeCmd, Task, core::app::chat::asks::fn, core::app::chat::fn, core::app::cmd::fn, core::app::code_nav::search::fn, core::app::events::fn, core::app::field_keys::fn, core::app::files::fn, core::app::files_apply::fn, core::app::fn, core::app::info::fn, core::app::jumps::fn, core::app::modes::fn, core::app::note_tabs::fn, core::app::pointer::fn, core::app::selection::fn, core::app::tree::fn, core::app::version::fn, core::ui::find::fn; core/shared: AgentEnv.sources, At.local, FindRules, Focus, Opened, Place, Settings, Settings.find, State.recent, State.session, Symbol, core::shared::renamed::fn; core/terms_io: Msg; keys: Keymap.get, keys::act::resolve::fn |
| `core::app::fit` | 0.00 | 0 | 50 | core/agent: Msg; core/docs: Docs.float_open, Docs.read_cursor, Docs.read_last_row, Docs.read_scroll, Docs.writer, Docs.writing, Msg; core/editor: Geometry, Mode, Msg, Pass, Seen.mode, Writer.seen; core/rekey: Msg; core/root: App, App.docs, App.focus, App.now, App.overlays, App.screen, App.side, App.sized, App.state, ChatPlaces.terminal, Commands, Frame.hits, Msg, Overlay, Overlays.top, ScreenLayout, ScreenLayout.editor_area, ScreenLayout.main, ScreenLayout.note_area, ScreenLayout.pane, ScreenLayout.panes, ScreenLayout.terminal_size, Target, WritePlan, WritePlan.col, WritePlan.shown, WritePlan.vrow, WriteRows.total, core::app::delta::fn, core::app::events::fn, core::app::files_open::fn, core::app::find::fn, core::app::fit::chat::fn, core::app::fit::model::fn, core::app::fit::place::fn, core::app::input::focus::fn, core::app::overlays::fn, core::app::read::large::fn, core::app::rekey::fn, core::app::tree::fn, core::app::work::fn, core::app::work::review::fn, core::ui::chat_plan::fn, core::ui::delta_pane::fn, core::ui::float::fn, core::ui::fn, core::ui::read_plan::fn, core::ui::screen::fn, core::ui::tree::fn, core::ui::write::fn; core/shared: At, Focus, State.tree; core/side: Msg; core/terms_io: Msg; text: Decor |
| `core::app::fit::model` | 0.00 | 0 | 26 | core/docs: Docs.library_view, Docs.text_of, Docs.writer, Msg; core/editor: Body, Change, Geometry, Msg, Pass, Reader.anchor, Reader.row, Reader.scroll, Seen, Seen.document, Seen.editor, Seen.path, Seen.reader, Seen.written_document, Writer.held, Writer.seen; core/library: View.current, View.peek; core/root: App, App.docs, App.machine, App.sized, Commands, Facts.plain_past, WritePlan.col, WritePlan.shown, WritePlan.vrow, WriteRows.head, core::app::files_apply::fn, core::app::fit::fn, core::app::fit::place::fn, core::app::info::fn, core::ui::read_plan::fn, core::ui::write::fn; text: Editor.row, Mark, text::windows::fn |
| `core::app::fit::place` | 0.00 | 0 | 17 | core/docs: Docs.writer, Msg; core/editor: Column.get, Geometry, Geometry.code, Geometry.head, Geometry.kept, Geometry.key, Geometry.note, Geometry.rows, Geometry.text, Msg, Pass, Reader.anchor, Reader.at, Reader.cursor, Reader.row, Reader.scroll, Seen.document, Seen.reader, TextPlace, TextPlace.anchor, TextPlace.cursor, TextPlace.in_head, TextPlace.lead, Writer.seen; core/root: App, App.docs, Commands, core::app::cursor_map::fn, core::app::files_apply::fn, core::app::fit::fn, core::app::info::fn, core::ui::read_plan::fn |
| `core::app::float` | 0.00 | 0 | 19 | core/docs: Docs.edit_path, Docs.float_failed, Docs.float_open, Docs.writing, Msg; core/editor: Msg; core/root: App, App.cfg, App.docs, App.keys, Commands, Config.notes_off, core::app::count::fn, core::app::date_keys::fn, core::app::files::fn, core::app::files_apply::fn, core::app::files_open::fn, core::app::find::fn, core::app::input::fn, core::app::selection::copy::fn, core::app::steps::fn, core::app::work::title::fn, core::app::write::fn; keys: Keymap.get, Pane |
| `core::app::forks` | 0.00 | 0 | 35 | core/agent: Agent.cannot_fork, Agent.sides, Agent.slot_runs, Msg, Out; core/chat_input: Msg; core/root: App, App.agent, App.cfg, App.fork_waits, App.state, Commands, Config.threads_key, Then, WaitMsg, WaitOut, Waiting, core::app::chat::asks::fn, core::app::chat::fn, core::app::chat::inputs::fn, core::app::cli::forks::fn, core::app::cmd::fn, core::app::events::fn, core::app::forks::io::fn, core::app::info::fn, core::app::questions::fn, core::app::side_chat::fn, core::app::side_chat::keys::fn, core::app::side_info::fn; core/shared: Ask, Item, Question, Question.shown, Question.text, State.fork_numbers, State.session, State.take_session, State.threads, core::shared::fn; core/side_chats: Msg, SideChats.of, SideChats.shown, core::side_chats::fn, core::side_chats::names::fn; core/transcript: Msg, core::transcript::thread::fn; text: text::session_ids::fn |
| `core::app::fresh` | 0.00 | 0 | 13 | core/agent: Msg; core/root: App, App.cfg, App.state, Commands, Config.threads_key, core::app::chat::asks::fn, core::app::cmd::fn, core::app::events::fn, core::app::side_chat::keys::fn; core/shared: Outgoing, Outgoing.question, Outgoing.text, State.names, State.take_session, core::shared::fn; core/transcript: Msg, core::transcript::thread::fn |
| `core::app::handoff` | 0.00 | 0 | 3 | core/shared: Command, Kind, Profile, Profile.cli, Profile.handoff, Profile.kind |
| `core::app::held` | 0.00 | 0 | 7 | core/root: App, App.held, App.now, Ask, Commands, Commands.root, Held.waits, Told, core::app::step::fn; core/shared: At.instant |
| `core::app::hold` | 0.00 | 0 | 14 | core/agent: Agent.hold, Msg; core/hold: Msg; core/root: App, App.agent, App.keys, App.now, Commands, core::app::cli::forks::fn, core::app::count::fn, core::app::events::fn, core::app::info::fn, core::app::undo::fn; core/shared: At.instant, Names.cli; keys: Keymap.get, Keymap.key, Pane |
| `core::app::info` | 0.00 | 0 | 49 | core/agent: Agent.agent_name, Agent.agent_waits_since, Agent.sides, Agent.view, Msg; core/base_pick: BasePick, BasePick.armed; core/chat_input: Msg; core/docs: Docs.library_view, Docs.note_facts, Docs.note_index, Docs.words_for, Docs.worktree_of, Docs.writer, Docs.writing; core/editor: Mode, Pass, Seen.float, Seen.mode, Seen.path, Writer.seen; core/library: View.current, View.has_structure, View.has_structure_file, View.in_repo, View.notes_dir, View.open_missing, View.root, View.structure_error, View.sync_label; core/look: Look.open, Look.view, Shown.theme; core/root: App, App.agent, App.base_pick, App.cfg, App.docs, App.identity, App.look, App.now, App.red, App.side, App.sized, App.start_waits, App.state, App.status, App.width_default, ChatView.pinned, ChatView.shown, Commands, Config.agent, Config.agent_env, Config.notes_dir, Config.notes_repo, Config.programs, Config.root, ReadPlan.over_limit, ReadPlan.word_count, ReadPlan.word_limit, ScreenLayout.main, ScreenLayout.note_area, Theme, WritePlan.over_limit, WritePlan.word_count, WritePlan.word_limit, core::app::chat::asks::fn, core::app::chat::fn, core::app::cmd::fn, core::app::events::fn, core::app::fit::fn, core::app::fn, core::app::handoff::fn, core::app::new::fn, core::app::side_info::fn, core::app::tree::fn, core::app::version::fn, core::ui::read_plan::fn, core::ui::screen::fn, core::ui::theme::fn; core/shared: AgentEnv.agents_error, At.instant, Command, Facts, Names, Names.agent, Profile, Programs.handoff, State.code_column, State.column, State.session, core::shared::fn, core::shared::profile::fn; core/side: SidePanels; core/side_chats: SideChats.shown; core/status: Msg; core/transcript: core::transcript::thread::fn; text: text::code::fn |
| `core::app::input` | 0.00 | 0 | 67 | core/agent: Agent.at_open, Agent.full_screen, Agent.hold, Agent.slash_open, Agent.view, Msg; core/chat_input: Msg; core/docs: Docs.delta_open, Docs.float_open, Docs.library_view, Docs.tree_view, Docs.writing; core/editor: Pass; core/help: Msg; core/jobs: Msg; core/key_seq: KeySeq.follows, Msg, Seq; core/library: View.confirm, View.prompt; core/look: Look.open; core/pointer: Msg; core/recaps: Msg; core/root: App, App.agent, App.docs, App.focus, App.key_help, App.key_seq, App.keys, App.look, App.overlays, App.state, App.tab_run, ChatView.shown, ChatView.transcript, Commands, Msg, Overlay, Overlays.has, Panel, Route, Transcript.on, core::app::at_keys::fn, core::app::chat::fn, core::app::chat::inputs::fn, core::app::chat_keys::fn, core::app::chip_keys::tools::fn, core::app::cli::fn, core::app::code_nav::fn, core::app::code_nav::hover::fn, core::app::conflict::fn, core::app::count::fn, core::app::date_keys::fn, core::app::delta::fn, core::app::events::fn, core::app::find::fn, core::app::float::fn, core::app::hold::fn, core::app::info::fn, core::app::input::overlay_keys::fn, core::app::modes::fn, core::app::mouse::fn, core::app::note_tabs::fn, core::app::overlays::fn, core::app::pointer::fn, core::app::read::fn, core::app::selection::copy::fn, core::app::side_info::fn, core::app::sound::fn, core::app::tab::fn, core::app::terminal::fn, core::app::transcript_keys::fn, core::app::tree::fn, core::app::version::fn, core::app::write::fn, core::app::write_large::fn; core/shared: Focus, State.session, State.tree; core/sound: Msg; core/terms_io: Msg; core/tree: View.filter; keys: Key, Keymap.act, Keymap.get, Keymap.get_or_plain, Pane, keys::act::resolve::fn |
| `core::app::input::focus` | 0.00 | 0 | 7 | core/agent: Msg; core/root: App, App.focus, Commands, Msg, core::app::events::fn, core::app::fit::fn; core/shared: Focus |
| `core::app::input::overlay_keys` | 0.00 | 0 | 21 | core/root: App, App.keys, App.overlays, Commands, Overlay, Overlays.has, core::app::base_pick::fn, core::app::chip_keys::fn, core::app::cli::codex_keys::fn, core::app::conflict::fn, core::app::count::fn, core::app::files_apply::fn, core::app::find::fn, core::app::float::fn, core::app::input::fn, core::app::rekey::fn, core::app::sound::fn, core::app::tips::fn, core::app::undo::fn, core::app::watch_limit::fn, core::app::worktree::fn; keys: Keymap.act, Keymap.get, Pane |
| `core::app::jobs` | 0.00 | 0 | 2 | core/meta: Meta; core/titles: TitleJob |
| `core::app::jumps` | 0.00 | 0 | 21 | core/docs: Docs.float_open, Docs.is_there, Docs.library_view, Docs.read_place; core/editor: Geometry.rows, Pass; core/library: View.current; core/root: App, App.cfg, App.docs, App.focus, Commands, Config.root, Pointed, Target, core::app::cmd::fn, core::app::files::fn, core::app::fit::fn, core::app::info::fn, core::app::note_tabs::fn, core::app::version::fn; core/shared: Focus, LastDoc, Place; core/tabs: Out, SessionMsg, Went.gone, Went.to |
| `core::app::leaving` | 0.00 | 0 | 11 | core/leaving: Msg, Out; core/root: App, App.leaving, App.now, App.quit, Cmd, Commands, core::app::background::fn, core::app::cli::fn, core::app::count::fn, core::app::info::fn, core::app::input::fn; core/shared: At.instant |
| `core::app::library` | 0.00 | 0 | 18 | core/docs: Msg, Out; core/library: Msg, Out; core/root: App, App.cfg, Commands, Config.root, core::app::docs_calls::fn, core::app::files::fn, core::app::files_apply::fn; core/shared: FileOp, Other, Place, Refusal, Ticket, Visible, Wrap; text: Shared |
| `core::app::library_said` | 0.00 | 0 | 17 | core/library: Out; core/root: App, App.cfg, Cmd, Commands, Config.root, SafeCmd, core::app::files::fn, core::app::files::news::fn, core::app::files_apply::fn, core::app::files_apply::moves::fn, core::app::files_open::fn, core::app::info::fn, core::app::library::fn, core::app::note_tabs::fn, core::app::tree::fn, core::app::worktree::fn; core/shared: FileRequest |
| `core::app::link_open` | 0.00 | 0 | 43 | core/agent: Agent.threads, Agent.view, Msg; core/docs: Docs.edit_cursor, Docs.edit_line, Docs.edit_path, Docs.float_open, Docs.library_view, Docs.read_cursor, Docs.worktree_of, Docs.writer, Msg; core/editor: Geometry.code, Geometry.note, Geometry.rows, Geometry.text, Msg, Pass, Writer.document; core/library: View.current, View.notes_dir, View.opening; core/link_open: CodeLine, Msg, NoLink, Out; core/root: App, App.agent, App.cfg, App.docs, App.focus, App.link_open, App.state, ChatView.rows, ChatView.transcript, Cmd, Commands, Config.root, Msg, SafeCmd, Shown.source_at, Shown.text, TabChange, Task, Transcript.cursor, core::app::code_nav::comments::fn, core::app::code_nav::fn, core::app::cursor_map::fn, core::app::events::fn, core::app::files::fn, core::app::files_apply::fn, core::app::fit::fn, core::app::info::fn, core::app::input::fn, core::app::jumps::fn, core::app::note_tabs::fn, core::app::steps::fn, core::app::transcript_keys::fn, core::app::version::fn, core::ui::read_plan::fn; core/shared: Focus, Kind, State.session; keys: Pane |
| `core::app::lsp` | 0.00 | 0 | 21 | core/codenav: CodeNav, CodeNav.indexing, CodeNav.ready, CodeNav.server, CodeNav.subs, CodeNav.wake_at, CodeNav.wants_text, Msg; core/docs: Docs.held_text, Docs.held_version, Docs.library_view, Docs.worktree_of; core/library: View.current; core/root: App, App.cfg, App.codenav, App.docs, App.now, App.state, Commands, Config.agent_env, Config.root, Sub, Taken.asked, core::app::code_nav::comments::fn, core::app::code_nav::fn, core::app::code_nav::hover::fn, core::app::code_nav::occurrences::fn, core::app::codenav::fn, core::app::new::loaded::fn; core/shared: AgentEnv.off, AgentEnv.untrusted, At.instant, Settings, Settings.lsp, Shows, State.session, core::shared::lsp::entry::fn |
| `core::app::mouse` | 0.00 | 0 | 44 | core/agent: Agent.full_screen, Agent.hold, Agent.pane_slot, Msg; core/docs: Docs.float_open, Docs.read_scroll, Docs.writing, Msg; core/editor: Column.get, Geometry.text, Msg, Pass; core/jobs: Msg; core/key_seq: Msg; core/pointer: Msg; core/recaps: Msg; core/root: App, App.agent, App.docs, App.focus, App.key_seq, App.keys, App.state, App.tab_run, Commands, Msg, Pointed, Pointed.kind, Pointed.mods, ScreenLayout.pane, ScreenLayout.panes, Target, core::app::cmd::fn, core::app::code_nav::hover::fn, core::app::delta::fn, core::app::events::fn, core::app::files_apply::fn, core::app::fit::fn, core::app::info::fn, core::app::jumps::fn, core::app::mouse::clicks::fn, core::app::pointer::fn, core::app::read::fn, core::app::selection::fn, core::app::steps::fn, core::app::tasks::fn, core::app::terminal_mouse::fn, core::app::transcript_mouse::fn, core::app::tree::fn, core::app::work::fn, core::ui::screen::fn; core/shared: Focus, State.widths; core/terms_io: Msg; text: Region, Selection, text::select::fn |
| `core::app::mouse::buttons` | 0.00 | 0 | 21 | core/agent: Msg; core/leaving: Msg; core/root: App, Commands, Pointed, Target, core::app::chat::fn, core::app::count::fn, core::app::events::fn, core::app::find::fn, core::app::leaving::fn, core::app::side_chat::keys::fn, core::app::sound::fn, core::app::spec::fn, core::app::terminal::fn, core::app::upgrade::fn; core/shared: core::shared::fn; core/sound: Msg; core/terms_io: Msg; core/version: Msg; keys: Pane |
| `core::app::mouse::clicks` | 0.00 | 0 | 35 | core/chat_input: ChipMove, Msg; core/look: Msg; core/pointer: Msg; core/root: App, App.focus, App.overlays, Commands, Msg, Overlay, Overlays.top, Pointed, Pointed.kind, Route, Target, core::app::base_pick::fn, core::app::chip_keys::fn, core::app::chip_keys::tools::fn, core::app::cli::codex_keys::fn, core::app::conflict::fn, core::app::count::fn, core::app::find::fn, core::app::float::fn, core::app::input::focus::fn, core::app::modes::fn, core::app::mouse::buttons::fn, core::app::mouse::fn, core::app::note_tabs::fn, core::app::pointer::fn, core::app::rekey::fn, core::app::side_info::fn, core::app::sound::fn, core::app::tips::fn, core::app::tree::fn, core::app::undo::fn, core::app::watch_limit::fn; core/shared: Focus; keys: Pane |
| `core::app::msg` | 0.00 | 0 | 27 | core/agent: Msg; core/base_pick: Msg; core/codenav: Msg; core/codex_trust: Msg; core/copies: Msg; core/docs: News; core/leaving: Msg; core/link_open: News; core/look: Msg; core/pointer: Msg; core/rekey: Msg; core/root: Overlay, Own, PasteInto, Pointed, Saved, Setting, Why; core/shared: FileOp, Focus, Refusal; core/sound: Msg; core/status: Msg; core/syntax_ask: Msg; core/tips: Msg; core/version: Msg; core/watch_limit: Msg |
| `core::app::new::loaded` | 0.00 | 0 | 23 | core/agent: Msg; core/chat_input: Msg; core/docs: Docs.library_view, Msg; core/library: View.current; core/logs: Msg; core/look: Msg; core/root: App, App.docs, App.focus, App.now, App.start_waits, App.state, Commands, Saved, Saved.logs, Saved.state, core::app::events::fn, core::app::files::fn, core::app::find::fn, core::app::forks::fn, core::app::info::fn, core::app::library::fn, core::app::modes::fn, core::app::new::fn, core::app::note_tabs::colors::fn, core::app::note_tabs::fn, core::app::tree::fn; core/shared: Focus, State.drafts, State.moves, State.theme, State.tree, State.tree_all, State.tree_view |
| `core::app::note_tabs::colors` | 0.00 | 0 | 24 | core/docs: Docs.all_tabs, Docs.as_is, Docs.head_moved, Docs.is_there, Docs.library_view, Docs.rule_stamps, Docs.tabs, Docs.tree_view, Msg, News, Out; core/editor: Pass; core/library: View.current; core/root: App, App.cfg, App.docs, App.state, Cmd, Commands, Config.root, SafeCmd, Task, core::app::docs_calls::fn, core::app::files_apply::fn, core::app::lsp::fn, core::app::new::loaded::fn, core::app::note_tabs::fn, core::app::version::fn; core/shared: State.session; core/tabs: Files, Msg, SessionMsg, Whose; core/tree: View.walks |
| `core::app::pointer` | 0.00 | 0 | 15 | core/agent: Msg; core/pointer: Msg, Out; core/root: App, App.now, App.pointer, Cmd, Commands, Msg, core::app::cmd::fn, core::app::events::fn, core::app::input::focus::fn, core::app::link_open::fn, core::app::mouse::fn, core::app::selection::fn, core::app::wake::fn; core/shared: At.instant |
| `core::app::query` | 0.00 | 0 | 22 | core/agent: Agent; core/codenav: CodeNav; core/docs: Docs; core/help: KeyHelp, KeyHelp.problems; core/leaving: Leaving, Leaving.ends; core/look: Look; core/pointer: Pointer; core/rekey: Rekey; core/root: App, App.agent, App.cfg, App.codenav, App.docs, App.focus, App.key_help, App.leaving, App.look, App.machine, App.now, App.overlays, App.pointer, App.quit, App.red, App.rekey, App.screen, App.sound, App.state, App.status, App.tab_run, App.tips, App.update, Config, Config.root, Facts, Overlay, Overlays, TabRun, core::app::conflict::fn; core/shared: At, Focus, State; core/sound: Sound; core/tips: Tips; core/version: Update, Update.view, View.upgrades |
| `core::app::questions` | 0.00 | 0 | 16 | core/agent: Agent.input_empty, Agent.threads, Msg; core/root: App, App.agent, App.keys, Commands, core::app::attention::fn, core::app::chat::inputs::fn, core::app::events::fn, core::app::info::fn, core::app::side_info::fn; core/shared: Ask, Item; core/transcript: Choice, Msg, Thread, Threads.get; keys: Keymap.get |
| `core::app::read` | 0.00 | 0 | 50 | core/agent: Agent.view, Msg; core/docs: Docs.read_cursor, Docs.read_selects, Docs.say_key, Msg, Out; core/editor: Column.get, Geometry.head, Geometry.note, Msg, Out, Pass; core/link_open: NoLink; core/look: Msg; core/pointer: Msg; core/root: App, App.agent, App.docs, App.state, ChatView.shown, Commands, Msg, core::app::chat::fn, core::app::cmd::fn, core::app::conflict::fn, core::app::delta::fn, core::app::docs_calls::fn, core::app::events::fn, core::app::files::fn, core::app::files_apply::fn, core::app::fit::fn, core::app::float::fn, core::app::info::fn, core::app::input::fn, core::app::jumps::fn, core::app::library::fn, core::app::link_open::fn, core::app::modes::fn, core::app::note_tabs::fn, core::app::pointer::fn, core::app::read::large::fn, core::app::say::fn, core::app::selection::fn, core::app::spec::fn, core::app::steps::fn, core::app::upgrade::fn, core::app::version::fn, core::app::work::fn, core::app::work::recap::fn, core::app::work::review::fn; core/shared: Other, State.show_recap; core/version: Msg; keys: Pane |
| `core::app::read::large` | 0.00 | 0 | 16 | core/docs: Docs.large_lines, Docs.large_open, Docs.large_shows, Docs.library_view, Docs.writing, Msg; core/editor: Pass; core/large: Msg; core/library: View.peek, View.refused; core/root: App, App.docs, Commands, ScreenLayout.main, ScreenLayout.note_area, core::app::files_apply::fn, core::app::files_open::fn, core::app::info::fn, core::app::library::fn, core::app::work::fn, core::ui::read_plan::fn, core::ui::screen::fn; core/shared: Move |
| `core::app::rekey` | 0.00 | 0 | 17 | core/help: Msg; core/rekey: Cmd, Msg, Out; core/root: App, App.cfg, App.key_help, App.keys, App.now, App.overlays, App.rekey, Cmd, Commands, Config.agent_env, Msg, Overlay, Pointed, Target, core::app::fit::fn, core::app::info::fn; core/shared: AgentEnv.sources, At.instant, Focus |
| `core::app::selection` | 0.00 | 0 | 38 | core/agent: Agent.pane_slot, Agent.threads, Agent.view, Msg; core/chat_input: Msg; core/docs: Docs.edit_cursor, Docs.edit_line, Docs.edit_path, Docs.edit_selected_text, Docs.edit_selection, Docs.float_open, Docs.library_view, Docs.read_cursor, Docs.read_scroll, Docs.read_selection, Docs.writer, Docs.writing, Msg; core/editor: Geometry.note, Geometry.rows, Geometry.text, Msg, Pass, Reader.selected_text, Reader.selection_rows, Reader.selection_text, Reader.table, Writer.reader; core/library: View.current; core/look: Look.open; core/pointer: Context, Msg; core/root: App, App.agent, App.docs, App.focus, App.look, App.now, ChatView.rows, ChatView.shown, ChatView.transcript, Commands, Msg, Pointed, Pointed.mods, Pointed.moved, ScreenCells, Transcript.selection, Transcript.text, core::app::chat::fn, core::app::chat::inputs::fn, core::app::code_nav::comments::fn, core::app::code_nav::fn, core::app::count::fn, core::app::events::fn, core::app::files_apply::fn, core::app::fit::fn, core::app::info::fn, core::app::pointer::fn, core::app::side_info::fn, core::app::work::fn, core::ui::read_plan::fn; core/shared: Focus; text: Region, Selection, Selection.anchor, Selection.chat, Selection.head, Selection.rect, Selection.region, text::find_member::fn |
| `core::app::selection::copy` | 0.00 | 0 | 18 | core/copies: Msg, Out; core/docs: Msg, Out; core/editor: Msg, Out; core/pointer: Msg; core/root: App, App.copies, App.keys, Cmd, Commands, Commands.clip, core::app::chat::inputs::fn, core::app::count::fn, core::app::docs_calls::fn, core::app::files_apply::fn, core::app::info::fn, core::app::pointer::fn; keys: Keymap.get, Pane |
| `core::app::side_chat` | 0.00 | 0 | 27 | core/agent: Agent.cannot_fork, Agent.sides, Agent.threads, Msg, Out; core/chat_input: Msg; core/root: App, App.agent, App.cfg, App.state, Commands, Config.threads_key, core::app::chat::asks::fn, core::app::chat::fn, core::app::chat::inputs::fn, core::app::events::fn, core::app::forks::fn, core::app::info::fn, core::app::side_chat::keys::fn, core::app::side_info::fn; core/shared: Item, Outgoing, Outgoing.question, Question, Question.shown, Question.text, State.session, core::shared::fn; core/side_chats: Msg, SideChats.of, SideChats.session_of, core::side_chats::fn, core::side_chats::names::fn; core/transcript: Msg, Threads.get, core::transcript::thread::fn |
| `core::app::side_chat::keys` | 0.00 | 0 | 18 | core/agent: Agent.sides, Msg; core/root: App, App.agent, App.focus, Commands, Msg, Then, core::app::cli::forks::fn, core::app::events::fn, core::app::forks::fn, core::app::forks::io::fn, core::app::info::fn, core::app::side_chat::fn, core::app::side_info::fn; core/shared: Focus, Question, Question.shown, Question.text; core/side_chats: Msg, SideChats.of, SideChats.shown, core::side_chats::names::fn |
| `core::app::side_info` | 0.00 | 0 | 8 | core/agent: Agent.sides; core/root: App, App.agent, App.state, core::app::work::names::fn; core/shared: State.session, core::shared::fn; core/side_chats: SideChats.forks, SideChats.get, SideChats.shown, core::side_chats::names::fn; core/transcript: core::transcript::thread::fn |
| `core::app::sound` | 0.00 | 0 | 16 | core/root: App, App.cfg, App.keys, App.overlays, App.sound, Cmd, Commands, Commands.music, Config.agent_env, Msg, Overlay, Pointed, SafeCmd, Setting, Target, core::app::info::fn; core/shared: AgentEnv.sources; core/sound: Msg, Out; keys: Keymap.get, Keymap.hint, Pane |
| `core::app::spec` | 0.00 | 0 | 28 | core/agent: Agent.chip_labels, Agent.input_blank, Agent.input_text, Agent.slot_runs, Agent.threads, Agent.view, Msg; core/chat_input: Msg; core/docs: Docs.edit_path, Docs.float_open, Docs.library_view; core/editor: Pass; core/library: View.current, View.notes_dir; core/root: App, App.agent, App.cfg, App.docs, App.keys, App.state, ChatView.shown, Commands, Config.notes_dir, Config.offline, Config.threads_key, core::app::chat::asks::fn, core::app::chat::fn, core::app::cli::fn, core::app::events::fn, core::app::files::fn, core::app::float::fn, core::app::info::fn, core::app::library::fn, core::app::side_info::fn, core::app::version::fn; core/shared: State.session, core::shared::fn; core/terms_io: Msg; core/titles: Msg; core/transcript: Threads.get, core::transcript::thread::fn; keys: Keymap.key, Pane |
| `core::app::step` | 0.00 | 0 | 61 | core/agent: Msg; core/docs: Msg, News; core/editor: Pass; core/link_open: Msg; core/root: App, App.held, App.keys, App.now, App.overlays, App.screen, App.side, App.sized, App.status, App.unfit, App.write_failed, Ask, Cmd, Commands, Msg, Own, Setting, Told, Why, core::app::at_keys::fn, core::app::attention::fn, core::app::base_pick::fn, core::app::cli::codex_hooks::fn, core::app::cli::fn, core::app::code_nav::hover::fn, core::app::codenav::fn, core::app::count::fn, core::app::decor_ask::fn, core::app::delta::fn, core::app::events::fn, core::app::field_keys::fn, core::app::files::fn, core::app::files::news::fn, core::app::files_apply::fn, core::app::fit::chat::fn, core::app::fit::fn, core::app::info::fn, core::app::leaving::fn, core::app::library::fn, core::app::link_open::fn, core::app::lsp::fn, core::app::modes::fn, core::app::new::loaded::fn, core::app::note_tabs::colors::fn, core::app::note_tabs::fn, core::app::overlays::fn, core::app::pointer::fn, core::app::rekey::fn, core::app::selection::copy::fn, core::app::sound::fn, core::app::steps::fn, core::app::syntax_question::fn, core::app::tips::fn, core::app::tree::fn, core::app::undo::fn, core::app::upgrade::fn, core::app::version::fn, core::app::wake::fn, core::app::watch_limit::fn, core::app::work::fn, core::app::write_large::fn, core::ui::screen::fn; core/shared: At, At.instant; core/side: Msg; keys: Keymap.legacy |
| `core::app::syntax_question` | 0.00 | 0 | 25 | core/agent: Agent.view; core/editor: Pass; core/root: App, App.agent, App.cfg, App.keys, App.now, App.overlays, App.syntaxes, ChatView.shown, Cmd, Commands, Config.agent_env, Config.offline, Config.root, Config.user_config, Overlay, Overlays.has, Pointed, Setting, Target, core::app::chat::asks::fn, core::app::chat::fn, core::app::info::fn, core::app::overlays::fn; core/shared: AgentEnv.sources, At.instant, Question, Settings, Settings.declined; core/syntax_ask: Msg, Out, Shown.question, SyntaxAsk.due, SyntaxAsk.view; keys: Keymap.get |
| `core::app::tab` | 0.00 | 0 | 11 | core/agent: Msg; core/root: App, App.focus, App.now, App.tab_run, Commands, Msg, TabRun.from_transcript, core::app::events::fn, core::app::input::focus::fn; core/shared: At.instant, Focus; keys: Pane |
| `core::app::task` | 0.00 | 0 | 1 | core/shared: Part |
| `core::app::tasks` | 0.00 | 0 | 17 | core/docs: Docs.edit_cursor, Docs.edit_line, Docs.read_scroll, Docs.writing, Msg; core/editor: Column.get, Geometry.rows, Geometry.text, Msg, Pass; core/root: App, App.docs, Commands, WritePlan.shown, WriteRows.spans, core::app::files::fn, core::app::files_apply::fn, core::app::fit::fn, core::app::info::fn, core::ui::read_plan::fn; text: text::markdown::blocks::fn, text::select::fn |
| `core::app::terminal` | 0.00 | 0 | 34 | core/agent: Agent.full_screen, Agent.pane_slot, Agent.result_text, Agent.terminal_results, Agent.threads, Agent.view, Msg; core/chat_input: Msg; core/docs: Docs.float_open, Docs.writer, Docs.writing, Msg; core/editor: Mode, Msg, Pass, Seen.float, Writer.seen; core/look: Look.open, Msg; core/root: App, App.agent, App.cfg, App.docs, App.focus, App.keys, App.look, ChatView.rows, ChatView.shown, ChatView.transcript, Commands, Config.offline, Config.root, Msg, Transcript.block, Transcript.on, core::app::chat::inputs::fn, core::app::count::fn, core::app::events::fn, core::app::files_apply::fn, core::app::info::fn, core::app::input::fn, core::app::modes::fn, core::app::side_info::fn, core::ui::cli::fn; core/shared: Focus, core::shared::fn, core::shared::session::fn; core/terms_io: Msg; keys: Keymap.get, Pane; text: text::terminal::fn |
| `core::app::terminal_mouse` | 0.00 | 0 | 16 | core/agent: Agent.full_screen, Msg, Out; core/look: Look.open; core/pointer: Msg; core/root: App, App.agent, App.focus, App.look, Commands, Pointed, Pointed.kind, Pointed.mods, Pointed.moved, Under, core::app::events::fn, core::app::pointer::fn, core::app::selection::fn; core/shared: Focus; core/terms_io: Msg; text: Region, Selection |
| `core::app::tips` | 0.00 | 0 | 13 | core/root: App, App.cfg, App.keys, App.overlays, App.tips, Cmd, Commands, Config.agent_env, Overlay, Overlays.has, Pointed, Setting, Target; core/shared: AgentEnv.sources; core/tips: Msg, Out; keys: Keymap.get |
| `core::app::transcript_keys` | 0.00 | 0 | 19 | core/agent: Msg, Out; core/chat_input: Msg; core/link_open: NoLink; core/root: App, App.now, Commands, Msg, Out, Refreeze, core::app::chat::inputs::fn, core::app::events::fn, core::app::events::said::fn, core::app::fit::fn, core::app::info::fn, core::app::link_open::fn, core::app::selection::fn, core::app::steps::fn; core/shared: At.instant, core::shared::fn |
| `core::app::transcript_mouse` | 0.00 | 0 | 11 | core/agent: Agent.view, Msg; core/pointer: Msg; core/root: App, App.agent, ChatView.transcript, Commands, Msg, Transcript.cursor, core::app::events::fn, core::app::pointer::fn, core::ui::chat_plan::fn |
| `core::app::undo` | 0.00 | 0 | 25 | core/chat_input: Msg; core/docs: Docs.edit_path, Docs.undoes_external, Msg, Out; core/editor: Msg, Out; core/leaving: Msg; core/root: App, App.docs, App.keys, Commands, Pointed, Target, core::app::chat::fn, core::app::chat::inputs::fn, core::app::docs_calls::fn, core::app::files::fn, core::app::files_apply::fn, core::app::info::fn, core::app::input::fn, core::app::leaving::fn, core::app::mouse::fn; core/shared: AfterWrite; core/writes: Msg, Out; keys: Keymap.get, Keymap.key, Pane |
| `core::app::upgrade` | 0.00 | 0 | 6 | core/root: App, App.update, Commands, core::app::conflict::fn, core::app::info::fn; core/version: Msg, Out |
| `core::app::version` | 0.00 | 0 | 24 | core/docs: Docs.all_tabs, Docs.as_is, Docs.body_of, Docs.chosen_document, Docs.follows, Docs.free_path, Docs.has_log, Docs.is_there, Docs.library_view, Docs.moves_from, Docs.read_place, Docs.shows, Docs.worktree_of, Docs.writing; core/library: View.current, View.notes_dir, View.open_missing, View.peek, View.peek_ends; core/root: App, App.cfg, App.docs, App.keys, App.now, App.state, Cmd, Commands, Config.root, Config.threads_key, Why, core::app::cmd::fn, core::app::files::fn, core::app::fit::fn, core::app::info::fn, core::app::library::fn, core::app::note_tabs::fn; core/shared: At.today, LastDoc, Other, Place, Source, State.files, State.recent, State.session, State.session_docs, Ticket, core::shared::renamed::fn; keys: Keymap.get; text: text::paths::fn, text::worktree::fn |
| `core::app::watch_limit` | 0.00 | 0 | 16 | core/agent: Agent.free_terminal, Msg; core/root: App, App.agent, App.keys, App.now, App.watch_limit, Commands, Pointed, Target, core::app::events::fn, core::app::info::fn; core/shared: At.instant; core/terms_io: Msg; core/watch_limit: Answer, Msg, Out, Shown.question, WatchLimit.view; keys: Keymap.get |
| `core::app::work` | 0.00 | 0 | 47 | core/agent: Msg; core/chat_input: Msg; core/docs: Docs.base_name, Docs.body_of, Docs.delta_base_label, Docs.delta_base_text, Docs.find_view, Docs.library_view, Docs.visit_counts, Docs.writer, Msg; core/editor: Mode, Pass, Seen.editor, Seen.mode, Seen.path, Writer.seen; core/find: View.preview; core/jobs: Msg; core/library: View.current; core/recaps: Msg; core/root: App, App.cfg, App.docs, App.focus, App.now, App.overlays, App.state, Cmd, Commands, Config.root, Overlay, Overlays.has, Overlays.over, SafeCmd, ScreenLayout.main, ScreenLayout.note_area, Task, core::app::chat::fn, core::app::cmd::fn, core::app::delta::fn, core::app::events::fn, core::app::files_apply::fn, core::app::fit::fn, core::app::info::fn, core::app::library::fn, core::app::side_info::fn, core::app::tree::fn, core::app::work::recap::fn, core::ui::memo::fn, core::ui::read_plan::fn, core::ui::screen::fn; core/shared: At.local, FileState.edits, FileState.interactions, FileState.seen, FileState.visits, FileState.worked_at, Focus, Snapshot, State.file, State.files, State.show_recap, core::shared::fn; core/work: Msg, Out; text: DeltaText, Editor.text, text::fnv::fn, text::worktree::fn |
| `core::app::work::image_names` | 0.00 | 0 | 5 | core/agent: Agent.agent_running, Agent.light_ready, Agent.naming_off, Agent.takes_images, Msg; core/root: App, App.agent, Commands, core::app::events::fn |
| `core::app::work::meta` | 0.00 | 0 | 18 | core/agent: Msg; core/docs: Docs.body_of, Docs.edit_path, Docs.library_view; core/jobs: Msg; core/library: View.current, View.notes_dir; core/meta: Meta, Msg, core::meta::fn; core/root: App, App.cfg, App.docs, App.now, Commands, Config.offline, Config.root, RecapJob, RecapJob.buf, RecapJob.failed, RecapJob.meta, RecapJob.rel, core::app::events::fn, core::app::files::fn, core::app::info::fn; core/shared: At.local, Cmd, core::shared::fn; text: text::fnv::fn |
| `core::app::work::names` | 0.00 | 0 | 20 | core/agent: Agent.light_pending, Agent.light_ready, Agent.names, Agent.naming_off, Agent.threads, Msg; core/jobs: Msg; core/names: Msg, Names.next_at, Out, core::names::fn; core/root: App, App.agent, App.cfg, App.now, App.state, Commands, Config.threads_key, RecapJob, core::app::cmd::fn, core::app::events::fn, core::app::work::title::fn; core/shared: At.instant, State.names, State.session, State.set_session, core::shared::fn; core/transcript: Msg, Threads.get, core::transcript::thread::fn |
| `core::app::work::recap` | 0.00 | 0 | 27 | core/agent: Agent.idle, Agent.recap_at, Agent.takes_job, Msg; core/docs: Docs.library_view, Docs.titles; core/jobs: Msg; core/library: View.current; core/meta: Msg; core/recaps: Msg; core/reviews: Msg; core/root: App, App.agent, App.cfg, App.docs, App.now, App.state, Commands, Config.offline, Config.root, RecapJob, RecapJob.buf, RecapJob.failed, RecapJob.name, RecapJob.title, core::app::chat::fn, core::app::cmd::fn, core::app::events::fn, core::app::info::fn, core::app::work::fn, core::app::work::names::fn, core::app::work::title::fn; core/shared: At.instant, At.local, Cmd, FileState.recap, Recap, RecapInput, RecapInput.commit, RecapInput.head, RecapInput.rel, RecapInput.text, State.file, State.files, State.show_recap, core::shared::fn; text: text::fnv::fn |
| `core::app::work::review` | 0.00 | 0 | 24 | core/agent: Agent.jobs, Msg; core/docs: Docs.body_of, Docs.edit_dirty, Docs.library_view, Docs.writing; core/editor: Pass; core/jobs: Jobs.reviews, Msg; core/library: View.current; core/reviews: Msg, Review, Reviews.shown, core::reviews::fn; core/root: App, App.agent, App.cfg, App.docs, App.keys, Commands, Config.offline, Config.root, RecapJob, core::app::events::fn, core::app::files::fn, core::app::info::fn; core/shared: Cmd, Names.agent, core::shared::fn; keys: Keymap.key, Pane; text: text::fnv::fn |
| `core::app::work::title` | 0.00 | 0 | 28 | core/agent: Agent.jobs, Agent.naming_off, Agent.title_asked, Agent.titles, Msg; core/docs: Docs.body_of, Docs.edit_path, Docs.edit_text, Docs.float_opened, Docs.free_path, Msg; core/editor: Msg; core/jobs: Jobs.job, Msg; core/meta: core::meta::fn; core/root: App, App.agent, App.cfg, App.docs, App.now, Commands, Config.offline, RecapJob, core::app::chat::fn, core::app::events::fn, core::app::files::fn, core::app::files_apply::fn, core::app::files_apply::moves::fn, core::app::info::fn, core::app::version::fn; core/shared: At.local, At.today, core::shared::fn; core/titles: Msg, Out, TitleJob, TitleJob.old, TitleJob.opened, Titles.live, Titles.waits, core::titles::fn; text: text::fnv::fn, text::note_names::fn |
| `core::app::worktree` | 0.00 | 0 | 22 | core/agent: Agent.slot_state, Agent.takes_worktree_recap, Agent.threads, Msg; core/docs: Docs.confirm_text, Docs.recap_next, Docs.tree_view; core/jobs: Msg; core/root: App, App.agent, App.cfg, App.docs, App.keys, App.now, App.state, Commands, Config.offline, RecapJob, core::app::events::fn, core::app::library::fn, core::app::tree::fn; core/shared: At.instant, State, State.files, State.session, State.tree, View.is_worktree, core::shared::fn; core/transcript: Threads.get, core::transcript::thread::fn; core/tree: View.folder, View.view, View.worktree, View.worktree_view; keys: Keymap.get, Keymap.key, Pane; text: text::fnv::fn |
| `core::app::write` | 0.00 | 0 | 30 | core/docs: Docs.edit_anchor, Docs.edit_path, Msg, Out; core/editor: Msg, Out; core/root: App, App.docs, App.focus, App.held, App.keys, App.machine, App.now, Ask, Cmd, Commands, Facts.dates, PasteInto, core::app::chat::fn, core::app::docs_calls::fn, core::app::files::fn, core::app::files_apply::fn, core::app::fit::fn, core::app::link_open::fn, core::app::modes::fn, core::app::say::fn, core::app::selection::fn, core::app::undo::fn, core::app::work::fn, core::app::work::review::fn, core::app::write_large::fn, core::app::write_rows::fn; core/shared: At.instant, Focus; keys: Keymap.get, keys::act::resolve::fn; text: text::code::fn |
| `core::app::write_large` | 0.00 | 0 | 22 | core/docs: Docs.large_autosave_waits, Docs.large_shows, Docs.large_writes, Docs.library_view, Msg, News, Out; core/large: Msg; core/library: View.peek, View.refused; core/root: App, App.docs, App.focus, App.now, App.quit, App.status, App.wakes, Commands, Wakes.large_edited, core::app::chat::fn, core::app::files_apply::fn, core::app::info::fn, core::app::modes::fn, core::app::read::large::fn, core::app::work::fn; core/shared: At.instant, Edit, Focus, Move, Step; core/status: Msg; keys: keys::act::resolve::fn |
| `core::chat_input::cmd` | 0.00 | 0 | 3 | core/shared: Opened, Ticket |
| `core::chat_input::composer::chip_view` | 0.00 | 0 | 3 | core/chat_input: ChipMove, RowStarts, RowStarts.kept, RowStarts.made, core::chat_input::composer::chip_view::chip_rows::fn |
| `core::chat_input::composer::chips` | 0.00 | 0 | 2 | core/shared: Chip, core::shared::chip_text::fn |
| `core::chat_input::composer::slash` | 0.00 | 0 | 2 | core/shared: Command |
| `core::chat_input::composer_msg` | 0.00 | 0 | 8 | core/chat_input: AtKey; core/shared: Attachment, Chip, Command, InputDraft, Question; text: DateKey |
| `core::chat_input::shown` | 0.00 | 0 | 1 | core/chat_input: core::chat_input::composer::at::fn |
| `core::docs` | 0.00 | 0 | 70 | core/conflicts: Conflicts, Conflicts.holds, Conflicts.text_of_zendo, Conflicts.view, Msg, Out, View; core/docs: Cmd, FieldAt, FieldMsg, Follow, Loads, Loads.answered, Loads.asked, Loads.before, Loads.forget, Moves, Moves.0, Moves.2, Moves.answered, Moves.any, Moves.asked, Moves.from, Moves.goes_to, Moves.goes_under, Moves.held_after, Moves.held_writes, Moves.now, Moves.rebase, Moves.release, Moves.tree_move, Moves.tree_under, Moves.writes_after, Moves.writes_back, Msg, News, Out, core::docs::backups::fn, core::docs::choice::fn, core::docs::field::fn, core::docs::library_feed::fn, core::docs::loads::fn, core::docs::moves::fn, core::docs::out::fn, core::docs::tree_feed::fn; core/editor: Msg, Out, Writer, Writer.asks_external, Writer.edit_anchor, Writer.edit_cursor, Writer.edit_dirty, Writer.edit_line, Writer.edit_lines, Writer.edit_selected_text, Writer.edit_selection, Writer.edit_text, Writer.edit_version, Writer.edit_want_x, Writer.float_failed, Writer.float_open, Writer.float_opened, Writer.held_text, Writer.held_version, Writer.idle, Writer.last_edit, Writer.path, Writer.read_cursor, Writer.read_last_row, Writer.read_place, Writer.read_scroll, Writer.read_selection, Writer.read_selects, Writer.say_key, Writer.undoes_external, Writer.unsaved_of, Writer.writing, Writer.written_docs, core::editor::read::fn, core::editor::step::fn; core/find: Find, Find.view, Msg, View; core/large: LargeDocs, LargeDocs.autosave_waits, LargeDocs.counted, LargeDocs.draw, LargeDocs.saving, LargeDocs.shows, LargeDocs.viewing, LargeDocs.writes, Msg; core/library: Answer, Library, Library.as_is, Library.body_of, Library.branch_at, Library.chosen, Library.complete_folder, Library.confirm_text, Library.current, Library.current_rel, Library.follows, Library.free_path, Library.head_moved, Library.in_root, Library.is_there, Library.last_look, Library.note_facts, Library.note_index, Library.notes_of_folder, Library.notes_rev, Library.open_in_repo, Library.prompt_waits, Library.recap_next, Library.rule_stamps, Library.rules_for, Library.shows, Library.tag_patterns, Library.templates, Library.text_of, Library.titles, Library.today, Library.view, Library.waiting_load, Library.words_for, Library.worktree_of, Msg, News, Out, View; core/logs: Kept, Kept.log, Kept.text, Logs, Logs.has, Logs.view, Msg, Out; core/root: Cmd; core/shared: At, At.instant, At.local, Draw, Facts, FileOp, LastDoc, Note, OwnText, Ticket; core/tabs: Msg, Sessions, Sessions.all, Sessions.of, Tabs; core/tree: FileTree, FileTree.base_name, FileTree.view, Msg, Note, Open, Out, View; core/work: Msg, View, View.counts, View.open, Work, Work.base_label, Work.base_with_text, Work.diff_of, Work.recap_rows, Work.recaps_laid, Work.view; core/writes: Msg, News, Out, Writes, Writes.held_paths, Writes.runs, Writes.text_of, Writes.waiting_paths, Writes.waits; text: Kept, Row, Shared, text::merge3::fn |
| `core::docs::backups` | 0.00 | 0 | 14 | core/conflicts: Msg, News, Version, Versions; core/docs: Cmd, Docs, Out; core/large: Out; core/shared: At, Sized, Waiting, Waiting.file, Waiting.kept, Waiting.path; core/writes: Msg, News, Out |
| `core::docs::choice` | 0.00 | 0 | 3 | core/docs: Docs, Out; core/shared: At |
| `core::docs::cmd` | 0.00 | 0 | 14 | core/conflicts: Cmd, Cmd.path; core/docs: core::docs::loads::fn; core/editor: Cmd; core/find: Cmd; core/large: Cmd; core/library: Cmd, Cmd.in_order, Cmd.see_from, Cmd.ticket, Cmd.with_root; core/root: Task; core/shared: Part, Ticket, Visible; core/tabs: Cmd; core/tree: Cmd; core/work: Cmd; core/writes: Cmd |
| `core::docs::library_feed` | 0.00 | 0 | 5 | core/docs: Docs, Out; core/library: Msg, News; core/shared: At |
| `core::docs::plain_editor` | 0.00 | 0 | 4 | core/editor: Change, Mode, Msg, PlainMsg |
| `core::docs::plain_library` | 0.00 | 0 | 2 | core/library: Msg; core/shared: FileRequest |
| `core::docs::tree_feed` | 0.00 | 0 | 5 | core/docs: Docs, FieldMsg, Out; core/shared: At; core/tree: Msg |
| `core::editor::edits` | 0.00 | 0 | 3 | core/editor: Out; text: Editor, Editor.anchor, Editor.col, Editor.dirty, Editor.lines, Editor.row, text::edit::fn |
| `core::editor::float` | 0.00 | 0 | 3 | core/editor: Document, Draft, Reader |
| `core::editor::geometry::make` | 0.00 | 0 | 5 | core/editor: Column, Column.len, Column.range, Geometry, Geometry.code, Geometry.head, Geometry.note, Geometry.rows, Geometry.text, core::editor::geometry::fn; text: Kept, Remade, Remade.from, Remade.number, Remade.to |
| `core::editor::geometry::notes` | 0.00 | 0 | 2 | core/shared: Ticket; text: Annotation |
| `core::editor::read::plain` | 0.00 | 0 | 1 | core/editor: Msg |
| `core::editor::reader::select` | 0.00 | 0 | 2 | core/editor: Texts; text: text::boxtable::fn |
| `core::editor::screen` | 0.00 | 0 | 1 | core/editor: Mode |
| `core::editor::step` | 0.00 | 0 | 11 | core/editor: Cmd, Float, Msg, News, Out, Writer, core::editor::edits::fn, core::editor::read::fn; core/shared: At, At.instant, At.local; text: Editor, Editor.anchor, Editor.col, Editor.flush, Editor.keep_external, Editor.lines, Editor.resume, Editor.row, Editor.set_line, Editor.spare_wanted, Editor.take_spare, Editor.want_x, text::edit::fn |
| `core::editor::writer::notes` | 0.00 | 0 | 2 | core/shared: Latest, Ticket |
| `core::find::list::dir` | 0.00 | 0 | 7 | core/find: Find.dir_paths, Find.modes_of, Find.rel, Find.searched, Find.shown, Find.text_hits, FindMode, Of, Of.find, Row, core::find::list::fn; core/shared: Ask, Hit |
| `core::find::query` | 0.00 | 0 | 1 | text: text::find_member::fn |
| `core::large::answer` | 0.00 | 0 | 3 | text: Kind, Read, Read.bytes, Windows |
| `core::large::editing` | 0.00 | 0 | 4 | core/large: Op; core/shared: Edit; text: Edits, Piece |
| `core::large::owner_save` | 0.00 | 0 | 1 | core/large: Written |
| `core::large::steps` | 0.00 | 0 | 6 | core/large: Large, Large.path, News, Out, Saved, Writing, core::large::editing::fn |
| `core::large::view` | 0.00 | 0 | 2 | core/shared: Move, core::shared::fn |
| `core::library` | 0.00 | 0 | 39 | core/library: Answer, Asked, Cmd, FilePrompt, Msg, Opening, Out, Peek, Peek.ends, Peek.note, Peek.on, TreeAct, View, Watch, Watch.again, Watch.busy, Watch.seen, Watch.take_again, WorktreeUi, WorktreeUi.confirm, WorktreeUi.recap_check, core::library::new::fn, core::library::opening::fn, core::library::ops::fn, core::library::worktree::fn; core/shared: At, At.instant, At.local, Changed, Changed.came, Facts, FileOp, Latest, Latest.edit, Latest.is_waiting, Latest.resolve, Latest.start, Latest.value, Latest.waiting, Look, Note, Note.path, Other, Place, Refusal, Seen, Seen.absent, Seen.backups, Seen.branches, Seen.git, Seen.notes, Seen.number, Seen.open, Seen.prompt, Seen.repo, Seen.stamps, Seen.structure, Seen.worktrees, Store, Store.dir, Store.rel, Store.root, Structure, StructureNow, StructureNow.issues, StructureNow.seen, StructureNow.structure, Ticket, Visible, Wrap, core::shared::state::fn; text: Field.text, Shared, text::note_names::fn, text::worktree::fn |
| `core::library::disk` | 0.00 | 0 | 1 | core/shared: Stamp |
| `core::library::opening` | 0.00 | 0 | 1 | core/shared: Wrap |
| `core::library::ops` | 0.00 | 0 | 1 | core/shared: core::shared::rank::fn |
| `core::library::out` | 0.00 | 0 | 10 | core/library: Asked, Cmd; core/shared: Changed, FileOp, FileRequest, Place, Refusal, Stamp, Ticket; text: Typed |
| `core::library::view` | 0.00 | 0 | 3 | core/library: FilePrompt; core/shared: Other, Place |
| `core::lsp::shows` | 0.00 | 0 | 2 | core/shared: Language, Language.command, Shows |
| `core::lsp::sync` | 0.00 | 0 | 3 | core/lsp: Server, Server.state, State, Want |
| `core::music::model` | 0.00 | 0 | 6 | core/music: Cmd, Msg, Out, Output, Shown, State |
| `core::rekey::hints` | 0.00 | 0 | 6 | core/rekey: KeyTarget, KeyTarget.action, KeyTarget.key, KeyTarget.pane; keys: Key, KeySeq, KeySeq.spec, Keymap, Pane, Pane.name, keys::actions::fn |
| `core::shared::board::compact` | 0.00 | 0 | 7 | core/shared: Event, Line, Msg, Msg.id, Msg.to, Post.id, State, State.msgs, State.posts, core::shared::board::state_posts::fn; text: text::session_ids::fn |
| `core::shared::board::deliver` | 0.00 | 0 | 3 | core/shared: Kind.initiation, Kind.name, Msg, Msg.from, Msg.id, Msg.in_reply_to, Msg.kind, Msg.status, Msg.text, Msg.to; text: text::session_ids::fn |
| `core::shared::board::state` | 0.00 | 0 | 11 | core/shared: End, Event, How, Kind.initiation, Line, Line.at, Line.ev, Msg, Msg.from, Msg.id, Msg.kind, Msg.reply_to, Msg.repo, Msg.to, Post.id, PostState, core::shared::board::state_posts::fn, core::shared::fn; text: text::session_ids::fn |
| `core::shared::chip_text` | 0.00 | 0 | 1 | core/shared: core::shared::fn |
| `core::shared::note` | 0.00 | 0 | 6 | core/shared: Facts, TextHash, TextHash.clone, TextKey; text: Shared, Shared.clone, Shared.contains, Shared.place, Shared.split_whitespace, text::note_hash::fn, text::note_names::fn |
| `core::shared::own_text` | 0.00 | 0 | 1 | text: Loglets, Loglets.text |
| `core::shared::session` | 0.00 | 0 | 1 | core/shared: core::shared::fn |
| `core::shared::settings` | 0.00 | 0 | 5 | core/shared: Entry, FindConfig, Kind; keys: KeySpec, Keymap |
| `core::shared::tree::changes` | 0.00 | 0 | 2 | core/shared: ChangeKind |
| `core::shared::tree::sections` | 0.00 | 0 | 1 | core/shared: Entry |
| `core::shared::tree::shown` | 0.00 | 0 | 3 | core/shared: Row, Structure, View |
| `core::side_chats::names` | 0.00 | 0 | 1 | text: text::session_ids::fn |
| `core::tabs::sessions` | 0.00 | 0 | 6 | core/tabs: Msg, News, Out, SessionMsg, Tabs |
| `core::terms_io::choice` | 0.00 | 0 | 2 | core/shared: core::shared::fn; core/terms_io: Out |
| `core::transcript::cli` | 0.00 | 0 | 9 | core/shared: Item, Message, ToolState, ToolUse, core::shared::session::message::fn; core/transcript: Out, Thread.push, Thread.sent_to_cli, Threads, core::transcript::tools::fn |
| `core::transcript::laid::follow` | 0.00 | 0 | 3 | core/shared: Item; core/transcript: Entry, core::transcript::lay::fn |
| `core::transcript::lay::chips` | 0.00 | 0 | 7 | core/shared: core::shared::chip_text::fn, core::shared::fn; text: Hue, Ink, Row, Tone, text::ink::fn |
| `core::transcript::lay::questions` | 0.00 | 0 | 6 | core/shared: Ask, Ask.at, Ask.cursor, Ask.done, Ask.picks, Ask.questions; text: Hue, Ink, Row, text::ink::fn, text::markdown::wrap::fn |
| `core::transcript::lay::steps` | 0.00 | 0 | 8 | core/shared: ToolInfo.error, ToolInfo.exit, ToolInfo.input, ToolInfo.output, ToolInfo.place, ToolState, ToolState.ended, ToolUse, ToolUse.info, ToolUse.kind, ToolUse.open, ToolUse.state, ToolUse.title; text: Hue, Ink, Row, text::ink::fn, text::markdown::wrap::fn |
| `core::transcript::life` | 0.00 | 0 | 7 | core/shared: Item, Items, Items.new_conversation, Items.number; core/transcript: Msg, Out, Thread.busy, Thread.dropped, Thread.items, Thread.opened, Thread.push, Thread.queue, Thread.session, Thread.thinking, Threads, core::transcript::ask::fn |
| `core::transcript::threads` | 0.00 | 0 | 4 | core/shared: Items; core/transcript: Msg, Out, Thread |
| `core::transcript::tools` | 0.00 | 0 | 7 | core/shared: Item, Items.change, Items.change_last, Items.last, Items.tool, ToolState, ToolUse, ToolUse.id, ToolUse.info, ToolUse.kind, ToolUse.started, ToolUse.state, ToolUse.title; core/transcript: Out, Thread, Thread.items, Threads |
| `core::tree::msg` | 0.00 | 0 | 7 | core/shared: StructureNow, View; core/tree: Cmd, News, Note, Open; text: Typed |
| `core::ui` | 0.00 | 0 | 35 | core/docs: Docs.writer; core/editor: Pass, Writer.float; core/pointer: Pointer.view, Shown.grabbed, Shown.rows, Shown.sel; core/root: App, Base, Body, Frame, Frame.pane_rects, Frame.pass, Frame.regions, Frame.screen, Frame.view_height, Frame.visible, Overlay, Rows.body, Rows.main, Rows.rule, Rows.status, Rows.tabs, Rows.themes, Rows.top, ScreenLayout.area, ScreenLayout.base, ScreenLayout.layer, Theme, Theme.acc2, Theme.bg, Theme.fg, Theme.line, Theme.panel, core::app::cli::fn, core::app::fn, core::app::info::fn, core::app::query::fn, core::app::selection::fn, core::app::wake::fn, core::ui::back_button::fn, core::ui::chat::fn, core::ui::cli::fn, core::ui::code_hover::fn, core::ui::delta_pane::fn, core::ui::float::fn, core::ui::layout::fn, core::ui::overlays::fn, core::ui::screen::fn, core::ui::status::fn, core::ui::tab_row::fn, core::ui::tree::fn; core/shared: At, Focus; text: Decor, Selection |
| `core::ui::back_button` | 0.00 | 0 | 12 | core/docs: Docs.writer; core/editor: Mode, Screen.mode, Screen.scroll, Writer.view; core/root: App, Frame, Frame.back_button, Frame.pane_rects, Frame.pass, Frame.regions, Theme, Theme.add, Theme.bg, core::app::jumps::fn, core::app::query::fn, core::ui::read_plan::fn; core/shared: Focus; text: Region |
| `core::ui::background` | 0.00 | 0 | 7 | core/leaving: Leaving.draw, Leaving.height; core/root: App, Frame, Frame.bg_buttons, Frame.bg_toggle, Theme, Theme.dim, core::app::query::fn, core::app::side_info::fn; core/shared: At.instant |
| `core::ui::base_pick` | 0.00 | 0 | 10 | core/base_pick: BasePick.window, Stage, Window; core/root: App, Frame, Frame.base_rows, Theme, Theme.acc, Theme.acc2, Theme.bg, Theme.dim, Theme.fg, Theme.panel, Theme.sel, core::app::info::fn, core::ui::field::fn, core::ui::layers::fn; text: Field.is_empty, Field.text |
| `core::ui::chat` | 0.00 | 0 | 30 | core/agent: Agent.context_about, Agent.input_empty, Agent.pane_slot, Agent.slot_runs, Agent.threads, Agent.view; core/editor: Pass; core/root: App, App.keys, ChatPlaces.agents, ChatPlaces.inner, ChatPlaces.rows, ChatPlaces.side, ChatPlaces.tabs, ChatPlaces.terminal, ChatView.drawn, ChatView.start_rows, ChatView.transcript, Frame, Frame.doc_line, Frame.input_rect, Frame.input_width, Frame.new_terminal_button, Frame.pass, Frame.regions, Frame.session_buttons, Frame.transcript_chips, Theme, Theme.acc, Theme.bg, Theme.dim, Theme.fg, Theme.panel, Transcript.on, core::app::fn, core::app::info::fn, core::app::query::fn, core::app::side_info::fn, core::ui::background::fn, core::ui::chat_buttons::fn, core::ui::chat_input::fn, core::ui::chat_plan::fn, core::ui::chip_view::fn, core::ui::cli::fn, core::ui::side_tabs::fn, core::ui::thread::fn; core/shared: Focus, Names.cli, State.session, core::shared::fn, core::shared::session::fn; core/transcript: Threads.get; keys: Keymap.key, Pane; text: Region, text::terminal::fn |
| `core::ui::chat_buttons` | 0.00 | 0 | 7 | core/root: App, Frame, Frame.session_buttons, Theme, Theme.acc, Theme.bg, core::app::work::names::fn, core::ui::cli::fn; core/shared: At, core::shared::fn |
| `core::ui::chat_input` | 0.00 | 0 | 13 | core/agent: Agent.input_view, Agent.picks; core/docs: Docs.library_view; core/library: View.absent; core/root: App, Frame, Frame.chip_rects, Theme, Theme.acc, Theme.bg, Theme.dim, Theme.fg, Theme.sel, core::app::chip_keys::tools::fn, core::app::query::fn, core::app::side_info::fn, core::ui::chip_view::fn, core::ui::thread_chips::themed::fn; core/shared: InputView, InputView.cursor, InputView.gone, InputView.hot, InputView.lines, InputView.rows, Picks |
| `core::ui::chip_view` | 0.00 | 0 | 16 | core/agent: Agent.chip_window, Agent.chip_window_lines, Agent.chip_window_rows; core/editor: Pass; core/root: App, ChatPlaces.rows, Frame, Frame.chip_view_rect, Overlay, ScreenLayout.layers, Theme, Theme.acc, Theme.acc2, Theme.bg, Theme.dim, Theme.fg, Theme.panel, core::app::chip_keys::tools::fn, core::app::info::fn, core::app::query::fn, core::app::side_info::fn, core::ui::chat_plan::fn, core::ui::screen::fn, core::ui::thread_chips::themed::fn; text: text::editor::fn |
| `core::ui::cli` | 0.00 | 0 | 24 | core/agent: Agent.board_holds, Agent.draw, Agent.slot_runs, Agent.slot_state, Agent.zendo_id; core/leaving: Leaving.count; core/root: App, App.keys, Frame, Frame.regions, Theme, Theme.acc, Theme.acc2, Theme.acc3, Theme.bg, Theme.dim, Theme.fg, core::app::attention::fn, core::app::hold::fn, core::app::query::fn, core::app::side_info::fn, core::app::work::names::fn, core::ui::side_tabs::fn, core::ui::theme::fn, core::ui::thread::fn; core/shared: At, At.instant, Focus, State, core::shared::fn, core::shared::session::fn; core/transcript: core::transcript::thread::fn; keys: Keymap.first, Keymap.has_default_key, Keymap.hint, Keymap.key, Pane; text: Decor, Region, text::session_ids::fn |
| `core::ui::code_hover` | 0.00 | 0 | 11 | core/docs: Docs.writer; core/editor: Reader.scroll, Writer.reader; core/root: App, Frame, Frame.hover, Frame.pane_rects, Frame.regions, Theme, Theme.acc2, Theme.fg, Theme.panel, core::app::code_nav::hover::fn, core::app::query::fn, core::ui::ink::fn; core/shared: Focus; text: Region |
| `core::ui::code_pane` | 0.00 | 0 | 3 | core/root: Theme, Theme.dim, Theme.fg, core::ui::layout::fn; text: text::code::fn |
| `core::ui::codex_trust` | 0.00 | 0 | 7 | core/codex_trust: Answer; core/root: App, App.keys, Ext.doc, Theme, Theme.dim, Theme.ext, Theme.fg, Theme.panel, core::ui::layers::fn; keys: Keymap.key, Pane |
| `core::ui::field` | 0.00 | 0 | 2 | core/root: Theme, Theme.acc, Theme.sel; text: Field |
| `core::ui::find` | 0.00 | 0 | 26 | core/docs: Docs.find_view; core/editor: Pass; core/find: Row, Row.at, Row.path, Row.path_hits, Row.title, View.mark, View.modes, View.more, View.preview, View.query, View.rank, View.rows, View.sel; core/root: App, App.keys, Frame, Frame.find_deps, Frame.find_list, Frame.find_rows, Frame.pass, Overlay, ReadOf, ReadShown.first, ReadShown.lines, ScreenLayout.layers, ScreenLayout.main, Theme, Theme.acc, Theme.acc2, Theme.bg, Theme.dim, Theme.fg, Theme.panel, Theme.sel, core::app::info::fn, core::app::query::fn, core::ui::find_marks::fn, core::ui::find_query::fn, core::ui::find_symbols::fn, core::ui::paint::fn, core::ui::read::fn, core::ui::read_head::fn, core::ui::read_window::fn, core::ui::screen::fn; core/shared: At; keys: Keymap.first, Pane; text: Decor, Field.is_empty |
| `core::ui::find_marks` | 0.00 | 0 | 1 | core/root: Theme, Theme.acc, Theme.dim |
| `core::ui::find_query` | 0.00 | 0 | 12 | core/docs: Docs.find_view; core/find: View.bad_regex, View.notes, View.order, View.query, View.regex; core/root: App, App.keys, Frame, Frame.find_order, Frame.find_regex, Theme, Theme.acc, Theme.acc2, Theme.del, Theme.dim, core::app::info::fn, core::app::query::fn, core::ui::field::fn; core/shared: Names.agent; keys: Keymap.hint, Pane; text: Field.chars |
| `core::ui::find_symbols` | 0.00 | 0 | 11 | core/docs: Docs.find_view; core/find: View.query, View.sel, View.symbols, View.tab; core/root: App, Theme, Theme.acc, Theme.acc2, Theme.dim, Theme.fg, Theme.sel, core::app::code_nav::search::fn, core::app::info::fn, core::app::query::fn, core::ui::field::fn; core/shared: Place.line, Place.path, Symbol, Symbol.container, Symbol.kind, Symbol.name, Symbol.place; text: Field.is_empty, Field.trim |
| `core::ui::float` | 0.00 | 0 | 18 | core/docs: Docs.writer; core/editor: Pass, Seen.float, Seen.path, Writer.seen; core/root: App, App.keys, Config.notes_dir, Frame, Frame.float, Frame.pass, ScreenLayout, ScreenLayout.area, Theme, Theme.bg, Theme.del, Theme.dim, Theme.fg, Theme.line, Theme.on_float, core::app::branch::fn, core::app::info::fn, core::app::query::fn, core::ui::fn, core::ui::write::fn; core/shared: Focus; keys: Keymap.first, Pane; text: text::editor::fn |
| `core::ui::frame` | 0.00 | 0 | 12 | core/codex_trust: Answer; core/editor: Pass; core/rekey: FloatButton, KeyTarget; core/root: Overlay, Target; core/shared: At, Focus, View; core/watch_limit: Answer; text: Decor, Region |
| `core::ui::ink` | 0.00 | 0 | 2 | core/root: Theme; text: Row |
| `core::ui::layout` | 0.00 | 0 | 38 | core/agent: Agent.view; core/docs: Docs.library_view, Docs.work_view, Docs.writer; core/editor: Mode, Seen.editor, Seen.mode, Seen.path, Writer.seen; core/library: View.current, View.peek; core/look: Look.view, Shown.list; core/root: App, ChatView.pinned, ChatView.shown, Config.agent_env, Config.notes_dir, Ext.doc, Frame, Frame.music_button, Frame.pass, Frame.session_buttons, Frame.sound_button, Frame.upgrade_button, Theme, Theme.acc, Theme.bg, Theme.dim, Theme.ext, Theme.fg, core::app::attention::fn, core::app::branch::fn, core::app::info::fn, core::app::mouse::fn, core::app::query::fn, core::app::version::fn, core::ui::cli::fn, core::ui::read::fn, core::ui::write::fn; core/shared: AgentEnv.profile, Facts, Facts.created, Facts.modified, Focus, State.tree, State.widths, core::shared::fn; core/side: Side, SidePanels.view; core/sound: Shown.music, Shown.sound, Sound.view; core/version: Update.view, View.latest; core/work: View.open; text: Editor.text, text::note_names::fn, text::worktree::fn |
| `core::ui::overlays` | 0.00 | 0 | 30 | core/docs: Docs.writer; core/editor: Pass, Seen.float, Writer.seen; core/look: Fonts.button, Fonts.items, Fonts.selected, Fonts.tip, Look.fonts, Look.view, Shown.list; core/root: App, Ext.doc, Frame, Frame.codex_answers, Frame.conflict_answers, Frame.conflict_explain, Frame.external_answers, Frame.float, Frame.font_button, Frame.font_items, Frame.layers, Frame.music_answers, Frame.recipe_answers, Frame.syntax_answers, Frame.watch_limit_answers, Layer, Layer.area, Layer.overlay, Overlay, Overlays.over, ScreenLayout, ScreenLayout.float, ScreenLayout.layers, Theme, Theme.acc, Theme.acc2, Theme.dim, Theme.ext, Theme.fg, Theme.on_float, Theme.panel, Theme.sel, core::app::info::fn, core::app::query::fn, core::app::undo::fn, core::app::worktree::fn, core::ui::base_pick::fn, core::ui::chip_view::fn, core::ui::codex_trust::fn, core::ui::conflict::fn, core::ui::find::fn, core::ui::layers::fn, core::ui::overlay_keys::fn, core::ui::rekey::fn, core::ui::theme::fn, core::ui::tips::fn, core::ui::watch_limit::fn |
| `core::ui::paint` | 0.00 | 0 | 8 | core/root: App, App.keys, Frame, Frame.word_count, Frame.word_limit, Theme, Theme.acc2, Theme.bg, Theme.del, Theme.dim, Theme.fg, core::app::info::fn; core/shared: Names.agent; keys: Keymap.first, Pane; text: text::editor::fn |
| `core::ui::read` | 0.00 | 0 | 35 | core/docs: Docs.library_view, Docs.recap_rows, Docs.writer; core/editor: Pass, Screen, Screen.anchor, Screen.col, Screen.row, Screen.scroll, Seen.document, Seen.held_hash, Seen.say, Writer.seen, Writer.view; core/library: View.peek, View.refused; core/root: App, Frame, Frame.over_limit, Frame.pass, Frame.regions, Frame.text_width, Frame.word_count, Frame.word_limit, ReadPlan.code, ReadPlan.col, ReadPlan.gut, ReadPlan.over_limit, ReadPlan.shown, ReadPlan.word_count, ReadPlan.word_limit, ReadShown, Theme, Theme.acc2, Theme.dim, Theme.fg, core::app::code_nav::occurrences::fn, core::app::info::fn, core::app::query::fn, core::app::spec::fn, core::app::version::fn, core::ui::code_pane::fn, core::ui::ink::fn, core::ui::layout::fn, core::ui::memo::fn, core::ui::paint::fn, core::ui::read_head::fn, core::ui::read_hints::fn, core::ui::read_large::fn, core::ui::read_marks::fn, core::ui::read_plan::fn, core::ui::read_window::fn, core::ui::review::fn; core/shared: Facts, Facts.body, Facts.hash, Facts.path, Focus; text: Range, Region, text::boxtable::fn, text::note_names::fn, text::worktree::fn |
| `core::ui::read_head` | 0.00 | 0 | 5 | core/agent: Agent.writes_recap_of; core/root: App, Theme, Theme.acc, Theme.dim, Theme.fg, core::app::query::fn; core/shared: State.files, State.show_recap |
| `core::ui::read_hints` | 0.00 | 0 | 8 | core/root: App, App.keys, Config.notes_dir, Theme, Theme.dim, Theme.fg, core::app::info::fn, core::app::query::fn; core/shared: Names.agent; keys: Keymap.key, Pane |
| `core::ui::read_large` | 0.00 | 0 | 11 | core/docs: Docs.large_draw, Docs.writer; core/editor: Mode, Writer.mode; core/root: App, Frame, Frame.regions, Theme, Theme.bg, Theme.del, Theme.dim, Theme.fg, core::app::query::fn, core::ui::paint::fn; core/shared: Focus, Row; text: Region |
| `core::ui::read_marks` | 0.00 | 0 | 8 | core/editor: Screen, Screen.row, Screen.selection; core/root: Frame, Frame.spec_button, ReadShown, ReadShown.first, ReadShown.lines, Theme, Theme.acc, Theme.acc2, Theme.bg, Theme.dim, core::app::spec::fn, core::ui::paint::fn, core::ui::review::fn; text: Range |
| `core::ui::rekey` | 0.00 | 0 | 15 | core/rekey: KeyTarget, Look, Rekey.draw, Rekey.view, Shown.button, Shown.rows; core/root: App, App.keys, Frame, Frame.float_buttons, Theme, Theme.acc, Theme.acc2, Theme.bg, Theme.del, Theme.dim, Theme.fg, Theme.panel, core::app::info::fn, core::app::query::fn, core::ui::layers::fn; core/shared: At.instant; keys: KeySeq, Keymap.keys_of, Pane, keys::seq::fn |
| `core::ui::review` | 0.00 | 0 | 9 | core/agent: Agent.jobs; core/jobs: Jobs.job, Jobs.reviews; core/reviews: Reviews.waits; core/root: App, Theme, Theme.bg, Theme.del, Theme.dim, Theme.fg, core::app::info::fn, core::app::query::fn, core::app::work::review::fn; core/shared: Facts, Facts.path |
| `core::ui::side_tabs` | 0.00 | 0 | 13 | core/agent: Agent.board_holds, Agent.sides, Agent.threads; core/root: App, Frame, Frame.side_tabs, Theme, Theme.acc, Theme.acc2, Theme.bg, core::app::attention::fn, core::app::query::fn, core::app::side_info::fn, core::app::work::names::fn, core::ui::theme::fn; core/shared: At, core::shared::fn; core/side_chats: SideChats.of, SideChats.shown; core/transcript: Threads.get |
| `core::ui::status` | 0.00 | 0 | 43 | core/agent: Agent.agent_ready, Agent.threads, Agent.view; core/docs: Docs.find_view, Docs.library_view, Docs.work_view, Docs.writer; core/editor: Mode, Screen.anchor, Screen.dirty, Screen.file, Screen.mode, Screen.saved_at, Screen.text_selected, Writer.view; core/find: View.rows; core/library: FilePrompt, View.loading, View.prompt; core/look: Look.view, Shown.list, Shown.theme; core/pointer: Pointer.view, Shown.selects; core/rekey: Rekey.view, Shown.button; core/root: App, ChatView.rows, ChatView.shown, ChatView.transcript, Frame, Frame.key_targets, Frame.pass, Frame.word_count, Frame.word_limit, KeysOf, NoteKeys, Overlay, Overlays.has, Shown.drawn, Theme, Theme.acc2, Theme.bg, Theme.del, Theme.dim, Theme.fg, Theme.panel, Theme.sel, Transcript.block, Transcript.on, core::app::files_apply::fn, core::app::info::fn, core::app::query::fn, core::app::selection::fn, core::app::terminal::fn, core::app::wake::fn, core::app::write_large::fn, core::ui::field::fn, core::ui::fn, core::ui::rekey::fn, core::ui::status_keys::fn, core::ui::theme::fn; core/shared: At, At.instant, Focus, State.tree, Structure, core::shared::fn; core/tips: Tips.status; core/work: View.open |
| `core::ui::status_seq` | 0.00 | 0 | 4 | core/root: App, Theme, Theme.acc2, core::app::input::fn; keys: Pane |
| `core::ui::tab_row` | 0.00 | 0 | 11 | core/root: App, Frame, Frame.pane_rects, Frame.pass, Frame.tab_buttons, Theme, Theme.acc, Theme.acc2, Theme.bg, Theme.danger, Theme.dim, Theme.foreign, core::app::lsp::fn, core::app::note_tabs::colors::fn, core::app::note_tabs::fn; core/shared: At.instant, Focus, Shows; core/tabs: Whose; core/transcript: core::transcript::lay::after::fn |
| `core::ui::thread` | 0.00 | 0 | 14 | core/agent: Agent.threads, Agent.view; core/root: App, App.keys, ChatView.tail, ChatView.transcript, Frame, Frame.play_buttons, Rows, Rows.lines, Shown, Shown.keyed, Shown.len, Shown.lit, Shown.window, Theme, Theme.acc2, Theme.bg, Transcript.cursor, Transcript.marked, Transcript.on, Transcript.row_text, Transcript.table, core::app::info::fn, core::app::query::fn, core::ui::paint::fn; core/shared: At, Focus; text: Decor |
| `core::ui::thread_chips::themed` | 0.00 | 0 | 4 | core/root: ChipPart, Theme, core::ui::thread_chips::fn; core/transcript: core::transcript::lay::chips::fn |
| `core::ui::tips` | 0.00 | 0 | 8 | core/root: App, Ext.doc, Frame, Frame.tip_buttons, Theme, Theme.bg, Theme.dim, Theme.ext, Theme.fg, Theme.panel, core::app::query::fn, core::ui::layers::fn; core/tips: Tips.off, core::tips::fn |
| `core::ui::tree_strip` | 0.00 | 0 | 8 | core/docs: Docs.tree_view; core/root: App, Frame, Frame.view_buttons, Theme, Theme.acc, Theme.acc2, Theme.bg, Theme.dim, Theme.panel, core::app::query::fn; core/shared: At.instant, View; core/tree: View.hint_until, View.view, View.views |
| `core::ui::watch_limit` | 0.00 | 0 | 8 | core/root: App, App.keys, Ext.doc, Theme, Theme.dim, Theme.ext, Theme.fg, Theme.panel, core::app::watch_limit::fn, core::ui::layers::fn; core/watch_limit: Answer; keys: Keymap.key, Pane |
| `core::work::label` | 0.00 | 0 | 2 | core/shared: BaseSaid; core/work: Base |
| `core::work::view` | 0.00 | 0 | 1 | core/work: Base |
| `core::writes::base` | 0.00 | 0 | 1 | text: Shared |
| `docs::disk` | 0.00 | 0 | 12 | atomic: atomic::in_place::fn, atomic::lock::fn; core/shared: Opened, RecapInput, Source, Structure, StructureNow; docs: docs::structure::fn; setup: Problem, setup::doctor::fix::fn; text: text::fnv::fn, text::worktree::fn |
| `docs::notes` | 0.00 | 0 | 3 | atomic: atomic::lock::fn; core/shared: Note; repo: repo::fn |
| `docs::search_lines` | 0.00 | 0 | 5 | core/shared: Note; docs: Group, Snippet, docs::search::fn; text: text::find_member::fn |
| `docs::structure` | 0.00 | 0 | 1 | core/shared: Structure |
| `docs::tree` | 0.00 | 0 | 1 | core/shared: Scan, Scan.named, Scan.notes, Scan.root |
| `docs::tree::worktree` | 0.00 | 0 | 1 | repo: repo::fn |
| `keys::actions` | 0.00 | 0 | 6 | keys: Action, Group, Pane, keys::actions::edit::fn, keys::actions::last::fn, keys::actions::later::fn |
| `keys::actions::edit` | 0.00 | 0 | 4 | keys: Action, Group, Pane, keys::actions::fn |
| `keys::actions::last` | 0.00 | 0 | 4 | keys: Action, Group, Pane, keys::actions::fn |
| `keys::actions::later` | 0.00 | 0 | 4 | keys: Action, Group, Pane, keys::actions::fn |
| `lsp::answers` | 0.00 | 0 | 3 | core/shared: Encoding, Place, core::shared::lsp::position::fn |
| `lsp::progress` | 0.00 | 0 | 1 | core/shared: Progress |
| `lsp::start` | 0.00 | 0 | 1 | core/shared: Limits |
| `main` | 0.00 | 0 | 40 | board: Journal, Watch, board::fn, board::watch::fn; core/root: App, Config, Config.agent_env, Config.notes_repo, Config.offline, Config.root, Config.user_config, Machine, core::app::info::fn, core::app::new::fn, core::app::query::fn; core/shared: core::shared::codex_home::fn; main: Run, main::run::fn; mcp: mcp::fn; runtime: Restore, Start, runtime::clock::fn, runtime::exit::fn, runtime::fn, runtime::lsp_client::fn, runtime::terminal::fn, runtime::terminal::modes::fn, runtime::terminal::start::fn; setup: Answers, setup::answers::fn, setup::config::paths::fn, setup::doctor::checks::fn, setup::doctor::fonts::fn, setup::doctor::notes::fn, setup::doctor::project::fn, setup::doctor::setup::fn, setup::doctor::upgrade::fn, setup::exe::fn, setup::fonts::fn, setup::fonts::recipe::fn, setup::state::fn; tea_demo: tea_demo::runtime::fn; telemetry: Telemetry; text: text::session_ids::fn, text::zendo_dir::fn |
| `mcp` | 0.00 | 0 | 10 | board: Ctx, Journal, board::fn, board::schema::fn, board::tools::fn; core/shared: core::shared::fn; core/side_chats: core::side_chats::names::fn; core/transcript: core::transcript::thread::fn; setup: setup::exe::fn; text: text::session_ids::fn |
| `procs` | 0.00 | 0 | 3 | core/shared: Proc; procs: procs::linux::fn, procs::macos::fn |
| `procs::linux` | 0.00 | 0 | 1 | core/shared: Proc |
| `procs::macos` | 0.00 | 0 | 1 | core/shared: Proc |
| `runtime` | 0.00 | 0 | 3 | core/root: Machine; setup: setup::doctor::version::fn; text: DateFormat |
| `runtime::clock` | 0.00 | 0 | 1 | core/shared: At |
| `runtime::disk_look` | 0.00 | 0 | 10 | atomic: atomic::in_place::fn, atomic::lock::fn; core/shared: Look, Look.branches, Look.exist, Look.notes, Look.number, Look.open, Look.root, Look.sessions, Look.stamp, Seen, Stamp; docs: docs::notes::fn, docs::structure::fn, docs::tree::worktree::fn; repo: repo::fn; text: text::zendo_dir::fn |
| `runtime::driver` | 0.00 | 0 | 77 | core/agent: Cmd, Msg; core/attention: Msg; core/background: Msg; core/chat_input: Msg; core/conflicts: Cmd; core/docs: Cmd, EditorPlain, FindPlain, LibraryPlain, PlainMsg, TreePlain, WorkPlain; core/editor: Msg, PlainMsg; core/find: Cmd; core/leaving: Leaving.pgids, Msg; core/library: Msg, News; core/link: Cmd; core/music: Msg; core/pointer: Msg; core/rekey: Cmd; core/root: App, Cmd, Config, Config.agent_env, Config.root, Config.user_config, Machine, Msg, SafeCmd, Sub, Target, core::app::count::fn, core::app::find::fn, core::app::fit::fn, core::app::lsp::fn, core::app::new::fn, core::app::query::fn, core::app::side_info::fn, core::app::step::fn, core::app::sub::fn; core/shared: AgentEnv.sources, At, At.instant, At.local, Event, FileRequest, Focus; core/status: Msg; core/terms_io: Msg, TermCmd; core/tips: Msg; core/transcript: Msg; core/tree: Msg; core/writes: News; runtime: BoardEye, BoardEye.look, Context, Context.clone, Context.decor, Context.locks, Context.opener, Cursor, Cursor.batch, Mouse.message, Mouse.place_of, Mouse.show, PtySubs, PtySubs.sync, Screen, Services, Services.poll, Services.screens, Services.servers, Services.stop_agent, Services.take, Services.telemetry, Services.tell_terms, Services.term_news, Services.terminal_printed, Services.terminal_text, Services.wait, Terminal, Terminal.copied, Terminal.frame, Terminal.mouse, Terminal.take, runtime::clock::fn, runtime::disk_look::fn, runtime::fn, runtime::perform::fn, runtime::sources_polled::fn, runtime::syntax_load::fn, runtime::terminal::fn, runtime::writer::fn; setup: Layered.cfg, UserConfig.highlight, setup::config::fn, setup::config::layers::fn; telemetry: Telemetry, Telemetry.finish; text: Decor |
| `runtime::driver::steps` | 0.00 | 0 | 6 | core/copies: Cmd; core/pointer: Msg; core/root: Cmd, SafeCmd; runtime: Mouse, runtime::pointer::fn |
| `runtime::driver_screen` | 0.00 | 0 | 7 | core/rekey: FloatButton, KeyTarget; core/root: Target; core/shared: Focus, View; runtime: Mouse, Mouse.place_of, Mouse.places; text: Region |
| `runtime::executor::stop` | 0.00 | 0 | 3 | core/root: Cmd, Msg; runtime: Context |
| `runtime::exit_words` | 0.00 | 0 | 5 | core/docs: Docs.moves_waiting, Docs.texts_in_no_file, Docs.writes, Docs.writes_held_by_moves; core/root: App, core::app::query::fn; core/writes: View.failed, View.running, Writes.view |
| `runtime::find::file` | 0.00 | 0 | 6 | core/shared: Ask, Hit, Hit.count, Hit.exact, Hit.snippets, Snippet; docs: docs::notes::fn, docs::search_lines::fn; text: text::note_names::fn |
| `runtime::large_save` | 0.00 | 0 | 16 | atomic: Step, atomic::in_place::fn, atomic::lock::fn; core/large: Base, Base.block, Draft, Saved, Stamp.len, Written; core/shared: BaseHash, Sized, Waiting; runtime: Over, Sum, runtime::perform_files::fn, runtime::write_locked::fn; text: Edits.apply |
| `runtime::line_scan` | 0.00 | 0 | 1 | text: LineIndex |
| `runtime::link_resolve` | 0.00 | 0 | 7 | atomic: atomic::in_place::fn; core/link_open: Opening; docs: Bases, Bases.dirs, Bases.doc, Bases.home, Bases.notes, docs::link_find::fn; text: Found, Target, text::link_ref::fn |
| `runtime::lsp_servers` | 0.00 | 0 | 18 | core/codenav: Sub; core/lsp: Key.checkout, Key.language, Looked, LspCmd, News, Run, Run.clone, Run.key, Wanted, Wanted.command, Wanted.limits, Wanted.options, Wanted.run; core/root: Sub; core/shared: Cmd, Language; lsp: Start, lsp::detect::fn; runtime: Server, Sink, Sink.clone, Sink.send, runtime::lsp_client::fn; setup: setup::config::agent_env::fn, setup::config::lsp_choice::fn |
| `runtime::music::output` | 0.00 | 0 | 3 | runtime: Control, Synth, runtime::music::fn |
| `runtime::perform_backup` | 0.00 | 0 | 14 | atomic: Locked, atomic::lock::fn; core/conflicts: Cmd, Found, News, Side, Version, Version.hash, Versions, Versions.backup, Versions.file; core/shared: BaseHash, FileOp, Refusal; core/writes: News; runtime: Context, Context.large, Context.locks, runtime::perform_settings::fn |
| `runtime::perform_docs` | 0.00 | 0 | 34 | core/chat_input: Cmd, News; core/conflicts: News.into; core/docs: Cmd, News; core/editor: Cmd, News, News.into; core/find: Cmd, News; core/jobs: Cmd, Msg; core/large: News.into; core/library: Cmd, News, News.into; core/tabs: Cmd, News.into; core/tree: Cmd, News, News.into; core/work: News.into; docs: docs::disk::fn, docs::notes::fn, docs::tree::fn; runtime: Context, Context.global_ignore, Context.large, Context.locks, Context.opener, Context.root, runtime::disk_look::fn, runtime::perform_backup::fn, runtime::perform_files::fn, runtime::perform_view::fn, runtime::range_read::fn, runtime::tab_whose::fn, runtime::tree_git::fn; text: text::clipboard::fn, text::fnv::fn, text::note_hash::fn, text::shared::fn |
| `runtime::perform_files` | 0.00 | 0 | 27 | atomic: Locked, atomic::in_place::fn, atomic::stop::fn; core/find: News; core/library: News; core/shared: AtBase.text, BaseHash, FileOp, Note, Refusal, Source, Ticket, Visible, Wrap; core/writes: Cmd, News; docs: docs::disk::fn, docs::notes::fn; runtime: Context, Context.large, Context.locks, Context.placed, Over, runtime::perform_backup::fn, runtime::tree_git_read::fn, runtime::write_locked::fn; text: Kept, Shared.clone, text::code::fn, text::markdown::fn |
| `runtime::perform_fonts` | 0.00 | 0 | 8 | core/fonts: Cmd, Font, Msg; setup: Recipes, System, setup::fonts::catalog::fn, setup::fonts::fn, setup::fonts::recipe::fn |
| `runtime::perform_forks` | 0.00 | 0 | 11 | core/codex_trust: Cmd, Question, Told; core/side_chats: Cmd, ForkEdit.blind, ForkEdit.paths, ForkEdit.tree, Told; setup: Answers, setup::codex_trust::fn, setup::fonts::recipe::fn; text: text::answers::fn, text::session_ids::fn |
| `runtime::perform_link` | 0.00 | 0 | 8 | core/link_open: Cmd, CodeLine.every, CodeLine.hashes, CodeLine.lang, CodeLine.line, LinkAsk, LinkAsk.dirs, LinkAsk.doc, LinkAsk.found, LinkAsk.notes, News, Opening; docs: Bases; runtime: Context, Context.decor, Context.opener, runtime::link_resolve::fn |
| `runtime::perform_music` | 0.00 | 0 | 4 | core/music: Cmd, Output; runtime: Control.report, Speaker |
| `runtime::perform_settings` | 0.00 | 0 | 29 | agent: LightAsk, agent::api::ask::fn, agent::api::fn; core/conflicts: News; core/link: Cmd, Find, Find.env, Find.hints, Find.kind, Find.names, News, Question; core/rekey: Cmd, KeyTarget.action, KeyTarget.pane, KeysNow, Msg; core/root: Setting; core/shared: Api, Sources, Sources.profile; core/syntax_ask: Cmd, Msg; core/tips: Cmd, Msg; keys: Pane.name; runtime: Context, Context.locks, runtime::syntax_load::fn, runtime::uncovered::fn; setup: Layered.cfg, UserConfig, UserConfig.keymap, UserConfig.keymap_in, UserConfig.tips, setup::config::file_choice::fn, setup::config::fn, setup::config::keys_write::fn, setup::config::layers::fn |
| `runtime::perform_view` | 0.00 | 0 | 13 | core/work: Cmd, Diffed, News; docs: Delta.added, Delta.is_empty, Delta.removed, docs::delta::fn; runtime: Context, Context.decor, runtime::tree_git_read::fn; text: DeltaText.label, DeltaText.new, DeltaText.old, DeltaText.rel, Diff, DiffAsk, DiffAsk.key, DiffAsk.label, DiffAsk.new, DiffAsk.old, DiffAsk.path, DiffAsk.width, Filled, Highlight, text::decor::run::fn |
| `runtime::range_read` | 0.00 | 0 | 11 | core/large: Check, Check.block, Check.first, Check.stamp, Check.sums, Cmd, Failure, News, Stamp, Stamp.file, Stamp.len; core/root: Msg; runtime: Sum, runtime::abort::fn, runtime::large_save::fn, runtime::range_scan::fn; text: Read.bytes |
| `runtime::services` | 0.00 | 0 | 32 | agent: AgentHandle, agent::fn; core/agent: Cmd; core/codenav: Cmd; core/docs: Cmd; core/find: Cmd, News, WorkerCmd; core/link: Cmd; core/lsp: LspCmd; core/music: Msg; core/root: Cmd, Msg, SafeCmd, Sub; core/shared: Event; core/sound: Cmd; core/terms_io: News, TermCmd; runtime: Copying, Copying.take, JournalWorker, Ptys, Servers, Servers.finish, Servers.send, Servers.sync, Settings, Sink, Speaker, Worker, runtime::find::fn, runtime::perform_music::fn; session: Resume, Sessions, Sessions.finish, Sessions.news, Sessions.notify, Sessions.open, Sessions.open_shell, Sessions.paste, Sessions.printed, Sessions.put, Sessions.screens, Sessions.scroll, Sessions.size, Sessions.stop_all, Sessions.tell, Sessions.text, Sessions.watch, Sessions.write; telemetry: Telemetry, Telemetry.finish_until, Telemetry.record, Telemetry.tick |
| `runtime::sink` | 0.00 | 0 | 2 | core/root: Msg |
| `runtime::syntax_watch` | 0.00 | 0 | 4 | core/syntax_ask: Msg; runtime: Sink, runtime::sources::fn, runtime::syntax_load::fn |
| `runtime::tab_whose` | 0.00 | 0 | 6 | core/shared: Ticket; core/tabs: Facts, Files, Files.checkout, Files.tabs, Nested, News; text: text::paths::fn |
| `runtime::terminal` | 0.00 | 0 | 28 | core/leaving: Msg; core/root: App, Cmd, Msg, core::app::query::fn, core::app::step::fn, core::app::sub::fn, core::app::wake::fn; core/shared: At; runtime: Executor, Exit, Hold, Input, Input.event, Input.read, Mouse, Redraw, Restore, Screen, Screen.writes, Sink, Start, Start.given_up, Start.music, Writes, Writes.on_way, Written, runtime::budget::fn, runtime::clock::fn, runtime::executor::fn, runtime::exit::fn, runtime::terminal::frame::fn, runtime::terminal::start::fn, runtime::tty::fn |
| `runtime::terminal::caret` | 0.00 | 0 | 1 | core/root: Caret, Caret.block, Caret.color |
| `runtime::terminal::effects` | 0.00 | 0 | 12 | core/attention: SafeCmd; core/copies: Cmd; core/fonts: SafeCmd; core/look: SafeCmd; core/root: Cmd, SafeCmd; core/sound: SafeCmd; runtime: Bytes, Executor, runtime::pointer::fn, runtime::terminal::sound::fn; text: text::clipboard::fn |
| `runtime::terminal::modes` | 0.00 | 0 | 4 | core/root: App, Caret, core::ui::caret::fn; runtime: runtime::terminal::caret::fn |
| `runtime::tree_git` | 0.00 | 0 | 12 | atomic: atomic::in_place::fn; core/shared: Change, ChangeKind, Made, Scan, Scan.root, Scan.want, Scanned, Scanned.against, Scanned.changes, Scanned.scan, Scanned.with_made, Want; docs: docs::tree::fn; runtime: Link, Walk, Walked; setup: setup::sync::git::fn |
| `runtime::tree_git_base` | 0.00 | 0 | 6 | core/base_pick: Answer, Cmd, Found, Msg; setup: setup::sync::git::fn; text: text::git_ref::fn |
| `session::stops` | 0.00 | 0 | 1 | session: session::teller::fn |
| `setup::codex_trust` | 0.00 | 0 | 3 | atomic: atomic::update::fn; text: text::answers::fn, text::codex_hooks::fn |
| `setup::config::agent_env` | 0.00 | 0 | 7 | core/shared: AgentEnv; repo: Limits, repo::fn; setup: UserConfig, UserConfig.profile_dirs, UserConfig.profiles, UserConfig.system_ca, setup::config::envrc::fn, setup::config::layers::fn, setup::config::trust::fn |
| `setup::config::change` | 0.00 | 0 | 6 | atomic: atomic::lock::fn, atomic::update::fn; setup: Recipes, UserConfig, setup::config::fn, setup::config::repo_file::fn |
| `setup::config::consent_ask` | 0.00 | 0 | 11 | core/shared: RepoFile, RepoFile.allowed, RepoFile.home, RepoFile.root; setup: Answer, Origin, Owner, Owner.config, Owner.locks, Owner.user, Raw.all, Raw.at, Terminal, Terminal.input, Terminal.out, setup::config::consent_save::fn, setup::config::parts::fn, setup::config::read::fn, setup::config::repo_file::fn, setup::config::settings_read::fn |
| `setup::config::file_choice` | 0.00 | 0 | 8 | core/shared: Sources, Sources.profile; setup: Layered.cfg, Layered.from_repo, Layered.repo, Raw.all, UserConfig, UserConfig.highlight, setup::config::layers::fn, setup::config::read::fn, setup::config::repo_file::fn, setup::config::settings_read::fn |
| `setup::config::keys_write` | 0.00 | 0 | 7 | keys: KeySeq, KeySpec, Pane; setup: UserConfig, UserConfig.keys, setup::config::change::fn, setup::config::paths::fn, setup::config::settings_read::fn |
| `setup::config::lsp_choice` | 0.00 | 0 | 5 | core/shared: Choice, Entry, Entry.off, Entry.on, Language, Listed.choice, Listed.through, core::shared::lsp::choice::fn |
| `setup::config::lsp_write` | 0.00 | 0 | 11 | core/shared: Entry, Entry.off, Entry.on, Sources; setup: Layered.cfg, Layered.off, Raw.all, Raw.torn, UserConfig, UserConfig.lsp, setup::config::change::fn, setup::config::file_choice::fn, setup::config::layers::fn, setup::config::lsp_choice::fn, setup::config::read::fn, setup::config::settings_read::fn |
| `setup::config::notes` | 0.00 | 0 | 3 | core/shared: NotesRepo, NotesRepo.serialize; setup: Location, setup::sync::fn |
| `setup::config::paths` | 0.00 | 0 | 3 | atomic: atomic::lock::fn; setup: UserConfig, setup::config::fn |
| `setup::config::profile` | 0.00 | 0 | 3 | core/shared: Profile, Profile.dir, Profile.entry, Profile.package, Profile.version; setup: Source, setup::config::paths::fn |
| `setup::config::trust_ask` | 0.00 | 0 | 5 | setup: Owner, Owner.config, Owner.home, Owner.locks, Owner.user, Terminal, Terminal.input, Terminal.out, setup::config::paths::fn, setup::config::settings_read::fn, setup::config::trust_save::fn |
| `setup::doctor::agent_checks` | 0.00 | 0 | 10 | core/shared: AgentEnv.untrusted, Cmd, Event; keys: Pane; setup: Out, Paths, Paths.env, Paths.root, Source, setup::config::agent_env::fn, setup::doctor::checks::fn, setup::doctor::fn |
| `setup::doctor::claude_task` | 0.00 | 0 | 7 | core/shared: AgentEnv.untrusted, Cmd, Event; setup: Out, Paths, Paths.agents_off, Paths.env, Paths.root, UserConfig, setup::doctor::fn |
| `setup::doctor::config_checks` | 0.00 | 0 | 4 | setup: Out, Source, UserConfig, UserConfig.profiles, setup::doctor::fn |
| `setup::doctor::consolidate` | 0.00 | 0 | 10 | setup: Location, Out, Paths, Paths.root, State, setup::doctor::claude_task::fn, setup::doctor::fix::fn, setup::doctor::fn, setup::doctor::notes::fn, setup::sync::fn, setup::sync::git::fn |
| `setup::doctor::lsp_place` | 0.00 | 0 | 4 | core/shared: AgentEnv.sources, AgentEnv.untrusted, Language; lsp: lsp::detect::fn; setup: Paths, Paths.env, Paths.locks, Paths.root |
| `setup::doctor::notes` | 0.00 | 0 | 13 | setup: Out, Paths, Paths.repo_notes, Paths.root, State, State.label, SyncLock, UserConfig, setup::doctor::claude_task::fn, setup::doctor::consolidate::fn, setup::doctor::fix::fn, setup::doctor::fn, setup::sync::fn, setup::sync::git::fn, setup::sync::lock::fn, setup::sync::stage::fn |
| `setup::doctor::off` | 0.00 | 0 | 6 | core/shared: AgentEnv.agents_error, AgentEnv.off, AgentEnv.profile; setup: Answers, Out, Paths, Paths.agents_off, Paths.env, Terminal; text: text::answers::fn |
| `setup::doctor::release` | 0.00 | 0 | 3 | core/version: core::version::fn; setup: Build, Out |
| `setup::doctor::settings` | 0.00 | 0 | 4 | setup: Out, Paths, Paths.locks, Paths.settings, UserConfig, UserConfig.agent, UserConfig.notes, setup::doctor::setup::fn |
| `setup::doctor::setup` | 0.00 | 0 | 15 | core/shared: AgentEnv.clone, AgentEnv.sources, AgentEnv.vars; repo: repo::fn; setup: Out, Out.color, Paths, Paths.env, Paths.locks, Paths.repo_notes, Paths.root, Paths.settings, Place, UserConfig, UserConfig.agent, UserConfig.copy, UserConfig.notes_repo, UserConfig.system_ca, setup::config::agent_env::fn, setup::doctor::checks::fn, setup::doctor::fn, setup::doctor::fonts::fn, setup::doctor::notes::fn, setup::doctor::project::fn, setup::doctor::settings::fn, setup::sync::fn, setup::sync::git::fn |
| `setup::doctor::upgrade` | 0.00 | 0 | 6 | setup: Build, Out, setup::doctor::fn, setup::doctor::release::fn, setup::doctor::version::fn, setup::exe::fn |
| `setup::doctor::version` | 0.00 | 0 | 1 | repo: repo::fn |
| `setup::fonts::catalog` | 0.00 | 0 | 4 | setup: Font, Origin, Part, setup::fonts::catalog_more::fn |
| `setup::fonts::catalog_more` | 0.00 | 0 | 2 | setup: Origin, Part |
| `setup::logs` | 0.00 | 0 | 2 | text: Loglets, text::zendo_dir::fn |
| `setup::state` | 0.00 | 0 | 2 | core/shared: State; text: text::zendo_dir::fn |
| `setup::sync::conflict` | 0.00 | 0 | 2 | setup: Stage, State |
| `setup::sync::killed` | 0.00 | 0 | 1 | atomic: atomic::fn |
| `setup::sync::mirror` | 0.00 | 0 | 2 | atomic: atomic::in_place::fn, atomic::lock::fn |
| `setup::sync::pull` | 0.00 | 0 | 4 | setup: Stage, State, setup::sync::git::fn, setup::sync::killed::fn |
| `tea_demo::core::app::keys` | 0.00 | 0 | 13 | tea_demo: Action, Choice, Cmd, Keymap.action, Keymap.hint, Layout, Model, Model.keymap, Model.overlays, Msg, Overlay, Panel, tea_demo::core::app::fn, tea_demo::core::app::layout::fn |
| `tea_demo::core::app::links` | 0.00 | 0 | 17 | tea_demo: Choice, Cmd, ConflictDialog, Disk, Layout.field, Model, Model.board, Model.overlays, Model.size, Model.status, Model.store, Msg, Notice, Out, Overlay, Saved, tea_demo::core::app::layout::fn |
| `tea_demo::core::app::view` | 0.00 | 0 | 19 | tea_demo: Action, Board.is_seeding, Board.seed, Labels, Layer, Layout, Line, Model, Model.backup, Model.board, Model.overlays, Model.size, Model.status, Model.store, Msg, Overlay, Panel, SaveState, State, Store.is_saving, Store.state, Ui, tea_demo::core::app::keys::fn, tea_demo::core::app::layout::fn, tea_demo::core::board::view::fn, tea_demo::core::conflict_dialog::view::fn, tea_demo::core::status_bar::view::fn |
| `tea_demo::core::board::tile::view` | 0.00 | 0 | 6 | tea_demo: Hue.0, Msg, Tile, Tile.area, Tile.hue, Tile.id, TileId.0, Ui, Ui.buffer, tea_demo::core::board::tile::fn |
| `tea_demo::core::board::view` | 0.00 | 0 | 6 | tea_demo: Areas, Areas.button, Areas.field, Board, Msg, Ui, Ui.buffer, tea_demo::core::board::layout::fn, tea_demo::core::board::tile::view::fn |
| `tea_demo::core::store::update` | 0.00 | 0 | 2 | tea_demo: Cmd, Out |
| `tea_demo::runtime::hit_map` | 0.00 | 0 | 2 | tea_demo: Hit, Msg |
| `tea_demo::runtime::input` | 0.00 | 0 | 2 | tea_demo: Event, Input |
| `tea_demo::runtime::keys` | 0.00 | 0 | 5 | tea_demo: Action, Binding, Chord, Keymap, Panel |
| `text::clipboard` | 0.00 | 0 | 1 | setup: setup::config::paths::fn |
| `text::code` | 0.00 | 0 | 8 | text: Hue, Ink, Kind, Rendered, Rendered.code, Rendered.lines, Rendered.rows, Rendered.starts, Rendered.words, Row, Tone, text::editor::fn, text::highlight::fn |
| `text::code::themed` | 0.00 | 0 | 3 | core/root: Theme; text: Rendered, Rendered.themed, text::code::fn |
| `text::decor::comments` | 0.00 | 0 | 1 | text: Kind |
| `text::decor::last` | 0.00 | 0 | 1 | core/root: core::ui::memo::fn |
| `text::decor::paint` | 0.00 | 0 | 6 | text: Decor, Kept, Kind, Mark, Row, text::editor::fn |
| `text::decor::run` | 0.00 | 0 | 6 | text: Ask, Ask.doc, Ask.hashes, Ask.want, Decor, Filled, text::decor::fill::fn |
| `text::edit` | 0.00 | 0 | 2 | text: DateKey, Editor, Editor.date |
| `text::editor::history` | 0.00 | 0 | 5 | text: Known, Loglet, Mark, Op, Shared |
| `text::editor::wrap` | 0.00 | 0 | 1 | text: text::markdown::table_line::fn |
| `text::find_member` | 0.00 | 0 | 3 | core/shared: FindRules, Verdict; text: CodeKinds |
| `text::markdown::code` | 0.00 | 0 | 11 | text: Fence, Kind, Logical, Mark, Parse, Parse.doc, Rendered, Row, text::code::fn, text::highlight::fn, text::markdown::doc_comment::fn, text::markdown::fence::fn |
| `text::markdown::doc_comment` | 0.00 | 0 | 16 | text: Fence, Hue, Ink, Logical, Mark, Md, Parse, Parse.doc, Rendered, Rendered.code, Rendered.lines, Rendered.rows, Rendered.starts, Renderer, Renderer.code_rows, Renderer.out, Row, Row.fill, text::ink::fn, text::markdown::blocks::fn, text::markdown::code::fn, text::markdown::doc_comment::md::fn, text::markdown::fence::fn, text::markdown::logicals::fn |
| `text::markdown::kept::lines` | 0.00 | 0 | 1 | text: Mark |
| `text::markdown::kept::live` | 0.00 | 0 | 2 | text: Rendered, Rendered.lines, Row |
| `text::markdown::kept::tags` | 0.00 | 0 | 2 | text: Mark, text::note_names::fn |
| `text::markdown::kept::walk` | 0.00 | 0 | 4 | text: Block, BlockTags, Mark, Parse |
| `text::markdown::kept::words` | 0.00 | 0 | 2 | text: Parse |
| `text::markdown::renderer` | 0.00 | 0 | 3 | text: Hue, Ink, Mark |
| `text::markdown::starts` | 0.00 | 0 | 6 | text: Mark, Renderer, Renderer.code_rows, Renderer.front_rows, Renderer.out, Renderer.width, ToSource, text::align::fn, text::editor::fn, text::markdown::fn |
| `text::markdown::table_dash` | 0.00 | 0 | 8 | text: Cell, Finder, Model, Part, Source, text::markdown::blocks::fn, text::markdown::fence::fn, text::markdown::table_find::fn |
| `text::markdown::table_line` | 0.00 | 0 | 4 | text: Finder, Part, text::markdown::fence::fn, text::markdown::table_dash::fn |
| `text::markdown::themed` | 0.00 | 0 | 8 | core/root: Theme, core::ui::ink::fn; text: Mark, Parse, Rendered, Rendered.themed, text::markdown::fn, text::markdown::split::fn, text::markdown::wrap::fn |
| `text::note_hash` | 0.00 | 0 | 1 | text: text::fnv::fn |
| `text::session_ids` | 0.00 | 0 | 1 | core/shared: core::shared::fn |
| `text::terminal` | 0.00 | 0 | 1 | core/shared: core::shared::fn |
| `text::windows::look` | 0.00 | 0 | 1 | text: Kind |
| `core::agent` | 0.02 | 2 | 94 | core/agent: Cmd, Heard, Out, Start, Start.at, Start.env, Start.name_model, Start.naming_off, Start.programs, Start.root, Start.shell_env, To, core::agent::event::fn, core::agent::lift::fn, core::agent::out::fn, core::agent::view::fn; core/board_link: BoardLink, BoardLink.holds, BoardLink.opened, BoardLink.watch, BoardWatch, Msg, Out, Session, core::board_link::fn; core/chat_input: ChatPane, ChatPane.at_open, ChatPane.chip_file, ChatPane.chip_files, ChatPane.chip_labels, ChatPane.chip_text, ChatPane.chip_window, ChatPane.chip_window_lines, ChatPane.chip_window_open, ChatPane.chip_window_rows, ChatPane.chip_window_scroll, ChatPane.context_about, ChatPane.date_open, ChatPane.doc_selected, ChatPane.due_at, ChatPane.history_entry, ChatPane.in_code, ChatPane.input_blank, ChatPane.input_cursor, ChatPane.input_empty, ChatPane.input_rows, ChatPane.input_selected, ChatPane.input_selection, ChatPane.input_text, ChatPane.input_view, ChatPane.pick_rows, ChatPane.picks, ChatPane.sends_image, ChatPane.slash_commands, ChatPane.slash_open, ChatPane.tools_cursor, EditMsg, Msg, News; core/hold: Hold, Msg, Out, core::hold::fn; core/images: ImageNames, Msg, Out, core::images::fn; core/jobs: Jobs, Jobs.has_no_job, Jobs.recap_at, Jobs.takes_job, Jobs.writes_recap_of, Msg, Out; core/link: AgentLink, AgentLink.api_pending, AgentLink.api_ready, AgentLink.asks, AgentLink.asks_title, AgentLink.cannot_fork, AgentLink.down, AgentLink.name, AgentLink.naming_off, AgentLink.ready, AgentLink.running, AgentLink.starting, AgentLink.takes_images, AgentLink.waits_since, Cmd, Msg, Need, News, Out, Question; core/names: Msg, Names; core/root: ChatView, Msg; core/shared: Ask, At, At.instant, Attachment, ChipHead, Choice, Cmd, Event, InputView, Kind, Pick, Picks, SavedChip, SessionInfo, State, ToolInfo.error, ToolInfo.place, ToolUse, core::shared::fn; core/side_chats: Msg, Out, Permission, SideChats, Told, core::side_chats::fn, core::side_chats::names::fn; core/terms_io: Msg, News, Terminals, Terminals.born, Terminals.busy, Terminals.draw, Terminals.free_terminal, Terminals.full_screen, Terminals.pane_slot, Terminals.pid, Terminals.quit_waits, Terminals.result_text, Terminals.results, Terminals.running, Terminals.running_fork, Terminals.shown, Terminals.slot_of_fork, Terminals.state, Terminals.text, Terminals.zendo_id, core::terms_io::fn; core/titles: Msg, Titles; core/transcript: Msg, Out, Threads, Threads.any_busy, core::transcript::fn, core::transcript::thread::fn |
| `text::markdown::kept` | 0.02 | 1 | 47 | core/root: core::ui::memo::fn; text: Annotation, Annotation.line, BlockState, BlockTags, BlockView, Change, Change.held, Change.new_end, Change.old_end, Chunks, Chunks.hashes, Docs, Docs.lines, Docs.of, Docs.on, Docs.span, Docs.version, Light, Light.aligned, Light.at, Light.fenced, Lines, Lines.len, Live, Mark, Notes, Notes.all, Notes.changed, Notes.of, Notes.on, Notes.put, Notes.rows, Offsets, Offsets.add_rows, Offsets.extend, Offsets.get, Offsets.last, Offsets.len, Offsets.range, Offsets.search, Offsets.shift_from, Offsets.splice, Offsets.truncate, Old, Old.line, Old.next, Old.tags, Parse, Parse.clone, Parse.front, Parse.is_code, Parse.is_doc, Parse.light, Pass, Pass.count, Pass.counted, Pass.dirty, Pass.kept, Pass.owned, Pass.remade, Pass.resized, Pass.shift, Pass.since, Pass.skim, Pass.skim_row, Pass.stale, Pass.tail, Pass.walked, Pass.window, Pass.wrapped, Place, Place.at, Place.fenced, Place.next, Remade, Remade.from, Remade.number, Remade.to, Row, Run, Run.first, Run.len, Since, Spare, Spare.put, Spare.take, Spare.trim, Spared, Spliced, Splits, Stop, Walk, Walk.at, Walk.fenced, Walk.from, Walk.line, Walk.rows, text::code::fn, text::decor::fn, text::markdown::change::fn, text::markdown::fence::fn, text::markdown::fn, text::markdown::kept::code::fn, text::markdown::kept::docs::fn, text::markdown::kept::offsets::fn, text::markdown::spare::fn, text::markdown::split::fn, text::note_names::fn |
| `core::app::wake` | 0.02 | 1 | 45 | core/agent: Agent.agent_starts, Agent.answers, Agent.drafts_due_at, Agent.hold, Agent.slot_state, Agent.threads, Agent.view, Msg; core/chat_input: Msg; core/docs: Docs.edit_dirty, Docs.idle, Docs.last_edit, Docs.library_view, Docs.tree_view, Docs.writing; core/hold: core::hold::fn; core/leaving: Leaving.runs; core/library: View.opening, View.rewrap_at; core/pointer: Msg; core/root: App, App.agent, App.docs, App.held, App.leaving, App.now, App.overlays, App.quit, App.sound, App.status, App.wakes, Ask, ChatView.follow_at, ChatView.rows, Commands, Held.until, Msg, Overlay, Overlays.has, Told, core::app::cli::fn, core::app::code_nav::hover::fn, core::app::code_nav::occurrences::fn, core::app::events::fn, core::app::files::fn, core::app::files::news::fn, core::app::fit::chat::fn, core::app::held::fn, core::app::info::fn, core::app::lsp::fn, core::app::pointer::fn, core::app::syntax_question::fn, core::app::tree::fn, core::app::version::fn, core::app::work::names::fn, core::app::work::recap::fn, core::app::worktree::fn, core::app::write_large::fn; core/shared: At.instant, State, core::shared::session::fn; core/sound: Sound.blinking; core/status: Msg, Status.ends_at; core/transcript: Threads.get, core::transcript::lay::after::fn; core/tree: View.hint_until |
| `core::chat_input::composer` | 0.03 | 1 | 39 | core/chat_input: AtKey, AtPick, ChipMove, ChipView, EditMsg, EditOut, Msg, Out, Slash, Slash.commands, Slash.hits, Slash.open, Slash.sel, Tools, core::chat_input::composer::at::fn, core::chat_input::composer::chip_view::fn, core::chat_input::composer::chips::fn, core::chat_input::composer::draft::fn, core::chat_input::composer::slash::fn; core/shared: At, Attachment, Chip, Chip.attach, Chip.context, Chip.label, Command, DraftChip, DraftChip.file, DraftChip.image, InputDraft, InputDraft.about, InputDraft.chips, InputDraft.context, InputDraft.default, InputDraft.text, InputView, Latest, Latest.cancel, Latest.resolve, Latest.start, Opened, Question, SavedChip, Sent, Sent.chips, Sent.text, Ticket, core::shared::chip_text::fn, core::shared::fn, core::shared::rank::fn; text: Editor, Editor.backspace, Editor.clear_text, Editor.clone, Editor.col, Editor.commit, Editor.cursor_visual, Editor.date, Editor.delete, Editor.delete_selection_or, Editor.dirty, Editor.enter, Editor.in_fence, Editor.is_empty, Editor.left, Editor.lines, Editor.move_to_end, Editor.on_edge, Editor.opens_fence, Editor.right, Editor.row, Editor.segments, Editor.select_with, Editor.selected_text, Editor.selection, Editor.slashes_to_date, Editor.take, Editor.text, Editor.type_over, Editor.type_str, Editor.vertical, text::edit::fn |
| `core::app::steps` | 0.03 | 1 | 38 | core/agent: Agent.full_screen, Agent.threads, Agent.view, Msg; core/chat_input: Msg; core/docs: Docs.library_view, Docs.writing; core/library: View.current, View.opening; core/root: App, App.agent, App.cfg, App.docs, App.focus, App.overlays, App.state, App.step_read, ChatView.rows, ChatView.transcript, Cmd, Commands, Config.root, Msg, Overlay, Overlays.bottom_up, Refreeze, Shown.text, StepMsg, StepOut, Task, Transcript.cursor, Transcript.selecting, Transcript.step_at, Why, core::app::chat::inputs::fn, core::app::events::fn, core::app::files::fn, core::app::info::fn, core::app::overlays::fn; core/shared: Focus, Item, Place, Source, State.session, State.tree_view, StepOutput, Ticket, ToolUse, core::shared::fn; core/side: Side; core/transcript: Msg, Threads.get |
| `core::find` | 0.03 | 1 | 36 | core/find: Cmd, FindMode, FindMode.step_in, Library, Match, Msg, News, Out, PathMatch, Preview, Ranked, Ranked.lower, Ranked.paths, Ranked.text, Row, Searched, Searched.ask, Searched.blank, Symbols, Tab, TextMatch, View, WorkerCmd, core::find::query::fn; core/shared: Ask, DirAsk, FindRules, FindRules.included, FindRules.order, FindRules.page, Hit, Latest, Latest.resolve, Latest.start, Latest.value, Note, Order, Order.name, Order.other, Out, Snippet, Sources, Symbol; text: CodeKinds, CodeKinds.is_code, Field, Field.key, Field.paste, Field.set, Field.starts_with, Field.strip_prefix, Field.trim, Kept, text::find_member::fn |
| `core::app::note_tabs` | 0.03 | 1 | 35 | core/agent: Agent.full_screen; core/docs: Docs.all_tabs, Docs.body_of, Docs.float_open, Docs.follows, Docs.is_there, Docs.library_view, Docs.read_place, Docs.shows, Docs.tabs, Docs.writer, Docs.writing, Msg, Out; core/editor: Pass, Seen.float, Writer.seen; core/library: View.current, View.notes_dir, View.opening, View.peek; core/look: Look.open; core/root: App, App.agent, App.cfg, App.docs, App.focus, App.look, App.now, App.state, Cmd, Commands, Config.root, Pointed, Target, Why, core::app::cmd::fn, core::app::docs_calls::fn, core::app::files::fn, core::app::files_apply::fn, core::app::find::fn, core::app::info::fn, core::app::jumps::fn, core::app::version::fn; core/shared: Focus, LastDoc, Place, Source, State, State.session, State.session_docs, State.session_tabs; core/tabs: Msg, Out, SessionMsg, Tabs, Tabs.active, View, View.active, View.paths |
| `main::run` | 0.03 | 1 | 35 | atomic: atomic::lock::fn; core/root: Config; core/shared: AgentEnv, AgentEnv.off, AgentEnv.problems, AgentEnv.untrusted, NotesRepo, Settings; keys: keys::fn; main: Args, Args.action, Args.agent, Args.fix, Args.fonts, Args.live, Args.notes_repo, Args.offline, Args.profile, Args.sub, Args.with_agent, main::args::fn; repo: Limits, repo::fn; runtime: runtime::syntax_load::fn; setup: Answers, Command, DoctorFlags, Layered.cfg, Owner, Paths, Syncer, Terminal, UserConfig, UserConfig.highlight, setup::config::agent_env::fn, setup::config::fn, setup::config::layers::fn, setup::config::move_old::fn, setup::config::notes::fn, setup::config::paths::fn, setup::config::settings_read::fn, setup::config::trust::fn, setup::doctor::off::fn, setup::sync::fn |
| `runtime::executor` | 0.03 | 1 | 35 | atomic: atomic::stop::fn; core/agent: Cmd, Msg; core/docs: Cmd; core/library: Cmd; core/link: Cmd; core/root: Cmd, Msg, SafeCmd, Sub; core/shared: Event; core/tree: Cmd; core/writes: Cmd; runtime: Aborts, Aborts.abort, Aborts.clone, Aborts.keep, AgentGate, Budget, Context, Context.decor, Lane, Lane.close, Lane.push, Lane.queued_writes, Minutes, Owned, Release, Services, Sink, Sources, Writer, Writer.expect, Writer.push, Writer.settle, runtime::abort::fn, runtime::digest::fn, runtime::executor::stop::fn, runtime::perform::fn, runtime::writer::fn; telemetry: Telemetry; text: Decor, Highlight |
| `core::app::tree` | 0.03 | 1 | 32 | core/docs: Docs.in_root, Docs.tree_view, FieldAt, Msg, Out; core/root: App, App.cfg, App.docs, App.focus, App.keys, App.now, App.state, Commands, Config.root, Sub, core::app::base_pick::fn, core::app::chat::fn, core::app::cmd::fn, core::app::count::fn, core::app::field_keys::fn, core::app::files::fn, core::app::files_apply::fn, core::app::float::fn, core::app::info::fn, core::app::jumps::fn, core::app::library::fn, core::app::modes::fn, core::app::work::fn, core::app::worktree::fn; core/shared: At.instant, Focus, State.tree, State.tree_all, State.tree_view, View; core/tree: Msg, Out, View.changes_shown, View.stale, View.watched; keys: Keymap.get, Pane |
| `core::docs::msg` | 0.03 | 1 | 32 | core/conflicts: Msg, News; core/docs: EditorPlain.into_msg, FieldAt, FieldMsg, FindPlain.into_msg, Follow, LibraryPlain.into_msg, PlainMsg, TreePlain.into_msg, WorkPlain.into_msg; core/editor: Msg, News; core/find: Msg, News; core/large: Msg, News; core/library: Msg, News; core/logs: Msg; core/tabs: Msg, News; core/tree: Msg, News; core/work: Msg, News; core/writes: Msg, News; text: Shared |
| `core::ui::write` | 0.03 | 1 | 32 | core/agent: Agent.view; core/docs: Docs.writer; core/editor: Pass, Screen.scroll, Seen.editor, Seen.file, Seen.float, Seen.path, Seen.say, Writer.seen, Writer.view; core/root: App, ChatView.shown, Frame, Frame.over_limit, Frame.pass, Frame.regions, Frame.text_width, Frame.word_count, Frame.word_limit, RowSpan, Theme, Theme.acc2, Theme.bg, Theme.fg, Theme.on_float, WriteRows, WriteRows.body, WriteRows.cursor_span, WriteRows.first, WriteRows.line0, WriteRows.line_rows, WriteRows.over_limit, WriteRows.spans, WriteRows.total, WriteRows.word_count, core::app::code_nav::occurrences::fn, core::app::fn, core::app::info::fn, core::app::query::fn, core::app::spec::fn, core::ui::code_pane::fn, core::ui::float::fn, core::ui::layout::fn, core::ui::memo::fn, core::ui::paint::fn, core::ui::read::fn, core::ui::read_marks::fn, core::ui::review::fn, core::ui::write::write_shown::fn; core/shared: Focus; text: Decor, Editor.col, Editor.lines, Editor.row, Editor.selection, Editor.version, Region |
| `core::docs::loads` | 0.04 | 1 | 28 | core/conflicts: Msg; core/docs: Cmd, Docs, Docs.library, Docs.load_before, Docs.moving, Docs.writer, Docs.writes, Moves.from, Moves.held_over, Moves.hold, Moves.last_name, Moves.sent_source, Moves.source_of, Moves.to, Msg, Out, core::docs::backups::fn; core/editor: Msg, core::editor::step::fn; core/library: Asked, Cmd, Library.open_note, Library.shared_body_of, Library.waiting_load, Msg, Out; core/root: Task; core/shared: At, Note, Ticket; core/writes: Msg, News, Out, Writes.new_again, Writes.unsaved; text: Shared |
| `core::app::code_nav::comments` | 0.04 | 1 | 27 | core/codenav: CodeNav.ready, CodeNav.serves, Msg; core/docs: Docs.library_view, Docs.read_scroll, Docs.writer, Msg; core/editor: Column.get, Comments, Geometry.code, Geometry.note, Geometry.rows, Geometry.text, Mode, Msg, Pass, Writer.document, Writer.float, Writer.held, Writer.mode; core/library: View.current, View.opening, View.peek; core/root: App, App.codenav, App.docs, Commands, ScreenLayout.main, ScreenLayout.note_area, core::app::codenav::fn, core::app::cursor_map::fn, core::app::files_apply::fn, core::app::fit::fn, core::app::info::fn, core::app::read::large::fn, core::ui::read_plan::fn, core::ui::screen::fn; text: text::code::fn, text::link_ref::fn, text::select::fn |
| `core::ui::layers` | 0.04 | 1 | 26 | core/docs: Docs.writer; core/editor: Pass, Seen.float, Writer.seen; core/root: App, Body, Overlay, Overlays.bottom_up, Overlays.over, Rows, core::app::info::fn, core::app::query::fn, core::app::syntax_question::fn, core::app::undo::fn, core::ui::base_pick::fn, core::ui::chip_view::fn, core::ui::codex_trust::fn, core::ui::conflict::fn, core::ui::find::fn, core::ui::overlay_keys::fn, core::ui::overlays::fn, core::ui::rekey::fn, core::ui::tips::fn, core::ui::watch_limit::fn; core/shared: Focus |
| `setup::doctor::checks` | 0.04 | 1 | 26 | core/shared: AgentEnv.off, AgentEnv.vars, Structure; docs: docs::structure::fn; lsp: System; repo: repo::fn; runtime: runtime::music::fn, runtime::syntax_load::fn; setup: Change, Fix, Out, Out.failed, Paths, Paths.agents_off, Paths.answers, Paths.env, Paths.locks, Paths.notes_dir, Paths.root, Place, Problem, UserConfig, UserConfig.highlight, UserConfig.keymap, UserConfig.keys, UserConfig.music, setup::doctor::agent_checks::fn, setup::doctor::codex_hooks::fn, setup::doctor::config_checks::fn, setup::doctor::fix::fn, setup::doctor::fn, setup::doctor::fonts::fn, setup::doctor::lsp::fn, setup::doctor::notes::fn, setup::doctor::off::fn, setup::doctor::project::fn, setup::doctor::setup::fn |
| `core::app::new` | 0.04 | 2 | 51 | core/agent: Agent, Msg, Start; core/codex_trust: CodexTrust; core/docs: Docs; core/help: KeyHelp; core/jobs: Msg; core/key_seq: KeySeq; core/leaving: Msg; core/look: Look, Msg; core/recaps: Msg; core/rekey: Msg; core/root: App, App.cfg, Cmd, Commands, Config, Config.agent, Config.agent_env, Config.notes_dir, Config.programs, Config.root, Config.user_config, core::app::chat::fn, core::app::cli::codex_hooks::fn, core::app::events::fn, core::app::files::fn, core::app::find::fn, core::app::leaving::fn, core::app::lsp::fn, core::app::modes::fn, core::app::rekey::fn, core::app::step::fn, core::app::syntax_question::fn, core::app::terminal::fn, core::ui::fn, core::ui::theme::fn; core/shared: AgentEnv.agents_error, AgentEnv.off, AgentEnv.shell_vars, AgentEnv.trusted, AgentEnv.vars, Api, At, At.instant, Programs.clone, Settings, Settings.auto_recap, Settings.hint_models, Settings.keymap, Settings.keymap_file, Settings.music, Settings.name_models, Settings.sound, Settings.width, State, core::shared::codex_home::fn, core::shared::profile::fn, core::shared::settings::fn; core/sound: Sound; core/tips: Tips; core/version: Update; responsiveness: Responsiveness; text: DateFormat, Loglets, text::answers::fn |
| `core::app::chat_view` | 0.04 | 1 | 25 | core/root: Asked, Asked.moves, Asked.places, Asked.then, Follow, Freeze, Freeze.again, Freeze.holds, Freeze.key, Freeze.moved, Freeze.peek, Freeze.refreeze, Freeze.rows, Freeze.take, Kept, Live, Live.after, Live.at, Live.names, Msg, Out, Places, Refreeze, Round, Shown, Shown.is_empty, Shown.len, Shown.place_of, Shown.row_of, Then, Transcript, Transcript.cursor, Transcript.drag_to, Transcript.enter_at, Transcript.focus, Transcript.go_to_end, Transcript.go_to_last_text, Transcript.key, Transcript.move_rows, Transcript.on, Transcript.place, Transcript.places, Transcript.put, Transcript.selection, Transcript.set_free, Transcript.show_rows, Transcript.unselect, core::app::chat_view::follow::fn; core/shared: At; core/transcript: RowPlace, Threads, Threads.get, core::transcript::laid::follow::fn; text: Row, text::select::fn |
| `core::ui::write::write_shown` | 0.04 | 1 | 25 | core/docs: Docs.writer; core/editor: Pass, Screen.scroll, Seen.editor, Seen.file, Seen.float, Seen.path, Seen.written_document, Writer.seen, Writer.view; core/root: App, RowSpan, Theme, Theme.dim, Window, Window.body, Window.first, Window.line0, Window.line_rows, Window.over_limit, Window.starts, Window.total, Window.words, WindowOf, core::app::info::fn, core::app::query::fn, core::app::write_rows::fn, core::ui::float::fn, core::ui::read::fn, core::ui::write::fn, core::ui::write::write_window::fn; text: Decor, Editor.lines, Editor.row, Row, text::editor::fn |
| `core::app::say` | 0.04 | 1 | 24 | core/agent: Msg; core/chat_input: Msg; core/docs: Docs.edit_cursor, Docs.edit_lines, Docs.edit_selected_text, Docs.edit_selection, Docs.float_open, Docs.read_cursor, Docs.writing, Msg; core/editor: Geometry.code, Geometry.note, Geometry.rows, Geometry.text, Msg, Pass, Say; core/root: App, App.docs, App.focus, Commands, core::app::chat::fn, core::app::chat::inputs::fn, core::app::cursor_map::fn, core::app::events::fn, core::app::files_apply::fn, core::app::fit::fn, core::app::info::fn, core::app::selection::fn, core::app::side_info::fn, core::ui::read_plan::fn; core/shared: Focus; text: text::code::fn |
| `core::ui::read_plan` | 0.04 | 1 | 24 | core/docs: Docs.library_view, Docs.writer; core/editor: Geometry, Pass, Screen.scroll, Seen.document, Seen.held, Seen.held_hash, Writer.seen, Writer.view; core/library: View.peek; core/root: App, ReadOf, ReadShown, core::app::fn, core::app::info::fn, core::app::query::fn, core::ui::code_pane::fn, core::ui::layout::fn, core::ui::memo::fn, core::ui::read::fn, core::ui::read_head::fn, core::ui::read_window::fn; core/shared: Facts, Facts.body, Facts.path, Facts.title; text: Decor, Editor |
| `core::ui::tree` | 0.04 | 1 | 24 | core/agent: Agent.writes_recap_of; core/docs: Docs.library_view, Docs.tree_view; core/library: View.marked; core/root: App, App.keys, FilterOf, Frame, Frame.tree_fold, Frame.tree_moves, Frame.tree_rows, HeadNames, RowsOf, Theme, Theme.dim, Theme.fg, Theme.line, Theme.panel, Theme.sel, core::app::info::fn, core::app::query::fn, core::ui::field::fn, core::ui::tree_head::fn, core::ui::tree_rows::fn, core::ui::tree_strip::fn; core/shared: Focus, Names.agent, Row, State.files, State.session, View; core/tree: View, View.about, View.base, View.changes, View.changes_dir, View.changes_shown, View.current, View.deleted, View.error, View.extensions, View.files, View.filter, View.label, View.main_checkout, View.project, View.regex, View.rows, View.rules, View.scanning, View.scroll, View.sel, View.view, View.walking, View.worktree, View.worktree_view; keys: Keymap.first, Keymap.hint, Keymap.key, Pane |
| `runtime::perform` | 0.04 | 2 | 47 | core/agent: Cmd, Msg; core/agent_log: Cmd, Msg; core/background: Cmd, Msg; core/chat_input: News.into; core/codenav: Cmd; core/codex_trust: Msg; core/copies: Msg; core/fonts: Msg; core/jobs: Msg.into; core/leaving: Cmd, Msg; core/look: Cmd; core/root: Cmd, Msg, Own, PasteInto, SafeCmd, Saved; core/shared: FileOp, LogFailure, OwnText.made, Refusal; core/side_chats: Told.into; procs: procs::fn; runtime: Placed, runtime::lsp_servers::fn, runtime::perform_backup::fn, runtime::perform_docs::fn, runtime::perform_files::fn, runtime::perform_fonts::fn, runtime::perform_forks::fn, runtime::perform_link::fn, runtime::perform_settings::fn, runtime::perform_view::fn, runtime::tree_git_base::fn; setup: setup::logs::fn, setup::state::fn; text: Decor, text::clipboard::fn, text::windows::fn, text::zendo_dir::fn |
| `core::large::registry` | 0.05 | 1 | 21 | core/large: Large, News, Out, Saved, View, Writing, core::large::draw::fn, core::large::editing::fn, core::large::steps::fn; core/shared: Draw, Move, Row, Step, Waiting.clone; text: Shape, text::windows::fn |
| `core::transcript::lay` | 0.05 | 1 | 21 | core/root: core::ui::memo::fn; core/shared: Item, Items; core/transcript: core::transcript::lay::chips::fn, core::transcript::lay::questions::fn, core::transcript::lay::steps::fn; text: Code, Code.paint, Hue, Ink, Lit, Rendered.lines, Rendered.rows, Row, Row.clock, Row.fill, Tone, text::ink::fn, text::markdown::fn, text::markdown::split::fn, text::markdown::wrap::fn, text::shell::fn |
| `tea_demo::runtime::executor` | 0.05 | 1 | 21 | tea_demo: Cmd, Disk, Event, FileText, Msg, Resolution, Save, Save.base, Save.text, Seed, Taken, Ticket, Written |
| `text::markdown::table_draw` | 0.05 | 1 | 21 | text: Cell, Cell.blocks, Cell.col, Cell.cols, Cell.row, Cell.text, Hue, Ink, Ink.bg, Model, Model.align, Model.bands, Model.caption, Model.cells, Model.cols, Model.head, Model.parts, Part, Row, Row.fill, Tone, text::ink::fn, text::markdown::inline::fn, text::markdown::table::fn, text::markdown::wrap::fn |
| `core::ui::overlay_keys` | 0.05 | 1 | 20 | core/help: KeyHelp, KeyHelp.draw, KeyHelp.view; core/rekey: KeyTarget; core/root: App, App.keys, Facts.version, Frame, Frame.key_targets, Theme, Theme.acc, Theme.acc2, Theme.dim, Theme.fg, Theme.panel, core::app::code_nav::fn, core::app::info::fn, core::app::query::fn, core::ui::layers::fn, core::ui::rekey::fn; core/shared: Names.fill; keys: Keymap.key, Pane, keys::actions::fn |
| `session::pty` | 0.05 | 1 | 20 | core/shared: Command; mcp: mcp::fn; session: Hooks, Inbox, Recorder, Replies, Resume, Resume.id, Resume.prompt, Shared, Shared.lock, Stopped, Tell, Teller, Threads, Threads.alive, Threads.input, Threads.reaped, Threads.stop, session::pty_io::fn, session::screen::fn, session::shells::fn, session::teller::fn; setup: setup::exe::fn; text: text::codex_hooks::fn, text::hooks::fn |
| `core::app::fit::chat` | 0.05 | 1 | 19 | core/agent: Agent.threads, Agent.view, Msg; core/editor: Pass; core/root: App, App.agent, App.now, App.sized, Base, ChatPlaces.rows, ChatView.drawn, ChatView.start_rows, Msg, ScreenLayout, ScreenLayout.area, ScreenLayout.base, core::app::after::fn, core::app::info::fn, core::ui::chat_plan::fn, core::ui::cli::fn, core::ui::screen::fn; core/shared: Focus; core/transcript: Msg, Threads.get, core::transcript::laid::follow::fn |
| `core::docs::out` | 0.05 | 1 | 19 | core/docs: Cmd; core/editor: Out; core/find: Out; core/library: Out; core/root: Cmd, Task; core/shared: OwnText, Part, Ticket; core/tabs: Out; core/tree: Out; core/work: Out; core/writes: Out; text: Typed |
| `core::codenav` | 0.06 | 2 | 36 | core/codenav: Cmd, Msg, Out, Sub; core/lsp: Key, Lsp, Lsp.ready, Lsp.running, Lsp.serves, Lsp.state, Lsp.view, Lsp.wake_at, Lsp.wants_text, Msg, Other, Out, State, View.indexing, View.server, Want; core/nav: Msg, Nav, Nav.hover_due_at, Nav.occ_due_at, Nav.view, Nav.waits, Out, View.hover, View.marks; core/shared: Answer, At.from, At.line, Here, Kind, Language, Mark, Name, Shown, Shows, Spot, Spot.doc |
| `text::markdown::logicals` | 0.06 | 1 | 18 | text: Kind, Logical, Logical.n, Logical.table, Logical.text, Logical.verbatim, Mark, Parse, Parse.colors, Parse.fence, Parse.skip_blank, Parse.skip_title, Parse.title_skipped, Rendered, Renderer, Renderer.code_rows, Renderer.fence, Renderer.line, Renderer.out, Renderer.skip_blank, Renderer.title_skipped, Renderer.width, Row, text::markdown::blocks::fn, text::markdown::fn, text::markdown::starts::fn, text::markdown::table::fn |
| `core::transcript::lay::after` | 0.06 | 1 | 17 | core/shared: Item, Items.get, Items.running_run, State, ToolInfo.place, ToolUse, ToolUse.info, ToolUse.kind, ToolUse.title, core::shared::chip_text::fn; core/transcript: Thread, Thread.busy, Thread.items, Thread.news, Thread.queue, core::transcript::lay::fn; text: Hue, Ink, Place, Row, Row.filled, Tone, text::ink::fn, text::markdown::wrap::fn |
| `core::app::codenav` | 0.07 | 1 | 15 | core/codenav: Msg, Out; core/pointer: Msg; core/root: App, App.codenav, App.now, Cmd, Commands, core::app::code_nav::comments::fn, core::app::code_nav::fn, core::app::code_nav::hover::fn, core::app::code_nav::places::fn, core::app::code_nav::search::fn, core::app::info::fn, core::app::pointer::fn; core/shared: At.instant |
| `core::app::modes` | 0.07 | 1 | 15 | core/look: Msg, Out; core/root: App, App.focus, App.keys, App.look, App.state, Cmd, Commands, SafeCmd, core::app::cmd::fn, core::app::info::fn, core::app::tree::fn, core::app::work::fn, core::ui::theme::fn; core/shared: Focus, State.theme, State.tree; keys: Keymap.get |
| `core::large::owner` | 0.07 | 2 | 30 | core/large: Check, Cmd, Failure, News, Op, Out, Saved, Scan, Stamp, Told, Writing, Written.clone, core::large::answer::fn, core::large::editing::fn, core::large::fn; core/shared: Edit, Latest, Latest.cancel, Latest.edit, Latest.is_waiting, Latest.resolve, Latest.start, Latest.value, Part, Row, Ticket; text: Kind, Line, Read, Read.bytes, Read.kind, Refused, Shape, Shape.budget, Windows, Windows.first_reads, Windows.held |
| `core::ui::delta_pane` | 0.07 | 1 | 15 | core/docs: Docs.delta_diff, Docs.library_view, Docs.work_view; core/library: View.current; core/root: App, App.keys, Frame, Frame.regions, Theme, Theme.acc, Theme.dim, Theme.fg, Theme.line, core::app::query::fn, core::app::work::fn; core/shared: Focus; core/work: Base.name, Base.next, View.base, View.scroll; keys: Keymap.first, Pane; text: Decor.diff, Region |
| `agent` | 0.07 | 1 | 14 | agent: Caps.image, Conn, Conn.caps, Conn.cx, Conn.sessions, Conn.shared, Fork, Shared, Shared.answers, Shared.intercept, Shared.replies, agent::acp::fn, agent::fork::fn, agent::settings::fn; core/shared: Attachment, Cmd, Event, core::shared::agent::attach::fn; text: text::clipboard::fn |
| `agent::acp` | 0.07 | 1 | 14 | agent: Action, Caps, Caps.fork, Caps.image, Caps.load, Setting, agent::questions::fn, agent::settings::fn, agent::tool_events::fn; core/shared: Choice, Command, DiffView, Event, Pick |
| `core::app::sub` | 0.07 | 1 | 14 | core/agent: Agent.shown_slots; core/board_link: BoardWatch; core/codenav: Sub; core/root: App, App.agent, core::app::background::fn, core::app::board::fn, core::app::branch::fn, core::app::files::fn, core::app::lsp::fn, core::app::syntax_question::fn, core::app::tree::fn; core/shared: Look, Scan |
| `core::ui::conflict` | 0.07 | 1 | 14 | core/conflicts: Row, View.can_explain, View.rows, View.scroll, Window.above, Window.below, Window.len, Window.start, core::conflicts::view::fn; core/docs: Docs.conflicts_view; core/root: App, Ext.doc, Theme, Theme.add, Theme.del, Theme.dim, Theme.ext, Theme.fg, Theme.panel, core::app::conflict::fn, core::app::info::fn, core::app::query::fn, core::ui::layers::fn, core::ui::overlay_keys::fn |
| `core::writes` | 0.07 | 1 | 14 | core/shared: AfterWrite, BaseHash; core/writes: Base, Cmd, Ends, Ends.end, Ends.none_out, Ends.send, Msg, News, Out, View; text: Shared, text::merge3::fn |
| `session` | 0.07 | 1 | 14 | core/shared: Command, Fact, News, Snap, core::shared::session::fn; session: Change, Cli, Seen, Stopped, Tell, session::stops::fn; text: text::shell::fn, text::terminal::fn |
| `setup::doctor::project` | 0.07 | 1 | 14 | atomic: atomic::update::fn; core/shared: AgentEnv.problems, Structure; lsp: System; repo: repo::fn; setup: Asker, Out, Paths, Paths.env, Paths.locks, Paths.root, Place, UserConfig, setup::doctor::fn, setup::doctor::lsp::fn, setup::doctor::lsp_ask::fn |
| `core::app::forks::io` | 0.07 | 2 | 27 | core/agent: Agent.sides, Out; core/chat_input: Msg; core/root: App, App.agent, App.cfg, App.fork_waits, App.now, Commands, Config.root, WaitMsg, WaitOut, Waiting, core::app::chat::asks::fn, core::app::chat_keys::fn, core::app::cli::forks::fn, core::app::forks::fn, core::app::info::fn, core::app::side_chat::fn, core::app::side_info::fn; core/shared: At.instant, Question, Question.shown; core/side_chats: Msg, SideChats.of, core::side_chats::fn, core::side_chats::names::fn; text: text::session_ids::fn |
| `core::find::msg` | 0.08 | 1 | 13 | core/find: Cmd, FindItem; core/shared: FindRules, Note, Out, Sources, Symbol, Ticket; text: Kept, Typed |
| `runtime::sources_polled` | 0.08 | 1 | 13 | board: Beat, Journal, board::fn; core/background: Msg; core/board_link: BoardWatch, BoardWatch.dir, BoardWatch.posts, BoardWatch.repo, BoardWatch.sessions, Msg; procs: procs::fn; runtime: Sink, runtime::sources::fn |
| `core::library::msg` | 0.08 | 2 | 25 | core/shared: FileOp, FileRequest, Look, Note, Other, Place, Refusal, Seen, StructureNow, Ticket, Visible, Wrap; text: Kept, Shared |
| `core::app::write_rows` | 0.08 | 1 | 12 | core/docs: Docs.edit_cursor, Docs.edit_want_x, Msg; core/editor: Msg, Pass; core/root: App, App.docs, Commands, WritePlan.col, WritePlan.shown, WriteRows.spans, core::app::files_apply::fn, core::app::fit::fn; text: text::editor::fn |
| `core::editor::reader` | 0.08 | 1 | 12 | core/editor: Flags, TextPlace, Texts, core::editor::reader::select::fn, core::editor::reader_place::fn; core/shared: core::shared::fn; text: Dir, Range, SoftStop, SoftStop.step, text::boxtable::fn |
| `runtime::tree_git_read` | 0.08 | 1 | 12 | core/base_pick: Found; core/shared: AtBase, AtBase.said, AtBase.text, BaseSaid, BaseSaid.unread, Rev; repo: repo::fn; runtime: runtime::tree_git::fn, runtime::tree_git_base::fn, runtime::tree_git_submodule::fn; setup: setup::sync::git::fn; text: text::git_ref::fn, text::worktree::fn |
| `setup::doctor::fix` | 0.08 | 1 | 12 | atomic: atomic::fn, atomic::update::fn; core/shared: Structure, Structure.entries; docs: Issue, Report.issues, Report.parsed, docs::delta::fn, docs::structure::check::fn, docs::structure::fn; setup: Out, Paths, Paths.locks, Paths.root, setup::doctor::claude_task::fn |
| `text::decor::chat` | 0.08 | 1 | 12 | text: Ask, Chunks, Decor, Lit, Mark, Rendered, Rendered.code, Rendered.lines, Rendered.starts, Row, text::decor::fn, text::markdown::fence::fn |
| `core::codenav::msgs` | 0.09 | 2 | 23 | core/lsp: Held, Msg, News, Other, Seen, Want; core/nav: Landed, Msg, Seen; core/shared: At, Here, Kind, Name, Place.column, Place.line, Place.path, Symbol, Symbol.item, Symbol.name, Symbol.place; text: Row |
| `runtime::terminal::start` | 0.09 | 2 | 23 | atomic: atomic::lock::fn; core/library: News; core/music: Msg, Output; core/root: App, Cmd, Msg, core::app::query::fn; core/tips: Msg; core/version: Msg; runtime: Context, Executor, Hold, Screen, Sink, runtime::terminal::effects::fn, runtime::terminal::fn, runtime::terminal::modes::fn; setup: Syncer; telemetry: Telemetry |
| `board::tools` | 0.09 | 1 | 11 | board: Journal, Journal.state, Journal.transact, board::fn, board::tools_posts::fn; core/shared: Event, Kind, Msg, Msg.kind, State, State.choice, Status; text: text::session_ids::fn |
| `core::agent::out` | 0.09 | 2 | 22 | core/agent: Cmd, Heard; core/chat_input: AtKey; core/jobs: Out; core/link: Question; core/names: Out; core/root: Out; core/shared: Api, Attachment, Chip, InputDraft, Message, Msg, Outgoing, Question, Ticket; core/terms_io: Out, Said; core/titles: Out |
| `core::terms_io::terminals` | 0.09 | 2 | 22 | core/shared: Command, Fact, Message, News, News.ended, News.facts, News.finished, News.messages, Output, Programs, Programs.home, Programs.shell, Snap, State, core::shared::fn, core::shared::session::fn; core/terms_io: Mouse, Mouse.kind, Mouse.mods, Out, Said, TermCmd, core::terms_io::choice::fn, core::terms_io::draw::fn, core::terms_io::input::fn; text: text::terminal::fn |
| `setup::config::move_old` | 0.09 | 1 | 11 | atomic: atomic::lock::fn; setup: Line, setup::config::change::fn, setup::config::cut::fn, setup::config::layers::fn, setup::config::move_old_tables::fn, setup::config::paths::fn, setup::config::read::fn, setup::config::scan::fn, setup::config::settings_read::fn |
| `setup::doctor::lsp` | 0.09 | 1 | 11 | core/shared: Choice, Language, Language.command, Language.install, Language.name, core::shared::lsp::entry::fn; lsp: Programs, Server; setup: Asker, Out, Place, Place.config, Place.home, Place.locks, Place.root, Place.sources, Place.trusted |
| `text::editor` | 0.09 | 2 | 22 | text: DateFormat, DateFormat.format, DateKey, DatePick, DatePick.col, DatePick.date, DatePick.fmt, DatePick.row, History, History.at, History.document, History.fold, History.known, History.log, History.logged, History.logged_at, History.mark, History.open, History.renumber, History.spare, Known, Loglet, Loglet.clone, Loglet.external_next, Loglet.keep_external, Loglet.last, Loglet.record, Loglet.record_external, Loglet.redo, Loglet.replace_last, Loglet.undo, Mark, Mark.after, Mark.lines, Mark.same, Op, Shared, Shared.and_new_line, Shared.capacity, Shared.clone, Shared.len, Shared.place, Shared.split, Shared.trim_end, Since, Step, Step.after, Step.same, Touched, Touched.lines, Touched.steps, text::editor::date::fn, text::editor::fence::fn, text::editor::history::fn, text::editor::history::save::fn, text::editor::list::fn, text::editor::touched::fn, text::editor::wrap::fn, text::merge3::fn |
| `runtime::music::synth::piano` | 0.10 | 2 | 21 | runtime: Bands.low, Env, Env.active, Env.busy, Env.start, Env.tick, Osc, Osc.step, Rng, Svf, Svf.tick, Svf.tune, Voice, runtime::music::synth::dsp::fn |
| `core::rekey::view` | 0.10 | 1 | 10 | core/rekey: Choice, FloatButton, KeyFloat, KeyFloat.choice, KeyFloat.first, KeyFloat.from_model, KeyFloat.message, KeyFloat.suggestions, KeyFloat.target, KeyTarget, KeyTarget.action, KeyTarget.key, KeyTarget.pane; keys: KeySeq, KeySeq.label, Keymap, Pane.name, keys::seq::fn |
| `core::ui::caret` | 0.10 | 1 | 10 | core/docs: Docs.writer; core/editor: Pass, Writer.float; core/root: App, core::app::info::fn, core::app::input::fn, core::app::query::fn, core::ui::theme::fn; keys: Pane |
| `runtime::perform_board` | 0.10 | 1 | 10 | board: Journal, Place; core/board_link: BoardAsk, Cmd, Msg; core/shared: How |
| `tea_demo::runtime::sources` | 0.10 | 1 | 10 | tea_demo: Event, Msg, Sub, Watch |
| `runtime::tree_watch` | 0.10 | 3 | 29 | core/shared: Scan, Scan.clone, Scan.root, Scan.want, Scanned, Want; core/status: Msg; core/tree: News; core/watch_limit: Msg; docs: docs::tree::fn; runtime: Backend, Sink, Sink.is_closed, Sink.send, Told, Walk, Walked, Walked.files, Walked.folder_of, Walked.folders, Walked.folders_of, Watching, Woke, runtime::sources::fn, runtime::tree_git::fn |
| `setup::config` | 0.10 | 3 | 29 | atomic: atomic::in_place::fn, atomic::lock::fn; core/root: Setting; core/shared: Entry, FindConfig, Kind, NotesRepo, Profile, Settings, core::shared::profile::fn, core::shared::settings::fn; keys: KeySpec, Keymap; setup: Consent, Layered.cfg, Notes, Problem, Trust, setup::config::change::fn, setup::config::layers::fn, setup::config::paths::fn, setup::config::profile::fn, setup::config::read::fn, setup::config::settings_read::fn, setup::config::write::fn; text: Config |
| `core::transcript` | 0.11 | 2 | 19 | core/shared: At, At.instant, Attachment, Item, Items.append, Items.change, Items.insert, Items.last, Items.last_user, Items.len, Items.open_tools, Message, Outgoing, Outgoing.attach, Outgoing.command, Outgoing.n, Outgoing.question, Outgoing.reads, Outgoing.sent, Outgoing.text, Pick, ToolUse; core/transcript: Choice, Thread.busy, Thread.dropped, Thread.files, Thread.items, Thread.news, Thread.primed, Thread.push, Thread.question_waits, Thread.queue, Thread.session, Thread.thinking, Thread.turn, Threads, core::transcript::cli::fn, core::transcript::life::fn, core::transcript::tools::fn |
| `text::markdown::table` | 0.11 | 2 | 19 | text: Canvas, Canvas.every_line, Logical, Mark, Model, Model.bands, Model.parts, Parse, Part, Row, text::editor::fn, text::markdown::blocks::fn, text::markdown::fn, text::markdown::logicals::fn, text::markdown::table_find::fn |
| `core::agent::event` | 0.11 | 1 | 9 | core/agent: Agent, Out; core/shared: Ask, At, Event, Item; core/transcript: Msg |
| `core::app::chat_view::transcript` | 0.11 | 1 | 9 | core/root: Local, Local.inside, Local.outside, Local.rows, Places, Places.anchor, Places.press, Places.row, Shown; text: Dir, Range, SoftStop, SoftStop.step, text::boxtable::fn |
| `core::editor::read` | 0.11 | 1 | 9 | core/editor: Geometry, Geometry.note, Geometry.text, Out, PlainMsg, Reader, Reader.anchor_changed, Reader.cursor, Reader.forget_place, Reader.off_notes, TextPlace, Texts, Writer |
| `core::editor::writer::pass` | 0.11 | 1 | 9 | core/editor: Document, Draft, Draft.asks_external, Draft.editor, Draft.last_edit, Draft.path, Draft.saved_at, Float, Mode, Reader, Say, Writer, Writer.document, Writer.draft, Writer.float, Writer.floats, Writer.held, Writer.held_hash, Writer.mode, Writer.reader, Writer.say; text: Editor |
| `keys::free` | 0.11 | 1 | 9 | keys: Key, Key.alt, Key.code, Key.ctrl, KeySeq, KeySeq.first, KeySeq.label, Keymap, Pane, Pane.name, keys::seq::fn |
| `runtime::exit` | 0.11 | 2 | 18 | core/docs: Cmd; core/leaving: Msg; core/root: App, Cmd, Msg, SafeCmd, core::app::cli::fn, core::app::query::fn, core::app::step::fn; core/shared: FileOp; core/status: Msg; runtime: Executor, runtime::clock::fn, runtime::executor::fn, runtime::exit_words::fn, runtime::writer::fn |
| `runtime::music::synth` | 0.11 | 1 | 9 | runtime: Band, Band.chime, Band.clear, Band.play, Band.tick, Beat, Beat.bar, Beat.step, Chord.keys, Master, Master.clear, Master.playing, Master.set_playing, Master.silent, Master.tick, Rng, runtime::music::synth::band::fn |
| `runtime::pointer` | 0.11 | 1 | 9 | core/pointer: Cmd, Msg; core/root: Msg, Pointed, Target, Under; text: Selection, Selection.chat, Selection.region |
| `core::board_link` | 0.12 | 2 | 17 | core/board_link: BoardAsk, Cmd, Msg, Out, Session, core::board_link::posts::fn; core/shared: End, Event, How, Msg, SessionInfo, State, State.apply, State.choice, State.history, State.live_posts, State.msg, State.msgs, State.pending, State.taken, State.taken_as, core::shared::board::fn, core::shared::fn |
| `lsp::session` | 0.12 | 2 | 17 | core/shared: Cmd, Encoding, End, Event, Limits.initialize, Limits.stop; lsp: Conn, Conn.bad, Conn.encoding, Conn.legend, Group, Group.end, Incoming, Legend, Queue, Start, Start.command, Start.language, Start.limits, Start.options, Start.root, lsp::group::fn, lsp::messages::fn, lsp::wire::fn |
| `core::chat_input::pane` | 0.12 | 5 | 41 | core/chat_input: Cmd, Composer, Composer.about, Composer.at, Composer.chips, Composer.cursor, Composer.dating, Composer.empty, Composer.has_context, Composer.history_entry, Composer.in_code, Composer.is_blank, Composer.rows, Composer.selected, Composer.selection, Composer.sends_image, Composer.shown, Composer.slash, Composer.text, Composer.tools, Composer.view, EditMsg, EditOut, Msg, News, Out, Slash.commands, Slash.hits, Slash.open, Slash.sel, Tools.cursor, Tools.doc_selected, core::chat_input::composer::at::fn, core::chat_input::fn, core::chat_input::shown::fn, core::chat_input::window::fn; core/shared: At, At.instant, Attachment, Chip, Chip.attach, ChipHead, Command, Command.description, Command.name, InputDraft, InputView, Picks, SavedChip, Ticket, core::shared::fn |
| `core::editor::writer` | 0.12 | 3 | 24 | core/editor: Annotated, Annotated.annotations, Annotated.path, Annotated.ticket, Annotated.version, Asks, Asks.asked, Asks.latest, Change, Change.body, Change.path, Comments, Comments.path, Comments.version, Document, Float, Mode, Moved, Moved.keys, Pass, Reader, Reader.anchor, Reader.at, Reader.col, Reader.cursor, Reader.rekey, Reader.row, Reader.rows_moved, Reader.scroll, Reader.selection, Reader.text_changed, Say, Screen, Seen, Seen.asks_external, Seen.editor, Seen.file, Seen.float_number, Seen.idle, Seen.last_edit, Seen.mode, Seen.path, Seen.reader, Seen.saved_at; core/root: core::ui::memo::fn; core/shared: LastDoc, Latest.cancel, Latest.is_waiting, Latest.resolve, Latest.start, Ticket; text: Editor, Editor.after, Editor.anchor, Editor.as_own_document, Editor.col, Editor.date, Editor.dirty, Editor.external_next, Editor.lines, Editor.logged_again, Editor.row, Editor.selected_text, Editor.selection, Editor.text, Editor.trim_text_end, Editor.version, Editor.want_x, Kept |
| `lsp::symbols` | 0.12 | 1 | 8 | core/shared: Access, CallItem, Encoding, Occurrence, Place, Symbol, core::shared::lsp::position::fn |
| `runtime::copy_worker` | 0.12 | 1 | 8 | core/copies: Cmd, Msg; core/root: Cmd; runtime: Sink, Sink.clone, runtime::perform::fn |
| `runtime::find` | 0.12 | 1 | 8 | atomic: atomic::in_place::fn; core/shared: Ask, Hit; runtime: Compiled, runtime::find::read::fn; text: CodeKinds, CodeKinds.is_code |
| `runtime::music::synth::drums` | 0.12 | 2 | 16 | runtime: Bands.band, Bands.high, Env, Env.active, Env.busy, Env.hit, Env.tick, Osc, Osc.set, Osc.step, Rng, Svf, Svf.clear, Svf.tick, Voice, runtime::music::synth::dsp::fn |
| `setup::config::consent_save` | 0.12 | 1 | 8 | setup: Record, Record.fields, setup::config::agent_env::fn, setup::config::change::fn, setup::config::read::fn, setup::config::trust::fn, setup::config::trust_save::fn, setup::config::write::fn |
| `setup::sync::meet` | 0.12 | 1 | 8 | setup: Change, Change.new, Change.new_mode, Change.path, Landed, State, setup::sync::git::fn, setup::sync::land::fn, setup::sync::stage::fn |
| `setup::sync::stage` | 0.12 | 2 | 16 | atomic: atomic::fn, atomic::lock::fn; setup: Change, Change.new, Change.new_mode, Change.path, Landed, State, setup::sync::conflict::fn, setup::sync::git::fn, setup::sync::killed::fn, setup::sync::land::fn, setup::sync::meet::fn, setup::sync::mirror::fn, setup::sync::pull::fn |
| `tea_demo::core::conflict_dialog::view` | 0.12 | 1 | 8 | tea_demo: Areas, Areas.error, Areas.frame, Areas.keep, Areas.take, Areas.text, Areas.veil, Choice, ConflictDialog, ConflictDialog.disk, ConflictDialog.phase, Disk, Msg, Phase, Ui, Ui.buffer |
| `telemetry` | 0.12 | 1 | 8 | core/shared: Event, Event.wait, Trigger; setup: setup::config::paths::fn; telemetry: Roll, Writer, telemetry::log::fn |
| `text::markdown::split` | 0.12 | 2 | 16 | text: Cuts, DocAt, Fence, Finder, Finder.find, Mark, Rendered, Rendered.code, Rendered.lines, Rendered.rows, Rendered.starts, Rendered.words, Row, text::markdown::blocks::fn, text::markdown::code::fn, text::markdown::logicals::fn, text::markdown::table_find::fn |
| `runtime::sources` | 0.13 | 5 | 39 | core/background: Msg; core/board_link: BoardWatch, BoardWatch.clone, Msg; core/library: News; core/root: Msg, Sub; core/shared: Look, Look.clone, Scan, Scan.clone, Scanned, Seen; core/status: Msg; core/syntax_ask: Msg; core/tree: News; runtime: Backend, FolderWatch, Sink, Sink.clone, Sinks, Sinks.tree, runtime::disk_look::fn, runtime::folder_watch::fn, runtime::sources_polled::fn, runtime::syntax_watch::fn, runtime::tree_git::fn, runtime::tree_watch::fn |
| `core::editor` | 0.13 | 2 | 15 | core/editor: Annotated, Change, Comments, Mode, PlainMsg, Say; text: DateFormat, DateKey, Kept, Loglet, Shared |
| `core::work::msg` | 0.13 | 2 | 15 | core/shared: AtBase, Rev, Ticket; core/work: Base, Diffed, Visit, Visit.edited, Visit.interactions, Visit.path; text: DeltaText, DiffAsk |
| `setup::config::stack` | 0.13 | 2 | 15 | setup: Layered, Layered.env, Layered.off, Layered.problems, Off, Origin, Parts.bad, Parts.good, Parts.problems, Parts.torn_profiles, Problem, Problem.error, Raw, Raw.all, Raw.at, Raw.torn, setup::config::parts::fn |
| `setup::doctor::fonts` | 0.14 | 3 | 22 | keys: Pane; setup: Answers, Answers.drop_retry, Answers.forget, Answers.mark_retry, Answers.remember, Answers.said_no, Curl, Out, Outcome, Recipes, UserConfig, setup::doctor::config_checks::fn, setup::doctor::fn, setup::doctor::off::fn, setup::fonts::catalog::fn, setup::fonts::fn, setup::fonts::install::fn, setup::fonts::recipe::fn; text: text::answers::fn |
| `text::markdown` | 0.14 | 3 | 22 | core/root: Theme, core::ui::ink::fn; text: Hue, Ink, Kind, Logical, Logical.mark, Logical.text, Logical.verbatim, Parse, Row, Tone, text::editor::fn, text::ink::fn, text::markdown::blocks::fn, text::markdown::inline::fn, text::markdown::renderer::fn, text::markdown::split::fn, text::markdown::wrap::fn |
| `core::pointer` | 0.14 | 2 | 14 | core/pointer: Cmd, Context, Context.note, Context.transcript, Msg, Out; core/shared: Focus; text: Region, Selection, Selection.region |
| `core::transcript::ask` | 0.14 | 1 | 7 | core/shared: Ask, Ask.at, Ask.cursor, Ask.done, Ask.picks, Ask.questions, Ask.request, Item, Items.change; core/transcript: Out, Thread.items, Threads |
| `runtime::range_scan` | 0.14 | 2 | 14 | core/large: Failure, Scan, Scan.index, Scan.stamp, Scan.sums, Stamp, Stamp.len; runtime: Sum, Sum.end, runtime::abort::fn, runtime::range_read::fn; text: LineIndex, LineIndex.block, LineIndex.bytes, LineIndex.push, LineIndex.shrink_to_fit |
| `setup::fonts::install` | 0.14 | 1 | 7 | setup: Font, Font.name, Font.parts, Net, Origin, Part, Part.file, Part.origin, Part.sha256, Zip, setup::fonts::fn |
| `text::markdown::table_grid` | 0.14 | 1 | 7 | text: Cell, Model, Part, Source, text::markdown::blocks::fn, text::markdown::table_find::fn |
| `tea_demo::runtime::run_loop` | 0.15 | 4 | 27 | tea_demo: Cmd, Cycle, Disk, Event, Executor, Executor.board, Executor.is_writing, Executor.save, Executor.status, Executor.store, HitMap, HitMap.click, Input, Model, Msg, Saver, Saver.done, Saver.hurry, Saver.is_idle, Saver.note, Saver.start, Saver.wake, Screen, Sources, Sources.sync, Telemetry, Ui.buffer, Ui.hits, Watch, tea_demo::core::app::fn, tea_demo::core::app::save::fn, tea_demo::core::app::view::fn |
| `core::app::cmd` | 0.15 | 6 | 40 | core/agent: Cmd; core/base_pick: Cmd; core/chat_input: Cmd; core/codenav: Cmd; core/codex_trust: Cmd; core/copies: Cmd; core/docs: Cmd, Cmd.backup_in_order, Cmd.large_in_order, Cmd.library_in_order, Cmd.structure_read, Cmd.task; core/leaving: Cmd; core/link_open: Cmd; core/look: Cmd, SafeCmd; core/pointer: Cmd; core/rekey: Cmd; core/root: App, App.state, Commands, Setting, Task; core/shared: Event, FileOp, Other, OwnText, Source, Sources, State.text, StepOutput, Ticket; core/sound: Cmd, SafeCmd; core/syntax_ask: Cmd; core/tips: Cmd; text: Highlight |
| `tea_demo::runtime` | 0.15 | 2 | 13 | tea_demo: Config, FolderWatch, Msg, SafeFile, Services, Telemetry, Writer, tea_demo::core::app::fn, tea_demo::runtime::input::fn, tea_demo::runtime::keys::fn, tea_demo::runtime::run_loop::fn |
| `setup::config::layers` | 0.16 | 4 | 25 | atomic: atomic::lock::fn; core/shared: Sources, Sources.profile, Sources.repo; setup: Origin, Problem, Problem.line, Raw.all, Raw.torn, Use, UserConfig, UserConfig.profiles, setup::config::change::fn, setup::config::move_old::fn, setup::config::parts::fn, setup::config::read::fn, setup::config::repo_file::fn, setup::config::settings_read::fn, setup::config::stack::fn |
| `agent::tool_events` | 0.17 | 1 | 6 | agent: agent::acp::fn; core/shared: Event, ToolInfo, ToolState |
| `core::app::shown` | 0.17 | 4 | 24 | core/root: Rows, core::app::cursor_map::fn; core/shared: At, Item, Items; core/transcript: ItemInks, ItemInks.rows, Laid, RowPlace, core::transcript::lay::after::fn, core::transcript::lay::fn, core::transcript::lay::steps::fn; keys: Keymap, Pane; text: Ask, Decor, Rendered.code, Rendered.lines, Rendered.rows, Row, text::markdown::fn |
| `core::transcript::thread` | 0.17 | 1 | 6 | core/shared: Ask, Ask.as_ref, Item, Items, Items.change_last, Items.last_question, Items.push, Outgoing; core/transcript: Laid, Laid.fit, Laid.follow, Laid.settle |
| `core::ui::read_window` | 0.17 | 2 | 12 | core/root: Theme, core::app::cursor_map::fn, core::ui::ink::fn; text: BlockState, BlockView, BlockView.above, BlockView.code, BlockView.line, BlockView.row, BlockView.rows, BlockView.src, BlockView.starts, BlockView.state, BlockView.text, Decor, Decor.is_empty, Kept, Kept.blocks_in, Kept.totals, Kept.view, Lit |
| `core::ui::tree_rows` | 0.17 | 1 | 6 | core/root: Frame, Frame.tree_moves, Frame.tree_rows, Theme, Theme.acc, Theme.acc2, Theme.dim, Theme.ext, Theme.fg, Theme.sel, core::ui::theme::fn; core/shared: Kind, Row, Row.depth, Row.kind, Row.name, Row.rel, Row.section |
| `runtime::board_worker` | 0.17 | 1 | 6 | core/board_link: Cmd, Msg; runtime: Cursor, Sink |
| `setup::doctor::codex_hooks` | 0.17 | 1 | 6 | setup: Answers, Out, setup::codex_trust::fn, setup::doctor::fn; text: text::answers::fn |
| `text::markdown::inline` | 0.17 | 1 | 6 | text: Hue, Ink, Tone, text::ink::fn, text::markdown::fn |
| `core::large::draft` | 0.18 | 2 | 11 | core/large: Scan, Scan.index, Scan.stamp, Scan.sums, Stamp, Stamp.len; core/shared: Waiting; text: Edits, Edits.memory, LineIndex.block, LineIndex.lines |
| `lsp::conn` | 0.18 | 4 | 22 | core/shared: Answer, Cmd, Encoding, Event, Kind, core::shared::lsp::position::fn; lsp: Disk, Disk.answer, Disk.request, Incoming, Legend, Queue, Queue.close, Queue.push, Queue.remove, Raw, What, Works, Works.apply, lsp::answers::fn, lsp::messages::fn, lsp::symbols::fn, lsp::tokens::fn, lsp::wire::fn |
| `runtime::agent_gate` | 0.18 | 2 | 11 | core/agent: Cmd; core/link: Cmd; core/root: Cmd; core/shared: Cmd; runtime: Writer |
| `tea_demo::core::app::save` | 0.18 | 2 | 11 | tea_demo: Board.snapshot, FileText, Hash, Model, Model.board, Model.store, Msg, Snapshot, Snapshot.text, Store.pending |
| `core::ui::status_keys` | 0.19 | 3 | 16 | core/agent: Agent.input_selected; core/root: App, App.keys, Frame, Frame.over_limit, Frame.word_count, Overlay, Overlays.has, Theme, Theme.acc, Theme.acc2, core::app::info::fn, core::app::query::fn, core::app::side_info::fn, core::ui::status_seq::fn; core/shared: Names.fill; keys: Keymap.first, Keymap.key, Pane |
| `core::ui::write::write_window` | 0.19 | 4 | 21 | text: BlockState, BlockView, BlockView.line, BlockView.line_rows, BlockView.lines, BlockView.row, BlockView.rows, BlockView.starts, BlockView.state, Decor, Decor.is_empty, Hue, Ink, Kept, Kept.block_of_line, Kept.block_of_word, Kept.blocks_in, Kept.is_code, Kept.totals, Kept.view, Lit, Live, Live.block, Live.cursor, Live.gain, Live.line, Live.row, Live.rows, Live.words, Live.words_before, Rendered.code, Rendered.lines, Rendered.rows, Rendered.starts, Rendered.words, Row, Row.text, text::ink::fn |
| `agent::questions` | 0.20 | 1 | 5 | agent: Shared, Shared.next, Shared.replies; core/shared: Event, Pick, Question |
| `core::base_pick::window` | 0.20 | 1 | 5 | core/base_pick: Cmd, Label, Label.dir, Label.root, Out; text: Field, Field.set, Field.text |
| `core::codenav::outs` | 0.20 | 1 | 5 | core/lsp: LspCmd, Wanted; core/shared: Answer, Kind |
| `core::find::cmd` | 0.20 | 1 | 5 | core/shared: Ask, DirAsk, Sources, Ticket |
| `core::leaving` | 0.20 | 4 | 20 | core/agent_log: AgentLog, Cmd, Msg, Out; core/background: Background, Background.count, Background.draw, Background.height, Background.pgids, Cmd, Msg, Out; core/ending: Decided, Ending, Ending.view, Msg, Out, Shown.ends |
| `core::rekey::msg` | 0.20 | 2 | 10 | core/rekey: FloatButton, KeyTarget; core/shared: Api; keys: KeySeq, Keymap |
| `core::tree::view` | 0.20 | 1 | 5 | core/shared: Row, Scan, View; text: Field |
| `core::work` | 0.20 | 4 | 20 | core/shared: AtBase, BaseSaid, Latest, Latest.cancel, Latest.resolve, Latest.start, Latest.value, Ticket; core/work: Base, Base.commit, Base.next, Cmd, Msg, News, Out, View, core::work::label::fn, core::work::msg::fn; text: DiffAsk.key, Rendered.lines, Row, text::markdown::fn |
| `core::writes::msg` | 0.20 | 2 | 10 | core/shared: AfterWrite, BaseHash; core/writes: Base; text: Shared |
| `runtime::lsp_client` | 0.20 | 1 | 5 | core/shared: Cmd, Event; lsp: Start, lsp::session::fn |
| `runtime::terminal::frame` | 0.20 | 6 | 30 | core/root: App, Msg, Target, core::app::count::fn, core::app::fit::fn, core::app::query::fn; runtime: Bytes, Executor, Hold, Mouse, Restore, Writer, Writer.bytes, Writer.finish_within, Writer.show, Written, Written.number, Written.shows, Written.took, runtime::budget::fn, runtime::clock::fn, runtime::digest::fn, runtime::terminal::fn, runtime::terminal::modes::fn |
| `runtime::uncovered` | 0.20 | 1 | 5 | docs: docs::disk::fn, docs::tree::fn; repo: repo::fn; text: text::highlight::fn |
| `runtime::writer` | 0.20 | 4 | 20 | core/conflicts: Cmd.path; core/docs: Cmd, News; core/root: Cmd, Msg; core/writes: Cmd, News; runtime: Sink, Sink.send |
| `session::pty_io` | 0.20 | 1 | 5 | session: Change, Shared, Tell, Teller |
| `session::teller` | 0.20 | 3 | 15 | core/shared: Message, Output, State; session: Change, Inbox, Look, Shared, Stamp, Watch, Watch.look, Watch.printed |
| `session::transcript` | 0.20 | 1 | 5 | core/shared: Message; session: Stamp, Stamp.changed, session::messages::fn |
| `setup::answers` | 0.20 | 1 | 5 | atomic: atomic::fn, atomic::lock::fn, atomic::update::fn; setup: setup::config::paths::fn |
| `setup::config::move_old_tables` | 0.20 | 1 | 5 | setup: Block, Block.end, Block.start, Raw, Raw.all, Raw.torn, setup::config::read::fn, setup::config::scan::fn |
| `setup::config::parts` | 0.20 | 2 | 10 | core/shared: core::shared::find_rules::problems::fn, core::shared::lsp::entry::fn; setup: Problem, Raw, Raw.all, Raw.at, Raw.problems, Raw.torn, UserConfig, setup::config::repo_file::fn |
| `setup::doctor` | 0.20 | 2 | 10 | core/shared: AgentEnv, AgentEnv.vars, Kind, core::shared::profile::fn; setup: Answers, UserConfig, UserConfig.system_ca, setup::config::agent_env::fn, setup::doctor::upgrade::fn |
| `setup::sync::git` | 0.20 | 1 | 5 | atomic: atomic::lock::fn; setup: setup::sync::conflict::fn, setup::sync::killed::fn, setup::sync::pull::fn |
| `tea_demo::core::board` | 0.20 | 6 | 30 | tea_demo: Hue, Latest, Latest.edit, Latest.is_waiting, Latest.resolve, Latest.start, Latest.value, Msg, Out, Rng, Saved, Saved.seed, Saved.tiles, Seed, Sides, Sides.height, Sides.width, Snapshot, Ticket, Tile, TileId, tea_demo::core::sizes::fn |
| `tea_demo::runtime::safe_file` | 0.20 | 2 | 10 | tea_demo: Disk, FileText, Hash, Stored, Taken, Written |
| `text::decor::text` | 0.20 | 1 | 5 | core/root: core::ui::memo::fn; text: Mark, text::decor::fn |
| `text::markdown::kept::view` | 0.20 | 1 | 5 | text: Annotation, Mark, Parse, Row |
| `core::shared::tree` | 0.21 | 5 | 24 | core/shared: Change, Change.kind, Change.rel, ChangeKind, Changes, Changes.bases, Changes.error, Changes.fresh, Changes.kinds, Changes.known, Changes.own, Changes.shown, Entry, Entry.paths, Inputs, Inputs.owned, Listing, Listing.bare, Listing.dirs, Listing.dirs_mut, Listing.files, Listing.files_mut, Listing.full, Listing.lower, Listing.make, Listing.rev, Listing.set, Listing.set_made, Need, Node, Opened, Opened.clear, Opened.contains, Opened.extend, Opened.insert, Opened.remove, Opened.rev, Scan, Scan.root, Scan.want, Scanned, Scanned.against, Scanned.changes, Scanned.dirs, Scanned.files, Scanned.made, Scanned.named_files, Scanned.notes_files, Scanned.scan, Structure, Want, core::shared::structure::fn, core::shared::tree::changes::fn, core::shared::tree::fold::fn, core::shared::tree::sections::fn; text: Field, text::git_ref::fn |
| `core::link` | 0.22 | 5 | 23 | core/link: Cmd, Find, News, Question, View; core/shared: Api, Attachment, Cmd, Kind |
| `core::chat_input::window` | 0.22 | 2 | 9 | core/chat_input: ChipMove, Composer, Msg; core/shared: At, At.instant, Opened, Ticket |
| `core::docs::moves` | 0.22 | 2 | 9 | core/docs: Docs, Out; core/library: Out; core/shared: At; core/writes: Msg; text: Shared |
| `core::library::peek` | 0.22 | 2 | 9 | core/shared: Latest, Latest.cancel, Latest.edit, Latest.resolve, Latest.start, Latest.value, Note, Other, Ticket |
| `core::shared` | 0.22 | 2 | 9 | core/shared: Attachment, Command, Pick, Question, ToolInfo, ToolState |
| `keys` | 0.22 | 4 | 18 | keys: Action, Action.name, Action.pane, Input, Key, Key.code, Key.ctrl, Key.shift, KeySeq, KeySeq.first, Pane, Pane.name, PaneAct, keys::act::resolve::fn, keys::actions::fn, keys::seq::fn |
| `runtime::syntax_load` | 0.22 | 2 | 9 | runtime: runtime::syntax_watch::fn; setup: setup::config::paths::fn; text: Config, Engine, Engine.on, Engine.problems, Syntaxes, Syntaxes.install, text::syntaxes::fn |
| `setup::config::write` | 0.22 | 2 | 9 | setup: Block, Block.name, UserConfig, setup::config::read::fn, setup::config::scan::fn, setup::config::sizes::fn |
| `core::ui::chat_plan` | 0.23 | 3 | 13 | core/agent: Agent.input_rows, Agent.pane_slot, Agent.pick_rows, Agent.view; core/root: App, ChatView.transcript, Transcript.on, core::app::query::fn, core::app::side_info::fn, core::ui::background::fn, core::ui::chat_buttons::fn, core::ui::side_tabs::fn; core/shared: Focus |
| `setup::config::trust` | 0.24 | 4 | 17 | core/shared: AgentEnv, AgentEnv.off, AgentEnv.problems, RepoFile, Sources, Sources.repo; setup: Layered, Layered.cfg, Layered.problems, Layered.repo, Origin, Use, UserConfig, UserConfig.repo_consents, UserConfig.trusted_dirs, setup::config::agent_env::fn, setup::config::consent_ask::fn, setup::config::envrc::fn, setup::config::layers::fn, setup::config::repo_file::fn, setup::config::trust_ask::fn |
| `text::decor` | 0.24 | 5 | 21 | core/root: core::ui::memo::fn; text: Carry, Chunks, Chunks.hashes, Chunks.lines, Diff, Highlight, Kept, Kind, Lru, Lru.contains, Lru.get, Lru.is_empty, Lru.put, Lru.touch, Mark, Runner, text::decor::comments::fn, text::decor::delta::fn, text::decor::last::fn, text::decor::text::fn |
| `core::nav` | 0.24 | 6 | 25 | core/nav: Comments, Hover, Hover.due_at, Hover.shown, Msg, Occ, Occ.due_at, Occ.marks, Out; core/shared: CallItem, Kind, Mark, Shown, Spot |
| `tea_demo::core::app` | 0.24 | 6 | 25 | tea_demo: Board, Cmd, ConflictDialog, Keymap, Msg, Msg.kind, StatusBar, Store, Store.subscriptions, Sub, tea_demo::core::app::keys::fn, tea_demo::core::app::links::fn |
| `agent::api` | 0.25 | 1 | 4 | agent: agent::api::cli::fn; core/shared: Api, Api.env, Api.path, Kind |
| `board::watch` | 0.25 | 2 | 8 | board: Journal, Journal.alive, Journal.claim, Journal.now, Journal.state; core/shared: How, Kind, Msg, State, State.channels_of, State.claimed, State.live_posts, State.msgs; text: text::session_ids::fn |
| `core::app::chat_view::settle` | 0.25 | 1 | 4 | core/root: Out, Places; core/transcript: RowPlace |
| `core::app::target` | 0.25 | 3 | 12 | core/codex_trust: Answer; core/rekey: FloatButton, KeyTarget; core/root: Overlay; core/shared: Focus, View; core/watch_limit: Answer; text: Region |
| `core::board_link::msg` | 0.25 | 1 | 4 | core/board_link: Cmd; core/shared: Line, Msg |
| `core::jobs` | 0.25 | 6 | 24 | core/meta: Metadata, Msg, Out; core/recaps: Cmd, Msg, News, Out, Recaps, Recaps.auto_at, Recaps.reads; core/reviews: Msg, Out, Reviews; core/root: RecapJob, RecapJob.auto, RecapJob.buf, RecapJob.failed, RecapJob.hash, RecapJob.meta, RecapJob.name, RecapJob.rel, RecapJob.review, RecapJob.text, RecapJob.title; core/shared: At, At.instant, RecapInput |
| `core::shared::session::facts` | 0.25 | 1 | 4 | core/shared: Message, Output, State |
| `core::transcript::frozen` | 0.25 | 1 | 4 | core/shared: Items, Items.clone; core/transcript: Laid, Laid.clone, Laid.next_cycle, Laid.settle, Thread, Thread.items |
| `keys::seq` | 0.25 | 1 | 4 | keys: Key, Key.alt, Key.code, Key.ctrl, Pane |
| `lsp::tokens` | 0.25 | 1 | 4 | core/shared: Encoding, Token, Token.kind, Token.modifiers, core::shared::lsp::position::fn |
| `runtime::terminal::panic` | 0.25 | 2 | 8 | atomic: atomic::fn; runtime: Crash, Crash.message, Crash.report, Shared, runtime::terminal::modes::fn |
| `runtime::tree_git_submodule` | 0.25 | 1 | 4 | core/shared: Change; runtime: runtime::tree_git::fn; setup: setup::sync::git::fn |
| `runtime::write_locked` | 0.25 | 1 | 4 | atomic: Locked, Step, atomic::lock::fn |
| `setup::config::trust_save` | 0.25 | 2 | 8 | setup: Trust, setup::config::change::fn, setup::config::fn, setup::config::read::fn, setup::config::trust_place::fn, setup::config::write::fn |
| `setup::sync::syncer` | 0.25 | 3 | 12 | atomic: atomic::lock::fn; setup: State, State.label, SyncLock, setup::sync::conflict::fn, setup::sync::git::fn, setup::sync::lock::fn, setup::sync::stage::fn |
| `text::decor::delta` | 0.25 | 1 | 4 | text: Ink, Row, Row.inks, Row.text |
| `text::markdown::blocks` | 0.25 | 1 | 4 | text: Finder, Mark |
| `core::rekey` | 0.26 | 7 | 27 | core/rekey: Cmd, KeysNow, KeysNow.file, KeysNow.keys, KeysNow.path, KeysNow.problems, Look, Look.acc2, Look.panel, Msg, Out, Shown, core::rekey::hints::fn, core::rekey::view::fn; core/shared: Api, Names; keys: Clash, Key, KeySeq, Keymap, Keymap.legacy, Pane, keys::free::fn |
| `core::tree` | 0.26 | 6 | 23 | core/shared: ChangeKind, Kind, Row, Scan, Scanned, StructureNow, StructureNow.structure, Tree, Tree.base_name, Tree.base_of, Tree.can_show, Tree.change, Tree.changes, Tree.changes_dir, Tree.collapse_all, Tree.deleted, Tree.error, Tree.expand_all, Tree.files, Tree.filter_label, Tree.find, Tree.find_regex, Tree.hint_until, Tree.main_checkout, Tree.moved_here, Tree.next_view, Tree.notes, Tree.notes_view, Tree.own_moves, Tree.project_head, Tree.reveal, Tree.root, Tree.rows, Tree.said_of_selected, Tree.scan, Tree.scan_in, Tree.scanned, Tree.scanning, Tree.scroll, Tree.sel, Tree.set_base, Tree.set_own_moves, Tree.settle, Tree.shown_base, Tree.stale, Tree.structure, Tree.toggle, Tree.view, Tree.views, Tree.walking, Tree.watched, Tree.worktree, View, View.is_worktree, View.name; core/tree: Change, Msg, Out, View, core::tree::scan::fn; text: Field, Typed |
| `core::editor::geometry` | 0.26 | 5 | 19 | core/editor: Column, Comments, Comments.lines, Comments.rows, Comments.version, Moved, core::editor::geometry::make::fn; core/root: core::ui::memo::fn; text: Annotation, Editor, Editor.lines, Editor.touched_since, Kept, Kept.anchor_rows, Kept.annotate, Kept.comment, Kept.live, Kept.remade, Kept.renders, Kept.reserve, Live, Mark, Remade.number, text::code::fn |
| `board::journal` | 0.27 | 4 | 15 | atomic: atomic::fn; board: Beat, Beat.pid, board::fn; core/shared: Event, How, Line, State, core::shared::board::compact::fn, core::shared::board::fn; text: text::session_ids::fn |
| `runtime::music::synth::band` | 0.27 | 4 | 15 | runtime: Bass, Chime, Hit, Kick, Piano, Pool, Pool.clear, Pool.play, Pool.tick, Rng, Room, Room.clear, Room.tick, Vinyl, Vinyl.clear, Vinyl.tick, runtime::music::synth::dsp::fn |
| `core::nav::hover` | 0.27 | 6 | 22 | core/shared: Here, Name, Shown; text: Row |
| `core::transcript::laid` | 0.27 | 3 | 11 | core/shared: Items; core/transcript: ItemInks, Memory, Memory.dropping, Memory.emptied, Memory.gone, Memory.held, Memory.live, Memory.recent, Memory.spare, Memory.tick, Use, Use.place, core::transcript::laid::follow::fn, core::transcript::laid::memory::fn, core::transcript::lay::fn |
| `runtime::find::worker` | 0.27 | 9 | 33 | core/shared: Ask, DirAsk, FindRules, Out, Sources; runtime: Kinds, Ordered, Pager, TextFiles, TextFiles.code, TextFiles.included, runtime::find::fn, runtime::syntax_load::fn; setup: Layered.cfg, UserConfig.find, setup::config::layers::fn; text: CodeKinds, CodeKinds.clone, text::find_member::fn |
| `runtime::tree_watching` | 0.27 | 3 | 11 | core/status: Msg; core/watch_limit: Msg; runtime: Backend, Backend.limit, Backend.start, Heard, Refused, Watcher |
| `text::decor::fill` | 0.27 | 3 | 11 | core/root: core::ui::memo::fn; text: Ask, Ask.every, Ask.lang, Ask.want, Carry, Decor, Kind, text::decor::fn, text::highlight::fn, text::syntaxes::fn |
| `core::side_chats` | 0.28 | 5 | 18 | core/shared: Outgoing, Outgoing.question, core::shared::fn; core/side_chats: Cmd, Permission, Told, core::side_chats::forks::fn, core::side_chats::names::fn; text: text::session_ids::fn |
| `runtime::lane` | 0.28 | 5 | 18 | core/agent: Cmd; core/chat_input: Cmd; core/docs: Cmd; core/library: Cmd; core/rekey: Cmd; core/root: Cmd, Own, SafeCmd; core/tree: Cmd; runtime: runtime::writer::fn |
| `agent::fork` | 0.29 | 2 | 7 | agent: Shared, Shared.forks, Shared.keys, Shared.read_only, agent::sessions::fn; core/shared: Cmd, Event; mcp: mcp::fn |
| `atomic::lock` | 0.29 | 2 | 7 | atomic: Locked, atomic::fn, atomic::in_place::fn, atomic::stop::fn; setup: setup::config::paths::fn |
| `core::app::steps::model` | 0.29 | 2 | 7 | core/root: View; core/shared: Latest, Latest.cancel, Latest.edit, Latest.resolve, Latest.start, Latest.value, Ticket |
| `core::find::list` | 0.29 | 4 | 14 | core/find: Find, Find.blank, Find.meta_of, Find.modes_of, Find.path_matches, Find.rules, Find.searched, Find.shown, Find.text_matches, FindItem, FindMode, Msg, core::find::list::dir::fn; core/shared: FindRules.rank_by_path, FindRules.rank_by_text, Order, Snippet; text: text::find_member::fn |
| `core::pointer::msg` | 0.29 | 2 | 7 | core/shared: Focus; text: Selection |
| `core::tabs::history` | 0.29 | 2 | 7 | core/shared: History, History.at, History.places, LastDoc, Visit, core::shared::renamed::fn |
| `tea_demo::runtime::disk` | 0.29 | 2 | 7 | tea_demo: FileText, Hash, Stored |
| `core::app::overlays` | 0.29 | 7 | 24 | core/agent: Agent.chip_window_open, Agent.view; core/base_pick: BasePick.window; core/codex_trust: CodexTrust.asking, CodexTrust.asking_recipe; core/conflicts: View.shows; core/docs: Docs.asks_external, Docs.conflicts_view, Docs.delta_open, Docs.float_open, Docs.library_view; core/library: View.confirm, View.prompt; core/look: Look.open; core/root: App, App.agent, App.base_pick, App.docs, App.focus, App.look, App.machine, App.overlays, App.state, App.syntaxes, App.tips, App.watch_limit, ChatView.shown, Facts.codex, core::app::side_info::fn; core/shared: Focus, State.tree; core/side: Side; core/syntax_ask: SyntaxAsk.asking; core/tips: Tips.open; core/watch_limit: WatchLimit.asking |
| `core::app::chat_view::frozen` | 0.30 | 3 | 10 | core/root: Shown; core/shared: At; core/transcript: Frozen, Frozen.items, Frozen.laid, Msg, Thread; text: Row |
| `setup::config::repo_file` | 0.30 | 3 | 10 | core/shared: RepoFile, RepoFile.allowed, RepoFile.home, RepoFile.root, RepoFile.user; setup: Problem, Problem.line, Raw, Raw.all, Raw.at, Raw.problems, Raw.torn, setup::config::agent_env::fn, setup::config::read::fn, setup::config::settings_read::fn, setup::config::trust::fn |
| `tea_demo::core::app::layout` | 0.30 | 3 | 10 | tea_demo: Areas, Areas.field, Model, Model.overlays, Model.size, Overlay, tea_demo::core::board::layout::fn, tea_demo::core::conflict_dialog::layout::fn, tea_demo::core::sizes::fn |
| `agent::api::ask` | 0.33 | 2 | 6 | agent: Image, agent::api::cli::fn, agent::api::fn; core/shared: Api |
| `agent::conn` | 0.33 | 3 | 9 | agent: Can, Fork, Shared, Shared.clone, Shared.forget, agent::fork::fn, agent::sessions::fn |
| `agent::settings` | 0.33 | 2 | 6 | agent: Shared, agent::model::fn; core/shared: Command, Event |
| `core::app::held::model` | 0.33 | 3 | 9 | core/root: Msg; core/shared: At, At.since |
| `core::base_pick` | 0.33 | 6 | 18 | core/base_pick: Answer, Cmd, Found, Stage, Window, Window.field; core/shared: Latest, Latest.resolve, Latest.start; text: Field.key, Typed, text::git_ref::fn |
| `core::chat_input` | 0.33 | 2 | 6 | core/chat_input: Composer; core/shared: At, Sent; text: DateFormat |
| `core::docs::field` | 0.33 | 1 | 3 | core/find: Msg; core/library: Msg |
| `core::editor::geometry::column` | 0.33 | 1 | 3 | core/editor: Flags, Texts |
| `core::help` | 0.33 | 1 | 3 | keys: Pane |
| `core::library::prompt` | 0.33 | 1 | 3 | text: Field, Field.cursor, Field.replace_at, Field.text |
| `core::lsp::msgs` | 0.33 | 6 | 18 | core/lsp: Run, Want; core/shared: Answer, CallItem, Choice, Cmd, Event, Kind, Language, Listed |
| `core::nav::occ` | 0.33 | 4 | 12 | core/shared: Access, At, Mark, Occurrence, Occurrence.access, Occurrence.from, Occurrence.line, Occurrence.to |
| `core::shared::base_hash` | 0.33 | 1 | 3 | text: Shared, Shared.as_bytes, Shared.len, text::note_hash::fn |
| `core::shared::disk` | 0.33 | 1 | 3 | core/shared: Rev, Structure |
| `core::shared::find_grep` | 0.33 | 2 | 6 | core/shared: FindRules; text: CodeKinds, PathQuery, text::find_member::fn |
| `core::shared::items` | 0.33 | 2 | 6 | core/shared: Facts, Index, Index.agents, Index.asked, Index.command_before, Index.fronted, Index.inserted, Index.mark, Index.marked, Index.moved, Index.open, Index.question, Index.set, Index.size, Index.stepping, Index.tool, Index.user, Item, core::shared::items::index::fn |
| `core::shared::lsp::client` | 0.33 | 3 | 9 | core/shared: CallItem, Encoding, Occurrence, Place, Progress, Symbol |
| `core::shared::nav` | 0.33 | 1 | 3 | core/shared: Focus; text: Row |
| `runtime::find::read` | 0.33 | 4 | 12 | core/shared: Ask, Hit; runtime: runtime::find::file::fn, runtime::find::fn; text: text::find_member::fn |
| `text::markdown::wrap` | 0.33 | 2 | 6 | text: Ink, Row, Tone, text::ink::fn |
| `core::tabs` | 0.35 | 8 | 23 | core/shared: LastDoc, LastDoc.path, Saved, Saved.active, Saved.clock, Saved.docs, Saved.history, Saved.used, Ticket, core::shared::renamed::fn; core/tabs: Classes, Facts, Files, History, History.moved, History.rename, History.saved, History.step, Msg, Went |
| `tea_demo::core::board::saved` | 0.35 | 6 | 17 | tea_demo: Hue, Seed, Seed.0, Tile, TileId, tea_demo::core::board::fn |
| `core::ui::screen` | 0.36 | 9 | 25 | core/agent: Agent.full_screen, Agent.hold; core/docs: Docs.writer; core/editor: Pass, Seen.float, Writer.seen; core/root: App, Layer, Overlay, core::app::query::fn, core::ui::float::fn, core::ui::layers::fn, core::ui::layout::fn; core/shared: Focus; core/side: Side |
| `core::large::write` | 0.36 | 4 | 11 | core/large: Draft, Draft.clone, Draft.edits, Draft.edits_mut, Draft.is_over, Draft.memory, Scan, Told, Written; core/shared: Latest, Latest.resolve, Latest.start, Ticket; text: Edits.edited, Edits.lines, Edits.replace |
| `runtime::abort` | 0.36 | 4 | 11 | core/root: Cmd, Msg, Task; core/shared: Ticket |
| `text::markdown::fence` | 0.36 | 4 | 11 | core/root: core::ui::memo::fn; text: Carry, Kind, text::highlight::fn, text::markdown::code::fn, text::markdown::table_find::fn |
| `tea_demo::core::store` | 0.37 | 7 | 19 | tea_demo: FileText, FileText.hash, FileText.text, Hash, Latest, Latest.resolve, Latest.start, Latest.value, Stored, Stored.backup, Stored.file, Ticket, tea_demo::core::store::update::fn |
| `atomic::in_place` | 0.38 | 3 | 8 | atomic: atomic::fn, atomic::lock::fn, atomic::stop::fn |
| `core::docs::plain` | 0.38 | 3 | 8 | core/docs: EditorPlain, LibraryPlain; core/find: Msg; core/tree: Msg; core/work: Msg |
| `core::key_seq` | 0.38 | 6 | 16 | keys: Key, Keymap, Pane |
| `core::shared::agent` | 0.38 | 3 | 8 | core/shared: Attachment, Pick, Question, ToolInfo, ToolState |
| `runtime::music` | 0.38 | 3 | 8 | runtime: Synth, Teller, runtime::music::output::fn |
| `setup::sync::land` | 0.38 | 3 | 8 | atomic: Locked, atomic::fn, atomic::in_place::fn, atomic::lock::fn; setup: setup::sync::git::fn |
| `tea_demo::core::status_bar::view` | 0.38 | 3 | 8 | tea_demo: Msg, Notice, Seed, StatusBar, Ui, Ui.buffer |
| `text::markdown::doc_comment::md` | 0.38 | 3 | 8 | text: Finder, Mark, text::markdown::blocks::fn, text::markdown::doc_comment::fn, text::markdown::fence::fn |
| `core::look` | 0.38 | 10 | 26 | core/fonts: Cmd, FontTip, FontTip.view, Key, Msg, Out, SafeCmd, Shown.button, Shown.items, Shown.selected, Shown.tip; core/picker: Hit, Key, Msg, Out, Shown.list, Shown.theme, ThemePicker, ThemePicker.open, ThemePicker.view |
| `core::sound` | 0.39 | 7 | 18 | core/attention: Attention, Attention.blinking, Attention.blinks, Attention.focused, Attention.fork_since, Attention.forks, Attention.forks_since, Attention.since, Attention.sound, Msg, Out, SafeCmd; core/music: Cmd, Msg, Music, Music.view, Out, Shown.lit |
| `core::ui::tree_head` | 0.40 | 2 | 5 | core/root: Frame, Frame.find_regex, Frame.tree_base, Theme, Theme.acc, Theme.acc2, Theme.bg, Theme.dim, Theme.fg, core::ui::find_query::fn |
| `runtime::find::pages` | 0.40 | 10 | 25 | core/shared: Ask, Ask.text, FindRules, Hit; docs: docs::tree::fn; runtime: Compiled, TextFiles, TextFiles.code, runtime::find::fn, runtime::find::read::fn; text: PathQuery, text::find_member::fn |
| `session::messages` | 0.40 | 2 | 5 | core/shared: Message; session: Tail |
| `tea_demo::runtime::watch` | 0.40 | 2 | 5 | tea_demo: Msg |
| `text::markdown::change` | 0.40 | 2 | 5 | core/root: Fast; text: Mark |
| `core::lsp` | 0.41 | 16 | 39 | core/lsp: Held, Looked.on, LspCmd, Msg, News, Other, Out, Seen, Seen.active, Seen.allowed, Seen.held, Seen.now, Seen.root, View, Why, core::lsp::life::fn, core::lsp::shows::fn, core::lsp::sync::fn; core/shared: Answer, Cmd, Kind, Language, Latest, Latest.cancel, Latest.resolve, Latest.start, Latest.waiting, Limits, Shows, core::shared::lsp::entry::fn, core::shared::lsp::shows::fn |
| `core::link::cmd` | 0.43 | 3 | 7 | core/shared: Api, Cmd, Kind |
| `core::logs` | 0.43 | 6 | 14 | text: DocLog, Loglet, Loglets, Shared, SharedLog |
| `core::find::view` | 0.44 | 4 | 9 | core/find: FindMode; core/shared: Note, Symbol; text: Field, Kept |
| `setup::config::read` | 0.44 | 8 | 18 | setup: Lists, Origin, Parts.config, Parts.problems, Path, UserConfig, setup::config::merge::fn, setup::config::parts::fn, setup::config::scan::fn, setup::config::sizes::fn |
| `text::highlight` | 0.44 | 4 | 9 | core/root: Theme, Theme.acc, Theme.acc2, Theme.add, Theme.del, Theme.dim; text: Engine.generation, Engine.set, Syntaxes, text::syntaxes::fn |
| `text::ink` | 0.44 | 8 | 18 | core/root: Theme, Theme.acc, Theme.acc2, Theme.add, Theme.bg, Theme.del, Theme.dim, Theme.fg, Theme.line, Theme.panel, Theme.sel, core::ui::theme::fn; docs: docs::delta::fn; text: Kind, text::counts::fn, text::markdown::table::fn |
| `text::syntaxes` | 0.44 | 4 | 9 | text: Carry, Config, Kind, text::highlight::fn, text::syntax_refs::fn |
| `core::large` | 0.45 | 10 | 22 | core/large: Draft, Saved; core/shared: Part, Ticket, Waiting; text: LineIndex, Read |
| `core::side_chats::forks` | 0.45 | 5 | 11 | core/shared: Choice, DiffView; core/side_chats: Out, core::side_chats::fn, core::side_chats::names::fn |
| `docs::delta` | 0.45 | 5 | 11 | text: Hue, Ink, Row, Tone, text::ink::fn, text::markdown::wrap::fn |
| `session::watch` | 0.45 | 5 | 11 | core/shared: Message, Output, State |
| `core::app::tab::model` | 0.50 | 2 | 4 | keys: Pane |
| `core::board_link::cmd` | 0.50 | 1 | 2 | core/shared: Event |
| `core::conflicts::explain` | 0.50 | 1 | 2 | core/shared: Api |
| `core::conflicts::text` | 0.50 | 2 | 4 | core/conflicts: Version, Waiting, Waiting.after_choice, Waiting.apart, Waiting.changed, Waiting.lost, Waiting.ours, Waiting.versions |
| `core::conflicts::view` | 0.50 | 1 | 2 | core/conflicts: Row |
| `core::find::symbols` | 0.50 | 2 | 4 | core/shared: Symbol |
| `core::shared::board::state_posts` | 0.50 | 2 | 4 | core/shared: Post, core::shared::board::fn |
| `core::shared::large_doc` | 0.50 | 2 | 4 | core/shared: BaseHash; text: Kind |
| `core::shared::lsp::entry` | 0.50 | 2 | 4 | core/shared: Listed, core::shared::lsp::choice::fn |
| `core::shared::saved_tabs` | 0.50 | 2 | 4 | core/shared: LastDoc |
| `core::shared::telemetry` | 0.50 | 1 | 2 | keys: Pane |
| `core::shared::wrap` | 0.50 | 1 | 2 | text: text::code::fn |
| `core::terms_io::input` | 0.50 | 1 | 2 | core/shared: Output, Output.command, Output.done, Output.dropped, Output.exit, Output.text |
| `core::ui::thread_chips` | 0.50 | 1 | 2 | core/shared: core::shared::fn |
| `docs::search` | 0.50 | 3 | 6 | core/shared: Note; docs: docs::search_lines::fn; text: text::find_member::fn |
| `docs::structure::check` | 0.50 | 3 | 6 | core/shared: Structure, Structure.entries, core::shared::structure::fn |
| `lsp::group` | 0.50 | 2 | 4 | procs: procs::fn |
| `lsp::messages` | 0.50 | 1 | 2 | core/shared: Kind |
| `main::args` | 0.50 | 1 | 2 | setup: setup::config::paths::fn |
| `session::output` | 0.50 | 2 | 4 | core/shared: Output; session: session::echo::fn |
| `session::screen` | 0.50 | 1 | 2 | session: Recorder |
| `setup::config::settings_read` | 0.50 | 1 | 2 | atomic: atomic::lock::fn |
| `setup::sync` | 0.50 | 1 | 2 | atomic: atomic::fn |
| `setup::sync::lock` | 0.50 | 1 | 2 | setup: setup::config::paths::fn |
| `text::code_kinds` | 0.50 | 1 | 2 | text: text::syntaxes::fn |
| `text::loglet` | 0.50 | 3 | 6 | text: Op, Op.is_noop |
| `text::select` | 0.50 | 2 | 4 | text: Range, Range.cols, text::boxtable::fn |
| `core::terms_io` | 0.53 | 8 | 15 | core/shared: Command, Message, News, Snap; core/terms_io: Mouse, Terminals, Terminals.pane, Terminals.view |
| `responsiveness` | 0.53 | 8 | 15 | core/shared: Event, Trigger; keys: Pane, keys::actions::fn |
| `core::conflicts` | 0.56 | 23 | 41 | core/conflicts: Explain, Light, Light.clone, Lost, Row, View, Window.len, core::conflicts::explain::fn, core::conflicts::text::fn, core::conflicts::view::fn; core/shared: Api, BaseHash, BaseHash.clone, Stamp |
| `text::softstop` | 0.57 | 4 | 7 | text: Table, Table.bottom, Table.lines, Table.top, text::boxtable::fn |
| `core::base_pick::git` | 0.60 | 3 | 5 | core/shared: Ticket |
| `core::shared::items::index` | 0.60 | 3 | 5 | core/shared: Item |
| `core::shared::tree::scan` | 0.60 | 3 | 5 | core/shared: Change, Made |
| `core::ui::memo` | 0.60 | 3 | 5 | core/shared: Facts, Facts.key; text: text::counts::fn |
| `runtime::music::synth::master` | 0.60 | 3 | 5 | runtime: Svf, runtime::music::synth::dsp::fn |
| `text::field` | 0.60 | 3 | 5 | text: Editor, Editor.anchor, Editor.col, Editor.commit, Editor.delete_selection, Editor.end, Editor.end_group, Editor.line_move, Editor.lines, Editor.redo, Editor.selected_text, Editor.selection, Editor.set_text, Editor.type_str, Editor.undo, Editor.want_x, text::editor::fn |
| `text::loglets` | 0.60 | 3 | 5 | text: Loglet, Shared |
| `core::background` | 0.61 | 11 | 18 | core/background: core::background::view::fn; core/shared: LogFailure, Proc, core::shared::procs::fn, core::shared::session::fn |
| `core::names` | 0.62 | 5 | 8 | core/shared: Item, Items, Told.asked, Told.complete, Told.size |
| `text::windows` | 0.64 | 9 | 14 | text: Found, Found.end, Found.kind, Found.start, Found.whole, Line, LineIndex, LineIndex.block, LineIndex.bytes, LineIndex.line_at_block, LineIndex.lines, LineIndex.newline_block, LineIndex.reach, Ring, Ring.cap, Ring.held, Ring.parts, Ring.push, Ring.ranges, Ring.slice, text::windows::look::fn |
| `core::find::rank` | 0.67 | 2 | 3 | core/shared: Ask |
| `core::transcript::laid::memory` | 0.67 | 2 | 3 | core/transcript: Entry, Entry.rows |
| `lsp::detect` | 0.67 | 2 | 3 | core/shared: Language, Language.name |
| `session::echo` | 0.67 | 2 | 3 | session: session::output::fn |
| `setup::config::sizes` | 0.67 | 4 | 6 | setup: setup::config::scan::fn |
| `setup::fonts::recipe` | 0.67 | 6 | 9 | atomic: atomic::in_place::fn; setup: setup::config::change::fn, setup::config::paths::fn |
| `tea_demo::core::board::tile` | 0.67 | 6 | 9 | tea_demo: Rng, Rng.below, Seed, Seed.0 |
| `tea_demo::runtime::budget` | 0.67 | 2 | 3 | tea_demo: Telemetry |
| `text::codex_hooks` | 0.67 | 2 | 3 | text: text::hooks::fn |
| `text::markdown::kept::notes` | 0.67 | 2 | 3 | text: Row |
| `text::merge3::pairs` | 0.67 | 2 | 3 | text: Hunk |
| `runtime::tree_walk` | 0.69 | 9 | 13 | atomic: atomic::in_place::fn; core/shared: Scan, Scan.root, Scan.want, Want; docs: docs::tree::fn |
| `core::agent_log` | 0.71 | 5 | 7 | core/shared: LogFailure, LogFailure.words |
| `core::app::forks::pending` | 0.71 | 5 | 7 | core/root: Then; core/shared: Question |
| `core::link_open` | 0.73 | 24 | 33 | core/shared: Latest, Latest.edit, Latest.resolve, Latest.start, Latest.value, Latest.waiting, Ticket; text: Found, Found.end, Found.start, Found.target, Target, text::link_ref::fn |
| `core::recaps` | 0.73 | 8 | 11 | core/shared: RecapInput |
| `text::markdown::table_find` | 0.73 | 11 | 15 | text: text::markdown::blocks::fn, text::markdown::fence::fn, text::markdown::table_dash::fn, text::markdown::table_grid::fn |
| `core::shared::board::events` | 0.75 | 6 | 8 | core/shared: End; text: text::session_ids::fn |
| `core::shared::tree::listing` | 0.75 | 6 | 8 | core/shared: Kind, Row |
| `runtime::folder_watch` | 0.75 | 9 | 12 | atomic: atomic::in_place::fn; runtime: Given, Given.clear, Given.clone, Given.note |
| `setup::fonts` | 0.75 | 3 | 4 | setup: setup::config::paths::fn |
| `text::merge3` | 0.75 | 3 | 4 | text: Side |
| `text::windows::edits` | 0.75 | 6 | 8 | text: Line, Windows |
| `core::tabs::whose` | 0.77 | 10 | 13 | core/shared: Latest, Latest.resolve, Latest.start, Latest.value, Latest.waiting, Ticket |
| `core::shared::state` | 0.78 | 7 | 9 | core/shared: History, Saved |
| `core::reviews` | 0.80 | 4 | 5 | core/shared: At, At.instant, At.local |
| `runtime::frames` | 0.80 | 16 | 20 | runtime: Hold, Shared |
| `tea_demo::runtime::frames` | 0.83 | 5 | 6 | tea_demo: Telemetry |
| `runtime::tree_watcher` | 0.85 | 11 | 13 | runtime: Given, Given.forget, Given.note |
| `text::ot` | 0.88 | 7 | 8 | text: text::ot::scan::fn |
| `bin::zendo-mock-agent::tasks` | 1.00 | 1 | 1 |  |
| `bin::zendo-mock-lsp::main` | 1.00 | 2 | 2 |  |
| `bin::zendo-mock-lsp::script` | 1.00 | 4 | 4 |  |
| `core::app::chat_view::follow` | 1.00 | 1 | 1 |  |
| `core::attention` | 1.00 | 4 | 4 |  |
| `core::chat_input::tools` | 1.00 | 2 | 2 |  |
| `core::codex_trust` | 1.00 | 11 | 11 |  |
| `core::copies` | 1.00 | 5 | 5 |  |
| `core::ending` | 1.00 | 5 | 5 |  |
| `core::fonts` | 1.00 | 11 | 11 |  |
| `core::hold` | 1.00 | 3 | 3 |  |
| `core::images` | 1.00 | 3 | 3 |  |
| `core::library::worktree` | 1.00 | 1 | 1 |  |
| `core::lsp::life` | 1.00 | 1 | 1 |  |
| `core::meta` | 1.00 | 6 | 6 |  |
| `core::music` | 1.00 | 3 | 3 |  |
| `core::nav::comments` | 1.00 | 4 | 4 |  |
| `core::picker` | 1.00 | 8 | 8 |  |
| `core::shared::agent::attach` | 1.00 | 1 | 1 |  |
| `core::shared::agent_env` | 1.00 | 3 | 3 |  |
| `core::shared::find_rules` | 1.00 | 13 | 13 |  |
| `core::shared::history` | 1.00 | 7 | 7 |  |
| `core::shared::large_draw` | 1.00 | 1 | 1 |  |
| `core::shared::latest` | 1.00 | 1 | 1 |  |
| `core::shared::lsp::choice` | 1.00 | 1 | 1 |  |
| `core::shared::lsp::position` | 1.00 | 1 | 1 |  |
| `core::shared::lsp::shows` | 1.00 | 1 | 1 |  |
| `core::shared::lsp::values` | 1.00 | 3 | 3 |  |
| `core::shared::note::sums` | 1.00 | 1 | 1 |  |
| `core::shared::notes_repo` | 1.00 | 1 | 1 |  |
| `core::shared::place` | 1.00 | 1 | 1 |  |
| `core::shared::procs` | 1.00 | 2 | 2 |  |
| `core::shared::profile` | 1.00 | 5 | 5 |  |
| `core::shared::structure` | 1.00 | 4 | 4 |  |
| `core::shared::tree::base` | 1.00 | 1 | 1 |  |
| `core::shared::tree::worktree` | 1.00 | 1 | 1 |  |
| `core::side` | 1.00 | 7 | 7 |  |
| `core::status` | 1.00 | 3 | 3 |  |
| `core::syntax_ask` | 1.00 | 6 | 6 |  |
| `core::tips` | 1.00 | 5 | 5 |  |
| `core::titles` | 1.00 | 8 | 8 |  |
| `core::ui::theme` | 1.00 | 4 | 4 |  |
| `core::version` | 1.00 | 4 | 4 |  |
| `core::watch_limit` | 1.00 | 8 | 8 |  |
| `keys::key` | 1.00 | 1 | 1 |  |
| `keys::pane` | 1.00 | 2 | 2 |  |
| `lsp::disk` | 1.00 | 2 | 2 |  |
| `lsp::programs` | 1.00 | 5 | 5 |  |
| `lsp::queue` | 1.00 | 5 | 5 |  |
| `lsp::wire` | 1.00 | 2 | 2 |  |
| `repo` | 1.00 | 1 | 1 |  |
| `runtime::block_sum` | 1.00 | 1 | 1 |  |
| `runtime::budget` | 1.00 | 3 | 3 |  |
| `runtime::digest` | 1.00 | 2 | 2 |  |
| `runtime::given_paths` | 1.00 | 1 | 1 |  |
| `runtime::music::synth::dsp` | 1.00 | 4 | 4 |  |
| `runtime::music::synth::room` | 1.00 | 7 | 7 |  |
| `runtime::terminal::crash` | 1.00 | 1 | 1 |  |
| `runtime::tty` | 1.00 | 7 | 7 |  |
| `setup::config::cut` | 1.00 | 1 | 1 |  |
| `setup::config::merge` | 1.00 | 2 | 2 |  |
| `setup::config::scan` | 1.00 | 6 | 6 |  |
| `setup::exe` | 1.00 | 1 | 1 |  |
| `setup::fonts::remote` | 1.00 | 12 | 12 |  |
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

## Cycles

A cycle is a set of two or more groups that all reach each other through the pairs of nodes of the graph: no group of it can be read, tested or moved without the others. One fewest cut is the pairs of groups whose removal leaves no cycle, with the fewest pairs of nodes; its key counts these pairs of nodes, and "Items of the keys" lists them.

### Components of `src/core`

- 6 groups, 656 pairs inside: `agent`, `docs`, `editor`, `jobs`, `root`, `transcript`

One fewest cut (`graph_component_cycle_cut`); its pairs of nodes: 17.

| Pair of groups | Pairs |
| --- | ---: |
| `agent` → `root` | 6 |
| `docs` → `root` | 5 |
| `editor` → `root` | 2 |
| `jobs` → `root` | 3 |
| `transcript` → `root` | 1 |

### Top modules of `src/`, without the pairs of `graph_core_to_io`

- 14 groups, 1248 pairs inside: `agent`, `atomic`, `board`, `core`, `docs`, `lsp`, `mcp`, `procs`, `responsiveness`, `runtime`, `session`, `setup`, `telemetry`, `text`

One fewest cut (`graph_top_cycle_cut`); its pairs of nodes: 32.

| Pair of groups | Pairs |
| --- | ---: |
| `atomic` → `setup` | 1 |
| `docs` → `setup` | 2 |
| `responsiveness` → `core` | 4 |
| `setup` → `runtime` | 2 |
| `text` → `core` | 21 |
| `text` → `docs` | 1 |
| `text` → `setup` | 1 |

## Items of the keys

### `graph_cross_edges`

- `agent::api::cli::fn → core::shared::agent::api::Api` (reads, uses), weight 12
- `agent::api::fn → core::shared::agent::api::Api` (reads, uses), weight 12
- `board::tools::fn → core::shared::board::events::Msg` (reads, uses), weight 12
- `board::tools::fn → core::shared::board::state::State` (reads, uses), weight 12
- `board::tools_posts::fn → core::shared::board::events::Post` (reads, uses), weight 12
- `board::tools_posts::fn → core::shared::board::state_posts::PostState` (reads, uses), weight 12
- `board::tools_posts::fn → core::shared::board::state_posts::Lease` (reads), weight 12
- `board::watch::Watch → core::shared::board::state::State` (reads, uses), weight 12
- `core::app::after::fn → keys::Keymap` (reads), weight 12
- `core::app::at_keys::fn → keys::Keymap` (reads), weight 12
- `core::app::base_pick::fn → keys::Keymap` (reads), weight 12
- `core::app::chat::fn → keys::Keymap` (reads), weight 12
- `core::app::chat_keys::fn → keys::Keymap` (reads), weight 12
- `core::app::chat::prompt::fn → text::editor::Editor` (reads), weight 12
- `core::app::chip_keys::fn → keys::Keymap` (reads), weight 12
- `core::app::cli::fn → keys::Keymap` (reads), weight 12
- `core::app::code_nav::hover::fn → text::editor::Editor` (reads), weight 12
- `core::app::code_nav::hover::lay::fn → text::markdown::Rendered` (reads), weight 12
- `core::app::code_nav::fn → keys::Keymap` (reads), weight 12
- `core::app::cli::codex_keys::fn → keys::Keymap` (reads), weight 12
- `core::app::conflict::fn → keys::Keymap` (reads), weight 12
- `core::app::count::fn → responsiveness::Responsiveness` (reads), weight 12
- `core::app::date_keys::fn → keys::Keymap` (reads), weight 12
- `core::app::delta::fn → text::editor::Editor` (reads), weight 12
- `core::app::field_keys::fn → keys::Keymap` (reads), weight 12
- `core::app::files_apply::fn → keys::Keymap` (reads), weight 12
- `core::app::find::fn → keys::Keymap` (reads), weight 12
- `core::app::fit::model::fn → text::editor::Editor` (reads), weight 12
- `core::app::float::fn → keys::Keymap` (reads), weight 12
- `core::app::hold::fn → keys::Keymap` (reads), weight 12
- `core::app::input::fn → keys::Keymap` (reads), weight 12
- `core::app::modes::fn → keys::Keymap` (reads), weight 12
- `core::app::input::overlay_keys::fn → keys::Keymap` (reads), weight 12
- `core::app::questions::fn → keys::Keymap` (reads), weight 12
- `core::app::selection::fn → text::select::Selection` (reads, uses), weight 12
- `core::app::selection::copy::fn → keys::Keymap` (reads), weight 12
- `core::app::shown::Shown → text::markdown::Rendered` (reads), weight 12
- `core::app::sound::fn → keys::Keymap` (reads), weight 12
- `core::app::spec::fn → keys::Keymap` (reads), weight 12
- `core::app::step::fn → keys::Keymap` (reads), weight 12
- `core::app::syntax_question::fn → keys::Keymap` (reads), weight 12
- `core::app::terminal::fn → keys::Keymap` (reads), weight 12
- `core::app::tips::fn → keys::Keymap` (reads), weight 12
- `core::app::chat_view::transcript::Transcript → text::softstop::SoftStop` (has, reads), weight 12
- `core::app::tree::fn → keys::Keymap` (reads), weight 12
- `core::app::undo::fn → keys::Keymap` (reads), weight 12
- `core::app::version::fn → keys::Keymap` (reads), weight 12
- `core::app::watch_limit::fn → keys::Keymap` (reads), weight 12
- `core::app::work::fn → text::editor::Editor` (reads), weight 12
- `core::app::work::review::fn → keys::Keymap` (reads), weight 12
- `core::app::worktree::fn → keys::Keymap` (reads), weight 12
- `core::app::write::fn → keys::Keymap` (reads), weight 12
- `core::base_pick::fn → text::field::Field` (reads), weight 12
- `core::base_pick::window::Window → text::field::Field` (has, reads, uses), weight 12
- `core::chat_input::composer::Composer → text::editor::Editor` (has, reads, uses), weight 12
- `core::editor::edits::fn → text::editor::Editor` (reads, uses), weight 12
- `core::editor::geometry::Document → text::editor::Editor` (reads, uses), weight 12
- `core::editor::geometry::Document → text::markdown::kept::Kept` (has, reads, uses), weight 12
- `core::editor::geometry::Document → text::markdown::kept::sums::Remade` (reads), weight 12
- `core::editor::geometry::make::fn → text::markdown::kept::sums::Remade` (reads, uses), weight 12
- `core::editor::reader::Reader → text::softstop::SoftStop` (has, reads), weight 12
- `core::editor::step::fn → text::editor::Editor` (reads, uses), weight 12
- `core::editor::writer::Writer → text::editor::Editor` (reads, uses), weight 12
- `core::find::Find → text::code_kinds::CodeKinds` (has, reads, uses), weight 12
- `core::find::Find → text::field::Field` (has, reads, uses), weight 12
- `core::large::answer::fn → text::windows::Read` (reads, uses), weight 12
- `core::large::draft::Written → text::windows::index::LineIndex` (reads), weight 12
- `core::large::draft::Draft → text::windows::edits::Edits` (has, reads, uses), weight 12
- `core::large::draft::Draft → text::windows::index::LineIndex` (reads), weight 12
- `core::large::owner::Large → text::windows::Shape` (has, reads, uses), weight 12
- `core::large::owner::Large → text::windows::Read` (has, reads, uses), weight 12
- `core::large::owner::Large → text::windows::Windows` (reads, uses), weight 12
- `core::large::write::Writing → text::windows::edits::Edits` (reads), weight 12
- `core::library::prompt::FilePrompt → text::field::Field` (has, reads, uses), weight 12
- `core::library::Library → text::field::Field` (reads), weight 12
- `core::link_open::LinkAsk → text::link_ref::Found` (has, reads, uses), weight 12
- `core::pointer::Gesture → text::select::Selection` (has, reads, uses), weight 12
- `core::rekey::hints::fn → keys::pane::Pane` (reads, uses), weight 12
- `core::rekey::hints::fn → keys::seq::KeySeq` (reads, uses), weight 12
- `core::rekey::view::fn → keys::pane::Pane` (reads), weight 12
- `core::rekey::view::fn → keys::seq::KeySeq` (reads, uses), weight 12
- `core::rekey::Rekey → keys::Keymap` (reads, uses), weight 12
- `core::shared::base_hash::BaseHash → text::shared::Shared` (has, reads, uses), weight 12
- `core::shared::note::Note → text::shared::Shared` (has, reads, uses), weight 12
- `core::shared::own_text::OwnText → text::loglets::Loglets` (has, reads), weight 12
- `core::transcript::lay::fn → text::ink::Row` (reads, uses), weight 12
- `core::transcript::lay::fn → text::markdown::Rendered` (reads), weight 12
- `core::transcript::lay::ItemInks → text::decor::chat::Code` (has, reads), weight 12
- `core::transcript::lay::after::fn → text::ink::Row` (reads, uses), weight 12
- `core::ui::base_pick::fn → text::field::Field` (reads), weight 12
- `core::ui::chat::fn → keys::Keymap` (reads), weight 12
- `core::ui::cli::fn → keys::Keymap` (reads), weight 12
- `core::ui::codex_trust::fn → keys::Keymap` (reads), weight 12
- `core::ui::delta_pane::fn → keys::Keymap` (reads), weight 12
- `core::ui::delta_pane::fn → text::decor::Decor` (reads), weight 12
- `core::ui::find::fn → keys::Keymap` (reads), weight 12
- `core::ui::find::fn → text::field::Field` (reads), weight 12
- `core::ui::find_query::fn → keys::Keymap` (reads), weight 12
- `core::ui::find_query::fn → text::field::Field` (reads), weight 12
- `core::ui::find_symbols::fn → text::field::Field` (reads), weight 12
- `core::ui::float::fn → keys::Keymap` (reads), weight 12
- `core::ui::layout::fn → text::editor::Editor` (reads), weight 12
- `core::ui::overlay_keys::fn → keys::Keymap` (reads), weight 12
- `core::ui::paint::fn → keys::Keymap` (reads), weight 12
- `core::ui::read_hints::fn → keys::Keymap` (reads), weight 12
- `core::ui::read_window::fn → text::decor::Decor` (reads), weight 12
- `core::ui::read_window::fn → text::markdown::kept::Kept` (reads, uses), weight 12
- `core::ui::read_window::fn → text::markdown::kept::view::BlockView` (reads, uses), weight 12
- `core::ui::rekey::fn → keys::Keymap` (reads), weight 12
- `core::ui::status_keys::fn → keys::Keymap` (reads), weight 12
- `core::ui::tree::fn → keys::Keymap` (reads), weight 12
- `core::ui::watch_limit::fn → keys::Keymap` (reads), weight 12
- `core::ui::write::fn → text::editor::Editor` (reads), weight 12
- `core::ui::write::write_shown::fn → text::editor::Editor` (reads), weight 12
- `core::ui::write::write_window::fn → text::decor::Decor` (reads), weight 12
- `core::ui::write::write_window::fn → text::ink::Row` (reads, uses), weight 12
- `core::ui::write::write_window::fn → text::markdown::kept::Kept` (reads, uses), weight 12
- `core::ui::write::write_window::fn → text::markdown::kept::live::Live` (reads, uses), weight 12
- `core::ui::write::write_window::fn → text::markdown::kept::view::BlockView` (reads, uses), weight 12
- `core::ui::write::write_window::fn → text::markdown::Rendered` (reads), weight 12
- `core::ui::write::write_window::Part → text::markdown::kept::live::Live` (reads, uses), weight 12
- `core::ui::write::write_window::Part → text::markdown::kept::view::BlockView` (reads, uses), weight 12
- `core::work::Work → text::decor::delta::DiffAsk` (reads), weight 12
- `core::work::Work → text::markdown::Rendered` (reads), weight 12
- `docs::structure::check::fn → core::shared::structure::Structure` (reads, uses), weight 12
- `docs::tree::fn → core::shared::tree::scan::Scan` (reads, uses), weight 12
- `lsp::detect::fn → core::shared::lsp::entry::Language` (reads, uses), weight 12
- `lsp::session::fn → core::shared::lsp::client::Limits` (reads), weight 12
- `lsp::tokens::fn → core::shared::lsp::values::Token` (reads, uses), weight 12
- `main::fn → core::app::app_config::Config` (reads, uses), weight 12
- `main::run::fn → core::shared::agent_env::AgentEnv` (reads, uses), weight 12
- `main::run::fn → setup::config::layers::Layered` (reads), weight 12
- `main::run::fn → setup::config::UserConfig` (reads, uses), weight 12
- `runtime::driver::Driver → core::leaving::Leaving` (reads), weight 12
- `runtime::driver::Driver → setup::config::layers::Layered` (reads), weight 12
- `runtime::driver::Driver → setup::config::UserConfig` (reads), weight 12
- `runtime::driver::Driver → telemetry::Telemetry` (reads, uses), weight 12
- `runtime::exit_words::fn → core::writes::view::View` (reads), weight 12
- `runtime::exit_words::fn → core::writes::Writes` (reads), weight 12
- `runtime::find::fn → text::code_kinds::CodeKinds` (reads), weight 12
- `runtime::find::worker::fn → setup::config::layers::Layered` (reads), weight 12
- `runtime::find::worker::fn → setup::config::UserConfig` (reads), weight 12
- `runtime::find::worker::State → text::code_kinds::CodeKinds` (reads, uses), weight 12
- `runtime::large_save::fn → text::windows::edits::Edits` (reads), weight 12
- `runtime::link_resolve::fn → docs::link_find::Bases` (reads, uses), weight 12
- `runtime::perform_files::fn → text::shared::Shared` (reads), weight 12
- `runtime::perform_settings::fn → keys::pane::Pane` (reads), weight 12
- `runtime::perform_settings::fn → setup::config::layers::Layered` (reads), weight 12
- `runtime::perform_settings::fn → setup::config::UserConfig` (reads, uses), weight 12
- `runtime::perform_view::fn → docs::delta::Delta` (reads), weight 12
- `runtime::perform_view::fn → text::decor::delta::DiffAsk` (reads, uses), weight 12
- `runtime::perform_view::fn → text::decor::delta::DeltaText` (reads), weight 12
- `runtime::pointer::fn → text::select::Selection` (reads, uses), weight 12
- `runtime::range_read::fn → text::windows::Read` (reads), weight 12
- `runtime::range_scan::fn → text::windows::index::LineIndex` (reads, uses), weight 12
- `runtime::range_scan::Going → text::windows::index::LineIndex` (has, reads), weight 12
- `runtime::services::Services → session::Sessions` (has, reads, uses), weight 12
- `runtime::services::Services → telemetry::Telemetry` (has, reads), weight 12
- `runtime::syntax_load::fn → text::syntaxes::Engine` (reads, uses), weight 12
- `runtime::syntax_load::Loader → text::syntaxes::Syntaxes` (has, reads, uses), weight 12
- `setup::config::consent_ask::fn → core::shared::agent_env::RepoFile` (reads, uses), weight 12
- `setup::config::file_choice::fn → core::shared::agent_env::Sources` (reads, uses), weight 12
- `setup::config::layers::fn → core::shared::agent_env::Sources` (reads, uses), weight 12
- `setup::config::lsp_choice::fn → core::shared::lsp::choice::Listed` (reads), weight 12
- `setup::config::lsp_choice::fn → core::shared::lsp::entry::Entry` (reads, uses), weight 12
- `setup::config::lsp_write::fn → core::shared::lsp::entry::Entry` (reads, uses), weight 12
- `setup::config::notes::Notes → core::shared::notes_repo::NotesRepo` (has, reads, uses), weight 12
- `setup::config::profile::fn → core::shared::profile::Profile` (reads, uses), weight 12
- `setup::config::repo_file::fn → core::shared::agent_env::RepoFile` (reads, uses), weight 12
- `setup::config::trust::fn → core::shared::agent_env::AgentEnv` (reads, uses), weight 12
- `setup::config::trust::fn → core::shared::agent_env::Sources` (reads, uses), weight 12
- `setup::doctor::agent_checks::fn → core::shared::agent_env::AgentEnv` (reads), weight 12
- `setup::doctor::checks::fn → core::shared::agent_env::AgentEnv` (reads), weight 12
- `setup::doctor::claude_task::fn → core::shared::agent_env::AgentEnv` (reads), weight 12
- `setup::doctor::fix::fn → core::shared::structure::Structure` (reads, uses), weight 12
- `setup::doctor::fix::fn → docs::structure::check::Report` (reads), weight 12
- `setup::doctor::lsp::fn → core::shared::lsp::entry::Language` (reads, uses), weight 12
- `setup::doctor::lsp_place::Place → core::shared::agent_env::AgentEnv` (reads), weight 12
- `setup::doctor::fn → core::shared::agent_env::AgentEnv` (reads), weight 12
- `setup::doctor::off::fn → core::shared::agent_env::AgentEnv` (reads), weight 12
- `setup::doctor::project::fn → core::shared::agent_env::AgentEnv` (reads), weight 12
- `setup::doctor::setup::fn → core::shared::agent_env::AgentEnv` (reads), weight 12
- `telemetry::fn → core::shared::telemetry::Event` (reads, uses), weight 12
- `text::highlight::Kind → core::ui::theme::Theme` (reads, uses), weight 12
- `text::ink::Hue → core::ui::theme::Theme` (reads, uses), weight 12
- `agent::acp::Shared → core::shared::agent::questions::Pick` (has), weight 8
- `agent::acp::Shared → core::shared::agent::Event` (has, uses), weight 8
- `agent::acp::Shared → core::shared::agent::Command` (has, uses), weight 8
- `agent::acp::fn → core::shared::agent::DiffView` (uses), weight 8
- `agent::acp::fn → core::shared::agent::Choice` (uses), weight 8
- `agent::acp::fn → core::shared::agent::Event` (uses), weight 8
- `agent::acp::fn → core::shared::agent::Command` (uses), weight 8
- `agent::api::ask::fn → core::shared::agent::api::Api` (uses), weight 8
- `agent::api::fn → core::shared::profile::Kind` (uses), weight 8
- `agent::fork::fn → core::shared::agent::Cmd` (uses), weight 8
- `agent::fork::fn → core::shared::agent::Event` (uses), weight 8
- `agent::fork::fn → mcp::fn` (uses), weight 8
- `agent::fn → core::shared::agent::attach::Attachment` (uses), weight 8
- `agent::fn → core::shared::agent::attach::fn` (uses), weight 8
- `agent::fn → core::shared::agent::Cmd` (uses), weight 8
- `agent::fn → core::shared::agent::Event` (uses), weight 8
- `agent::fn → text::clipboard::fn` (uses), weight 8
- `agent::AgentHandle → core::shared::agent::Cmd` (has, uses), weight 8
- `agent::questions::fn → core::shared::agent::questions::Question` (uses), weight 8
- `agent::questions::fn → core::shared::agent::questions::Pick` (uses), weight 8
- `agent::questions::fn → core::shared::agent::Event` (uses), weight 8
- `agent::sessions::fn → core::shared::agent::Event` (uses), weight 8
- `agent::sessions::fn → mcp::fn` (uses), weight 8
- `agent::settings::fn → core::shared::agent::Event` (uses), weight 8
- `agent::settings::fn → core::shared::agent::Command` (uses), weight 8
- `agent::tool_events::fn → core::shared::agent::tool::ToolState` (uses), weight 8
- `agent::tool_events::fn → core::shared::agent::tool::ToolInfo` (uses), weight 8
- `agent::tool_events::fn → core::shared::agent::Event` (uses), weight 8
- `agent::tool_events::Parts → core::shared::agent::tool::ToolState` (has), weight 8
- `atomic::lock::fn → setup::config::paths::fn` (uses), weight 8
- `bin::zendo-mock-panic::main::fn → runtime::frames::Writer` (uses), weight 8
- `bin::zendo-mock-panic::main::fn → runtime::terminal::modes::fn` (uses), weight 8
- `bin::zendo-mock-panic::main::fn → runtime::terminal::panic::Restore` (uses), weight 8
- `bin::zendo-mock-panic::main::fn → runtime::tty::fn` (uses), weight 8
- `board::beats::Beat → core::shared::board::session_info::SessionInfo` (has), weight 8
- `board::journal::fn → core::shared::board::events::Line` (uses), weight 8
- `board::journal::Journal → atomic::fn` (uses), weight 8
- `board::journal::Journal → core::shared::board::compact::fn` (uses), weight 8
- `board::journal::Journal → core::shared::board::events::How` (uses), weight 8
- `board::journal::Journal → core::shared::board::events::Event` (uses), weight 8
- `board::journal::Journal → core::shared::board::events::Line` (uses), weight 8
- `board::journal::Journal → core::shared::board::state::State` (uses), weight 8
- `board::journal::Journal → core::shared::board::fn` (uses), weight 8
- `board::journal::Journal → text::session_ids::fn` (uses), weight 8
- `board::fn → procs::fn` (uses), weight 8
- `board::tools::fn → core::shared::board::events::Kind` (uses), weight 8
- `board::tools::fn → core::shared::board::events::Status` (uses), weight 8
- `board::tools::fn → core::shared::board::events::Event` (uses), weight 8
- `board::tools::fn → text::session_ids::fn` (uses), weight 8
- `board::tools_posts::fn → core::shared::board::events::Event` (uses), weight 8
- `board::tools_posts::fn → core::shared::board::state::State` (uses), weight 8
- `board::tools_posts::fn → core::shared::fn` (uses), weight 8
- `board::watch::Watch → core::shared::board::events::Kind` (uses), weight 8
- `board::watch::Watch → core::shared::board::events::How` (uses), weight 8
- `board::watch::fn → core::shared::board::events::Msg` (uses), weight 8
- `board::watch::fn → text::session_ids::fn` (uses), weight 8
- `core::app::after::fn → keys::pane::Pane` (uses), weight 8
- `core::app::after::fn → text::ink::Place` (uses), weight 8
- `core::app::after::fn → text::ink::Row` (uses), weight 8
- `core::app::base_pick::fn → text::git_ref::fn` (uses), weight 8
- `core::app::board_deliver::fn → text::session_ids::fn` (uses), weight 8
- `core::app::branch::fn → text::worktree::fn` (uses), weight 8
- `core::app::chat::fn → keys::pane::Pane` (uses), weight 8
- `core::app::chat::fn → text::zendo_dir::fn` (uses), weight 8
- `core::app::chat::inputs::fn → text::editor::date::DateKey` (uses), weight 8
- `core::app::chat_keys::fn → keys::act::resolve::fn` (uses), weight 8
- `core::app::chat_view::ChatView → text::ink::Row` (has, uses), weight 8
- `core::app::chat_view::ChatView → text::select::fn` (uses), weight 8
- `core::app::chat_view::msg::Msg → text::ink::Row` (has), weight 8
- `core::app::cli::fn → keys::pane::Pane` (uses), weight 8
- `core::app::cli::forks::fn → text::session_ids::fn` (uses), weight 8
- `core::app::cmd::Cmd → text::decor::run::Highlight` (has), weight 8
- `core::app::code_nav::comments::fn → text::code::fn` (uses), weight 8
- `core::app::code_nav::comments::fn → text::link_ref::fn` (uses), weight 8
- `core::app::code_nav::comments::fn → text::select::fn` (uses), weight 8
- `core::app::code_nav::hover::fn → keys::pane::Pane` (uses), weight 8
- `core::app::code_nav::hover::fn → text::editor::fn` (uses), weight 8
- `core::app::code_nav::hover::fn → text::select::Region` (uses), weight 8
- `core::app::code_nav::hover::fn → text::select::fn` (uses), weight 8
- `core::app::code_nav::hover::lay::fn → text::ink::Row` (uses), weight 8
- `core::app::code_nav::hover::lay::fn → text::markdown::code::fn` (uses), weight 8
- `core::app::code_nav::hover::lay::fn → text::markdown::fn` (uses), weight 8
- `core::app::code_nav::fn → keys::pane::Pane` (uses), weight 8
- `core::app::code_nav::fn → keys::act::resolve::fn` (uses), weight 8
- `core::app::code_nav::fn → text::select::fn` (uses), weight 8
- `core::app::cli::codex_hooks::fn → text::codex_hooks::fn` (uses), weight 8
- `core::app::count::fn → keys::pane::Pane` (uses), weight 8
- `core::app::count::fn → responsiveness::Work` (uses), weight 8
- `core::app::count::fn → responsiveness::Stamp` (uses), weight 8
- `core::app::count::fn → text::select::Region` (uses), weight 8
- `core::app::cursor_map::fn → text::align::fn` (uses), weight 8
- `core::app::date_keys::fn → keys::pane::Pane` (uses), weight 8
- `core::app::date_keys::fn → text::editor::date::DateKey` (uses), weight 8
- `core::app::decor_ask::fn → text::decor::fn` (uses), weight 8
- `core::app::decor_ask::fn → text::decor::run::Highlight` (uses), weight 8
- `core::app::delta::fn → text::decor::delta::DiffAsk` (uses), weight 8
- `core::app::field_keys::fn → keys::pane::Pane` (uses), weight 8
- `core::app::field_keys::fn → text::field::Typed` (uses), weight 8
- `core::app::files::fn → text::note_names::fn` (uses), weight 8
- `core::app::find::fn → keys::act::resolve::fn` (uses), weight 8
- `core::app::fit::fn → text::decor::Decor` (uses), weight 8
- `core::app::fit::model::fn → text::markdown::Mark` (uses), weight 8
- `core::app::fit::model::fn → text::windows::fn` (uses), weight 8
- `core::app::float::fn → keys::pane::Pane` (uses), weight 8
- `core::app::forks::io::fn → text::session_ids::fn` (uses), weight 8
- `core::app::forks::fn → text::session_ids::fn` (uses), weight 8
- `core::app::chat_view::frozen::Live → text::ink::Row` (has), weight 8
- `core::app::hold::fn → keys::pane::Pane` (uses), weight 8
- `core::app::info::fn → text::code::fn` (uses), weight 8
- `core::app::input::fn → keys::key::Key` (uses), weight 8
- `core::app::input::fn → keys::pane::Pane` (uses), weight 8
- `core::app::input::fn → keys::act::resolve::fn` (uses), weight 8
- `core::app::library::fn → text::shared::Shared` (uses), weight 8
- `core::app::link_open::fn → keys::pane::Pane` (uses), weight 8
- `core::app::App → keys::Keymap` (has), weight 8
- `core::app::App → responsiveness::Responsiveness` (has), weight 8
- `core::app::mouse::fn → text::select::Region` (uses), weight 8
- `core::app::mouse::fn → text::select::fn` (uses), weight 8
- `core::app::mouse::fn → text::select::Selection` (uses), weight 8
- `core::app::mouse::buttons::fn → keys::pane::Pane` (uses), weight 8
- `core::app::mouse::clicks::fn → keys::pane::Pane` (uses), weight 8
- `core::app::new::Saved → text::loglets::Loglets` (has), weight 8
- `core::app::new::fn → responsiveness::Responsiveness` (uses), weight 8
- `core::app::new::fn → text::answers::fn` (uses), weight 8
- `core::app::new::Facts → text::editor::date::DateFormat` (has), weight 8
- `core::app::new::Machine → text::editor::date::DateFormat` (has), weight 8
- `core::app::input::overlay_keys::fn → keys::pane::Pane` (uses), weight 8
- `core::app::read::fn → keys::pane::Pane` (uses), weight 8
- `core::app::say::fn → text::code::fn` (uses), weight 8
- `core::app::selection::fn → text::find_member::fn` (uses), weight 8
- `core::app::selection::fn → text::select::Region` (uses), weight 8
- `core::app::selection::copy::fn → keys::pane::Pane` (uses), weight 8
- `core::app::shown::Shown → keys::Keymap` (has, uses), weight 8
- `core::app::shown::Shown → keys::pane::Pane` (uses), weight 8
- `core::app::shown::Shown → text::decor::Ask` (uses), weight 8
- `core::app::shown::Shown → text::decor::Decor` (has, uses), weight 8
- `core::app::shown::Shown → text::ink::Row` (has, uses), weight 8
- `core::app::shown::Shown → text::markdown::fn` (uses), weight 8
- `core::app::shown::fn → text::ink::Row` (uses), weight 8
- `core::app::sound::fn → keys::pane::Pane` (uses), weight 8
- `core::app::spec::fn → keys::pane::Pane` (uses), weight 8
- `core::app::tab::fn → keys::pane::Pane` (uses), weight 8
- `core::app::tab::model::TabRun → keys::pane::Pane` (uses), weight 8
- `core::app::tab::model::Msg → keys::pane::Pane` (has), weight 8
- `core::app::target::Target → text::select::Region` (has), weight 8
- `core::app::target::Pointed → text::select::Region` (uses), weight 8
- `core::app::tasks::fn → text::markdown::blocks::fn` (uses), weight 8
- `core::app::tasks::fn → text::select::fn` (uses), weight 8
- `core::app::terminal::fn → keys::pane::Pane` (uses), weight 8
- `core::app::terminal::fn → text::terminal::fn` (uses), weight 8
- `core::app::terminal_mouse::fn → text::select::Region` (uses), weight 8
- `core::app::terminal_mouse::fn → text::select::Selection` (uses), weight 8
- `core::app::chat_view::transcript::Transcript → text::boxtable::fn` (uses), weight 8
- `core::app::chat_view::transcript::Transcript → text::softstop::Dir` (uses), weight 8
- `core::app::chat_view::transcript::Table → text::boxtable::Range` (has), weight 8
- `core::app::tree::fn → keys::pane::Pane` (uses), weight 8
- `core::app::undo::fn → keys::pane::Pane` (uses), weight 8
- `core::app::version::fn → text::paths::fn` (uses), weight 8
- `core::app::version::fn → text::worktree::fn` (uses), weight 8
- `core::app::work::fn → text::decor::delta::DeltaText` (uses), weight 8
- `core::app::work::fn → text::fnv::fn` (uses), weight 8
- `core::app::work::fn → text::worktree::fn` (uses), weight 8
- `core::app::work::meta::fn → text::fnv::fn` (uses), weight 8
- `core::app::work::recap::fn → text::fnv::fn` (uses), weight 8
- `core::app::work::review::fn → keys::pane::Pane` (uses), weight 8
- `core::app::work::review::fn → text::fnv::fn` (uses), weight 8
- `core::app::work::title::fn → text::fnv::fn` (uses), weight 8
- `core::app::work::title::fn → text::note_names::fn` (uses), weight 8
- `core::app::worktree::fn → keys::pane::Pane` (uses), weight 8
- `core::app::worktree::fn → text::fnv::fn` (uses), weight 8
- `core::app::write::fn → keys::act::resolve::fn` (uses), weight 8
- `core::app::write::fn → text::code::fn` (uses), weight 8
- `core::app::write_large::fn → keys::act::resolve::fn` (uses), weight 8
- `core::app::write_rows::RowSpan → text::editor::fn` (uses), weight 8
- `core::base_pick::BasePick → text::git_ref::fn` (uses), weight 8
- `core::base_pick::fn → text::field::Typed` (uses), weight 8
- `core::chat_input::composer::Composer → text::edit::fn` (uses), weight 8
- `core::chat_input::composer_msg::Msg → text::editor::date::DateKey` (has), weight 8
- `core::chat_input::EditMsg → text::editor::date::DateFormat` (has), weight 8
- `core::codenav::msgs::Msg → text::ink::Row` (uses), weight 8
- `core::docs::loads::Loads → text::shared::Shared` (has, uses), weight 8
- `core::docs::loads::fn → text::shared::Shared` (uses), weight 8
- `core::docs::moves::Moves → text::shared::Shared` (has, uses), weight 8
- `core::docs::moves::fn → text::shared::Shared` (uses), weight 8
- `core::docs::msg::Msg → text::shared::Shared` (has), weight 8
- `core::docs::out::Out → text::field::Typed` (has), weight 8
- `core::docs::Docs → text::ink::Row` (uses), weight 8
- `core::docs::Docs → text::markdown::kept::Kept` (uses), weight 8
- `core::docs::Docs → text::merge3::fn` (uses), weight 8
- `core::docs::Docs → text::shared::Shared` (uses), weight 8
- `core::editor::edits::fn → text::edit::fn` (uses), weight 8
- `core::editor::geometry::Document → text::code::fn` (uses), weight 8
- `core::editor::geometry::Document → text::markdown::kept::live::Live` (has, uses), weight 8
- `core::editor::geometry::Document → text::markdown::kept::notes::Annotation` (uses), weight 8
- `core::editor::geometry::Text → text::editor::Editor` (has), weight 8
- `core::editor::geometry::Text → text::markdown::Mark` (has), weight 8
- `core::editor::geometry::Change → text::markdown::Mark` (has), weight 8
- `core::editor::geometry::make::fn → text::markdown::kept::Kept` (uses), weight 8
- `core::editor::geometry::notes::Annotated → text::markdown::kept::notes::Annotation` (has), weight 8
- `core::editor::writer::pass::Seen → text::editor::Editor` (uses), weight 8
- `core::editor::reader::Reader → text::boxtable::fn` (uses), weight 8
- `core::editor::reader::Reader → text::boxtable::Range` (uses), weight 8
- `core::editor::reader::Reader → text::softstop::Dir` (uses), weight 8
- `core::editor::reader::select::fn → text::boxtable::fn` (uses), weight 8
- `core::editor::step::fn → text::edit::fn` (uses), weight 8
- `core::editor::writer::Draft → text::editor::Editor` (has), weight 8
- `core::editor::writer::fn → text::editor::Editor` (uses), weight 8
- `core::editor::writer::Writer → text::markdown::kept::Kept` (uses), weight 8
- `core::editor::Msg → text::editor::date::DateFormat` (has), weight 8
- `core::editor::Msg → text::editor::date::DateKey` (has), weight 8
- `core::editor::Msg → text::loglet::Loglet` (has), weight 8
- `core::editor::Msg → text::markdown::kept::Kept` (has), weight 8
- `core::editor::Msg → text::shared::Shared` (has), weight 8
- `core::editor::Out → text::loglet::Loglet` (has), weight 8
- `core::editor::Out → text::shared::Shared` (has), weight 8
- `core::find::list::fn → text::find_member::fn` (uses), weight 8
- `core::find::msg::News → text::markdown::kept::Kept` (has), weight 8
- `core::find::msg::Out → text::field::Typed` (has), weight 8
- `core::find::query::fn → text::find_member::fn` (uses), weight 8
- `core::find::view::View → text::field::Field` (has), weight 8
- `core::find::view::Preview → text::markdown::kept::Kept` (has), weight 8
- `core::find::Find → text::find_member::fn` (uses), weight 8
- `core::find::Find → text::markdown::kept::Kept` (has, uses), weight 8
- `core::help::KeyHelp → keys::pane::Pane` (has, uses), weight 8
- `core::help::Msg → keys::pane::Pane` (has), weight 8
- `core::key_seq::Waiting → keys::key::Key` (has), weight 8
- `core::key_seq::Waiting → keys::pane::Pane` (has), weight 8
- `core::key_seq::KeySeq → keys::key::Key` (uses), weight 8
- `core::key_seq::KeySeq → keys::Keymap` (uses), weight 8
- `core::key_seq::KeySeq → keys::pane::Pane` (uses), weight 8
- `core::key_seq::Msg → keys::pane::Pane` (has), weight 8
- `core::key_seq::Seq → keys::pane::Pane` (has), weight 8
- `core::key_seq::fn → keys::key::Key` (uses), weight 8
- `core::key_seq::fn → keys::Keymap` (uses), weight 8
- `core::key_seq::fn → keys::pane::Pane` (uses), weight 8
- `core::large::answer::fn → text::windows::Kind` (uses), weight 8
- `core::large::answer::fn → text::windows::Windows` (uses), weight 8
- `core::large::editing::fn → text::windows::edits::Piece` (uses), weight 8
- `core::large::editing::fn → text::windows::edits::Edits` (uses), weight 8
- `core::large::owner::Scanned → text::windows::Windows` (has), weight 8
- `core::large::owner::Large → text::windows::look::Line` (uses), weight 8
- `core::large::owner::Large → text::windows::Kind` (uses), weight 8
- `core::large::owner::Large → text::windows::Refused` (uses), weight 8
- `core::large::registry::Msg → text::windows::Shape` (has), weight 8
- `core::large::registry::LargeDocs → text::windows::fn` (uses), weight 8
- `core::large::registry::LargeDocs → text::windows::Shape` (uses), weight 8
- `core::large::Scan → text::windows::index::LineIndex` (has), weight 8
- `core::large::Cmd → text::windows::Read` (has), weight 8
- `core::large::News → text::windows::Read` (has), weight 8
- `core::library::msg::Msg → text::shared::Shared` (has), weight 8
- `core::library::msg::Cmd → text::shared::Shared` (has), weight 8
- `core::library::msg::News → text::markdown::kept::Kept` (has), weight 8
- `core::library::msg::News → text::shared::Shared` (has), weight 8
- `core::library::out::Out → text::field::Typed` (has), weight 8
- `core::library::prompt::fn → text::field::Field` (uses), weight 8
- `core::library::Library → text::note_names::fn` (uses), weight 8
- `core::library::Library → text::shared::Shared` (uses), weight 8
- `core::library::Library → text::worktree::fn` (uses), weight 8
- `core::link_open::LinkAsk → text::link_ref::Target` (uses), weight 8
- `core::link_open::fn → text::link_ref::Found` (uses), weight 8
- `core::link_open::fn → text::link_ref::fn` (uses), weight 8
- `core::logs::Logs → text::loglet::Loglet` (uses), weight 8
- `core::logs::Logs → text::loglets::DocLog` (uses), weight 8
- `core::logs::Logs → text::loglets::SharedLog` (has, uses), weight 8
- `core::logs::Logs → text::loglets::Loglets` (uses), weight 8
- `core::logs::Logs → text::shared::Shared` (uses), weight 8
- `core::logs::Kept → text::loglet::Loglet` (has), weight 8
- `core::logs::Kept → text::shared::Shared` (has), weight 8
- `core::logs::Msg → text::loglets::Loglets` (has), weight 8
- `core::nav::hover::Hover → text::ink::Row` (uses), weight 8
- `core::nav::hover::Msg → text::ink::Row` (has), weight 8
- `core::pointer::msg::Msg → text::select::Selection` (has), weight 8
- `core::pointer::msg::Cmd → text::select::Selection` (has), weight 8
- `core::pointer::msg::Out → text::select::Selection` (has), weight 8
- `core::pointer::Shown → text::select::Selection` (has), weight 8
- `core::pointer::Gesture → text::select::Region` (uses), weight 8
- `core::rekey::hints::fn → keys::actions::fn` (uses), weight 8
- `core::rekey::hints::fn → keys::key::Key` (uses), weight 8
- `core::rekey::hints::fn → keys::Keymap` (uses), weight 8
- `core::rekey::msg::KeysNow → keys::Keymap` (has), weight 8
- `core::rekey::msg::Cmd → keys::seq::KeySeq` (has), weight 8
- `core::rekey::msg::Out → keys::Keymap` (has), weight 8
- `core::rekey::view::fn → keys::Keymap` (uses), weight 8
- `core::rekey::view::fn → keys::seq::fn` (uses), weight 8
- `core::rekey::KeyTarget → keys::pane::Pane` (has), weight 8
- `core::rekey::KeyTarget → keys::seq::KeySeq` (has), weight 8
- `core::rekey::FloatButton → keys::seq::KeySeq` (has), weight 8
- `core::rekey::KeyFloat → keys::key::Key` (has, uses), weight 8
- `core::rekey::KeyFloat → keys::seq::KeySeq` (has, uses), weight 8
- `core::rekey::Rekey → keys::free::Clash` (uses), weight 8
- `core::rekey::Rekey → keys::free::fn` (uses), weight 8
- `core::rekey::Rekey → keys::key::Key` (uses), weight 8
- `core::rekey::Rekey → keys::seq::KeySeq` (uses), weight 8
- `core::shared::base_hash::fn → text::note_hash::fn` (uses), weight 8
- `core::shared::board::compact::fn → text::session_ids::fn` (uses), weight 8
- `core::shared::board::deliver::fn → text::session_ids::fn` (uses), weight 8
- `core::shared::board::events::Msg → text::session_ids::fn` (uses), weight 8
- `core::shared::board::state::State → text::session_ids::fn` (uses), weight 8
- `core::shared::find_grep::Ask → text::find_member::fn` (uses), weight 8
- `core::shared::find_grep::Ask → text::find_member::PathQuery` (uses), weight 8
- `core::shared::find_grep::Out → text::code_kinds::CodeKinds` (has), weight 8
- `core::shared::large_doc::Part → text::windows::Kind` (uses), weight 8
- `core::shared::nav::Shown → text::ink::Row` (has), weight 8
- `core::shared::note::Note → text::note_hash::fn` (uses), weight 8
- `core::shared::note::Note → text::note_names::fn` (uses), weight 8
- `core::shared::settings::Settings → keys::KeySpec` (uses), weight 8
- `core::shared::settings::Settings → keys::Keymap` (has, uses), weight 8
- `core::shared::telemetry::Event → keys::pane::Pane` (has), weight 8
- `core::shared::tree::Tree → text::field::Field` (has), weight 8
- `core::shared::tree::Tree → text::git_ref::fn` (uses), weight 8
- `core::shared::wrap::fn → text::code::fn` (uses), weight 8
- `core::side_chats::names::fn → text::session_ids::fn` (uses), weight 8
- `core::side_chats::Side → text::session_ids::fn` (uses), weight 8
- `core::side_chats::SideChats → text::session_ids::fn` (uses), weight 8
- `core::terms_io::terminals::Terminals → text::terminal::fn` (uses), weight 8
- `core::transcript::lay::fn → text::decor::chat::Code` (uses), weight 8
- `core::transcript::lay::fn → text::ink::Hue` (uses), weight 8
- `core::transcript::lay::fn → text::ink::Ink` (uses), weight 8
- `core::transcript::lay::fn → text::ink::Tone` (uses), weight 8
- `core::transcript::lay::fn → text::ink::fn` (uses), weight 8
- `core::transcript::lay::fn → text::markdown::fn` (uses), weight 8
- `core::transcript::lay::fn → text::markdown::split::fn` (uses), weight 8
- `core::transcript::lay::fn → text::markdown::wrap::fn` (uses), weight 8
- `core::transcript::lay::fn → text::shell::fn` (uses), weight 8
- `core::transcript::lay::ItemInks → text::decor::paint::Lit` (uses), weight 8
- `core::transcript::lay::ItemInks → text::ink::Row` (has, uses), weight 8
- `core::transcript::lay::after::fn → text::ink::Hue` (uses), weight 8
- `core::transcript::lay::after::fn → text::ink::Ink` (uses), weight 8
- `core::transcript::lay::after::fn → text::ink::fn` (uses), weight 8
- `core::transcript::lay::after::fn → text::ink::Place` (uses), weight 8
- `core::transcript::lay::after::fn → text::markdown::wrap::fn` (uses), weight 8
- `core::transcript::lay::after::Part → text::ink::Tone` (has), weight 8
- `core::transcript::lay::after::Part → text::ink::Place` (has), weight 8
- `core::transcript::lay::chips::fn → text::ink::Hue` (uses), weight 8
- `core::transcript::lay::chips::fn → text::ink::Ink` (uses), weight 8
- `core::transcript::lay::chips::fn → text::ink::Tone` (uses), weight 8
- `core::transcript::lay::chips::fn → text::ink::fn` (uses), weight 8
- `core::transcript::lay::chips::fn → text::ink::Row` (uses), weight 8
- `core::transcript::lay::questions::fn → text::ink::Hue` (uses), weight 8
- `core::transcript::lay::questions::fn → text::ink::Ink` (uses), weight 8
- `core::transcript::lay::questions::fn → text::ink::fn` (uses), weight 8
- `core::transcript::lay::questions::fn → text::ink::Row` (uses), weight 8
- `core::transcript::lay::questions::fn → text::markdown::wrap::fn` (uses), weight 8
- `core::transcript::lay::steps::fn → text::ink::Hue` (uses), weight 8
- `core::transcript::lay::steps::fn → text::ink::Ink` (uses), weight 8
- `core::transcript::lay::steps::fn → text::ink::fn` (uses), weight 8
- `core::transcript::lay::steps::fn → text::ink::Row` (uses), weight 8
- `core::transcript::lay::steps::fn → text::markdown::wrap::fn` (uses), weight 8
- `core::tree::msg::Out → text::field::Typed` (has), weight 8
- `core::tree::view::View → text::field::Field` (has), weight 8
- `core::tree::FileTree → text::field::Field` (uses), weight 8
- `core::tree::FileTree → text::field::Typed` (uses), weight 8
- `core::ui::back_button::fn → text::select::Region` (uses), weight 8
- `core::ui::caret::fn → keys::pane::Pane` (uses), weight 8
- `core::ui::chat::fn → keys::pane::Pane` (uses), weight 8
- `core::ui::chat::fn → text::select::Region` (uses), weight 8
- `core::ui::chat::fn → text::terminal::fn` (uses), weight 8
- `core::ui::chip_view::fn → text::editor::fn` (uses), weight 8
- `core::ui::cli::fn → keys::pane::Pane` (uses), weight 8
- `core::ui::cli::fn → text::decor::Decor` (uses), weight 8
- `core::ui::cli::fn → text::select::Region` (uses), weight 8
- `core::ui::cli::fn → text::session_ids::fn` (uses), weight 8
- `core::ui::code_hover::fn → text::select::Region` (uses), weight 8
- `core::ui::code_pane::fn → text::code::fn` (uses), weight 8
- `core::ui::codex_trust::fn → keys::pane::Pane` (uses), weight 8
- `core::ui::delta_pane::fn → keys::pane::Pane` (uses), weight 8
- `core::ui::delta_pane::fn → text::select::Region` (uses), weight 8
- `core::ui::field::fn → text::field::Field` (uses), weight 8
- `core::ui::find::fn → keys::pane::Pane` (uses), weight 8
- `core::ui::find::fn → text::decor::Decor` (uses), weight 8
- `core::ui::find_query::fn → keys::pane::Pane` (uses), weight 8
- `core::ui::float::fn → keys::pane::Pane` (uses), weight 8
- `core::ui::float::fn → text::editor::fn` (uses), weight 8
- `core::ui::frame::Frame → text::decor::Decor` (has, uses), weight 8
- `core::ui::frame::Frame → text::select::Region` (has), weight 8
- `core::ui::ink::fn → text::ink::Row` (uses), weight 8
- `core::ui::layout::fn → text::note_names::fn` (uses), weight 8
- `core::ui::layout::fn → text::worktree::fn` (uses), weight 8
- `core::ui::memo::fn → text::counts::fn` (uses), weight 8
- `core::ui::fn → text::decor::Decor` (uses), weight 8
- `core::ui::fn → text::select::Selection` (uses), weight 8
- `core::ui::overlay_keys::fn → keys::actions::fn` (uses), weight 8
- `core::ui::overlay_keys::fn → keys::pane::Pane` (uses), weight 8
- `core::ui::overlay_keys::Row → keys::actions::fn` (uses), weight 8
- `core::ui::overlay_keys::Row → keys::pane::Pane` (has), weight 8
- `core::ui::paint::fn → keys::pane::Pane` (uses), weight 8
- `core::ui::paint::fn → text::editor::fn` (uses), weight 8
- `core::ui::read::fn → text::boxtable::fn` (uses), weight 8
- `core::ui::read::fn → text::boxtable::Range` (uses), weight 8
- `core::ui::read::fn → text::note_names::fn` (uses), weight 8
- `core::ui::read::fn → text::select::Region` (uses), weight 8
- `core::ui::read::fn → text::worktree::fn` (uses), weight 8
- `core::ui::read_hints::fn → keys::pane::Pane` (uses), weight 8
- `core::ui::read_large::fn → text::select::Region` (uses), weight 8
- `core::ui::read_marks::fn → text::boxtable::Range` (uses), weight 8
- `core::ui::read_plan::fn → text::decor::Decor` (uses), weight 8
- `core::ui::read_plan::fn → text::editor::Editor` (uses), weight 8
- `core::ui::read_window::ReadOf → text::decor::Decor` (has), weight 8
- `core::ui::read_window::ReadOf → text::markdown::kept::Kept` (has), weight 8
- `core::ui::read_window::fn → text::decor::paint::Lit` (uses), weight 8
- `core::ui::read_window::fn → text::markdown::kept::view::BlockState` (uses), weight 8
- `core::ui::rekey::fn → keys::pane::Pane` (uses), weight 8
- `core::ui::rekey::fn → keys::seq::fn` (uses), weight 8
- `core::ui::rekey::fn → keys::seq::KeySeq` (uses), weight 8
- `core::ui::status_keys::fn → keys::pane::Pane` (uses), weight 8
- `core::ui::status_seq::fn → keys::pane::Pane` (uses), weight 8
- `core::ui::thread::fn → text::decor::Decor` (uses), weight 8
- `core::ui::tree::fn → keys::pane::Pane` (uses), weight 8
- `core::ui::watch_limit::fn → keys::pane::Pane` (uses), weight 8
- `core::ui::write::fn → text::decor::Decor` (uses), weight 8
- `core::ui::write::fn → text::select::Region` (uses), weight 8
- `core::ui::write::write_shown::WriteRows → text::ink::Row` (has), weight 8
- `core::ui::write::write_shown::fn → text::decor::Decor` (uses), weight 8
- `core::ui::write::write_shown::fn → text::editor::fn` (uses), weight 8
- `core::ui::write::write_window::WindowOf → text::decor::Decor` (has), weight 8
- `core::ui::write::write_window::WindowOf → text::markdown::kept::Kept` (has), weight 8
- `core::ui::write::write_window::WindowOf → text::markdown::kept::live::Live` (has), weight 8
- `core::ui::write::write_window::Window → text::ink::Row` (has), weight 8
- `core::ui::write::write_window::fn → text::decor::paint::Lit` (uses), weight 8
- `core::ui::write::write_window::fn → text::ink::Hue` (uses), weight 8
- `core::ui::write::write_window::fn → text::ink::Ink` (uses), weight 8
- `core::ui::write::write_window::fn → text::ink::fn` (uses), weight 8
- `core::ui::write::write_window::fn → text::markdown::kept::view::BlockState` (uses), weight 8
- `core::work::msg::Msg → text::decor::delta::DiffAsk` (has), weight 8
- `core::work::msg::Msg → text::decor::delta::DeltaText` (has), weight 8
- `core::work::msg::Cmd → text::decor::delta::DiffAsk` (has), weight 8
- `core::work::msg::Cmd → text::decor::delta::DeltaText` (has), weight 8
- `core::work::Work → text::ink::Row` (has, uses), weight 8
- `core::work::Work → text::markdown::fn` (uses), weight 8
- `core::writes::base::Base → text::shared::Shared` (has), weight 8
- `core::writes::msg::Cmd → text::shared::Shared` (has), weight 8
- `core::writes::msg::News → text::shared::Shared` (has), weight 8
- `core::writes::msg::Msg → text::shared::Shared` (has), weight 8
- `core::writes::msg::Out → text::shared::Shared` (has), weight 8
- `core::writes::Waiting → text::shared::Shared` (has, uses), weight 8
- `core::writes::Writes → text::merge3::fn` (uses), weight 8
- `core::writes::Writes → text::shared::Shared` (has, uses), weight 8
- `docs::delta::fn → text::ink::Hue` (uses), weight 8
- `docs::delta::fn → text::ink::Ink` (uses), weight 8
- `docs::delta::fn → text::ink::Tone` (uses), weight 8
- `docs::delta::fn → text::ink::fn` (uses), weight 8
- `docs::delta::fn → text::ink::Row` (uses), weight 8
- `docs::delta::fn → text::markdown::wrap::fn` (uses), weight 8
- `docs::disk::fn → atomic::in_place::fn` (uses), weight 8
- `docs::disk::fn → atomic::lock::fn` (uses), weight 8
- `docs::disk::fn → core::shared::disk::StructureNow` (uses), weight 8
- `docs::disk::fn → core::shared::disk::Source` (uses), weight 8
- `docs::disk::fn → core::shared::disk::Opened` (uses), weight 8
- `docs::disk::fn → core::shared::recap_input::RecapInput` (uses), weight 8
- `docs::disk::fn → core::shared::structure::Structure` (uses), weight 8
- `docs::disk::fn → setup::doctor::fix::fn` (uses), weight 8
- `docs::disk::fn → setup::doctor::fix::Problem` (uses), weight 8
- `docs::disk::fn → text::fnv::fn` (uses), weight 8
- `docs::disk::fn → text::worktree::fn` (uses), weight 8
- `docs::notes::fn → atomic::lock::fn` (uses), weight 8
- `docs::notes::fn → core::shared::note::Note` (uses), weight 8
- `docs::notes::fn → repo::fn` (uses), weight 8
- `docs::search::fn → core::shared::note::Note` (uses), weight 8
- `docs::search::fn → text::find_member::fn` (uses), weight 8
- `docs::search_lines::fn → core::shared::note::Note` (uses), weight 8
- `docs::search_lines::fn → text::find_member::fn` (uses), weight 8
- `docs::structure::check::fn → core::shared::structure::fn` (uses), weight 8
- `docs::structure::check::Report → core::shared::structure::Structure` (has), weight 8
- `docs::structure::fn → core::shared::structure::Structure` (uses), weight 8
- `docs::tree::worktree::fn → repo::fn` (uses), weight 8
- `lsp::answers::fn → core::shared::lsp::position::Encoding` (uses), weight 8
- `lsp::answers::fn → core::shared::lsp::position::fn` (uses), weight 8
- `lsp::answers::fn → core::shared::lsp::values::Place` (uses), weight 8
- `lsp::conn::Conn → core::shared::lsp::client::Kind` (uses), weight 8
- `lsp::conn::Conn → core::shared::lsp::client::Cmd` (uses), weight 8
- `lsp::conn::Conn → core::shared::lsp::client::Answer` (uses), weight 8
- `lsp::conn::Conn → core::shared::lsp::client::Event` (has, uses), weight 8
- `lsp::conn::Conn → core::shared::lsp::position::Encoding` (has, uses), weight 8
- `lsp::conn::Conn → core::shared::lsp::position::fn` (uses), weight 8
- `lsp::group::Group → procs::fn` (uses), weight 8
- `lsp::group::fn → procs::fn` (uses), weight 8
- `lsp::messages::fn → core::shared::lsp::client::Kind` (uses), weight 8
- `lsp::progress::Works → core::shared::lsp::values::Progress` (uses), weight 8
- `lsp::session::fn → core::shared::lsp::client::Cmd` (uses), weight 8
- `lsp::session::fn → core::shared::lsp::client::End` (uses), weight 8
- `lsp::session::fn → core::shared::lsp::client::Event` (uses), weight 8
- `lsp::session::fn → core::shared::lsp::position::Encoding` (uses), weight 8
- `lsp::start::Start → core::shared::lsp::client::Limits` (has), weight 8
- `lsp::symbols::fn → core::shared::lsp::position::Encoding` (uses), weight 8
- `lsp::symbols::fn → core::shared::lsp::position::fn` (uses), weight 8
- `lsp::symbols::fn → core::shared::lsp::values::Place` (uses), weight 8
- `lsp::symbols::fn → core::shared::lsp::values::Access` (uses), weight 8
- `lsp::symbols::fn → core::shared::lsp::values::Occurrence` (uses), weight 8
- `lsp::symbols::fn → core::shared::lsp::values::CallItem` (uses), weight 8
- `lsp::symbols::fn → core::shared::lsp::values::Symbol` (uses), weight 8
- `lsp::tokens::fn → core::shared::lsp::position::Encoding` (uses), weight 8
- `lsp::tokens::fn → core::shared::lsp::position::fn` (uses), weight 8
- `main::fn → board::journal::Journal` (uses), weight 8
- `main::fn → board::fn` (uses), weight 8
- `main::fn → board::watch::Watch` (uses), weight 8
- `main::fn → board::watch::fn` (uses), weight 8
- `main::fn → core::app::info::fn` (uses), weight 8
- `main::fn → core::app::App` (uses), weight 8
- `main::fn → core::app::new::fn` (uses), weight 8
- `main::fn → core::app::new::Machine` (uses), weight 8
- `main::fn → core::app::query::fn` (uses), weight 8
- `main::fn → core::shared::codex_home::fn` (uses), weight 8
- `main::fn → mcp::fn` (uses), weight 8
- `main::fn → runtime::clock::fn` (uses), weight 8
- `main::fn → runtime::exit::fn` (uses), weight 8
- `main::fn → runtime::lsp_client::fn` (uses), weight 8
- `main::fn → runtime::fn` (uses), weight 8
- `main::fn → runtime::terminal::fn` (uses), weight 8
- `main::fn → runtime::terminal::modes::fn` (uses), weight 8
- `main::fn → runtime::terminal::panic::Restore` (uses), weight 8
- `main::fn → runtime::terminal::start::fn` (uses), weight 8
- `main::fn → runtime::terminal::start::Start` (uses), weight 8
- `main::fn → setup::answers::Answers` (uses), weight 8
- `main::fn → setup::answers::fn` (uses), weight 8
- `main::fn → setup::config::paths::fn` (uses), weight 8
- `main::fn → setup::doctor::checks::fn` (uses), weight 8
- `main::fn → setup::doctor::fonts::fn` (uses), weight 8
- `main::fn → setup::doctor::notes::fn` (uses), weight 8
- `main::fn → setup::doctor::project::fn` (uses), weight 8
- `main::fn → setup::doctor::setup::fn` (uses), weight 8
- `main::fn → setup::doctor::upgrade::fn` (uses), weight 8
- `main::fn → setup::exe::fn` (uses), weight 8
- `main::fn → setup::fonts::fn` (uses), weight 8
- `main::fn → setup::fonts::recipe::fn` (uses), weight 8
- `main::fn → setup::state::fn` (uses), weight 8
- `main::fn → tea_demo::runtime::fn` (uses), weight 8
- `main::fn → telemetry::Telemetry` (uses), weight 8
- `main::fn → text::session_ids::fn` (uses), weight 8
- `main::fn → text::zendo_dir::fn` (uses), weight 8
- `main::args::fn → setup::config::paths::fn` (uses), weight 8
- `main::run::Run → core::app::app_config::Config` (has), weight 8
- `main::run::Run → core::shared::agent_env::AgentEnv` (has), weight 8
- `main::run::Run → setup::doctor::checks::DoctorFlags` (has), weight 8
- `main::run::Run → setup::doctor::Paths` (has), weight 8
- `main::run::fn → atomic::lock::fn` (uses), weight 8
- `main::run::fn → core::app::app_config::Config` (uses), weight 8
- `main::run::fn → core::shared::notes_repo::NotesRepo` (uses), weight 8
- `main::run::fn → core::shared::settings::Settings` (uses), weight 8
- `main::run::fn → keys::fn` (uses), weight 8
- `main::run::fn → repo::Limits` (uses), weight 8
- `main::run::fn → repo::fn` (uses), weight 8
- `main::run::fn → runtime::syntax_load::fn` (uses), weight 8
- `main::run::fn → setup::answers::Answers` (uses), weight 8
- `main::run::fn → setup::config::agent_env::fn` (uses), weight 8
- `main::run::fn → setup::config::layers::fn` (uses), weight 8
- `main::run::fn → setup::config::fn` (uses), weight 8
- `main::run::fn → setup::config::move_old::fn` (uses), weight 8
- `main::run::fn → setup::config::notes::fn` (uses), weight 8
- `main::run::fn → setup::config::paths::fn` (uses), weight 8
- `main::run::fn → setup::config::settings_read::fn` (uses), weight 8
- `main::run::fn → setup::config::trust::Owner` (uses), weight 8
- `main::run::fn → setup::config::trust::Terminal` (uses), weight 8
- `main::run::fn → setup::config::trust::Command` (uses), weight 8
- `main::run::fn → setup::config::trust::fn` (uses), weight 8
- `main::run::fn → setup::doctor::checks::DoctorFlags` (uses), weight 8
- `main::run::fn → setup::doctor::Paths` (uses), weight 8
- `main::run::fn → setup::doctor::off::fn` (uses), weight 8
- `main::run::fn → setup::sync::fn` (uses), weight 8
- `main::run::fn → setup::sync::syncer::Syncer` (uses), weight 8
- `mcp::fn → board::journal::Journal` (uses), weight 8
- `mcp::fn → board::fn` (uses), weight 8
- `mcp::fn → board::schema::fn` (uses), weight 8
- `mcp::fn → board::tools::Ctx` (uses), weight 8
- `mcp::fn → board::tools::fn` (uses), weight 8
- `mcp::fn → core::shared::fn` (uses), weight 8
- `mcp::fn → core::side_chats::names::fn` (uses), weight 8
- `mcp::fn → core::transcript::thread::fn` (uses), weight 8
- `mcp::fn → setup::exe::fn` (uses), weight 8
- `mcp::fn → text::session_ids::fn` (uses), weight 8
- `procs::linux::fn → core::shared::procs::Proc` (uses), weight 8
- `procs::macos::fn → core::shared::procs::Proc` (uses), weight 8
- `procs::fn → core::shared::procs::Proc` (uses), weight 8
- `responsiveness::Run → core::shared::telemetry::Trigger` (has), weight 8
- `responsiveness::Run → core::shared::telemetry::Event` (uses), weight 8
- `responsiveness::Run → keys::pane::Pane` (has), weight 8
- `responsiveness::Responsiveness → core::shared::telemetry::Trigger` (uses), weight 8
- `responsiveness::Responsiveness → core::shared::telemetry::Event` (has, uses), weight 8
- `responsiveness::Responsiveness → keys::actions::fn` (uses), weight 8
- `responsiveness::Responsiveness → keys::pane::Pane` (uses), weight 8
- `runtime::disk_look::fn → atomic::in_place::fn` (uses), weight 8
- `runtime::disk_look::fn → atomic::lock::fn` (uses), weight 8
- `runtime::disk_look::fn → docs::notes::fn` (uses), weight 8
- `runtime::disk_look::fn → docs::structure::fn` (uses), weight 8
- `runtime::disk_look::fn → docs::tree::worktree::fn` (uses), weight 8
- `runtime::disk_look::fn → repo::fn` (uses), weight 8
- `runtime::disk_look::fn → text::zendo_dir::fn` (uses), weight 8
- `runtime::driver::Driver → core::app::count::fn` (uses), weight 8
- `runtime::driver::Driver → core::app::find::fn` (uses), weight 8
- `runtime::driver::Driver → core::app::fit::fn` (uses), weight 8
- `runtime::driver::Driver → core::app::lsp::fn` (uses), weight 8
- `runtime::driver::Driver → core::app::new::fn` (uses), weight 8
- `runtime::driver::Driver → core::app::side_info::fn` (uses), weight 8
- `runtime::driver::Driver → core::app::step::fn` (uses), weight 8
- `runtime::driver::Driver → core::app::sub::fn` (uses), weight 8
- `runtime::driver::Driver → setup::config::layers::fn` (uses), weight 8
- `runtime::driver::Driver → setup::config::fn` (uses), weight 8
- `runtime::driver::Driver → text::decor::Decor` (uses), weight 8
- `runtime::driver_screen::Screen → text::select::Region` (uses), weight 8
- `runtime::executor::Executor → atomic::stop::fn` (uses), weight 8
- `runtime::executor::Executor → telemetry::Telemetry` (uses), weight 8
- `runtime::executor::Executor → text::decor::Decor` (uses), weight 8
- `runtime::executor::Executor → text::decor::run::Highlight` (uses), weight 8
- `runtime::exit::fn → core::app::cli::fn` (uses), weight 8
- `runtime::exit::fn → core::app::step::fn` (uses), weight 8
- `runtime::find::file::fn → docs::notes::fn` (uses), weight 8
- `runtime::find::file::fn → docs::search_lines::fn` (uses), weight 8
- `runtime::find::file::fn → text::note_names::fn` (uses), weight 8
- `runtime::find::fn → atomic::in_place::fn` (uses), weight 8
- `runtime::find::TextFiles → text::code_kinds::CodeKinds` (has), weight 8
- `runtime::find::pages::Pager → text::find_member::PathQuery` (has), weight 8
- `runtime::find::pages::Look → docs::tree::fn` (uses), weight 8
- `runtime::find::pages::Look → text::find_member::fn` (uses), weight 8
- `runtime::find::pages::Look → text::find_member::PathQuery` (has), weight 8
- `runtime::find::read::fn → text::find_member::fn` (uses), weight 8
- `runtime::find::worker::fn → setup::config::layers::fn` (uses), weight 8
- `runtime::find::worker::State → text::find_member::fn` (uses), weight 8
- `runtime::folder_watch::fn → atomic::in_place::fn` (uses), weight 8
- `runtime::large_save::fn → atomic::in_place::Step` (uses), weight 8
- `runtime::large_save::fn → atomic::in_place::fn` (uses), weight 8
- `runtime::large_save::fn → atomic::lock::fn` (uses), weight 8
- `runtime::line_scan::fn → text::windows::index::LineIndex` (uses), weight 8
- `runtime::link_resolve::fn → atomic::in_place::fn` (uses), weight 8
- `runtime::link_resolve::fn → docs::link_find::fn` (uses), weight 8
- `runtime::link_resolve::fn → text::link_ref::Target` (uses), weight 8
- `runtime::link_resolve::fn → text::link_ref::Found` (uses), weight 8
- `runtime::link_resolve::fn → text::link_ref::fn` (uses), weight 8
- `runtime::lsp_client::fn → lsp::session::fn` (uses), weight 8
- `runtime::lsp_client::fn → lsp::start::Start` (uses), weight 8
- `runtime::lsp_servers::Servers → lsp::start::Start` (uses), weight 8
- `runtime::lsp_servers::fn → lsp::detect::fn` (uses), weight 8
- `runtime::lsp_servers::fn → setup::config::agent_env::fn` (uses), weight 8
- `runtime::lsp_servers::fn → setup::config::lsp_choice::fn` (uses), weight 8
- `runtime::fn → setup::doctor::version::fn` (uses), weight 8
- `runtime::fn → text::editor::date::DateFormat` (uses), weight 8
- `runtime::perform::Context → text::clipboard::fn` (uses), weight 8
- `runtime::perform::Context → text::decor::Decor` (has), weight 8
- `runtime::perform::Context → text::windows::fn` (uses), weight 8
- `runtime::perform::fn → procs::fn` (uses), weight 8
- `runtime::perform::fn → setup::logs::fn` (uses), weight 8
- `runtime::perform::fn → setup::state::fn` (uses), weight 8
- `runtime::perform::fn → text::clipboard::fn` (uses), weight 8
- `runtime::perform::fn → text::zendo_dir::fn` (uses), weight 8
- `runtime::perform_backup::fn → atomic::in_place::Locked` (uses), weight 8
- `runtime::perform_backup::fn → atomic::lock::fn` (uses), weight 8
- `runtime::perform_board::Cursor → board::journal::Place` (has), weight 8
- `runtime::perform_board::fn → board::journal::Journal` (uses), weight 8
- `runtime::perform_board::fn → board::journal::Place` (uses), weight 8
- `runtime::perform_docs::fn → docs::disk::fn` (uses), weight 8
- `runtime::perform_docs::fn → docs::notes::fn` (uses), weight 8
- `runtime::perform_docs::fn → docs::tree::fn` (uses), weight 8
- `runtime::perform_docs::fn → text::clipboard::fn` (uses), weight 8
- `runtime::perform_docs::fn → text::fnv::fn` (uses), weight 8
- `runtime::perform_docs::fn → text::note_hash::fn` (uses), weight 8
- `runtime::perform_docs::fn → text::shared::fn` (uses), weight 8
- `runtime::perform_files::fn → atomic::in_place::Locked` (uses), weight 8
- `runtime::perform_files::fn → atomic::in_place::fn` (uses), weight 8
- `runtime::perform_files::fn → atomic::stop::fn` (uses), weight 8
- `runtime::perform_files::fn → docs::disk::fn` (uses), weight 8
- `runtime::perform_files::fn → docs::notes::fn` (uses), weight 8
- `runtime::perform_files::fn → text::code::fn` (uses), weight 8
- `runtime::perform_files::fn → text::markdown::kept::Kept` (uses), weight 8
- `runtime::perform_files::fn → text::markdown::fn` (uses), weight 8
- `runtime::perform_fonts::fn → setup::fonts::catalog::fn` (uses), weight 8
- `runtime::perform_fonts::fn → setup::fonts::fn` (uses), weight 8
- `runtime::perform_fonts::fn → setup::fonts::recipe::Recipes` (uses), weight 8
- `runtime::perform_fonts::fn → setup::fonts::recipe::fn` (uses), weight 8
- `runtime::perform_fonts::fn → setup::fonts::recipe::System` (uses), weight 8
- `runtime::perform_forks::fn → setup::answers::Answers` (uses), weight 8
- `runtime::perform_forks::fn → setup::codex_trust::fn` (uses), weight 8
- `runtime::perform_forks::fn → setup::fonts::recipe::fn` (uses), weight 8
- `runtime::perform_forks::fn → text::answers::fn` (uses), weight 8
- `runtime::perform_forks::fn → text::session_ids::fn` (uses), weight 8
- `runtime::perform_link::fn → docs::link_find::Bases` (uses), weight 8
- `runtime::perform_settings::fn → agent::api::ask::LightAsk` (uses), weight 8
- `runtime::perform_settings::fn → agent::api::ask::fn` (uses), weight 8
- `runtime::perform_settings::fn → agent::api::fn` (uses), weight 8
- `runtime::perform_settings::fn → setup::config::file_choice::fn` (uses), weight 8
- `runtime::perform_settings::fn → setup::config::keys_write::fn` (uses), weight 8
- `runtime::perform_settings::fn → setup::config::layers::fn` (uses), weight 8
- `runtime::perform_settings::fn → setup::config::fn` (uses), weight 8
- `runtime::perform_view::fn → docs::delta::fn` (uses), weight 8
- `runtime::perform_view::fn → text::decor::delta::Diff` (uses), weight 8
- `runtime::perform_view::fn → text::decor::fill::Filled` (uses), weight 8
- `runtime::perform_view::fn → text::decor::run::Highlight` (uses), weight 8
- `runtime::perform_view::fn → text::decor::run::fn` (uses), weight 8
- `runtime::services::Services → agent::fn` (uses), weight 8
- `runtime::services::Services → agent::AgentHandle` (has, uses), weight 8
- `runtime::services::Services → session::Resume` (uses), weight 8
- `runtime::sources_polled::fn → procs::fn` (uses), weight 8
- `runtime::sources_polled::BoardEye → board::beats::Beat` (uses), weight 8
- `runtime::sources_polled::BoardEye → board::journal::Journal` (uses), weight 8
- `runtime::sources_polled::BoardEye → board::fn` (uses), weight 8
- `runtime::syntax_load::fn → setup::config::paths::fn` (uses), weight 8
- `runtime::syntax_load::fn → text::highlight::Config` (uses), weight 8
- `runtime::syntax_load::fn → text::syntaxes::fn` (uses), weight 8
- `runtime::syntax_load::Loader → text::highlight::Config` (has, uses), weight 8
- `runtime::tab_whose::fn → text::paths::fn` (uses), weight 8
- `runtime::terminal::fn → core::app::step::fn` (uses), weight 8
- `runtime::terminal::fn → core::app::sub::fn` (uses), weight 8
- `runtime::terminal::fn → core::app::wake::fn` (uses), weight 8
- `runtime::terminal::effects::fn → text::clipboard::fn` (uses), weight 8
- `runtime::terminal::frame::fn → core::app::count::fn` (uses), weight 8
- `runtime::terminal::frame::fn → core::app::fit::fn` (uses), weight 8
- `runtime::terminal::modes::fn → core::ui::caret::fn` (uses), weight 8
- `runtime::terminal::panic::fn → atomic::fn` (uses), weight 8
- `runtime::terminal::start::fn → atomic::lock::fn` (uses), weight 8
- `runtime::terminal::start::Start → setup::sync::syncer::Syncer` (has), weight 8
- `runtime::terminal::start::Start → telemetry::Telemetry` (has), weight 8
- `runtime::tree_git::fn → atomic::in_place::fn` (uses), weight 8
- `runtime::tree_git::fn → docs::tree::fn` (uses), weight 8
- `runtime::tree_git::fn → setup::sync::git::fn` (uses), weight 8
- `runtime::tree_git_base::fn → setup::sync::git::fn` (uses), weight 8
- `runtime::tree_git_base::fn → text::git_ref::fn` (uses), weight 8
- `runtime::tree_git_read::fn → repo::fn` (uses), weight 8
- `runtime::tree_git_read::fn → setup::sync::git::fn` (uses), weight 8
- `runtime::tree_git_read::fn → text::git_ref::fn` (uses), weight 8
- `runtime::tree_git_read::fn → text::worktree::fn` (uses), weight 8
- `runtime::tree_git_submodule::fn → setup::sync::git::fn` (uses), weight 8
- `runtime::tree_walk::Walk → atomic::in_place::fn` (uses), weight 8
- `runtime::tree_walk::Walk → docs::tree::fn` (uses), weight 8
- `runtime::tree_watch::fn → docs::tree::fn` (uses), weight 8
- `runtime::tree_watch::Known → docs::tree::fn` (uses), weight 8
- `runtime::uncovered::fn → docs::disk::fn` (uses), weight 8
- `runtime::uncovered::fn → docs::tree::fn` (uses), weight 8
- `runtime::uncovered::fn → repo::fn` (uses), weight 8
- `runtime::uncovered::fn → text::highlight::fn` (uses), weight 8
- `runtime::write_locked::fn → atomic::in_place::Locked` (uses), weight 8
- `runtime::write_locked::fn → atomic::in_place::Step` (uses), weight 8
- `runtime::write_locked::fn → atomic::lock::fn` (uses), weight 8
- `session::messages::Inbox → core::shared::session::message::Message` (uses), weight 8
- `session::messages::fn → core::shared::session::message::Message` (uses), weight 8
- `session::Sessions → core::shared::session::facts::Fact` (has, uses), weight 8
- `session::Sessions → core::shared::session::facts::News` (uses), weight 8
- `session::Sessions → core::shared::session::facts::Snap` (uses), weight 8
- `session::Sessions → core::shared::session::Command` (uses), weight 8
- `session::Sessions → core::shared::session::fn` (uses), weight 8
- `session::Sessions → text::shell::fn` (uses), weight 8
- `session::Sessions → text::terminal::fn` (uses), weight 8
- `session::output::Recorder → core::shared::session::output::Output` (has, uses), weight 8
- `session::pty::fn → mcp::fn` (uses), weight 8
- `session::pty::fn → setup::exe::fn` (uses), weight 8
- `session::pty::fn → text::hooks::fn` (uses), weight 8
- `session::pty::Cli → core::shared::session::Command` (uses), weight 8
- `session::pty::Cli → text::codex_hooks::fn` (uses), weight 8
- `session::teller::fn → core::shared::session::State` (uses), weight 8
- `session::teller::Teller → core::shared::session::message::Message` (uses), weight 8
- `session::teller::Teller → core::shared::session::output::Output` (has, uses), weight 8
- `session::teller::Teller → core::shared::session::State` (uses), weight 8
- `session::transcript::Tail → core::shared::session::message::Message` (uses), weight 8
- `session::transcript::fn → core::shared::session::message::Message` (uses), weight 8
- `session::watch::Seen → core::shared::session::output::Output` (has), weight 8
- `session::watch::Seen → core::shared::session::State` (has, uses), weight 8
- `session::watch::Change → core::shared::session::message::Message` (has), weight 8
- `session::watch::Look → core::shared::session::output::Output` (has), weight 8
- `session::watch::Look → core::shared::session::State` (has), weight 8
- `session::watch::Watch → core::shared::session::State` (has, uses), weight 8
- `setup::answers::Answers → atomic::lock::fn` (uses), weight 8
- `setup::answers::Answers → atomic::update::fn` (uses), weight 8
- `setup::answers::fn → atomic::fn` (uses), weight 8
- `setup::codex_trust::fn → atomic::update::fn` (uses), weight 8
- `setup::codex_trust::fn → text::answers::fn` (uses), weight 8
- `setup::codex_trust::fn → text::codex_hooks::fn` (uses), weight 8
- `setup::config::agent_env::fn → core::shared::agent_env::AgentEnv` (uses), weight 8
- `setup::config::agent_env::fn → repo::Limits` (uses), weight 8
- `setup::config::agent_env::fn → repo::fn` (uses), weight 8
- `setup::config::change::fn → atomic::lock::fn` (uses), weight 8
- `setup::config::change::fn → atomic::update::fn` (uses), weight 8
- `setup::config::keys_write::fn → keys::KeySpec` (uses), weight 8
- `setup::config::keys_write::fn → keys::pane::Pane` (uses), weight 8
- `setup::config::keys_write::fn → keys::seq::KeySeq` (uses), weight 8
- `setup::config::layers::fn → atomic::lock::fn` (uses), weight 8
- `setup::config::lsp_choice::fn → core::shared::lsp::choice::Choice` (uses), weight 8
- `setup::config::lsp_choice::fn → core::shared::lsp::choice::fn` (uses), weight 8
- `setup::config::lsp_choice::fn → core::shared::lsp::entry::Language` (uses), weight 8
- `setup::config::lsp_write::fn → core::shared::agent_env::Sources` (uses), weight 8
- `setup::config::fn → core::app::cmd::setting::Setting` (uses), weight 8
- `setup::config::fn → core::shared::profile::Profile` (uses), weight 8
- `setup::config::fn → core::shared::profile::fn` (uses), weight 8
- `setup::config::fn → core::shared::settings::Settings` (uses), weight 8
- `setup::config::UserConfig → atomic::in_place::fn` (uses), weight 8
- `setup::config::UserConfig → atomic::lock::fn` (uses), weight 8
- `setup::config::UserConfig → core::shared::find_rules::FindConfig` (has), weight 8
- `setup::config::UserConfig → core::shared::lsp::entry::Entry` (has), weight 8
- `setup::config::UserConfig → core::shared::notes_repo::NotesRepo` (uses), weight 8
- `setup::config::UserConfig → core::shared::profile::Kind` (uses), weight 8
- `setup::config::UserConfig → core::shared::settings::fn` (uses), weight 8
- `setup::config::UserConfig → keys::KeySpec` (has, uses), weight 8
- `setup::config::UserConfig → keys::Keymap` (uses), weight 8
- `setup::config::UserConfig → text::highlight::Config` (has), weight 8
- `setup::config::move_old::fn → atomic::lock::fn` (uses), weight 8
- `setup::config::parts::fn → core::shared::find_rules::problems::fn` (uses), weight 8
- `setup::config::parts::fn → core::shared::lsp::entry::fn` (uses), weight 8
- `setup::config::paths::fn → atomic::lock::fn` (uses), weight 8
- `setup::config::settings_read::fn → atomic::lock::fn` (uses), weight 8
- `setup::config::trust::fn → core::shared::agent_env::RepoFile` (uses), weight 8
- `setup::doctor::agent_checks::fn → core::shared::agent::Cmd` (uses), weight 8
- `setup::doctor::agent_checks::fn → core::shared::agent::Event` (uses), weight 8
- `setup::doctor::agent_checks::fn → keys::pane::Pane` (uses), weight 8
- `setup::doctor::checks::fn → core::shared::structure::Structure` (uses), weight 8
- `setup::doctor::checks::fn → docs::structure::fn` (uses), weight 8
- `setup::doctor::checks::fn → lsp::programs::System` (uses), weight 8
- `setup::doctor::checks::fn → repo::fn` (uses), weight 8
- `setup::doctor::checks::fn → runtime::music::fn` (uses), weight 8
- `setup::doctor::checks::fn → runtime::syntax_load::fn` (uses), weight 8
- `setup::doctor::claude_task::fn → core::shared::agent::Cmd` (uses), weight 8
- `setup::doctor::claude_task::fn → core::shared::agent::Event` (uses), weight 8
- `setup::doctor::codex_hooks::fn → text::answers::fn` (uses), weight 8
- `setup::doctor::fix::fn → atomic::update::fn` (uses), weight 8
- `setup::doctor::fix::fn → atomic::fn` (uses), weight 8
- `setup::doctor::fix::fn → docs::delta::fn` (uses), weight 8
- `setup::doctor::fix::fn → docs::structure::check::fn` (uses), weight 8
- `setup::doctor::fix::fn → docs::structure::fn` (uses), weight 8
- `setup::doctor::fix::Problem → docs::structure::check::Issue` (has), weight 8
- `setup::doctor::fonts::fn → keys::pane::Pane` (uses), weight 8
- `setup::doctor::fonts::fn → text::answers::fn` (uses), weight 8
- `setup::doctor::lsp::Found → core::shared::lsp::choice::Choice` (has), weight 8
- `setup::doctor::lsp::Found → core::shared::lsp::entry::Language` (has), weight 8
- `setup::doctor::lsp::fn → core::shared::lsp::choice::Choice` (uses), weight 8
- `setup::doctor::lsp::fn → core::shared::lsp::entry::fn` (uses), weight 8
- `setup::doctor::lsp::fn → lsp::programs::Server` (uses), weight 8
- `setup::doctor::lsp::fn → lsp::programs::Programs` (uses), weight 8
- `setup::doctor::lsp_place::Place → core::shared::lsp::entry::Language` (uses), weight 8
- `setup::doctor::lsp_place::Place → lsp::detect::fn` (uses), weight 8
- `setup::doctor::Paths → core::shared::agent_env::AgentEnv` (has), weight 8
- `setup::doctor::fn → core::shared::profile::Kind` (uses), weight 8
- `setup::doctor::fn → core::shared::profile::fn` (uses), weight 8
- `setup::doctor::off::fn → text::answers::fn` (uses), weight 8
- `setup::doctor::project::fn → atomic::update::fn` (uses), weight 8
- `setup::doctor::project::fn → core::shared::structure::Structure` (uses), weight 8
- `setup::doctor::project::fn → lsp::programs::System` (uses), weight 8
- `setup::doctor::project::fn → repo::fn` (uses), weight 8
- `setup::doctor::release::fn → core::version::fn` (uses), weight 8
- `setup::doctor::setup::fn → repo::fn` (uses), weight 8
- `setup::doctor::version::fn → repo::fn` (uses), weight 8
- `setup::fonts::recipe::fn → atomic::in_place::fn` (uses), weight 8
- `setup::logs::fn → text::loglets::Loglets` (uses), weight 8
- `setup::logs::fn → text::zendo_dir::fn` (uses), weight 8
- `setup::state::fn → core::shared::state::State` (uses), weight 8
- `setup::state::fn → text::zendo_dir::fn` (uses), weight 8
- `setup::sync::git::fn → atomic::lock::fn` (uses), weight 8
- `setup::sync::killed::fn → atomic::fn` (uses), weight 8
- `setup::sync::land::fn → atomic::in_place::Locked` (uses), weight 8
- `setup::sync::land::fn → atomic::lock::fn` (uses), weight 8
- `setup::sync::land::fn → atomic::fn` (uses), weight 8
- `setup::sync::land::Change → atomic::in_place::fn` (uses), weight 8
- `setup::sync::mirror::fn → atomic::in_place::fn` (uses), weight 8
- `setup::sync::mirror::fn → atomic::lock::fn` (uses), weight 8
- `setup::sync::fn → atomic::fn` (uses), weight 8
- `setup::sync::stage::fn → atomic::lock::fn` (uses), weight 8
- `setup::sync::stage::Stage → atomic::fn` (uses), weight 8
- `setup::sync::syncer::Worker → atomic::lock::fn` (uses), weight 8
- `telemetry::fn → core::shared::telemetry::Trigger` (uses), weight 8
- `telemetry::Telemetry → core::shared::telemetry::Event` (has, uses), weight 8
- `telemetry::Telemetry → setup::config::paths::fn` (uses), weight 8
- `text::clipboard::fn → setup::config::paths::fn` (uses), weight 8
- `text::code::themed::fn → core::ui::theme::Theme` (uses), weight 8
- `text::decor::fn → core::ui::memo::fn` (uses), weight 8
- `text::decor::fill::fn → core::ui::memo::fn` (uses), weight 8
- `text::decor::last::fn → core::ui::memo::fn` (uses), weight 8
- `text::decor::text::fn → core::ui::memo::fn` (uses), weight 8
- `text::find_member::fn → core::shared::find_rules::Verdict` (uses), weight 8
- `text::find_member::fn → core::shared::find_rules::FindRules` (uses), weight 8
- `text::ink::Hue → core::ui::theme::fn` (uses), weight 8
- `text::ink::Hue → docs::delta::fn` (uses), weight 8
- `text::ink::Ink → core::ui::theme::Theme` (uses), weight 8
- `text::ink::Row → core::ui::theme::Theme` (uses), weight 8
- `text::markdown::change::fn → core::ui::memo::Fast` (uses), weight 8
- `text::markdown::fence::Fence → core::ui::memo::fn` (uses), weight 8
- `text::markdown::kept::Kept → core::ui::memo::fn` (uses), weight 8
- `text::markdown::Rendered → core::ui::ink::fn` (uses), weight 8
- `text::markdown::Rendered → core::ui::theme::Theme` (uses), weight 8
- `text::markdown::themed::fn → core::ui::ink::fn` (uses), weight 8
- `text::markdown::themed::fn → core::ui::theme::Theme` (uses), weight 8
- `text::session_ids::fn → core::shared::fn` (uses), weight 8
- `text::terminal::fn → core::shared::fn` (uses), weight 8

### `graph_core_cross_edges`

- `core::app::after::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::app::after::fn → core::editor::writer::Writer` (reads), weight 9
- `core::app::after::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::app::attention::fn → core::side_chats::SideChats` (reads), weight 9
- `core::app::background::fn → core::transcript::thread::Thread` (reads, uses), weight 9
- `core::app::background::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::app::board::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::app::board_deliver::fn → core::library::view::View` (reads), weight 9
- `core::app::board_deliver::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::app::branch::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::app::branch::fn → core::editor::writer::Writer` (reads), weight 9
- `core::app::branch::fn → core::library::view::View` (reads), weight 9
- `core::app::branch::fn → core::tree::view::View` (reads), weight 9
- `core::app::chat::fn → core::library::view::View` (reads), weight 9
- `core::app::chat::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::app::chat_keys::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::app::chat::prompt::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::app::chat::prompt::fn → core::editor::writer::Writer` (reads), weight 9
- `core::app::chat::prompt::fn → core::library::view::View` (reads), weight 9
- `core::app::chat::prompt::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::app::chat_view::ChatView → core::transcript::threads::Threads` (reads, uses), weight 9
- `core::app::chat_view::fn → core::transcript::threads::Threads` (reads, uses), weight 9
- `core::app::cli::fn → core::library::view::View` (reads), weight 9
- `core::app::cli::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::app::cli::fn → core::writes::Writes` (reads), weight 9
- `core::app::code_nav::comments::fn → core::editor::geometry::Geometry` (reads), weight 9
- `core::app::code_nav::comments::fn → core::editor::geometry::column::Column` (reads), weight 9
- `core::app::code_nav::comments::fn → core::editor::writer::Writer` (reads), weight 9
- `core::app::code_nav::comments::fn → core::library::view::View` (reads), weight 9
- `core::app::code_nav::hover::fn → core::editor::geometry::Geometry` (reads), weight 9
- `core::app::code_nav::hover::fn → core::editor::geometry::column::Column` (reads), weight 9
- `core::app::code_nav::hover::fn → core::editor::writer::Writer` (reads), weight 9
- `core::app::code_nav::hover::fn → core::library::view::View` (reads), weight 9
- `core::app::code_nav::fn → core::editor::geometry::Geometry` (reads), weight 9
- `core::app::code_nav::fn → core::editor::geometry::column::Column` (reads), weight 9
- `core::app::code_nav::fn → core::library::view::View` (reads), weight 9
- `core::app::code_nav::occurrences::fn → core::editor::geometry::Geometry` (reads), weight 9
- `core::app::code_nav::occurrences::fn → core::library::view::View` (reads), weight 9
- `core::app::code_nav::search::fn → core::find::view::View` (reads), weight 9
- `core::app::code_nav::search::fn → core::library::view::View` (reads), weight 9
- `core::app::conflict::fn → core::conflicts::view::View` (reads), weight 9
- `core::app::conflict::fn → core::writes::view::View` (reads), weight 9
- `core::app::conflict::fn → core::writes::Writes` (reads), weight 9
- `core::app::count::fn → core::find::view::View` (reads), weight 9
- `core::app::count::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::app::cursor_map::fn → core::editor::geometry::Geometry` (reads), weight 9
- `core::app::decor_ask::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::app::decor_ask::fn → core::editor::reader::Reader` (reads), weight 9
- `core::app::decor_ask::fn → core::editor::writer::Writer` (reads), weight 9
- `core::app::decor_ask::fn → core::find::view::View` (reads), weight 9
- `core::app::delta::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::app::delta::fn → core::editor::writer::Writer` (reads), weight 9
- `core::app::delta::fn → core::library::view::View` (reads), weight 9
- `core::app::events::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::app::field_keys::fn → core::tree::view::View` (reads), weight 9
- `core::app::files::fn → core::library::view::View` (reads), weight 9
- `core::app::files_open::fn → core::editor::geometry::Geometry` (reads), weight 9
- `core::app::files_open::fn → core::library::view::View` (reads), weight 9
- `core::app::find::fn → core::find::view::View` (reads), weight 9
- `core::app::find::fn → core::library::view::View` (reads), weight 9
- `core::app::fit::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::app::fit::fn → core::editor::writer::Writer` (reads), weight 9
- `core::app::fit::chat::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::app::fit::model::fn → core::editor::writer::pass::Seen` (reads, uses), weight 9
- `core::app::fit::model::fn → core::editor::reader::Reader` (reads), weight 9
- `core::app::fit::model::fn → core::editor::writer::Writer` (reads), weight 9
- `core::app::fit::model::fn → core::library::view::View` (reads), weight 9
- `core::app::fit::place::fn → core::editor::geometry::Geometry` (reads, uses), weight 9
- `core::app::fit::place::fn → core::editor::geometry::column::Column` (reads), weight 9
- `core::app::fit::place::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::app::fit::place::fn → core::editor::reader::Reader` (reads), weight 9
- `core::app::fit::place::fn → core::editor::reader_place::TextPlace` (reads, uses), weight 9
- `core::app::fit::place::fn → core::editor::writer::Writer` (reads), weight 9
- `core::app::forks::io::fn → core::side_chats::SideChats` (reads), weight 9
- `core::app::forks::fn → core::side_chats::SideChats` (reads), weight 9
- `core::app::chat_view::frozen::Kept → core::transcript::frozen::Frozen` (has, reads, uses), weight 9
- `core::app::info::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::app::info::fn → core::editor::writer::Writer` (reads), weight 9
- `core::app::info::fn → core::library::view::View` (reads), weight 9
- `core::app::info::fn → core::side_chats::SideChats` (reads), weight 9
- `core::app::input::fn → core::library::view::View` (reads), weight 9
- `core::app::input::fn → core::tree::view::View` (reads), weight 9
- `core::app::jumps::fn → core::editor::geometry::Geometry` (reads), weight 9
- `core::app::jumps::fn → core::library::view::View` (reads), weight 9
- `core::app::jumps::fn → core::tabs::history::Went` (reads), weight 9
- `core::app::link_open::fn → core::editor::geometry::Geometry` (reads), weight 9
- `core::app::link_open::fn → core::editor::writer::Writer` (reads), weight 9
- `core::app::link_open::fn → core::library::view::View` (reads), weight 9
- `core::app::lsp::fn → core::library::view::View` (reads), weight 9
- `core::app::mouse::fn → core::editor::geometry::Geometry` (reads), weight 9
- `core::app::mouse::fn → core::editor::geometry::column::Column` (reads), weight 9
- `core::app::new::loaded::fn → core::library::view::View` (reads), weight 9
- `core::app::note_tabs::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::app::note_tabs::fn → core::editor::writer::Writer` (reads), weight 9
- `core::app::note_tabs::fn → core::library::view::View` (reads), weight 9
- `core::app::note_tabs::fn → core::tabs::Tabs` (reads, uses), weight 9
- `core::app::note_tabs::fn → core::tabs::View` (reads, uses), weight 9
- `core::app::overlays::fn → core::conflicts::view::View` (reads), weight 9
- `core::app::overlays::fn → core::library::view::View` (reads), weight 9
- `core::app::questions::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::app::read::fn → core::editor::geometry::Geometry` (reads), weight 9
- `core::app::read::fn → core::editor::geometry::column::Column` (reads), weight 9
- `core::app::read::large::fn → core::library::view::View` (reads), weight 9
- `core::app::say::fn → core::editor::geometry::Geometry` (reads), weight 9
- `core::app::selection::fn → core::editor::geometry::Geometry` (reads), weight 9
- `core::app::selection::fn → core::editor::reader::Reader` (reads), weight 9
- `core::app::selection::fn → core::editor::writer::Writer` (reads), weight 9
- `core::app::selection::fn → core::library::view::View` (reads), weight 9
- `core::app::shown::fn → core::transcript::lay::ItemInks` (reads, uses), weight 9
- `core::app::side_chat::fn → core::side_chats::SideChats` (reads), weight 9
- `core::app::side_chat::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::app::side_chat::keys::fn → core::side_chats::SideChats` (reads), weight 9
- `core::app::side_info::fn → core::side_chats::SideChats` (reads), weight 9
- `core::app::spec::fn → core::library::view::View` (reads), weight 9
- `core::app::spec::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::app::steps::fn → core::library::view::View` (reads), weight 9
- `core::app::steps::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::app::note_tabs::colors::fn → core::library::view::View` (reads), weight 9
- `core::app::note_tabs::colors::fn → core::tree::view::View` (reads), weight 9
- `core::app::tasks::fn → core::editor::geometry::Geometry` (reads), weight 9
- `core::app::tasks::fn → core::editor::geometry::column::Column` (reads), weight 9
- `core::app::terminal::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::app::terminal::fn → core::editor::writer::Writer` (reads), weight 9
- `core::app::chip_keys::tools::fn → core::library::view::View` (reads), weight 9
- `core::app::chip_keys::tools::fn → core::side_chats::SideChats` (reads), weight 9
- `core::app::tree::fn → core::tree::view::View` (reads), weight 9
- `core::app::version::fn → core::library::view::View` (reads), weight 9
- `core::app::wake::fn → core::library::view::View` (reads), weight 9
- `core::app::wake::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::app::wake::fn → core::tree::view::View` (reads), weight 9
- `core::app::work::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::app::work::fn → core::editor::writer::Writer` (reads), weight 9
- `core::app::work::fn → core::find::view::View` (reads), weight 9
- `core::app::work::fn → core::library::view::View` (reads), weight 9
- `core::app::work::meta::fn → core::library::view::View` (reads), weight 9
- `core::app::work::names::fn → core::names::Names` (reads), weight 9
- `core::app::work::names::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::app::work::recap::fn → core::library::view::View` (reads), weight 9
- `core::app::work::review::fn → core::jobs::Jobs` (reads), weight 9
- `core::app::work::review::fn → core::library::view::View` (reads), weight 9
- `core::app::work::review::fn → core::reviews::Reviews` (reads), weight 9
- `core::app::work::title::fn → core::jobs::Jobs` (reads), weight 9
- `core::app::work::title::fn → core::titles::TitleJob` (reads, uses), weight 9
- `core::app::work::title::fn → core::titles::Titles` (reads), weight 9
- `core::app::worktree::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::app::worktree::fn → core::tree::view::View` (reads), weight 9
- `core::app::write_large::fn → core::library::view::View` (reads), weight 9
- `core::jobs::Jobs → core::app::jobs::RecapJob` (has, reads, uses), weight 9
- `core::ui::back_button::fn → core::editor::screen::Screen` (reads), weight 9
- `core::ui::back_button::fn → core::editor::writer::Writer` (reads), weight 9
- `core::ui::caret::fn → core::editor::writer::Writer` (reads), weight 9
- `core::ui::chat::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::ui::chat_input::fn → core::library::view::View` (reads), weight 9
- `core::ui::code_hover::fn → core::editor::reader::Reader` (reads), weight 9
- `core::ui::code_hover::fn → core::editor::writer::Writer` (reads), weight 9
- `core::ui::conflict::fn → core::conflicts::view::View` (reads), weight 9
- `core::ui::conflict::fn → core::conflicts::view::Window` (reads), weight 9
- `core::ui::delta_pane::fn → core::library::view::View` (reads), weight 9
- `core::ui::delta_pane::fn → core::work::base::Base` (reads), weight 9
- `core::ui::delta_pane::fn → core::work::view::View` (reads), weight 9
- `core::ui::find::fn → core::find::view::View` (reads), weight 9
- `core::ui::find::fn → core::find::view::Row` (reads, uses), weight 9
- `core::ui::find_query::fn → core::find::view::View` (reads), weight 9
- `core::ui::find_symbols::fn → core::find::view::View` (reads), weight 9
- `core::ui::float::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::ui::float::fn → core::editor::writer::Writer` (reads), weight 9
- `core::ui::layers::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::ui::layers::fn → core::editor::writer::Writer` (reads), weight 9
- `core::ui::layout::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::ui::layout::fn → core::editor::writer::Writer` (reads), weight 9
- `core::ui::layout::fn → core::library::view::View` (reads), weight 9
- `core::ui::layout::fn → core::work::view::View` (reads), weight 9
- `core::ui::fn → core::editor::writer::Writer` (reads), weight 9
- `core::ui::overlays::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::ui::overlays::fn → core::editor::writer::Writer` (reads), weight 9
- `core::ui::read::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::ui::read::fn → core::editor::screen::Screen` (reads, uses), weight 9
- `core::ui::read::fn → core::editor::writer::Writer` (reads), weight 9
- `core::ui::read::fn → core::library::view::View` (reads), weight 9
- `core::ui::read_large::fn → core::editor::writer::Writer` (reads), weight 9
- `core::ui::read_marks::fn → core::editor::screen::Screen` (reads, uses), weight 9
- `core::ui::read_plan::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::ui::read_plan::fn → core::editor::screen::Screen` (reads), weight 9
- `core::ui::read_plan::fn → core::editor::writer::Writer` (reads), weight 9
- `core::ui::read_plan::fn → core::library::view::View` (reads), weight 9
- `core::ui::review::fn → core::jobs::Jobs` (reads), weight 9
- `core::ui::review::fn → core::reviews::Reviews` (reads), weight 9
- `core::ui::screen::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::ui::screen::fn → core::editor::writer::Writer` (reads), weight 9
- `core::ui::side_tabs::fn → core::side_chats::SideChats` (reads), weight 9
- `core::ui::side_tabs::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::ui::status::fn → core::editor::screen::Screen` (reads), weight 9
- `core::ui::status::fn → core::editor::writer::Writer` (reads), weight 9
- `core::ui::status::fn → core::find::view::View` (reads), weight 9
- `core::ui::status::fn → core::library::view::View` (reads), weight 9
- `core::ui::status::fn → core::work::view::View` (reads), weight 9
- `core::ui::tree::fn → core::library::view::View` (reads), weight 9
- `core::ui::tree::fn → core::tree::view::View` (reads, uses), weight 9
- `core::ui::tree_strip::fn → core::tree::view::View` (reads), weight 9
- `core::ui::write::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::ui::write::fn → core::editor::screen::Screen` (reads), weight 9
- `core::ui::write::fn → core::editor::writer::Writer` (reads), weight 9
- `core::ui::write::write_shown::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::ui::write::write_shown::fn → core::editor::screen::Screen` (reads), weight 9
- `core::ui::write::write_shown::fn → core::editor::writer::Writer` (reads), weight 9
- `core::app::after::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::after::fn → core::transcript::lay::after::fn` (uses), weight 6
- `core::app::at_keys::fn → core::chat_input::composer_msg::Msg` (uses), weight 6
- `core::app::attention::fn → core::terms_io::Msg` (uses), weight 6
- `core::app::background::fn → core::transcript::thread::fn` (uses), weight 6
- `core::app::background::fn → core::transcript::Msg` (uses), weight 6
- `core::app::board::fn → core::board_link::msg::Session` (uses), weight 6
- `core::app::board_deliver::fn → core::side_chats::names::fn` (uses), weight 6
- `core::app::board_deliver::fn → core::terms_io::Msg` (uses), weight 6
- `core::app::board_deliver::fn → core::transcript::Msg` (uses), weight 6
- `core::app::branch::fn → core::editor::kinds::Mode` (uses), weight 6
- `core::app::branch::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::chat::fn → core::editor::kinds::Mode` (uses), weight 6
- `core::app::chat::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::chat::fn → core::editor::Msg` (uses), weight 6
- `core::app::chat::fn → core::terms_io::Msg` (uses), weight 6
- `core::app::chat::asks::fn → core::side_chats::names::fn` (uses), weight 6
- `core::app::chat::asks::fn → core::transcript::Msg` (uses), weight 6
- `core::app::chat::inputs::fn → core::chat_input::composer_msg::Msg` (uses), weight 6
- `core::app::chat::inputs::fn → core::chat_input::pane::Msg` (uses), weight 6
- `core::app::chat_keys::fn → core::chat_input::composer_msg::Msg` (uses), weight 6
- `core::app::chat_keys::fn → core::chat_input::EditMsg` (uses), weight 6
- `core::app::chat_keys::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::chat_keys::fn → core::editor::Msg` (uses), weight 6
- `core::app::chat_keys::fn → core::side_chats::names::fn` (uses), weight 6
- `core::app::chat_keys::fn → core::transcript::Msg` (uses), weight 6
- `core::app::chat::prompt::fn → core::editor::kinds::Mode` (uses), weight 6
- `core::app::chat::prompt::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::chat::prompt::fn → core::transcript::thread::fn` (uses), weight 6
- `core::app::chat::prompt::fn → core::transcript::thread::Thread` (uses), weight 6
- `core::app::chat_view::settle::Then → core::transcript::laid::RowPlace` (has), weight 6
- `core::app::chat_view::ChatView → core::transcript::laid::RowPlace` (has, uses), weight 6
- `core::app::chat_view::ChatView → core::transcript::laid::follow::fn` (uses), weight 6
- `core::app::chip_keys::fn → core::chat_input::composer::chip_view::chip_rows::ChipMove` (uses), weight 6
- `core::app::chip_keys::fn → core::chat_input::window::Msg` (uses), weight 6
- `core::app::cli::fn → core::hold::Msg` (uses), weight 6
- `core::app::cli::fn → core::side_chats::names::fn` (uses), weight 6
- `core::app::cli::fn → core::terms_io::Msg` (uses), weight 6
- `core::app::cli::fn → core::transcript::Msg` (uses), weight 6
- `core::app::cli::forks::fn → core::side_chats::names::fn` (uses), weight 6
- `core::app::cli::forks::fn → core::terms_io::Msg` (uses), weight 6
- `core::app::cli::forks::fn → core::transcript::thread::fn` (uses), weight 6
- `core::app::cli::forks::fn → core::transcript::Msg` (uses), weight 6
- `core::app::cmd::Cmd → core::chat_input::cmd::Cmd` (uses), weight 6
- `core::app::code_nav::comments::fn → core::editor::geometry::notes::Comments` (uses), weight 6
- `core::app::code_nav::comments::fn → core::editor::kinds::Mode` (uses), weight 6
- `core::app::code_nav::comments::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::code_nav::comments::fn → core::editor::Msg` (uses), weight 6
- `core::app::code_nav::hover::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::code_nav::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::code_nav::fn → core::editor::Msg` (uses), weight 6
- `core::app::code_nav::occurrences::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::cli::codex_hooks::fn → core::terms_io::Msg` (uses), weight 6
- `core::app::conflict::fn → core::conflicts::explain::Light` (uses), weight 6
- `core::app::conflict::fn → core::conflicts::Side` (uses), weight 6
- `core::app::conflict::fn → core::conflicts::Msg` (uses), weight 6
- `core::app::conflict::fn → core::writes::msg::Msg` (uses), weight 6
- `core::app::cursor_map::fn → core::editor::geometry::column::lines::Texts` (uses), weight 6
- `core::app::cursor_map::fn → core::editor::geometry::column::lines::Flags` (uses), weight 6
- `core::app::cursor_map::fn → core::editor::geometry::column::lines::LineRows` (uses), weight 6
- `core::app::cursor_map::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::cursor_map::fn → core::editor::read::Msg` (uses), weight 6
- `core::app::cursor_map::fn → core::editor::Msg` (uses), weight 6
- `core::app::date_keys::fn → core::editor::Msg` (uses), weight 6
- `core::app::date_keys::fn → core::editor::Out` (uses), weight 6
- `core::app::decor_ask::fn → core::editor::kinds::Mode` (uses), weight 6
- `core::app::decor_ask::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::delta::fn → core::editor::kinds::Mode` (uses), weight 6
- `core::app::delta::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::delta::fn → core::work::msg::Msg` (uses), weight 6
- `core::app::events::fn → core::chat_input::composer_msg::Msg` (uses), weight 6
- `core::app::events::fn → core::editor::Msg` (uses), weight 6
- `core::app::events::fn → core::hold::Msg` (uses), weight 6
- `core::app::events::fn → core::jobs::Msg` (uses), weight 6
- `core::app::events::fn → core::side_chats::names::fn` (uses), weight 6
- `core::app::events::fn → core::transcript::Msg` (uses), weight 6
- `core::app::events::said::fn → core::hold::fn` (uses), weight 6
- `core::app::events::said::fn → core::jobs::Out` (uses), weight 6
- `core::app::field_keys::fn → core::editor::Msg` (uses), weight 6
- `core::app::files::fn → core::editor::kinds::Mode` (uses), weight 6
- `core::app::files::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::files::fn → core::editor::read::Msg` (uses), weight 6
- `core::app::files::fn → core::editor::Msg` (uses), weight 6
- `core::app::files::fn → core::editor::Out` (uses), weight 6
- `core::app::files::fn → core::titles::fn` (uses), weight 6
- `core::app::files_apply::fn → core::editor::Out` (uses), weight 6
- `core::app::files_apply::moves::fn → core::logs::Msg` (uses), weight 6
- `core::app::files_apply::moves::fn → core::titles::Msg` (uses), weight 6
- `core::app::files_apply::moves::fn → core::transcript::Msg` (uses), weight 6
- `core::app::files_apply::moves::fn → core::writes::msg::Msg` (uses), weight 6
- `core::app::files::news::fn → core::hold::Msg` (uses), weight 6
- `core::app::files::news::fn → core::jobs::Msg` (uses), weight 6
- `core::app::files::news::fn → core::library::msg::News` (uses), weight 6
- `core::app::files::news::fn → core::recaps::Msg` (uses), weight 6
- `core::app::files::news::fn → core::writes::msg::Msg` (uses), weight 6
- `core::app::files::news::fn → core::writes::msg::Out` (uses), weight 6
- `core::app::files_open::fn → core::chat_input::window::Msg` (uses), weight 6
- `core::app::files_open::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::files_open::fn → core::editor::read::Msg` (uses), weight 6
- `core::app::files_open::fn → core::editor::reader_place::TextPlace` (uses), weight 6
- `core::app::find::fn → core::editor::kinds::Mode` (uses), weight 6
- `core::app::find::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::find::fn → core::editor::Msg` (uses), weight 6
- `core::app::find::fn → core::find::msg::Msg` (uses), weight 6
- `core::app::find::fn → core::find::msg::Out` (uses), weight 6
- `core::app::find::fn → core::hold::Msg` (uses), weight 6
- `core::app::find::fn → core::terms_io::Msg` (uses), weight 6
- `core::app::fit::fn → core::editor::geometry::Geometry` (uses), weight 6
- `core::app::fit::fn → core::editor::kinds::Mode` (uses), weight 6
- `core::app::fit::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::fit::fn → core::editor::read::Msg` (uses), weight 6
- `core::app::fit::fn → core::editor::Msg` (uses), weight 6
- `core::app::fit::fn → core::terms_io::Msg` (uses), weight 6
- `core::app::fit::chat::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::fit::chat::fn → core::transcript::laid::follow::fn` (uses), weight 6
- `core::app::fit::chat::fn → core::transcript::Msg` (uses), weight 6
- `core::app::fit::model::fn → core::editor::geometry::Geometry` (uses), weight 6
- `core::app::fit::model::fn → core::editor::geometry::Body` (uses), weight 6
- `core::app::fit::model::fn → core::editor::geometry::Change` (uses), weight 6
- `core::app::fit::model::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::fit::model::fn → core::editor::read::Msg` (uses), weight 6
- `core::app::fit::model::fn → core::editor::Msg` (uses), weight 6
- `core::app::fit::place::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::fit::place::fn → core::editor::read::Msg` (uses), weight 6
- `core::app::float::fn → core::editor::Msg` (uses), weight 6
- `core::app::forks::io::Then → core::side_chats::names::fn` (uses), weight 6
- `core::app::forks::io::fn → core::chat_input::composer_msg::Msg` (uses), weight 6
- `core::app::forks::io::fn → core::side_chats::fn` (uses), weight 6
- `core::app::forks::io::fn → core::side_chats::Msg` (uses), weight 6
- `core::app::forks::fn → core::chat_input::composer_msg::Msg` (uses), weight 6
- `core::app::forks::fn → core::side_chats::names::fn` (uses), weight 6
- `core::app::forks::fn → core::side_chats::fn` (uses), weight 6
- `core::app::forks::fn → core::side_chats::Msg` (uses), weight 6
- `core::app::forks::fn → core::transcript::thread::fn` (uses), weight 6
- `core::app::forks::fn → core::transcript::Msg` (uses), weight 6
- `core::app::fresh::fn → core::transcript::thread::fn` (uses), weight 6
- `core::app::fresh::fn → core::transcript::Msg` (uses), weight 6
- `core::app::chat_view::frozen::Kept → core::transcript::frozen::Msg` (uses), weight 6
- `core::app::chat_view::frozen::Kept → core::transcript::thread::Thread` (uses), weight 6
- `core::app::hold::fn → core::hold::Msg` (uses), weight 6
- `core::app::info::fn → core::chat_input::composer_msg::Msg` (uses), weight 6
- `core::app::info::fn → core::editor::kinds::Mode` (uses), weight 6
- `core::app::info::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::info::fn → core::transcript::thread::fn` (uses), weight 6
- `core::app::input::fn → core::chat_input::composer_msg::Msg` (uses), weight 6
- `core::app::input::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::input::fn → core::jobs::Msg` (uses), weight 6
- `core::app::input::fn → core::recaps::Msg` (uses), weight 6
- `core::app::input::fn → core::terms_io::Msg` (uses), weight 6
- `core::app::jobs::RecapJob → core::meta::Meta` (has), weight 6
- `core::app::jobs::RecapJob → core::titles::TitleJob` (has), weight 6
- `core::app::jumps::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::jumps::fn → core::tabs::SessionMsg` (uses), weight 6
- `core::app::jumps::fn → core::tabs::Out` (uses), weight 6
- `core::app::library::fn → core::library::msg::Msg` (uses), weight 6
- `core::app::library::fn → core::library::out::Out` (uses), weight 6
- `core::app::library_said::fn → core::library::out::Out` (uses), weight 6
- `core::app::link_open::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::link_open::fn → core::editor::read::Msg` (uses), weight 6
- `core::app::mouse::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::mouse::fn → core::editor::read::Msg` (uses), weight 6
- `core::app::mouse::fn → core::editor::Msg` (uses), weight 6
- `core::app::mouse::fn → core::jobs::Msg` (uses), weight 6
- `core::app::mouse::fn → core::recaps::Msg` (uses), weight 6
- `core::app::mouse::fn → core::terms_io::Msg` (uses), weight 6
- `core::app::mouse::buttons::fn → core::terms_io::Msg` (uses), weight 6
- `core::app::mouse::clicks::fn → core::chat_input::composer::chip_view::chip_rows::ChipMove` (uses), weight 6
- `core::app::mouse::clicks::fn → core::chat_input::window::Msg` (uses), weight 6
- `core::app::new::fn → core::jobs::Msg` (uses), weight 6
- `core::app::new::fn → core::recaps::Msg` (uses), weight 6
- `core::app::new::loaded::fn → core::chat_input::pane::Msg` (uses), weight 6
- `core::app::new::loaded::fn → core::logs::Msg` (uses), weight 6
- `core::app::note_tabs::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::note_tabs::fn → core::tabs::Msg` (uses), weight 6
- `core::app::note_tabs::fn → core::tabs::SessionMsg` (uses), weight 6
- `core::app::note_tabs::fn → core::tabs::Out` (uses), weight 6
- `core::app::questions::fn → core::transcript::thread::Thread` (uses), weight 6
- `core::app::questions::fn → core::transcript::Msg` (uses), weight 6
- `core::app::questions::fn → core::transcript::ask::Choice` (uses), weight 6
- `core::app::read::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::read::fn → core::editor::read::Msg` (uses), weight 6
- `core::app::read::fn → core::editor::Msg` (uses), weight 6
- `core::app::read::fn → core::editor::Out` (uses), weight 6
- `core::app::read::large::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::read::large::fn → core::large::registry::Msg` (uses), weight 6
- `core::app::say::fn → core::chat_input::composer_msg::Msg` (uses), weight 6
- `core::app::say::fn → core::editor::kinds::Say` (uses), weight 6
- `core::app::say::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::say::fn → core::editor::read::Msg` (uses), weight 6
- `core::app::say::fn → core::editor::Msg` (uses), weight 6
- `core::app::selection::fn → core::chat_input::composer_msg::Msg` (uses), weight 6
- `core::app::selection::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::selection::fn → core::editor::read::Msg` (uses), weight 6
- `core::app::selection::copy::fn → core::editor::Msg` (uses), weight 6
- `core::app::selection::copy::fn → core::editor::Out` (uses), weight 6
- `core::app::shown::Shown → core::transcript::laid::RowPlace` (uses), weight 6
- `core::app::shown::Shown → core::transcript::laid::Laid` (has, uses), weight 6
- `core::app::shown::Shown → core::transcript::lay::fn` (uses), weight 6
- `core::app::shown::Shown → core::transcript::lay::ItemInks` (uses), weight 6
- `core::app::shown::Shown → core::transcript::lay::after::fn` (uses), weight 6
- `core::app::shown::Shown → core::transcript::lay::steps::fn` (uses), weight 6
- `core::app::side_chat::fn → core::chat_input::composer_msg::Msg` (uses), weight 6
- `core::app::side_chat::fn → core::side_chats::names::fn` (uses), weight 6
- `core::app::side_chat::fn → core::side_chats::fn` (uses), weight 6
- `core::app::side_chat::fn → core::side_chats::Msg` (uses), weight 6
- `core::app::side_chat::fn → core::transcript::thread::fn` (uses), weight 6
- `core::app::side_chat::fn → core::transcript::Msg` (uses), weight 6
- `core::app::side_chat::keys::fn → core::side_chats::names::fn` (uses), weight 6
- `core::app::side_chat::keys::fn → core::side_chats::Msg` (uses), weight 6
- `core::app::side_info::fn → core::side_chats::names::fn` (uses), weight 6
- `core::app::side_info::fn → core::transcript::thread::fn` (uses), weight 6
- `core::app::spec::fn → core::chat_input::composer_msg::Msg` (uses), weight 6
- `core::app::spec::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::spec::fn → core::terms_io::Msg` (uses), weight 6
- `core::app::spec::fn → core::titles::Msg` (uses), weight 6
- `core::app::spec::fn → core::transcript::thread::fn` (uses), weight 6
- `core::app::step::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::steps::fn → core::chat_input::composer_msg::Msg` (uses), weight 6
- `core::app::steps::fn → core::transcript::Msg` (uses), weight 6
- `core::app::sub::Sub → core::board_link::BoardWatch` (has), weight 6
- `core::app::syntax_question::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::note_tabs::colors::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::note_tabs::colors::fn → core::tabs::SessionMsg` (uses), weight 6
- `core::app::note_tabs::colors::fn → core::tabs::whose::Whose` (uses), weight 6
- `core::app::note_tabs::colors::fn → core::tabs::whose::Files` (uses), weight 6
- `core::app::note_tabs::colors::fn → core::tabs::whose::Msg` (uses), weight 6
- `core::app::tasks::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::tasks::fn → core::editor::Msg` (uses), weight 6
- `core::app::terminal::fn → core::chat_input::composer_msg::Msg` (uses), weight 6
- `core::app::terminal::fn → core::editor::kinds::Mode` (uses), weight 6
- `core::app::terminal::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::terminal::fn → core::editor::Msg` (uses), weight 6
- `core::app::terminal::fn → core::terms_io::Msg` (uses), weight 6
- `core::app::terminal_mouse::fn → core::terms_io::Msg` (uses), weight 6
- `core::app::chip_keys::tools::fn → core::chat_input::tools::Msg` (uses), weight 6
- `core::app::chip_keys::tools::fn → core::chat_input::window::Msg` (uses), weight 6
- `core::app::chip_keys::tools::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::chip_keys::tools::fn → core::transcript::thread::fn` (uses), weight 6
- `core::app::transcript_keys::fn → core::chat_input::composer_msg::Msg` (uses), weight 6
- `core::app::chat_view::transcript::places::Places → core::transcript::laid::RowPlace` (has), weight 6
- `core::app::tree::fn → core::tree::msg::Msg` (uses), weight 6
- `core::app::tree::fn → core::tree::msg::Out` (uses), weight 6
- `core::app::undo::fn → core::chat_input::composer_msg::Msg` (uses), weight 6
- `core::app::undo::fn → core::editor::Msg` (uses), weight 6
- `core::app::undo::fn → core::editor::Out` (uses), weight 6
- `core::app::undo::fn → core::writes::msg::Msg` (uses), weight 6
- `core::app::undo::fn → core::writes::msg::Out` (uses), weight 6
- `core::app::wake::fn → core::chat_input::pane::Msg` (uses), weight 6
- `core::app::wake::fn → core::hold::fn` (uses), weight 6
- `core::app::wake::fn → core::transcript::lay::after::fn` (uses), weight 6
- `core::app::watch_limit::fn → core::terms_io::Msg` (uses), weight 6
- `core::app::work::fn → core::chat_input::composer_msg::Msg` (uses), weight 6
- `core::app::work::fn → core::editor::kinds::Mode` (uses), weight 6
- `core::app::work::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::work::fn → core::jobs::Msg` (uses), weight 6
- `core::app::work::fn → core::recaps::Msg` (uses), weight 6
- `core::app::work::fn → core::work::msg::Msg` (uses), weight 6
- `core::app::work::fn → core::work::msg::Out` (uses), weight 6
- `core::app::work::meta::fn → core::jobs::Msg` (uses), weight 6
- `core::app::work::meta::fn → core::meta::fn` (uses), weight 6
- `core::app::work::meta::fn → core::meta::Msg` (uses), weight 6
- `core::app::work::meta::fn → core::meta::Meta` (uses), weight 6
- `core::app::work::names::fn → core::jobs::Msg` (uses), weight 6
- `core::app::work::names::fn → core::names::fn` (uses), weight 6
- `core::app::work::names::fn → core::names::Msg` (uses), weight 6
- `core::app::work::names::fn → core::names::Out` (uses), weight 6
- `core::app::work::names::fn → core::transcript::thread::fn` (uses), weight 6
- `core::app::work::names::fn → core::transcript::Msg` (uses), weight 6
- `core::app::work::recap::fn → core::jobs::Msg` (uses), weight 6
- `core::app::work::recap::fn → core::meta::Msg` (uses), weight 6
- `core::app::work::recap::fn → core::recaps::Msg` (uses), weight 6
- `core::app::work::recap::fn → core::reviews::Msg` (uses), weight 6
- `core::app::work::review::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::work::review::fn → core::jobs::Msg` (uses), weight 6
- `core::app::work::review::fn → core::reviews::Review` (uses), weight 6
- `core::app::work::review::fn → core::reviews::fn` (uses), weight 6
- `core::app::work::review::fn → core::reviews::Msg` (uses), weight 6
- `core::app::work::title::fn → core::editor::Msg` (uses), weight 6
- `core::app::work::title::fn → core::jobs::Msg` (uses), weight 6
- `core::app::work::title::fn → core::meta::fn` (uses), weight 6
- `core::app::work::title::fn → core::titles::fn` (uses), weight 6
- `core::app::work::title::fn → core::titles::Msg` (uses), weight 6
- `core::app::work::title::fn → core::titles::Out` (uses), weight 6
- `core::app::worktree::fn → core::jobs::Msg` (uses), weight 6
- `core::app::worktree::fn → core::transcript::thread::fn` (uses), weight 6
- `core::app::write::fn → core::editor::Msg` (uses), weight 6
- `core::app::write::fn → core::editor::Out` (uses), weight 6
- `core::app::write_large::fn → core::large::registry::Msg` (uses), weight 6
- `core::app::write_rows::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::write_rows::fn → core::editor::Msg` (uses), weight 6
- `core::editor::geometry::fn → core::ui::memo::fn` (uses), weight 6
- `core::editor::writer::Writer → core::ui::memo::fn` (uses), weight 6
- `core::jobs::Msg → core::app::jobs::RecapJob` (has), weight 6
- `core::jobs::Out → core::app::jobs::RecapJob` (has), weight 6
- `core::transcript::lay::fn → core::ui::memo::fn` (uses), weight 6
- `core::ui::back_button::fn → core::editor::kinds::Mode` (uses), weight 6
- `core::ui::caret::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::ui::chat::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::ui::chip_view::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::ui::cli::fn → core::transcript::thread::fn` (uses), weight 6
- `core::ui::conflict::fn → core::conflicts::text::Row` (uses), weight 6
- `core::ui::conflict::fn → core::conflicts::view::fn` (uses), weight 6
- `core::ui::find::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::ui::float::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::ui::frame::Frame → core::editor::writer::pass::Pass` (has), weight 6
- `core::ui::layers::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::ui::layout::fn → core::editor::kinds::Mode` (uses), weight 6
- `core::ui::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::ui::overlays::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::ui::read::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::ui::read_large::fn → core::editor::kinds::Mode` (uses), weight 6
- `core::ui::read_plan::fn → core::editor::geometry::Geometry` (uses), weight 6
- `core::ui::read_plan::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::ui::screen::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::ui::status::fn → core::editor::kinds::Mode` (uses), weight 6
- `core::ui::status::fn → core::library::prompt::FilePrompt` (uses), weight 6
- `core::ui::tab_row::fn → core::tabs::whose::Whose` (uses), weight 6
- `core::ui::tab_row::fn → core::transcript::lay::after::fn` (uses), weight 6
- `core::ui::thread_chips::themed::fn → core::transcript::lay::chips::fn` (uses), weight 6
- `core::ui::write::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::ui::write::write_shown::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::after::fn → core::agent::Agent` (reads), weight 3
- `core::app::after::fn → core::docs::Docs` (reads), weight 3
- `core::app::attention::fn → core::agent::Agent` (reads), weight 3
- `core::app::background::fn → core::agent::Agent` (reads), weight 3
- `core::app::board::fn → core::agent::Agent` (reads), weight 3
- `core::app::board_deliver::fn → core::agent::Agent` (reads), weight 3
- `core::app::board_deliver::fn → core::docs::Docs` (reads), weight 3
- `core::app::branch::fn → core::docs::Docs` (reads), weight 3
- `core::app::chat::fn → core::agent::Agent` (reads), weight 3
- `core::app::chat::fn → core::docs::Docs` (reads), weight 3
- `core::app::chat_keys::fn → core::agent::Agent` (reads), weight 3
- `core::app::chat::prompt::fn → core::agent::Agent` (reads), weight 3
- `core::app::chat::prompt::fn → core::docs::Docs` (reads), weight 3
- `core::app::cli::fn → core::agent::Agent` (reads), weight 3
- `core::app::cli::fn → core::docs::Docs` (reads), weight 3
- `core::app::cli::forks::fn → core::agent::Agent` (reads), weight 3
- `core::app::cmd::Cmd → core::docs::cmd::Cmd` (reads), weight 3
- `core::app::code_nav::comments::fn → core::docs::Docs` (reads), weight 3
- `core::app::code_nav::hover::fn → core::codenav::View` (reads), weight 3
- `core::app::code_nav::hover::fn → core::docs::Docs` (reads), weight 3
- `core::app::code_nav::fn → core::docs::Docs` (reads), weight 3
- `core::app::code_nav::occurrences::fn → core::codenav::View` (reads), weight 3
- `core::app::code_nav::occurrences::fn → core::docs::Docs` (reads), weight 3
- `core::app::code_nav::search::fn → core::docs::Docs` (reads), weight 3
- `core::app::conflict::fn → core::docs::Docs` (reads), weight 3
- `core::app::count::fn → core::agent::Agent` (reads), weight 3
- `core::app::count::fn → core::docs::Docs` (reads), weight 3
- `core::app::decor_ask::fn → core::agent::Agent` (reads), weight 3
- `core::app::decor_ask::fn → core::docs::Docs` (reads), weight 3
- `core::app::delta::fn → core::docs::Docs` (reads), weight 3
- `core::app::events::fn → core::agent::Agent` (reads), weight 3
- `core::app::field_keys::fn → core::docs::Docs` (reads), weight 3
- `core::app::files::fn → core::docs::Docs` (reads), weight 3
- `core::app::files_apply::fn → core::docs::cmd::Cmd` (reads), weight 3
- `core::app::files_open::fn → core::docs::cmd::Cmd` (reads), weight 3
- `core::app::files_open::fn → core::docs::Docs` (reads), weight 3
- `core::app::find::fn → core::docs::Docs` (reads), weight 3
- `core::app::fit::fn → core::docs::Docs` (reads), weight 3
- `core::app::fit::chat::fn → core::agent::Agent` (reads), weight 3
- `core::app::fit::model::fn → core::docs::Docs` (reads), weight 3
- `core::app::fit::place::fn → core::docs::Docs` (reads), weight 3
- `core::app::forks::io::fn → core::agent::Agent` (reads), weight 3
- `core::app::forks::fn → core::agent::Agent` (reads), weight 3
- `core::app::hold::fn → core::agent::Agent` (reads), weight 3
- `core::app::info::fn → core::agent::Agent` (reads), weight 3
- `core::app::info::fn → core::base_pick::BasePick` (reads), weight 3
- `core::app::info::fn → core::docs::Docs` (reads), weight 3
- `core::app::input::fn → core::agent::Agent` (reads), weight 3
- `core::app::input::fn → core::docs::Docs` (reads), weight 3
- `core::app::input::fn → core::key_seq::KeySeq` (reads), weight 3
- `core::app::jumps::fn → core::docs::Docs` (reads), weight 3
- `core::app::link_open::fn → core::agent::Agent` (reads), weight 3
- `core::app::link_open::fn → core::docs::Docs` (reads), weight 3
- `core::app::lsp::fn → core::codenav::CodeNav` (reads), weight 3
- `core::app::lsp::fn → core::docs::Docs` (reads), weight 3
- `core::app::mouse::fn → core::agent::Agent` (reads), weight 3
- `core::app::new::loaded::fn → core::docs::Docs` (reads), weight 3
- `core::app::note_tabs::fn → core::docs::Docs` (reads), weight 3
- `core::app::overlays::fn → core::agent::Agent` (reads), weight 3
- `core::app::overlays::fn → core::base_pick::BasePick` (reads), weight 3
- `core::app::overlays::fn → core::docs::Docs` (reads), weight 3
- `core::app::overlays::fn → core::watch_limit::WatchLimit` (reads), weight 3
- `core::app::questions::fn → core::agent::Agent` (reads), weight 3
- `core::app::read::fn → core::agent::Agent` (reads), weight 3
- `core::app::read::large::fn → core::docs::Docs` (reads), weight 3
- `core::app::selection::fn → core::agent::Agent` (reads), weight 3
- `core::app::selection::fn → core::docs::Docs` (reads), weight 3
- `core::app::side_chat::fn → core::agent::Agent` (reads), weight 3
- `core::app::side_chat::keys::fn → core::agent::Agent` (reads), weight 3
- `core::app::side_info::fn → core::agent::Agent` (reads), weight 3
- `core::app::spec::fn → core::agent::Agent` (reads), weight 3
- `core::app::spec::fn → core::docs::Docs` (reads), weight 3
- `core::app::steps::fn → core::agent::Agent` (reads), weight 3
- `core::app::steps::fn → core::docs::Docs` (reads), weight 3
- `core::app::syntax_question::fn → core::agent::Agent` (reads), weight 3
- `core::app::note_tabs::colors::fn → core::docs::Docs` (reads), weight 3
- `core::app::terminal::fn → core::agent::Agent` (reads), weight 3
- `core::app::terminal::fn → core::docs::Docs` (reads), weight 3
- `core::app::chip_keys::tools::fn → core::agent::Agent` (reads), weight 3
- `core::app::chip_keys::tools::fn → core::docs::Docs` (reads), weight 3
- `core::app::transcript_mouse::fn → core::agent::Agent` (reads), weight 3
- `core::app::tree::fn → core::docs::Docs` (reads), weight 3
- `core::app::version::fn → core::docs::Docs` (reads), weight 3
- `core::app::wake::fn → core::agent::Agent` (reads), weight 3
- `core::app::wake::fn → core::docs::Docs` (reads), weight 3
- `core::app::work::fn → core::docs::Docs` (reads), weight 3
- `core::app::work::meta::fn → core::docs::Docs` (reads), weight 3
- `core::app::work::names::fn → core::agent::Agent` (reads), weight 3
- `core::app::work::recap::fn → core::docs::Docs` (reads), weight 3
- `core::app::work::review::fn → core::agent::Agent` (reads), weight 3
- `core::app::work::review::fn → core::docs::Docs` (reads), weight 3
- `core::app::work::title::fn → core::agent::Agent` (reads), weight 3
- `core::app::work::title::fn → core::docs::Docs` (reads), weight 3
- `core::app::worktree::fn → core::agent::Agent` (reads), weight 3
- `core::app::worktree::fn → core::docs::Docs` (reads), weight 3
- `core::app::write_large::fn → core::docs::Docs` (reads), weight 3
- `core::codenav::CodeNav → core::lsp::Lsp` (reads), weight 3
- `core::codenav::CodeNav → core::nav::View` (reads), weight 3
- `core::docs::cmd::Cmd → core::conflicts::Cmd` (reads), weight 3
- `core::docs::cmd::Cmd → core::library::msg::Cmd` (reads), weight 3
- `core::docs::loads::fn → core::library::Library` (reads), weight 3
- `core::docs::loads::fn → core::writes::Writes` (reads), weight 3
- `core::docs::Docs → core::library::Library` (reads), weight 3
- `core::docs::Docs → core::logs::Kept` (reads), weight 3
- `core::docs::Docs → core::tabs::sessions::Sessions` (reads), weight 3
- `core::docs::Docs → core::work::Work` (reads), weight 3
- `core::docs::Docs → core::writes::Writes` (reads), weight 3
- `core::sound::Sound → core::attention::Attention` (reads), weight 3
- `core::ui::back_button::fn → core::docs::Docs` (reads), weight 3
- `core::ui::base_pick::fn → core::base_pick::BasePick` (reads), weight 3
- `core::ui::caret::fn → core::docs::Docs` (reads), weight 3
- `core::ui::chat::fn → core::agent::Agent` (reads), weight 3
- `core::ui::chat_input::fn → core::docs::Docs` (reads), weight 3
- `core::ui::chat_plan::fn → core::agent::Agent` (reads), weight 3
- `core::ui::code_hover::fn → core::docs::Docs` (reads), weight 3
- `core::ui::conflict::fn → core::docs::Docs` (reads), weight 3
- `core::ui::delta_pane::fn → core::docs::Docs` (reads), weight 3
- `core::ui::find::fn → core::docs::Docs` (reads), weight 3
- `core::ui::find_query::fn → core::docs::Docs` (reads), weight 3
- `core::ui::find_symbols::fn → core::docs::Docs` (reads), weight 3
- `core::ui::float::fn → core::docs::Docs` (reads), weight 3
- `core::ui::layers::fn → core::docs::Docs` (reads), weight 3
- `core::ui::layout::fn → core::agent::Agent` (reads), weight 3
- `core::ui::layout::fn → core::docs::Docs` (reads), weight 3
- `core::ui::fn → core::docs::Docs` (reads), weight 3
- `core::ui::fn → core::pointer::Shown` (reads), weight 3
- `core::ui::overlays::fn → core::docs::Docs` (reads), weight 3
- `core::ui::read::fn → core::docs::Docs` (reads), weight 3
- `core::ui::read_large::fn → core::docs::Docs` (reads), weight 3
- `core::ui::read_plan::fn → core::docs::Docs` (reads), weight 3
- `core::ui::rekey::fn → core::rekey::view::Shown` (reads), weight 3
- `core::ui::review::fn → core::agent::Agent` (reads), weight 3
- `core::ui::screen::fn → core::agent::Agent` (reads), weight 3
- `core::ui::screen::fn → core::docs::Docs` (reads), weight 3
- `core::ui::side_tabs::fn → core::agent::Agent` (reads), weight 3
- `core::ui::status::fn → core::agent::Agent` (reads), weight 3
- `core::ui::status::fn → core::docs::Docs` (reads), weight 3
- `core::ui::status::fn → core::pointer::Shown` (reads), weight 3
- `core::ui::status::fn → core::rekey::view::Shown` (reads), weight 3
- `core::ui::thread::fn → core::agent::Agent` (reads), weight 3
- `core::ui::tree::fn → core::docs::Docs` (reads), weight 3
- `core::ui::tree_strip::fn → core::docs::Docs` (reads), weight 3
- `core::ui::write::fn → core::agent::Agent` (reads), weight 3
- `core::ui::write::fn → core::docs::Docs` (reads), weight 3
- `core::ui::write::write_shown::fn → core::docs::Docs` (reads), weight 3
- `core::agent::out::Out → core::app::chat_view::msg::Out` (has), weight 2
- `core::agent::view::fn → core::app::chat_view::ChatView` (uses), weight 2
- `core::agent::view::fn → core::app::chat_view::msg::Msg` (uses), weight 2
- `core::agent::view::fn → core::app::chat_view::msg::Out` (uses), weight 2
- `core::agent::view::fn → core::transcript::fn` (uses), weight 2
- `core::agent::Agent → core::app::chat_view::ChatView` (has, uses), weight 2
- `core::agent::Agent → core::board_link::fn` (uses), weight 2
- `core::agent::Agent → core::board_link::BoardWatch` (uses), weight 2
- `core::agent::Agent → core::hold::fn` (uses), weight 2
- `core::agent::Agent → core::images::fn` (uses), weight 2
- `core::agent::Agent → core::side_chats::names::fn` (uses), weight 2
- `core::agent::Agent → core::side_chats::fn` (uses), weight 2
- `core::agent::Agent → core::terms_io::fn` (uses), weight 2
- `core::agent::Agent → core::transcript::thread::fn` (uses), weight 2
- `core::agent::Agent → core::transcript::fn` (uses), weight 2
- `core::agent::Msg → core::app::chat_view::msg::Msg` (has), weight 2
- `core::agent::fn → core::transcript::thread::fn` (uses), weight 2
- `core::app::events::fn → core::agent::fn` (uses), weight 2
- `core::app::input::fn → core::key_seq::Seq` (uses), weight 2
- `core::app::new::fn → core::agent::start::Start` (uses), weight 2
- `core::app::sub::Sub → core::codenav::outs::Sub` (has), weight 2
- `core::codenav::outs::Sub → core::lsp::Wanted` (has), weight 2
- `core::codenav::CodeNav → core::lsp::State` (uses), weight 2
- `core::docs::cmd::Cmd → core::app::task::Task` (uses), weight 2
- `core::docs::library_feed::fn → core::library::msg::News` (uses), weight 2
- `core::docs::loads::fn → core::app::task::Task` (uses), weight 2
- `core::docs::loads::fn → core::editor::step::fn` (uses), weight 2
- `core::docs::msg::Msg → core::editor::read::Msg` (has), weight 2
- `core::docs::msg::News → core::library::msg::News` (has, uses), weight 2
- `core::docs::out::Out → core::app::cmd::Cmd` (has), weight 2
- `core::docs::out::Out → core::app::task::Task` (has, uses), weight 2
- `core::docs::Docs → core::app::cmd::Cmd` (uses), weight 2
- `core::docs::Docs → core::conflicts::view::View` (uses), weight 2
- `core::docs::Docs → core::editor::read::fn` (uses), weight 2
- `core::docs::Docs → core::editor::step::fn` (uses), weight 2
- `core::docs::Docs → core::find::view::View` (uses), weight 2
- `core::docs::Docs → core::library::msg::News` (uses), weight 2
- `core::docs::Docs → core::library::view::View` (uses), weight 2
- `core::docs::Docs → core::tree::view::View` (uses), weight 2
- `core::docs::Docs → core::work::view::View` (uses), weight 2
- `core::ui::base_pick::fn → core::base_pick::window::Stage` (uses), weight 2
- `core::ui::base_pick::fn → core::base_pick::window::Window` (uses), weight 2
- `core::ui::rekey::fn → core::rekey::view::Look` (uses), weight 2
- `core::ui::tips::fn → core::tips::fn` (uses), weight 2

### `graph_split_structs`

- `agent::acp::Shared` (LCOM4 2: {agent_commands, emit, emit_commands, end_turn, forget, intercept, options, ready, settings_of} {key_of})
- `atomic::in_place::Locked` (LCOM4 2: {back_up, backup_there, choose_backup, choose_backup_with, choose_file, choose_file_with, drop_backup, half_written, keep_beside, keep_beside_with, name_backup, read, shown, versions, write, write_with} {drop})
- `bin::zendo-mock-lsp::script::Script` (LCOM4 2: {capabilities} {result})
- `board::journal::Journal` (LCOM4 2: {alive, append, append_lines, beat, beat_path, beats, claim, compact, compact_locked, dir, land, last_beat, lock, now, path, read, read_from, read_since, stamp, state, transact, transact_lines, unbeat, write_locked} {with_limit})
- `core::app::commands::Commands` (LCOM4 3: {copy} {into_vec} {push})
- `core::app::shown::Shown` (LCOM4 6: {after_row, around, asks, block_at, blocks_in, clock, is_empty, item_rows, last_text, len, new_below, of, part_at, place_of, row_of, rows_of, source_at, step_at, text, texts, window, with_laid} {drawn} {keyed} {laying} {lit} {named})
- `core::app::chat_view::transcript::Transcript` (LCOM4 2: {block, cursor, drag_to, enter_at, focus, go_to_end, go_to_last_text, key, marked, move_col, move_rows, move_word, on, place, places, put, row_text, selecting, selection, set_free, show_rows, soft_stop, space, table, text, unselect} {step_at})
- `core::base_pick::window::Window` (LCOM4 3: {check, dir, fetch, stage, waits} {chosen, complete, field, loading, rows, selected, step, typed} {note})
- `core::docs::moves::Moves` (LCOM4 2: {answered, any, asked, from, goes_to, goes_under, held_after, held_over, held_writes, hold, last_name, now, rebase, release, sent_source, source_of, to, writes_after, writes_back} {tree_move, tree_under})
- `core::editor::geometry::Document` (LCOM4 4: {annotate, comment, generation, geometries, geometry, head, head_rows, kept, key, live, live_renders, reannotated, relive, renders, reserve, with_live} {body} {path} {version})
- `core::editor::writer::Writer` (LCOM4 3: {active, active_mut, annotated, annotations_asked, annotations_moved, ask_annotations, change_document, commented, document, drop_document, editor_mut, end_asks, external, float, float_failed, float_open, float_opened, geometries, held, held_hash, held_text, held_version, hold, holding, keep_saved, live_document, live_renders, moved, not_saved, not_written, on_screen, open_float, place_float, read_last_row, reader_mut, rebase, renders, saved, set_asks_external, set_mode, start_held, start_new, start_on, take, take_blocks, take_float, touch, unsaved_of, write_document, written_docs, written_mut} {asks_external, edit_anchor, edit_cursor, edit_dirty, edit_line, edit_lines, edit_selected_text, edit_selection, edit_text, edit_version, edit_want_x, editor, file, float_number, idle, last_edit, mode, path, read_cursor, read_place, read_scroll, read_selection, read_selects, reader, saved_at, seen, undoes_external, view, writing} {end_say, say, say_key, start_say})
- `core::find::symbols::Symbols` (LCOM4 2: {deps, from, rows, title, update, waits} {session})
- `core::hold::Hold` (LCOM4 3: {n} {pressed} {stopped})
- `core::large::draft::Base` (LCOM4 3: {block} {stamp} {sums})
- `core::large::view::View` (LCOM4 3: {doc} {follow, forget, lines, missed, moved, row, top, wheel} {path})
- `core::library::disk::Watch` (LCOM4 2: {again, take_again} {busy, seen})
- `core::rekey::KeyFloat` (LCOM4 7: {choice} {first} {from_model} {message} {opened} {suggestions} {target})
- `core::shared::agent_env::AgentEnv` (LCOM4 2: {agents_error, sources} {shell_vars})
- `core::shared::find_rules::FindRules` (LCOM4 3: {excluded, included, verdicts} {order} {page, rank_by_path, rank_by_text})
- `core::shared::items::Items` (LCOM4 2: {append, at, change, change_last, change_sized, changed, changed_since, changes_since, command_before, fronts, get, index, insert, is_empty, iter, iter_from, last, last_change, last_question, last_user, len, name_from, new_conversation, open_tools, place, push, running_run, shared, stamp, stamps, to_vec, told, tool} {number})
- `core::shared::state::State` (LCOM4 3: {file} {forget_note, move_note, session, set_session, take_session} {text})
- `core::shared::tree::listing::Node` (LCOM4 2: {at} {flatten, rows})
- `core::shared::At` (LCOM4 2: {since} {today})
- `core::side_chats::Side` (LCOM4 4: {fork, label, name, name_by} {input} {key} {waits})
- `core::terms_io::terminals::Terminals` (LCOM4 3: {alternate, answered, app_cursor, arrows, busy, close_ended, count, draw, env, failed, finished, fit, forget_ask, fork_slot, free_terminal, fresh_for_quit, full_screen, in_pane, key, leave, messages, mouse, new_terminal, news, next_terminal, open, open_shell, pane_slot, paste, pending, pid, put, put_command, put_into, quit_again, quit_waits, resize, resize_pane, result, result_text, results, running, running_fork, screens, scroll, shell_env, show_full, shown, slot, slot_of_fork, started, state, step_full, step_in_chat, stop_all, text, tick, touch, with_screen, write, zendo_id} {born} {with_programs})
- `core::tips::Tips` (LCOM4 4: {config, off, open, update} {picked} {status, tip} {with_config})
- `core::transcript::laid::memory::Memory` (LCOM4 2: {emptied} {gone})
- `core::transcript::thread::Thread` (LCOM4 2: {after_new, primed_for_next, question_waits, sent_lately, sent_lately_for_next, waiting} {asking, fit, follow, laid, push, settle})
- `core::transcript::threads::Threads` (LCOM4 2: {any_busy, busy, cycle, entry, follow, get, get_mut, index, keys, remove, rename, values, values_mut} {number})
- `core::ui::frame::Frame` (LCOM4 3: {buttons, chips, clear_buttons, clear_pane_buttons, clear_places, cover, hits, questions} {decor} {now})
- `core::ui::screen::ScreenLayout` (LCOM4 2: {editor_area, main, note_area, pane, panes, rows, terminal_size} {layer})
- `core::ui::write::write_shown::WriteRows` (LCOM4 3: {cursor_span} {line_row} {row})
- `lsp::programs::System` (LCOM4 2: {check} {install})
- `runtime::find::worker::Worker` (LCOM4 3: {close, more, search, stop, walk} {halt} {poll, wait})
- `runtime::frames::Slot` (LCOM4 2: {close, lock, put, put_bytes, take} {write})
- `runtime::frames::Bytes` (LCOM4 2: {flush} {write})
- `runtime::music::Control` (LCOM4 3: {chimes} {failed, open, report} {playing})
- `runtime::music::synth::dsp::Env` (LCOM4 2: {active, busy, tick} {hit, start})
- `runtime::terminal::frame::Writes` (LCOM4 2: {built, wrote} {drawn})
- `runtime::tree_walk::Walk` (LCOM4 2: {again, all, builder, folder, keeps, walk} {dirs})
- `runtime::tty::Tty` (LCOM4 2: {flush} {write})
- `session::pty::Cli` (LCOM4 5: {busy_now, drop, foreground, master_file, pid, printed, resize, scroll, stop, with_recorder, with_screen, write} {id} {last_output} {want_ready} {watch})
- `setup::config::UserConfig` (LCOM4 8: {copy} {edited, save_changes} {hint_model} {keymap, keymap_file, keymap_file_in, keymap_in, keymap_path} {name_model} {notes_repo, notes_repo_mut} {save_to} {stats})
- `setup::config::read::Reader` (LCOM4 2: {add_to_row, block, block_key, problem, settings, take, torn} {lines_of_settings})
- `setup::doctor::lsp_place::Place` (LCOM4 2: {detected} {show})
- `setup::sync::syncer::Worker` (LCOM4 2: {last, set, state, step, who} {with_locks})
- `tea_demo::core::app::save::Save` (LCOM4 2: {conflict} {failed, written})
- `tea_demo::core::board::tile::Tile` (LCOM4 2: {area, hue, update} {id})
- `telemetry::Telemetry` (LCOM4 3: {dir} {due, finish, finish_until, measure, record, send, tick, waiting} {every})
- `text::highlight::Carry` (LCOM4 2: {generation, line, run} {pieces, pieces_with})
- `text::ink::Ink` (LCOM4 2: {bg, bold, crossed, fg, italic, on_page, style, underlined} {chip})
- `text::ink::Row` (LCOM4 2: {filled, insert, lead, line, on_page, pieces, width, with_clock, with_kinds} {with_places})
- `text::loglets::Loglets` (LCOM4 2: {fmt, get, into_docs, is_empty, len} {text})
- `text::markdown::kept::Kept` (LCOM4 2: {anchor_rows, annotate, annotation_at, annotations, apply, begin, block, block_count, block_of_line, block_of_word, block_rows, blocks_in, by_block, changed, code_part_end, code_rows, code_rows_in, code_runs, comment, comment_head, comments, count_parts, count_tail, counted, counts_changed, current_in, edges_same, edits, extend, fence_end, fences_from, finish, first_block, front_end, front_lines, is_code, keep_tail, kept_from, kept_tail, limit_now, line_count, line_run, lit_before, lit_block, live, next_changed, note_rows_in, note_tags, noted, notes_at, notes_of, now, open, own_changed, part, place_of_row, prefix, push_raw, put, put_spare, refence, rehash, rekey, rekeyed, remade, remade_now, remade_since, render, render_lit, render_stale, renders, reserve, restack, restate, resume, rewrap, row_of_line, row_of_place, rows, rows_in, run_hashes, run_of, run_text, share_owned, shift_docs, shift_notes, shifts, show_annotations, show_comments, shows_comment, skim_above, skim_before, skim_part, skim_rest, skim_to, skimmed, skims, source, spare_until, spared, stale, start_of, starts, state_at, stop_at_limit, stop_same, sums, tags, tags_from, tags_moved, text, text_rows, text_rows_in, totals, touch, unrender, update, update_lines, view, walk, walk_change, walk_from, widened, width, window, window_at, words, wrap, wrapped_in} {id, named})
- `text::markdown::split::Parse` (LCOM4 3: {after_code, is_doc} {is_code} {light})
- `text::shared::Shared` (LCOM4 6: {and_new_line, capacity, deref, lines, place, reuse, start, trim_new_lines} {as_ref} {as_str} {eq} {fmt} {serialize})

### `graph_foreign_reads`

- `agent::api::cli::fn → core::shared::agent::api::Api` (reads), weight 12
- `agent::api::fn → core::shared::agent::api::Api` (reads), weight 12
- `board::tools::fn → core::shared::board::events::Msg` (reads), weight 12
- `board::tools::fn → core::shared::board::state::State` (reads), weight 12
- `board::tools_posts::fn → core::shared::board::events::Post` (reads), weight 12
- `board::tools_posts::fn → core::shared::board::state_posts::PostState` (reads), weight 12
- `board::tools_posts::fn → core::shared::board::state_posts::Lease` (reads), weight 12
- `board::watch::Watch → core::shared::board::state::State` (reads), weight 12
- `core::app::after::fn → keys::Keymap` (reads), weight 12
- `core::app::at_keys::fn → keys::Keymap` (reads), weight 12
- `core::app::base_pick::fn → keys::Keymap` (reads), weight 12
- `core::app::chat::fn → keys::Keymap` (reads), weight 12
- `core::app::chat_keys::fn → keys::Keymap` (reads), weight 12
- `core::app::chat::prompt::fn → text::editor::Editor` (reads), weight 12
- `core::app::chip_keys::fn → keys::Keymap` (reads), weight 12
- `core::app::cli::fn → keys::Keymap` (reads), weight 12
- `core::app::code_nav::hover::fn → text::editor::Editor` (reads), weight 12
- `core::app::code_nav::hover::lay::fn → text::markdown::Rendered` (reads), weight 12
- `core::app::code_nav::fn → keys::Keymap` (reads), weight 12
- `core::app::cli::codex_keys::fn → keys::Keymap` (reads), weight 12
- `core::app::conflict::fn → keys::Keymap` (reads), weight 12
- `core::app::count::fn → responsiveness::Responsiveness` (reads), weight 12
- `core::app::date_keys::fn → keys::Keymap` (reads), weight 12
- `core::app::delta::fn → text::editor::Editor` (reads), weight 12
- `core::app::field_keys::fn → keys::Keymap` (reads), weight 12
- `core::app::files_apply::fn → keys::Keymap` (reads), weight 12
- `core::app::find::fn → keys::Keymap` (reads), weight 12
- `core::app::fit::model::fn → text::editor::Editor` (reads), weight 12
- `core::app::float::fn → keys::Keymap` (reads), weight 12
- `core::app::hold::fn → keys::Keymap` (reads), weight 12
- `core::app::input::fn → keys::Keymap` (reads), weight 12
- `core::app::modes::fn → keys::Keymap` (reads), weight 12
- `core::app::input::overlay_keys::fn → keys::Keymap` (reads), weight 12
- `core::app::questions::fn → keys::Keymap` (reads), weight 12
- `core::app::selection::fn → text::select::Selection` (reads), weight 12
- `core::app::selection::copy::fn → keys::Keymap` (reads), weight 12
- `core::app::shown::Shown → text::markdown::Rendered` (reads), weight 12
- `core::app::sound::fn → keys::Keymap` (reads), weight 12
- `core::app::spec::fn → keys::Keymap` (reads), weight 12
- `core::app::step::fn → keys::Keymap` (reads), weight 12
- `core::app::syntax_question::fn → keys::Keymap` (reads), weight 12
- `core::app::terminal::fn → keys::Keymap` (reads), weight 12
- `core::app::tips::fn → keys::Keymap` (reads), weight 12
- `core::app::chat_view::transcript::Transcript → text::softstop::SoftStop` (reads), weight 12
- `core::app::tree::fn → keys::Keymap` (reads), weight 12
- `core::app::undo::fn → keys::Keymap` (reads), weight 12
- `core::app::version::fn → keys::Keymap` (reads), weight 12
- `core::app::watch_limit::fn → keys::Keymap` (reads), weight 12
- `core::app::work::fn → text::editor::Editor` (reads), weight 12
- `core::app::work::review::fn → keys::Keymap` (reads), weight 12
- `core::app::worktree::fn → keys::Keymap` (reads), weight 12
- `core::app::write::fn → keys::Keymap` (reads), weight 12
- `core::base_pick::fn → text::field::Field` (reads), weight 12
- `core::base_pick::window::Window → text::field::Field` (reads), weight 12
- `core::chat_input::composer::Composer → text::editor::Editor` (reads), weight 12
- `core::editor::edits::fn → text::editor::Editor` (reads), weight 12
- `core::editor::geometry::Document → text::editor::Editor` (reads), weight 12
- `core::editor::geometry::Document → text::markdown::kept::Kept` (reads), weight 12
- `core::editor::geometry::Document → text::markdown::kept::sums::Remade` (reads), weight 12
- `core::editor::geometry::make::fn → text::markdown::kept::sums::Remade` (reads), weight 12
- `core::editor::reader::Reader → text::softstop::SoftStop` (reads), weight 12
- `core::editor::step::fn → text::editor::Editor` (reads), weight 12
- `core::editor::writer::Writer → text::editor::Editor` (reads), weight 12
- `core::find::Find → text::code_kinds::CodeKinds` (reads), weight 12
- `core::find::Find → text::field::Field` (reads), weight 12
- `core::large::answer::fn → text::windows::Read` (reads), weight 12
- `core::large::draft::Written → text::windows::index::LineIndex` (reads), weight 12
- `core::large::draft::Draft → text::windows::edits::Edits` (reads), weight 12
- `core::large::draft::Draft → text::windows::index::LineIndex` (reads), weight 12
- `core::large::owner::Large → text::windows::Shape` (reads), weight 12
- `core::large::owner::Large → text::windows::Read` (reads), weight 12
- `core::large::owner::Large → text::windows::Windows` (reads), weight 12
- `core::large::write::Writing → text::windows::edits::Edits` (reads), weight 12
- `core::library::prompt::FilePrompt → text::field::Field` (reads), weight 12
- `core::library::Library → text::field::Field` (reads), weight 12
- `core::link_open::LinkAsk → text::link_ref::Found` (reads), weight 12
- `core::pointer::Gesture → text::select::Selection` (reads), weight 12
- `core::rekey::hints::fn → keys::pane::Pane` (reads), weight 12
- `core::rekey::hints::fn → keys::seq::KeySeq` (reads), weight 12
- `core::rekey::view::fn → keys::pane::Pane` (reads), weight 12
- `core::rekey::view::fn → keys::seq::KeySeq` (reads), weight 12
- `core::rekey::Rekey → keys::Keymap` (reads), weight 12
- `core::shared::base_hash::BaseHash → text::shared::Shared` (reads), weight 12
- `core::shared::note::Note → text::shared::Shared` (reads), weight 12
- `core::shared::own_text::OwnText → text::loglets::Loglets` (reads), weight 12
- `core::transcript::lay::fn → text::ink::Row` (reads), weight 12
- `core::transcript::lay::fn → text::markdown::Rendered` (reads), weight 12
- `core::transcript::lay::ItemInks → text::decor::chat::Code` (reads), weight 12
- `core::transcript::lay::after::fn → text::ink::Row` (reads), weight 12
- `core::ui::base_pick::fn → text::field::Field` (reads), weight 12
- `core::ui::chat::fn → keys::Keymap` (reads), weight 12
- `core::ui::cli::fn → keys::Keymap` (reads), weight 12
- `core::ui::codex_trust::fn → keys::Keymap` (reads), weight 12
- `core::ui::delta_pane::fn → keys::Keymap` (reads), weight 12
- `core::ui::delta_pane::fn → text::decor::Decor` (reads), weight 12
- `core::ui::find::fn → keys::Keymap` (reads), weight 12
- `core::ui::find::fn → text::field::Field` (reads), weight 12
- `core::ui::find_query::fn → keys::Keymap` (reads), weight 12
- `core::ui::find_query::fn → text::field::Field` (reads), weight 12
- `core::ui::find_symbols::fn → text::field::Field` (reads), weight 12
- `core::ui::float::fn → keys::Keymap` (reads), weight 12
- `core::ui::layout::fn → text::editor::Editor` (reads), weight 12
- `core::ui::overlay_keys::fn → keys::Keymap` (reads), weight 12
- `core::ui::paint::fn → keys::Keymap` (reads), weight 12
- `core::ui::read_hints::fn → keys::Keymap` (reads), weight 12
- `core::ui::read_window::fn → text::decor::Decor` (reads), weight 12
- `core::ui::read_window::fn → text::markdown::kept::Kept` (reads), weight 12
- `core::ui::read_window::fn → text::markdown::kept::view::BlockView` (reads), weight 12
- `core::ui::rekey::fn → keys::Keymap` (reads), weight 12
- `core::ui::status_keys::fn → keys::Keymap` (reads), weight 12
- `core::ui::tree::fn → keys::Keymap` (reads), weight 12
- `core::ui::watch_limit::fn → keys::Keymap` (reads), weight 12
- `core::ui::write::fn → text::editor::Editor` (reads), weight 12
- `core::ui::write::write_shown::fn → text::editor::Editor` (reads), weight 12
- `core::ui::write::write_window::fn → text::decor::Decor` (reads), weight 12
- `core::ui::write::write_window::fn → text::ink::Row` (reads), weight 12
- `core::ui::write::write_window::fn → text::markdown::kept::Kept` (reads), weight 12
- `core::ui::write::write_window::fn → text::markdown::kept::live::Live` (reads), weight 12
- `core::ui::write::write_window::fn → text::markdown::kept::view::BlockView` (reads), weight 12
- `core::ui::write::write_window::fn → text::markdown::Rendered` (reads), weight 12
- `core::ui::write::write_window::Part → text::markdown::kept::live::Live` (reads), weight 12
- `core::ui::write::write_window::Part → text::markdown::kept::view::BlockView` (reads), weight 12
- `core::work::Work → text::decor::delta::DiffAsk` (reads), weight 12
- `core::work::Work → text::markdown::Rendered` (reads), weight 12
- `docs::structure::check::fn → core::shared::structure::Structure` (reads), weight 12
- `docs::tree::fn → core::shared::tree::scan::Scan` (reads), weight 12
- `lsp::detect::fn → core::shared::lsp::entry::Language` (reads), weight 12
- `lsp::session::fn → core::shared::lsp::client::Limits` (reads), weight 12
- `lsp::tokens::fn → core::shared::lsp::values::Token` (reads), weight 12
- `main::fn → core::app::app_config::Config` (reads), weight 12
- `main::run::fn → core::shared::agent_env::AgentEnv` (reads), weight 12
- `main::run::fn → setup::config::layers::Layered` (reads), weight 12
- `main::run::fn → setup::config::UserConfig` (reads), weight 12
- `runtime::disk_look::fn → core::shared::disk::Look` (reads), weight 12
- `runtime::driver::Driver → core::app::app_config::Config` (reads), weight 12
- `runtime::driver::Driver → core::leaving::Leaving` (reads), weight 12
- `runtime::driver::Driver → core::shared::agent_env::AgentEnv` (reads), weight 12
- `runtime::driver::Driver → core::shared::At` (reads), weight 12
- `runtime::driver::Driver → setup::config::layers::Layered` (reads), weight 12
- `runtime::driver::Driver → setup::config::UserConfig` (reads), weight 12
- `runtime::driver::Driver → telemetry::Telemetry` (reads), weight 12
- `runtime::exit_words::fn → core::docs::Docs` (reads), weight 12
- `runtime::exit_words::fn → core::writes::view::View` (reads), weight 12
- `runtime::exit_words::fn → core::writes::Writes` (reads), weight 12
- `runtime::find::file::fn → core::shared::find_grep::Hit` (reads), weight 12
- `runtime::find::fn → text::code_kinds::CodeKinds` (reads), weight 12
- `runtime::find::pages::Look → core::shared::find_grep::Ask` (reads), weight 12
- `runtime::find::worker::fn → setup::config::layers::Layered` (reads), weight 12
- `runtime::find::worker::fn → setup::config::UserConfig` (reads), weight 12
- `runtime::find::worker::State → text::code_kinds::CodeKinds` (reads), weight 12
- `runtime::large_save::fn → core::large::draft::Base` (reads), weight 12
- `runtime::large_save::fn → core::large::Stamp` (reads), weight 12
- `runtime::large_save::fn → text::windows::edits::Edits` (reads), weight 12
- `runtime::link_resolve::fn → docs::link_find::Bases` (reads), weight 12
- `runtime::lsp_servers::Servers → core::lsp::Key` (reads), weight 12
- `runtime::lsp_servers::Servers → core::lsp::Run` (reads), weight 12
- `runtime::lsp_servers::Servers → core::lsp::Wanted` (reads), weight 12
- `runtime::perform::fn → core::chat_input::cmd::News` (reads), weight 12
- `runtime::perform::fn → core::jobs::Msg` (reads), weight 12
- `runtime::perform::fn → core::shared::own_text::OwnText` (reads), weight 12
- `runtime::perform::fn → core::side_chats::forks::Told` (reads), weight 12
- `runtime::perform_backup::fn → core::conflicts::Version` (reads), weight 12
- `runtime::perform_backup::fn → core::conflicts::Versions` (reads), weight 12
- `runtime::perform_docs::fn → core::conflicts::News` (reads), weight 12
- `runtime::perform_docs::fn → core::editor::News` (reads), weight 12
- `runtime::perform_docs::fn → core::large::News` (reads), weight 12
- `runtime::perform_docs::fn → core::library::msg::News` (reads), weight 12
- `runtime::perform_docs::fn → core::tabs::News` (reads), weight 12
- `runtime::perform_docs::fn → core::tree::News` (reads), weight 12
- `runtime::perform_docs::fn → core::work::msg::News` (reads), weight 12
- `runtime::perform_files::fn → core::shared::tree::base::AtBase` (reads), weight 12
- `runtime::perform_files::fn → text::shared::Shared` (reads), weight 12
- `runtime::perform_forks::fn → core::side_chats::forks::ForkEdit` (reads), weight 12
- `runtime::perform_link::fn → core::link_open::LinkAsk` (reads), weight 12
- `runtime::perform_link::fn → core::link_open::CodeLine` (reads), weight 12
- `runtime::perform_settings::fn → core::link::cmd::Find` (reads), weight 12
- `runtime::perform_settings::fn → core::rekey::KeyTarget` (reads), weight 12
- `runtime::perform_settings::fn → core::shared::agent_env::Sources` (reads), weight 12
- `runtime::perform_settings::fn → keys::pane::Pane` (reads), weight 12
- `runtime::perform_settings::fn → setup::config::layers::Layered` (reads), weight 12
- `runtime::perform_settings::fn → setup::config::UserConfig` (reads), weight 12
- `runtime::perform_view::fn → docs::delta::Delta` (reads), weight 12
- `runtime::perform_view::fn → text::decor::delta::DiffAsk` (reads), weight 12
- `runtime::perform_view::fn → text::decor::delta::DeltaText` (reads), weight 12
- `runtime::pointer::fn → text::select::Selection` (reads), weight 12
- `runtime::range_read::fn → core::large::Stamp` (reads), weight 12
- `runtime::range_read::fn → core::large::Check` (reads), weight 12
- `runtime::range_read::fn → text::windows::Read` (reads), weight 12
- `runtime::range_scan::fn → core::large::Stamp` (reads), weight 12
- `runtime::range_scan::fn → core::large::Scan` (reads), weight 12
- `runtime::range_scan::fn → text::windows::index::LineIndex` (reads), weight 12
- `runtime::range_scan::Going → text::windows::index::LineIndex` (reads), weight 12
- `runtime::services::Services → session::Sessions` (reads), weight 12
- `runtime::services::Services → telemetry::Telemetry` (reads), weight 12
- `runtime::sources::Sources → core::board_link::BoardWatch` (reads), weight 12
- `runtime::sources::Sources → core::shared::disk::Look` (reads), weight 12
- `runtime::sources::Sources → core::shared::tree::scan::Scan` (reads), weight 12
- `runtime::sources_polled::BoardEye → core::board_link::BoardWatch` (reads), weight 12
- `runtime::syntax_load::fn → text::syntaxes::Engine` (reads), weight 12
- `runtime::syntax_load::Loader → text::syntaxes::Syntaxes` (reads), weight 12
- `runtime::tab_whose::fn → core::tabs::whose::Files` (reads), weight 12
- `runtime::terminal::caret::fn → core::ui::caret::Caret` (reads), weight 12
- `runtime::tree_git::fn → core::shared::tree::scan::Scan` (reads), weight 12
- `runtime::tree_git::fn → core::shared::tree::scan::Scanned` (reads), weight 12
- `runtime::tree_git_read::fn → core::shared::tree::base::BaseSaid` (reads), weight 12
- `runtime::tree_git_read::fn → core::shared::tree::base::AtBase` (reads), weight 12
- `runtime::tree_walk::Walk → core::shared::tree::scan::Scan` (reads), weight 12
- `runtime::tree_watch::fn → core::shared::tree::scan::Scan` (reads), weight 12
- `runtime::tree_watch::Known → core::shared::tree::scan::Scan` (reads), weight 12
- `runtime::writer::fn → core::conflicts::Cmd` (reads), weight 12
- `setup::config::consent_ask::fn → core::shared::agent_env::RepoFile` (reads), weight 12
- `setup::config::file_choice::fn → core::shared::agent_env::Sources` (reads), weight 12
- `setup::config::layers::fn → core::shared::agent_env::Sources` (reads), weight 12
- `setup::config::lsp_choice::fn → core::shared::lsp::choice::Listed` (reads), weight 12
- `setup::config::lsp_choice::fn → core::shared::lsp::entry::Entry` (reads), weight 12
- `setup::config::lsp_write::fn → core::shared::lsp::entry::Entry` (reads), weight 12
- `setup::config::notes::Notes → core::shared::notes_repo::NotesRepo` (reads), weight 12
- `setup::config::profile::fn → core::shared::profile::Profile` (reads), weight 12
- `setup::config::repo_file::fn → core::shared::agent_env::RepoFile` (reads), weight 12
- `setup::config::trust::fn → core::shared::agent_env::AgentEnv` (reads), weight 12
- `setup::config::trust::fn → core::shared::agent_env::Sources` (reads), weight 12
- `setup::doctor::agent_checks::fn → core::shared::agent_env::AgentEnv` (reads), weight 12
- `setup::doctor::checks::fn → core::shared::agent_env::AgentEnv` (reads), weight 12
- `setup::doctor::claude_task::fn → core::shared::agent_env::AgentEnv` (reads), weight 12
- `setup::doctor::fix::fn → core::shared::structure::Structure` (reads), weight 12
- `setup::doctor::fix::fn → docs::structure::check::Report` (reads), weight 12
- `setup::doctor::lsp::fn → core::shared::lsp::entry::Language` (reads), weight 12
- `setup::doctor::lsp_place::Place → core::shared::agent_env::AgentEnv` (reads), weight 12
- `setup::doctor::fn → core::shared::agent_env::AgentEnv` (reads), weight 12
- `setup::doctor::off::fn → core::shared::agent_env::AgentEnv` (reads), weight 12
- `setup::doctor::project::fn → core::shared::agent_env::AgentEnv` (reads), weight 12
- `setup::doctor::setup::fn → core::shared::agent_env::AgentEnv` (reads), weight 12
- `telemetry::fn → core::shared::telemetry::Event` (reads), weight 12
- `text::highlight::Kind → core::ui::theme::Theme` (reads), weight 12
- `text::ink::Hue → core::ui::theme::Theme` (reads), weight 12
- `core::app::after::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::app::after::fn → core::editor::writer::Writer` (reads), weight 9
- `core::app::after::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::app::attention::fn → core::side_chats::SideChats` (reads), weight 9
- `core::app::background::fn → core::transcript::thread::Thread` (reads), weight 9
- `core::app::background::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::app::board::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::app::board_deliver::fn → core::library::view::View` (reads), weight 9
- `core::app::board_deliver::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::app::branch::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::app::branch::fn → core::editor::writer::Writer` (reads), weight 9
- `core::app::branch::fn → core::library::view::View` (reads), weight 9
- `core::app::branch::fn → core::tree::view::View` (reads), weight 9
- `core::app::chat::fn → core::library::view::View` (reads), weight 9
- `core::app::chat::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::app::chat_keys::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::app::chat::prompt::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::app::chat::prompt::fn → core::editor::writer::Writer` (reads), weight 9
- `core::app::chat::prompt::fn → core::library::view::View` (reads), weight 9
- `core::app::chat::prompt::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::app::chat_view::ChatView → core::transcript::threads::Threads` (reads), weight 9
- `core::app::chat_view::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::app::cli::fn → core::library::view::View` (reads), weight 9
- `core::app::cli::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::app::cli::fn → core::writes::Writes` (reads), weight 9
- `core::app::code_nav::comments::fn → core::editor::geometry::Geometry` (reads), weight 9
- `core::app::code_nav::comments::fn → core::editor::geometry::column::Column` (reads), weight 9
- `core::app::code_nav::comments::fn → core::editor::writer::Writer` (reads), weight 9
- `core::app::code_nav::comments::fn → core::library::view::View` (reads), weight 9
- `core::app::code_nav::hover::fn → core::editor::geometry::Geometry` (reads), weight 9
- `core::app::code_nav::hover::fn → core::editor::geometry::column::Column` (reads), weight 9
- `core::app::code_nav::hover::fn → core::editor::writer::Writer` (reads), weight 9
- `core::app::code_nav::hover::fn → core::library::view::View` (reads), weight 9
- `core::app::code_nav::fn → core::editor::geometry::Geometry` (reads), weight 9
- `core::app::code_nav::fn → core::editor::geometry::column::Column` (reads), weight 9
- `core::app::code_nav::fn → core::library::view::View` (reads), weight 9
- `core::app::code_nav::occurrences::fn → core::editor::geometry::Geometry` (reads), weight 9
- `core::app::code_nav::occurrences::fn → core::library::view::View` (reads), weight 9
- `core::app::code_nav::search::fn → core::find::view::View` (reads), weight 9
- `core::app::code_nav::search::fn → core::library::view::View` (reads), weight 9
- `core::app::conflict::fn → core::conflicts::view::View` (reads), weight 9
- `core::app::conflict::fn → core::writes::view::View` (reads), weight 9
- `core::app::conflict::fn → core::writes::Writes` (reads), weight 9
- `core::app::count::fn → core::find::view::View` (reads), weight 9
- `core::app::count::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::app::cursor_map::fn → core::editor::geometry::Geometry` (reads), weight 9
- `core::app::decor_ask::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::app::decor_ask::fn → core::editor::reader::Reader` (reads), weight 9
- `core::app::decor_ask::fn → core::editor::writer::Writer` (reads), weight 9
- `core::app::decor_ask::fn → core::find::view::View` (reads), weight 9
- `core::app::delta::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::app::delta::fn → core::editor::writer::Writer` (reads), weight 9
- `core::app::delta::fn → core::library::view::View` (reads), weight 9
- `core::app::events::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::app::field_keys::fn → core::tree::view::View` (reads), weight 9
- `core::app::files::fn → core::library::view::View` (reads), weight 9
- `core::app::files_open::fn → core::editor::geometry::Geometry` (reads), weight 9
- `core::app::files_open::fn → core::library::view::View` (reads), weight 9
- `core::app::find::fn → core::find::view::View` (reads), weight 9
- `core::app::find::fn → core::library::view::View` (reads), weight 9
- `core::app::fit::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::app::fit::fn → core::editor::writer::Writer` (reads), weight 9
- `core::app::fit::chat::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::app::fit::model::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::app::fit::model::fn → core::editor::reader::Reader` (reads), weight 9
- `core::app::fit::model::fn → core::editor::writer::Writer` (reads), weight 9
- `core::app::fit::model::fn → core::library::view::View` (reads), weight 9
- `core::app::fit::place::fn → core::editor::geometry::Geometry` (reads), weight 9
- `core::app::fit::place::fn → core::editor::geometry::column::Column` (reads), weight 9
- `core::app::fit::place::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::app::fit::place::fn → core::editor::reader::Reader` (reads), weight 9
- `core::app::fit::place::fn → core::editor::reader_place::TextPlace` (reads), weight 9
- `core::app::fit::place::fn → core::editor::writer::Writer` (reads), weight 9
- `core::app::forks::io::fn → core::side_chats::SideChats` (reads), weight 9
- `core::app::forks::fn → core::side_chats::SideChats` (reads), weight 9
- `core::app::chat_view::frozen::Kept → core::transcript::frozen::Frozen` (reads), weight 9
- `core::app::info::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::app::info::fn → core::editor::writer::Writer` (reads), weight 9
- `core::app::info::fn → core::library::view::View` (reads), weight 9
- `core::app::info::fn → core::side_chats::SideChats` (reads), weight 9
- `core::app::input::fn → core::library::view::View` (reads), weight 9
- `core::app::input::fn → core::tree::view::View` (reads), weight 9
- `core::app::jumps::fn → core::editor::geometry::Geometry` (reads), weight 9
- `core::app::jumps::fn → core::library::view::View` (reads), weight 9
- `core::app::jumps::fn → core::tabs::history::Went` (reads), weight 9
- `core::app::link_open::fn → core::editor::geometry::Geometry` (reads), weight 9
- `core::app::link_open::fn → core::editor::writer::Writer` (reads), weight 9
- `core::app::link_open::fn → core::library::view::View` (reads), weight 9
- `core::app::lsp::fn → core::library::view::View` (reads), weight 9
- `core::app::mouse::fn → core::editor::geometry::Geometry` (reads), weight 9
- `core::app::mouse::fn → core::editor::geometry::column::Column` (reads), weight 9
- `core::app::new::loaded::fn → core::library::view::View` (reads), weight 9
- `core::app::note_tabs::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::app::note_tabs::fn → core::editor::writer::Writer` (reads), weight 9
- `core::app::note_tabs::fn → core::library::view::View` (reads), weight 9
- `core::app::note_tabs::fn → core::tabs::Tabs` (reads), weight 9
- `core::app::note_tabs::fn → core::tabs::View` (reads), weight 9
- `core::app::overlays::fn → core::conflicts::view::View` (reads), weight 9
- `core::app::overlays::fn → core::library::view::View` (reads), weight 9
- `core::app::questions::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::app::read::fn → core::editor::geometry::Geometry` (reads), weight 9
- `core::app::read::fn → core::editor::geometry::column::Column` (reads), weight 9
- `core::app::read::large::fn → core::library::view::View` (reads), weight 9
- `core::app::say::fn → core::editor::geometry::Geometry` (reads), weight 9
- `core::app::selection::fn → core::editor::geometry::Geometry` (reads), weight 9
- `core::app::selection::fn → core::editor::reader::Reader` (reads), weight 9
- `core::app::selection::fn → core::editor::writer::Writer` (reads), weight 9
- `core::app::selection::fn → core::library::view::View` (reads), weight 9
- `core::app::shown::fn → core::transcript::lay::ItemInks` (reads), weight 9
- `core::app::side_chat::fn → core::side_chats::SideChats` (reads), weight 9
- `core::app::side_chat::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::app::side_chat::keys::fn → core::side_chats::SideChats` (reads), weight 9
- `core::app::side_info::fn → core::side_chats::SideChats` (reads), weight 9
- `core::app::spec::fn → core::library::view::View` (reads), weight 9
- `core::app::spec::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::app::steps::fn → core::library::view::View` (reads), weight 9
- `core::app::steps::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::app::note_tabs::colors::fn → core::library::view::View` (reads), weight 9
- `core::app::note_tabs::colors::fn → core::tree::view::View` (reads), weight 9
- `core::app::tasks::fn → core::editor::geometry::Geometry` (reads), weight 9
- `core::app::tasks::fn → core::editor::geometry::column::Column` (reads), weight 9
- `core::app::terminal::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::app::terminal::fn → core::editor::writer::Writer` (reads), weight 9
- `core::app::chip_keys::tools::fn → core::library::view::View` (reads), weight 9
- `core::app::chip_keys::tools::fn → core::side_chats::SideChats` (reads), weight 9
- `core::app::tree::fn → core::tree::view::View` (reads), weight 9
- `core::app::version::fn → core::library::view::View` (reads), weight 9
- `core::app::wake::fn → core::library::view::View` (reads), weight 9
- `core::app::wake::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::app::wake::fn → core::tree::view::View` (reads), weight 9
- `core::app::work::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::app::work::fn → core::editor::writer::Writer` (reads), weight 9
- `core::app::work::fn → core::find::view::View` (reads), weight 9
- `core::app::work::fn → core::library::view::View` (reads), weight 9
- `core::app::work::meta::fn → core::library::view::View` (reads), weight 9
- `core::app::work::names::fn → core::names::Names` (reads), weight 9
- `core::app::work::names::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::app::work::recap::fn → core::library::view::View` (reads), weight 9
- `core::app::work::review::fn → core::jobs::Jobs` (reads), weight 9
- `core::app::work::review::fn → core::library::view::View` (reads), weight 9
- `core::app::work::review::fn → core::reviews::Reviews` (reads), weight 9
- `core::app::work::title::fn → core::jobs::Jobs` (reads), weight 9
- `core::app::work::title::fn → core::titles::TitleJob` (reads), weight 9
- `core::app::work::title::fn → core::titles::Titles` (reads), weight 9
- `core::app::worktree::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::app::worktree::fn → core::tree::view::View` (reads), weight 9
- `core::app::write_large::fn → core::library::view::View` (reads), weight 9
- `core::jobs::Jobs → core::app::jobs::RecapJob` (reads), weight 9
- `core::ui::back_button::fn → core::editor::screen::Screen` (reads), weight 9
- `core::ui::back_button::fn → core::editor::writer::Writer` (reads), weight 9
- `core::ui::caret::fn → core::editor::writer::Writer` (reads), weight 9
- `core::ui::chat::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::ui::chat_input::fn → core::library::view::View` (reads), weight 9
- `core::ui::code_hover::fn → core::editor::reader::Reader` (reads), weight 9
- `core::ui::code_hover::fn → core::editor::writer::Writer` (reads), weight 9
- `core::ui::conflict::fn → core::conflicts::view::View` (reads), weight 9
- `core::ui::conflict::fn → core::conflicts::view::Window` (reads), weight 9
- `core::ui::delta_pane::fn → core::library::view::View` (reads), weight 9
- `core::ui::delta_pane::fn → core::work::base::Base` (reads), weight 9
- `core::ui::delta_pane::fn → core::work::view::View` (reads), weight 9
- `core::ui::find::fn → core::find::view::View` (reads), weight 9
- `core::ui::find::fn → core::find::view::Row` (reads), weight 9
- `core::ui::find_query::fn → core::find::view::View` (reads), weight 9
- `core::ui::find_symbols::fn → core::find::view::View` (reads), weight 9
- `core::ui::float::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::ui::float::fn → core::editor::writer::Writer` (reads), weight 9
- `core::ui::layers::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::ui::layers::fn → core::editor::writer::Writer` (reads), weight 9
- `core::ui::layout::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::ui::layout::fn → core::editor::writer::Writer` (reads), weight 9
- `core::ui::layout::fn → core::library::view::View` (reads), weight 9
- `core::ui::layout::fn → core::work::view::View` (reads), weight 9
- `core::ui::fn → core::editor::writer::Writer` (reads), weight 9
- `core::ui::overlays::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::ui::overlays::fn → core::editor::writer::Writer` (reads), weight 9
- `core::ui::read::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::ui::read::fn → core::editor::screen::Screen` (reads), weight 9
- `core::ui::read::fn → core::editor::writer::Writer` (reads), weight 9
- `core::ui::read::fn → core::library::view::View` (reads), weight 9
- `core::ui::read_large::fn → core::editor::writer::Writer` (reads), weight 9
- `core::ui::read_marks::fn → core::editor::screen::Screen` (reads), weight 9
- `core::ui::read_plan::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::ui::read_plan::fn → core::editor::screen::Screen` (reads), weight 9
- `core::ui::read_plan::fn → core::editor::writer::Writer` (reads), weight 9
- `core::ui::read_plan::fn → core::library::view::View` (reads), weight 9
- `core::ui::review::fn → core::jobs::Jobs` (reads), weight 9
- `core::ui::review::fn → core::reviews::Reviews` (reads), weight 9
- `core::ui::screen::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::ui::screen::fn → core::editor::writer::Writer` (reads), weight 9
- `core::ui::side_tabs::fn → core::side_chats::SideChats` (reads), weight 9
- `core::ui::side_tabs::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::ui::status::fn → core::editor::screen::Screen` (reads), weight 9
- `core::ui::status::fn → core::editor::writer::Writer` (reads), weight 9
- `core::ui::status::fn → core::find::view::View` (reads), weight 9
- `core::ui::status::fn → core::library::view::View` (reads), weight 9
- `core::ui::status::fn → core::work::view::View` (reads), weight 9
- `core::ui::tree::fn → core::library::view::View` (reads), weight 9
- `core::ui::tree::fn → core::tree::view::View` (reads), weight 9
- `core::ui::tree_strip::fn → core::tree::view::View` (reads), weight 9
- `core::ui::write::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::ui::write::fn → core::editor::screen::Screen` (reads), weight 9
- `core::ui::write::fn → core::editor::writer::Writer` (reads), weight 9
- `core::ui::write::write_shown::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::ui::write::write_shown::fn → core::editor::screen::Screen` (reads), weight 9
- `core::ui::write::write_shown::fn → core::editor::writer::Writer` (reads), weight 9
- `core::app::after::fn → core::agent::Agent` (reads), weight 3
- `core::app::after::fn → core::docs::Docs` (reads), weight 3
- `core::app::attention::fn → core::agent::Agent` (reads), weight 3
- `core::app::background::fn → core::agent::Agent` (reads), weight 3
- `core::app::board::fn → core::agent::Agent` (reads), weight 3
- `core::app::board_deliver::fn → core::agent::Agent` (reads), weight 3
- `core::app::board_deliver::fn → core::docs::Docs` (reads), weight 3
- `core::app::branch::fn → core::docs::Docs` (reads), weight 3
- `core::app::chat::fn → core::agent::Agent` (reads), weight 3
- `core::app::chat::fn → core::docs::Docs` (reads), weight 3
- `core::app::chat_keys::fn → core::agent::Agent` (reads), weight 3
- `core::app::chat::prompt::fn → core::agent::Agent` (reads), weight 3
- `core::app::chat::prompt::fn → core::docs::Docs` (reads), weight 3
- `core::app::cli::fn → core::agent::Agent` (reads), weight 3
- `core::app::cli::fn → core::docs::Docs` (reads), weight 3
- `core::app::cli::forks::fn → core::agent::Agent` (reads), weight 3
- `core::app::cmd::Cmd → core::docs::cmd::Cmd` (reads), weight 3
- `core::app::code_nav::comments::fn → core::docs::Docs` (reads), weight 3
- `core::app::code_nav::hover::fn → core::codenav::View` (reads), weight 3
- `core::app::code_nav::hover::fn → core::docs::Docs` (reads), weight 3
- `core::app::code_nav::fn → core::docs::Docs` (reads), weight 3
- `core::app::code_nav::occurrences::fn → core::codenav::View` (reads), weight 3
- `core::app::code_nav::occurrences::fn → core::docs::Docs` (reads), weight 3
- `core::app::code_nav::search::fn → core::docs::Docs` (reads), weight 3
- `core::app::conflict::fn → core::docs::Docs` (reads), weight 3
- `core::app::count::fn → core::agent::Agent` (reads), weight 3
- `core::app::count::fn → core::docs::Docs` (reads), weight 3
- `core::app::decor_ask::fn → core::agent::Agent` (reads), weight 3
- `core::app::decor_ask::fn → core::docs::Docs` (reads), weight 3
- `core::app::delta::fn → core::docs::Docs` (reads), weight 3
- `core::app::events::fn → core::agent::Agent` (reads), weight 3
- `core::app::field_keys::fn → core::docs::Docs` (reads), weight 3
- `core::app::files::fn → core::docs::Docs` (reads), weight 3
- `core::app::files_apply::fn → core::docs::cmd::Cmd` (reads), weight 3
- `core::app::files_open::fn → core::docs::cmd::Cmd` (reads), weight 3
- `core::app::files_open::fn → core::docs::Docs` (reads), weight 3
- `core::app::find::fn → core::docs::Docs` (reads), weight 3
- `core::app::fit::fn → core::docs::Docs` (reads), weight 3
- `core::app::fit::chat::fn → core::agent::Agent` (reads), weight 3
- `core::app::fit::model::fn → core::docs::Docs` (reads), weight 3
- `core::app::fit::place::fn → core::docs::Docs` (reads), weight 3
- `core::app::forks::io::fn → core::agent::Agent` (reads), weight 3
- `core::app::forks::fn → core::agent::Agent` (reads), weight 3
- `core::app::hold::fn → core::agent::Agent` (reads), weight 3
- `core::app::info::fn → core::agent::Agent` (reads), weight 3
- `core::app::info::fn → core::base_pick::BasePick` (reads), weight 3
- `core::app::info::fn → core::docs::Docs` (reads), weight 3
- `core::app::input::fn → core::agent::Agent` (reads), weight 3
- `core::app::input::fn → core::docs::Docs` (reads), weight 3
- `core::app::input::fn → core::key_seq::KeySeq` (reads), weight 3
- `core::app::jumps::fn → core::docs::Docs` (reads), weight 3
- `core::app::link_open::fn → core::agent::Agent` (reads), weight 3
- `core::app::link_open::fn → core::docs::Docs` (reads), weight 3
- `core::app::lsp::fn → core::codenav::CodeNav` (reads), weight 3
- `core::app::lsp::fn → core::docs::Docs` (reads), weight 3
- `core::app::mouse::fn → core::agent::Agent` (reads), weight 3
- `core::app::new::loaded::fn → core::docs::Docs` (reads), weight 3
- `core::app::note_tabs::fn → core::docs::Docs` (reads), weight 3
- `core::app::overlays::fn → core::agent::Agent` (reads), weight 3
- `core::app::overlays::fn → core::base_pick::BasePick` (reads), weight 3
- `core::app::overlays::fn → core::docs::Docs` (reads), weight 3
- `core::app::overlays::fn → core::watch_limit::WatchLimit` (reads), weight 3
- `core::app::questions::fn → core::agent::Agent` (reads), weight 3
- `core::app::read::fn → core::agent::Agent` (reads), weight 3
- `core::app::read::large::fn → core::docs::Docs` (reads), weight 3
- `core::app::selection::fn → core::agent::Agent` (reads), weight 3
- `core::app::selection::fn → core::docs::Docs` (reads), weight 3
- `core::app::side_chat::fn → core::agent::Agent` (reads), weight 3
- `core::app::side_chat::keys::fn → core::agent::Agent` (reads), weight 3
- `core::app::side_info::fn → core::agent::Agent` (reads), weight 3
- `core::app::spec::fn → core::agent::Agent` (reads), weight 3
- `core::app::spec::fn → core::docs::Docs` (reads), weight 3
- `core::app::steps::fn → core::agent::Agent` (reads), weight 3
- `core::app::steps::fn → core::docs::Docs` (reads), weight 3
- `core::app::syntax_question::fn → core::agent::Agent` (reads), weight 3
- `core::app::note_tabs::colors::fn → core::docs::Docs` (reads), weight 3
- `core::app::terminal::fn → core::agent::Agent` (reads), weight 3
- `core::app::terminal::fn → core::docs::Docs` (reads), weight 3
- `core::app::chip_keys::tools::fn → core::agent::Agent` (reads), weight 3
- `core::app::chip_keys::tools::fn → core::docs::Docs` (reads), weight 3
- `core::app::transcript_mouse::fn → core::agent::Agent` (reads), weight 3
- `core::app::tree::fn → core::docs::Docs` (reads), weight 3
- `core::app::version::fn → core::docs::Docs` (reads), weight 3
- `core::app::wake::fn → core::agent::Agent` (reads), weight 3
- `core::app::wake::fn → core::docs::Docs` (reads), weight 3
- `core::app::work::fn → core::docs::Docs` (reads), weight 3
- `core::app::work::meta::fn → core::docs::Docs` (reads), weight 3
- `core::app::work::names::fn → core::agent::Agent` (reads), weight 3
- `core::app::work::recap::fn → core::docs::Docs` (reads), weight 3
- `core::app::work::review::fn → core::agent::Agent` (reads), weight 3
- `core::app::work::review::fn → core::docs::Docs` (reads), weight 3
- `core::app::work::title::fn → core::agent::Agent` (reads), weight 3
- `core::app::work::title::fn → core::docs::Docs` (reads), weight 3
- `core::app::worktree::fn → core::agent::Agent` (reads), weight 3
- `core::app::worktree::fn → core::docs::Docs` (reads), weight 3
- `core::app::write_large::fn → core::docs::Docs` (reads), weight 3
- `core::codenav::CodeNav → core::lsp::Lsp` (reads), weight 3
- `core::codenav::CodeNav → core::nav::View` (reads), weight 3
- `core::docs::cmd::Cmd → core::conflicts::Cmd` (reads), weight 3
- `core::docs::cmd::Cmd → core::library::msg::Cmd` (reads), weight 3
- `core::docs::loads::fn → core::library::Library` (reads), weight 3
- `core::docs::loads::fn → core::writes::Writes` (reads), weight 3
- `core::docs::Docs → core::library::Library` (reads), weight 3
- `core::docs::Docs → core::logs::Kept` (reads), weight 3
- `core::docs::Docs → core::tabs::sessions::Sessions` (reads), weight 3
- `core::docs::Docs → core::work::Work` (reads), weight 3
- `core::docs::Docs → core::writes::Writes` (reads), weight 3
- `core::sound::Sound → core::attention::Attention` (reads), weight 3
- `core::ui::back_button::fn → core::docs::Docs` (reads), weight 3
- `core::ui::base_pick::fn → core::base_pick::BasePick` (reads), weight 3
- `core::ui::caret::fn → core::docs::Docs` (reads), weight 3
- `core::ui::chat::fn → core::agent::Agent` (reads), weight 3
- `core::ui::chat_input::fn → core::docs::Docs` (reads), weight 3
- `core::ui::chat_plan::fn → core::agent::Agent` (reads), weight 3
- `core::ui::code_hover::fn → core::docs::Docs` (reads), weight 3
- `core::ui::conflict::fn → core::docs::Docs` (reads), weight 3
- `core::ui::delta_pane::fn → core::docs::Docs` (reads), weight 3
- `core::ui::find::fn → core::docs::Docs` (reads), weight 3
- `core::ui::find_query::fn → core::docs::Docs` (reads), weight 3
- `core::ui::find_symbols::fn → core::docs::Docs` (reads), weight 3
- `core::ui::float::fn → core::docs::Docs` (reads), weight 3
- `core::ui::layers::fn → core::docs::Docs` (reads), weight 3
- `core::ui::layout::fn → core::agent::Agent` (reads), weight 3
- `core::ui::layout::fn → core::docs::Docs` (reads), weight 3
- `core::ui::fn → core::docs::Docs` (reads), weight 3
- `core::ui::fn → core::pointer::Shown` (reads), weight 3
- `core::ui::overlays::fn → core::docs::Docs` (reads), weight 3
- `core::ui::read::fn → core::docs::Docs` (reads), weight 3
- `core::ui::read_large::fn → core::docs::Docs` (reads), weight 3
- `core::ui::read_plan::fn → core::docs::Docs` (reads), weight 3
- `core::ui::rekey::fn → core::rekey::view::Shown` (reads), weight 3
- `core::ui::review::fn → core::agent::Agent` (reads), weight 3
- `core::ui::screen::fn → core::agent::Agent` (reads), weight 3
- `core::ui::screen::fn → core::docs::Docs` (reads), weight 3
- `core::ui::side_tabs::fn → core::agent::Agent` (reads), weight 3
- `core::ui::status::fn → core::agent::Agent` (reads), weight 3
- `core::ui::status::fn → core::docs::Docs` (reads), weight 3
- `core::ui::status::fn → core::pointer::Shown` (reads), weight 3
- `core::ui::status::fn → core::rekey::view::Shown` (reads), weight 3
- `core::ui::thread::fn → core::agent::Agent` (reads), weight 3
- `core::ui::tree::fn → core::docs::Docs` (reads), weight 3
- `core::ui::tree_strip::fn → core::docs::Docs` (reads), weight 3
- `core::ui::write::fn → core::agent::Agent` (reads), weight 3
- `core::ui::write::fn → core::docs::Docs` (reads), weight 3
- `core::ui::write::write_shown::fn → core::docs::Docs` (reads), weight 3

### `graph_component_cycle_cut`

- `core::jobs::Jobs → core::app::jobs::RecapJob` (has, reads, uses), weight 9
- `core::editor::geometry::fn → core::ui::memo::fn` (uses), weight 6
- `core::editor::writer::Writer → core::ui::memo::fn` (uses), weight 6
- `core::jobs::Msg → core::app::jobs::RecapJob` (has), weight 6
- `core::jobs::Out → core::app::jobs::RecapJob` (has), weight 6
- `core::transcript::lay::fn → core::ui::memo::fn` (uses), weight 6
- `core::agent::out::Out → core::app::chat_view::msg::Out` (has), weight 2
- `core::agent::view::fn → core::app::chat_view::ChatView` (uses), weight 2
- `core::agent::view::fn → core::app::chat_view::msg::Msg` (uses), weight 2
- `core::agent::view::fn → core::app::chat_view::msg::Out` (uses), weight 2
- `core::agent::Agent → core::app::chat_view::ChatView` (has, uses), weight 2
- `core::agent::Msg → core::app::chat_view::msg::Msg` (has), weight 2
- `core::docs::cmd::Cmd → core::app::task::Task` (uses), weight 2
- `core::docs::loads::fn → core::app::task::Task` (uses), weight 2
- `core::docs::out::Out → core::app::cmd::Cmd` (has), weight 2
- `core::docs::out::Out → core::app::task::Task` (has, uses), weight 2
- `core::docs::Docs → core::app::cmd::Cmd` (uses), weight 2

### `graph_top_cycle_cut`

- `text::highlight::Kind → core::ui::theme::Theme` (reads, uses), weight 12
- `text::ink::Hue → core::ui::theme::Theme` (reads, uses), weight 12
- `atomic::lock::fn → setup::config::paths::fn` (uses), weight 8
- `docs::disk::fn → setup::doctor::fix::fn` (uses), weight 8
- `docs::disk::fn → setup::doctor::fix::Problem` (uses), weight 8
- `responsiveness::Run → core::shared::telemetry::Trigger` (has), weight 8
- `responsiveness::Run → core::shared::telemetry::Event` (uses), weight 8
- `responsiveness::Responsiveness → core::shared::telemetry::Trigger` (uses), weight 8
- `responsiveness::Responsiveness → core::shared::telemetry::Event` (has, uses), weight 8
- `setup::doctor::checks::fn → runtime::music::fn` (uses), weight 8
- `setup::doctor::checks::fn → runtime::syntax_load::fn` (uses), weight 8
- `text::clipboard::fn → setup::config::paths::fn` (uses), weight 8
- `text::code::themed::fn → core::ui::theme::Theme` (uses), weight 8
- `text::decor::fn → core::ui::memo::fn` (uses), weight 8
- `text::decor::fill::fn → core::ui::memo::fn` (uses), weight 8
- `text::decor::last::fn → core::ui::memo::fn` (uses), weight 8
- `text::decor::text::fn → core::ui::memo::fn` (uses), weight 8
- `text::find_member::fn → core::shared::find_rules::Verdict` (uses), weight 8
- `text::find_member::fn → core::shared::find_rules::FindRules` (uses), weight 8
- `text::ink::Hue → core::ui::theme::fn` (uses), weight 8
- `text::ink::Hue → docs::delta::fn` (uses), weight 8
- `text::ink::Ink → core::ui::theme::Theme` (uses), weight 8
- `text::ink::Row → core::ui::theme::Theme` (uses), weight 8
- `text::markdown::change::fn → core::ui::memo::Fast` (uses), weight 8
- `text::markdown::fence::Fence → core::ui::memo::fn` (uses), weight 8
- `text::markdown::kept::Kept → core::ui::memo::fn` (uses), weight 8
- `text::markdown::Rendered → core::ui::ink::fn` (uses), weight 8
- `text::markdown::Rendered → core::ui::theme::Theme` (uses), weight 8
- `text::markdown::themed::fn → core::ui::ink::fn` (uses), weight 8
- `text::markdown::themed::fn → core::ui::theme::Theme` (uses), weight 8
- `text::session_ids::fn → core::shared::fn` (uses), weight 8
- `text::terminal::fn → core::shared::fn` (uses), weight 8

### `tea_components_without_shape`

- `core/attention` (no view)
- `core/base_pick` (no view)
- `core/board_link` (no view)
- `core/chat_input` (no view)
- `core/codex_trust` (no view)
- `core/docs` (no view)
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
- `core/tips` (no view)
- `core/titles` (no view)
- `core/transcript` (no view)

### `tea_edges_past_the_parent`

- `core::app::after::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::app::after::fn → core::editor::writer::Writer` (reads), weight 9
- `core::app::after::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::app::attention::fn → core::side_chats::SideChats` (reads), weight 9
- `core::app::background::fn → core::transcript::thread::Thread` (reads, uses), weight 9
- `core::app::background::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::app::board::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::app::board_deliver::fn → core::library::view::View` (reads), weight 9
- `core::app::board_deliver::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::app::branch::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::app::branch::fn → core::editor::writer::Writer` (reads), weight 9
- `core::app::branch::fn → core::library::view::View` (reads), weight 9
- `core::app::branch::fn → core::tree::view::View` (reads), weight 9
- `core::app::chat::fn → core::library::view::View` (reads), weight 9
- `core::app::chat::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::app::chat_keys::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::app::chat::prompt::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::app::chat::prompt::fn → core::editor::writer::Writer` (reads), weight 9
- `core::app::chat::prompt::fn → core::library::view::View` (reads), weight 9
- `core::app::chat::prompt::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::app::chat_view::ChatView → core::transcript::threads::Threads` (reads, uses), weight 9
- `core::app::chat_view::fn → core::transcript::threads::Threads` (reads, uses), weight 9
- `core::app::cli::fn → core::library::view::View` (reads), weight 9
- `core::app::cli::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::app::cli::fn → core::writes::Writes` (reads), weight 9
- `core::app::code_nav::comments::fn → core::editor::geometry::column::Column` (reads), weight 9
- `core::app::code_nav::comments::fn → core::editor::writer::Writer` (reads), weight 9
- `core::app::code_nav::comments::fn → core::library::view::View` (reads), weight 9
- `core::app::code_nav::hover::fn → core::editor::geometry::column::Column` (reads), weight 9
- `core::app::code_nav::hover::fn → core::editor::writer::Writer` (reads), weight 9
- `core::app::code_nav::hover::fn → core::library::view::View` (reads), weight 9
- `core::app::code_nav::fn → core::editor::geometry::column::Column` (reads), weight 9
- `core::app::code_nav::fn → core::library::view::View` (reads), weight 9
- `core::app::code_nav::occurrences::fn → core::library::view::View` (reads), weight 9
- `core::app::code_nav::search::fn → core::find::view::View` (reads), weight 9
- `core::app::code_nav::search::fn → core::library::view::View` (reads), weight 9
- `core::app::conflict::fn → core::conflicts::view::View` (reads), weight 9
- `core::app::conflict::fn → core::writes::view::View` (reads), weight 9
- `core::app::conflict::fn → core::writes::Writes` (reads), weight 9
- `core::app::count::fn → core::find::view::View` (reads), weight 9
- `core::app::count::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::app::decor_ask::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::app::decor_ask::fn → core::editor::reader::Reader` (reads), weight 9
- `core::app::decor_ask::fn → core::editor::writer::Writer` (reads), weight 9
- `core::app::decor_ask::fn → core::find::view::View` (reads), weight 9
- `core::app::delta::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::app::delta::fn → core::editor::writer::Writer` (reads), weight 9
- `core::app::delta::fn → core::library::view::View` (reads), weight 9
- `core::app::events::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::app::field_keys::fn → core::tree::view::View` (reads), weight 9
- `core::app::files::fn → core::library::view::View` (reads), weight 9
- `core::app::files_open::fn → core::library::view::View` (reads), weight 9
- `core::app::find::fn → core::find::view::View` (reads), weight 9
- `core::app::find::fn → core::library::view::View` (reads), weight 9
- `core::app::fit::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::app::fit::fn → core::editor::writer::Writer` (reads), weight 9
- `core::app::fit::chat::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::app::fit::model::fn → core::editor::writer::pass::Seen` (reads, uses), weight 9
- `core::app::fit::model::fn → core::editor::reader::Reader` (reads), weight 9
- `core::app::fit::model::fn → core::editor::writer::Writer` (reads), weight 9
- `core::app::fit::model::fn → core::library::view::View` (reads), weight 9
- `core::app::fit::place::fn → core::editor::geometry::column::Column` (reads), weight 9
- `core::app::fit::place::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::app::fit::place::fn → core::editor::reader::Reader` (reads), weight 9
- `core::app::fit::place::fn → core::editor::writer::Writer` (reads), weight 9
- `core::app::forks::io::fn → core::side_chats::SideChats` (reads), weight 9
- `core::app::forks::fn → core::side_chats::SideChats` (reads), weight 9
- `core::app::chat_view::frozen::Kept → core::transcript::frozen::Frozen` (has, reads, uses), weight 9
- `core::app::info::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::app::info::fn → core::editor::writer::Writer` (reads), weight 9
- `core::app::info::fn → core::library::view::View` (reads), weight 9
- `core::app::info::fn → core::side_chats::SideChats` (reads), weight 9
- `core::app::input::fn → core::library::view::View` (reads), weight 9
- `core::app::input::fn → core::tree::view::View` (reads), weight 9
- `core::app::jumps::fn → core::library::view::View` (reads), weight 9
- `core::app::jumps::fn → core::tabs::history::Went` (reads), weight 9
- `core::app::link_open::fn → core::editor::writer::Writer` (reads), weight 9
- `core::app::link_open::fn → core::library::view::View` (reads), weight 9
- `core::app::lsp::fn → core::library::view::View` (reads), weight 9
- `core::app::mouse::fn → core::editor::geometry::column::Column` (reads), weight 9
- `core::app::new::loaded::fn → core::library::view::View` (reads), weight 9
- `core::app::note_tabs::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::app::note_tabs::fn → core::editor::writer::Writer` (reads), weight 9
- `core::app::note_tabs::fn → core::library::view::View` (reads), weight 9
- `core::app::note_tabs::fn → core::tabs::Tabs` (reads, uses), weight 9
- `core::app::note_tabs::fn → core::tabs::View` (reads, uses), weight 9
- `core::app::overlays::fn → core::conflicts::view::View` (reads), weight 9
- `core::app::overlays::fn → core::library::view::View` (reads), weight 9
- `core::app::questions::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::app::read::fn → core::editor::geometry::column::Column` (reads), weight 9
- `core::app::read::large::fn → core::library::view::View` (reads), weight 9
- `core::app::selection::fn → core::editor::reader::Reader` (reads), weight 9
- `core::app::selection::fn → core::editor::writer::Writer` (reads), weight 9
- `core::app::selection::fn → core::library::view::View` (reads), weight 9
- `core::app::shown::fn → core::transcript::lay::ItemInks` (reads, uses), weight 9
- `core::app::side_chat::fn → core::side_chats::SideChats` (reads), weight 9
- `core::app::side_chat::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::app::side_chat::keys::fn → core::side_chats::SideChats` (reads), weight 9
- `core::app::side_info::fn → core::side_chats::SideChats` (reads), weight 9
- `core::app::spec::fn → core::library::view::View` (reads), weight 9
- `core::app::spec::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::app::steps::fn → core::library::view::View` (reads), weight 9
- `core::app::steps::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::app::note_tabs::colors::fn → core::library::view::View` (reads), weight 9
- `core::app::note_tabs::colors::fn → core::tree::view::View` (reads), weight 9
- `core::app::tasks::fn → core::editor::geometry::column::Column` (reads), weight 9
- `core::app::terminal::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::app::terminal::fn → core::editor::writer::Writer` (reads), weight 9
- `core::app::chip_keys::tools::fn → core::library::view::View` (reads), weight 9
- `core::app::chip_keys::tools::fn → core::side_chats::SideChats` (reads), weight 9
- `core::app::tree::fn → core::tree::view::View` (reads), weight 9
- `core::app::version::fn → core::library::view::View` (reads), weight 9
- `core::app::wake::fn → core::library::view::View` (reads), weight 9
- `core::app::wake::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::app::wake::fn → core::tree::view::View` (reads), weight 9
- `core::app::work::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::app::work::fn → core::editor::writer::Writer` (reads), weight 9
- `core::app::work::fn → core::find::view::View` (reads), weight 9
- `core::app::work::fn → core::library::view::View` (reads), weight 9
- `core::app::work::meta::fn → core::library::view::View` (reads), weight 9
- `core::app::work::names::fn → core::names::Names` (reads), weight 9
- `core::app::work::names::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::app::work::recap::fn → core::library::view::View` (reads), weight 9
- `core::app::work::review::fn → core::jobs::Jobs` (reads), weight 9
- `core::app::work::review::fn → core::library::view::View` (reads), weight 9
- `core::app::work::review::fn → core::reviews::Reviews` (reads), weight 9
- `core::app::work::title::fn → core::jobs::Jobs` (reads), weight 9
- `core::app::work::title::fn → core::titles::Titles` (reads), weight 9
- `core::app::worktree::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::app::worktree::fn → core::tree::view::View` (reads), weight 9
- `core::app::write_large::fn → core::library::view::View` (reads), weight 9
- `core::jobs::Jobs → core::app::jobs::RecapJob` (has, reads, uses), weight 9
- `core::ui::back_button::fn → core::editor::screen::Screen` (reads), weight 9
- `core::ui::back_button::fn → core::editor::writer::Writer` (reads), weight 9
- `core::ui::caret::fn → core::editor::writer::Writer` (reads), weight 9
- `core::ui::chat::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::ui::chat_input::fn → core::library::view::View` (reads), weight 9
- `core::ui::code_hover::fn → core::editor::reader::Reader` (reads), weight 9
- `core::ui::code_hover::fn → core::editor::writer::Writer` (reads), weight 9
- `core::ui::conflict::fn → core::conflicts::view::View` (reads), weight 9
- `core::ui::conflict::fn → core::conflicts::view::Window` (reads), weight 9
- `core::ui::delta_pane::fn → core::library::view::View` (reads), weight 9
- `core::ui::delta_pane::fn → core::work::base::Base` (reads), weight 9
- `core::ui::delta_pane::fn → core::work::view::View` (reads), weight 9
- `core::ui::find::fn → core::find::view::View` (reads), weight 9
- `core::ui::find::fn → core::find::view::Row` (reads, uses), weight 9
- `core::ui::find_query::fn → core::find::view::View` (reads), weight 9
- `core::ui::find_symbols::fn → core::find::view::View` (reads), weight 9
- `core::ui::float::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::ui::float::fn → core::editor::writer::Writer` (reads), weight 9
- `core::ui::layers::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::ui::layers::fn → core::editor::writer::Writer` (reads), weight 9
- `core::ui::layout::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::ui::layout::fn → core::editor::writer::Writer` (reads), weight 9
- `core::ui::layout::fn → core::library::view::View` (reads), weight 9
- `core::ui::layout::fn → core::work::view::View` (reads), weight 9
- `core::ui::fn → core::editor::writer::Writer` (reads), weight 9
- `core::ui::overlays::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::ui::overlays::fn → core::editor::writer::Writer` (reads), weight 9
- `core::ui::read::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::ui::read::fn → core::editor::screen::Screen` (reads, uses), weight 9
- `core::ui::read::fn → core::editor::writer::Writer` (reads), weight 9
- `core::ui::read::fn → core::library::view::View` (reads), weight 9
- `core::ui::read_large::fn → core::editor::writer::Writer` (reads), weight 9
- `core::ui::read_marks::fn → core::editor::screen::Screen` (reads, uses), weight 9
- `core::ui::read_plan::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::ui::read_plan::fn → core::editor::screen::Screen` (reads), weight 9
- `core::ui::read_plan::fn → core::editor::writer::Writer` (reads), weight 9
- `core::ui::read_plan::fn → core::library::view::View` (reads), weight 9
- `core::ui::review::fn → core::jobs::Jobs` (reads), weight 9
- `core::ui::review::fn → core::reviews::Reviews` (reads), weight 9
- `core::ui::screen::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::ui::screen::fn → core::editor::writer::Writer` (reads), weight 9
- `core::ui::side_tabs::fn → core::side_chats::SideChats` (reads), weight 9
- `core::ui::side_tabs::fn → core::transcript::threads::Threads` (reads), weight 9
- `core::ui::status::fn → core::editor::screen::Screen` (reads), weight 9
- `core::ui::status::fn → core::editor::writer::Writer` (reads), weight 9
- `core::ui::status::fn → core::find::view::View` (reads), weight 9
- `core::ui::status::fn → core::library::view::View` (reads), weight 9
- `core::ui::status::fn → core::work::view::View` (reads), weight 9
- `core::ui::tree::fn → core::library::view::View` (reads), weight 9
- `core::ui::tree::fn → core::tree::view::View` (reads, uses), weight 9
- `core::ui::tree_strip::fn → core::tree::view::View` (reads), weight 9
- `core::ui::write::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::ui::write::fn → core::editor::screen::Screen` (reads), weight 9
- `core::ui::write::fn → core::editor::writer::Writer` (reads), weight 9
- `core::ui::write::write_shown::fn → core::editor::writer::pass::Seen` (reads), weight 9
- `core::ui::write::write_shown::fn → core::editor::screen::Screen` (reads), weight 9
- `core::ui::write::write_shown::fn → core::editor::writer::Writer` (reads), weight 9
- `core::app::after::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::after::fn → core::transcript::lay::after::fn` (uses), weight 6
- `core::app::background::fn → core::transcript::thread::fn` (uses), weight 6
- `core::app::board_deliver::fn → core::side_chats::names::fn` (uses), weight 6
- `core::app::branch::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::chat::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::chat::asks::fn → core::side_chats::names::fn` (uses), weight 6
- `core::app::chat_keys::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::chat_keys::fn → core::side_chats::names::fn` (uses), weight 6
- `core::app::chat::prompt::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::chat::prompt::fn → core::transcript::thread::fn` (uses), weight 6
- `core::app::chat::prompt::fn → core::transcript::thread::Thread` (uses), weight 6
- `core::app::chat_view::settle::Then → core::transcript::laid::RowPlace` (has), weight 6
- `core::app::chat_view::ChatView → core::transcript::laid::RowPlace` (has, uses), weight 6
- `core::app::chat_view::ChatView → core::transcript::laid::follow::fn` (uses), weight 6
- `core::app::cli::fn → core::side_chats::names::fn` (uses), weight 6
- `core::app::cli::forks::fn → core::side_chats::names::fn` (uses), weight 6
- `core::app::cli::forks::fn → core::transcript::thread::fn` (uses), weight 6
- `core::app::code_nav::comments::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::code_nav::hover::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::code_nav::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::code_nav::occurrences::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::cursor_map::fn → core::editor::geometry::column::lines::Texts` (uses), weight 6
- `core::app::cursor_map::fn → core::editor::geometry::column::lines::Flags` (uses), weight 6
- `core::app::cursor_map::fn → core::editor::geometry::column::lines::LineRows` (uses), weight 6
- `core::app::cursor_map::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::date_keys::fn → core::editor::Out` (uses), weight 6
- `core::app::decor_ask::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::delta::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::events::fn → core::side_chats::names::fn` (uses), weight 6
- `core::app::events::said::fn → core::hold::fn` (uses), weight 6
- `core::app::events::said::fn → core::jobs::Out` (uses), weight 6
- `core::app::files::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::files::fn → core::editor::Out` (uses), weight 6
- `core::app::files::fn → core::titles::fn` (uses), weight 6
- `core::app::files_apply::fn → core::editor::Out` (uses), weight 6
- `core::app::files::news::fn → core::library::msg::News` (uses), weight 6
- `core::app::files::news::fn → core::writes::msg::Out` (uses), weight 6
- `core::app::files_open::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::find::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::find::fn → core::find::msg::Out` (uses), weight 6
- `core::app::fit::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::fit::chat::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::fit::chat::fn → core::transcript::laid::follow::fn` (uses), weight 6
- `core::app::fit::model::fn → core::editor::geometry::Body` (uses), weight 6
- `core::app::fit::model::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::fit::place::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::forks::io::Then → core::side_chats::names::fn` (uses), weight 6
- `core::app::forks::io::fn → core::side_chats::fn` (uses), weight 6
- `core::app::forks::fn → core::side_chats::names::fn` (uses), weight 6
- `core::app::forks::fn → core::side_chats::fn` (uses), weight 6
- `core::app::forks::fn → core::transcript::thread::fn` (uses), weight 6
- `core::app::fresh::fn → core::transcript::thread::fn` (uses), weight 6
- `core::app::chat_view::frozen::Kept → core::transcript::frozen::Msg` (uses), weight 6
- `core::app::chat_view::frozen::Kept → core::transcript::thread::Thread` (uses), weight 6
- `core::app::info::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::info::fn → core::transcript::thread::fn` (uses), weight 6
- `core::app::input::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::jumps::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::jumps::fn → core::tabs::Out` (uses), weight 6
- `core::app::library::fn → core::library::out::Out` (uses), weight 6
- `core::app::library_said::fn → core::library::out::Out` (uses), weight 6
- `core::app::link_open::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::mouse::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::note_tabs::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::note_tabs::fn → core::tabs::Out` (uses), weight 6
- `core::app::questions::fn → core::transcript::thread::Thread` (uses), weight 6
- `core::app::read::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::read::fn → core::editor::Out` (uses), weight 6
- `core::app::read::large::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::say::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::selection::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::selection::copy::fn → core::editor::Out` (uses), weight 6
- `core::app::shown::Shown → core::transcript::laid::RowPlace` (uses), weight 6
- `core::app::shown::Shown → core::transcript::laid::Laid` (has, uses), weight 6
- `core::app::shown::Shown → core::transcript::lay::fn` (uses), weight 6
- `core::app::shown::Shown → core::transcript::lay::ItemInks` (uses), weight 6
- `core::app::shown::Shown → core::transcript::lay::after::fn` (uses), weight 6
- `core::app::shown::Shown → core::transcript::lay::steps::fn` (uses), weight 6
- `core::app::side_chat::fn → core::side_chats::names::fn` (uses), weight 6
- `core::app::side_chat::fn → core::side_chats::fn` (uses), weight 6
- `core::app::side_chat::fn → core::transcript::thread::fn` (uses), weight 6
- `core::app::side_chat::keys::fn → core::side_chats::names::fn` (uses), weight 6
- `core::app::side_info::fn → core::side_chats::names::fn` (uses), weight 6
- `core::app::side_info::fn → core::transcript::thread::fn` (uses), weight 6
- `core::app::spec::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::spec::fn → core::transcript::thread::fn` (uses), weight 6
- `core::app::step::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::sub::Sub → core::board_link::BoardWatch` (has), weight 6
- `core::app::syntax_question::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::note_tabs::colors::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::note_tabs::colors::fn → core::tabs::whose::Whose` (uses), weight 6
- `core::app::tasks::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::terminal::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::chip_keys::tools::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::chip_keys::tools::fn → core::transcript::thread::fn` (uses), weight 6
- `core::app::chat_view::transcript::places::Places → core::transcript::laid::RowPlace` (has), weight 6
- `core::app::tree::fn → core::tree::msg::Out` (uses), weight 6
- `core::app::undo::fn → core::editor::Out` (uses), weight 6
- `core::app::undo::fn → core::writes::msg::Out` (uses), weight 6
- `core::app::wake::fn → core::hold::fn` (uses), weight 6
- `core::app::wake::fn → core::transcript::lay::after::fn` (uses), weight 6
- `core::app::work::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::work::fn → core::work::msg::Out` (uses), weight 6
- `core::app::work::meta::fn → core::meta::fn` (uses), weight 6
- `core::app::work::names::fn → core::names::fn` (uses), weight 6
- `core::app::work::names::fn → core::names::Out` (uses), weight 6
- `core::app::work::names::fn → core::transcript::thread::fn` (uses), weight 6
- `core::app::work::review::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::app::work::review::fn → core::reviews::Review` (uses), weight 6
- `core::app::work::review::fn → core::reviews::fn` (uses), weight 6
- `core::app::work::title::fn → core::meta::fn` (uses), weight 6
- `core::app::work::title::fn → core::titles::fn` (uses), weight 6
- `core::app::work::title::fn → core::titles::Out` (uses), weight 6
- `core::app::worktree::fn → core::transcript::thread::fn` (uses), weight 6
- `core::app::write::fn → core::editor::Out` (uses), weight 6
- `core::app::write_rows::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::editor::geometry::fn → core::ui::memo::fn` (uses), weight 6
- `core::editor::writer::Writer → core::ui::memo::fn` (uses), weight 6
- `core::jobs::Msg → core::app::jobs::RecapJob` (has), weight 6
- `core::jobs::Out → core::app::jobs::RecapJob` (has), weight 6
- `core::transcript::lay::fn → core::ui::memo::fn` (uses), weight 6
- `core::ui::caret::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::ui::chat::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::ui::chip_view::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::ui::cli::fn → core::transcript::thread::fn` (uses), weight 6
- `core::ui::conflict::fn → core::conflicts::text::Row` (uses), weight 6
- `core::ui::conflict::fn → core::conflicts::view::fn` (uses), weight 6
- `core::ui::find::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::ui::float::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::ui::frame::Frame → core::editor::writer::pass::Pass` (has), weight 6
- `core::ui::layers::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::ui::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::ui::overlays::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::ui::read::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::ui::read_plan::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::ui::screen::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::ui::status::fn → core::library::prompt::FilePrompt` (uses), weight 6
- `core::ui::tab_row::fn → core::tabs::whose::Whose` (uses), weight 6
- `core::ui::tab_row::fn → core::transcript::lay::after::fn` (uses), weight 6
- `core::ui::thread_chips::themed::fn → core::transcript::lay::chips::fn` (uses), weight 6
- `core::ui::write::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::ui::write::write_shown::fn → core::editor::writer::pass::Pass` (uses), weight 6
- `core::agent::out::Out → core::app::chat_view::msg::Out` (has), weight 2
- `core::agent::view::fn → core::app::chat_view::ChatView` (uses), weight 2
- `core::agent::view::fn → core::app::chat_view::msg::Msg` (uses), weight 2
- `core::agent::view::fn → core::app::chat_view::msg::Out` (uses), weight 2
- `core::agent::Agent → core::app::chat_view::ChatView` (has, uses), weight 2
- `core::agent::Msg → core::app::chat_view::msg::Msg` (has), weight 2
- `core::docs::cmd::Cmd → core::app::task::Task` (uses), weight 2
- `core::docs::loads::fn → core::app::task::Task` (uses), weight 2
- `core::docs::out::Out → core::app::cmd::Cmd` (has), weight 2
- `core::docs::out::Out → core::app::task::Task` (has, uses), weight 2
- `core::docs::Docs → core::app::cmd::Cmd` (uses), weight 2

### `tea_flat_messages`

- `core::agent::Msg::View` (flat)
- `core::agent::Msg::Event` (flat)
- `core::agent::Msg::QuestionNotSent` (flat)
- `core::agent::cmd::Cmd::Board` (flat)
- `core::docs::msg::Msg::MoveRefused` (flat)
- `core::docs::msg::Msg::News` (flat)
- `core::docs::msg::Msg::TreeMove` (flat)
- `core::docs::msg::Msg::Field` (flat)
- `core::docs::msg::Msg::Write` (flat)
- `core::docs::msg::Msg::KeepLog` (flat)
- `core::docs::msg::Msg::Moved` (flat)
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
- `core/docs` (names `core::app::task::Task`)
- `core/jobs` (names `core::app::jobs::RecapJob`)
- `core/root` (names `core::attention::SafeCmd`, `core::board_link::msg::Msg`, `core::chat_input::cmd::Cmd`, `core::chat_input::cmd::News`, `core::chat_input::composer_msg::Msg`, `core::chat_input::pane::Msg`, `core::chat_input::window::Msg`, `core::conflicts::Cmd`, `core::conflicts::Found`, `core::conflicts::Msg`, `core::conflicts::News`, `core::conflicts::Side`, `core::conflicts::Version`, `core::conflicts::Versions`, `core::editor::Cmd`, `core::editor::Msg`, `core::editor::News`, `core::editor::Out`, `core::editor::kinds::Mode`, `core::editor::writer::pass::Pass`, `core::find::cmd::Cmd`, `core::find::cmd::WorkerCmd`, `core::find::msg::Out`, `core::fonts::Cmd`, `core::hold::Msg`, `core::images::Msg`, `core::jobs::Msg`, `core::jobs::Out`, `core::large::Cmd`, `core::large::Failure`, `core::large::News`, `core::large::Scan`, `core::large::Stamp`, `core::large::draft::Draft`, `core::large::draft::Saved`, `core::large::draft::Written`, `core::large::registry::Msg`, `core::large::view::View`, `core::library::msg::Cmd`, `core::library::msg::Msg`, `core::library::msg::News`, `core::library::out::Out`, `core::library::worktree::TreeAct`, `core::link::Msg`, `core::link::cmd::Cmd`, `core::link::cmd::News`, `core::meta::Meta`, `core::side_chats::Msg`, `core::side_chats::forks::Cmd`, `core::side_chats::forks::Told`, `core::tabs::Cmd`, `core::tabs::Msg`, `core::tabs::SessionMsg`, `core::tabs::whose::Files`, `core::tabs::whose::Msg`, `core::tabs::whose::Whose`, `core::terms_io::Msg`, `core::terms_io::News`, `core::terms_io::TermCmd`, `core::titles::TitleJob`, `core::transcript::Msg`, `core::transcript::ask::Choice`, `core::transcript::frozen::Frozen`, `core::transcript::frozen::Msg`, `core::transcript::laid::Laid`, `core::transcript::laid::Work`, `core::transcript::thread::Thread`, `core::transcript::threads::Threads`, `core::tree::msg::Msg`, `core::work::msg::Cmd`, `core::work::msg::Msg`, `core::work::msg::News`, `core::work::msg::Out`, `core::writes::msg::Cmd`, `core::writes::msg::News`)

### `tea_edges_through_the_root`

- `core/agent → core/codex_trust` (routed)
- `core/agent → core/docs` (routed)
- `core/agent → core/look` (routed)
- `core/agent → core/pointer` (routed)
- `core/agent → core/rekey` (routed)
- `core/agent → core/sound` (routed)
- `core/agent → core/status` (routed)
- `core/base_pick → core/docs` (routed)
- `core/base_pick → core/status` (routed)
- `core/codenav → core/agent` (routed)
- `core/codenav → core/docs` (routed)
- `core/codenav → core/look` (routed)
- `core/codenav → core/pointer` (routed)
- `core/codenav → core/status` (routed)
- `core/codex_trust → core/agent` (routed)
- `core/codex_trust → core/status` (routed)
- `core/copies → core/status` (routed)
- `core/docs → core/agent` (routed)
- `core/docs → core/base_pick` (routed)
- `core/docs → core/codenav` (routed)
- `core/docs → core/look` (routed)
- `core/docs → core/status` (routed)
- `core/key_seq → core/agent` (routed)
- `core/key_seq → core/codenav` (routed)
- `core/key_seq → core/codex_trust` (routed)
- `core/key_seq → core/docs` (routed)
- `core/key_seq → core/help` (routed)
- `core/key_seq → core/link_open` (routed)
- `core/key_seq → core/look` (routed)
- `core/key_seq → core/status` (routed)
- `core/key_seq → core/version` (routed)
- `core/leaving → core/agent` (routed)
- `core/leaving → core/docs` (routed)
- `core/leaving → core/status` (routed)
- `core/link_open → core/agent` (routed)
- `core/link_open → core/codenav` (routed)
- `core/link_open → core/docs` (routed)
- `core/link_open → core/look` (routed)
- `core/link_open → core/status` (routed)
- `core/look → core/agent` (routed)
- `core/look → core/docs` (routed)
- `core/look → core/help` (routed)
- `core/look → core/sound` (routed)
- `core/look → core/status` (routed)
- `core/pointer → core/agent` (routed)
- `core/pointer → core/codenav` (routed)
- `core/pointer → core/docs` (routed)
- `core/pointer → core/link_open` (routed)
- `core/pointer → core/look` (routed)
- `core/pointer → core/status` (routed)
- `core/rekey → core/help` (routed)
- `core/rekey → core/status` (routed)
- `core/sound → core/status` (routed)
- `core/syntax_ask → core/agent` (routed)
- `core/syntax_ask → core/docs` (routed)
- `core/syntax_ask → core/look` (routed)
- `core/syntax_ask → core/status` (routed)
- `core/version → core/agent` (routed)
- `core/version → core/docs` (routed)
- `core/version → core/status` (routed)
- `core/watch_limit → core/agent` (routed)
- `core/watch_limit → core/status` (routed)

### `governance_exceptions`

- `numbers.frame_reads` (issue 160)
- `numbers.model_cells` (issue 160)
- `numbers.model_changers` (issue 160)
- `numbers.parent_doors` (by design 2026-12-16)
- `numbers.test_arrange` (issue 160)
- `numbers.graph_component_cycle_cut` (issue 187)
- `numbers.graph_core_cross_edges` (issue 187)
- `numbers.graph_cross_edges` (by design 2026-12-13)
- `numbers.graph_foreign_reads` (by design 2026-12-13)
- `numbers.graph_split_structs` (by design 2026-12-13)
- `numbers.graph_top_cycle_cut` (issue 188)
- `numbers.tea_components_without_alone_test` (issue 187)
- `numbers.tea_components_without_shape` (issue 187)
- `numbers.tea_edges_past_the_parent` (issue 187)
- `numbers.tea_edges_through_the_root` (issue 301)
- `numbers.tea_flat_messages` (issue 187)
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
- `external_programs.src/agent/acp.rs` (by design 2026-11-20)
- `external_programs.src/agent/api/cli.rs` (by design 2026-11-20)
- `external_programs.src/bin/` (by design 2026-11-20)
- `external_programs.src/board/mod.rs` (by design 2026-11-20)
- `external_programs.src/board/tools_posts.rs` (by design 2026-11-20)
- `external_programs.src/docs/disk.rs` (by design 2026-11-20)
- `external_programs.src/lsp/programs.rs` (by design 2026-12-10)
- `external_programs.src/lsp/session.rs` (by design 2026-12-10)
- `external_programs.src/main.rs` (by design 2026-11-20)
- `external_programs.src/runtime/music/output.rs` (by design 2026-11-20)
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
