# The type graph of the app

Written by `crates/zendo-checks/tests/governance/app_graph.rs` with `ZENDO_UPDATE_GRAPH=1` (ADR 0040); do not change it by hand. The test compares the summary with the code, and `tests/graph-baseline.toml` holds the numbers that only go down; a key marked information has no number there, and its items are shown only (ADR 0048). The full graph `tests/app-graph.dot` is for reading as text and for diffs; it has hundreds of clusters, Graphviz does not render it, and no test compares it, so only a run with `ZENDO_UPDATE_GRAPH=1` keeps it current. `tests/app-graph-top.dot` has one node per top module or core component, renders, and the test compares it whole, as the summary.

## Summary

<!-- summary -->
| Key | Count |
| --- | ---: |
| `graph_cross_edges` | 1203 |
| `graph_core_cross_edges` | 631 |
| `graph_split_structs` | 55 |
| `graph_foreign_reads` (information) | 527 |
| `graph_core_to_io` | 0 |
| `graph_public_model_fields` | 139 |
| `graph_decisions_outside_owner` | 258 |
| `graph_platform_to_pillar` | 151 |
| `graph_shared_models_and_decisions` | 0 |
| `graph_root_fan_out` | 44 |
| `graph_pillar_loose_parts_agent` | 0 |
| `graph_pillar_loose_parts_codenav` | 0 |
| `graph_pillar_loose_parts_docs` | 0 |
| `graph_pillar_loose_parts_machine` | 0 |
| `graph_pillar_loose_parts_media` | 0 |
| `graph_pillar_loose_parts_screen` | 0 |
| `graph_pillar_lcom4_agent` (information) | 3 |
| `graph_pillar_lcom4_codenav` (information) | 1 |
| `graph_pillar_lcom4_docs` (information) | 3 |
| `graph_pillar_lcom4_machine` (information) | 4 |
| `graph_pillar_lcom4_media` (information) | 1 |
| `graph_pillar_lcom4_screen` (information) | 9 |
| `graph_component_cycle_cut` | 11 |
| `graph_top_cycle_cut` | 23 |
| `tea_components_without_shape` | 24 |
| `tea_edges_past_the_parent` (information) | 267 |
| `tea_components_without_alone_test` | 3 |
| `tea_runtime_past_update` | 0 |
| `tea_tests_past_update` | 0 |
| `tea_edges_through_the_root` | 60 |
| `governance_exceptions` | 87 |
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
    core[core] -->|239| keys[keys]
    core[core] -->|5| responsiveness[responsiveness]
    core[core] -->|367| text[text]
    docs[docs] -->|3| atomic[atomic]
    docs[docs] -->|13| core[core]
    docs[docs] -->|2| repo[repo]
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
    main[main] -->|37| setup[setup]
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
    runtime[runtime] -->|445| core[core]
    runtime[runtime] -->|22| docs[docs]
    runtime[runtime] -->|14| keys[keys]
    runtime[runtime] -->|4| lsp[lsp]
    runtime[runtime] -->|2| procs[procs]
    runtime[runtime] -->|3| repo[repo]
    runtime[runtime] -->|2| session[session]
    runtime[runtime] -->|32| setup[setup]
    runtime[runtime] -->|4| telemetry[telemetry]
    runtime[runtime] -->|53| text[text]
    session[session] -->|21| core[core]
    session[session] -->|1| mcp[mcp]
    session[session] -->|1| setup[setup]
    session[session] -->|4| text[text]
    setup[setup] -->|3| agent[agent]
    setup[setup] -->|28| atomic[atomic]
    setup[setup] -->|72| core[core]
    setup[setup] -->|6| docs[docs]
    setup[setup] -->|7| keys[keys]
    setup[setup] -->|5| lsp[lsp]
    setup[setup] -->|6| repo[repo]
    setup[setup] -->|2| runtime[runtime]
    setup[setup] -->|9| text[text]
    telemetry[telemetry] -->|3| core[core]
    telemetry[telemetry] -->|1| setup[setup]
    text[text] -->|15| core[core]
    text[text] -->|10| keys[keys]
```

## Components of `src/core`

```mermaid
graph LR
    agent[agent] -->|10| board_link[board_link]
    agent[agent] -->|6| chat_input[chat_input]
    agent[agent] -->|7| composer[composer]
    agent[agent] -->|5| hold[hold]
    agent[agent] -->|7| images[images]
    agent[agent] -->|10| jobs[jobs]
    agent[agent] -->|15| link[link]
    agent[agent] -->|6| names[names]
    agent[agent] -->|6| root[root]
    agent[agent] -->|43| shared[shared]
    agent[agent] -->|10| side_chats[side_chats]
    agent[agent] -->|7| terms_io[terms_io]
    agent[agent] -->|6| titles[titles]
    agent[agent] -->|15| transcript[transcript]
    agent_log[agent_log] -->|2| shared[shared]
    background[background] -->|6| shared[shared]
    base_pick[base_pick] -->|3| shared[shared]
    board_link[board_link] -->|12| shared[shared]
    chat_input[chat_input] -->|17| composer[composer]
    chat_input[chat_input] -->|17| shared[shared]
    codenav[codenav] -->|4| comments[comments]
    codenav[codenav] -->|4| hover[hover]
    codenav[codenav] -->|16| lsp[lsp]
    codenav[codenav] -->|7| nav[nav]
    codenav[codenav] -->|3| occ[occ]
    codenav[codenav] -->|19| shared[shared]
    composer[composer] -->|34| shared[shared]
    conflicts[conflicts] -->|8| shared[shared]
    docs[docs] -->|12| conflicts[conflicts]
    docs[docs] -->|19| editor[editor]
    docs[docs] -->|10| find[find]
    docs[docs] -->|6| large[large]
    docs[docs] -->|19| library[library]
    docs[docs] -->|5| logs[logs]
    docs[docs] -->|5| root[root]
    docs[docs] -->|30| shared[shared]
    docs[docs] -->|11| tabs[tabs]
    docs[docs] -->|12| tree[tree]
    docs[docs] -->|8| work[work]
    docs[docs] -->|18| writes[writes]
    editor[editor] -->|33| shared[shared]
    find[find] -->|34| shared[shared]
    hover[hover] -->|14| shared[shared]
    jobs[jobs] -->|5| meta[meta]
    jobs[jobs] -->|6| recaps[recaps]
    jobs[jobs] -->|4| reviews[reviews]
    jobs[jobs] -->|4| shared[shared]
    large[large] -->|26| shared[shared]
    library[library] -->|2| peek[peek]
    library[library] -->|51| shared[shared]
    link[link] -->|12| shared[shared]
    link_open[link_open] -->|5| shared[shared]
    look[look] -->|9| fonts[fonts]
    look[look] -->|7| picker[picker]
    lsp[lsp] -->|23| shared[shared]
    media[media] -->|5| attention[attention]
    media[media] -->|6| music[music]
    names[names] -->|4| shared[shared]
    nav[nav] -->|3| comments[comments]
    nav[nav] -->|3| hover[hover]
    nav[nav] -->|3| occ[occ]
    nav[nav] -->|10| shared[shared]
    occ[occ] -->|8| shared[shared]
    peek[peek] -->|7| shared[shared]
    pointer[pointer] -->|4| shared[shared]
    recaps[recaps] -->|3| shared[shared]
    rekey[rekey] -->|4| shared[shared]
    reviews[reviews] -->|1| shared[shared]
    root[root] -->|145| agent[agent]
    root[root] -->|5| agent_log[agent_log]
    root[root] -->|6| background[background]
    root[root] -->|11| base_pick[base_pick]
    root[root] -->|4| chat_input[chat_input]
    root[root] -->|21| codenav[codenav]
    root[root] -->|12| codex_trust[codex_trust]
    root[root] -->|30| composer[composer]
    root[root] -->|9| conflicts[conflicts]
    root[root] -->|5| copies[copies]
    root[root] -->|160| docs[docs]
    root[root] -->|99| editor[editor]
    root[root] -->|12| find[find]
    root[root] -->|6| help[help]
    root[root] -->|7| hold[hold]
    root[root] -->|17| jobs[jobs]
    root[root] -->|6| key_seq[key_seq]
    root[root] -->|2| large[large]
    root[root] -->|48| library[library]
    root[root] -->|11| link_open[link_open]
    root[root] -->|2| logs[logs]
    root[root] -->|34| look[look]
    root[root] -->|17| media[media]
    root[root] -->|4| meta[meta]
    root[root] -->|4| names[names]
    root[root] -->|21| pointer[pointer]
    root[root] -->|6| recaps[recaps]
    root[root] -->|21| rekey[rekey]
    root[root] -->|5| reviews[reviews]
    root[root] -->|541| shared[shared]
    root[root] -->|9| side[side]
    root[root] -->|26| side_chats[side_chats]
    root[root] -->|12| status[status]
    root[root] -->|8| syntax_ask[syntax_ask]
    root[root] -->|9| tabs[tabs]
    root[root] -->|15| terms_io[terms_io]
    root[root] -->|12| tips[tips]
    root[root] -->|7| titles[titles]
    root[root] -->|72| transcript[transcript]
    root[root] -->|11| tree[tree]
    root[root] -->|11| version[version]
    root[root] -->|11| watch_limit[watch_limit]
    root[root] -->|4| whose[whose]
    root[root] -->|7| work[work]
    root[root] -->|9| writes[writes]
    side_chats[side_chats] -->|8| shared[shared]
    tabs[tabs] -->|13| shared[shared]
    tabs[tabs] -->|6| whose[whose]
    terms_io[terms_io] -->|19| shared[shared]
    titles[titles] -->|3| shared[shared]
    transcript[transcript] -->|48| shared[shared]
    tree[tree] -->|15| shared[shared]
    whose[whose] -->|3| shared[shared]
    work[work] -->|11| shared[shared]
    writes[writes] -->|6| shared[shared]
```

## Component tree

Read it before you add or move a component: each component of `src/core` under its parent, with its model, its messages and its out-messages. The parent of a component is the deepest component that holds a model of it in a field; a component that no other one holds is a child of the root.

- **root**: model `App`, `ChatView`, `Ending`, `Held`, `Leaving`, `Overlays`, `StepWait`, `TabRun`, `Waits`; messages `Msg`, `StepMsg`, `WaitMsg`; out-messages `Out`, `StepOut`, `WaitOut`; parent none
  - **agent**: model `Agent`; messages `Msg`; out-messages `InputOut`, `Out`; parent `root`
    - **board_link**: model `BoardLink`; messages `Msg`; out-messages `Out`; parent `agent`
    - **chat_input**: model `ChatPane`; messages `Msg`; out-messages `Out`; parent `agent`
      - **composer**: model `Composer`, `Tools`; messages `EditMsg`, `Msg`; out-messages `EditOut`, `Out`; parent `chat_input`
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
  - **background**: model `Background`; messages `Msg`; out-messages `Out`; parent `root`
  - **base_pick**: model `BasePick`; messages `Msg`; out-messages `Out`; parent `root`
  - **codenav**: model `CodeNav`; messages `Msg`; out-messages `Out`; parent `root`
    - **lsp**: model `Lsp`; messages `Msg`; out-messages `Out`; parent `codenav`
    - **nav**: model `Nav`; messages `Msg`; out-messages `Out`; parent `codenav`
      - **comments**: model `Comments`; messages `Msg`; out-messages `Out`; parent `nav`
      - **hover**: model `Hover`; messages `Msg`; out-messages `Out`; parent `nav`
      - **occ**: model `Occ`; messages `Msg`; out-messages `Out`; parent `nav`
  - **codex_trust**: model `CodexTrust`; messages `Msg`; out-messages `Out`; parent `root`
  - **copies**: model `Copies`; messages `Msg`; out-messages `Out`; parent `root`
  - **docs**: model `Docs`; messages `FieldMsg`, `Msg`, `PlainMsg`; out-messages `Out`; parent `root`
    - **conflicts**: model `Conflicts`; messages `Msg`; out-messages `Out`; parent `docs`
    - **editor**: model `Document`, `Writer`; messages `Msg`, `PlainMsg`; out-messages `Out`; parent `docs`
    - **find**: model `Find`, `Symbols`; messages `Msg`; out-messages `Out`; parent `docs`
    - **large**: model `LargeDocs`; messages `Msg`; out-messages `Out`; parent `docs`
    - **library**: model `Library`; messages `Msg`; out-messages `Out`; parent `docs`
      - **peek**: model `Peek`; messages `Msg`; out-messages none; parent `library`
    - **logs**: model `Logs`; messages `Msg`; out-messages `Out`; parent `docs`
    - **tabs**: model `Tabs`; messages `Msg`, `SessionMsg`; out-messages `Out`; parent `docs`
      - **whose**: model `Classes`; messages `Msg`; out-messages none; parent `tabs`
    - **tree**: model `FileTree`; messages `Msg`; out-messages `Out`; parent `docs`
    - **work**: model `Work`; messages `Msg`; out-messages `Out`; parent `docs`
    - **writes**: model `Writes`; messages `Msg`; out-messages `Out`; parent `docs`
  - **help**: model `KeyHelp`; messages `Msg`; out-messages none; parent `root`
  - **key_seq**: model `KeySeq`; messages `Msg`; out-messages none; parent `root`
  - **link_open**: model `LinkOpen`; messages `Msg`; out-messages `Out`; parent `root`
  - **look**: model `Look`; messages `Msg`; out-messages `Out`; parent `root`
    - **fonts**: model `FontTip`; messages `Msg`; out-messages `Out`; parent `look`
    - **picker**: model `ThemePicker`; messages `Msg`; out-messages `Out`; parent `look`
  - **media**: model `Sound`; messages `Msg`; out-messages `Out`; parent `root`
    - **attention**: model `Attention`; messages `Msg`; out-messages `Out`; parent `media`
    - **music**: model `Music`; messages `Msg`; out-messages `Out`; parent `media`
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
| `runtime::platform::driver::Driver` | 78 | 0 | 1.00 |
| `core::docs::Docs` | 77 | 93 | 0.45 |
| `core::agent::Agent` | 71 | 73 | 0.49 |
| `core::docs::editor::writer::Writer` | 49 | 4 | 0.92 |
| `core::docs::library::Library` | 42 | 2 | 0.95 |
| `core::agent::chat_input::composer::Composer` | 39 | 4 | 0.91 |
| `text::markdown::kept::Kept` | 39 | 18 | 0.68 |
| `core::docs::find::Find` | 35 | 4 | 0.90 |
| `core::app::App` | 34 | 168 | 0.17 |
| `runtime::platform::executor::Executor` | 34 | 6 | 0.85 |
| `core::codenav::CodeNav` | 32 | 7 | 0.82 |
| `core::codenav::lsp::Lsp` | 32 | 1 | 0.97 |
| `runtime::platform::services::Services` | 32 | 2 | 0.94 |
| `core::app::msg::Msg` | 28 | 25 | 0.53 |
| `core::app::cmd::Cmd` | 27 | 60 | 0.31 |
| `core::docs::large::owner::Large` | 27 | 2 | 0.93 |
| `core::agent::Msg` | 25 | 65 | 0.28 |
| `core::agent::chat_input::pane::ChatPane` | 25 | 1 | 0.96 |
| `core::shared::tree::Tree` | 24 | 1 | 0.96 |
| `core::agent::terms_io::terminals::Terminals` | 23 | 2 | 0.92 |

## Cohesion of the top modules

| Group | Cohesion | Inner | All | Leaving edges by target |
| --- | ---: | ---: | ---: | --- |
| `mcp` | 0.00 | 0 | 10 | board: Ctx, Journal, board::fn, board::schema::fn, board::tools::fn; core/shared: core::shared::fn; core/side_chats: core::agent::side_chats::names::fn; core/transcript: core::agent::transcript::thread::fn; setup: setup::exe::fn; text: text::session_ids::fn |
| `main` | 0.08 | 6 | 79 | atomic: atomic::lock::fn; board: Journal, Watch, board::fn, board::watch::fn; core/root: App, Config, Config.agent_env, Config.notes_repo, Config.offline, Config.root, Config.user_config, Machine, core::app::info::fn, core::app::new::fn, core::app::query::fn; core/shared: AgentEnv, AgentEnv.off, AgentEnv.problems, AgentEnv.untrusted, NotesRepo, Settings, core::shared::codex_home::fn; keys: keys::fn; mcp: mcp::fn; repo: Limits, repo::fn; runtime: Restore, Start, runtime::codenav::lsp_client::fn, runtime::platform::clock::fn, runtime::platform::exit::fn, runtime::platform::fn, runtime::platform::syntax_load::fn, runtime::platform::terminal::fn, runtime::platform::terminal::modes::fn, runtime::platform::terminal::start::fn; setup: Answers, Command, DoctorFlags, Layered.cfg, Owner, Paths, Syncer, Terminal, UserConfig, UserConfig.highlight, setup::answers::fn, setup::config::agent_env::fn, setup::config::fn, setup::config::layers::fn, setup::config::move_old::fn, setup::config::notes::fn, setup::config::paths::fn, setup::config::settings_read::fn, setup::config::trust::fn, setup::doctor::checks::fn, setup::doctor::fonts::fn, setup::doctor::notes::fn, setup::doctor::off::fn, setup::doctor::project::fn, setup::doctor::setup::fn, setup::doctor::upgrade::fn, setup::doctor::version::fn, setup::exe::fn, setup::fonts::fn, setup::fonts::recipe::fn, setup::state::fn, setup::sync::fn; tea_demo: tea_demo::runtime::fn; telemetry: Telemetry; text: text::session_ids::fn, text::zendo_dir::fn |
| `board` | 0.39 | 18 | 46 | atomic: atomic::fn; core/shared: Event, How, Kind, Lease.live, Line, Msg, Msg.kind, Post, Post.repo, PostState, PostState.end, PostState.post, SessionInfo, State, State.channels_of, State.choice, State.claimed, State.live_posts, State.msgs, Status, core::shared::board::compact::fn, core::shared::board::fn, core::shared::fn; procs: procs::fn; text: text::session_ids::fn |
| `procs` | 0.40 | 2 | 5 | core/shared: Proc |
| `docs` | 0.40 | 19 | 47 | atomic: atomic::in_place::fn, atomic::lock::fn; core/shared: Note, Opened, RecapInput, Scan, Scan.named, Scan.notes, Scan.root, Source, Structure, Structure.entries, StructureNow, core::shared::structure::fn; repo: repo::fn; text: Hue, Ink, Row, Tone, text::find_member::fn, text::fnv::fn, text::ink::fn, text::markdown::wrap::fn, text::worktree::fn |
| `runtime` | 0.43 | 462 | 1075 | agent: AgentHandle, LightAsk, agent::api::ask::fn, agent::api::fn, agent::fn; atomic: Locked, Step, atomic::fn, atomic::in_place::fn, atomic::lock::fn, atomic::stop::fn; board: Beat, Journal, Place, board::fn; core/agent: Cmd, Msg, Sub; core/agent_log: Cmd, Msg; core/attention: Msg, SafeCmd; core/background: Cmd, Msg; core/base_pick: Answer, Cmd, Found, Msg; core/board_link: BoardAsk, BoardWatch, BoardWatch.clone, BoardWatch.dir, BoardWatch.posts, BoardWatch.repo, BoardWatch.sessions, Cmd, Msg; core/chat_input: Cmd, News, News.into; core/codenav: Cmd, Sub; core/codex_trust: Cmd, Msg, Question, Told; core/composer: Msg; core/conflicts: Cmd, Cmd.path, Found, News, News.into, Side, Version, Version.hash, Versions, Versions.backup, Versions.file; core/copies: Cmd, Msg; core/docs: Cmd, Docs.moves_waiting, Docs.texts_in_no_file, Docs.writes, Docs.writes_held_by_moves, EditorPlain, FindPlain, LibraryPlain, News, PlainMsg, TreePlain, WorkPlain; core/editor: Cmd, Msg, News, News.into, PlainMsg; core/find: Cmd, News, WorkerCmd; core/fonts: Cmd, Font, Msg, SafeCmd; core/jobs: Cmd, Msg, Msg.into; core/large: Base, Base.block, Check, Check.block, Check.first, Check.stamp, Check.sums, Cmd, Draft, Failure, News, News.into, Saved, Scan, Scan.index, Scan.stamp, Scan.sums, Stamp, Stamp.file, Stamp.len, Written; core/library: Cmd, Msg, News, News.into; core/link: Cmd, Find, Find.env, Find.hints, Find.kind, Find.names, News, Question; core/link_open: Cmd, CodeLine.every, CodeLine.hashes, CodeLine.lang, CodeLine.line, LinkAsk, LinkAsk.dirs, LinkAsk.doc, LinkAsk.found, LinkAsk.notes, News, Opening; core/look: Cmd, SafeCmd; core/lsp: Key.checkout, Key.language, Looked, LspCmd, News, Run, Run.clone, Run.key, Wanted, Wanted.command, Wanted.limits, Wanted.options, Wanted.run; core/media: Cmd, SafeCmd; core/music: Cmd, Msg, Output; core/pointer: Cmd, Msg; core/rekey: Cmd, FloatButton, KeyTarget, KeyTarget.action, KeyTarget.pane, KeysNow, Msg; core/root: App, Caret, Caret.block, Caret.color, Cmd, Config, Config.agent_env, Config.root, Config.user_config, Leaving.pgids, Machine, Msg, Own, PasteInto, Pointed, SafeCmd, Saved, Sub, Target, Task, Under, core::app::fit::fn, core::app::lsp::fn, core::app::new::fn, core::app::query::fn, core::app::side_info::fn, core::app::step::fn, core::app::sub::fn, core::app::wake::fn, core::ui::caret::fn; core/shared: AgentEnv.sources, Api, Ask, Ask.text, At, At.instant, At.local, AtBase, AtBase.said, AtBase.text, BaseHash, BaseSaid, BaseSaid.unread, Change, ChangeKind, Cmd, DirAsk, Event, FileOp, FileRequest, FindRules, Focus, Hit, Hit.count, Hit.exact, Hit.snippets, How, Language, LogFailure, Look, Look.branches, Look.clone, Look.exist, Look.notes, Look.number, Look.open, Look.root, Look.sessions, Look.stamp, Made, Note, Out, OwnText.made, Refusal, Rev, Scan, Scan.clone, Scan.root, Scan.want, Scanned, Scanned.against, Scanned.changes, Scanned.scan, Scanned.with_made, Seen, Setting, Sized, Snippet, Source, Sources, Sources.profile, Stamp, Ticket, View, Visible, Waiting, Want, Wrap; core/side_chats: Cmd, ForkEdit.blind, ForkEdit.paths, ForkEdit.tree, Told, Told.into; core/status: Msg; core/syntax_ask: Cmd, Msg; core/tabs: Cmd, News, News.into; core/terms_io: Msg, News, TermCmd; core/tips: Cmd, Msg; core/transcript: Msg; core/tree: Cmd, Msg, News, News.into; core/version: Msg; core/watch_limit: Msg; core/whose: Facts, Files, Files.checkout, Files.tabs, Nested; core/work: Cmd, Diffed, News, News.into; core/writes: Cmd, News, View.failed, View.running, Writes.view; docs: Bases, Bases.dirs, Bases.doc, Bases.home, Bases.notes, Delta.added, Delta.is_empty, Delta.removed, docs::delta::fn, docs::disk::fn, docs::link_find::fn, docs::notes::fn, docs::search_lines::fn, docs::structure::fn, docs::tree::fn, docs::tree::worktree::fn; keys: KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MediaKeyCode, ModifierKeyCode, MouseButton, MouseEvent, MouseEvent.column, MouseEvent.kind, MouseEvent.modifiers, MouseEvent.row, MouseEventKind, Pane.name; lsp: Start, lsp::detect::fn, lsp::session::fn; procs: procs::fn; repo: repo::fn; session: Resume, Sessions, Sessions.finish, Sessions.news, Sessions.notify, Sessions.open, Sessions.open_shell, Sessions.paste, Sessions.printed, Sessions.put, Sessions.screens, Sessions.scroll, Sessions.size, Sessions.stop_all, Sessions.tell, Sessions.text, Sessions.watch, Sessions.write; setup: Answers, Layered.cfg, Recipes, Syncer, System, UserConfig, UserConfig.find, UserConfig.highlight, UserConfig.keymap, UserConfig.keymap_in, UserConfig.tips, setup::codex_trust::fn, setup::config::agent_env::fn, setup::config::file_choice::fn, setup::config::fn, setup::config::keys_write::fn, setup::config::layers::fn, setup::config::lsp_choice::fn, setup::config::paths::fn, setup::fonts::catalog::fn, setup::fonts::fn, setup::fonts::recipe::fn, setup::logs::fn, setup::state::fn, setup::sync::git::fn; telemetry: Telemetry, Telemetry.finish, Telemetry.finish_until, Telemetry.record, Telemetry.tick; text: CodeKinds, CodeKinds.clone, CodeKinds.is_code, Config, DateFormat, Decor, DeltaText.label, DeltaText.new, DeltaText.old, DeltaText.rel, Diff, DiffAsk, DiffAsk.key, DiffAsk.label, DiffAsk.new, DiffAsk.old, DiffAsk.path, DiffAsk.width, Edits.apply, Engine, Engine.into_report, Filled, Found, Highlight, Kept, LineIndex, LineIndex.block, LineIndex.bytes, LineIndex.push, LineIndex.shrink_to_fit, PathQuery, Read.bytes, Region, Selection, Selection.chat, Selection.region, Shared.clone, Syntaxes, Syntaxes.install, Target, text::answers::fn, text::code::fn, text::decor::run::fn, text::find_member::fn, text::fnv::fn, text::git_ref::fn, text::highlight::fn, text::link_ref::fn, text::markdown::fn, text::note_hash::fn, text::note_names::fn, text::osc52::fn, text::paths::fn, text::session_ids::fn, text::shared::fn, text::syntaxes::fn, text::windows::fn, text::worktree::fn, text::zendo_dir::fn |
| `responsiveness` | 0.53 | 8 | 15 | core/shared: Event, Trigger; keys: Pane, keys::actions::fn |
| `telemetry` | 0.60 | 6 | 10 | core/shared: Event, Event.wait, Trigger; setup: setup::config::paths::fn |
| `agent` | 0.61 | 48 | 79 | core/shared: Api, Api.effort, Api.env, Api.model, Api.path, Attachment, Choice, Cmd, Command, DiffView, Event, Kind, Pick, Question, ToolInfo, ToolState, core::shared::agent::attach::fn; mcp: mcp::fn; text: text::osc52::fn |
| `lsp` | 0.62 | 49 | 79 | core/shared: Access, Answer, CallItem, Cmd, Encoding, End, Event, Kind, Language, Language.name, Limits, Limits.initialize, Limits.stop, Occurrence, Place, Progress, Symbol, Token, Token.kind, Token.modifiers, core::shared::lsp::position::fn; procs: procs::fn |
| `session` | 0.68 | 58 | 85 | core/shared: Command, Fact, Message, News, Output, Snap, State, core::shared::session::fn; mcp: mcp::fn; setup: setup::exe::fn; text: text::codex_hooks::fn, text::hooks::fn, text::shell::fn, text::terminal::fn |
| `bin` | 0.71 | 10 | 14 | runtime: Restore, Writer, runtime::platform::terminal::modes::fn, runtime::platform::tty::fn |
| `setup` | 0.77 | 470 | 608 | agent: AgentHandle, agent::fn; atomic: Locked, atomic::fn, atomic::in_place::fn, atomic::lock::fn, atomic::update::fn; core/shared: AgentEnv, AgentEnv.agents_error, AgentEnv.clone, AgentEnv.off, AgentEnv.problems, AgentEnv.profile, AgentEnv.sources, AgentEnv.trusted, AgentEnv.untrusted, AgentEnv.vars, Choice, Cmd, Entry, Entry.off, Entry.on, Event, FindConfig, Kind, Language, Language.command, Language.install, Language.name, Listed.choice, Listed.through, NotesRepo, NotesRepo.machine, NotesRepo.path, NotesRepo.serialize, NotesRepo.sync_seconds, Profile, Profile.dir, Profile.entry, Profile.package, Profile.version, RepoFile, RepoFile.allowed, RepoFile.home, RepoFile.root, RepoFile.user, Setting, Settings, Sources, Sources.profile, Sources.repo, State, Structure, Structure.entries, core::shared::find_rules::problems::fn, core::shared::lsp::choice::fn, core::shared::lsp::entry::fn, core::shared::profile::fn, core::shared::settings::fn; core/version: core::machine::version::fn; docs: Issue, Report.issues, Report.parsed, docs::delta::fn, docs::structure::check::fn, docs::structure::fn; keys: KeySeq, KeySpec, Keymap, Pane; lsp: Programs, Server, System, lsp::detect::fn; repo: Limits, repo::fn; runtime: runtime::media::music::fn, runtime::platform::syntax_load::fn; text: Config, Loglets, text::answers::fn, text::codex_hooks::fn, text::zendo_dir::fn |
| `core` | 0.90 | 5560 | 6171 | keys: Clash, Key, KeyCode, KeyEvent, KeyEvent.code, KeyEvent.kind, KeyEvent.modifiers, KeyEventKind, KeyModifiers, KeyModifiers.contains, KeyModifiers.intersects, KeyModifiers.is_empty, KeySeq, KeySeq.label, KeySeq.spec, KeySpec, Keymap, Keymap.act, Keymap.first, Keymap.get, Keymap.get_or_plain, Keymap.has_default_key, Keymap.hint, Keymap.key, Keymap.keys_of, Keymap.legacy, MouseButton, MouseEvent, MouseEventKind, Pane, Pane.name, keys::act::resolve::fn, keys::actions::fn, keys::free::fn, keys::seq::fn; responsiveness: Responsiveness, Responsiveness.drawn, Responsiveness.end, Responsiveness.framed, Responsiveness.frames, Responsiveness.input, Responsiveness.ran, Responsiveness.take, Stamp, Work; text: Annotation, Ask, BlockState, BlockView, BlockView.above, BlockView.code, BlockView.line, BlockView.line_rows, BlockView.lines, BlockView.row, BlockView.rows, BlockView.src, BlockView.starts, BlockView.state, BlockView.text, Code, Code.paint, CodeKinds, CodeKinds.is_code, DateFormat, DateKey, Decor, Decor.diff, Decor.is_empty, DeltaText, DiffAsk, DiffAsk.key, Dir, DocLog, Editor, Editor.after, Editor.anchor, Editor.as_own_document, Editor.backspace, Editor.clear_text, Editor.clone, Editor.col, Editor.commit, Editor.cursor_visual, Editor.date, Editor.delete, Editor.delete_selection_or, Editor.dirty, Editor.enter, Editor.external_next, Editor.flush, Editor.in_fence, Editor.is_empty, Editor.keep_external, Editor.left, Editor.lines, Editor.logged_again, Editor.move_to_end, Editor.on_edge, Editor.opens_fence, Editor.resume, Editor.right, Editor.row, Editor.segments, Editor.select_with, Editor.selected_text, Editor.selection, Editor.set_line, Editor.slashes_to_date, Editor.spare_wanted, Editor.take, Editor.take_spare, Editor.text, Editor.touched_since, Editor.trim_text_end, Editor.type_over, Editor.type_str, Editor.version, Editor.vertical, Editor.want_x, Edits, Edits.edited, Edits.lines, Edits.memory, Edits.replace, Field, Field.chars, Field.cursor, Field.is_empty, Field.key, Field.paste, Field.replace_at, Field.set, Field.starts_with, Field.strip_prefix, Field.text, Field.trim, Found, Found.end, Found.start, Found.target, Highlight, Hue, Ink, Kept, Kept.anchor_rows, Kept.annotate, Kept.block_of_line, Kept.blocks_in, Kept.comment, Kept.is_code, Kept.live, Kept.remade, Kept.renders, Kept.reserve, Kept.totals, Kept.view, Kind, Line, LineIndex, LineIndex.block, LineIndex.lines, Lit, Live, Live.block, Live.cursor, Live.gain, Live.line, Live.row, Live.rows, Live.words, Live.words_before, Loglet, Loglets, Loglets.text, Mark, PathQuery, Piece, Place, Range, Read, Read.bytes, Read.kind, Refused, Region, Remade, Remade.from, Remade.number, Remade.to, Rendered.code, Rendered.lines, Rendered.rows, Rendered.starts, Rendered.words, Row, Row.clock, Row.fill, Row.filled, Row.text, Selection, Selection.anchor, Selection.chat, Selection.head, Selection.rect, Selection.region, Shape, Shape.budget, Shared, Shared.as_bytes, Shared.clone, Shared.contains, Shared.len, Shared.place, Shared.split_whitespace, SharedLog, SoftStop, SoftStop.step, Target, Tone, Typed, Windows, Windows.first_reads, Windows.held, text::align::fn, text::answers::fn, text::boxtable::fn, text::code::fn, text::codex_hooks::fn, text::counts::fn, text::decor::fn, text::edit::fn, text::editor::fn, text::find_member::fn, text::fnv::fn, text::git_ref::fn, text::ink::fn, text::link_ref::fn, text::markdown::blocks::fn, text::markdown::code::fn, text::markdown::fn, text::markdown::split::fn, text::markdown::themed::fn, text::markdown::wrap::fn, text::memo::fn, text::merge3::fn, text::note_hash::fn, text::note_names::fn, text::paths::fn, text::select::fn, text::session_ids::fn, text::shell::fn, text::terminal::fn, text::windows::fn, text::worktree::fn, text::zendo_dir::fn |
| `atomic` | 0.94 | 16 | 17 | setup: setup::config::paths::fn |
| `text` | 0.95 | 518 | 543 | core/shared: FindRules, Theme, Theme.acc, Theme.acc2, Theme.add, Theme.bg, Theme.del, Theme.dim, Theme.fg, Theme.line, Theme.panel, Theme.sel, Verdict, core::shared::fn, core::shared::ink::fn, core::shared::theme::fn; keys: KeyCode, KeyEvent, KeyEvent.code, KeyEvent.modifiers, KeyModifiers, KeyModifiers.contains, KeyModifiers.intersects, MouseButton, MouseEvent, MouseEvent.column, MouseEvent.kind, MouseEvent.modifiers, MouseEvent.row, MouseEventKind |
| `keys` | 1.00 | 74 | 74 |  |
| `repo` | 1.00 | 1 | 1 |  |
| `tea_demo` | 1.00 | 338 | 338 |  |

## Cohesion of the components of `src/core`

| Group | Cohesion | Inner | All | Leaving edges by target |
| --- | ---: | ---: | ---: | --- |
| `codenav` | 0.16 | 10 | 64 | core/comments: Msg, Out, Seen; core/hover: Msg, Out; core/lsp: Held, Key, Lsp, Lsp.ready, Lsp.running, Lsp.serves, Lsp.state, Lsp.view, Lsp.wake_at, Lsp.wants_text, LspCmd, Msg, News, Other, Out, Seen, State, View.indexing, View.server, Want, Wanted; core/nav: Landed, Msg, Nav, Nav.hover_due_at, Nav.occ_due_at, Nav.view, Nav.waits, Out, View.hover, View.marks; core/occ: Msg, Out; core/shared: Answer, At, At.from, At.line, Here, Kind, Language, Mark, Name, Place.column, Place.line, Place.path, Shown, Shows, Spot, Spot.doc, Symbol, Symbol.item, Symbol.name, Symbol.place; text: Row |
| `peek` | 0.22 | 2 | 9 | core/shared: Latest, Latest.cancel, Latest.edit, Latest.resolve, Latest.start, Latest.value, Note, Other, Ticket |
| `agent` | 0.22 | 44 | 197 | core/board_link: BoardLink, BoardLink.holds, BoardLink.opened, BoardLink.watch, BoardWatch, Cmd, Msg, Out, Session, core::agent::board_link::fn; core/chat_input: ChatPane, ChatPane.at_open, ChatPane.chip_file, ChatPane.chip_files, ChatPane.chip_labels, ChatPane.chip_text, ChatPane.chip_window, ChatPane.chip_window_lines, ChatPane.chip_window_open, ChatPane.chip_window_rows, ChatPane.chip_window_scroll, ChatPane.context_about, ChatPane.date_open, ChatPane.doc_selected, ChatPane.due_at, ChatPane.history_entry, ChatPane.in_code, ChatPane.input_blank, ChatPane.input_cursor, ChatPane.input_empty, ChatPane.input_rows, ChatPane.input_selected, ChatPane.input_selection, ChatPane.input_text, ChatPane.input_view, ChatPane.pick_rows, ChatPane.picks, ChatPane.sends_image, ChatPane.slash_commands, ChatPane.slash_open, ChatPane.tools_cursor, Cmd, Msg, News, Out; core/composer: AtKey, EditMsg, EditOut, Msg, Out; core/hold: Hold, Msg, Out, core::agent::hold::fn; core/images: ImageNames, Msg, Out, core::agent::images::fn; core/jobs: Cmd, Jobs, Jobs.asks_title, Jobs.has_no_job, Jobs.recap_at, Jobs.takes_job, Jobs.writes_recap_of, Msg, Out, RecapJob; core/link: AgentLink, AgentLink.api_pending, AgentLink.api_ready, AgentLink.asks, AgentLink.asks_title, AgentLink.cannot_fork, AgentLink.down, AgentLink.name, AgentLink.naming_off, AgentLink.ready, AgentLink.running, AgentLink.starting, AgentLink.takes_images, AgentLink.waits_since, Cmd, Msg, Need, News, Out, Question; core/names: Msg, Names, Out; core/root: ChatView, Msg, Out; core/shared: Api, Ask, At, At.instant, Attachment, Chip, ChipHead, Choice, Cmd, Event, InputDraft, InputView, Item, Kind, Message, Msg, Outgoing, Pick, Picks, Programs, Question, SavedChip, SessionInfo, State, Ticket, TitleJob, ToolInfo.error, ToolInfo.place, ToolUse, core::shared::fn; core/side_chats: Cmd, Msg, Out, Permission, SideChats, SideChats.fork_ids, SideChats.forks_of, SideChats.shown, Told, core::agent::side_chats::fn, core::agent::side_chats::names::fn; core/terms_io: Msg, News, Out, Said, TermCmd, Terminals, Terminals.born, Terminals.busy, Terminals.draw, Terminals.free_terminal, Terminals.full_screen, Terminals.pane_slot, Terminals.pid, Terminals.quit_waits, Terminals.result_text, Terminals.results, Terminals.running, Terminals.running_fork, Terminals.shown, Terminals.slot_of_fork, Terminals.state, Terminals.text, Terminals.zendo_id, core::agent::terms_io::fn; core/titles: Msg, Out, Titles; core/transcript: Msg, Out, Threads, Threads.any_busy, Threads.get, core::agent::transcript::fn, core::agent::transcript::thread::fn |
| `nav` | 0.24 | 6 | 25 | core/comments: Comments, Msg, Out; core/hover: Hover, Hover.due_at, Hover.shown, Msg, Out; core/occ: Msg, Occ, Occ.due_at, Occ.marks, Out; core/shared: CallItem, Kind, Mark, Shown, Spot |
| `chat_input` | 0.24 | 11 | 45 | core/composer: Composer, Composer.about, Composer.at, Composer.chips, Composer.cursor, Composer.dating, Composer.empty, Composer.has_context, Composer.history_entry, Composer.in_code, Composer.is_blank, Composer.rows, Composer.selected, Composer.selection, Composer.sends_image, Composer.shown, Composer.slash, Composer.text, Composer.tools, Composer.view, EditMsg, EditOut, Msg, Out, Slash.commands, Slash.hits, Slash.open, Slash.sel, Tools.cursor, Tools.doc_selected, core::agent::chat_input::composer::at::fn, core::agent::chat_input::composer::composer_edit::fn, core::agent::chat_input::composer::window::fn; core/shared: At, At.instant, Attachment, Chip, Chip.attach, ChipHead, Command, Command.description, Command.name, InputDraft, InputView, Opened, Picks, SavedChip, Ticket, core::shared::fn |
| `docs` | 0.27 | 62 | 230 | core/conflicts: Cmd, Cmd.path, Conflicts, Conflicts.holds, Conflicts.text_of_zendo, Conflicts.view, Msg, News, Out, Version, Versions, View; core/editor: Change, Cmd, Mode, Msg, News, Out, Pass, PlainMsg, Writer, Writer.asks_external, Writer.code_line_run, Writer.cursor_in, Writer.cursor_line_in, Writer.draw, Writer.draw_write, Writer.edit_anchor, Writer.edit_line, Writer.edit_selected_text, Writer.edit_want_x, Writer.float_error_in, Writer.float_failed, Writer.float_in, Writer.float_opened_in, Writer.float_rect_in, Writer.held_hash, Writer.held_lines, Writer.held_tags, Writer.held_text, Writer.held_version, Writer.highlight_asks_in, Writer.idle, Writer.last_edit_in, Writer.lines_in, Writer.path_in, Writer.read_comments, Writer.read_cursor, Writer.read_document_key, Writer.read_document_path, Writer.read_head_rows, Writer.read_last_row, Writer.read_line_count, Writer.read_place, Writer.read_places_in, Writer.read_places_moved_in, Writer.read_row_is_note, Writer.read_row_of_line, Writer.read_row_text, Writer.read_rows_current, Writer.read_same_text, Writer.read_scroll_in, Writer.read_seed, Writer.read_selection, Writer.read_selection_rows, Writer.read_selection_text, Writer.read_selects_in, Writer.read_selects_in_table, Writer.read_shows_comment, Writer.read_source_lines, Writer.read_to_shown, Writer.read_to_source, Writer.read_words, Writer.save_in, Writer.say_key, Writer.say_line_in, Writer.say_row_in, Writer.selection_in, Writer.text_in, Writer.text_place_in, Writer.text_selected_in, Writer.title_line_in, Writer.unsaved_of, Writer.version_in, Writer.writes_in, Writer.written_anchor_in, Writer.written_current_in, Writer.written_docs, Writer.written_live_in, Writer.written_moved_in, Writer.written_rows_in, Writer.written_words_in, core::docs::editor::read::fn, core::docs::editor::step::fn; core/find: Cmd, Find, Find.view, Msg, News, Out, View; core/large: Cmd, LargeDocs, LargeDocs.autosave_waits, LargeDocs.counted, LargeDocs.draw, LargeDocs.saving, LargeDocs.shows, LargeDocs.viewing, LargeDocs.warning, LargeDocs.writes, Msg, News, Out; core/library: Asked, Cmd, Cmd.in_order, Cmd.see_from, Cmd.ticket, Cmd.with_root, Library, Library.as_is, Library.body_of, Library.branch_at, Library.chosen, Library.complete_folder, Library.confirm_text, Library.current, Library.current_rel, Library.follows, Library.free_path, Library.head_moved, Library.in_root, Library.is_there, Library.last_look, Library.note_facts, Library.note_index, Library.notes_of_folder, Library.notes_rev, Library.open_in_repo, Library.open_note, Library.prompt_waits, Library.recap_next, Library.rule_stamps, Library.rules_for, Library.shared_body_of, Library.shows, Library.structure_warning, Library.tag_patterns, Library.templates, Library.text_of, Library.titles, Library.today, Library.view, Library.waiting_load, Library.words_for, Library.worktree_of, Msg, News, Out, View; core/logs: Kept, Kept.log, Kept.text, Logs, Logs.has, Logs.view, Msg, Out; core/root: Cmd, Task; core/shared: At, At.instant, At.local, Changed, Changed.notes, CodeRun, Draw, Facts, FileOp, FileRequest, LastDoc, Note, OwnText, Part, Save, Save.dirty, Sized, Theme, Ticket, Visible, Waiting, Waiting.file, Waiting.kept, Waiting.path, WrittenRows; core/tabs: Cmd, Msg, News, News.for_session, Out, SessionMsg, Tabs; core/tree: Cmd, FileTree, FileTree.base_name, FileTree.view, Msg, News, Note, Open, Out, View; core/work: Cmd, Msg, News, Out, View, View.counts, View.open, Work, Work.base_label, Work.base_with_text, Work.diff_of, Work.recap_rows, Work.recaps_laid, Work.view; core/writes: Cmd, Msg, News, Out, Writes, Writes.held_paths, Writes.new_again, Writes.runs, Writes.text_of, Writes.unsaved, Writes.waiting_paths, Writes.waits; keys: KeyEvent; text: Ask, Decor, Kept, Row, Shared, Typed, text::merge3::fn |
| `hover` | 0.27 | 6 | 22 | core/shared: Here, Name, Shown; text: Row |
| `library` | 0.29 | 27 | 94 | core/peek: Msg, Peek, Peek.ends, Peek.note, Peek.on; core/shared: At, At.instant, At.local, Changed, Changed.came, Facts, FileOp, FileRequest, Latest, Latest.edit, Latest.is_waiting, Latest.resolve, Latest.start, Latest.value, Latest.waiting, Look, Note, Note.path, Other, Place, Refusal, Seen, Seen.absent, Seen.backups, Seen.branches, Seen.git, Seen.notes, Seen.number, Seen.open, Seen.prompt, Seen.repo, Seen.stamps, Seen.structure, Seen.worktrees, Stamp, Store, Store.dir, Store.rel, Store.root, Structure, StructureNow, StructureNow.issues, StructureNow.seen, StructureNow.structure, Ticket, Visible, Wrap, core::shared::rank::fn, core::shared::state::fn; keys: KeyCode, KeyEvent, KeyEvent.code; text: Field, Field.cursor, Field.replace_at, Field.text, Kept, Shared, Typed, text::note_names::fn, text::worktree::fn |
| `jobs` | 0.30 | 8 | 27 | core/meta: Meta, Metadata, Msg, Out; core/recaps: Cmd, Msg, News, Out, Recaps, Recaps.auto_at, Recaps.reads; core/reviews: Msg, Out, Reviews; core/shared: At, At.instant, RecapInput, TitleJob |
| `key_seq` | 0.32 | 6 | 19 | keys: Key, KeyCode, KeyEvent, KeyEvent.code, Keymap, Pane |
| `help` | 0.33 | 1 | 3 | keys: Pane |
| `occ` | 0.33 | 4 | 12 | core/shared: Access, At, Mark, Occurrence, Occurrence.access, Occurrence.from, Occurrence.line, Occurrence.to |
| `look` | 0.38 | 10 | 26 | core/fonts: Cmd, FontTip, FontTip.view, Key, Msg, Out, SafeCmd, Shown.button, Shown.items, Shown.selected, Shown.tip; core/picker: Hit, Key, Msg, Out, Shown.list, Shown.theme, ThemePicker, ThemePicker.open, ThemePicker.view |
| `media` | 0.39 | 7 | 18 | core/attention: Attention, Attention.blinking, Attention.blinks, Attention.focused, Attention.fork_since, Attention.forks, Attention.forks_since, Attention.since, Attention.sound, Msg, Out, SafeCmd; core/music: Cmd, Msg, Music, Music.view, Out, Shown.lit |
| `transcript` | 0.39 | 56 | 142 | core/shared: Ask, Ask.as_ref, Ask.at, Ask.cursor, Ask.done, Ask.in_turn, Ask.picks, Ask.questions, Ask.request, At, At.instant, Attachment, Item, Items, Items.append, Items.change, Items.change_last, Items.clone, Items.get, Items.insert, Items.last, Items.last_question, Items.last_user, Items.len, Items.new_conversation, Items.number, Items.open_tools, Items.push, Items.running_run, Items.tool, Message, Outgoing, Outgoing.attach, Outgoing.command, Outgoing.n, Outgoing.question, Outgoing.reads, Outgoing.sent, Outgoing.text, Pick, State, ToolInfo.error, ToolInfo.exit, ToolInfo.input, ToolInfo.output, ToolInfo.place, ToolState, ToolState.ended, ToolUse, ToolUse.id, ToolUse.info, ToolUse.kind, ToolUse.open, ToolUse.started, ToolUse.state, ToolUse.title, core::shared::chip_text::fn, core::shared::fn, core::shared::session::message::fn; text: Code, Code.paint, Hue, Ink, Lit, Place, Rendered.lines, Rendered.rows, Row, Row.clock, Row.fill, Row.filled, Tone, text::ink::fn, text::markdown::fn, text::markdown::split::fn, text::markdown::wrap::fn, text::memo::fn, text::shell::fn |
| `tabs` | 0.41 | 13 | 32 | core/shared: History, History.at, History.places, LastDoc, LastDoc.path, Saved, Saved.active, Saved.clock, Saved.docs, Saved.history, Saved.used, Ticket, Visit, core::shared::renamed::fn; core/whose: Classes, Facts, Files, Msg |
| `tree` | 0.42 | 16 | 38 | core/shared: ChangeKind, Kind, Row, Scan, Scanned, StructureNow, StructureNow.structure, Tree, Tree.base_name, Tree.base_of, Tree.can_show, Tree.change, Tree.changes, Tree.changes_dir, Tree.collapse_all, Tree.deleted, Tree.error, Tree.expand_all, Tree.files, Tree.filter_label, Tree.find, Tree.find_regex, Tree.hint_until, Tree.main_checkout, Tree.moved_here, Tree.next_view, Tree.notes, Tree.notes_view, Tree.own_moves, Tree.project_head, Tree.reveal, Tree.root, Tree.rows, Tree.said_of_selected, Tree.scan, Tree.scan_in, Tree.scanned, Tree.scanning, Tree.scroll, Tree.sel, Tree.set_base, Tree.set_own_moves, Tree.settle, Tree.shown_base, Tree.stale, Tree.structure, Tree.toggle, Tree.view, Tree.views, Tree.walking, Tree.watched, Tree.worktree, View, View.is_worktree, View.name; keys: KeyCode, KeyEvent, KeyEvent.code; text: Field, Typed |
| `logs` | 0.43 | 6 | 14 | text: DocLog, Loglet, Loglets, Shared, SharedLog |
| `terms_io` | 0.43 | 21 | 49 | core/shared: Command, Fact, Message, News, News.ended, News.facts, News.finished, News.messages, Output, Output.command, Output.done, Output.dropped, Output.exit, Output.text, Programs, Programs.home, Programs.shell, Snap, State, core::shared::fn, core::shared::session::fn; keys: KeyEvent, KeyModifiers, MouseEvent, MouseEventKind; text: text::terminal::fn |
| `writes` | 0.44 | 11 | 25 | core/shared: AfterWrite, BaseHash; text: Shared, text::merge3::fn |
| `composer` | 0.45 | 34 | 75 | core/shared: At, At.instant, Attachment, Chip, Chip.attach, Chip.context, Chip.label, Command, Command.name, DraftChip, DraftChip.file, DraftChip.image, InputDraft, InputDraft.about, InputDraft.chips, InputDraft.context, InputDraft.default, InputDraft.text, InputView, Latest, Latest.cancel, Latest.resolve, Latest.start, Opened, Question, SavedChip, Sent, Sent.chips, Sent.text, Ticket, core::shared::chip_text::fn, core::shared::fn, core::shared::rank::fn; keys: KeyCode, KeyEvent, KeyEvent.code; text: DateFormat, DateKey, Editor, Editor.backspace, Editor.clear_text, Editor.clone, Editor.col, Editor.commit, Editor.cursor_visual, Editor.date, Editor.delete, Editor.delete_selection_or, Editor.dirty, Editor.enter, Editor.in_fence, Editor.is_empty, Editor.left, Editor.lines, Editor.move_to_end, Editor.on_edge, Editor.opens_fence, Editor.right, Editor.row, Editor.segments, Editor.select_with, Editor.selected_text, Editor.selection, Editor.slashes_to_date, Editor.take, Editor.text, Editor.type_over, Editor.type_str, Editor.vertical, text::edit::fn |
| `pointer` | 0.46 | 11 | 24 | core/shared: Focus; keys: KeyModifiers; text: Region, Selection, Selection.region |
| `board_link` | 0.48 | 11 | 23 | core/shared: End, Event, How, Line, Msg, SessionInfo, State, State.apply, State.choice, State.history, State.live_posts, State.msg, State.msgs, State.pending, State.taken, State.taken_as, core::shared::board::fn, core::shared::fn |
| `rekey` | 0.48 | 27 | 56 | core/shared: Api, Names; keys: Clash, Key, KeyCode, KeyEvent, KeyEvent.code, KeySeq, KeySeq.label, KeySeq.spec, Keymap, Keymap.legacy, Pane, Pane.name, keys::actions::fn, keys::free::fn, keys::seq::fn |
| `work` | 0.50 | 19 | 38 | core/shared: AtBase, BaseSaid, Latest, Latest.cancel, Latest.resolve, Latest.start, Latest.value, Rev, Ticket; text: DeltaText, DiffAsk, DiffAsk.key, Rendered.lines, Row, text::markdown::fn |
| `find` | 0.51 | 48 | 94 | core/shared: Ask, DirAsk, FindRules, FindRules.included, FindRules.order, FindRules.page, FindRules.rank_by_path, FindRules.rank_by_text, Hit, Latest, Latest.resolve, Latest.start, Latest.value, Note, Order, Order.name, Order.other, Out, Snippet, Sources, Symbol, Ticket; keys: KeyEvent; text: CodeKinds, CodeKinds.is_code, Field, Field.key, Field.paste, Field.set, Field.starts_with, Field.strip_prefix, Field.trim, Kept, Typed, text::find_member::fn |
| `root` | 0.53 | 2000 | 3798 | core/agent: Agent, Agent.agent_down, Agent.agent_name, Agent.agent_ready, Agent.agent_starts, Agent.agent_waits_since, Agent.answers, Agent.asks_title, Agent.at_open, Agent.board_holds, Agent.board_slot, Agent.board_sub, Agent.born, Agent.chip_files, Agent.chip_labels, Agent.chip_window, Agent.chip_window_lines, Agent.chip_window_open, Agent.chip_window_rows, Agent.context_about, Agent.doc_selected, Agent.drafts_due_at, Agent.draw, Agent.free_terminal, Agent.full_screen, Agent.has_board, Agent.history_entry, Agent.hold, Agent.input_blank, Agent.input_empty, Agent.input_rows, Agent.input_selected, Agent.input_text, Agent.input_view, Agent.jobs, Agent.names, Agent.pane_slot, Agent.pick_rows, Agent.picks, Agent.quit_waits, Agent.recap_at, Agent.result_text, Agent.running_fork, Agent.sends_image_as_link, Agent.session_state, Agent.shown_slots, Agent.sides, Agent.slash_open, Agent.slot_pid, Agent.slot_runs, Agent.slot_state, Agent.takes_worktree_recap, Agent.terminal_results, Agent.threads, Agent.titles, Agent.tools_cursor, Agent.view, Agent.writes_recap_of, Agent.zendo_id, Agent.zendo_ids, Cmd, Heard, InputOut, Msg, Out, Settle, Start, Sub, core::agent::fn; core/agent_log: AgentLog, Cmd, Msg, Out; core/background: Background, Background.count, Background.draw, Background.height, Background.pgids, Cmd, Msg, Out; core/base_pick: BasePick, BasePick.armed, BasePick.window, Cmd, Label, Msg, Out, Stage, Window; core/chat_input: Cmd, Msg; core/codenav: Cmd, CodeNav, CodeNav.hover_due_at, CodeNav.indexing, CodeNav.occ_due_at, CodeNav.ready, CodeNav.server, CodeNav.serves, CodeNav.subs, CodeNav.view, CodeNav.waits, CodeNav.wake_at, CodeNav.wants_text, Msg, Out, Sub, View.hover, View.marks; core/codex_trust: Answer, Cmd, CodexTrust, CodexTrust.asking, CodexTrust.asking_recipe, Msg, Out; core/composer: ChipMove, EditMsg, Msg, core::agent::chat_input::composer::chips::fn, core::agent::chat_input::composer::fn; core/conflicts: Light, Msg, Row, Side, View.can_explain, View.explanation, View.name, View.rows, View.scroll, View.shows, View.words, Window.above, Window.below, Window.len, Window.start, core::docs::conflicts::view::fn; core/copies: Cmd, Copies, Msg, Out; core/docs: Cmd, Cmd.backup_in_order, Cmd.large_in_order, Cmd.library_in_order, Cmd.see_from, Cmd.structure_read, Cmd.task, Cmd.with_root, Docs, Docs.all_tabs, Docs.as_is, Docs.as_now, Docs.asks_external, Docs.backup_holds, Docs.base_name, Docs.body_of, Docs.branch_at, Docs.chosen_document, Docs.code_line_run, Docs.complete_folder, Docs.confirm_text, Docs.conflicts_view, Docs.cursor_in, Docs.cursor_line_in, Docs.delta_base_label, Docs.delta_base_text, Docs.delta_diff, Docs.delta_open, Docs.draw, Docs.draw_write, Docs.edit_anchor, Docs.edit_cursor, Docs.edit_dirty, Docs.edit_line, Docs.edit_lines, Docs.edit_path, Docs.edit_selected_text, Docs.edit_selection, Docs.edit_text, Docs.edit_version, Docs.edit_want_x, Docs.find_view, Docs.float_error_in, Docs.float_failed, Docs.float_in, Docs.float_open, Docs.float_opened, Docs.float_opened_in, Docs.float_rect_in, Docs.follows, Docs.free_path, Docs.has_log, Docs.head_moved, Docs.held_after, Docs.held_hash, Docs.held_lines, Docs.held_tags, Docs.held_text, Docs.held_version, Docs.highlight_asks_in, Docs.idle, Docs.in_root, Docs.is_there, Docs.large_autosave_waits, Docs.large_draw, Docs.large_lines, Docs.large_open, Docs.large_saving, Docs.large_shows, Docs.large_warning, Docs.large_writes, Docs.last_edit, Docs.last_edit_in, Docs.last_look, Docs.library_view, Docs.lines_in, Docs.moves_from, Docs.moves_into, Docs.moves_refused, Docs.moves_under, Docs.moves_wait, Docs.note_facts, Docs.note_index, Docs.path_in, Docs.prompt_waits, Docs.read_comments, Docs.read_cursor, Docs.read_document_key, Docs.read_document_path, Docs.read_head_rows, Docs.read_last_row, Docs.read_line_count, Docs.read_place, Docs.read_places_in, Docs.read_places_moved_in, Docs.read_row_is_note, Docs.read_row_of_line, Docs.read_row_text, Docs.read_rows_current, Docs.read_same_text, Docs.read_scroll, Docs.read_scroll_in, Docs.read_seed, Docs.read_selection, Docs.read_selection_rows, Docs.read_selection_text, Docs.read_selects, Docs.read_selects_in, Docs.read_selects_in_table, Docs.read_shows_comment, Docs.read_source_lines, Docs.read_to_shown, Docs.read_to_source, Docs.read_words, Docs.recap_next, Docs.recap_rows, Docs.rule_stamps, Docs.rules_for, Docs.save_in, Docs.say_key, Docs.say_row_in, Docs.shows, Docs.structure_warning, Docs.tabs, Docs.tag_patterns, Docs.templates, Docs.text_in, Docs.text_of, Docs.text_place_in, Docs.text_selected_in, Docs.texts_in_no_file, Docs.title_line_in, Docs.titles, Docs.tree_moves_under, Docs.tree_view, Docs.version_in, Docs.visit_counts, Docs.words_for, Docs.work_view, Docs.worktree_of, Docs.writes, Docs.writes_in, Docs.writing, Docs.written_anchor_in, Docs.written_current_in, Docs.written_live_in, Docs.written_moved_in, Docs.written_rows_in, Docs.written_words_in, FieldAt, FieldMsg, Follow, Msg, News, Out; core/editor: Body, Change, Comments, Mode, Msg, Out, Pass, Say, TextPlace, core::docs::editor::geometry::map::fn; core/find: Msg, Out, Row, Row.at, Row.path, Row.path_hits, Row.title, View.bad_regex, View.mark, View.modes, View.more, View.notes, View.order, View.preview, View.query, View.rank, View.regex, View.rows, View.searching, View.sel, View.symbols, View.tab, View.walking; core/help: KeyHelp, KeyHelp.draw, KeyHelp.problems, KeyHelp.view, Msg; core/hold: Msg, core::agent::hold::fn; core/jobs: Jobs.job, Jobs.reviews, Msg, Out, RecapJob; core/key_seq: KeySeq, KeySeq.follows, Msg, Seq; core/large: Msg; core/library: FilePrompt, Msg, News, Out, View.absent, View.confirm, View.current, View.has_structure, View.has_structure_file, View.in_repo, View.loading, View.marked, View.notes_dir, View.open_missing, View.opening, View.peek, View.peek_ends, View.place, View.prompt, View.prompt_text, View.refused, View.rewrap_at, View.root, View.structure_error, View.sync_label; core/link_open: Cmd, CodeLine, LinkOpen, Msg, News, NoLink, Out; core/logs: Msg; core/look: Cmd, Fonts.button, Fonts.items, Fonts.selected, Fonts.tip, Look, Look.fonts, Look.open, Look.view, Msg, Out, SafeCmd, Shown.list, Shown.theme; core/media: Cmd, Msg, Out, SafeCmd, Shown.music, Shown.sound, Sound, Sound.blinking, Sound.blinks, Sound.focused, Sound.fork_since, Sound.forks, Sound.forks_since, Sound.since, Sound.view; core/meta: Meta, Msg, core::agent::meta::fn; core/names: Msg, Names.next_at, Out, core::agent::names::fn; core/pointer: Cmd, Context, Msg, Out, Pointer, Pointer.view, Shown.grabbed, Shown.rows, Shown.sel, Shown.selects; core/recaps: Msg; core/rekey: Cmd, FloatButton, KeyTarget, Look, Msg, Out, Rekey, Rekey.draw, Rekey.view, Shown.button, Shown.rows; core/reviews: Msg, Review, Reviews.shown, Reviews.waits, core::agent::reviews::fn; core/shared: AfterWrite, AgentEnv, AgentEnv.agents_error, AgentEnv.off, AgentEnv.profile, AgentEnv.shell_vars, AgentEnv.sources, AgentEnv.trusted, AgentEnv.untrusted, AgentEnv.vars, Answer, Api, Ask, At, At.instant, At.local, At.since, At.today, Attachment, Changed, Changed.absent, Changed.follow, Changed.git, Changed.notes, Changed.structure, Changed.worktree, Chip, Chip.attach, Chip.context, Chip.label, Cmd, Command, Edit, Event, Ext.doc, Facts, Facts.body, Facts.created, Facts.hash, Facts.key, Facts.modified, Facts.path, Facts.title, FileOp, FileRequest, FileState.edits, FileState.interactions, FileState.recap, FileState.seen, FileState.visits, FileState.worked_at, FindRules, Focus, Here, Here.width, History.list, History.merge, History.push, InputView, InputView.cursor, InputView.gone, InputView.hot, InputView.lines, InputView.rows, Item, Items, Items.command_before, Kind, LastDoc, LastDoc.path, Latest, Latest.cancel, Latest.edit, Latest.resolve, Latest.start, Latest.value, Look, Message, Move, Msg, Msg.from, Msg.text, Name, Names, Names.agent, Names.cli, Names.fill, NotesRepo, Opened, Other, Outgoing, Outgoing.fresh, Outgoing.question, Outgoing.text, OwnText, Part, Picks, Place, Place.clone, Place.column, Place.line, Place.path, Place.text, Profile, Profile.cli, Profile.handoff, Profile.kind, Programs, Programs.clone, Programs.handoff, Question, Question.doc, Question.shown, Question.text, Question.with_doc, Recap, RecapInput, RecapInput.commit, RecapInput.diff, RecapInput.head, RecapInput.rel, RecapInput.text, Refusal, Row, Row.depth, Row.kind, Row.name, Row.rel, Row.section, Rows.first, Rows.lines, RowsOf, Save, Save.dirty, Save.file, Save.saved_at, Scan, SessionInfo, Setting, Settings, Settings.auto_recap, Settings.declined, Settings.find, Settings.hint_models, Settings.keymap, Settings.keymap_file, Settings.lsp, Settings.music, Settings.name_models, Settings.sound, Settings.width, Shown, Shows, Snapshot, Source, Sources, Spot, State, State.code_column, State.column, State.drafts, State.file, State.files, State.forget_note, State.fork_numbers, State.history, State.move_note, State.moves, State.names, State.recent, State.session, State.session_docs, State.session_tabs, State.set_session, State.show_recap, State.take_session, State.text, State.theme, State.threads, State.tree, State.tree_all, State.tree_view, State.widths, Step, StepOutput, StepOutput.lines, StepOutput.title, Structure, Symbol, Symbol.container, Symbol.kind, Symbol.name, Symbol.place, Theme, Theme.acc, Theme.acc2, Theme.acc3, Theme.add, Theme.bg, Theme.danger, Theme.del, Theme.dim, Theme.ext, Theme.fg, Theme.foreign, Theme.line, Theme.on_float, Theme.panel, Theme.sel, Ticket, TitleJob, TitleJob.old, TitleJob.opened, ToolUse, Trigger, View, View.is_worktree, Visible, Wrap, WrittenRows, WrittenRows.spans, WrittenRows.total, core::shared::board::deliver::fn, core::shared::board::fn, core::shared::chip_text::fn, core::shared::codex_home::fn, core::shared::fn, core::shared::ink::fn, core::shared::lsp::entry::fn, core::shared::paint::fn, core::shared::profile::fn, core::shared::read_rows::fn, core::shared::renamed::fn, core::shared::row_span::fn, core::shared::session::fn, core::shared::session::message::fn, core::shared::settings::fn, core::shared::theme::fn; core/side: Msg, Side, SidePanels, SidePanels.view; core/side_chats: Msg, SideChats.forks, SideChats.get, SideChats.of, SideChats.session_of, SideChats.shown, core::agent::side_chats::fn, core::agent::side_chats::names::fn; core/status: Msg, Shown.said, Status, Status.ends_at, Status.view; core/syntax_ask: Cmd, Msg, Out, Shown.question, SyntaxAsk, SyntaxAsk.asking, SyntaxAsk.due, SyntaxAsk.view; core/tabs: Msg, Out, SessionMsg, Tabs, Tabs.active, View, View.active, View.paths, Went.gone, Went.to; core/terms_io: Msg; core/tips: Cmd, Msg, Out, Tips, Tips.off, Tips.open, Tips.status, core::screen::tips::fn; core/titles: Msg, Out, Titles.live, Titles.waits, core::agent::titles::fn; core/transcript: Choice, Frozen, Frozen.items, Frozen.laid, ItemInks, ItemInks.rows, Laid, Msg, RowPlace, Thread, Thread.items, Threads, Threads.get, Threads.values, core::agent::transcript::laid::follow::fn, core::agent::transcript::lay::after::fn, core::agent::transcript::lay::chips::fn, core::agent::transcript::lay::fn, core::agent::transcript::lay::steps::fn, core::agent::transcript::thread::fn; core/tree: Msg, Out, View, View.about, View.base, View.changes, View.changes_dir, View.changes_shown, View.current, View.deleted, View.error, View.extensions, View.files, View.filter, View.folder, View.hint_until, View.label, View.main_checkout, View.project, View.regex, View.rows, View.rules, View.scanning, View.scroll, View.sel, View.stale, View.view, View.views, View.walking, View.walks, View.watched, View.worktree, View.worktree_view; core/version: Msg, Out, Update, Update.view, View.latest, View.upgrades; core/watch_limit: Answer, Msg, Out, Shown.question, WatchLimit, WatchLimit.asking, WatchLimit.view; core/whose: Files, Msg, Whose; core/work: Base.name, Base.next, Msg, Out, View.base, View.open, View.scroll; core/writes: Msg, Out, View.again, Writes.none_runs, Writes.stopped_for, Writes.unsaved, Writes.view; keys: Key, KeyCode, KeyEvent, KeyEvent.code, KeyEvent.kind, KeyEvent.modifiers, KeyEventKind, KeyModifiers, KeyModifiers.contains, KeyModifiers.intersects, KeyModifiers.is_empty, KeySeq, Keymap, Keymap.act, Keymap.first, Keymap.get, Keymap.get_or_plain, Keymap.has_default_key, Keymap.hint, Keymap.key, Keymap.keys_of, Keymap.legacy, MouseButton, MouseEventKind, Pane, keys::act::resolve::fn, keys::actions::fn, keys::seq::fn; responsiveness: Responsiveness, Responsiveness.drawn, Responsiveness.end, Responsiveness.framed, Responsiveness.frames, Responsiveness.input, Responsiveness.ran, Responsiveness.take, Stamp, Work; text: Ask, DateFormat, DateKey, Decor, Decor.diff, DeltaText, DiffAsk, Dir, Field, Field.chars, Field.is_empty, Field.text, Field.trim, Highlight, Loglets, Mark, Place, Range, Region, Rendered.code, Rendered.lines, Rendered.rows, Row, Selection, Selection.anchor, Selection.chat, Selection.head, Selection.rect, Selection.region, Shared, SoftStop, SoftStop.step, Typed, text::answers::fn, text::boxtable::fn, text::code::fn, text::codex_hooks::fn, text::decor::fn, text::editor::fn, text::find_member::fn, text::fnv::fn, text::git_ref::fn, text::link_ref::fn, text::markdown::blocks::fn, text::markdown::code::fn, text::markdown::fn, text::markdown::themed::fn, text::markdown::wrap::fn, text::memo::fn, text::note_names::fn, text::paths::fn, text::select::fn, text::session_ids::fn, text::terminal::fn, text::windows::fn, text::worktree::fn, text::zendo_dir::fn |
| `editor` | 0.54 | 113 | 209 | core/shared: AfterWrite, At, At.instant, At.local, CodeRun, LastDoc, Latest, Latest.cancel, Latest.is_waiting, Latest.resolve, Latest.start, RowSpan, Rows.first, Rows.lines, Rows.text, RowsOf, RowsOf.head, RowsOf.height, RowsOf.kept, RowsOf.scroll, Save, Save.dirty, Theme, Ticket, WrittenRows, core::shared::fn, core::shared::gutter::fn, core::shared::paint::fn, core::shared::read_rows::fn, core::shared::row_span::fn; text: Annotation, Ask, BlockState, BlockView, BlockView.line, BlockView.line_rows, BlockView.lines, BlockView.row, BlockView.rows, BlockView.starts, BlockView.state, DateFormat, DateKey, Decor, Decor.is_empty, Dir, Editor, Editor.after, Editor.anchor, Editor.as_own_document, Editor.col, Editor.date, Editor.dirty, Editor.external_next, Editor.flush, Editor.keep_external, Editor.lines, Editor.logged_again, Editor.resume, Editor.row, Editor.selected_text, Editor.selection, Editor.set_line, Editor.spare_wanted, Editor.take_spare, Editor.text, Editor.touched_since, Editor.trim_text_end, Editor.version, Editor.want_x, Hue, Ink, Kept, Kept.anchor_rows, Kept.annotate, Kept.block_of_line, Kept.blocks_in, Kept.comment, Kept.is_code, Kept.live, Kept.remade, Kept.renders, Kept.reserve, Kept.totals, Kept.view, Lit, Live, Live.block, Live.cursor, Live.gain, Live.line, Live.row, Live.rows, Live.words, Live.words_before, Loglet, Mark, Range, Remade, Remade.from, Remade.number, Remade.to, Rendered.code, Rendered.lines, Rendered.rows, Rendered.starts, Rendered.words, Row, Row.text, Shared, SoftStop, SoftStop.step, text::align::fn, text::boxtable::fn, text::code::fn, text::counts::fn, text::decor::fn, text::edit::fn, text::editor::fn, text::ink::fn, text::memo::fn |
| `names` | 0.56 | 5 | 9 | core/shared: Item, Items, Told, Told.asked, Told.complete, Told.size |
| `large` | 0.57 | 63 | 111 | core/shared: Draw, Edit, Latest, Latest.cancel, Latest.edit, Latest.is_waiting, Latest.resolve, Latest.start, Latest.value, Move, Part, Row, Step, Ticket, Waiting, Waiting.clone, core::shared::fn; text: Edits, Edits.edited, Edits.lines, Edits.memory, Edits.replace, Kind, Line, LineIndex, LineIndex.block, LineIndex.lines, Piece, Read, Read.bytes, Read.kind, Refused, Shape, Shape.budget, Windows, Windows.first_reads, Windows.held, text::windows::fn |
| `link` | 0.60 | 18 | 30 | core/shared: Api, Attachment, Cmd, Kind |
| `titles` | 0.62 | 5 | 8 | core/shared: TitleJob, TitleJob.old, TitleJob.opened |
| `side_chats` | 0.63 | 19 | 30 | core/shared: Choice, DiffView, Outgoing, Outgoing.question, core::shared::fn; text: text::session_ids::fn |
| `lsp` | 0.65 | 43 | 66 | core/shared: Answer, CallItem, Choice, Cmd, End, Event, Kind, Language, Language.command, Latest, Latest.cancel, Latest.resolve, Latest.start, Latest.waiting, Limits, Listed, Progress, Progress.percent, Progress.title, Shows, core::shared::lsp::entry::fn, core::shared::lsp::shows::fn |
| `base_pick` | 0.66 | 21 | 32 | core/shared: Latest, Latest.resolve, Latest.start, Ticket; keys: KeyCode, KeyEvent, KeyEvent.code; text: Field, Field.key, Field.set, Field.text, Typed, text::git_ref::fn |
| `background` | 0.67 | 12 | 18 | core/shared: LogFailure, Proc, core::shared::procs::fn, core::shared::session::fn |
| `agent_log` | 0.71 | 5 | 7 | core/shared: LogFailure, LogFailure.words |
| `link_open` | 0.73 | 24 | 33 | core/shared: Latest, Latest.edit, Latest.resolve, Latest.start, Latest.value, Latest.waiting, Ticket; text: Found, Found.end, Found.start, Found.target, Target, text::link_ref::fn |
| `recaps` | 0.73 | 8 | 11 | core/shared: RecapInput |
| `whose` | 0.77 | 10 | 13 | core/shared: Latest, Latest.resolve, Latest.start, Latest.value, Latest.waiting, Ticket |
| `reviews` | 0.80 | 4 | 5 | core/shared: At, At.instant, At.local |
| `conflicts` | 0.84 | 41 | 49 | core/shared: Api, BaseHash, BaseHash.clone, Stamp |
| `shared` | 0.87 | 213 | 244 | keys: KeySpec, Keymap, Pane; text: BlockState, BlockView, BlockView.above, BlockView.code, BlockView.line, BlockView.row, BlockView.rows, BlockView.src, BlockView.starts, BlockView.state, BlockView.text, CodeKinds, Decor, Decor.is_empty, Field, Kept, Kept.blocks_in, Kept.totals, Kept.view, Kind, Lit, Loglets, Loglets.text, PathQuery, Row, Shared, Shared.as_bytes, Shared.clone, Shared.contains, Shared.len, Shared.place, Shared.split_whitespace, text::code::fn, text::editor::fn, text::find_member::fn, text::git_ref::fn, text::note_hash::fn, text::note_names::fn, text::session_ids::fn |
| `attention` | 1.00 | 4 | 4 |  |
| `codex_trust` | 1.00 | 11 | 11 |  |
| `comments` | 1.00 | 4 | 4 |  |
| `copies` | 1.00 | 5 | 5 |  |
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
| `bin::zendo-mock-agent::turn` | 0.00 | 0 | 2 | bin: bin::zendo-mock-agent::files::fn, bin::zendo-mock-agent::tasks::fn |
| `bin::zendo-mock-panic::main` | 0.00 | 0 | 4 | runtime: Restore, Writer, runtime::platform::terminal::modes::fn, runtime::platform::tty::fn |
| `board` | 0.00 | 0 | 1 | procs: procs::fn |
| `board::beats` | 0.00 | 0 | 1 | core/shared: SessionInfo |
| `board::tools_posts` | 0.00 | 0 | 10 | board: Ctx, Ctx.journal, Ctx.repo, Ctx.session, Journal.beats, Journal.last_beat, Journal.now, Journal.state, board::fn, board::tools::fn; core/shared: Event, Lease.live, Post, Post.repo, PostState, PostState.end, PostState.post, State, core::shared::fn |
| `core::agent::asks` | 0.00 | 0 | 12 | core/agent: Agent, Agent.link, Msg, Out; core/images: Msg; core/jobs: RecapJob; core/link: AgentLink, AgentLink.api_pending, AgentLink.naming_off, AgentLink.running, AgentLink.takes_images, Question; core/names: Msg; core/shared: At, TitleJob, core::shared::fn; core/titles: Msg |
| `core::agent::board` | 0.00 | 0 | 6 | core/agent: Agent, Msg, Out; core/board_link: BoardWatch, Msg; core/shared: At |
| `core::agent::chat_input::cmd` | 0.00 | 0 | 3 | core/shared: Opened, Ticket |
| `core::agent::chat_input::composer::chip_view` | 0.00 | 0 | 3 | core/composer: ChipMove, RowStarts, RowStarts.kept, RowStarts.made, core::agent::chat_input::composer::chip_view::chip_rows::fn |
| `core::agent::chat_input::composer::chips` | 0.00 | 0 | 2 | core/shared: Chip, core::shared::chip_text::fn |
| `core::agent::chat_input::composer::composer_msg` | 0.00 | 0 | 9 | core/composer: AtKey; core/shared: Attachment, Chip, Command, InputDraft, Question; keys: KeyEvent; text: DateKey |
| `core::agent::chat_input::composer::slash` | 0.00 | 0 | 2 | core/shared: Command, Command.name |
| `core::agent::chat_input::shown` | 0.00 | 0 | 1 | core/composer: core::agent::chat_input::composer::at::fn |
| `core::agent::cmd` | 0.00 | 0 | 6 | core/board_link: Cmd; core/chat_input: Cmd; core/jobs: Cmd; core/link: Cmd; core/side_chats: Cmd; core/terms_io: TermCmd |
| `core::agent::jobs::job` | 0.00 | 0 | 2 | core/meta: Meta; core/shared: TitleJob |
| `core::agent::lift` | 0.00 | 0 | 12 | core/agent: Agent, Agent.link, Cmd, InputOut, Out; core/board_link: Out; core/chat_input: Out; core/composer: EditOut, Out; core/link: AgentLink.cannot_fork; core/shared: At; core/side_chats: Msg; core/transcript: Out |
| `core::agent::said` | 0.00 | 0 | 15 | core/agent: Agent, Cmd, Msg, Out, core::agent::asks::fn; core/hold: Out; core/images: Msg; core/jobs: Msg, Out; core/link: Cmd, Msg, Out; core/shared: At, Cmd; core/transcript: Msg |
| `core::agent::side_chats::names` | 0.00 | 0 | 1 | text: text::session_ids::fn |
| `core::agent::start` | 0.00 | 0 | 1 | core/shared: Programs |
| `core::agent::terms_io::choice` | 0.00 | 0 | 2 | core/shared: core::shared::fn; core/terms_io: Out |
| `core::agent::transcript::cli` | 0.00 | 0 | 9 | core/shared: Item, Message, ToolState, ToolUse, core::shared::session::message::fn; core/transcript: Out, Thread.push, Thread.sent_to_cli, Threads, core::agent::transcript::tools::fn |
| `core::agent::transcript::laid::follow` | 0.00 | 0 | 3 | core/shared: Item; core/transcript: Entry, core::agent::transcript::lay::fn |
| `core::agent::transcript::lay::chips` | 0.00 | 0 | 7 | core/shared: core::shared::chip_text::fn, core::shared::fn; text: Hue, Ink, Row, Tone, text::ink::fn |
| `core::agent::transcript::lay::questions` | 0.00 | 0 | 6 | core/shared: Ask, Ask.at, Ask.cursor, Ask.done, Ask.picks, Ask.questions; text: Hue, Ink, Row, text::ink::fn, text::markdown::wrap::fn |
| `core::agent::transcript::lay::steps` | 0.00 | 0 | 8 | core/shared: ToolInfo.error, ToolInfo.exit, ToolInfo.input, ToolInfo.output, ToolInfo.place, ToolState, ToolState.ended, ToolUse, ToolUse.info, ToolUse.kind, ToolUse.open, ToolUse.state, ToolUse.title; text: Hue, Ink, Row, text::ink::fn, text::markdown::wrap::fn |
| `core::agent::transcript::life` | 0.00 | 0 | 9 | core/shared: Item, Items, Items.insert, Items.new_conversation, Items.number, Outgoing, Outgoing.n; core/transcript: Msg, Out, Thread, Thread.busy, Thread.dropped, Thread.items, Thread.opened, Thread.push, Thread.queue, Thread.session, Thread.set_copied, Thread.thinking, Threads, core::agent::transcript::ask::fn, core::agent::transcript::fn |
| `core::agent::transcript::threads` | 0.00 | 0 | 4 | core/shared: Items; core/transcript: Msg, Out, Thread |
| `core::agent::transcript::tools` | 0.00 | 0 | 7 | core/shared: Item, Items.change, Items.change_last, Items.last, Items.tool, ToolState, ToolUse, ToolUse.id, ToolUse.info, ToolUse.kind, ToolUse.started, ToolUse.state, ToolUse.title; core/transcript: Out, Thread, Thread.items, Threads |
| `core::agent::view` | 0.00 | 0 | 8 | core/root: ChatView, Msg, Out; core/shared: At; core/transcript: Msg, Out, Threads, core::agent::transcript::fn |
| `core::app` | 0.00 | 0 | 34 | core/agent: Agent; core/base_pick: BasePick; core/codenav: CodeNav; core/copies: Copies; core/docs: Docs; core/help: KeyHelp; core/key_seq: KeySeq; core/link_open: LinkOpen; core/look: Look; core/media: Sound; core/pointer: Pointer; core/rekey: Rekey; core/root: Config, Facts, Held, Leaving, Overlay, Overlays, Own, StepWait, TabRun, Waits, Wakes; core/shared: At, Focus, State; core/side: SidePanels; core/status: Status; core/syntax_ask: SyntaxAsk; core/tips: Tips; core/version: Update; core/watch_limit: WatchLimit; keys: Keymap; responsiveness: Responsiveness |
| `core::app::after` | 0.00 | 0 | 17 | core/agent: Agent.agent_down, Agent.agent_starts, Agent.born, Agent.slot_state, Agent.threads; core/docs: Docs.last_edit_in; core/editor: Pass; core/root: App, App.agent, App.cfg, App.docs, App.keys, App.now, App.state, Config.agent, core::app::fn, core::app::info::fn; core/shared: At.instant, Names.cli, State.session, core::shared::fn; core/transcript: Threads.get, core::agent::transcript::lay::after::fn; keys: Keymap.key, Pane; text: Place, Row |
| `core::app::app_config` | 0.00 | 0 | 3 | core/shared: AgentEnv, AgentEnv.profile, NotesRepo, Programs |
| `core::app::at_keys` | 0.00 | 0 | 15 | core/agent: Msg; core/composer: Msg; core/docs: Docs.templates; core/root: App, App.cfg, App.docs, App.keys, Commands, Config.root, core::app::chat::inputs::fn, core::app::events::fn, core::app::info::fn, core::app::library::fn, core::app::side_info::fn; core/shared: Attachment, core::shared::chip_text::fn; keys: KeyEvent, Keymap.get, Keymap.get_or_plain |
| `core::app::attention` | 0.00 | 0 | 20 | core/agent: Agent, Agent.full_screen, Agent.pane_slot, Agent.sides, Agent.view, Agent.zendo_id, Msg; core/docs: Msg; core/look: Look.open; core/media: Msg, Sound.blinks, Sound.focused, Sound.fork_since, Sound.forks, Sound.forks_since, Sound.since; core/root: App, App.agent, App.look, App.now, App.sound, App.state, ChatView.shown, Commands, core::app::events::fn, core::app::files_apply::fn, core::app::side_info::fn, core::app::sound::fn, core::app::terminal::fn, core::ui::cli::fn; core/shared: At.instant, State.session, core::shared::fn; core/side_chats: SideChats.get, SideChats.session_of, SideChats.shown; core/terms_io: Msg |
| `core::app::background` | 0.00 | 0 | 19 | core/agent: Agent.slot_pid, Agent.threads, Msg; core/root: App, App.agent, App.leaving, App.now, Commands, Leaving.pgids, Msg, Sub, core::app::events::fn, core::app::leaving::fn, core::app::side_info::fn; core/shared: At.instant, Item, Items.command_before, core::shared::fn, core::shared::session::fn; core/transcript: Msg, Thread, Thread.items, Threads.get, Threads.values, core::agent::transcript::thread::fn |
| `core::app::base_pick` | 0.00 | 0 | 25 | core/base_pick: Label, Msg, Out; core/rekey: Msg; core/root: App, App.base_pick, App.cfg, App.held, App.keys, App.now, App.overlays, Ask, Cmd, Commands, Config.root, Overlay, Overlays.top, PasteInto, Pointed, Target, core::app::info::fn, core::app::input::focus::fn, core::app::library::fn, core::app::rekey::fn, core::app::tree::fn, core::app::work::fn; core/shared: At.instant, Focus; keys: KeyEvent, Keymap.get; text: text::git_ref::fn |
| `core::app::board` | 0.00 | 0 | 11 | core/agent: Agent.board_sub, Agent.has_board, Agent.session_state, Agent.zendo_ids, Msg, Out; core/root: App, App.agent, App.now, Cmd, Commands, Sub, core::app::board_deliver::fn, core::app::side_info::fn; core/shared: At.local, SessionInfo |
| `core::app::board_deliver` | 0.00 | 0 | 32 | core/agent: Agent, Agent.board_slot, Agent.session_state, Agent.threads, Msg; core/docs: Docs.library_view; core/library: View.prompt_text; core/media: Msg; core/root: App, App.agent, App.cfg, App.docs, App.now, App.state, Commands, Config.threads_key, core::app::attention::fn, core::app::board::fn, core::app::chat::asks::fn, core::app::chat::fn, core::app::events::fn, core::app::side_info::fn, core::app::sound::fn, core::app::work::names::fn; core/shared: Ask, At.instant, Item, Msg, Msg.from, Msg.text, Outgoing, Question, State.session, core::shared::board::deliver::fn, core::shared::board::fn, core::shared::fn, core::shared::session::message::fn; core/side_chats: core::agent::side_chats::names::fn; core/terms_io: Msg; core/transcript: Msg, Threads.get; text: text::session_ids::fn |
| `core::app::branch` | 0.00 | 0 | 16 | core/agent: Agent.chip_files; core/docs: Docs.all_tabs, Docs.branch_at, Docs.edit_path, Docs.library_view, Docs.path_in, Docs.tree_view, Docs.worktree_of, Docs.writes_in; core/editor: Pass; core/library: View.current, View.peek; core/look: Look.open; core/root: App, App.agent, App.cfg, App.docs, App.focus, App.look, App.state, Config.root, core::app::side_info::fn; core/shared: Focus, LastDoc, LastDoc.path, Other, State.recent, State.session, State.session_docs, State.tree, View.is_worktree, core::shared::fn; core/tree: View.view, View.worktree; text: text::worktree::fn |
| `core::app::chat` | 0.00 | 0 | 45 | core/agent: Agent.full_screen, Agent.hold, Agent.sends_image_as_link, Agent.threads, Agent.view, Msg; core/docs: Docs.edit_dirty, Docs.edit_path, Docs.float_open, Docs.library_view, Docs.writing, Msg; core/editor: Mode, Msg, Pass; core/library: View.absent; core/look: Msg; core/root: App, App.agent, App.cfg, App.docs, App.focus, App.keys, App.state, App.tab_run, ChatView.shown, Commands, Config.agent, Config.agent_env, Config.offline, Config.root, Msg, Overlay, Panel, core::app::chat::asks::fn, core::app::chat::inputs::fn, core::app::chip_keys::tools::fn, core::app::cli::fn, core::app::events::fn, core::app::field_keys::fn, core::app::files::fn, core::app::files_apply::fn, core::app::find::fn, core::app::float::fn, core::app::info::fn, core::app::library::fn, core::app::modes::fn, core::app::overlays::fn, core::app::side_info::fn, core::app::steps::fn, core::app::terminal::fn; core/shared: AgentEnv.vars, Attachment, Focus, Question, State.session, State.tree, core::shared::fn; core/terms_io: Msg; core/transcript: Threads.get; keys: Keymap.hint, Pane; text: text::zendo_dir::fn |
| `core::app::chat::asks` | 0.00 | 0 | 22 | core/agent: Msg; core/root: App, App.cfg, App.state, Commands, Config.offline, Config.threads_key, Msg, core::app::chat::fn, core::app::chat::inputs::fn, core::app::chat::prompt::fn, core::app::cli::fn, core::app::events::fn, core::app::forks::fn, core::app::fresh::fn, core::app::info::fn, core::app::side_chat::fn, core::app::side_chat::keys::fn, core::app::side_info::fn; core/shared: Attachment, Outgoing, Outgoing.fresh, Outgoing.text, Question, Question.doc, Question.shown, Question.text, Question.with_doc, State.session; core/side_chats: core::agent::side_chats::names::fn; core/transcript: Msg |
| `core::app::chat::inputs` | 0.00 | 0 | 23 | core/agent: Agent.chip_labels, InputOut, Msg, Out; core/chat_input: Msg; core/composer: Msg, core::agent::chat_input::composer::chips::fn; core/root: App, App.agent, App.held, App.now, Ask, Commands, Told, core::app::events::fn, core::app::held::fn, core::app::info::fn, core::app::side_info::fn, core::app::undo::fn; core/shared: At.instant, Attachment, Chip, Question, core::shared::chip_text::fn; keys: KeyEvent; text: DateKey |
| `core::app::chat::prompt` | 0.00 | 0 | 16 | core/agent: Agent.threads; core/docs: Docs.cursor_line_in, Docs.library_view, Docs.rules_for, Docs.text_in, Docs.writes_in; core/editor: Pass; core/library: View.current, View.open_missing, View.prompt_text, View.root; core/root: App, App.agent, App.cfg, App.docs, Commands, Config.notes_dir, core::app::board::fn, core::app::chat::inputs::fn, core::app::fn, core::app::info::fn, core::app::side_info::fn, core::app::version::fn; core/transcript: Thread, Threads.get, core::agent::transcript::thread::fn |
| `core::app::chat_keys` | 0.00 | 0 | 51 | core/agent: Agent.history_entry, Agent.input_empty, Agent.input_text, Agent.slot_runs, Agent.threads, InputOut, Msg, Out; core/composer: EditMsg, Msg; core/docs: Docs.say_key, Msg; core/editor: Msg, Pass; core/root: App, App.agent, App.docs, App.focus, App.held, App.keys, App.machine, App.now, App.state, Ask, Cmd, Commands, Facts.dates, Msg, PasteInto, Then, core::app::at_keys::fn, core::app::chat::fn, core::app::chat::inputs::fn, core::app::chip_keys::tools::fn, core::app::cli::fn, core::app::cli::forks::fn, core::app::cmd::fn, core::app::events::fn, core::app::files_apply::fn, core::app::fit::fn, core::app::forks::fn, core::app::forks::io::fn, core::app::fresh::fn, core::app::info::fn, core::app::questions::fn, core::app::side_chat::fn, core::app::side_chat::keys::fn, core::app::side_info::fn, core::app::steps::fn, core::app::terminal::fn; core/shared: At.instant, At.local, Cmd, Focus, History.list, History.merge, History.push, Question, State.history, State.session, core::shared::fn; core/side_chats: core::agent::side_chats::names::fn; core/transcript: Msg, Threads.get; keys: KeyEvent, Keymap.get, keys::act::resolve::fn |
| `core::app::chat_view::msg` | 0.00 | 0 | 3 | core/root: Refreeze; core/shared: At; text: Row |
| `core::app::chat_view::transcript::places` | 0.00 | 0 | 1 | core/transcript: RowPlace |
| `core::app::chip_keys` | 0.00 | 0 | 12 | core/agent: Msg; core/composer: ChipMove, Msg; core/root: App, App.keys, Commands, core::app::events::fn, core::app::info::fn, core::app::side_info::fn, core::ui::chip_view::fn; keys: KeyCode, KeyEvent, KeyEvent.code, Keymap.get |
| `core::app::chip_keys::tools` | 0.00 | 0 | 17 | core/agent: Agent.doc_selected, Agent.input_text, Agent.sides, Agent.tools_cursor; core/composer: Msg; core/docs: Docs.as_is, Docs.body_of, Docs.library_view; core/editor: Pass; core/library: View.current; core/root: App, App.agent, App.cfg, App.docs, Commands, Config.root, core::app::chip_keys::fn, core::app::fn, core::app::info::fn, core::app::side_info::fn, core::app::version::fn; core/shared: core::shared::fn; core/side_chats: SideChats.of; core/transcript: core::agent::transcript::thread::fn |
| `core::app::cli` | 0.00 | 0 | 39 | core/agent: Agent.quit_waits, Agent.slot_runs, Agent.threads, Msg, Out; core/composer: core::agent::chat_input::composer::chips::fn, core::agent::chat_input::composer::fn; core/docs: Docs.large_saving, Docs.library_view, Docs.moves_wait, Docs.writes; core/hold: Msg; core/library: View.absent; core/root: App, App.agent, App.cfg, App.docs, App.keys, App.now, App.quit, App.state, Commands, Config.root, Config.threads_key, Msg, core::app::chat::fn, core::app::chat::inputs::fn, core::app::cli::codex_hooks::fn, core::app::cli::forks::fn, core::app::count::fn, core::app::events::fn, core::app::find::fn, core::app::info::fn, core::app::leaving::fn, core::app::side_info::fn, core::app::work::fn; core/shared: At.instant, Chip, Chip.attach, Chip.context, Chip.label, Item, Names.cli, State.session, core::shared::chip_text::fn, core::shared::session::message::fn; core/side_chats: core::agent::side_chats::names::fn; core/terms_io: Msg; core/transcript: Msg, Threads.get; core/writes: Writes.none_runs; keys: KeyEvent, Keymap.get, Keymap.key, Pane |
| `core::app::cli::codex_hooks` | 0.00 | 0 | 12 | core/agent: Msg; core/codex_trust: Msg, Out; core/root: App, App.machine, Cmd, Commands, Facts.codex, core::app::cli::forks::fn, core::app::events::fn, core::app::info::fn; core/terms_io: Msg; text: text::codex_hooks::fn |
| `core::app::cli::codex_keys` | 0.00 | 0 | 12 | core/codex_trust: Answer, Msg; core/root: App, App.keys, Commands, Overlay, Pointed, Target, core::app::cli::codex_hooks::fn, core::app::syntax_question::fn; keys: KeyCode, KeyEvent, KeyEvent.code, Keymap.get |
| `core::app::cli::forks` | 0.00 | 0 | 25 | core/agent: Agent.hold, Agent.running_fork, Agent.view, Agent.zendo_id, Msg, Out; core/root: App, App.agent, App.cfg, App.state, ChatView.shown, Commands, Config.root, Config.threads_key, core::app::chat::asks::fn, core::app::cli::fn, core::app::cmd::fn, core::app::events::fn, core::app::forks::fn, core::app::info::fn, core::app::side_chat::keys::fn, core::app::work::names::fn; core/shared: Command, Message, Names.cli, State.session, State.set_session, core::shared::fn; core/side_chats: core::agent::side_chats::names::fn; core/terms_io: Msg; core/transcript: Msg, core::agent::transcript::thread::fn; text: text::session_ids::fn |
| `core::app::code_nav` | 0.00 | 0 | 42 | core/codenav: CodeNav.serves, CodeNav.waits, Msg; core/docs: Docs.edit_cursor, Docs.edit_line, Docs.edit_path, Docs.edit_version, Docs.float_open, Docs.library_view, Docs.read_row_text, Docs.read_scroll, Docs.writing, Msg; core/editor: Msg, Pass; core/library: View.current, View.opening; core/link_open: NoLink; core/root: App, App.codenav, App.docs, App.focus, App.keys, App.now, App.overlays, Commands, Overlay, Overlays.has, Taken, Taken.asked, Taken.cancelled, WritePlan.rows, core::app::code_nav::comments::fn, core::app::code_nav::hover::fn, core::app::code_nav::search::fn, core::app::codenav::fn, core::app::count::fn, core::app::files::fn, core::app::files_apply::fn, core::app::fit::fn, core::app::info::fn, core::app::input::fn, core::app::jumps::fn, core::app::link_open::fn, core::app::lsp::fn, core::app::read::large::fn, core::app::write_large::fn; core/shared: At.instant, Kind, Place, Place.column, Place.line, Place.path, Spot, WrittenRows.spans; keys: KeyCode, KeyEvent, KeyEvent.code, KeyEvent.modifiers, KeyModifiers.is_empty, Keymap.act, Keymap.get, Pane, keys::act::resolve::fn; text: text::select::fn |
| `core::app::code_nav::hover` | 0.00 | 0 | 39 | core/agent: Agent.full_screen; core/codenav: CodeNav.hover_due_at, CodeNav.view, Msg, View.hover; core/docs: Docs.edit_cursor, Docs.edit_line, Docs.edit_version, Docs.library_view, Docs.read_cursor, Docs.read_line_count, Docs.read_row_text, Docs.read_scroll, Docs.read_to_source; core/editor: Pass; core/library: View.current, View.peek; core/media: Sound.focused; core/root: App, App.agent, App.codenav, App.docs, App.focus, App.now, App.overlays, App.sound, Commands, Overlays.top, Pointed, Pointed.under, Taken.closed, Taken.locate, Taken.scrolled, Target, WritePlan.rows, core::app::code_nav::fn, core::app::code_nav::hover::lay::fn, core::app::codenav::fn, core::app::fit::fn, core::app::info::fn, core::app::link_open::fn, core::ui::code_hover::fn, core::ui::read_plan::fn; core/shared: At.instant, Focus, Here, Here.width, Name, Shown, Spot, WrittenRows.spans, core::shared::row_span::fn; keys: KeyCode, KeyEvent, KeyEvent.code, KeyEvent.kind, KeyEvent.modifiers, KeyEventKind, KeyModifiers.is_empty, Pane; text: Region, text::editor::fn, text::select::fn |
| `core::app::code_nav::hover::lay` | 0.00 | 0 | 4 | text: Rendered.lines, Rendered.rows, Row, text::markdown::code::fn, text::markdown::fn |
| `core::app::code_nav::occurrences` | 0.00 | 0 | 22 | core/agent: Agent.full_screen; core/codenav: CodeNav.occ_due_at, CodeNav.view, Msg, View.marks; core/docs: Docs.edit_cursor, Docs.edit_line, Docs.edit_path, Docs.edit_version, Docs.library_view, Docs.read_cursor, Docs.read_line_count, Docs.read_to_shown, Docs.writing; core/editor: Pass; core/library: View.current, View.peek; core/root: App, App.agent, App.codenav, App.docs, App.focus, App.now, App.overlays, Commands, Overlays.top, Taken.look, core::app::code_nav::fn, core::app::code_nav::hover::fn, core::app::codenav::fn, core::app::fit::fn, core::app::info::fn, core::app::link_open::fn, core::app::lsp::fn, core::ui::read_plan::fn; core/shared: At, At.instant, Focus |
| `core::app::code_nav::places` | 0.00 | 0 | 13 | core/codenav: Msg; core/root: App, App.overlays, Commands, Overlay, Overlays.has, core::app::code_nav::fn, core::app::code_nav::search::fn, core::app::codenav::fn, core::app::info::fn; core/shared: Answer, Kind, Place.clone, Symbol, Symbol.place |
| `core::app::code_nav::search` | 0.00 | 0 | 21 | core/codenav: Msg; core/docs: Docs.find_view, Docs.library_view; core/find: View.tab; core/library: View.current; core/root: App, App.docs, App.focus, App.now, App.overlays, App.state, Commands, Overlay, Overlays.has, Taken.asked, core::app::code_nav::places::fn, core::app::codenav::fn, core::app::find::fn, core::app::info::fn, core::app::lsp::fn; core/shared: Answer, At.instant, Focus, Kind, Place, Place.text, State.session, Symbol |
| `core::app::commands` | 0.00 | 0 | 1 | core/root: Cmd |
| `core::app::conflict` | 0.00 | 0 | 26 | core/conflicts: Light, Msg, Side, View.explanation, View.name, View.words; core/docs: Docs.backup_holds, Docs.conflicts_view, Docs.moves_refused, Docs.texts_in_no_file, Docs.writes, Docs.writing, Msg; core/root: App, App.docs, App.keys, App.now, App.quit, App.status, Commands, Pointed, Target, core::app::files::fn, core::app::files_apply::fn, core::app::info::fn, core::app::write_large::fn, core::ui::conflict::fn; core/shared: Api, At.instant, FileOp, Names.agent; core/status: Msg; core/writes: Msg, View.again, Writes.stopped_for, Writes.unsaved, Writes.view; keys: KeyCode, KeyEvent, KeyEvent.code, Keymap.get |
| `core::app::count` | 0.00 | 0 | 16 | core/agent: Agent.threads; core/docs: Docs.find_view, Docs.writing; core/find: View.searching, View.walking; core/root: App, App.agent, App.docs, App.now, App.responsiveness, Cmd, Commands, Commands.root, SafeCmd; core/shared: At.instant, At.local, Trigger, core::shared::fn; core/transcript: Threads.values; keys: Pane; responsiveness: Responsiveness.drawn, Responsiveness.end, Responsiveness.framed, Responsiveness.frames, Responsiveness.input, Responsiveness.ran, Responsiveness.take, Stamp, Work; text: Region |
| `core::app::cursor_map` | 0.00 | 0 | 11 | core/docs: Docs.edit_cursor, Docs.edit_lines, Docs.read_cursor, Docs.read_to_shown, Docs.read_to_source, Msg; core/editor: Msg, Pass; core/root: App, App.docs, Commands, core::app::files_apply::fn, core::app::fit::fn, core::app::info::fn, core::ui::read_plan::fn |
| `core::app::date_keys` | 0.00 | 0 | 14 | core/docs: Msg, Out; core/editor: Msg, Out; core/root: App, App.keys, Commands, core::app::chat::inputs::fn, core::app::docs_calls::fn, core::app::files_apply::fn; keys: KeyCode, KeyEvent, KeyEvent.code, Keymap.get, Pane; text: DateKey |
| `core::app::decor_ask` | 0.00 | 0 | 17 | core/agent: Agent.threads, Agent.view; core/docs: Docs.find_view, Docs.float_open, Docs.highlight_asks_in; core/editor: Pass; core/find: View.preview; core/root: App, App.agent, App.docs, App.focus, App.now, App.screen, Base, ChatView.rows, ChatView.shown, ChatView.start_rows, ChatView.tail, ChatView.transcript, Cmd, Commands, ScreenLayout.base, Shown.asks, Shown.drawn, Shown.len, Transcript.on, core::app::info::fn, core::ui::screen::fn; core/shared: Focus; text: Highlight, text::decor::fn |
| `core::app::delta` | 0.00 | 0 | 19 | core/docs: Docs.library_view, Docs.path_in, Docs.version_in, Docs.writes_in, Docs.writing, Msg; core/editor: Pass; core/library: View.current; core/root: App, App.docs, App.focus, App.now, Commands, DeltaPlan.inner, ScreenLayout.pane, core::app::files::fn, core::app::fit::fn, core::app::info::fn, core::app::work::fn, core::app::work::recap::fn, core::ui::delta_pane::fn, core::ui::screen::fn; core/shared: Focus; core/work: Msg; text: DiffAsk, text::memo::fn |
| `core::app::docs_calls` | 0.00 | 0 | 6 | core/docs: Cmd, Msg, Out; core/root: App, App.docs, App.now, Commands, core::app::files_apply::fn |
| `core::app::events` | 0.00 | 0 | 33 | core/agent: Agent.threads, Heard, Msg, Out, core::agent::fn; core/composer: Msg; core/docs: Msg; core/editor: Msg; core/hold: Msg; core/jobs: Msg; core/root: App, App.agent, App.cfg, App.now, App.state, Cmd, Commands, Commands.link, Commands.terms, Config.threads_key, SafeCmd, Task, core::app::chat_keys::fn, core::app::cmd::fn, core::app::events::said::fn, core::app::files_apply::fn, core::app::forks::fn, core::app::hold::fn, core::app::info::fn, core::app::questions::fn, core::app::side_chat::fn, core::app::side_info::fn; core/shared: Cmd, Event, Item, State.session, State.set_session; core/side_chats: core::agent::side_chats::names::fn; core/transcript: Msg, Threads.get |
| `core::app::events::said` | 0.00 | 0 | 39 | core/agent: Msg, Out; core/hold: core::agent::hold::fn; core/jobs: Out; core/root: App, App.cfg, App.state, Cmd, Commands, Commands.link, Commands.terms, Config.threads_key, Out, SafeCmd, Task, core::app::at_keys::fn, core::app::attention::fn, core::app::board::fn, core::app::chat::asks::fn, core::app::chat::fn, core::app::chat::inputs::fn, core::app::cli::fn, core::app::cli::forks::fn, core::app::cmd::fn, core::app::conflict::fn, core::app::events::fn, core::app::files::fn, core::app::forks::fn, core::app::info::fn, core::app::new::fn, core::app::side_info::fn, core::app::steps::fn, core::app::terminal::fn, core::app::work::meta::fn, core::app::work::names::fn, core::app::work::recap::fn, core::app::work::review::fn, core::app::work::title::fn; core/shared: Cmd, Names.fill, Outgoing, State.drafts, State.session, core::shared::fn |
| `core::app::field_keys` | 0.00 | 0 | 33 | core/docs: Docs.float_open, Docs.tree_view, Docs.writing, FieldAt, FieldMsg, Msg, Out; core/editor: Msg; core/root: App, App.docs, App.held, App.keys, App.now, Ask, Cmd, Commands, Overlay, Panel, PasteInto, Told, core::app::base_pick::fn, core::app::chat::inputs::fn, core::app::count::fn, core::app::docs_calls::fn, core::app::files_apply::fn, core::app::find::fn, core::app::held::fn, core::app::info::fn, core::app::input::fn, core::app::overlays::fn, core::app::pointer::fn, core::app::tree::fn, core::app::undo::fn; core/shared: At.instant; core/tree: View.filter; keys: KeyEvent, Keymap.get, Pane; text: Typed |
| `core::app::files` | 0.00 | 0 | 41 | core/agent: Msg; core/docs: Docs.edit_path, Docs.float_open, Docs.last_look, Docs.library_view, Msg, Out; core/editor: Mode, Msg, Out; core/library: View.current, View.notes_dir; core/look: Msg; core/root: App, App.cfg, App.docs, App.focus, App.now, App.state, Commands, Config.root, Msg, core::app::branch::fn, core::app::chip_keys::tools::fn, core::app::conflict::fn, core::app::cursor_map::fn, core::app::events::fn, core::app::files_apply::fn, core::app::files_open::fn, core::app::float::fn, core::app::info::fn, core::app::library::fn, core::app::modes::fn, core::app::note_tabs::colors::fn, core::app::note_tabs::fn, core::app::steps::fn, core::app::undo::fn, core::app::version::fn, core::app::work::fn, core::app::work::meta::fn, core::app::write_large::fn, core::ui::read_plan::fn; core/shared: Focus, Look, Place, State.session, core::shared::fn; core/titles: core::agent::titles::fn; text: text::note_names::fn |
| `core::app::files::news` | 0.00 | 0 | 38 | core/agent: Msg; core/docs: Msg, News, Out; core/hold: Msg; core/jobs: Msg; core/library: News; core/recaps: Msg; core/root: App, App.docs, App.now, App.overlays, App.quit, App.state, Commands, Overlay, Overlays.has, core::app::attention::fn, core::app::branch::fn, core::app::chip_keys::tools::fn, core::app::events::fn, core::app::files::fn, core::app::files_apply::fn, core::app::files_apply::moves::fn, core::app::find::fn, core::app::info::fn, core::app::library::fn, core::app::new::loaded::fn, core::app::tips::fn, core::app::tree::fn, core::app::undo::fn, core::app::version::fn, core::app::wake::fn, core::app::work::fn, core::app::work::recap::fn, core::app::worktree::fn; core/shared: AfterWrite, At.instant, Changed, Changed.absent, Changed.follow, Changed.git, Changed.notes, Changed.structure, Changed.worktree, State.tree; core/tips: Msg; core/writes: Msg, Out |
| `core::app::files_apply` | 0.00 | 0 | 32 | core/docs: Cmd, Cmd.with_root, Docs.as_now, Docs.complete_folder, Docs.moves_under, Docs.prompt_waits, Docs.tree_moves_under, FieldAt, Msg, Out; core/editor: Out; core/root: App, App.cfg, App.docs, App.focus, App.keys, App.now, App.state, Cmd, Commands, Commands.files, Config.root, Own, SafeCmd, Task, core::app::cmd::fn, core::app::conflict::fn, core::app::field_keys::fn, core::app::files::fn, core::app::files_apply::moves::fn, core::app::files_open::fn, core::app::find::fn, core::app::info::fn, core::app::library::fn, core::app::library_said::fn, core::app::new::loaded::fn, core::app::tree::fn, core::app::work::fn; core/shared: FileOp, Focus, Refusal, State.moves; keys: KeyEvent, Keymap.get |
| `core::app::files_apply::moves` | 0.00 | 0 | 25 | core/agent: Msg; core/docs: Docs.held_after, Docs.moves_into, Docs.moves_under, Docs.tree_moves_under, Follow, Msg; core/logs: Msg; core/root: App, App.cfg, App.docs, App.quit, App.state, Cmd, Commands, Config.root, SafeCmd, core::app::chip_keys::tools::fn, core::app::cmd::fn, core::app::conflict::fn, core::app::events::fn, core::app::files_apply::fn, core::app::find::fn, core::app::info::fn, core::app::library::fn, core::app::tree::fn, core::app::version::fn; core/shared: FileOp, State.files, State.forget_note, State.move_note, State.recent; core/titles: Msg; core/transcript: Msg; core/writes: Msg |
| `core::app::files_open` | 0.00 | 0 | 35 | core/agent: Msg; core/composer: Msg; core/docs: Cmd.see_from, Docs.float_open, Docs.library_view, Docs.read_line_count, Docs.read_row_of_line, Docs.read_to_shown, Docs.writing, Msg; core/editor: Msg, Pass, TextPlace; core/library: View.opening, View.place; core/root: App, App.docs, Cmd, Commands, Commands.files, Msg, ScreenLayout.main, ScreenLayout.note_area, core::app::chip_keys::fn, core::app::delta::fn, core::app::events::fn, core::app::files::fn, core::app::files_apply::fn, core::app::fit::fn, core::app::fit::model::fn, core::app::info::fn, core::app::library::fn, core::app::read::large::fn, core::app::side_info::fn, core::app::tree::fn, core::ui::layout::fn, core::ui::read::fn, core::ui::read_plan::fn, core::ui::screen::fn; core/shared: Place, StepOutput, StepOutput.lines, StepOutput.title, Visible, Wrap, core::shared::fn |
| `core::app::find` | 0.00 | 0 | 59 | core/agent: Agent.full_screen, Msg; core/docs: Docs.find_view, Docs.float_open, Docs.is_there, Docs.library_view, Docs.tag_patterns, Docs.titles, Docs.writing, FieldAt, Msg, Out; core/editor: Mode, Msg, Pass; core/find: Msg, Out, View.searching, View.walking; core/hold: Msg; core/library: View.current; core/look: Look.open, Msg; core/root: App, App.agent, App.cfg, App.docs, App.find_back, App.focus, App.keys, App.look, App.now, App.overlays, App.state, Cmd, Commands, Config.agent_env, Config.notes_dir, Config.root, Config.user_config, Msg, Overlay, Overlays.has, SafeCmd, Task, core::app::chat::asks::fn, core::app::chat::fn, core::app::cmd::fn, core::app::code_nav::search::fn, core::app::events::fn, core::app::field_keys::fn, core::app::files::fn, core::app::files_apply::fn, core::app::fn, core::app::info::fn, core::app::jumps::fn, core::app::modes::fn, core::app::note_tabs::fn, core::app::pointer::fn, core::app::selection::fn, core::app::tree::fn, core::app::version::fn, core::ui::find::fn; core/shared: AgentEnv.sources, At.local, FindRules, Focus, Opened, Place, Settings, Settings.find, State.recent, State.session, Symbol, core::shared::renamed::fn; core/terms_io: Msg; keys: KeyCode, KeyEvent, KeyEvent.code, Keymap.get, keys::act::resolve::fn |
| `core::app::fit` | 0.00 | 0 | 46 | core/agent: Msg; core/docs: Docs.float_open, Docs.read_cursor, Docs.read_last_row, Docs.read_scroll, Docs.writes_in, Docs.writing, Msg; core/editor: Msg, Pass; core/rekey: Msg; core/root: App, App.docs, App.focus, App.now, App.overlays, App.screen, App.side, App.sized, App.state, ChatPlaces.terminal, Commands, Frame.hits, Msg, Overlay, Overlays.top, ScreenLayout, ScreenLayout.editor_area, ScreenLayout.main, ScreenLayout.note_area, ScreenLayout.pane, ScreenLayout.panes, ScreenLayout.terminal_size, Target, WritePlan, WritePlan.col, WritePlan.rows, WritePlan.vrow, core::app::delta::fn, core::app::events::fn, core::app::files_open::fn, core::app::find::fn, core::app::fit::chat::fn, core::app::fit::model::fn, core::app::fit::place::fn, core::app::input::focus::fn, core::app::overlays::fn, core::app::read::large::fn, core::app::rekey::fn, core::app::tree::fn, core::app::work::fn, core::app::work::review::fn, core::ui::chat_plan::fn, core::ui::delta_pane::fn, core::ui::float::fn, core::ui::fn, core::ui::read_plan::fn, core::ui::screen::fn, core::ui::tree::fn, core::ui::write::fn; core/shared: At, Focus, State.tree, WrittenRows.total; core/side: Msg; core/terms_io: Msg; text: Decor |
| `core::app::fit::model` | 0.00 | 0 | 19 | core/docs: Docs.held_version, Docs.library_view, Docs.path_in, Docs.read_document_key, Docs.read_rows_current, Docs.read_same_text, Docs.read_scroll_in, Docs.text_of, Docs.written_anchor_in, Docs.written_current_in, Docs.written_live_in, Docs.written_moved_in, Msg; core/editor: Body, Change, Msg, Pass; core/library: View.current, View.peek; core/root: App, App.docs, App.machine, App.sized, Commands, Facts.plain_past, WritePlan.col, WritePlan.head, WritePlan.vrow, core::app::files_apply::fn, core::app::fit::fn, core::app::fit::place::fn, core::app::info::fn, core::ui::read_plan::fn, core::ui::write::fn; text: Mark, text::windows::fn |
| `core::app::fit::place` | 0.00 | 0 | 10 | core/docs: Docs.read_places_in, Docs.read_places_moved_in, Docs.text_place_in, Msg; core/editor: Msg, Pass; core/root: App, App.docs, Commands, core::app::files_apply::fn, core::app::fit::fn, core::app::info::fn, core::ui::read_plan::fn |
| `core::app::float` | 0.00 | 0 | 20 | core/docs: Docs.edit_path, Docs.float_failed, Docs.float_open, Docs.writing, Msg; core/editor: Msg; core/root: App, App.cfg, App.docs, App.keys, Commands, Config.notes_off, core::app::count::fn, core::app::date_keys::fn, core::app::files::fn, core::app::files_apply::fn, core::app::files_open::fn, core::app::find::fn, core::app::input::fn, core::app::selection::copy::fn, core::app::steps::fn, core::app::work::title::fn, core::app::write::fn; keys: KeyEvent, Keymap.get, Pane |
| `core::app::forks` | 0.00 | 0 | 35 | core/agent: Agent.sides, Msg, Out; core/composer: Msg; core/root: App, App.agent, App.cfg, App.fork_waits, App.state, Commands, Config.threads_key, Then, WaitMsg, WaitOut, Waiting, core::app::chat::asks::fn, core::app::chat::fn, core::app::chat::inputs::fn, core::app::cli::forks::fn, core::app::cmd::fn, core::app::events::fn, core::app::forks::io::fn, core::app::info::fn, core::app::questions::fn, core::app::side_chat::fn, core::app::side_chat::keys::fn, core::app::side_info::fn; core/shared: Ask, Item, Question, Question.shown, Question.text, State.fork_numbers, State.session, State.take_session, State.threads, core::shared::fn; core/side_chats: Msg, SideChats.of, core::agent::side_chats::names::fn; core/transcript: Msg, core::agent::transcript::thread::fn; text: text::session_ids::fn |
| `core::app::fresh` | 0.00 | 0 | 14 | core/agent: Msg; core/root: App, App.cfg, App.state, Commands, Config.threads_key, core::app::chat::asks::fn, core::app::cmd::fn, core::app::events::fn, core::app::side_chat::keys::fn; core/shared: Cmd, Outgoing, Outgoing.question, Outgoing.text, State.names, State.take_session, core::shared::fn; core/transcript: Msg, core::agent::transcript::thread::fn |
| `core::app::handoff` | 0.00 | 0 | 3 | core/shared: Command, Kind, Profile, Profile.cli, Profile.handoff, Profile.kind |
| `core::app::held` | 0.00 | 0 | 7 | core/root: App, App.held, App.now, Ask, Commands, Commands.root, Held.waits, Told, core::app::step::fn; core/shared: At.instant |
| `core::app::hold` | 0.00 | 0 | 15 | core/agent: Agent.hold, Msg; core/hold: Msg; core/root: App, App.agent, App.keys, App.now, Commands, core::app::cli::forks::fn, core::app::count::fn, core::app::events::fn, core::app::info::fn, core::app::undo::fn; core/shared: At.instant, Names.cli; keys: KeyEvent, Keymap.get, Keymap.key, Pane |
| `core::app::info` | 0.00 | 0 | 47 | core/agent: Agent.agent_name, Agent.agent_waits_since, Agent.sides, Agent.view, Msg; core/base_pick: BasePick, BasePick.armed; core/composer: Msg; core/docs: Docs.float_in, Docs.large_warning, Docs.library_view, Docs.note_facts, Docs.note_index, Docs.path_in, Docs.structure_warning, Docs.words_for, Docs.worktree_of, Docs.writes_in, Docs.writing; core/editor: Pass; core/library: View.current, View.has_structure, View.has_structure_file, View.in_repo, View.notes_dir, View.open_missing, View.root, View.structure_error, View.sync_label; core/look: Look.open, Look.view, Shown.theme; core/root: App, App.agent, App.base_pick, App.cfg, App.docs, App.identity, App.look, App.now, App.red, App.side, App.sized, App.start_waits, App.state, App.status, App.width_default, ChatView.pinned, ChatView.shown, Commands, Config.agent, Config.agent_env, Config.notes_dir, Config.notes_repo, Config.programs, Config.root, ReadPlan.over_limit, ReadPlan.word_count, ReadPlan.word_limit, ScreenLayout.main, ScreenLayout.note_area, WritePlan.over_limit, WritePlan.word_count, WritePlan.word_limit, core::app::chat::asks::fn, core::app::chat::fn, core::app::cmd::fn, core::app::conflict::fn, core::app::events::fn, core::app::fit::fn, core::app::fn, core::app::handoff::fn, core::app::new::fn, core::app::side_info::fn, core::app::tree::fn, core::app::version::fn, core::ui::read_plan::fn, core::ui::screen::fn; core/shared: AgentEnv.agents_error, At.instant, Command, Facts, Names, Names.agent, Profile, Programs.handoff, State.code_column, State.column, State.session, Theme, core::shared::fn, core::shared::profile::fn, core::shared::theme::fn; core/side: SidePanels; core/side_chats: SideChats.shown; core/status: Msg; core/transcript: core::agent::transcript::thread::fn; text: text::code::fn |
| `core::app::input` | 0.00 | 0 | 69 | core/agent: Agent.at_open, Agent.full_screen, Agent.hold, Agent.slash_open, Agent.view, Msg; core/composer: Msg; core/docs: Docs.delta_open, Docs.float_open, Docs.library_view, Docs.tree_view, Docs.writing; core/editor: Pass; core/help: Msg; core/jobs: Msg; core/key_seq: KeySeq.follows, Msg, Seq; core/library: View.confirm, View.prompt; core/look: Look.open; core/media: Msg; core/pointer: Msg; core/recaps: Msg; core/root: App, App.agent, App.docs, App.focus, App.key_help, App.key_seq, App.keys, App.look, App.overlays, App.state, App.tab_run, ChatView.shown, ChatView.transcript, Commands, Msg, Overlay, Overlays.has, Panel, Route, Transcript.on, core::app::at_keys::fn, core::app::chat::fn, core::app::chat::inputs::fn, core::app::chat_keys::fn, core::app::chip_keys::tools::fn, core::app::cli::fn, core::app::code_nav::fn, core::app::code_nav::hover::fn, core::app::conflict::fn, core::app::count::fn, core::app::date_keys::fn, core::app::delta::fn, core::app::events::fn, core::app::find::fn, core::app::float::fn, core::app::hold::fn, core::app::info::fn, core::app::input::overlay_keys::fn, core::app::modes::fn, core::app::mouse::fn, core::app::note_tabs::fn, core::app::overlays::fn, core::app::pointer::fn, core::app::read::fn, core::app::selection::copy::fn, core::app::side_info::fn, core::app::sound::fn, core::app::tab::fn, core::app::terminal::fn, core::app::transcript_keys::fn, core::app::tree::fn, core::app::version::fn, core::app::write::fn, core::app::write_large::fn; core/shared: Focus, State.session, State.tree; core/terms_io: Msg; core/tree: View.filter; keys: Key, KeyEvent, KeyEvent.modifiers, KeyModifiers, KeyModifiers.contains, KeyModifiers.intersects, Keymap.act, Keymap.get, Keymap.get_or_plain, Pane, keys::act::resolve::fn |
| `core::app::input::focus` | 0.00 | 0 | 7 | core/agent: Msg; core/root: App, App.focus, Commands, Msg, core::app::events::fn, core::app::fit::fn; core/shared: Focus |
| `core::app::input::overlay_keys` | 0.00 | 0 | 24 | core/root: App, App.keys, App.overlays, Commands, Msg, Overlay, Overlays.has, core::app::base_pick::fn, core::app::chip_keys::fn, core::app::cli::codex_keys::fn, core::app::conflict::fn, core::app::count::fn, core::app::files_apply::fn, core::app::find::fn, core::app::float::fn, core::app::input::fn, core::app::rekey::fn, core::app::sound::fn, core::app::tips::fn, core::app::undo::fn, core::app::watch_limit::fn, core::app::worktree::fn; keys: KeyEvent, KeyEvent.modifiers, KeyModifiers, KeyModifiers.intersects, Keymap.act, Keymap.get, Pane |
| `core::app::jumps` | 0.00 | 0 | 20 | core/docs: Docs.float_open, Docs.is_there, Docs.library_view, Docs.read_line_count, Docs.read_place; core/editor: Pass; core/library: View.current; core/root: App, App.cfg, App.docs, App.focus, Commands, Config.root, Pointed, Target, core::app::cmd::fn, core::app::files::fn, core::app::fit::fn, core::app::info::fn, core::app::note_tabs::fn, core::app::version::fn; core/shared: Focus, LastDoc, Place; core/tabs: Out, SessionMsg, Went.gone, Went.to |
| `core::app::leaving` | 0.00 | 0 | 11 | core/root: App, App.leaving, App.now, App.quit, Cmd, Commands, Msg, Out, core::app::background::fn, core::app::cli::fn, core::app::count::fn, core::app::info::fn, core::app::input::fn; core/shared: At.instant |
| `core::app::library` | 0.00 | 0 | 19 | core/docs: Msg, Out; core/library: Msg, Out; core/root: App, App.cfg, Commands, Config.root, core::app::docs_calls::fn, core::app::files::fn, core::app::files_apply::fn; core/shared: FileOp, Other, Place, Refusal, Ticket, Visible, Wrap; keys: KeyEvent; text: Shared |
| `core::app::library_said` | 0.00 | 0 | 17 | core/library: Out; core/root: App, App.cfg, Cmd, Commands, Config.root, SafeCmd, core::app::files::fn, core::app::files::news::fn, core::app::files_apply::fn, core::app::files_apply::moves::fn, core::app::files_open::fn, core::app::info::fn, core::app::library::fn, core::app::note_tabs::fn, core::app::tree::fn, core::app::worktree::fn; core/shared: FileRequest |
| `core::app::link_open` | 0.00 | 0 | 40 | core/agent: Agent.threads, Agent.view, Msg; core/docs: Docs.code_line_run, Docs.edit_cursor, Docs.edit_line, Docs.edit_path, Docs.float_open, Docs.library_view, Docs.read_cursor, Docs.read_line_count, Docs.read_to_source, Docs.worktree_of, Msg; core/editor: Msg, Pass; core/library: View.current, View.notes_dir, View.opening; core/link_open: CodeLine, Msg, NoLink, Out; core/root: App, App.agent, App.cfg, App.docs, App.focus, App.link_open, App.state, ChatView.rows, ChatView.transcript, Cmd, Commands, Config.root, Msg, SafeCmd, Shown.source_at, Shown.text, TabChange, Task, Transcript.cursor, core::app::code_nav::comments::fn, core::app::code_nav::fn, core::app::events::fn, core::app::files::fn, core::app::files_apply::fn, core::app::fit::fn, core::app::info::fn, core::app::input::fn, core::app::jumps::fn, core::app::note_tabs::fn, core::app::steps::fn, core::app::transcript_keys::fn, core::app::version::fn, core::ui::read_plan::fn; core/shared: Focus, Kind, State.session; keys: Pane |
| `core::app::lsp` | 0.00 | 0 | 21 | core/codenav: CodeNav, CodeNav.indexing, CodeNav.ready, CodeNav.server, CodeNav.subs, CodeNav.wake_at, CodeNav.wants_text, Msg; core/docs: Docs.held_text, Docs.held_version, Docs.library_view, Docs.worktree_of; core/library: View.current; core/root: App, App.cfg, App.codenav, App.docs, App.now, App.state, Commands, Config.agent_env, Config.root, Sub, Taken.asked, core::app::code_nav::comments::fn, core::app::code_nav::fn, core::app::code_nav::hover::fn, core::app::code_nav::occurrences::fn, core::app::codenav::fn, core::app::new::loaded::fn; core/shared: AgentEnv.off, AgentEnv.untrusted, At.instant, Settings, Settings.lsp, Shows, State.session, core::shared::lsp::entry::fn |
| `core::app::mouse` | 0.00 | 0 | 44 | core/agent: Agent.full_screen, Agent.hold, Agent.pane_slot, Msg; core/docs: Docs.float_open, Docs.read_row_text, Docs.read_scroll, Docs.writing, Msg; core/editor: Msg, Pass; core/jobs: Msg; core/key_seq: Msg; core/pointer: Msg; core/recaps: Msg; core/root: App, App.agent, App.docs, App.focus, App.key_seq, App.keys, App.state, App.tab_run, Commands, Msg, Pointed, Pointed.kind, Pointed.mods, ScreenLayout.pane, ScreenLayout.panes, Target, core::app::cmd::fn, core::app::code_nav::hover::fn, core::app::delta::fn, core::app::events::fn, core::app::files_apply::fn, core::app::fit::fn, core::app::info::fn, core::app::jumps::fn, core::app::mouse::clicks::fn, core::app::pointer::fn, core::app::read::fn, core::app::selection::fn, core::app::steps::fn, core::app::tasks::fn, core::app::terminal_mouse::fn, core::app::transcript_mouse::fn, core::app::tree::fn, core::app::work::fn, core::app::write_rows::fn, core::ui::screen::fn; core/shared: Focus, State.widths; core/terms_io: Msg; keys: MouseButton, MouseEventKind; text: Region, Selection, text::select::fn |
| `core::app::mouse::buttons` | 0.00 | 0 | 21 | core/agent: Msg; core/media: Msg; core/root: App, Commands, Msg, Pointed, Target, core::app::chat::fn, core::app::count::fn, core::app::events::fn, core::app::find::fn, core::app::leaving::fn, core::app::side_chat::keys::fn, core::app::sound::fn, core::app::spec::fn, core::app::terminal::fn, core::app::upgrade::fn; core/shared: core::shared::fn; core/terms_io: Msg; core/version: Msg; keys: Pane |
| `core::app::mouse::clicks` | 0.00 | 0 | 37 | core/composer: ChipMove, Msg; core/look: Msg; core/pointer: Msg; core/root: App, App.focus, App.overlays, Commands, Msg, Overlay, Overlays.top, Pointed, Pointed.kind, Route, Target, core::app::base_pick::fn, core::app::chip_keys::fn, core::app::chip_keys::tools::fn, core::app::cli::codex_keys::fn, core::app::conflict::fn, core::app::count::fn, core::app::find::fn, core::app::float::fn, core::app::input::focus::fn, core::app::modes::fn, core::app::mouse::buttons::fn, core::app::mouse::fn, core::app::note_tabs::fn, core::app::pointer::fn, core::app::rekey::fn, core::app::side_info::fn, core::app::sound::fn, core::app::tips::fn, core::app::tree::fn, core::app::undo::fn, core::app::watch_limit::fn; core/shared: Focus; keys: MouseButton, MouseEventKind, Pane |
| `core::app::msg` | 0.00 | 0 | 28 | core/agent: Msg; core/base_pick: Msg; core/codenav: Msg; core/codex_trust: Msg; core/copies: Msg; core/docs: News; core/link_open: News; core/look: Msg; core/media: Msg; core/pointer: Msg; core/rekey: Msg; core/root: Msg, Overlay, Own, PasteInto, Pointed, Saved, Why; core/shared: FileOp, Focus, Refusal, Setting; core/status: Msg; core/syntax_ask: Msg; core/tips: Msg; core/version: Msg; core/watch_limit: Msg; keys: KeyEvent |
| `core::app::new::loaded` | 0.00 | 0 | 24 | core/agent: Msg; core/chat_input: Msg; core/docs: Docs.library_view, Msg; core/library: View.current; core/logs: Msg; core/look: Msg; core/root: App, App.docs, App.focus, App.now, App.start_waits, App.state, Commands, Saved, Saved.logs, Saved.state, core::app::events::fn, core::app::files::fn, core::app::find::fn, core::app::forks::fn, core::app::info::fn, core::app::library::fn, core::app::modes::fn, core::app::new::fn, core::app::note_tabs::colors::fn, core::app::note_tabs::fn, core::app::tree::fn; core/shared: Focus, State.drafts, State.moves, State.theme, State.tree, State.tree_all, State.tree_view, core::shared::theme::fn |
| `core::app::note_tabs::colors` | 0.00 | 0 | 24 | core/docs: Docs.all_tabs, Docs.as_is, Docs.head_moved, Docs.is_there, Docs.library_view, Docs.rule_stamps, Docs.tabs, Docs.tree_view, Msg, News, Out; core/editor: Pass; core/library: View.current; core/root: App, App.cfg, App.docs, App.state, Cmd, Commands, Config.root, SafeCmd, Task, core::app::docs_calls::fn, core::app::files_apply::fn, core::app::lsp::fn, core::app::new::loaded::fn, core::app::note_tabs::fn, core::app::version::fn; core/shared: State.session; core/tabs: SessionMsg; core/tree: View.walks; core/whose: Files, Msg, Whose |
| `core::app::pointer` | 0.00 | 0 | 15 | core/agent: Msg; core/pointer: Msg, Out; core/root: App, App.now, App.pointer, Cmd, Commands, Msg, core::app::cmd::fn, core::app::events::fn, core::app::input::focus::fn, core::app::link_open::fn, core::app::mouse::fn, core::app::selection::fn, core::app::wake::fn; core/shared: At.instant |
| `core::app::query` | 0.00 | 0 | 26 | core/agent: Agent; core/codenav: CodeNav; core/docs: Docs; core/help: KeyHelp, KeyHelp.problems; core/look: Look; core/media: Sound; core/pointer: Pointer; core/rekey: Rekey; core/root: App, App.agent, App.cfg, App.codenav, App.docs, App.focus, App.key_help, App.leaving, App.look, App.machine, App.now, App.overlays, App.pointer, App.quit, App.red, App.rekey, App.screen, App.sound, App.state, App.status, App.tab_run, App.tips, App.update, Config, Config.root, Facts, Leaving, Leaving.ends, Overlay, Overlays, TabRun, core::app::cli::fn, core::app::conflict::fn, core::app::count::fn, core::app::find::fn; core/shared: At, Focus, State; core/status: Status; core/tips: Tips; core/version: Update, Update.view, View.upgrades |
| `core::app::questions` | 0.00 | 0 | 17 | core/agent: Agent.input_empty, Agent.threads, Msg; core/root: App, App.agent, App.keys, Commands, core::app::attention::fn, core::app::chat::inputs::fn, core::app::events::fn, core::app::info::fn, core::app::side_info::fn; core/shared: Ask, Item; core/transcript: Choice, Msg, Thread, Threads.get; keys: KeyEvent, Keymap.get |
| `core::app::read` | 0.00 | 0 | 48 | core/agent: Agent.view, Msg; core/docs: Docs.read_cursor, Docs.read_head_rows, Docs.read_row_is_note, Docs.read_selects, Docs.say_key, Msg, Out; core/editor: Msg, Out, Pass; core/link_open: NoLink; core/look: Msg; core/pointer: Msg; core/root: App, App.agent, App.docs, App.state, ChatView.shown, Commands, Msg, core::app::chat::fn, core::app::cmd::fn, core::app::conflict::fn, core::app::delta::fn, core::app::docs_calls::fn, core::app::events::fn, core::app::files::fn, core::app::files_apply::fn, core::app::fit::fn, core::app::float::fn, core::app::info::fn, core::app::input::fn, core::app::jumps::fn, core::app::library::fn, core::app::link_open::fn, core::app::modes::fn, core::app::note_tabs::fn, core::app::pointer::fn, core::app::read::large::fn, core::app::say::fn, core::app::selection::fn, core::app::spec::fn, core::app::steps::fn, core::app::upgrade::fn, core::app::version::fn, core::app::work::fn, core::app::work::recap::fn, core::app::work::review::fn; core/shared: Other, State.show_recap; core/version: Msg; keys: Pane |
| `core::app::read::large` | 0.00 | 0 | 16 | core/docs: Docs.large_lines, Docs.large_open, Docs.large_shows, Docs.library_view, Docs.writing, Msg; core/editor: Pass; core/large: Msg; core/library: View.peek, View.refused; core/root: App, App.docs, Commands, ScreenLayout.main, ScreenLayout.note_area, core::app::files_apply::fn, core::app::files_open::fn, core::app::info::fn, core::app::library::fn, core::app::work::fn, core::ui::read_plan::fn, core::ui::screen::fn; core/shared: Move |
| `core::app::rekey` | 0.00 | 0 | 18 | core/help: Msg; core/rekey: Cmd, Msg, Out; core/root: App, App.cfg, App.key_help, App.keys, App.now, App.overlays, App.rekey, Cmd, Commands, Config.agent_env, Msg, Overlay, Pointed, Target, core::app::fit::fn, core::app::info::fn; core/shared: AgentEnv.sources, At.instant, Focus; keys: KeyEvent |
| `core::app::selection` | 0.00 | 0 | 37 | core/agent: Agent.pane_slot, Agent.threads, Agent.view, Msg; core/composer: Msg; core/docs: Docs.edit_cursor, Docs.edit_line, Docs.edit_path, Docs.edit_selected_text, Docs.edit_selection, Docs.float_open, Docs.library_view, Docs.read_cursor, Docs.read_scroll, Docs.read_seed, Docs.read_selection, Docs.read_selection_rows, Docs.read_selection_text, Docs.read_selects_in_table, Docs.read_source_lines, Docs.writing, Msg; core/editor: Msg, Pass; core/library: View.current; core/look: Look.open; core/pointer: Context, Msg; core/root: App, App.agent, App.docs, App.focus, App.look, App.now, ChatView.rows, ChatView.shown, ChatView.transcript, Commands, Msg, Pointed, Pointed.mods, Pointed.moved, ScreenCells, Transcript.selection, Transcript.text, core::app::chat::fn, core::app::chat::inputs::fn, core::app::code_nav::comments::fn, core::app::code_nav::fn, core::app::count::fn, core::app::events::fn, core::app::files_apply::fn, core::app::fit::fn, core::app::info::fn, core::app::pointer::fn, core::app::side_info::fn, core::app::work::fn, core::ui::read_plan::fn; core/shared: Focus, core::shared::chip_text::fn; keys: KeyModifiers; text: Region, Selection, Selection.anchor, Selection.chat, Selection.head, Selection.rect, Selection.region, text::find_member::fn |
| `core::app::selection::copy` | 0.00 | 0 | 19 | core/copies: Msg, Out; core/docs: Msg, Out; core/editor: Msg, Out; core/pointer: Msg; core/root: App, App.copies, App.keys, Cmd, Commands, Commands.clip, core::app::chat::inputs::fn, core::app::count::fn, core::app::docs_calls::fn, core::app::files_apply::fn, core::app::info::fn, core::app::pointer::fn; keys: KeyEvent, Keymap.get, Pane |
| `core::app::side_chat` | 0.00 | 0 | 30 | core/agent: Agent.sides, Agent.threads, Msg, Out; core/composer: Msg, core::agent::chat_input::composer::chips::fn, core::agent::chat_input::composer::fn; core/root: App, App.agent, App.cfg, App.state, Commands, Config.threads_key, core::app::chat::asks::fn, core::app::chat::fn, core::app::chat::inputs::fn, core::app::events::fn, core::app::forks::fn, core::app::info::fn, core::app::side_chat::keys::fn, core::app::side_info::fn; core/shared: Cmd, Item, Outgoing, Outgoing.question, Question, Question.shown, Question.text, State.session, core::shared::fn; core/side_chats: Msg, SideChats.of, SideChats.session_of, core::agent::side_chats::fn, core::agent::side_chats::names::fn; core/transcript: Msg, Threads.get, core::agent::transcript::thread::fn |
| `core::app::side_chat::keys` | 0.00 | 0 | 18 | core/agent: Agent.sides, Msg; core/root: App, App.agent, App.focus, Commands, Msg, Then, core::app::cli::forks::fn, core::app::events::fn, core::app::forks::fn, core::app::forks::io::fn, core::app::info::fn, core::app::side_chat::fn, core::app::side_info::fn; core/shared: Focus, Question, Question.shown, Question.text; core/side_chats: Msg, SideChats.of, SideChats.shown, core::agent::side_chats::names::fn |
| `core::app::side_info` | 0.00 | 0 | 8 | core/agent: Agent.sides; core/root: App, App.agent, App.state, core::app::work::names::fn; core/shared: State.session, core::shared::fn; core/side_chats: SideChats.forks, SideChats.get, SideChats.shown, core::agent::side_chats::names::fn; core/transcript: core::agent::transcript::thread::fn |
| `core::app::sound` | 0.00 | 0 | 18 | core/media: Msg, Out; core/root: App, App.cfg, App.keys, App.overlays, App.sound, Cmd, Commands, Commands.music, Config.agent_env, Msg, Overlay, Pointed, SafeCmd, Target, core::app::info::fn; core/shared: AgentEnv.sources, Setting; keys: KeyCode, KeyEvent, KeyEvent.code, Keymap.get, Keymap.hint, Pane |
| `core::app::spec` | 0.00 | 0 | 28 | core/agent: Agent.chip_labels, Agent.input_blank, Agent.input_text, Agent.slot_runs, Agent.threads, Agent.view, Msg; core/composer: Msg; core/docs: Docs.edit_path, Docs.float_open, Docs.library_view; core/editor: Pass; core/library: View.current, View.notes_dir; core/root: App, App.agent, App.cfg, App.docs, App.keys, App.state, ChatView.shown, Commands, Config.notes_dir, Config.offline, Config.threads_key, core::app::chat::asks::fn, core::app::chat::fn, core::app::cli::fn, core::app::events::fn, core::app::files::fn, core::app::float::fn, core::app::info::fn, core::app::library::fn, core::app::side_info::fn, core::app::version::fn; core/shared: State.session, core::shared::fn; core/terms_io: Msg; core/titles: Msg; core/transcript: Threads.get, core::agent::transcript::thread::fn; keys: Keymap.key, Pane |
| `core::app::step` | 0.00 | 0 | 62 | core/agent: Msg; core/docs: Msg, News; core/editor: Pass; core/link_open: Msg; core/root: App, App.held, App.keys, App.now, App.overlays, App.screen, App.side, App.sized, App.status, App.unfit, App.write_failed, Ask, Cmd, Commands, Msg, Own, Told, Why, core::app::at_keys::fn, core::app::attention::fn, core::app::base_pick::fn, core::app::cli::codex_hooks::fn, core::app::cli::fn, core::app::code_nav::hover::fn, core::app::codenav::fn, core::app::count::fn, core::app::decor_ask::fn, core::app::delta::fn, core::app::events::fn, core::app::field_keys::fn, core::app::files::fn, core::app::files::news::fn, core::app::files_apply::fn, core::app::fit::chat::fn, core::app::fit::fn, core::app::info::fn, core::app::leaving::fn, core::app::library::fn, core::app::link_open::fn, core::app::lsp::fn, core::app::modes::fn, core::app::new::loaded::fn, core::app::note_tabs::colors::fn, core::app::note_tabs::fn, core::app::overlays::fn, core::app::pointer::fn, core::app::rekey::fn, core::app::selection::copy::fn, core::app::sound::fn, core::app::steps::fn, core::app::syntax_question::fn, core::app::tips::fn, core::app::tree::fn, core::app::undo::fn, core::app::upgrade::fn, core::app::version::fn, core::app::wake::fn, core::app::watch_limit::fn, core::app::work::fn, core::app::write_large::fn, core::ui::screen::fn; core/shared: At, At.instant, Setting; core/side: Msg; keys: KeyEvent, Keymap.legacy |
| `core::app::syntax_question` | 0.00 | 0 | 27 | core/agent: Agent.view; core/editor: Pass; core/root: App, App.agent, App.cfg, App.keys, App.now, App.overlays, App.syntaxes, ChatView.shown, Cmd, Commands, Config.agent_env, Config.offline, Config.root, Config.user_config, Overlay, Overlays.has, Pointed, Target, core::app::chat::asks::fn, core::app::chat::fn, core::app::info::fn, core::app::overlays::fn; core/shared: AgentEnv.sources, At.instant, Question, Setting, Settings, Settings.declined; core/syntax_ask: Msg, Out, Shown.question, SyntaxAsk.due, SyntaxAsk.view; keys: KeyCode, KeyEvent, KeyEvent.code, Keymap.get |
| `core::app::tab` | 0.00 | 0 | 11 | core/agent: Msg; core/root: App, App.focus, App.now, App.tab_run, Commands, Msg, TabRun.from_transcript, core::app::events::fn, core::app::input::focus::fn; core/shared: At.instant, Focus; keys: Pane |
| `core::app::task` | 0.00 | 0 | 1 | core/shared: Part |
| `core::app::tasks` | 0.00 | 0 | 15 | core/docs: Docs.edit_cursor, Docs.edit_line, Docs.read_row_of_line, Docs.read_row_text, Docs.read_scroll, Docs.writing, Msg; core/editor: Msg, Pass; core/root: App, App.docs, Commands, WritePlan.rows, core::app::files::fn, core::app::files_apply::fn, core::app::fit::fn, core::app::info::fn, core::ui::read_plan::fn; core/shared: WrittenRows.spans; text: text::markdown::blocks::fn, text::select::fn |
| `core::app::terminal` | 0.00 | 0 | 33 | core/agent: Agent.full_screen, Agent.pane_slot, Agent.result_text, Agent.terminal_results, Agent.threads, Agent.view, Msg; core/composer: Msg; core/docs: Docs.float_in, Docs.float_open, Docs.writing, Msg; core/editor: Mode, Msg, Pass; core/look: Look.open, Msg; core/root: App, App.agent, App.cfg, App.docs, App.focus, App.keys, App.look, ChatView.rows, ChatView.shown, ChatView.transcript, Commands, Config.offline, Config.root, Msg, Transcript.block, Transcript.on, core::app::chat::inputs::fn, core::app::count::fn, core::app::events::fn, core::app::files_apply::fn, core::app::info::fn, core::app::input::fn, core::app::modes::fn, core::app::side_info::fn, core::ui::cli::fn; core/shared: Focus, core::shared::fn, core::shared::session::fn; core/terms_io: Msg; keys: KeyEvent, Keymap.get, Pane; text: text::terminal::fn |
| `core::app::terminal_mouse` | 0.00 | 0 | 18 | core/agent: Agent.full_screen, Msg, Out; core/look: Look.open; core/pointer: Msg; core/root: App, App.agent, App.focus, App.look, Commands, Pointed, Pointed.kind, Pointed.mods, Pointed.moved, Under, core::app::events::fn, core::app::pointer::fn, core::app::selection::fn; core/shared: Focus; core/terms_io: Msg; keys: MouseButton, MouseEventKind; text: Region, Selection |
| `core::app::tips` | 0.00 | 0 | 14 | core/root: App, App.cfg, App.keys, App.overlays, App.tips, Cmd, Commands, Config.agent_env, Overlay, Overlays.has, Pointed, Target; core/shared: AgentEnv.sources, Setting; core/tips: Msg, Out; keys: KeyEvent, Keymap.get |
| `core::app::transcript_keys` | 0.00 | 0 | 22 | core/agent: Msg, Out; core/composer: Msg; core/link_open: NoLink; core/root: App, App.now, Commands, Msg, Out, Refreeze, core::app::chat::inputs::fn, core::app::chat_keys::fn, core::app::count::fn, core::app::events::fn, core::app::events::said::fn, core::app::fit::fn, core::app::info::fn, core::app::link_open::fn, core::app::selection::fn, core::app::steps::fn; core/shared: At.instant, core::shared::chip_text::fn, core::shared::fn |
| `core::app::transcript_mouse` | 0.00 | 0 | 11 | core/agent: Agent.view, Msg; core/pointer: Msg; core/root: App, App.agent, ChatView.transcript, Commands, Msg, Transcript.cursor, core::app::events::fn, core::app::pointer::fn, core::ui::chat_plan::fn |
| `core::app::undo` | 0.00 | 0 | 27 | core/composer: Msg; core/docs: Docs.edit_path, Msg, Out; core/editor: Msg, Out; core/root: App, App.docs, App.keys, Commands, Msg, Pointed, Target, core::app::chat::fn, core::app::chat::inputs::fn, core::app::docs_calls::fn, core::app::files::fn, core::app::files_apply::fn, core::app::info::fn, core::app::input::fn, core::app::leaving::fn, core::app::mouse::fn; core/shared: AfterWrite; core/writes: Msg, Out; keys: KeyCode, KeyEvent, KeyEvent.code, Keymap.get, Keymap.key, Pane |
| `core::app::upgrade` | 0.00 | 0 | 6 | core/root: App, App.update, Commands, core::app::conflict::fn, core::app::info::fn; core/version: Msg, Out |
| `core::app::version` | 0.00 | 0 | 26 | core/docs: Docs.all_tabs, Docs.as_is, Docs.body_of, Docs.chosen_document, Docs.follows, Docs.free_path, Docs.has_log, Docs.is_there, Docs.library_view, Docs.moves_from, Docs.read_place, Docs.shows, Docs.worktree_of, Docs.writing; core/library: View.current, View.notes_dir, View.open_missing, View.peek, View.peek_ends; core/root: App, App.cfg, App.docs, App.keys, App.now, App.state, Cmd, Commands, Config.root, Config.threads_key, Why, core::app::cmd::fn, core::app::files::fn, core::app::fit::fn, core::app::info::fn, core::app::library::fn, core::app::note_tabs::fn; core/shared: At.today, LastDoc, Other, Place, Source, State.files, State.recent, State.session, State.session_docs, Ticket, core::shared::renamed::fn; keys: KeyEvent, KeyEvent.kind, KeyEventKind, Keymap.get; text: text::paths::fn, text::worktree::fn |
| `core::app::watch_limit` | 0.00 | 0 | 18 | core/agent: Agent.free_terminal, Msg; core/root: App, App.agent, App.keys, App.now, App.watch_limit, Commands, Pointed, Target, core::app::events::fn, core::app::info::fn; core/shared: At.instant; core/terms_io: Msg; core/watch_limit: Answer, Msg, Out, Shown.question, WatchLimit.view; keys: KeyCode, KeyEvent, KeyEvent.code, Keymap.get |
| `core::app::work` | 0.00 | 0 | 43 | core/agent: Msg; core/composer: Msg; core/docs: Docs.base_name, Docs.body_of, Docs.delta_base_label, Docs.delta_base_text, Docs.find_view, Docs.library_view, Docs.path_in, Docs.text_in, Docs.visit_counts, Docs.writes_in, Msg; core/editor: Pass; core/find: View.preview; core/jobs: Msg; core/library: View.current; core/recaps: Msg; core/root: App, App.cfg, App.docs, App.focus, App.now, App.overlays, App.state, Cmd, Commands, Config.root, Overlay, Overlays.has, Overlays.over, SafeCmd, ScreenLayout.main, ScreenLayout.note_area, Task, core::app::chat::fn, core::app::cmd::fn, core::app::delta::fn, core::app::events::fn, core::app::files_apply::fn, core::app::fit::fn, core::app::info::fn, core::app::library::fn, core::app::side_info::fn, core::app::tree::fn, core::app::work::recap::fn, core::ui::read_plan::fn, core::ui::screen::fn; core/shared: At.local, FileState.edits, FileState.interactions, FileState.seen, FileState.visits, FileState.worked_at, Focus, Snapshot, State.file, State.files, State.show_recap, core::shared::fn; core/work: Msg, Out; text: DeltaText, text::fnv::fn, text::memo::fn, text::worktree::fn |
| `core::app::work::meta` | 0.00 | 0 | 18 | core/agent: Msg; core/docs: Docs.body_of, Docs.edit_path, Docs.library_view; core/jobs: Msg, RecapJob; core/library: View.current, View.notes_dir; core/meta: Meta, Msg, core::agent::meta::fn; core/root: App, App.cfg, App.docs, App.now, Commands, Config.offline, Config.root, core::app::events::fn, core::app::files::fn, core::app::info::fn; core/shared: At.local, Cmd, core::shared::fn; text: text::fnv::fn |
| `core::app::work::names` | 0.00 | 0 | 17 | core/agent: Agent.names, Agent.threads, Msg; core/names: Msg, Names.next_at, Out, core::agent::names::fn; core/root: App, App.agent, App.cfg, App.now, App.state, Commands, Config.threads_key, core::app::cmd::fn, core::app::events::fn; core/shared: At.instant, State.names, State.session, State.set_session, core::shared::fn; core/transcript: Msg, Threads.get, core::agent::transcript::thread::fn |
| `core::app::work::recap` | 0.00 | 0 | 27 | core/agent: Agent.recap_at, Msg, Settle; core/docs: Docs.edit_text, Docs.float_opened, Docs.library_view, Docs.titles; core/jobs: Msg, RecapJob; core/library: View.current; core/recaps: Msg; core/root: App, App.agent, App.cfg, App.docs, App.now, App.state, Commands, Config.offline, Config.root, core::app::chat::fn, core::app::cmd::fn, core::app::events::fn, core::app::info::fn, core::app::work::fn, core::app::work::names::fn, core::app::work::title::fn; core/shared: At.instant, At.local, Cmd, FileState.recap, Recap, RecapInput, RecapInput.commit, RecapInput.diff, RecapInput.head, RecapInput.rel, RecapInput.text, State.file, State.files, State.show_recap, TitleJob, core::shared::fn; text: text::fnv::fn |
| `core::app::work::review` | 0.00 | 0 | 24 | core/agent: Agent.jobs, Msg; core/docs: Docs.body_of, Docs.edit_dirty, Docs.library_view, Docs.writing; core/editor: Pass; core/jobs: Jobs.reviews, Msg, RecapJob; core/library: View.current; core/reviews: Msg, Review, Reviews.shown, core::agent::reviews::fn; core/root: App, App.agent, App.cfg, App.docs, App.keys, Commands, Config.offline, Config.root, core::app::events::fn, core::app::files::fn, core::app::info::fn; core/shared: Cmd, Names.agent, core::shared::fn; keys: Keymap.key, Pane; text: text::fnv::fn |
| `core::app::work::title` | 0.00 | 0 | 23 | core/agent: Agent.asks_title, Agent.titles, Msg; core/docs: Docs.body_of, Docs.edit_path, Docs.edit_text, Docs.float_opened, Docs.free_path, Msg; core/editor: Msg; core/meta: core::agent::meta::fn; core/root: App, App.agent, App.cfg, App.docs, App.now, Commands, Config.offline, core::app::chat::fn, core::app::events::fn, core::app::files::fn, core::app::files_apply::fn, core::app::files_apply::moves::fn, core::app::info::fn, core::app::version::fn; core/shared: At.local, At.today, TitleJob, TitleJob.old, TitleJob.opened; core/titles: Msg, Out, Titles.live, Titles.waits, core::agent::titles::fn; text: text::note_names::fn |
| `core::app::worktree` | 0.00 | 0 | 24 | core/agent: Agent.slot_state, Agent.takes_worktree_recap, Agent.threads, Msg; core/docs: Docs.confirm_text, Docs.recap_next, Docs.tree_view; core/jobs: Msg, RecapJob; core/root: App, App.agent, App.cfg, App.docs, App.keys, App.now, App.state, Commands, Config.offline, core::app::events::fn, core::app::library::fn, core::app::tree::fn; core/shared: At.instant, Cmd, State, State.files, State.session, State.tree, View.is_worktree, core::shared::fn; core/transcript: Threads.get, core::agent::transcript::thread::fn; core/tree: View.folder, View.view, View.worktree, View.worktree_view; keys: KeyEvent, Keymap.get, Keymap.key, Pane; text: text::fnv::fn |
| `core::app::write` | 0.00 | 0 | 31 | core/docs: Docs.edit_anchor, Docs.edit_path, Msg, Out; core/editor: Msg, Out; core/root: App, App.docs, App.focus, App.held, App.keys, App.machine, App.now, Ask, Cmd, Commands, Facts.dates, PasteInto, core::app::chat::fn, core::app::docs_calls::fn, core::app::files::fn, core::app::files_apply::fn, core::app::fit::fn, core::app::link_open::fn, core::app::modes::fn, core::app::say::fn, core::app::selection::fn, core::app::undo::fn, core::app::work::fn, core::app::work::review::fn, core::app::write_large::fn, core::app::write_rows::fn; core/shared: At.instant, Focus; keys: KeyEvent, Keymap.get, keys::act::resolve::fn; text: text::code::fn |
| `core::app::write_large` | 0.00 | 0 | 23 | core/docs: Docs.large_autosave_waits, Docs.large_shows, Docs.large_writes, Docs.library_view, Msg, News, Out; core/large: Msg; core/library: View.peek, View.refused; core/root: App, App.docs, App.focus, App.now, App.quit, App.status, App.wakes, Commands, Wakes.large_edited, core::app::chat::fn, core::app::files_apply::fn, core::app::info::fn, core::app::modes::fn, core::app::read::large::fn, core::app::work::fn; core/shared: At.instant, Edit, Focus, Move, Step; core/status: Msg; keys: KeyEvent, keys::act::resolve::fn |
| `core::app::write_rows` | 0.00 | 0 | 11 | core/docs: Docs.edit_cursor, Docs.edit_want_x, Msg; core/editor: Msg, Pass; core/root: App, App.docs, Commands, WritePlan.col, WritePlan.rows, core::app::files_apply::fn, core::app::fit::fn; core/shared: WrittenRows.spans, core::shared::row_span::fn |
| `core::codenav::lsp::shows` | 0.00 | 0 | 2 | core/shared: Language, Language.command, Shows |
| `core::codenav::lsp::sync` | 0.00 | 0 | 3 | core/lsp: Server, Server.state, State, Want |
| `core::docs` | 0.00 | 0 | 77 | core/conflicts: Conflicts, Conflicts.holds, Conflicts.text_of_zendo, Conflicts.view, Msg, Out, View; core/docs: Cmd, FieldAt, FieldMsg, Follow, Loads, Loads.answered, Loads.asked, Loads.before, Loads.forget, Moves, Moves.0, Moves.2, Moves.answered, Moves.any, Moves.asked, Moves.from, Moves.goes_to, Moves.goes_under, Moves.held_after, Moves.held_writes, Moves.now, Moves.rebase, Moves.release, Moves.tree_move, Moves.tree_under, Moves.writes_after, Moves.writes_back, Msg, News, Out, core::docs::backups::fn, core::docs::choice::fn, core::docs::field::fn, core::docs::library_feed::fn, core::docs::loads::fn, core::docs::moves::fn, core::docs::out::fn, core::docs::tabs_feed::fn, core::docs::tree_feed::fn; core/editor: Msg, Out, Pass, Writer, Writer.asks_external, Writer.code_line_run, Writer.cursor_in, Writer.cursor_line_in, Writer.draw, Writer.draw_write, Writer.edit_anchor, Writer.edit_line, Writer.edit_selected_text, Writer.edit_want_x, Writer.float_error_in, Writer.float_failed, Writer.float_in, Writer.float_opened_in, Writer.float_rect_in, Writer.held_hash, Writer.held_lines, Writer.held_tags, Writer.held_text, Writer.held_version, Writer.highlight_asks_in, Writer.idle, Writer.last_edit_in, Writer.lines_in, Writer.path_in, Writer.read_comments, Writer.read_cursor, Writer.read_document_key, Writer.read_document_path, Writer.read_head_rows, Writer.read_last_row, Writer.read_line_count, Writer.read_place, Writer.read_places_in, Writer.read_places_moved_in, Writer.read_row_is_note, Writer.read_row_of_line, Writer.read_row_text, Writer.read_rows_current, Writer.read_same_text, Writer.read_scroll_in, Writer.read_seed, Writer.read_selection, Writer.read_selection_rows, Writer.read_selection_text, Writer.read_selects_in, Writer.read_selects_in_table, Writer.read_shows_comment, Writer.read_source_lines, Writer.read_to_shown, Writer.read_to_source, Writer.read_words, Writer.save_in, Writer.say_key, Writer.say_line_in, Writer.say_row_in, Writer.selection_in, Writer.text_in, Writer.text_place_in, Writer.text_selected_in, Writer.title_line_in, Writer.unsaved_of, Writer.version_in, Writer.writes_in, Writer.written_anchor_in, Writer.written_current_in, Writer.written_docs, Writer.written_live_in, Writer.written_moved_in, Writer.written_rows_in, Writer.written_words_in, core::docs::editor::read::fn, core::docs::editor::step::fn; core/find: Find, Find.view, Msg, View; core/large: LargeDocs, LargeDocs.autosave_waits, LargeDocs.counted, LargeDocs.draw, LargeDocs.saving, LargeDocs.shows, LargeDocs.viewing, LargeDocs.warning, LargeDocs.writes, Msg; core/library: Library, Library.as_is, Library.body_of, Library.branch_at, Library.chosen, Library.complete_folder, Library.confirm_text, Library.current, Library.current_rel, Library.follows, Library.free_path, Library.head_moved, Library.in_root, Library.is_there, Library.last_look, Library.note_facts, Library.note_index, Library.notes_of_folder, Library.notes_rev, Library.open_in_repo, Library.prompt_waits, Library.recap_next, Library.rule_stamps, Library.rules_for, Library.shows, Library.structure_warning, Library.tag_patterns, Library.templates, Library.text_of, Library.titles, Library.today, Library.view, Library.waiting_load, Library.words_for, Library.worktree_of, Msg, News, Out, View; core/logs: Kept, Kept.log, Kept.text, Logs, Logs.has, Logs.view, Msg, Out; core/root: Cmd; core/shared: At, At.instant, At.local, Changed, Changed.notes, CodeRun, Draw, Facts, FileOp, LastDoc, OwnText, Save, Save.dirty, Theme, Ticket, WrittenRows; core/tabs: Msg, Tabs; core/tree: FileTree, FileTree.base_name, FileTree.view, Msg, Note, Open, Out, View; core/work: Msg, View, View.counts, View.open, Work, Work.base_label, Work.base_with_text, Work.diff_of, Work.recap_rows, Work.recaps_laid, Work.view; core/writes: Msg, News, Out, Writes, Writes.held_paths, Writes.runs, Writes.text_of, Writes.waiting_paths, Writes.waits; text: Ask, Decor, Kept, Row, Shared, text::merge3::fn |
| `core::docs::backups` | 0.00 | 0 | 14 | core/conflicts: Msg, News, Version, Versions; core/docs: Cmd, Docs, Out; core/large: Out; core/shared: At, Sized, Waiting, Waiting.file, Waiting.kept, Waiting.path; core/writes: Msg, News, Out |
| `core::docs::choice` | 0.00 | 0 | 3 | core/docs: Docs, Out; core/shared: At |
| `core::docs::cmd` | 0.00 | 0 | 14 | core/conflicts: Cmd, Cmd.path; core/docs: core::docs::loads::fn; core/editor: Cmd; core/find: Cmd; core/large: Cmd; core/library: Cmd, Cmd.in_order, Cmd.see_from, Cmd.ticket, Cmd.with_root; core/root: Task; core/shared: Part, Ticket, Visible; core/tabs: Cmd; core/tree: Cmd; core/work: Cmd; core/writes: Cmd |
| `core::docs::editor::edits` | 0.00 | 0 | 3 | core/editor: Out; text: Editor, Editor.anchor, Editor.col, Editor.dirty, Editor.lines, Editor.row, text::edit::fn |
| `core::docs::editor::float` | 0.00 | 0 | 3 | core/editor: Document, Draft, Reader |
| `core::docs::editor::geometry::make` | 0.00 | 0 | 5 | core/editor: Column, Column.len, Column.range, Geometry, Geometry.code, Geometry.head, Geometry.note, Geometry.rows, Geometry.text, core::docs::editor::geometry::fn; text: Kept, Remade, Remade.from, Remade.number, Remade.to |
| `core::docs::editor::geometry::map` | 0.00 | 0 | 5 | core/editor: Flags, LineRows, Texts; text: Kept, text::align::fn |
| `core::docs::editor::geometry::notes` | 0.00 | 0 | 2 | core/shared: Ticket; text: Annotation |
| `core::docs::editor::read::plain` | 0.00 | 0 | 1 | core/editor: Msg |
| `core::docs::editor::reader::select` | 0.00 | 0 | 2 | core/editor: Texts; text: text::boxtable::fn |
| `core::docs::editor::step` | 0.00 | 0 | 13 | core/editor: Cmd, Float, Msg, News, Out, Pass, Writer, core::docs::editor::edits::fn, core::docs::editor::read::fn; core/shared: AfterWrite, At, At.instant, At.local; text: Editor, Editor.anchor, Editor.col, Editor.flush, Editor.keep_external, Editor.lines, Editor.resume, Editor.row, Editor.set_line, Editor.spare_wanted, Editor.take_spare, Editor.want_x, text::edit::fn |
| `core::docs::editor::view` | 0.00 | 0 | 5 | core/editor: ReadShown, ReadShown.first, ReadShown.lines, Reader; core/shared: Theme, core::shared::paint::fn; text: Range |
| `core::docs::editor::view_write_rows` | 0.00 | 0 | 6 | core/editor: Window, Window.line0, Window.line_rows, Window.starts; core/shared: RowSpan, core::shared::row_span::fn; text: text::editor::fn |
| `core::docs::editor::writer::notes` | 0.00 | 0 | 2 | core/shared: Latest, Ticket |
| `core::docs::editor::writer::place_facts` | 0.00 | 0 | 5 | core/editor: Column.get, Geometry, Geometry.code, Geometry.head, Geometry.key, Geometry.note, Geometry.rows, Geometry.text, Msg, TextPlace, TextPlace.anchor, TextPlace.cursor, TextPlace.in_head, TextPlace.lead, core::docs::editor::geometry::map::fn |
| `core::docs::find::list::dir` | 0.00 | 0 | 8 | core/find: Find.dir_paths, Find.modes_of, Find.rel, Find.searched, Find.shown, Find.text_hits, FindMode, Of, Of.find, Row, core::docs::find::list::fn; core/shared: Ask, Hit; text: text::find_member::fn |
| `core::docs::find::query` | 0.00 | 0 | 1 | text: text::find_member::fn |
| `core::docs::large::answer` | 0.00 | 0 | 3 | text: Kind, Read, Read.bytes, Windows |
| `core::docs::large::editing` | 0.00 | 0 | 4 | core/large: Op; core/shared: Edit; text: Edits, Piece |
| `core::docs::large::owner_save` | 0.00 | 0 | 1 | core/large: Written |
| `core::docs::large::steps` | 0.00 | 0 | 6 | core/large: Large, Large.path, News, Out, Saved, Writing, core::docs::large::editing::fn |
| `core::docs::large::view` | 0.00 | 0 | 2 | core/shared: Move, core::shared::fn |
| `core::docs::library` | 0.00 | 0 | 42 | core/library: Answer, Asked, Cmd, FilePrompt, Msg, Opening, Out, TreeAct, View, Watch, Watch.again, Watch.busy, Watch.seen, Watch.take_again, WorktreeUi, WorktreeUi.confirm, WorktreeUi.recap_check, core::docs::library::new::fn, core::docs::library::news::fn, core::docs::library::opening::fn, core::docs::library::ops::fn, core::docs::library::worktree::fn; core/peek: Msg, Peek, Peek.ends, Peek.note, Peek.on; core/shared: At, At.instant, At.local, Changed, Changed.came, Facts, FileOp, Latest, Latest.edit, Latest.is_waiting, Latest.resolve, Latest.start, Latest.value, Latest.waiting, Look, Note, Note.path, Other, Place, Refusal, Seen, Seen.absent, Seen.backups, Seen.branches, Seen.git, Seen.notes, Seen.number, Seen.open, Seen.prompt, Seen.repo, Seen.stamps, Seen.structure, Seen.worktrees, Store, Store.dir, Store.rel, Store.root, Structure, StructureNow, StructureNow.issues, StructureNow.seen, StructureNow.structure, Ticket, Visible, Wrap, core::shared::state::fn; keys: KeyCode, KeyEvent, KeyEvent.code; text: Field.text, Shared, text::note_names::fn, text::worktree::fn |
| `core::docs::library::disk` | 0.00 | 0 | 1 | core/shared: Stamp |
| `core::docs::library::news` | 0.00 | 0 | 5 | core/library: Answer, Msg, News; core/shared: Note, Ticket |
| `core::docs::library::opening` | 0.00 | 0 | 1 | core/shared: Wrap |
| `core::docs::library::ops` | 0.00 | 0 | 1 | core/shared: core::shared::rank::fn |
| `core::docs::library::out` | 0.00 | 0 | 10 | core/library: Asked, Cmd; core/shared: Changed, FileOp, FileRequest, Place, Refusal, Stamp, Ticket; text: Typed |
| `core::docs::library::view` | 0.00 | 0 | 3 | core/library: FilePrompt; core/shared: Other, Place |
| `core::docs::library_feed` | 0.00 | 0 | 5 | core/docs: Docs, Out; core/library: Msg, News; core/shared: At |
| `core::docs::plain_editor` | 0.00 | 0 | 4 | core/editor: Change, Mode, Msg, PlainMsg |
| `core::docs::plain_library` | 0.00 | 0 | 2 | core/library: Msg; core/shared: FileRequest |
| `core::docs::tabs_feed` | 0.00 | 0 | 7 | core/docs: Cmd, Out; core/tabs: Msg, News.for_session, Out, SessionMsg, Tabs |
| `core::docs::tree::msg` | 0.00 | 0 | 8 | core/shared: StructureNow, View; core/tree: Cmd, News, Note, Open; keys: KeyEvent; text: Typed |
| `core::docs::tree_feed` | 0.00 | 0 | 5 | core/docs: Docs, FieldMsg, Out; core/shared: At; core/tree: Msg |
| `core::docs::work::label` | 0.00 | 0 | 2 | core/shared: BaseSaid; core/work: Base |
| `core::docs::work::view` | 0.00 | 0 | 1 | core/work: Base |
| `core::docs::writes::base` | 0.00 | 0 | 1 | text: Shared |
| `core::media::music::model` | 0.00 | 0 | 6 | core/music: Cmd, Msg, Out, Output, Shown, State |
| `core::screen::rekey::hints` | 0.00 | 0 | 6 | core/rekey: KeyTarget, KeyTarget.action, KeyTarget.key, KeyTarget.pane; keys: Key, KeySeq, KeySeq.spec, Keymap, Pane, Pane.name, keys::actions::fn |
| `core::shared::board::compact` | 0.00 | 0 | 7 | core/shared: Event, Line, Msg, Msg.id, Msg.to, Post.id, State, State.msgs, State.posts, core::shared::board::state_posts::fn; text: text::session_ids::fn |
| `core::shared::board::deliver` | 0.00 | 0 | 3 | core/shared: Kind.initiation, Kind.name, Msg, Msg.from, Msg.id, Msg.in_reply_to, Msg.kind, Msg.status, Msg.text, Msg.to; text: text::session_ids::fn |
| `core::shared::board::state` | 0.00 | 0 | 11 | core/shared: End, Event, How, Kind.initiation, Line, Line.at, Line.ev, Msg, Msg.from, Msg.id, Msg.kind, Msg.reply_to, Msg.repo, Msg.to, Post.id, PostState, core::shared::board::state_posts::fn, core::shared::fn; text: text::session_ids::fn |
| `core::shared::chip_text` | 0.00 | 0 | 1 | core/shared: core::shared::fn |
| `core::shared::gutter` | 0.00 | 0 | 1 | core/shared: Theme, Theme.dim, Theme.fg |
| `core::shared::ink` | 0.00 | 0 | 2 | core/shared: Theme; text: Row |
| `core::shared::note` | 0.00 | 0 | 6 | core/shared: Facts, TextHash, TextHash.clone, TextKey; text: Shared, Shared.clone, Shared.contains, Shared.place, Shared.split_whitespace, text::note_hash::fn, text::note_names::fn |
| `core::shared::own_text` | 0.00 | 0 | 1 | text: Loglets, Loglets.text |
| `core::shared::paint` | 0.00 | 0 | 3 | core/shared: Theme, Theme.acc, Theme.acc2, Theme.bg, Theme.del, Theme.fg, core::shared::theme::fn; text: text::editor::fn |
| `core::shared::session` | 0.00 | 0 | 1 | core/shared: core::shared::fn |
| `core::shared::settings` | 0.00 | 0 | 5 | core/shared: Entry, FindConfig, Kind; keys: KeySpec, Keymap |
| `core::shared::tree::changes` | 0.00 | 0 | 2 | core/shared: ChangeKind |
| `core::shared::tree::sections` | 0.00 | 0 | 1 | core/shared: Entry |
| `core::shared::tree::shown` | 0.00 | 0 | 3 | core/shared: Row, Structure, View |
| `core::ui` | 0.00 | 0 | 34 | core/docs: Docs.float_open; core/editor: Pass; core/pointer: Pointer.view, Shown.grabbed, Shown.rows, Shown.sel; core/root: App, Base, Body, Frame, Frame.pane_rects, Frame.pass, Frame.regions, Frame.screen, Frame.view_height, Frame.visible, Overlay, Rows.body, Rows.main, Rows.rule, Rows.status, Rows.tabs, Rows.themes, Rows.top, ScreenLayout.area, ScreenLayout.base, ScreenLayout.layer, core::app::cli::fn, core::app::fn, core::app::info::fn, core::app::query::fn, core::app::selection::fn, core::app::wake::fn, core::ui::back_button::fn, core::ui::chat::fn, core::ui::cli::fn, core::ui::code_hover::fn, core::ui::delta_pane::fn, core::ui::float::fn, core::ui::layout::fn, core::ui::overlays::fn, core::ui::screen::fn, core::ui::status::fn, core::ui::tab_row::fn, core::ui::tree::fn; core/shared: At, Focus, Theme, Theme.acc2, Theme.bg, Theme.fg, Theme.line, Theme.panel; text: Decor, Selection |
| `core::ui::back_button` | 0.00 | 0 | 9 | core/docs: Docs.read_row_of_line, Docs.read_scroll_in, Docs.writes_in; core/root: App, Frame, Frame.back_button, Frame.pane_rects, Frame.pass, Frame.regions, core::app::jumps::fn, core::app::query::fn, core::ui::read_plan::fn; core/shared: Focus, Theme, Theme.add, Theme.bg; text: Region |
| `core::ui::background` | 0.00 | 0 | 8 | core/background: Background.draw; core/root: App, Frame, Frame.bg_buttons, Frame.bg_toggle, Leaving.background, Leaving.height, core::app::query::fn, core::app::side_info::fn; core/shared: At.instant, Theme, Theme.dim |
| `core::ui::base_pick` | 0.00 | 0 | 11 | core/base_pick: BasePick.window, Stage, Window; core/root: App, Frame, Frame.base_rows, core::app::info::fn, core::ui::field::fn, core::ui::layers::fn; core/shared: Theme, Theme.acc, Theme.acc2, Theme.bg, Theme.dim, Theme.fg, Theme.panel, Theme.sel; text: Field.is_empty, Field.text, text::markdown::themed::fn |
| `core::ui::chat` | 0.00 | 0 | 30 | core/agent: Agent.context_about, Agent.input_empty, Agent.pane_slot, Agent.slot_runs, Agent.threads, Agent.view; core/editor: Pass; core/root: App, App.keys, ChatPlaces.agents, ChatPlaces.inner, ChatPlaces.rows, ChatPlaces.side, ChatPlaces.tabs, ChatPlaces.terminal, ChatView.drawn, ChatView.start_rows, ChatView.transcript, Frame, Frame.doc_line, Frame.input_rect, Frame.input_width, Frame.new_terminal_button, Frame.pass, Frame.regions, Frame.session_buttons, Frame.transcript_chips, Transcript.on, core::app::fn, core::app::info::fn, core::app::query::fn, core::app::side_info::fn, core::ui::background::fn, core::ui::chat_buttons::fn, core::ui::chat_input::fn, core::ui::chat_plan::fn, core::ui::chip_view::fn, core::ui::cli::fn, core::ui::side_tabs::fn, core::ui::thread::fn; core/shared: Focus, Names.cli, State.session, Theme, Theme.acc, Theme.bg, Theme.dim, Theme.fg, Theme.panel, core::shared::fn, core::shared::session::fn; core/transcript: Threads.get; keys: Keymap.key, Pane; text: Region, text::terminal::fn |
| `core::ui::chat_buttons` | 0.00 | 0 | 7 | core/root: App, Frame, Frame.session_buttons, core::app::work::names::fn, core::ui::cli::fn; core/shared: At, Theme, Theme.acc, Theme.bg, core::shared::fn |
| `core::ui::chat_input` | 0.00 | 0 | 13 | core/agent: Agent.input_view, Agent.picks; core/docs: Docs.library_view; core/library: View.absent; core/root: App, Frame, Frame.chip_rects, core::app::chip_keys::tools::fn, core::app::query::fn, core::app::side_info::fn, core::ui::chip_view::fn, core::ui::thread_chips::themed::fn; core/shared: InputView, InputView.cursor, InputView.gone, InputView.hot, InputView.lines, InputView.rows, Picks, Theme, Theme.acc, Theme.bg, Theme.dim, Theme.fg, Theme.sel |
| `core::ui::chip_view` | 0.00 | 0 | 18 | core/agent: Agent.chip_window, Agent.chip_window_lines, Agent.chip_window_rows; core/editor: Pass; core/root: App, ChatPlaces.rows, Frame, Frame.chip_view_rect, Overlay, ScreenLayout.layers, core::app::chip_keys::tools::fn, core::app::info::fn, core::app::query::fn, core::app::side_info::fn, core::ui::chat_plan::fn, core::ui::screen::fn, core::ui::thread_chips::themed::fn; core/shared: Theme, Theme.acc, Theme.acc2, Theme.bg, Theme.dim, Theme.fg, Theme.panel, core::shared::chip_text::fn, core::shared::theme::fn; text: text::editor::fn |
| `core::ui::cli` | 0.00 | 0 | 26 | core/agent: Agent.board_holds, Agent.draw, Agent.slot_runs, Agent.slot_state, Agent.zendo_id; core/root: App, App.keys, Frame, Frame.regions, Leaving.count, core::app::attention::fn, core::app::hold::fn, core::app::query::fn, core::app::side_info::fn, core::app::work::names::fn, core::ui::side_tabs::fn, core::ui::thread::fn; core/shared: At, At.instant, Focus, State, Theme, Theme.acc, Theme.acc2, Theme.acc3, Theme.bg, Theme.dim, Theme.fg, core::shared::fn, core::shared::session::fn, core::shared::theme::fn; core/status: Shown.said, Status.view; core/transcript: core::agent::transcript::thread::fn; keys: Keymap.first, Keymap.has_default_key, Keymap.hint, Keymap.key, Pane; text: Decor, Region, text::session_ids::fn |
| `core::ui::code_hover` | 0.00 | 0 | 9 | core/docs: Docs.read_scroll; core/root: App, Frame, Frame.hover, Frame.pane_rects, Frame.regions, core::app::code_nav::hover::fn, core::app::query::fn; core/shared: Focus, Theme, Theme.acc2, Theme.fg, Theme.panel, core::shared::ink::fn; text: Region |
| `core::ui::code_pane` | 0.00 | 0 | 2 | core/root: core::ui::layout::fn; text: text::code::fn |
| `core::ui::codex_trust` | 0.00 | 0 | 8 | core/codex_trust: Answer; core/root: App, App.keys, core::ui::layers::fn; core/shared: Ext.doc, Theme, Theme.dim, Theme.ext, Theme.fg, Theme.panel; keys: Keymap.key, Pane; text: text::markdown::themed::fn |
| `core::ui::field` | 0.00 | 0 | 2 | core/shared: Theme, Theme.acc, Theme.sel; text: Field |
| `core::ui::find` | 0.00 | 0 | 27 | core/docs: Docs.find_view; core/editor: Pass; core/find: Row, Row.at, Row.path, Row.path_hits, Row.title, View.mark, View.modes, View.more, View.preview, View.query, View.rank, View.rows, View.sel; core/root: App, App.keys, Frame, Frame.find_deps, Frame.find_list, Frame.find_rows, Overlay, ScreenLayout.layers, ScreenLayout.main, core::app::info::fn, core::app::query::fn, core::ui::find_marks::fn, core::ui::find_query::fn, core::ui::find_symbols::fn, core::ui::read::fn, core::ui::read_head::fn, core::ui::screen::fn; core/shared: At, Rows.first, Rows.lines, RowsOf, Theme, Theme.acc, Theme.acc2, Theme.bg, Theme.dim, Theme.fg, Theme.panel, Theme.sel, core::shared::paint::fn, core::shared::read_rows::fn, core::shared::theme::fn; keys: Keymap.first, Pane; text: Decor, Field.is_empty |
| `core::ui::find_marks` | 0.00 | 0 | 1 | core/shared: Theme, Theme.acc, Theme.dim |
| `core::ui::find_query` | 0.00 | 0 | 12 | core/docs: Docs.find_view; core/find: View.bad_regex, View.notes, View.order, View.query, View.regex; core/root: App, App.keys, Frame, Frame.find_order, Frame.find_regex, core::app::info::fn, core::app::query::fn, core::ui::field::fn; core/shared: Names.agent, Theme, Theme.acc, Theme.acc2, Theme.del, Theme.dim; keys: Keymap.hint, Pane; text: Field.chars |
| `core::ui::find_symbols` | 0.00 | 0 | 11 | core/docs: Docs.find_view; core/find: View.query, View.sel, View.symbols, View.tab; core/root: App, core::app::code_nav::search::fn, core::app::info::fn, core::app::query::fn, core::ui::field::fn; core/shared: Place.line, Place.path, Symbol, Symbol.container, Symbol.kind, Symbol.name, Symbol.place, Theme, Theme.acc, Theme.acc2, Theme.dim, Theme.fg, Theme.sel; text: Field.is_empty, Field.trim |
| `core::ui::float` | 0.00 | 0 | 16 | core/docs: Docs.float_error_in, Docs.float_opened_in, Docs.float_rect_in, Docs.path_in; core/editor: Pass; core/root: App, App.keys, Config.notes_dir, Frame, Frame.float, Frame.pass, ScreenLayout, ScreenLayout.area, core::app::branch::fn, core::app::info::fn, core::app::query::fn, core::ui::fn, core::ui::write::fn; core/shared: Focus, Theme, Theme.bg, Theme.del, Theme.dim, Theme.fg, Theme.line, Theme.on_float; keys: Keymap.first, Pane; text: text::editor::fn |
| `core::ui::frame` | 0.00 | 0 | 12 | core/codex_trust: Answer; core/editor: Pass; core/rekey: FloatButton, KeyTarget; core/root: Overlay, Target; core/shared: At, Focus, View; core/watch_limit: Answer; text: Decor, Region |
| `core::ui::layout` | 0.00 | 0 | 34 | core/agent: Agent.view; core/docs: Docs.library_view, Docs.path_in, Docs.text_in, Docs.work_view, Docs.writes_in; core/library: View.current, View.peek; core/look: Look.view, Shown.list; core/media: Shown.music, Shown.sound, Sound.view; core/root: App, ChatView.pinned, ChatView.shown, Config.agent_env, Config.notes_dir, Frame, Frame.music_button, Frame.pass, Frame.session_buttons, Frame.sound_button, Frame.upgrade_button, core::app::attention::fn, core::app::branch::fn, core::app::info::fn, core::app::mouse::fn, core::app::query::fn, core::app::version::fn, core::ui::cli::fn, core::ui::read::fn, core::ui::write::fn; core/shared: AgentEnv.profile, Ext.doc, Facts, Facts.created, Facts.modified, Focus, State.tree, State.widths, Theme, Theme.acc, Theme.bg, Theme.dim, Theme.ext, Theme.fg, core::shared::fn; core/side: Side, SidePanels.view; core/version: Update.view, View.latest; core/work: View.open; text: text::note_names::fn, text::worktree::fn |
| `core::ui::overlays` | 0.00 | 0 | 29 | core/docs: Docs.float_in; core/editor: Pass; core/look: Fonts.button, Fonts.items, Fonts.selected, Fonts.tip, Look.fonts, Look.view, Shown.list; core/root: App, Frame, Frame.codex_answers, Frame.conflict_answers, Frame.conflict_explain, Frame.external_answers, Frame.float, Frame.font_button, Frame.font_items, Frame.layers, Frame.music_answers, Frame.recipe_answers, Frame.syntax_answers, Frame.watch_limit_answers, Layer, Layer.area, Layer.overlay, Overlay, Overlays.over, ScreenLayout, ScreenLayout.float, ScreenLayout.layers, core::app::info::fn, core::app::query::fn, core::app::undo::fn, core::app::worktree::fn, core::ui::base_pick::fn, core::ui::chip_view::fn, core::ui::codex_trust::fn, core::ui::conflict::fn, core::ui::find::fn, core::ui::layers::fn, core::ui::overlay_keys::fn, core::ui::rekey::fn, core::ui::tips::fn, core::ui::watch_limit::fn; core/shared: Ext.doc, Theme, Theme.acc, Theme.acc2, Theme.dim, Theme.ext, Theme.fg, Theme.on_float, Theme.panel, Theme.sel, core::shared::theme::fn; text: text::markdown::themed::fn |
| `core::ui::paint` | 0.00 | 0 | 9 | core/root: App, App.keys, Frame, Frame.word_count, Frame.word_limit, core::app::info::fn; core/shared: Names.agent, Theme, Theme.bg, Theme.del, Theme.dim, core::shared::theme::fn; keys: Keymap.first, Pane; text: text::markdown::themed::fn |
| `core::ui::read` | 0.00 | 0 | 28 | core/docs: Docs.draw, Docs.held_hash, Docs.held_tags, Docs.library_view, Docs.read_document_key, Docs.read_scroll_in, Docs.read_words, Docs.recap_rows, Docs.say_row_in; core/library: View.peek, View.refused; core/root: App, Frame, Frame.over_limit, Frame.pass, Frame.regions, Frame.text_width, Frame.word_count, Frame.word_limit, core::app::code_nav::occurrences::fn, core::app::info::fn, core::app::query::fn, core::app::spec::fn, core::app::version::fn, core::ui::layout::fn, core::ui::paint::fn, core::ui::read_head::fn, core::ui::read_hints::fn, core::ui::read_large::fn, core::ui::read_marks::fn, core::ui::read_plan::fn, core::ui::review::fn; core/shared: Facts, Facts.body, Facts.hash, Facts.key, Facts.path, Focus, Theme, Theme.acc2, Theme.dim, Theme.fg, core::shared::ink::fn, core::shared::paint::fn; text: Region, text::code::fn, text::markdown::themed::fn, text::memo::fn, text::note_names::fn, text::worktree::fn |
| `core::ui::read_head` | 0.00 | 0 | 6 | core/agent: Agent.writes_recap_of; core/root: App, core::app::query::fn; core/shared: State.files, State.show_recap, Theme, Theme.acc, Theme.dim, Theme.fg; text: text::markdown::themed::fn |
| `core::ui::read_hints` | 0.00 | 0 | 8 | core/root: App, App.keys, Config.notes_dir, core::app::info::fn, core::app::query::fn; core/shared: Names.agent, Theme, Theme.dim, Theme.fg; keys: Keymap.key, Pane |
| `core::ui::read_large` | 0.00 | 0 | 9 | core/docs: Docs.large_draw, Docs.writing; core/root: App, Frame, Frame.regions, core::app::query::fn; core/shared: Focus, Row, Theme, Theme.bg, Theme.del, Theme.dim, Theme.fg, core::shared::paint::fn; text: Region |
| `core::ui::read_marks` | 0.00 | 0 | 3 | core/root: Frame, Frame.spec_button, core::app::spec::fn; core/shared: Theme, Theme.acc, Theme.dim |
| `core::ui::rekey` | 0.00 | 0 | 16 | core/rekey: KeyTarget, Look, Rekey.draw, Rekey.view, Shown.button, Shown.rows; core/root: App, App.keys, Frame, Frame.float_buttons, core::app::info::fn, core::app::query::fn, core::ui::layers::fn; core/shared: At.instant, Theme, Theme.acc, Theme.acc2, Theme.bg, Theme.del, Theme.dim, Theme.fg, Theme.panel; keys: KeyCode, KeySeq, Keymap.keys_of, Pane, keys::seq::fn |
| `core::ui::review` | 0.00 | 0 | 10 | core/agent: Agent.jobs; core/jobs: Jobs.job, Jobs.reviews; core/reviews: Reviews.waits; core/root: App, core::app::info::fn, core::app::query::fn, core::app::work::review::fn; core/shared: Facts, Facts.path, Theme, Theme.del, Theme.dim, Theme.fg; text: text::markdown::themed::fn |
| `core::ui::side_tabs` | 0.00 | 0 | 13 | core/agent: Agent.board_holds, Agent.sides, Agent.threads; core/root: App, Frame, Frame.side_tabs, core::app::attention::fn, core::app::query::fn, core::app::side_info::fn, core::app::work::names::fn; core/shared: At, Theme, Theme.acc, Theme.acc2, Theme.bg, core::shared::fn, core::shared::theme::fn; core/side_chats: SideChats.of, SideChats.shown; core/transcript: Threads.get |
| `core::ui::status` | 0.00 | 0 | 43 | core/agent: Agent.agent_ready, Agent.threads, Agent.view; core/docs: Docs.find_view, Docs.library_view, Docs.read_selects_in, Docs.save_in, Docs.text_selected_in, Docs.work_view, Docs.writes_in; core/find: View.rows; core/library: FilePrompt, View.loading, View.prompt; core/look: Look.view, Shown.list, Shown.theme; core/pointer: Pointer.view, Shown.selects; core/rekey: Rekey.view, Shown.button; core/root: App, ChatView.rows, ChatView.shown, ChatView.transcript, Frame, Frame.key_targets, Frame.pass, Frame.word_count, Frame.word_limit, KeysOf, NoteKeys, Overlay, Overlays.has, Shown.drawn, Transcript.block, Transcript.on, core::app::files_apply::fn, core::app::info::fn, core::app::query::fn, core::app::selection::fn, core::app::terminal::fn, core::app::wake::fn, core::app::write_large::fn, core::ui::field::fn, core::ui::fn, core::ui::rekey::fn, core::ui::status_keys::fn; core/shared: At, At.instant, Focus, Save, Save.dirty, Save.file, Save.saved_at, State.tree, Structure, Theme, Theme.acc2, Theme.bg, Theme.danger, Theme.del, Theme.dim, Theme.fg, Theme.panel, Theme.sel, core::shared::fn, core::shared::theme::fn; core/status: Shown.said, Status.view; core/tips: Tips.status; core/work: View.open |
| `core::ui::status_seq` | 0.00 | 0 | 4 | core/root: App, core::app::input::fn; core/shared: Theme, Theme.acc2; keys: Pane |
| `core::ui::tab_row` | 0.00 | 0 | 11 | core/root: App, Frame, Frame.pane_rects, Frame.pass, Frame.tab_buttons, core::app::lsp::fn, core::app::note_tabs::colors::fn, core::app::note_tabs::fn; core/shared: At.instant, Focus, Shows, Theme, Theme.acc, Theme.acc2, Theme.bg, Theme.danger, Theme.dim, Theme.foreign; core/transcript: core::agent::transcript::lay::after::fn; core/whose: Whose |
| `core::ui::thread` | 0.00 | 0 | 15 | core/agent: Agent.threads, Agent.view; core/root: App, App.keys, ChatView.tail, ChatView.transcript, Frame, Frame.play_buttons, Rows, Rows.lines, Shown, Shown.keyed, Shown.len, Shown.lit, Shown.window, Transcript.cursor, Transcript.marked, Transcript.on, Transcript.row_text, Transcript.table, core::app::info::fn, core::app::query::fn; core/shared: At, Focus, Theme, Theme.acc2, Theme.bg, core::shared::paint::fn, core::shared::theme::fn; text: Decor |
| `core::ui::thread_chips::themed` | 0.00 | 0 | 4 | core/root: ChipPart, core::ui::thread_chips::fn; core/shared: Theme; core/transcript: core::agent::transcript::lay::chips::fn |
| `core::ui::tips` | 0.00 | 0 | 9 | core/root: App, Frame, Frame.tip_buttons, core::app::query::fn, core::ui::layers::fn; core/shared: Ext.doc, Theme, Theme.bg, Theme.dim, Theme.ext, Theme.fg, Theme.panel; core/tips: Tips.off, core::screen::tips::fn; text: text::markdown::themed::fn |
| `core::ui::tree_strip` | 0.00 | 0 | 8 | core/docs: Docs.tree_view; core/root: App, Frame, Frame.view_buttons, core::app::query::fn; core/shared: At.instant, Theme, Theme.acc, Theme.acc2, Theme.bg, Theme.dim, Theme.panel, View; core/tree: View.hint_until, View.view, View.views |
| `core::ui::watch_limit` | 0.00 | 0 | 9 | core/root: App, App.keys, core::app::watch_limit::fn, core::ui::layers::fn; core/shared: Ext.doc, Theme, Theme.dim, Theme.ext, Theme.fg, Theme.panel; core/watch_limit: Answer; keys: Keymap.key, Pane; text: text::markdown::themed::fn |
| `core::ui::write::write_shown` | 0.00 | 0 | 10 | core/docs: Docs.cursor_in, Docs.float_in, Docs.lines_in, Docs.path_in, Docs.title_line_in; core/editor: Pass; core/root: App, core::app::info::fn, core::app::query::fn, core::ui::float::fn, core::ui::read::fn; core/shared: Theme, Theme.dim; text: text::code::fn, text::markdown::themed::fn |
| `docs::disk` | 0.00 | 0 | 13 | atomic: atomic::in_place::fn, atomic::lock::fn; core/shared: Opened, RecapInput, Source, Structure, StructureNow; docs: Report.issues, Report.parsed, docs::delta::fn, docs::structure::check::fn, docs::structure::fn; text: text::fnv::fn, text::worktree::fn |
| `docs::notes` | 0.00 | 0 | 3 | atomic: atomic::lock::fn; core/shared: Note; repo: repo::fn |
| `docs::search_lines` | 0.00 | 0 | 5 | core/shared: Note; docs: Group, Snippet, docs::search::fn; text: text::find_member::fn |
| `docs::structure` | 0.00 | 0 | 1 | core/shared: Structure |
| `docs::tree` | 0.00 | 0 | 1 | core/shared: Scan, Scan.named, Scan.notes, Scan.root |
| `docs::tree::worktree` | 0.00 | 0 | 1 | repo: repo::fn |
| `keys::act::resolve` | 0.00 | 0 | 3 | keys: KeyCode, KeyEvent, KeyEvent.code, KeyEvent.modifiers, KeyModifiers, KeyModifiers.contains, KeyModifiers.intersects |
| `keys::actions` | 0.00 | 0 | 6 | keys: Action, Group, Pane, keys::actions::edit::fn, keys::actions::last::fn, keys::actions::later::fn |
| `keys::actions::edit` | 0.00 | 0 | 4 | keys: Action, Group, Pane, keys::actions::fn |
| `keys::actions::last` | 0.00 | 0 | 4 | keys: Action, Group, Pane, keys::actions::fn |
| `keys::actions::later` | 0.00 | 0 | 4 | keys: Action, Group, Pane, keys::actions::fn |
| `lsp::answers` | 0.00 | 0 | 3 | core/shared: Encoding, Place, core::shared::lsp::position::fn |
| `lsp::progress` | 0.00 | 0 | 1 | core/shared: Progress |
| `lsp::start` | 0.00 | 0 | 1 | core/shared: Limits |
| `main` | 0.00 | 0 | 41 | board: Journal, Watch, board::fn, board::watch::fn; core/root: App, Config, Config.agent_env, Config.notes_repo, Config.offline, Config.root, Config.user_config, Machine, core::app::info::fn, core::app::new::fn, core::app::query::fn; core/shared: core::shared::codex_home::fn; main: Run, main::run::fn; mcp: mcp::fn; runtime: Restore, Start, runtime::codenav::lsp_client::fn, runtime::platform::clock::fn, runtime::platform::exit::fn, runtime::platform::fn, runtime::platform::terminal::fn, runtime::platform::terminal::modes::fn, runtime::platform::terminal::start::fn; setup: Answers, setup::answers::fn, setup::config::paths::fn, setup::doctor::checks::fn, setup::doctor::fonts::fn, setup::doctor::notes::fn, setup::doctor::project::fn, setup::doctor::setup::fn, setup::doctor::upgrade::fn, setup::doctor::version::fn, setup::exe::fn, setup::fonts::fn, setup::fonts::recipe::fn, setup::state::fn; tea_demo: tea_demo::runtime::fn; telemetry: Telemetry; text: text::session_ids::fn, text::zendo_dir::fn |
| `mcp` | 0.00 | 0 | 10 | board: Ctx, Journal, board::fn, board::schema::fn, board::tools::fn; core/shared: core::shared::fn; core/side_chats: core::agent::side_chats::names::fn; core/transcript: core::agent::transcript::thread::fn; setup: setup::exe::fn; text: text::session_ids::fn |
| `procs` | 0.00 | 0 | 3 | core/shared: Proc; procs: procs::linux::fn, procs::macos::fn |
| `procs::linux` | 0.00 | 0 | 1 | core/shared: Proc |
| `procs::macos` | 0.00 | 0 | 1 | core/shared: Proc |
| `runtime::agent::perform_forks` | 0.00 | 0 | 11 | core/codex_trust: Cmd, Question, Told; core/side_chats: Cmd, ForkEdit.blind, ForkEdit.paths, ForkEdit.tree, Told; setup: Answers, setup::codex_trust::fn, setup::fonts::recipe::fn; text: text::answers::fn, text::session_ids::fn |
| `runtime::codenav::lsp_servers` | 0.00 | 0 | 18 | core/codenav: Sub; core/lsp: Key.checkout, Key.language, Looked, LspCmd, News, Run, Run.clone, Run.key, Wanted, Wanted.command, Wanted.limits, Wanted.options, Wanted.run; core/root: Sub; core/shared: Cmd, Language; lsp: Start, lsp::detect::fn; runtime: Server, Sink, Sink.clone, Sink.send, runtime::codenav::lsp_client::fn; setup: setup::config::agent_env::fn, setup::config::lsp_choice::fn |
| `runtime::docs::find::file` | 0.00 | 0 | 6 | core/shared: Ask, Hit, Hit.count, Hit.exact, Hit.snippets, Snippet; docs: docs::notes::fn, docs::search_lines::fn; text: text::note_names::fn |
| `runtime::docs::large_save` | 0.00 | 0 | 16 | atomic: Step, atomic::in_place::fn, atomic::lock::fn; core/large: Base, Base.block, Draft, Saved, Stamp.len, Written; core/shared: BaseHash, Sized, Waiting; runtime: Over, Sum, runtime::docs::perform_files::fn, runtime::platform::write_locked::fn; text: Edits.apply |
| `runtime::docs::link_resolve` | 0.00 | 0 | 7 | atomic: atomic::in_place::fn; core/link_open: Opening; docs: Bases, Bases.dirs, Bases.doc, Bases.home, Bases.notes, docs::link_find::fn; text: Found, Target, text::link_ref::fn |
| `runtime::docs::perform_backup` | 0.00 | 0 | 14 | atomic: Locked, atomic::lock::fn; core/conflicts: Cmd, Found, News, Side, Version, Version.hash, Versions, Versions.backup, Versions.file; core/shared: BaseHash, FileOp, Refusal; core/writes: News; runtime: Context, Context.large, Context.locks, runtime::machine::perform_settings::fn |
| `runtime::docs::perform_docs` | 0.00 | 0 | 34 | core/chat_input: Cmd, News; core/conflicts: News.into; core/docs: Cmd, News; core/editor: Cmd, News, News.into; core/find: Cmd, News; core/jobs: Cmd, Msg; core/large: News.into; core/library: Cmd, News, News.into; core/tabs: Cmd, News.into; core/tree: Cmd, News, News.into; core/work: News.into; docs: docs::disk::fn, docs::notes::fn, docs::tree::fn; runtime: Context, Context.global_ignore, Context.large, Context.locks, Context.opener, Context.root, runtime::docs::perform_backup::fn, runtime::docs::perform_files::fn, runtime::docs::perform_view::fn, runtime::docs::range_read::fn, runtime::docs::tab_whose::fn, runtime::platform::clipboard::fn, runtime::platform::disk_look::fn, runtime::platform::tree_git::fn; text: text::fnv::fn, text::note_hash::fn, text::shared::fn |
| `runtime::docs::perform_files` | 0.00 | 0 | 27 | atomic: Locked, atomic::in_place::fn, atomic::stop::fn; core/find: News; core/library: News; core/shared: AtBase.text, BaseHash, FileOp, Note, Refusal, Source, Ticket, Visible, Wrap; core/writes: Cmd, News; docs: docs::disk::fn, docs::notes::fn; runtime: Context, Context.large, Context.locks, Context.placed, Over, runtime::docs::perform_backup::fn, runtime::docs::tree_git_read::fn, runtime::platform::write_locked::fn; text: Kept, Shared.clone, text::code::fn, text::markdown::fn |
| `runtime::docs::perform_link` | 0.00 | 0 | 8 | core/link_open: Cmd, CodeLine.every, CodeLine.hashes, CodeLine.lang, CodeLine.line, LinkAsk, LinkAsk.dirs, LinkAsk.doc, LinkAsk.found, LinkAsk.notes, News, Opening; docs: Bases; runtime: Context, Context.decor, Context.opener, runtime::docs::link_resolve::fn |
| `runtime::docs::perform_view` | 0.00 | 0 | 13 | core/work: Cmd, Diffed, News; docs: Delta.added, Delta.is_empty, Delta.removed, docs::delta::fn; runtime: Context, Context.decor, runtime::docs::tree_git_read::fn; text: DeltaText.label, DeltaText.new, DeltaText.old, DeltaText.rel, Diff, DiffAsk, DiffAsk.key, DiffAsk.label, DiffAsk.new, DiffAsk.old, DiffAsk.path, DiffAsk.width, Filled, Highlight, text::decor::run::fn |
| `runtime::docs::range_read` | 0.00 | 0 | 11 | core/large: Check, Check.block, Check.first, Check.stamp, Check.sums, Cmd, Failure, News, Stamp, Stamp.file, Stamp.len; core/root: Msg; runtime: Sum, runtime::docs::large_save::fn, runtime::docs::range_scan::fn, runtime::platform::abort::fn; text: Read.bytes |
| `runtime::docs::tab_whose` | 0.00 | 0 | 6 | core/shared: Ticket; core/tabs: News; core/whose: Facts, Files, Files.checkout, Files.tabs, Nested; text: text::paths::fn |
| `runtime::docs::tree_git_base` | 0.00 | 0 | 6 | core/base_pick: Answer, Cmd, Found, Msg; setup: setup::sync::git::fn; text: text::git_ref::fn |
| `runtime::machine::perform_settings` | 0.00 | 0 | 29 | agent: LightAsk, agent::api::ask::fn, agent::api::fn; core/conflicts: News; core/link: Cmd, Find, Find.env, Find.hints, Find.kind, Find.names, News, Question; core/rekey: Cmd, KeyTarget.action, KeyTarget.pane, KeysNow, Msg; core/shared: Api, Setting, Sources, Sources.profile; core/syntax_ask: Cmd, Msg; core/tips: Cmd, Msg; keys: Pane.name; runtime: Context, Context.locks, runtime::machine::uncovered::fn, runtime::platform::syntax_load::fn; setup: Layered.cfg, UserConfig, UserConfig.keymap, UserConfig.keymap_in, UserConfig.tips, setup::config::file_choice::fn, setup::config::fn, setup::config::keys_write::fn, setup::config::layers::fn |
| `runtime::machine::syntax_watch` | 0.00 | 0 | 4 | core/syntax_ask: Msg; runtime: Sink, runtime::platform::sources::fn, runtime::platform::syntax_load::fn |
| `runtime::media::music::output` | 0.00 | 0 | 3 | runtime: Control, Synth, runtime::media::music::fn |
| `runtime::media::perform_music` | 0.00 | 0 | 4 | core/music: Cmd, Output; runtime: Control.report, Speaker |
| `runtime::platform` | 0.00 | 0 | 2 | core/root: Machine; text: DateFormat |
| `runtime::platform::clipboard` | 0.00 | 0 | 1 | setup: setup::config::paths::fn |
| `runtime::platform::clock` | 0.00 | 0 | 1 | core/shared: At |
| `runtime::platform::disk_look` | 0.00 | 0 | 10 | atomic: atomic::in_place::fn, atomic::lock::fn; core/shared: Look, Look.branches, Look.exist, Look.notes, Look.number, Look.open, Look.root, Look.sessions, Look.stamp, Seen, Stamp; docs: docs::notes::fn, docs::structure::fn, docs::tree::worktree::fn; repo: repo::fn; text: text::zendo_dir::fn |
| `runtime::platform::driver` | 0.00 | 0 | 78 | core/agent: Cmd, Msg, Sub; core/attention: Msg; core/background: Msg; core/composer: Msg; core/conflicts: Cmd; core/docs: Cmd, EditorPlain, FindPlain, LibraryPlain, PlainMsg, TreePlain, WorkPlain; core/editor: Msg, PlainMsg; core/find: Cmd; core/library: Msg, News; core/link: Cmd; core/music: Msg; core/pointer: Msg; core/rekey: Cmd; core/root: App, Cmd, Config, Config.agent_env, Config.root, Config.user_config, Leaving.pgids, Machine, Msg, SafeCmd, Sub, Target, core::app::fit::fn, core::app::lsp::fn, core::app::new::fn, core::app::query::fn, core::app::side_info::fn, core::app::step::fn, core::app::sub::fn; core/shared: AgentEnv.sources, At, At.instant, At.local, Event, FileRequest, Focus; core/status: Msg; core/terms_io: Msg, TermCmd; core/tips: Msg; core/transcript: Msg; core/tree: Msg; core/writes: News; keys: KeyEvent, MouseEvent; runtime: BoardEye, BoardEye.look, Context, Context.clone, Context.decor, Context.locks, Context.opener, Cursor, Cursor.batch, Mouse.message, Mouse.place_of, Mouse.show, PtySubs, PtySubs.sync, Screen, Services, Services.poll, Services.screens, Services.servers, Services.stop_agent, Services.take, Services.telemetry, Services.tell_terms, Services.term_news, Services.terminal_printed, Services.terminal_text, Services.wait, Terminal, Terminal.copied, Terminal.frame, Terminal.mouse, Terminal.take, runtime::platform::clock::fn, runtime::platform::disk_look::fn, runtime::platform::fn, runtime::platform::perform::fn, runtime::platform::sources_polled::fn, runtime::platform::syntax_load::fn, runtime::platform::terminal::fn, runtime::platform::writer::fn; setup: Layered.cfg, UserConfig.highlight, setup::config::fn, setup::config::layers::fn; telemetry: Telemetry, Telemetry.finish; text: Decor |
| `runtime::platform::driver::steps` | 0.00 | 0 | 6 | core/copies: Cmd; core/pointer: Msg; core/root: Cmd, SafeCmd; runtime: Mouse, runtime::screen::pointer::fn |
| `runtime::platform::driver_screen` | 0.00 | 0 | 7 | core/rekey: FloatButton, KeyTarget; core/root: Target; core/shared: Focus, View; runtime: Mouse, Mouse.place_of, Mouse.places; text: Region |
| `runtime::platform::executor::stop` | 0.00 | 0 | 3 | core/root: Cmd, Msg; runtime: Context |
| `runtime::platform::exit_words` | 0.00 | 0 | 5 | core/docs: Docs.moves_waiting, Docs.texts_in_no_file, Docs.writes, Docs.writes_held_by_moves; core/root: App, core::app::query::fn; core/writes: View.failed, View.running, Writes.view |
| `runtime::platform::line_scan` | 0.00 | 0 | 1 | text: LineIndex |
| `runtime::platform::services` | 0.00 | 0 | 32 | agent: AgentHandle, agent::fn; core/agent: Cmd; core/codenav: Cmd; core/docs: Cmd; core/find: Cmd, News, WorkerCmd; core/link: Cmd; core/lsp: LspCmd; core/media: Cmd; core/music: Msg; core/root: Cmd, Msg, SafeCmd, Sub; core/shared: Event; core/terms_io: News, TermCmd; runtime: Copying, Copying.take, JournalWorker, Ptys, Servers, Servers.finish, Servers.send, Servers.sync, Servers.version, Settings, Sink, Speaker, Worker, runtime::docs::find::fn, runtime::media::perform_music::fn; session: Resume, Sessions, Sessions.finish, Sessions.news, Sessions.notify, Sessions.open, Sessions.open_shell, Sessions.paste, Sessions.printed, Sessions.put, Sessions.screens, Sessions.scroll, Sessions.size, Sessions.stop_all, Sessions.tell, Sessions.text, Sessions.watch, Sessions.write; telemetry: Telemetry, Telemetry.finish_until, Telemetry.record, Telemetry.tick |
| `runtime::platform::sink` | 0.00 | 0 | 2 | core/root: Msg |
| `runtime::platform::terminal` | 0.00 | 0 | 29 | core/root: App, Cmd, Msg, core::app::query::fn, core::app::step::fn, core::app::sub::fn, core::app::wake::fn; core/shared: At; runtime: Executor, Exit, Hold, Input, Input.event, Input.read, Mouse, Redraw, Restore, Screen, Screen.writes, Sink, Start, Start.given_up, Start.music, Writes, Writes.on_way, Written, runtime::platform::budget::fn, runtime::platform::clock::fn, runtime::platform::executor::fn, runtime::platform::exit::fn, runtime::platform::terminal::frame::fn, runtime::platform::terminal::input::fn, runtime::platform::terminal::start::fn, runtime::platform::tty::fn |
| `runtime::platform::terminal::caret` | 0.00 | 0 | 1 | core/root: Caret, Caret.block, Caret.color |
| `runtime::platform::terminal::effects` | 0.00 | 0 | 12 | core/attention: SafeCmd; core/copies: Cmd; core/fonts: SafeCmd; core/look: SafeCmd; core/media: SafeCmd; core/root: Cmd, SafeCmd; runtime: Bytes, Executor, runtime::platform::terminal::sound::fn, runtime::screen::pointer::fn; text: text::osc52::fn |
| `runtime::platform::terminal::input` | 0.00 | 0 | 9 | keys: KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MediaKeyCode, ModifierKeyCode, MouseButton, MouseEvent, MouseEventKind |
| `runtime::platform::terminal::modes` | 0.00 | 0 | 4 | core/root: App, Caret, core::ui::caret::fn; runtime: runtime::platform::terminal::caret::fn |
| `runtime::platform::tree_git` | 0.00 | 0 | 12 | atomic: atomic::in_place::fn; core/shared: Change, ChangeKind, Made, Scan, Scan.root, Scan.want, Scanned, Scanned.against, Scanned.changes, Scanned.scan, Scanned.with_made, Want; docs: docs::tree::fn; runtime: Link, Walk, Walked; setup: setup::sync::git::fn |
| `runtime::screen::perform_fonts` | 0.00 | 0 | 8 | core/fonts: Cmd, Font, Msg; setup: Recipes, System, setup::fonts::catalog::fn, setup::fonts::fn, setup::fonts::recipe::fn |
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
| `setup::doctor::agent_checks` | 0.00 | 0 | 18 | agent: AgentHandle, agent::fn; core/shared: AgentEnv.untrusted, Cmd, Event, Kind, Profile, core::shared::profile::fn; keys: Pane; setup: Out, Paths, Paths.env, Paths.root, Source, UserConfig, setup::config::agent_env::fn, setup::config::paths::fn, setup::config::profile::fn, setup::doctor::checks::fn, setup::doctor::fn |
| `setup::doctor::claude_task` | 0.00 | 0 | 10 | agent: agent::fn; core/shared: AgentEnv.untrusted, Cmd, Event; setup: Out, Paths, Paths.agents_off, Paths.env, Paths.root, UserConfig, setup::config::fn, setup::config::paths::fn, setup::doctor::fn |
| `setup::doctor::config_checks` | 0.00 | 0 | 8 | core/shared: AgentEnv, AgentEnv.problems, AgentEnv.profile, AgentEnv.trusted, AgentEnv.untrusted, AgentEnv.vars; setup: Out, Source, UserConfig, UserConfig.profiles, setup::config::change::fn, setup::config::fn, setup::config::paths::fn, setup::doctor::fn |
| `setup::doctor::consolidate` | 0.00 | 0 | 11 | core/shared: NotesRepo, NotesRepo.machine, NotesRepo.path; setup: Location, Out, Paths, Paths.root, State, setup::doctor::claude_task::fn, setup::doctor::fix::fn, setup::doctor::fn, setup::doctor::notes::fn, setup::sync::fn, setup::sync::git::fn |
| `setup::doctor::lsp_place` | 0.00 | 0 | 7 | core/shared: AgentEnv.sources, AgentEnv.untrusted, Language, Sources; lsp: lsp::detect::fn; setup: Paths, Paths.env, Paths.locks, Paths.root, setup::config::lsp_choice::fn, setup::config::paths::fn |
| `setup::doctor::notes` | 0.00 | 0 | 15 | core/shared: NotesRepo, NotesRepo.machine, NotesRepo.path, NotesRepo.sync_seconds; setup: Out, Paths, Paths.repo_notes, Paths.root, State, State.label, SyncLock, UserConfig, setup::config::notes::fn, setup::doctor::claude_task::fn, setup::doctor::consolidate::fn, setup::doctor::fix::fn, setup::doctor::fn, setup::sync::fn, setup::sync::git::fn, setup::sync::lock::fn, setup::sync::stage::fn |
| `setup::doctor::off` | 0.00 | 0 | 10 | core/shared: AgentEnv, AgentEnv.agents_error, AgentEnv.off, AgentEnv.profile; setup: Answers, Layered.file_of, Layered.off, Layered.problems, Origin, Out, Paths, Paths.agents_off, Paths.env, Problem, Problem.line, Terminal, setup::config::layers::fn; text: text::answers::fn |
| `setup::doctor::release` | 0.00 | 0 | 3 | core/version: core::machine::version::fn; setup: Build, Out |
| `setup::doctor::settings` | 0.00 | 0 | 10 | core/shared: Kind, Profile, core::shared::profile::fn; setup: Layered.cfg, Notes, Out, Paths, Paths.locks, Paths.settings, UserConfig, UserConfig.agent, UserConfig.notes, setup::config::layers::fn, setup::doctor::setup::fn |
| `setup::doctor::setup` | 0.00 | 0 | 23 | core/shared: AgentEnv, AgentEnv.clone, AgentEnv.sources, AgentEnv.vars, NotesRepo, Profile, Profile.package, Profile.version, core::shared::profile::fn; repo: repo::fn; setup: Layered.cfg, Out, Out.color, Paths, Paths.env, Paths.locks, Paths.repo_notes, Paths.root, Paths.settings, Place, UserConfig, UserConfig.agent, UserConfig.copy, UserConfig.notes_repo, UserConfig.system_ca, setup::config::agent_env::fn, setup::config::file_choice::fn, setup::config::layers::fn, setup::config::paths::fn, setup::config::profile::fn, setup::doctor::checks::fn, setup::doctor::fn, setup::doctor::fonts::fn, setup::doctor::notes::fn, setup::doctor::project::fn, setup::doctor::settings::fn, setup::sync::fn, setup::sync::git::fn |
| `setup::doctor::upgrade` | 0.00 | 0 | 7 | setup: Build, Out, setup::config::paths::fn, setup::doctor::fn, setup::doctor::release::fn, setup::doctor::version::fn, setup::exe::fn |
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
| `text::code` | 0.00 | 0 | 9 | text: Hue, Ink, Kind, Rendered, Rendered.code, Rendered.lines, Rendered.rows, Rendered.starts, Rendered.words, Row, Tone, text::editor::fn, text::highlight::fn, text::markdown::split::fn |
| `text::code::themed` | 0.00 | 0 | 3 | core/shared: Theme; text: Rendered, Rendered.themed, text::code::fn |
| `text::decor::comments` | 0.00 | 0 | 1 | text: Kind |
| `text::decor::last` | 0.00 | 0 | 1 | text: text::memo::fn |
| `text::decor::paint` | 0.00 | 0 | 6 | text: Decor, Kept, Kind, Mark, Row, text::editor::fn |
| `text::decor::run` | 0.00 | 0 | 6 | text: Ask, Ask.doc, Ask.hashes, Ask.want, Decor, Filled, text::decor::fill::fn |
| `text::edit` | 0.00 | 0 | 2 | text: DateKey, Editor, Editor.date |
| `text::editor::history` | 0.00 | 0 | 5 | text: Known, Loglet, Mark, Op, Shared |
| `text::editor::wrap` | 0.00 | 0 | 1 | text: text::markdown::table_line::fn |
| `text::find_member` | 0.00 | 0 | 3 | core/shared: FindRules, Verdict; text: CodeKinds |
| `text::markdown::code` | 0.00 | 0 | 11 | text: Fence, Kind, Logical, Mark, Parse, Parse.doc, Rendered, Row, text::code::fn, text::highlight::fn, text::markdown::doc_comment::fn, text::markdown::fence::fn |
| `text::markdown::doc_comment` | 0.00 | 0 | 16 | text: Fence, Hue, Ink, Logical, Mark, Md, Parse, Parse.doc, Rendered, Rendered.code, Rendered.lines, Rendered.rows, Rendered.starts, Renderer, Renderer.code_rows, Renderer.out, Row, Row.fill, text::ink::fn, text::markdown::blocks::fn, text::markdown::code::fn, text::markdown::doc_comment::md::fn, text::markdown::fence::fn, text::markdown::logicals::fn |
| `text::markdown::kept::docs` | 0.00 | 0 | 2 | text: Source, text::markdown::doc_comment::fn |
| `text::markdown::kept::lines` | 0.00 | 0 | 1 | text: Mark |
| `text::markdown::kept::live` | 0.00 | 0 | 2 | text: Rendered, Rendered.lines, Row |
| `text::markdown::kept::tags` | 0.00 | 0 | 2 | text: Mark, text::note_names::fn |
| `text::markdown::kept::walk` | 0.00 | 0 | 5 | text: Block, BlockTags, Mark, Parse, Source |
| `text::markdown::kept::words` | 0.00 | 0 | 2 | text: Parse |
| `text::markdown::renderer` | 0.00 | 0 | 3 | text: Hue, Ink, Mark |
| `text::markdown::starts` | 0.00 | 0 | 6 | text: Mark, Renderer, Renderer.code_rows, Renderer.front_rows, Renderer.out, Renderer.width, ToSource, text::align::fn, text::editor::fn, text::markdown::fn |
| `text::markdown::table_dash` | 0.00 | 0 | 8 | text: Cell, Finder, Model, Part, Source, text::markdown::blocks::fn, text::markdown::fence::fn, text::markdown::table_find::fn |
| `text::markdown::table_line` | 0.00 | 0 | 4 | text: Finder, Part, text::markdown::fence::fn, text::markdown::table_dash::fn |
| `text::markdown::themed` | 0.00 | 0 | 8 | core/shared: Theme, core::shared::ink::fn; text: Mark, Parse, Rendered, Rendered.themed, text::markdown::fn, text::markdown::split::fn, text::markdown::wrap::fn |
| `text::note_hash` | 0.00 | 0 | 1 | text: text::fnv::fn |
| `text::session_ids` | 0.00 | 0 | 1 | core/shared: core::shared::fn |
| `text::terminal` | 0.00 | 0 | 7 | core/shared: core::shared::fn; keys: KeyCode, KeyEvent, KeyEvent.code, KeyEvent.modifiers, KeyModifiers, KeyModifiers.contains, KeyModifiers.intersects, MouseButton, MouseEvent, MouseEvent.column, MouseEvent.kind, MouseEvent.modifiers, MouseEvent.row, MouseEventKind |
| `text::windows::look` | 0.00 | 0 | 1 | text: Kind |
| `core::agent` | 0.02 | 2 | 98 | core/agent: Cmd, Heard, Out, Settle, Settle.float, Settle.unnamed, Start, Start.at, Start.env, Start.name_model, Start.naming_off, Start.programs, Start.root, Start.shell_env, Sub, To, core::agent::asks::fn, core::agent::event::fn, core::agent::lift::fn, core::agent::out::fn, core::agent::said::fn, core::agent::settle::fn, core::agent::view::fn; core/board_link: BoardLink, BoardLink.holds, BoardLink.opened, BoardLink.watch, Msg, Out, Session, core::agent::board_link::fn; core/chat_input: ChatPane, ChatPane.at_open, ChatPane.chip_file, ChatPane.chip_files, ChatPane.chip_labels, ChatPane.chip_text, ChatPane.chip_window, ChatPane.chip_window_lines, ChatPane.chip_window_open, ChatPane.chip_window_rows, ChatPane.chip_window_scroll, ChatPane.context_about, ChatPane.date_open, ChatPane.doc_selected, ChatPane.due_at, ChatPane.history_entry, ChatPane.in_code, ChatPane.input_blank, ChatPane.input_cursor, ChatPane.input_empty, ChatPane.input_rows, ChatPane.input_selected, ChatPane.input_selection, ChatPane.input_text, ChatPane.input_view, ChatPane.pick_rows, ChatPane.picks, ChatPane.sends_image, ChatPane.slash_commands, ChatPane.slash_open, ChatPane.tools_cursor, Msg, News; core/composer: EditMsg, Msg; core/hold: Hold, Msg, core::agent::hold::fn; core/images: ImageNames, Msg, Out, core::agent::images::fn; core/jobs: Jobs, Jobs.asks_title, Jobs.has_no_job, Jobs.recap_at, Jobs.takes_job, Jobs.writes_recap_of, Msg, RecapJob; core/link: AgentLink, AgentLink.asks, AgentLink.asks_title, AgentLink.cannot_fork, AgentLink.down, AgentLink.name, AgentLink.naming_off, AgentLink.ready, AgentLink.running, AgentLink.starting, AgentLink.takes_images, AgentLink.waits_since, Msg, Need, News, Question; core/names: Msg, Names; core/root: ChatView, Msg; core/shared: Ask, At, At.instant, Attachment, ChipHead, Choice, Cmd, Event, InputView, Kind, Pick, Picks, SavedChip, SessionInfo, State, ToolInfo.error, ToolInfo.place, ToolUse, core::shared::fn; core/side_chats: Msg, Out, Permission, SideChats, SideChats.fork_ids, SideChats.forks_of, SideChats.shown, Told, core::agent::side_chats::fn, core::agent::side_chats::names::fn; core/terms_io: Msg, News, Terminals, Terminals.born, Terminals.busy, Terminals.draw, Terminals.free_terminal, Terminals.full_screen, Terminals.pane_slot, Terminals.pid, Terminals.quit_waits, Terminals.result_text, Terminals.results, Terminals.running, Terminals.running_fork, Terminals.shown, Terminals.slot_of_fork, Terminals.state, Terminals.text, Terminals.zendo_id, core::agent::terms_io::fn; core/titles: Msg, Titles; core/transcript: Msg, Out, Threads, Threads.any_busy, Threads.get, core::agent::transcript::fn, core::agent::transcript::thread::fn |
| `text::markdown::kept` | 0.02 | 1 | 48 | text: Annotation, Annotation.line, BlockState, BlockTags, BlockView, Change, Change.held, Change.new_end, Change.old_end, Chunks, Chunks.hashes, Docs, Docs.lines, Docs.of, Docs.on, Docs.span, Docs.version, Light, Light.aligned, Light.at, Light.fenced, Lines, Lines.len, Live, Mark, Notes, Notes.all, Notes.changed, Notes.of, Notes.on, Notes.put, Notes.rows, Offsets, Offsets.add_rows, Offsets.extend, Offsets.get, Offsets.last, Offsets.len, Offsets.range, Offsets.search, Offsets.shift_from, Offsets.splice, Offsets.truncate, Old, Old.line, Old.next, Old.tags, Parse, Parse.clone, Parse.front, Parse.is_code, Parse.is_doc, Parse.light, Pass, Pass.count, Pass.counted, Pass.dirty, Pass.kept, Pass.owned, Pass.remade, Pass.resized, Pass.shift, Pass.since, Pass.skim, Pass.skim_row, Pass.stale, Pass.tail, Pass.walked, Pass.window, Pass.wrapped, Place, Place.at, Place.fenced, Place.next, Remade, Remade.from, Remade.number, Remade.to, Row, Run, Run.first, Run.len, Since, Spare, Spare.put, Spare.take, Spare.trim, Spared, Spliced, Splits, Stop, Walk, Walk.at, Walk.fenced, Walk.from, Walk.line, Walk.rows, text::code::fn, text::decor::fn, text::markdown::change::fn, text::markdown::fence::fn, text::markdown::fn, text::markdown::kept::code::fn, text::markdown::kept::docs::fn, text::markdown::kept::offsets::fn, text::markdown::spare::fn, text::markdown::split::fn, text::markdown::table_dash::fn, text::memo::fn, text::note_names::fn |
| `core::app::wake` | 0.02 | 1 | 45 | core/agent: Agent.agent_starts, Agent.answers, Agent.drafts_due_at, Agent.hold, Agent.slot_state, Agent.threads, Agent.view, Msg; core/chat_input: Msg; core/docs: Docs.edit_dirty, Docs.idle, Docs.last_edit, Docs.library_view, Docs.tree_view, Docs.writing; core/hold: core::agent::hold::fn; core/library: View.opening, View.rewrap_at; core/media: Sound.blinking; core/pointer: Msg; core/root: App, App.agent, App.docs, App.held, App.leaving, App.now, App.overlays, App.quit, App.sound, App.status, App.wakes, Ask, ChatView.follow_at, ChatView.rows, Commands, Held.until, Leaving.runs, Msg, Overlay, Overlays.has, Told, core::app::cli::fn, core::app::code_nav::hover::fn, core::app::code_nav::occurrences::fn, core::app::events::fn, core::app::files::fn, core::app::files::news::fn, core::app::fit::chat::fn, core::app::held::fn, core::app::info::fn, core::app::lsp::fn, core::app::pointer::fn, core::app::syntax_question::fn, core::app::tree::fn, core::app::version::fn, core::app::work::names::fn, core::app::work::recap::fn, core::app::worktree::fn, core::app::write_large::fn; core/shared: At.instant, State, core::shared::session::fn; core/status: Msg, Status.ends_at; core/transcript: Threads.get, core::agent::transcript::lay::after::fn; core/tree: View.hint_until |
| `core::agent::chat_input::composer` | 0.02 | 1 | 42 | core/composer: AtKey, AtPick, ChipMove, ChipView, EditMsg, EditOut, Msg, Out, Slash, Slash.commands, Slash.hits, Slash.open, Slash.sel, Token, Tools, core::agent::chat_input::composer::at::fn, core::agent::chat_input::composer::chip_view::fn, core::agent::chat_input::composer::chips::fn, core::agent::chat_input::composer::draft::fn, core::agent::chat_input::composer::slash::fn; core/shared: At, Attachment, Chip, Chip.attach, Chip.context, Chip.label, Command, DraftChip, DraftChip.file, DraftChip.image, InputDraft, InputDraft.about, InputDraft.chips, InputDraft.context, InputDraft.default, InputDraft.text, InputView, Latest, Latest.cancel, Latest.resolve, Latest.start, Opened, Question, SavedChip, Sent, Sent.chips, Sent.text, Ticket, core::shared::chip_text::fn, core::shared::fn, core::shared::rank::fn; keys: KeyCode, KeyEvent, KeyEvent.code; text: Editor, Editor.backspace, Editor.clear_text, Editor.clone, Editor.col, Editor.commit, Editor.cursor_visual, Editor.date, Editor.delete, Editor.delete_selection_or, Editor.dirty, Editor.enter, Editor.in_fence, Editor.is_empty, Editor.left, Editor.lines, Editor.move_to_end, Editor.on_edge, Editor.opens_fence, Editor.right, Editor.row, Editor.segments, Editor.select_with, Editor.selected_text, Editor.selection, Editor.slashes_to_date, Editor.take, Editor.text, Editor.type_over, Editor.type_str, Editor.vertical, text::edit::fn |
| `core::app::steps` | 0.03 | 1 | 39 | core/agent: Agent.full_screen, Agent.threads, Agent.view, Msg; core/composer: Msg; core/docs: Docs.library_view, Docs.writing; core/library: View.current, View.opening; core/root: App, App.agent, App.cfg, App.docs, App.focus, App.overlays, App.state, App.step_read, ChatView.rows, ChatView.transcript, Cmd, Commands, Config.root, Msg, Overlay, Overlays.bottom_up, Refreeze, Shown.text, StepMsg, StepOut, Task, Transcript.cursor, Transcript.selecting, Transcript.step_at, Why, core::app::chat::inputs::fn, core::app::events::fn, core::app::files::fn, core::app::info::fn, core::app::overlays::fn; core/shared: Focus, Item, Place, Source, State.session, State.tree_view, StepOutput, Ticket, ToolUse, core::shared::chip_text::fn, core::shared::fn; core/side: Side; core/transcript: Msg, Threads.get |
| `core::docs::find` | 0.03 | 1 | 36 | core/find: Cmd, FindMode, FindMode.step_in, Library, Match, Msg, News, Out, PathMatch, Preview, Ranked, Ranked.lower, Ranked.paths, Ranked.text, Row, Searched, Searched.ask, Searched.blank, Symbols, Tab, TextMatch, View, WorkerCmd, core::docs::find::query::fn; core/shared: Ask, DirAsk, FindRules, FindRules.included, FindRules.order, FindRules.page, Hit, Latest, Latest.resolve, Latest.start, Latest.value, Note, Order, Order.name, Order.other, Out, Snippet, Sources, Symbol; text: CodeKinds, CodeKinds.is_code, Field, Field.key, Field.paste, Field.set, Field.starts_with, Field.strip_prefix, Field.trim, Kept, text::find_member::fn |
| `main::run` | 0.03 | 1 | 35 | atomic: atomic::lock::fn; core/root: Config; core/shared: AgentEnv, AgentEnv.off, AgentEnv.problems, AgentEnv.untrusted, NotesRepo, Settings; keys: keys::fn; main: Args, Args.action, Args.agent, Args.fix, Args.fonts, Args.live, Args.notes_repo, Args.offline, Args.profile, Args.sub, Args.with_agent, main::args::fn; repo: Limits, repo::fn; runtime: runtime::platform::syntax_load::fn; setup: Answers, Command, DoctorFlags, Layered.cfg, Owner, Paths, Syncer, Terminal, UserConfig, UserConfig.highlight, setup::config::agent_env::fn, setup::config::fn, setup::config::layers::fn, setup::config::move_old::fn, setup::config::notes::fn, setup::config::paths::fn, setup::config::settings_read::fn, setup::config::trust::fn, setup::doctor::off::fn, setup::sync::fn |
| `runtime::platform::executor` | 0.03 | 1 | 35 | atomic: atomic::stop::fn; core/agent: Cmd, Msg; core/docs: Cmd; core/library: Cmd; core/link: Cmd; core/root: Cmd, Msg, SafeCmd, Sub; core/shared: Event; core/tree: Cmd; core/writes: Cmd; runtime: Aborts, Aborts.abort, Aborts.clone, Aborts.keep, AgentGate, Budget, Context, Context.decor, Lane, Lane.close, Lane.push, Lane.queued_writes, Minutes, Owned, Release, Services, Sink, Sources, Writer, Writer.expect, Writer.push, Writer.settle, runtime::platform::abort::fn, runtime::platform::digest::fn, runtime::platform::executor::stop::fn, runtime::platform::perform::fn, runtime::platform::writer::fn; telemetry: Telemetry; text: Decor, Highlight |
| `core::app::note_tabs` | 0.03 | 1 | 33 | core/agent: Agent.full_screen; core/docs: Docs.all_tabs, Docs.body_of, Docs.float_in, Docs.float_open, Docs.follows, Docs.is_there, Docs.library_view, Docs.read_place, Docs.shows, Docs.tabs, Docs.writing, Msg, Out; core/editor: Pass; core/library: View.current, View.notes_dir, View.opening, View.peek; core/look: Look.open; core/root: App, App.agent, App.cfg, App.docs, App.focus, App.look, App.now, App.state, Cmd, Commands, Config.root, Pointed, Target, Why, core::app::cmd::fn, core::app::docs_calls::fn, core::app::files::fn, core::app::files_apply::fn, core::app::find::fn, core::app::info::fn, core::app::jumps::fn, core::app::version::fn; core/shared: Focus, LastDoc, Place, Source, State, State.session, State.session_docs, State.session_tabs; core/tabs: Msg, Out, SessionMsg, Tabs, Tabs.active, View, View.active, View.paths |
| `core::app::tree` | 0.03 | 1 | 33 | core/docs: Docs.in_root, Docs.tree_view, FieldAt, Msg, Out; core/root: App, App.cfg, App.docs, App.focus, App.keys, App.now, App.state, Commands, Config.root, Sub, core::app::base_pick::fn, core::app::chat::fn, core::app::cmd::fn, core::app::count::fn, core::app::field_keys::fn, core::app::files::fn, core::app::files_apply::fn, core::app::float::fn, core::app::info::fn, core::app::jumps::fn, core::app::library::fn, core::app::modes::fn, core::app::work::fn, core::app::worktree::fn; core/shared: At.instant, Focus, State.tree, State.tree_all, State.tree_view, View; core/tree: Msg, Out, View.changes_shown, View.stale, View.watched; keys: KeyEvent, Keymap.get, Pane |
| `core::docs::msg` | 0.03 | 1 | 32 | core/conflicts: Msg, News; core/docs: EditorPlain.into_msg, FieldAt, FieldMsg, FindPlain.into_msg, Follow, LibraryPlain.into_msg, PlainMsg, TreePlain.into_msg, WorkPlain.into_msg; core/editor: Msg, News; core/find: Msg, News; core/large: Msg, News; core/library: Msg, News; core/logs: Msg; core/tabs: Msg, News; core/tree: Msg, News; core/work: Msg, News; core/writes: Msg, News; text: Shared |
| `core::docs::loads` | 0.04 | 1 | 28 | core/conflicts: Msg; core/docs: Cmd, Docs, Docs.library, Docs.load_before, Docs.moving, Docs.writer, Docs.writes, Moves.from, Moves.held_over, Moves.hold, Moves.last_name, Moves.sent_source, Moves.source_of, Moves.to, Msg, Out, core::docs::backups::fn; core/editor: Msg, core::docs::editor::step::fn; core/library: Asked, Cmd, Library.open_note, Library.shared_body_of, Library.waiting_load, Msg, Out; core/root: Task; core/shared: At, Note, Ticket; core/writes: Msg, News, Out, Writes.new_again, Writes.unsaved; text: Shared |
| `core::ui::write` | 0.04 | 1 | 28 | core/agent: Agent.view; core/docs: Docs.cursor_in, Docs.draw_write, Docs.float_in, Docs.float_opened_in, Docs.lines_in, Docs.path_in, Docs.read_scroll_in, Docs.title_line_in, Docs.version_in, Docs.written_rows_in, Docs.written_words_in; core/editor: Pass; core/root: App, ChatView.shown, Frame, Frame.over_limit, Frame.pass, Frame.regions, Frame.text_width, Frame.word_count, Frame.word_limit, core::app::code_nav::occurrences::fn, core::app::fn, core::app::info::fn, core::app::query::fn, core::app::spec::fn, core::ui::code_pane::fn, core::ui::float::fn, core::ui::layout::fn, core::ui::paint::fn, core::ui::read::fn, core::ui::read_marks::fn, core::ui::review::fn, core::ui::write::write_shown::fn; core/shared: Focus, Theme, Theme.on_float, WrittenRows, WrittenRows.spans, core::shared::row_span::fn; text: Region, text::code::fn, text::memo::fn |
| `setup::doctor::checks` | 0.04 | 1 | 28 | core/shared: AgentEnv.off, AgentEnv.vars, Structure; docs: docs::structure::fn; lsp: System; repo: repo::fn; runtime: runtime::media::music::fn, runtime::platform::syntax_load::fn; setup: Change, Fix, Out, Out.failed, Paths, Paths.agents_off, Paths.answers, Paths.env, Paths.locks, Paths.notes_dir, Paths.root, Place, Problem, UserConfig, UserConfig.highlight, UserConfig.keymap, UserConfig.keys, UserConfig.music, setup::config::fn, setup::config::paths::fn, setup::doctor::agent_checks::fn, setup::doctor::codex_hooks::fn, setup::doctor::config_checks::fn, setup::doctor::fix::fn, setup::doctor::fn, setup::doctor::fonts::fn, setup::doctor::lsp::fn, setup::doctor::notes::fn, setup::doctor::off::fn, setup::doctor::project::fn, setup::doctor::setup::fn |
| `core::app::new` | 0.04 | 2 | 51 | core/agent: Agent, Msg, Start; core/codex_trust: CodexTrust; core/docs: Docs; core/help: KeyHelp; core/jobs: Msg; core/key_seq: KeySeq; core/look: Look, Msg; core/media: Sound; core/recaps: Msg; core/rekey: Msg; core/root: App, App.cfg, Cmd, Commands, Config, Config.agent, Config.agent_env, Config.notes_dir, Config.programs, Config.root, Config.user_config, Msg, core::app::chat::fn, core::app::cli::codex_hooks::fn, core::app::events::fn, core::app::files::fn, core::app::find::fn, core::app::leaving::fn, core::app::lsp::fn, core::app::modes::fn, core::app::rekey::fn, core::app::step::fn, core::app::syntax_question::fn, core::app::terminal::fn, core::ui::fn; core/shared: AgentEnv.agents_error, AgentEnv.off, AgentEnv.shell_vars, AgentEnv.trusted, AgentEnv.vars, Api, At, At.instant, Programs.clone, Settings, Settings.auto_recap, Settings.hint_models, Settings.keymap, Settings.keymap_file, Settings.music, Settings.name_models, Settings.sound, Settings.width, State, core::shared::codex_home::fn, core::shared::profile::fn, core::shared::settings::fn, core::shared::theme::fn; core/tips: Tips; core/version: Update; responsiveness: Responsiveness; text: DateFormat, Loglets, text::answers::fn |
| `core::app::chat_view` | 0.04 | 1 | 25 | core/root: Asked, Asked.moves, Asked.places, Asked.then, Follow, Freeze, Freeze.again, Freeze.holds, Freeze.key, Freeze.moved, Freeze.peek, Freeze.refreeze, Freeze.rows, Freeze.take, Kept, Live, Live.after, Live.at, Live.names, Msg, Out, Places, Refreeze, Round, Shown, Shown.is_empty, Shown.len, Shown.place_of, Shown.row_of, Then, Transcript, Transcript.cursor, Transcript.drag_to, Transcript.enter_at, Transcript.focus, Transcript.go_to_end, Transcript.go_to_last_text, Transcript.key, Transcript.move_rows, Transcript.on, Transcript.place, Transcript.places, Transcript.put, Transcript.selection, Transcript.set_free, Transcript.show_rows, Transcript.unselect, core::app::chat_view::follow::fn; core/shared: At; core/transcript: RowPlace, Threads, Threads.get, core::agent::transcript::laid::follow::fn; text: Row, text::select::fn |
| `core::ui::tree` | 0.04 | 1 | 25 | core/agent: Agent.writes_recap_of; core/docs: Docs.library_view, Docs.tree_view; core/library: View.marked; core/root: App, App.keys, FilterOf, Frame, Frame.tree_fold, Frame.tree_moves, Frame.tree_rows, HeadNames, RowsOf, core::app::info::fn, core::app::query::fn, core::ui::field::fn, core::ui::tree_head::fn, core::ui::tree_rows::fn, core::ui::tree_strip::fn; core/shared: Focus, Names.agent, Row, State.files, State.session, Theme, Theme.dim, Theme.fg, Theme.line, Theme.panel, Theme.sel, View; core/tree: View, View.about, View.base, View.changes, View.changes_dir, View.changes_shown, View.current, View.deleted, View.error, View.extensions, View.files, View.filter, View.label, View.main_checkout, View.project, View.regex, View.rows, View.rules, View.scanning, View.scroll, View.sel, View.view, View.walking, View.worktree, View.worktree_view; keys: Keymap.first, Keymap.hint, Keymap.key, Pane; text: text::markdown::themed::fn |
| `core::ui::layers` | 0.04 | 1 | 24 | core/docs: Docs.float_rect_in; core/editor: Pass; core/root: App, Body, Overlay, Overlays.bottom_up, Overlays.over, Rows, core::app::info::fn, core::app::query::fn, core::app::syntax_question::fn, core::app::undo::fn, core::ui::base_pick::fn, core::ui::chip_view::fn, core::ui::codex_trust::fn, core::ui::conflict::fn, core::ui::find::fn, core::ui::overlay_keys::fn, core::ui::overlays::fn, core::ui::rekey::fn, core::ui::tips::fn, core::ui::watch_limit::fn; core/shared: Focus |
| `runtime::platform::perform` | 0.04 | 2 | 47 | core/agent: Cmd, Msg; core/agent_log: Cmd, Msg; core/background: Cmd, Msg; core/chat_input: News.into; core/codenav: Cmd; core/codex_trust: Msg; core/copies: Msg; core/fonts: Msg; core/jobs: Msg.into; core/look: Cmd; core/root: Cmd, Msg, Own, PasteInto, SafeCmd, Saved; core/shared: FileOp, LogFailure, OwnText.made, Refusal; core/side_chats: Told.into; procs: procs::fn; runtime: Placed, runtime::agent::perform_forks::fn, runtime::codenav::lsp_servers::fn, runtime::docs::perform_backup::fn, runtime::docs::perform_docs::fn, runtime::docs::perform_files::fn, runtime::docs::perform_link::fn, runtime::docs::perform_view::fn, runtime::docs::tree_git_base::fn, runtime::machine::perform_settings::fn, runtime::platform::clipboard::fn, runtime::screen::perform_fonts::fn; setup: setup::logs::fn, setup::state::fn; text: Decor, text::windows::fn, text::zendo_dir::fn |
| `core::app::code_nav::comments` | 0.05 | 1 | 22 | core/codenav: CodeNav.ready, CodeNav.serves, Msg; core/docs: Docs.float_open, Docs.held_version, Docs.library_view, Docs.read_comments, Docs.read_document_path, Docs.read_line_count, Docs.read_row_text, Docs.read_scroll, Docs.read_shows_comment, Docs.read_to_source, Docs.writing, Msg; core/editor: Comments, Msg, Pass; core/library: View.current, View.opening, View.peek; core/root: App, App.codenav, App.docs, Commands, ScreenLayout.main, ScreenLayout.note_area, core::app::codenav::fn, core::app::files_apply::fn, core::app::fit::fn, core::app::info::fn, core::app::read::large::fn, core::ui::read_plan::fn, core::ui::screen::fn; text: text::code::fn, text::link_ref::fn, text::select::fn |
| `core::app::say` | 0.05 | 1 | 22 | core/agent: Msg; core/composer: Msg; core/docs: Docs.edit_cursor, Docs.edit_lines, Docs.edit_selected_text, Docs.edit_selection, Docs.float_open, Docs.read_cursor, Docs.read_to_source, Docs.writing, Msg; core/editor: Msg, Pass, Say; core/root: App, App.docs, App.focus, Commands, core::app::chat::fn, core::app::chat::inputs::fn, core::app::events::fn, core::app::files_apply::fn, core::app::fit::fn, core::app::info::fn, core::app::selection::fn, core::app::side_info::fn, core::ui::read_plan::fn; core/shared: Focus; text: text::code::fn |
| `core::agent::transcript::lay` | 0.05 | 1 | 21 | core/shared: Item, Items; core/transcript: core::agent::transcript::lay::chips::fn, core::agent::transcript::lay::questions::fn, core::agent::transcript::lay::steps::fn; text: Code, Code.paint, Hue, Ink, Lit, Rendered.lines, Rendered.rows, Row, Row.clock, Row.fill, Tone, text::ink::fn, text::markdown::fn, text::markdown::split::fn, text::markdown::wrap::fn, text::memo::fn, text::shell::fn |
| `core::docs::large::registry` | 0.05 | 1 | 21 | core/large: Large, News, Out, Saved, View, Writing, core::docs::large::draw::fn, core::docs::large::editing::fn, core::docs::large::steps::fn; core/shared: Draw, Move, Row, Step, Waiting.clone; text: Shape, text::windows::fn |
| `tea_demo::runtime::executor` | 0.05 | 1 | 21 | tea_demo: Cmd, Disk, Event, FileText, Msg, Resolution, Save, Save.base, Save.text, Seed, Taken, Ticket, Written |
| `text::markdown::table_draw` | 0.05 | 1 | 21 | text: Cell, Cell.blocks, Cell.col, Cell.cols, Cell.row, Cell.text, Hue, Ink, Ink.bg, Model, Model.align, Model.bands, Model.caption, Model.cells, Model.cols, Model.head, Model.parts, Part, Row, Row.fill, Tone, text::ink::fn, text::markdown::inline::fn, text::markdown::table::fn, text::markdown::wrap::fn |
| `core::ui::overlay_keys` | 0.05 | 1 | 20 | core/help: KeyHelp, KeyHelp.draw, KeyHelp.view; core/rekey: KeyTarget; core/root: App, App.keys, Facts.version, Frame, Frame.key_targets, core::app::code_nav::fn, core::app::info::fn, core::app::query::fn, core::ui::layers::fn, core::ui::rekey::fn; core/shared: Names.fill, Theme, Theme.acc, Theme.acc2, Theme.dim, Theme.fg, Theme.panel; keys: Keymap.key, Pane, keys::actions::fn |
| `session::pty` | 0.05 | 1 | 20 | core/shared: Command; mcp: mcp::fn; session: Hooks, Inbox, Recorder, Replies, Resume, Resume.id, Resume.prompt, Shared, Shared.lock, Stopped, Tell, Teller, Threads, Threads.alive, Threads.input, Threads.reaped, Threads.stop, session::pty_io::fn, session::screen::fn, session::shells::fn, session::teller::fn; setup: setup::exe::fn; text: text::codex_hooks::fn, text::hooks::fn |
| `core::app::fit::chat` | 0.05 | 1 | 19 | core/agent: Agent.threads, Agent.view, Msg; core/editor: Pass; core/root: App, App.agent, App.now, App.sized, Base, ChatPlaces.rows, ChatView.drawn, ChatView.start_rows, Msg, ScreenLayout, ScreenLayout.area, ScreenLayout.base, core::app::after::fn, core::app::info::fn, core::ui::chat_plan::fn, core::ui::cli::fn, core::ui::screen::fn; core/shared: Focus; core/transcript: Msg, Threads.get, core::agent::transcript::laid::follow::fn |
| `core::codenav` | 0.06 | 2 | 36 | core/codenav: Cmd, Msg, Out, Sub; core/comments: Msg, Out; core/hover: Msg, Out; core/lsp: Key, Lsp, Lsp.ready, Lsp.running, Lsp.serves, Lsp.state, Lsp.view, Lsp.wake_at, Lsp.wants_text, Msg, Other, Out, State, View.indexing, View.server, Want; core/nav: Msg, Nav, Nav.hover_due_at, Nav.occ_due_at, Nav.view, Nav.waits, Out, View.hover, View.marks; core/occ: Msg, Out; core/shared: Answer, At.from, At.line, Here, Kind, Language, Mark, Name, Shown, Shows, Spot, Spot.doc |
| `core::docs::out` | 0.06 | 1 | 18 | core/docs: Cmd; core/editor: Out; core/find: Out; core/library: Out; core/root: Cmd, Task; core/shared: OwnText, Part, Ticket; core/tabs: Out; core/tree: Out; core/work: Out; core/writes: Out; text: Typed |
| `setup::doctor::lsp` | 0.06 | 1 | 18 | core/shared: Choice, Language, Language.command, Language.install, Language.name, core::shared::lsp::entry::fn; lsp: Programs, Server; setup: Asker, Layered.cfg, Layered.off, Out, Place, Place.config, Place.home, Place.locks, Place.root, Place.sources, Place.trusted, UserConfig.lsp, setup::config::agent_env::fn, setup::config::file_choice::fn, setup::config::layers::fn, setup::config::lsp_choice::fn, setup::config::lsp_write::fn |
| `setup::doctor::project` | 0.06 | 1 | 18 | atomic: atomic::update::fn; core/shared: AgentEnv.problems, Kind, Structure, core::shared::profile::fn; lsp: System; repo: repo::fn; setup: Asker, Out, Paths, Paths.env, Paths.locks, Paths.root, Place, UserConfig, setup::config::change::fn, setup::config::fn, setup::doctor::fn, setup::doctor::lsp::fn, setup::doctor::lsp_ask::fn |
| `text::markdown::logicals` | 0.06 | 1 | 18 | text: Kind, Logical, Logical.n, Logical.table, Logical.text, Logical.verbatim, Mark, Parse, Parse.colors, Parse.fence, Parse.skip_blank, Parse.skip_title, Parse.title_skipped, Rendered, Renderer, Renderer.code_rows, Renderer.fence, Renderer.line, Renderer.out, Renderer.skip_blank, Renderer.title_skipped, Renderer.width, Row, text::markdown::blocks::fn, text::markdown::fn, text::markdown::starts::fn, text::markdown::table::fn |
| `core::docs::editor::writer` | 0.06 | 3 | 52 | core/editor: Annotated, Annotated.annotations, Annotated.path, Annotated.ticket, Annotated.version, Asked, Asks, Asks.asked, Asks.latest, Change, Change.body, Change.path, Comments, Comments.path, Comments.version, Document, Float, Geometry, Geometry.code, Geometry.note, Geometry.rows, Geometry.text, Mode, Moved, Moved.keys, Msg, Pass, ReadShown, Reader, Reader.anchor, Reader.at, Reader.col, Reader.cursor, Reader.rekey, Reader.row, Reader.rows_moved, Reader.scroll, Reader.selected_text, Reader.selection, Reader.selection_rows, Reader.selection_text, Reader.table, Reader.text_changed, Say, Seen, Seen.asks_external, Seen.document, Seen.editor, Seen.file, Seen.float, Seen.float_number, Seen.idle, Seen.last_edit, Seen.mode, Seen.path, Seen.reader, Seen.saved_at, Seen.say, Seen.written_document, Shown, Shown.written, Window, Window.line0, Window.line_rows, Window.total, WindowOf, Written, Written.spans, Written.window, core::docs::editor::geometry::map::fn, core::docs::editor::view::fn, core::docs::editor::view_window::fn, core::docs::editor::view_write::fn, core::docs::editor::view_write_rows::fn, core::docs::editor::view_write_window::fn, core::docs::editor::writer::place_facts::fn; core/shared: CodeRun, LastDoc, Latest.cancel, Latest.is_waiting, Latest.resolve, Latest.start, RowSpan, RowsOf, Save, Save.dirty, Theme, Ticket, WrittenRows, core::shared::gutter::fn, core::shared::paint::fn, core::shared::row_span::fn; text: Ask, Decor, Editor, Editor.after, Editor.anchor, Editor.as_own_document, Editor.col, Editor.date, Editor.dirty, Editor.external_next, Editor.lines, Editor.logged_again, Editor.row, Editor.selected_text, Editor.selection, Editor.text, Editor.trim_text_end, Editor.version, Editor.want_x, Kept, Range, text::boxtable::fn, text::decor::fn, text::memo::fn |
| `core::agent::transcript::lay::after` | 0.06 | 1 | 17 | core/shared: Item, Items.get, Items.running_run, State, ToolInfo.place, ToolUse, ToolUse.info, ToolUse.kind, ToolUse.title, core::shared::chip_text::fn; core/transcript: Thread, Thread.busy, Thread.items, Thread.news, Thread.queue, core::agent::transcript::lay::fn; text: Hue, Ink, Place, Row, Row.filled, Tone, text::ink::fn, text::markdown::wrap::fn |
| `core::app::modes` | 0.06 | 1 | 17 | core/look: Msg, Out; core/root: App, App.focus, App.keys, App.look, App.state, Cmd, Commands, SafeCmd, core::app::cmd::fn, core::app::info::fn, core::app::tree::fn, core::app::work::fn; core/shared: Focus, State.theme, State.tree, core::shared::theme::fn; keys: KeyCode, KeyEvent, KeyEvent.code, Keymap.get |
| `agent::acp` | 0.07 | 1 | 15 | agent: Action, Caps, Caps.fork, Caps.image, Caps.load, Setting, agent::questions::fn, agent::settings::fn, agent::tool_events::fn; core/shared: Choice, Command, DiffView, Event, Pick |
| `core::app::codenav` | 0.07 | 1 | 15 | core/codenav: Msg, Out; core/pointer: Msg; core/root: App, App.codenav, App.now, Cmd, Commands, core::app::code_nav::comments::fn, core::app::code_nav::fn, core::app::code_nav::hover::fn, core::app::code_nav::places::fn, core::app::code_nav::search::fn, core::app::info::fn, core::app::pointer::fn; core/shared: At.instant |
| `core::docs::large::owner` | 0.07 | 2 | 30 | core/large: Check, Cmd, Failure, News, Op, Out, Saved, Scan, Stamp, Told, Writing, Written.clone, core::docs::large::answer::fn, core::docs::large::editing::fn, core::docs::large::fn; core/shared: Edit, Latest, Latest.cancel, Latest.edit, Latest.is_waiting, Latest.resolve, Latest.start, Latest.value, Part, Row, Ticket; text: Kind, Line, Read, Read.bytes, Read.kind, Refused, Shape, Shape.budget, Windows, Windows.first_reads, Windows.held |
| `core::ui::conflict` | 0.07 | 1 | 15 | core/conflicts: Row, View.can_explain, View.rows, View.scroll, Window.above, Window.below, Window.len, Window.start, core::docs::conflicts::view::fn; core/docs: Docs.conflicts_view; core/root: App, core::app::conflict::fn, core::app::info::fn, core::app::query::fn, core::ui::layers::fn, core::ui::overlay_keys::fn; core/shared: Ext.doc, Theme, Theme.add, Theme.del, Theme.dim, Theme.ext, Theme.fg, Theme.panel; text: text::markdown::wrap::fn |
| `core::ui::delta_pane` | 0.07 | 1 | 15 | core/docs: Docs.delta_diff, Docs.library_view, Docs.work_view; core/library: View.current; core/root: App, App.keys, Frame, Frame.regions, core::app::query::fn, core::app::work::fn; core/shared: Focus, Theme, Theme.acc, Theme.dim, Theme.fg, Theme.line; core/work: Base.name, Base.next, View.base, View.scroll; keys: Keymap.first, Pane; text: Decor.diff, Region |
| `agent` | 0.07 | 1 | 14 | agent: Caps.image, Conn, Conn.caps, Conn.cx, Conn.sessions, Conn.shared, Fork, Shared, Shared.answers, Shared.intercept, Shared.replies, agent::acp::fn, agent::fork::fn, agent::settings::fn; core/shared: Attachment, Cmd, Event, core::shared::agent::attach::fn; text: text::osc52::fn |
| `core::app::sub` | 0.07 | 1 | 14 | core/agent: Agent.shown_slots, Sub; core/codenav: Sub; core/root: App, App.agent, core::app::background::fn, core::app::board::fn, core::app::branch::fn, core::app::files::fn, core::app::lsp::fn, core::app::syntax_question::fn, core::app::tree::fn; core/shared: Look, Scan |
| `core::docs::find::msg` | 0.07 | 1 | 14 | core/find: Cmd, FindItem; core/shared: FindRules, Note, Out, Sources, Symbol, Ticket; keys: KeyEvent; text: Kept, Typed |
| `core::docs::writes` | 0.07 | 1 | 14 | core/shared: AfterWrite, BaseHash; core/writes: Base, Cmd, Ends, Ends.end, Ends.none_out, Ends.send, Msg, News, Out, View; text: Shared, text::merge3::fn |
| `session` | 0.07 | 1 | 14 | core/shared: Command, Fact, News, Snap, core::shared::session::fn; session: Change, Cli, Seen, Stopped, Tell, session::stops::fn; text: text::shell::fn, text::terminal::fn |
| `setup::doctor::fix` | 0.07 | 1 | 14 | atomic: atomic::fn, atomic::update::fn; core/shared: Structure, Structure.entries; docs: Issue, Report.issues, Report.parsed, docs::delta::fn, docs::structure::check::fn, docs::structure::fn; setup: Out, Paths, Paths.locks, Paths.root, setup::config::change::fn, setup::config::paths::fn, setup::doctor::claude_task::fn |
| `core::app::forks::io` | 0.07 | 2 | 27 | core/agent: Agent.sides, Out; core/composer: Msg; core/root: App, App.agent, App.cfg, App.fork_waits, App.now, Commands, Config.root, WaitMsg, WaitOut, Waiting, core::app::chat::asks::fn, core::app::chat_keys::fn, core::app::cli::forks::fn, core::app::forks::fn, core::app::info::fn, core::app::side_chat::fn, core::app::side_info::fn; core/shared: At.instant, Question, Question.shown; core/side_chats: Msg, SideChats.of, core::agent::side_chats::fn, core::agent::side_chats::names::fn; text: text::session_ids::fn |
| `core::ui::read_plan` | 0.08 | 1 | 13 | core/docs: Docs.held_hash, Docs.held_lines, Docs.library_view, Docs.read_words; core/library: View.peek; core/root: App, core::app::fn, core::app::info::fn, core::app::query::fn, core::ui::code_pane::fn, core::ui::layout::fn, core::ui::read::fn, core::ui::read_head::fn; core/shared: Facts, Facts.body, Facts.key, Facts.path, Facts.title; text: text::memo::fn |
| `runtime::platform::sources_polled` | 0.08 | 1 | 13 | board: Beat, Journal, board::fn; core/background: Msg; core/board_link: BoardWatch, BoardWatch.dir, BoardWatch.posts, BoardWatch.repo, BoardWatch.sessions, Msg; procs: procs::fn; runtime: Sink, runtime::platform::sources::fn |
| `core::agent::terms_io::terminals` | 0.08 | 2 | 25 | core/shared: Command, Fact, Message, News, News.ended, News.facts, News.finished, News.messages, Output, Programs, Programs.home, Programs.shell, Snap, State, core::shared::fn, core::shared::session::fn; core/terms_io: Mouse, Mouse.kind, Mouse.mods, Out, Said, TermCmd, core::agent::terms_io::choice::fn, core::agent::terms_io::draw::fn, core::agent::terms_io::input::fn; keys: KeyEvent, MouseEvent, MouseEventKind; text: text::terminal::fn |
| `core::docs::editor::reader` | 0.08 | 1 | 12 | core/editor: Flags, TextPlace, Texts, core::docs::editor::reader::select::fn, core::docs::editor::reader_place::fn; core/shared: core::shared::fn; text: Dir, Range, SoftStop, SoftStop.step, text::boxtable::fn |
| `runtime::docs::tree_git_read` | 0.08 | 1 | 12 | core/base_pick: Found; core/shared: AtBase, AtBase.said, AtBase.text, BaseSaid, BaseSaid.unread, Rev; repo: repo::fn; runtime: runtime::docs::tree_git_base::fn, runtime::platform::tree_git::fn, runtime::platform::tree_git_submodule::fn; setup: setup::sync::git::fn; text: text::git_ref::fn, text::worktree::fn |
| `text::decor::chat` | 0.08 | 1 | 12 | text: Ask, Chunks, Decor, Lit, Mark, Rendered, Rendered.code, Rendered.lines, Rendered.starts, Row, text::decor::fn, text::markdown::fence::fn |
| `core::codenav::msgs` | 0.09 | 2 | 23 | core/comments: Msg, Seen; core/hover: Msg; core/lsp: Held, Msg, News, Other, Seen, Want; core/nav: Landed, Msg; core/occ: Msg; core/shared: At, Here, Kind, Name, Place.column, Place.line, Place.path, Symbol, Symbol.item, Symbol.name, Symbol.place; text: Row |
| `runtime::platform::terminal::start` | 0.09 | 2 | 23 | atomic: atomic::lock::fn; core/library: News; core/music: Msg, Output; core/root: App, Cmd, Msg, core::app::query::fn; core/tips: Msg; core/version: Msg; runtime: Context, Executor, Hold, Screen, Sink, runtime::platform::terminal::effects::fn, runtime::platform::terminal::fn, runtime::platform::terminal::modes::fn; setup: Syncer; telemetry: Telemetry |
| `board::tools` | 0.09 | 1 | 11 | board: Journal, Journal.state, Journal.transact, board::fn, board::tools_posts::fn; core/shared: Event, Kind, Msg, Msg.kind, State, State.choice, Status; text: text::session_ids::fn |
| `runtime::screen::pointer` | 0.09 | 1 | 11 | core/pointer: Cmd, Msg; core/root: Msg, Pointed, Target, Under; keys: MouseEvent, MouseEvent.column, MouseEvent.kind, MouseEvent.modifiers, MouseEvent.row, MouseEventKind; text: Selection, Selection.chat, Selection.region |
| `setup::config::move_old` | 0.09 | 1 | 11 | atomic: atomic::lock::fn; setup: Line, setup::config::change::fn, setup::config::cut::fn, setup::config::layers::fn, setup::config::move_old_tables::fn, setup::config::paths::fn, setup::config::read::fn, setup::config::scan::fn, setup::config::settings_read::fn |
| `text::editor` | 0.09 | 2 | 22 | text: DateFormat, DateFormat.format, DateKey, DatePick, DatePick.col, DatePick.date, DatePick.fmt, DatePick.row, History, History.at, History.document, History.fold, History.known, History.log, History.logged, History.logged_at, History.mark, History.open, History.renumber, History.spare, Known, Loglet, Loglet.clone, Loglet.external_next, Loglet.keep_external, Loglet.last, Loglet.record, Loglet.record_external, Loglet.redo, Loglet.replace_last, Loglet.undo, Mark, Mark.after, Mark.lines, Mark.same, Op, Shared, Shared.and_new_line, Shared.capacity, Shared.clone, Shared.len, Shared.place, Shared.split, Shared.trim_end, Since, Step, Step.after, Step.same, Touched, Touched.lines, Touched.steps, text::editor::date::fn, text::editor::fence::fn, text::editor::history::fn, text::editor::history::save::fn, text::editor::list::fn, text::editor::touched::fn, text::editor::wrap::fn, text::merge3::fn |
| `core::agent::out` | 0.10 | 2 | 21 | core/agent: Cmd, Heard; core/composer: AtKey; core/jobs: Out; core/names: Out; core/root: Out; core/shared: Api, Attachment, Chip, InputDraft, Message, Msg, Outgoing, Question, Ticket; core/terms_io: Out, Said; core/titles: Out |
| `runtime::media::music::synth::piano` | 0.10 | 2 | 21 | runtime: Bands.low, Env, Env.active, Env.busy, Env.start, Env.tick, Osc, Osc.step, Rng, Svf, Svf.tick, Svf.tune, Voice, runtime::media::music::synth::dsp::fn |
| `core::agent::transcript` | 0.10 | 2 | 20 | core/shared: At, At.instant, Attachment, Item, Items.append, Items.change, Items.insert, Items.last, Items.last_user, Items.len, Items.open_tools, Message, Outgoing, Outgoing.attach, Outgoing.command, Outgoing.n, Outgoing.question, Outgoing.reads, Outgoing.sent, Outgoing.text, Pick, ToolUse; core/transcript: Choice, Thread.busy, Thread.dropped, Thread.files, Thread.items, Thread.news, Thread.primed, Thread.push, Thread.question_waits, Thread.queue, Thread.session, Thread.thinking, Thread.turn, Threads, core::agent::transcript::ask::fn, core::agent::transcript::cli::fn, core::agent::transcript::life::fn, core::agent::transcript::tools::fn |
| `core::docs::editor::view_write` | 0.10 | 1 | 10 | core/editor: Window.body, Window.first, Window.line0, Window.line_rows, Window.total, Written, Written.window; core/shared: RowSpan, Theme, core::shared::paint::fn, core::shared::row_span::fn |
| `core::screen::rekey::view` | 0.10 | 1 | 10 | core/rekey: Choice, FloatButton, KeyFloat, KeyFloat.choice, KeyFloat.first, KeyFloat.from_model, KeyFloat.message, KeyFloat.suggestions, KeyFloat.target, KeyTarget, KeyTarget.action, KeyTarget.key, KeyTarget.pane; keys: KeySeq, KeySeq.label, Keymap, Pane.name, keys::seq::fn |
| `keys::free` | 0.10 | 1 | 10 | keys: Key, Key.alt, Key.code, Key.ctrl, KeyCode, KeySeq, KeySeq.first, KeySeq.label, Keymap, Pane, Pane.name, keys::seq::fn |
| `runtime::agent::perform_board` | 0.10 | 1 | 10 | board: Journal, Place; core/board_link: BoardAsk, Cmd, Msg; core/shared: How |
| `tea_demo::runtime::sources` | 0.10 | 1 | 10 | tea_demo: Event, Msg, Sub, Watch |
| `runtime::platform::tree_watch` | 0.10 | 3 | 29 | core/shared: Scan, Scan.clone, Scan.root, Scan.want, Scanned, Want; core/status: Msg; core/tree: News; core/watch_limit: Msg; docs: docs::tree::fn; runtime: Backend, Sink, Sink.is_closed, Sink.send, Told, Walk, Walked, Walked.files, Walked.folder_of, Walked.folders, Walked.folders_of, Watching, Woke, runtime::platform::sources::fn, runtime::platform::tree_git::fn |
| `setup::config` | 0.10 | 3 | 29 | atomic: atomic::in_place::fn, atomic::lock::fn; core/shared: Entry, FindConfig, Kind, NotesRepo, Profile, Setting, Settings, core::shared::profile::fn, core::shared::settings::fn; keys: KeySpec, Keymap; setup: Consent, Layered.cfg, Notes, Problem, Trust, setup::config::change::fn, setup::config::layers::fn, setup::config::paths::fn, setup::config::profile::fn, setup::config::read::fn, setup::config::settings_read::fn, setup::config::write::fn; text: Config |
| `text::markdown::table` | 0.11 | 2 | 19 | text: Canvas, Canvas.every_line, Logical, Mark, Model, Model.bands, Model.parts, Parse, Part, Row, text::editor::fn, text::markdown::blocks::fn, text::markdown::fn, text::markdown::logicals::fn, text::markdown::table_find::fn |
| `core::agent::event` | 0.11 | 1 | 9 | core/agent: Agent, Out; core/shared: Ask, At, Event, Item; core/transcript: Msg |
| `core::agent::settle` | 0.11 | 1 | 9 | core/agent: Agent, Agent.link, Out, core::agent::board::fn; core/jobs: Out; core/link: AgentLink.api_ready; core/names: Out; core/shared: At; core/titles: Out |
| `core::app::chat_view::transcript` | 0.11 | 1 | 9 | core/root: Local, Local.inside, Local.outside, Local.rows, Places, Places.anchor, Places.press, Places.row, Shown; text: Dir, Range, SoftStop, SoftStop.step, text::boxtable::fn |
| `core::docs::editor::writer::pass` | 0.11 | 1 | 9 | core/editor: Document, Draft, Draft.asks_external, Draft.editor, Draft.last_edit, Draft.path, Draft.saved_at, Float, Mode, Reader, Say, Writer, Writer.document, Writer.draft, Writer.float, Writer.floats, Writer.held, Writer.held_hash, Writer.mode, Writer.reader, Writer.say; text: Editor |
| `core::docs::library::msg` | 0.11 | 3 | 27 | core/shared: FileOp, FileRequest, Look, Note, Other, Place, Refusal, Seen, StructureNow, Ticket, Visible, Wrap; keys: KeyEvent; text: Kept, Shared |
| `core::ui::caret` | 0.11 | 1 | 9 | core/docs: Docs.float_open; core/editor: Pass; core/root: App, core::app::info::fn, core::app::input::fn, core::app::query::fn; core/shared: core::shared::theme::fn; keys: Pane |
| `runtime::media::music::synth` | 0.11 | 1 | 9 | runtime: Band, Band.chime, Band.clear, Band.play, Band.tick, Beat, Beat.bar, Beat.step, Chord.keys, Master, Master.clear, Master.playing, Master.set_playing, Master.silent, Master.tick, Rng, runtime::media::music::synth::band::fn |
| `setup::doctor::fonts` | 0.11 | 3 | 27 | core/shared: AgentEnv, AgentEnv.vars, Kind, core::shared::profile::fn; keys: Pane; setup: Answers, Answers.drop_retry, Answers.forget, Answers.mark_retry, Answers.remember, Answers.said_no, Curl, Out, Outcome, Recipes, UserConfig, setup::config::fn, setup::config::paths::fn, setup::doctor::config_checks::fn, setup::doctor::fn, setup::doctor::off::fn, setup::fonts::catalog::fn, setup::fonts::fn, setup::fonts::install::fn, setup::fonts::recipe::fn; text: text::answers::fn |
| `core::agent::board_link` | 0.12 | 2 | 17 | core/board_link: BoardAsk, Cmd, Msg, Out, Session, core::agent::board_link::posts::fn; core/shared: End, Event, How, Msg, SessionInfo, State, State.apply, State.choice, State.history, State.live_posts, State.msg, State.msgs, State.pending, State.taken, State.taken_as, core::shared::board::fn, core::shared::fn |
| `lsp::session` | 0.12 | 2 | 17 | core/shared: Cmd, Encoding, End, Event, Limits.initialize, Limits.stop; lsp: Conn, Conn.bad, Conn.encoding, Conn.legend, Group, Group.end, Incoming, Legend, Queue, Start, Start.command, Start.language, Start.limits, Start.options, Start.root, Start.version, lsp::group::fn, lsp::messages::fn, lsp::wire::fn |
| `runtime::platform::exit` | 0.12 | 2 | 17 | core/docs: Cmd; core/root: App, Cmd, Msg, SafeCmd, core::app::query::fn, core::app::step::fn; core/shared: FileOp; core/status: Msg; runtime: Executor, runtime::platform::clock::fn, runtime::platform::executor::fn, runtime::platform::exit_words::fn, runtime::platform::writer::fn |
| `core::agent::chat_input::pane` | 0.12 | 5 | 41 | core/chat_input: Cmd, News, core::agent::chat_input::shown::fn; core/composer: Composer, Composer.about, Composer.at, Composer.chips, Composer.cursor, Composer.dating, Composer.empty, Composer.has_context, Composer.history_entry, Composer.in_code, Composer.is_blank, Composer.rows, Composer.selected, Composer.selection, Composer.sends_image, Composer.shown, Composer.slash, Composer.text, Composer.tools, Composer.view, EditMsg, EditOut, Msg, Out, Slash.commands, Slash.hits, Slash.open, Slash.sel, Tools.cursor, Tools.doc_selected, core::agent::chat_input::composer::at::fn, core::agent::chat_input::composer::composer_edit::fn, core::agent::chat_input::composer::window::fn; core/shared: At, At.instant, Attachment, Chip, Chip.attach, ChipHead, Command, Command.description, Command.name, InputDraft, InputView, Picks, SavedChip, Ticket, core::shared::fn |
| `core::docs::editor` | 0.12 | 2 | 16 | core/editor: Annotated, Change, Comments, Mode, PlainMsg, Say; core/shared: AfterWrite; text: DateFormat, DateKey, Kept, Loglet, Shared |
| `core::docs::editor::read` | 0.12 | 1 | 8 | core/editor: Geometry, Geometry.note, Geometry.text, Out, PlainMsg, Reader, Reader.anchor_changed, Reader.cursor, Reader.forget_place, Reader.off_notes, TextPlace, Texts, Writer |
| `core::screen::pointer` | 0.12 | 2 | 16 | core/pointer: Cmd, Context, Context.note, Context.transcript, Msg, Out; core/shared: Focus; keys: KeyModifiers; text: Region, Selection, Selection.region |
| `lsp::symbols` | 0.12 | 1 | 8 | core/shared: Access, CallItem, Encoding, Occurrence, Place, Symbol, core::shared::lsp::position::fn |
| `runtime::docs::find` | 0.12 | 1 | 8 | atomic: atomic::in_place::fn; core/shared: Ask, Hit; runtime: Compiled, runtime::docs::find::read::fn; text: CodeKinds, CodeKinds.is_code |
| `runtime::media::music::synth::drums` | 0.12 | 2 | 16 | runtime: Bands.band, Bands.high, Env, Env.active, Env.busy, Env.hit, Env.tick, Osc, Osc.set, Osc.step, Rng, Svf, Svf.clear, Svf.tick, Voice, runtime::media::music::synth::dsp::fn |
| `runtime::platform::sources` | 0.12 | 5 | 40 | core/agent: Sub; core/background: Msg; core/board_link: BoardWatch, BoardWatch.clone, Msg; core/library: News; core/root: Msg, Sub; core/shared: Look, Look.clone, Scan, Scan.clone, Scanned, Seen; core/status: Msg; core/syntax_ask: Msg; core/tree: News; runtime: Backend, FolderWatch, Sink, Sink.clone, Sinks, Sinks.tree, runtime::machine::syntax_watch::fn, runtime::platform::disk_look::fn, runtime::platform::folder_watch::fn, runtime::platform::sources_polled::fn, runtime::platform::tree_git::fn, runtime::platform::tree_watch::fn |
| `runtime::screen::copy_worker` | 0.12 | 1 | 8 | core/copies: Cmd, Msg; core/root: Cmd; runtime: Sink, Sink.clone, runtime::platform::perform::fn |
| `setup::config::consent_save` | 0.12 | 1 | 8 | setup: Record, Record.fields, setup::config::agent_env::fn, setup::config::change::fn, setup::config::read::fn, setup::config::trust::fn, setup::config::trust_save::fn, setup::config::write::fn |
| `setup::sync::meet` | 0.12 | 1 | 8 | setup: Change, Change.new, Change.new_mode, Change.path, Landed, State, setup::sync::git::fn, setup::sync::land::fn, setup::sync::stage::fn |
| `setup::sync::stage` | 0.12 | 2 | 16 | atomic: atomic::fn, atomic::lock::fn; setup: Change, Change.new, Change.new_mode, Change.path, Landed, State, setup::sync::conflict::fn, setup::sync::git::fn, setup::sync::killed::fn, setup::sync::land::fn, setup::sync::meet::fn, setup::sync::mirror::fn, setup::sync::pull::fn |
| `tea_demo::core::conflict_dialog::view` | 0.12 | 1 | 8 | tea_demo: Areas, Areas.error, Areas.frame, Areas.keep, Areas.take, Areas.text, Areas.veil, Choice, ConflictDialog, ConflictDialog.disk, ConflictDialog.phase, Disk, Msg, Phase, Ui, Ui.buffer |
| `telemetry` | 0.12 | 1 | 8 | core/shared: Event, Event.wait, Trigger; setup: setup::config::paths::fn; telemetry: Roll, Writer, telemetry::log::fn |
| `text::markdown::split` | 0.12 | 2 | 16 | text: Cuts, DocAt, Fence, Finder, Finder.find, Mark, Rendered, Rendered.code, Rendered.lines, Rendered.rows, Rendered.starts, Rendered.words, Row, text::markdown::blocks::fn, text::markdown::code::fn, text::markdown::logicals::fn, text::markdown::table_find::fn |
| `core::docs::work::msg` | 0.13 | 2 | 15 | core/shared: AtBase, Rev, Ticket; core/work: Base, Diffed, Visit, Visit.edited, Visit.interactions, Visit.path; text: DeltaText, DiffAsk |
| `setup::config::stack` | 0.13 | 2 | 15 | setup: Layered, Layered.env, Layered.off, Layered.problems, Off, Origin, Parts.bad, Parts.good, Parts.problems, Parts.torn_profiles, Problem, Problem.error, Raw, Raw.all, Raw.at, Raw.torn, setup::config::parts::fn |
| `text::markdown` | 0.14 | 3 | 22 | core/shared: Theme, core::shared::ink::fn; text: Hue, Ink, Kind, Logical, Logical.mark, Logical.text, Logical.verbatim, Parse, Row, Tone, text::editor::fn, text::ink::fn, text::markdown::blocks::fn, text::markdown::inline::fn, text::markdown::renderer::fn, text::markdown::split::fn, text::markdown::wrap::fn |
| `core::agent::transcript::ask` | 0.14 | 1 | 7 | core/shared: Ask, Ask.at, Ask.cursor, Ask.done, Ask.in_turn, Ask.picks, Ask.questions, Ask.request, Item, Items.change, Items.last_question; core/transcript: Out, Thread, Thread.items, Threads |
| `core::docs::editor::view_window` | 0.14 | 1 | 7 | core/shared: Rows.first, Rows.lines, Rows.text, RowsOf, RowsOf.head, RowsOf.height, RowsOf.kept, RowsOf.scroll, Theme, core::shared::read_rows::fn; text: Kept, Kept.blocks_in, Kept.totals, Kept.view, text::counts::fn |
| `runtime::docs::range_scan` | 0.14 | 2 | 14 | core/large: Failure, Scan, Scan.index, Scan.stamp, Scan.sums, Stamp, Stamp.len; runtime: Sum, Sum.end, runtime::docs::range_read::fn, runtime::platform::abort::fn; text: LineIndex, LineIndex.block, LineIndex.bytes, LineIndex.push, LineIndex.shrink_to_fit |
| `setup::fonts::install` | 0.14 | 1 | 7 | setup: Font, Font.name, Font.parts, Net, Origin, Part, Part.file, Part.origin, Part.sha256, Zip, setup::fonts::fn |
| `text::markdown::table_grid` | 0.14 | 1 | 7 | text: Cell, Model, Part, Source, text::markdown::blocks::fn, text::markdown::table_find::fn |
| `tea_demo::runtime::run_loop` | 0.15 | 4 | 27 | tea_demo: Cmd, Cycle, Disk, Event, Executor, Executor.board, Executor.is_writing, Executor.save, Executor.status, Executor.store, HitMap, HitMap.click, Input, Model, Msg, Saver, Saver.done, Saver.hurry, Saver.is_idle, Saver.note, Saver.start, Saver.wake, Screen, Sources, Sources.sync, Telemetry, Ui.buffer, Ui.hits, Watch, tea_demo::core::app::fn, tea_demo::core::app::save::fn, tea_demo::core::app::view::fn |
| `core::app::cmd` | 0.15 | 6 | 40 | core/agent: Cmd; core/base_pick: Cmd; core/chat_input: Cmd; core/codenav: Cmd; core/codex_trust: Cmd; core/copies: Cmd; core/docs: Cmd, Cmd.backup_in_order, Cmd.large_in_order, Cmd.library_in_order, Cmd.structure_read, Cmd.task; core/link_open: Cmd; core/look: Cmd, SafeCmd; core/media: Cmd, SafeCmd; core/pointer: Cmd; core/rekey: Cmd; core/root: App, App.state, Cmd, Commands, Task; core/shared: Event, FileOp, Other, OwnText, Setting, Source, Sources, State.text, StepOutput, Ticket; core/syntax_ask: Cmd; core/tips: Cmd; text: Highlight |
| `tea_demo::runtime` | 0.15 | 2 | 13 | tea_demo: Config, FolderWatch, Msg, SafeFile, Services, Telemetry, Writer, tea_demo::core::app::fn, tea_demo::runtime::input::fn, tea_demo::runtime::keys::fn, tea_demo::runtime::run_loop::fn |
| `setup::config::layers` | 0.16 | 4 | 25 | atomic: atomic::lock::fn; core/shared: Sources, Sources.profile, Sources.repo; setup: Origin, Problem, Problem.line, Raw.all, Raw.torn, Use, UserConfig, UserConfig.profiles, setup::config::change::fn, setup::config::move_old::fn, setup::config::parts::fn, setup::config::read::fn, setup::config::repo_file::fn, setup::config::settings_read::fn, setup::config::stack::fn |
| `agent::tool_events` | 0.17 | 1 | 6 | agent: agent::acp::fn; core/shared: Event, ToolInfo, ToolState |
| `core::agent::transcript::thread` | 0.17 | 1 | 6 | core/shared: Ask, Ask.as_ref, Item, Items, Items.change_last, Items.last_question, Items.push, Outgoing; core/transcript: Laid, Laid.fit, Laid.follow, Laid.settle |
| `core::app::shown` | 0.17 | 4 | 24 | core/editor: core::docs::editor::geometry::map::fn; core/root: Rows; core/shared: At, Item, Items; core/transcript: ItemInks, ItemInks.rows, Laid, RowPlace, core::agent::transcript::lay::after::fn, core::agent::transcript::lay::fn, core::agent::transcript::lay::steps::fn; keys: Keymap, Pane; text: Ask, Decor, Rendered.code, Rendered.lines, Rendered.rows, Row, text::markdown::fn |
| `core::ui::tree_rows` | 0.17 | 1 | 6 | core/root: Frame, Frame.tree_moves, Frame.tree_rows; core/shared: Kind, Row, Row.depth, Row.kind, Row.name, Row.rel, Row.section, Theme, Theme.acc, Theme.acc2, Theme.dim, Theme.ext, Theme.fg, Theme.sel, core::shared::theme::fn |
| `runtime::agent::board_worker` | 0.17 | 1 | 6 | core/board_link: Cmd, Msg; runtime: Cursor, Sink |
| `setup::doctor::codex_hooks` | 0.17 | 1 | 6 | setup: Answers, Out, setup::codex_trust::fn, setup::doctor::fn; text: text::answers::fn |
| `text::markdown::inline` | 0.17 | 1 | 6 | text: Hue, Ink, Tone, text::ink::fn, text::markdown::fn |
| `core::docs::large::draft` | 0.18 | 2 | 11 | core/large: Scan, Scan.index, Scan.stamp, Scan.sums, Stamp, Stamp.len; core/shared: Waiting; text: Edits, Edits.memory, LineIndex.block, LineIndex.lines |
| `core::screen::rekey::msg` | 0.18 | 2 | 11 | core/rekey: FloatButton, KeyTarget; core/shared: Api; keys: KeyEvent, KeySeq, Keymap |
| `core::shared::read_rows` | 0.18 | 2 | 11 | core/shared: Theme, core::shared::ink::fn; text: BlockState, BlockView, BlockView.above, BlockView.code, BlockView.line, BlockView.row, BlockView.rows, BlockView.src, BlockView.starts, BlockView.state, BlockView.text, Decor, Decor.is_empty, Kept, Kept.blocks_in, Kept.totals, Kept.view, Lit |
| `lsp::conn` | 0.18 | 4 | 22 | core/shared: Answer, Cmd, Encoding, Event, Kind, core::shared::lsp::position::fn; lsp: Disk, Disk.answer, Disk.request, Incoming, Legend, Queue, Queue.close, Queue.push, Queue.remove, Raw, What, Works, Works.apply, lsp::answers::fn, lsp::messages::fn, lsp::symbols::fn, lsp::tokens::fn, lsp::wire::fn |
| `runtime::agent::agent_gate` | 0.18 | 2 | 11 | core/agent: Cmd; core/link: Cmd; core/root: Cmd; core/shared: Cmd; runtime: Writer |
| `tea_demo::core::app::save` | 0.18 | 2 | 11 | tea_demo: Board.snapshot, FileText, Hash, Model, Model.board, Model.store, Msg, Snapshot, Snapshot.text, Store.pending |
| `core::ui::status_keys` | 0.19 | 3 | 16 | core/agent: Agent.input_selected; core/root: App, App.keys, Frame, Frame.over_limit, Frame.word_count, Overlay, Overlays.has, core::app::info::fn, core::app::query::fn, core::app::side_info::fn, core::ui::status_seq::fn; core/shared: Names.fill, Theme, Theme.acc, Theme.acc2; keys: Keymap.first, Keymap.key, Pane |
| `core::docs::editor::view_write_window` | 0.19 | 4 | 21 | text: BlockState, BlockView, BlockView.line, BlockView.line_rows, BlockView.lines, BlockView.row, BlockView.rows, BlockView.starts, BlockView.state, Decor, Decor.is_empty, Hue, Ink, Kept, Kept.block_of_line, Kept.blocks_in, Kept.is_code, Kept.totals, Kept.view, Lit, Live, Live.block, Live.cursor, Live.gain, Live.line, Live.row, Live.rows, Live.words, Live.words_before, Rendered.code, Rendered.lines, Rendered.rows, Rendered.starts, Rendered.words, Row, Row.text, text::ink::fn |
| `keys` | 0.19 | 4 | 21 | keys: Action, Action.name, Action.pane, Input, Key, Key.code, Key.ctrl, Key.shift, KeyCode, KeyEvent, KeyEvent.code, KeyEvent.modifiers, KeyModifiers, KeyModifiers.intersects, KeySeq, KeySeq.first, Pane, Pane.name, PaneAct, keys::act::resolve::fn, keys::actions::fn, keys::seq::fn |
| `agent::questions` | 0.20 | 1 | 5 | agent: Shared, Shared.next, Shared.replies; core/shared: Event, Pick, Question |
| `core::app::leaving_group` | 0.20 | 4 | 20 | core/agent_log: AgentLog, Cmd, Msg, Out; core/background: Background, Background.count, Background.height, Background.pgids, Cmd, Msg, Out; core/root: Decided, Ending, Ending.view, Msg, Out, Shown.ends |
| `core::codenav::outs` | 0.20 | 1 | 5 | core/lsp: LspCmd, Wanted; core/shared: Answer, Kind |
| `core::docs::base_pick::window` | 0.20 | 1 | 5 | core/base_pick: Cmd, Label, Label.dir, Label.root, Out; text: Field, Field.set, Field.text |
| `core::docs::find::cmd` | 0.20 | 1 | 5 | core/shared: Ask, DirAsk, Sources, Ticket |
| `core::docs::tree::view` | 0.20 | 1 | 5 | core/shared: Row, Scan, View; text: Field |
| `core::docs::work` | 0.20 | 4 | 20 | core/shared: AtBase, BaseSaid, Latest, Latest.cancel, Latest.resolve, Latest.start, Latest.value, Ticket; core/work: Base, Base.commit, Base.next, Cmd, Msg, News, Out, View, core::docs::work::label::fn, core::docs::work::msg::fn; text: DiffAsk.key, Rendered.lines, Row, text::markdown::fn |
| `core::docs::writes::msg` | 0.20 | 2 | 10 | core/shared: AfterWrite, BaseHash; core/writes: Base; text: Shared |
| `core::shared::tree` | 0.20 | 5 | 25 | core/shared: Change, Change.kind, Change.rel, ChangeKind, Changes, Changes.bases, Changes.error, Changes.fresh, Changes.kinds, Changes.known, Changes.own, Changes.shown, Entry, Entry.paths, Inputs, Inputs.owned, Listing, Listing.bare, Listing.dirs, Listing.dirs_mut, Listing.files, Listing.files_mut, Listing.full, Listing.lower, Listing.made, Listing.make, Listing.rev, Listing.set, Listing.set_made, Made, Need, Node, Opened, Opened.clear, Opened.contains, Opened.extend, Opened.insert, Opened.remove, Opened.rev, Scan, Scan.root, Scan.want, Scanned, Scanned.against, Scanned.changes, Scanned.dirs, Scanned.files, Scanned.made, Scanned.named_files, Scanned.notes_files, Scanned.scan, Structure, Want, core::shared::structure::fn, core::shared::tree::changes::fn, core::shared::tree::fold::fn, core::shared::tree::sections::fn; text: Field, text::git_ref::fn |
| `keys::key` | 0.20 | 1 | 5 | keys: KeyCode, KeyEvent, KeyEvent.code, KeyEvent.modifiers, KeyModifiers, KeyModifiers.contains |
| `keys::seq` | 0.20 | 1 | 5 | keys: Key, Key.alt, Key.code, Key.ctrl, KeyCode, Pane |
| `runtime::codenav::lsp_client` | 0.20 | 1 | 5 | core/shared: Cmd, Event; lsp: Start, lsp::session::fn |
| `runtime::machine::uncovered` | 0.20 | 1 | 5 | docs: docs::disk::fn, docs::tree::fn; repo: repo::fn; text: text::highlight::fn |
| `runtime::platform::writer` | 0.20 | 4 | 20 | core/conflicts: Cmd.path; core/docs: Cmd, News; core/root: Cmd, Msg; core/writes: Cmd, News; runtime: Sink, Sink.send |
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
| `text::decor::text` | 0.20 | 1 | 5 | text: Mark, text::decor::fn, text::memo::fn |
| `text::markdown::kept::view` | 0.20 | 1 | 5 | text: Annotation, Mark, Parse, Row |
| `runtime::platform::terminal::frame` | 0.21 | 6 | 29 | core/root: App, Msg, Target, core::app::fit::fn, core::app::query::fn; runtime: Bytes, Executor, Hold, Mouse, Restore, Writer, Writer.bytes, Writer.finish_within, Writer.show, Written, Written.number, Written.shows, Written.took, runtime::platform::budget::fn, runtime::platform::clock::fn, runtime::platform::digest::fn, runtime::platform::terminal::fn, runtime::platform::terminal::modes::fn |
| `core::app::target` | 0.21 | 3 | 14 | core/codex_trust: Answer; core/rekey: FloatButton, KeyTarget; core/root: Overlay; core/shared: Focus, View; core/watch_limit: Answer; keys: KeyModifiers, MouseEventKind; text: Region |
| `core::agent::link` | 0.22 | 5 | 23 | core/link: Cmd, Find, News, Question, View; core/shared: Api, Attachment, Cmd, Kind |
| `core::agent::chat_input::composer::window` | 0.22 | 2 | 9 | core/composer: ChipMove, Composer, Msg; core/shared: At, At.instant, Opened, Ticket |
| `core::docs::library::peek` | 0.22 | 2 | 9 | core/shared: Latest, Latest.cancel, Latest.edit, Latest.resolve, Latest.start, Latest.value, Note, Other, Ticket |
| `core::docs::moves` | 0.22 | 2 | 9 | core/docs: Docs, Out; core/library: Out; core/shared: At; core/writes: Msg; text: Shared |
| `core::shared` | 0.22 | 2 | 9 | core/shared: Attachment, Command, Pick, Question, ToolInfo, ToolState |
| `runtime::platform::syntax_load` | 0.22 | 2 | 9 | runtime: runtime::machine::syntax_watch::fn; setup: setup::config::paths::fn; text: Config, Engine, Engine.into_report, Syntaxes, Syntaxes.install, text::syntaxes::fn |
| `setup::config::write` | 0.22 | 2 | 9 | setup: Block, Block.name, UserConfig, setup::config::read::fn, setup::config::scan::fn, setup::config::sizes::fn |
| `core::ui::chat_plan` | 0.23 | 3 | 13 | core/agent: Agent.input_rows, Agent.pane_slot, Agent.pick_rows, Agent.view; core/root: App, ChatView.transcript, Transcript.on, core::app::query::fn, core::app::side_info::fn, core::ui::background::fn, core::ui::chat_buttons::fn, core::ui::side_tabs::fn; core/shared: Focus |
| `setup::config::trust` | 0.24 | 4 | 17 | core/shared: AgentEnv, AgentEnv.off, AgentEnv.problems, RepoFile, Sources, Sources.repo; setup: Layered, Layered.cfg, Layered.problems, Layered.repo, Origin, Use, UserConfig, UserConfig.repo_consents, UserConfig.trusted_dirs, setup::config::agent_env::fn, setup::config::consent_ask::fn, setup::config::envrc::fn, setup::config::layers::fn, setup::config::repo_file::fn, setup::config::trust_ask::fn |
| `text::decor` | 0.24 | 5 | 21 | text: Carry, Chunks, Chunks.hashes, Chunks.lines, Diff, Highlight, Kept, Kind, Lru, Lru.contains, Lru.get, Lru.is_empty, Lru.put, Lru.touch, Mark, Runner, text::decor::comments::fn, text::decor::delta::fn, text::decor::last::fn, text::decor::text::fn, text::memo::fn |
| `core::agent::jobs` | 0.24 | 6 | 25 | core/jobs: RecapJob, RecapJob.auto, RecapJob.buf, RecapJob.failed, RecapJob.hash, RecapJob.meta, RecapJob.name, RecapJob.rel, RecapJob.review, RecapJob.text, RecapJob.title; core/meta: Meta, Metadata, Msg, Out; core/recaps: Cmd, Msg, News, Out, Recaps, Recaps.auto_at, Recaps.reads; core/reviews: Msg, Out, Reviews; core/shared: At, At.instant, RecapInput, TitleJob |
| `core::codenav::nav` | 0.24 | 6 | 25 | core/comments: Comments, Msg, Out; core/hover: Hover, Hover.due_at, Hover.shown, Msg, Out; core/occ: Msg, Occ, Occ.due_at, Occ.marks, Out; core/shared: CallItem, Kind, Mark, Shown, Spot |
| `core::docs::tree` | 0.24 | 6 | 25 | core/shared: ChangeKind, Kind, Row, Scan, Scanned, StructureNow, StructureNow.structure, Tree, Tree.base_name, Tree.base_of, Tree.can_show, Tree.change, Tree.changes, Tree.changes_dir, Tree.collapse_all, Tree.deleted, Tree.error, Tree.expand_all, Tree.files, Tree.filter_label, Tree.find, Tree.find_regex, Tree.hint_until, Tree.main_checkout, Tree.moved_here, Tree.next_view, Tree.notes, Tree.notes_view, Tree.own_moves, Tree.project_head, Tree.reveal, Tree.root, Tree.rows, Tree.said_of_selected, Tree.scan, Tree.scan_in, Tree.scanned, Tree.scanning, Tree.scroll, Tree.sel, Tree.set_base, Tree.set_own_moves, Tree.settle, Tree.shown_base, Tree.stale, Tree.structure, Tree.toggle, Tree.view, Tree.views, Tree.walking, Tree.watched, Tree.worktree, View, View.is_worktree, View.name; core/tree: Change, Msg, Out, View, core::docs::tree::scan::fn; keys: KeyCode, KeyEvent, KeyEvent.code; text: Field, Typed |
| `tea_demo::core::app` | 0.24 | 6 | 25 | tea_demo: Board, Cmd, ConflictDialog, Keymap, Msg, Msg.kind, StatusBar, Store, Store.subscriptions, Sub, tea_demo::core::app::keys::fn, tea_demo::core::app::links::fn |
| `core::screen::rekey` | 0.24 | 7 | 29 | core/rekey: Cmd, KeysNow, KeysNow.file, KeysNow.keys, KeysNow.path, KeysNow.problems, Look, Look.acc2, Look.panel, Msg, Out, Shown, core::screen::rekey::hints::fn, core::screen::rekey::view::fn; core/shared: Api, Names; keys: Clash, Key, KeyCode, KeyEvent, KeyEvent.code, KeySeq, Keymap, Keymap.legacy, Pane, keys::free::fn |
| `agent::api` | 0.25 | 1 | 4 | agent: agent::api::cli::fn; core/shared: Api, Api.env, Api.path, Kind |
| `board::watch` | 0.25 | 2 | 8 | board: Journal, Journal.alive, Journal.claim, Journal.now, Journal.state; core/shared: How, Kind, Msg, State, State.channels_of, State.claimed, State.live_posts, State.msgs; text: text::session_ids::fn |
| `core::agent::board_link::msg` | 0.25 | 1 | 4 | core/board_link: Cmd; core/shared: Line, Msg |
| `core::agent::terms_io::input` | 0.25 | 1 | 4 | core/shared: Output, Output.command, Output.done, Output.dropped, Output.exit, Output.text; keys: KeyModifiers, MouseEventKind |
| `core::agent::transcript::frozen` | 0.25 | 1 | 4 | core/shared: Items, Items.clone; core/transcript: Laid, Laid.clone, Laid.next_cycle, Laid.settle, Thread, Thread.items |
| `core::app::chat_view::settle` | 0.25 | 1 | 4 | core/root: Out, Places; core/transcript: RowPlace |
| `core::docs::field` | 0.25 | 1 | 4 | core/find: Msg; core/library: Msg; keys: KeyEvent |
| `core::screen::pointer::msg` | 0.25 | 2 | 8 | core/shared: Focus; keys: KeyModifiers; text: Selection |
| `core::shared::session::facts` | 0.25 | 1 | 4 | core/shared: Message, Output, State |
| `lsp::tokens` | 0.25 | 1 | 4 | core/shared: Encoding, Token, Token.kind, Token.modifiers, core::shared::lsp::position::fn |
| `runtime::platform::terminal::panic` | 0.25 | 2 | 8 | atomic: atomic::fn; runtime: Crash, Crash.message, Crash.report, Shared, runtime::platform::terminal::modes::fn |
| `runtime::platform::tree_git_submodule` | 0.25 | 1 | 4 | core/shared: Change; runtime: runtime::platform::tree_git::fn; setup: setup::sync::git::fn |
| `runtime::platform::write_locked` | 0.25 | 1 | 4 | atomic: Locked, Step, atomic::lock::fn |
| `setup::config::trust_save` | 0.25 | 2 | 8 | setup: Trust, setup::config::change::fn, setup::config::fn, setup::config::read::fn, setup::config::trust_place::fn, setup::config::write::fn |
| `setup::sync::syncer` | 0.25 | 3 | 12 | atomic: atomic::lock::fn; setup: State, State.label, SyncLock, setup::sync::conflict::fn, setup::sync::git::fn, setup::sync::lock::fn, setup::sync::stage::fn |
| `text::decor::delta` | 0.25 | 1 | 4 | text: Ink, Row, Row.inks, Row.text |
| `text::markdown::blocks` | 0.25 | 1 | 4 | text: Finder, Mark |
| `core::docs::editor::geometry` | 0.26 | 5 | 19 | core/editor: Column, Comments, Comments.lines, Comments.rows, Comments.version, Moved, core::docs::editor::geometry::make::fn; text: Annotation, Editor, Editor.lines, Editor.touched_since, Kept, Kept.anchor_rows, Kept.annotate, Kept.comment, Kept.live, Kept.remade, Kept.renders, Kept.reserve, Live, Mark, Remade.number, text::code::fn, text::memo::fn |
| `board::journal` | 0.27 | 4 | 15 | atomic: atomic::fn; board: Beat, Beat.pid, board::fn; core/shared: Event, How, Line, State, core::shared::board::compact::fn, core::shared::board::fn; text: text::session_ids::fn |
| `runtime::media::music::synth::band` | 0.27 | 4 | 15 | runtime: Bass, Chime, Hit, Kick, Piano, Pool, Pool.clear, Pool.play, Pool.tick, Rng, Room, Room.clear, Room.tick, Vinyl, Vinyl.clear, Vinyl.tick, runtime::media::music::synth::dsp::fn |
| `core::agent::transcript::laid` | 0.27 | 3 | 11 | core/shared: Items; core/transcript: ItemInks, Memory, Memory.dropping, Memory.emptied, Memory.gone, Memory.held, Memory.live, Memory.recent, Memory.spare, Memory.tick, Use, Use.place, core::agent::transcript::laid::follow::fn, core::agent::transcript::laid::memory::fn, core::agent::transcript::lay::fn |
| `core::codenav::nav::hover` | 0.27 | 6 | 22 | core/shared: Here, Name, Shown; text: Row |
| `core::docs::base_pick` | 0.27 | 6 | 22 | core/base_pick: Answer, Cmd, Found, Stage, Window, Window.field; core/shared: Latest, Latest.resolve, Latest.start; keys: KeyCode, KeyEvent, KeyEvent.code; text: Field.key, Typed, text::git_ref::fn |
| `runtime::docs::find::worker` | 0.27 | 9 | 33 | core/shared: Ask, DirAsk, FindRules, Out, Sources; runtime: Kinds, Ordered, Pager, TextFiles, TextFiles.code, TextFiles.included, runtime::docs::find::fn, runtime::platform::syntax_load::fn; setup: Layered.cfg, UserConfig.find, setup::config::layers::fn; text: CodeKinds, CodeKinds.clone, text::find_member::fn |
| `runtime::platform::tree_watching` | 0.27 | 3 | 11 | core/status: Msg; core/watch_limit: Msg; runtime: Backend, Backend.limit, Backend.start, Heard, Refused, Watcher |
| `text::decor::fill` | 0.27 | 3 | 11 | text: Ask, Ask.every, Ask.lang, Ask.want, Carry, Decor, Kind, text::decor::fn, text::highlight::fn, text::memo::fn, text::syntaxes::fn |
| `core::agent::side_chats` | 0.28 | 5 | 18 | core/shared: Outgoing, Outgoing.question, core::shared::fn; core/side_chats: Cmd, Permission, Told, core::agent::side_chats::forks::fn, core::agent::side_chats::names::fn; text: text::session_ids::fn |
| `runtime::platform::lane` | 0.28 | 5 | 18 | core/agent: Cmd; core/chat_input: Cmd; core/docs: Cmd; core/library: Cmd; core/rekey: Cmd; core/root: Cmd, Own, SafeCmd; core/tree: Cmd; runtime: runtime::platform::writer::fn |
| `agent::fork` | 0.29 | 2 | 7 | agent: Shared, Shared.forks, Shared.keys, Shared.read_only, agent::sessions::fn; core/shared: Cmd, Event; mcp: mcp::fn |
| `atomic::lock` | 0.29 | 2 | 7 | atomic: Locked, atomic::fn, atomic::in_place::fn, atomic::stop::fn; setup: setup::config::paths::fn |
| `core::app::steps::model` | 0.29 | 2 | 7 | core/root: View; core/shared: Latest, Latest.cancel, Latest.edit, Latest.resolve, Latest.start, Latest.value, Ticket |
| `core::docs::find::list` | 0.29 | 4 | 14 | core/find: Find, Find.blank, Find.meta_of, Find.modes_of, Find.path_matches, Find.rules, Find.searched, Find.shown, Find.text_matches, FindItem, FindMode, Msg, core::docs::find::list::dir::fn; core/shared: FindRules.rank_by_path, FindRules.rank_by_text, Order, Snippet; text: text::find_member::fn |
| `core::docs::tabs::history` | 0.29 | 2 | 7 | core/shared: History, History.at, History.places, LastDoc, Visit, core::shared::renamed::fn |
| `tea_demo::runtime::disk` | 0.29 | 2 | 7 | tea_demo: FileText, Hash, Stored |
| `core::app::overlays` | 0.29 | 7 | 24 | core/agent: Agent.chip_window_open, Agent.view; core/base_pick: BasePick.window; core/codex_trust: CodexTrust.asking, CodexTrust.asking_recipe; core/conflicts: View.shows; core/docs: Docs.asks_external, Docs.conflicts_view, Docs.delta_open, Docs.float_open, Docs.library_view; core/library: View.confirm, View.prompt; core/look: Look.open; core/root: App, App.agent, App.base_pick, App.docs, App.focus, App.look, App.machine, App.overlays, App.state, App.syntaxes, App.tips, App.watch_limit, ChatView.shown, Facts.codex, core::app::side_info::fn; core/shared: Focus, State.tree; core/side: Side; core/syntax_ask: SyntaxAsk.asking; core/tips: Tips.open; core/watch_limit: WatchLimit.asking |
| `core::app::chat_view::frozen` | 0.30 | 3 | 10 | core/root: Shown; core/shared: At; core/transcript: Frozen, Frozen.items, Frozen.laid, Msg, Thread; text: Row |
| `setup::config::repo_file` | 0.30 | 3 | 10 | core/shared: RepoFile, RepoFile.allowed, RepoFile.home, RepoFile.root, RepoFile.user; setup: Problem, Problem.line, Raw, Raw.all, Raw.at, Raw.problems, Raw.torn, setup::config::agent_env::fn, setup::config::read::fn, setup::config::settings_read::fn, setup::config::trust::fn |
| `tea_demo::core::app::layout` | 0.30 | 3 | 10 | tea_demo: Areas, Areas.field, Model, Model.overlays, Model.size, Overlay, tea_demo::core::board::layout::fn, tea_demo::core::conflict_dialog::layout::fn, tea_demo::core::sizes::fn |
| `core::screen::key_seq` | 0.32 | 6 | 19 | keys: Key, KeyCode, KeyEvent, KeyEvent.code, Keymap, Pane |
| `agent::api::ask` | 0.33 | 2 | 6 | agent: Image, agent::api::cli::fn, agent::api::fn; core/shared: Api |
| `agent::conn` | 0.33 | 3 | 9 | agent: Can, Fork, Shared, Shared.clone, Shared.drop_waiting, Shared.forget, agent::fork::fn, agent::sessions::fn |
| `agent::settings` | 0.33 | 2 | 6 | agent: Shared, agent::model::fn; core/shared: Command, Event |
| `core::agent::chat_input::composer::composer_edit` | 0.33 | 2 | 6 | core/composer: Composer; core/shared: At, Sent; text: DateFormat |
| `core::app::held::model` | 0.33 | 3 | 9 | core/root: Msg; core/shared: At, At.since |
| `core::codenav::lsp::msgs` | 0.33 | 6 | 18 | core/lsp: Run, Want; core/shared: Answer, CallItem, Choice, Cmd, Event, Kind, Language, Listed |
| `core::codenav::nav::occ` | 0.33 | 4 | 12 | core/shared: Access, At, Mark, Occurrence, Occurrence.access, Occurrence.from, Occurrence.line, Occurrence.to |
| `core::docs::editor::geometry::column` | 0.33 | 1 | 3 | core/editor: Flags, Texts |
| `core::docs::library::prompt` | 0.33 | 1 | 3 | text: Field, Field.cursor, Field.replace_at, Field.text |
| `core::screen::help` | 0.33 | 1 | 3 | keys: Pane |
| `core::shared::base_hash` | 0.33 | 1 | 3 | text: Shared, Shared.as_bytes, Shared.len, text::note_hash::fn |
| `core::shared::disk` | 0.33 | 1 | 3 | core/shared: Rev, Structure |
| `core::shared::find_grep` | 0.33 | 2 | 6 | core/shared: FindRules; text: CodeKinds, PathQuery, text::find_member::fn |
| `core::shared::items` | 0.33 | 2 | 6 | core/shared: Facts, Index, Index.agents, Index.asked, Index.command_before, Index.fronted, Index.inserted, Index.mark, Index.marked, Index.moved, Index.open, Index.question, Index.set, Index.size, Index.stepping, Index.tool, Index.user, Item, core::shared::items::index::fn |
| `core::shared::lsp::client` | 0.33 | 3 | 9 | core/shared: CallItem, Encoding, Occurrence, Place, Progress, Symbol |
| `core::shared::nav` | 0.33 | 1 | 3 | core/shared: Focus; text: Row |
| `core::ui::thread_chips` | 0.33 | 1 | 3 | core/shared: core::shared::chip_text::fn, core::shared::fn |
| `core::ui::tree_head` | 0.33 | 2 | 6 | core/root: Frame, Frame.find_regex, Frame.tree_base, core::ui::find_query::fn; core/shared: Theme, Theme.acc, Theme.acc2, Theme.bg, Theme.dim, Theme.fg; text: text::markdown::themed::fn |
| `main::args` | 0.33 | 1 | 3 | setup: setup::config::paths::fn, setup::doctor::version::fn |
| `runtime::docs::find::read` | 0.33 | 4 | 12 | core/shared: Ask, Hit; runtime: runtime::docs::find::file::fn, runtime::docs::find::fn; text: text::find_member::fn |
| `text::markdown::wrap` | 0.33 | 2 | 6 | text: Ink, Row, Tone, text::ink::fn |
| `tea_demo::core::board::saved` | 0.35 | 6 | 17 | tea_demo: Hue, Seed, Seed.0, Tile, TileId, tea_demo::core::board::fn |
| `core::docs::tabs` | 0.36 | 9 | 25 | core/shared: LastDoc, LastDoc.path, Saved, Saved.active, Saved.clock, Saved.docs, Saved.history, Saved.used, Ticket, core::shared::renamed::fn; core/tabs: History, History.moved, History.rename, History.saved, History.step, Went; core/whose: Classes, Facts, Files, Msg |
| `core::docs::large::write` | 0.36 | 4 | 11 | core/large: Draft, Draft.clone, Draft.edits, Draft.edits_mut, Draft.is_over, Draft.memory, Scan, Told, Written; core/shared: Latest, Latest.resolve, Latest.start, Ticket; text: Edits.edited, Edits.lines, Edits.replace |
| `runtime::platform::abort` | 0.36 | 4 | 11 | core/root: Cmd, Msg, Task; core/shared: Ticket |
| `text::markdown::fence` | 0.36 | 4 | 11 | text: Carry, Kind, text::highlight::fn, text::markdown::code::fn, text::markdown::table_find::fn, text::memo::fn |
| `tea_demo::core::store` | 0.37 | 7 | 19 | tea_demo: FileText, FileText.hash, FileText.text, Hash, Latest, Latest.resolve, Latest.start, Latest.value, Stored, Stored.backup, Stored.file, Ticket, tea_demo::core::store::update::fn |
| `atomic::in_place` | 0.38 | 3 | 8 | atomic: atomic::fn, atomic::lock::fn, atomic::stop::fn |
| `core::docs::plain` | 0.38 | 3 | 8 | core/docs: EditorPlain, LibraryPlain; core/find: Msg; core/tree: Msg; core/work: Msg |
| `core::shared::agent` | 0.38 | 3 | 8 | core/shared: Attachment, Pick, Question, ToolInfo, ToolState |
| `runtime::media::music` | 0.38 | 3 | 8 | runtime: Synth, Teller, runtime::media::music::output::fn |
| `setup::sync::land` | 0.38 | 3 | 8 | atomic: Locked, atomic::fn, atomic::in_place::fn, atomic::lock::fn; setup: setup::sync::git::fn |
| `tea_demo::core::status_bar::view` | 0.38 | 3 | 8 | tea_demo: Msg, Notice, Seed, StatusBar, Ui, Ui.buffer |
| `text::field` | 0.38 | 3 | 8 | keys: KeyCode, KeyEvent, KeyEvent.code, KeyEvent.modifiers, KeyModifiers, KeyModifiers.intersects; text: Editor, Editor.anchor, Editor.col, Editor.commit, Editor.delete_selection, Editor.end, Editor.end_group, Editor.line_move, Editor.lines, Editor.redo, Editor.selected_text, Editor.selection, Editor.set_text, Editor.type_str, Editor.undo, Editor.want_x, text::editor::fn |
| `text::markdown::doc_comment::md` | 0.38 | 3 | 8 | text: Finder, Mark, text::markdown::blocks::fn, text::markdown::doc_comment::fn, text::markdown::fence::fn |
| `core::codenav::lsp` | 0.38 | 16 | 42 | core/lsp: Held, Looked.on, LspCmd, Msg, News, Other, Out, Seen, Seen.active, Seen.allowed, Seen.held, Seen.now, Seen.root, View, Why, core::codenav::lsp::life::fn, core::codenav::lsp::shows::fn, core::codenav::lsp::sync::fn; core/shared: Answer, Cmd, End, Event, Kind, Language, Latest, Latest.cancel, Latest.resolve, Latest.start, Latest.waiting, Limits, Progress, Progress.percent, Progress.title, Shows, core::shared::lsp::entry::fn, core::shared::lsp::shows::fn |
| `core::screen::look` | 0.38 | 10 | 26 | core/fonts: Cmd, FontTip, FontTip.view, Key, Msg, Out, SafeCmd, Shown.button, Shown.items, Shown.selected, Shown.tip; core/picker: Hit, Key, Msg, Out, Shown.list, Shown.theme, ThemePicker, ThemePicker.open, ThemePicker.view |
| `core::media` | 0.39 | 7 | 18 | core/attention: Attention, Attention.blinking, Attention.blinks, Attention.focused, Attention.fork_since, Attention.forks, Attention.forks_since, Attention.since, Attention.sound, Msg, Out, SafeCmd; core/music: Cmd, Msg, Music, Music.view, Out, Shown.lit |
| `core::ui::screen` | 0.39 | 9 | 23 | core/agent: Agent.full_screen, Agent.hold; core/docs: Docs.float_rect_in; core/editor: Pass; core/root: App, Layer, Overlay, core::app::query::fn, core::ui::float::fn, core::ui::layers::fn, core::ui::layout::fn; core/shared: Focus; core/side: Side |
| `runtime::docs::find::pages` | 0.40 | 10 | 25 | core/shared: Ask, Ask.text, FindRules, Hit; docs: docs::tree::fn; runtime: Compiled, TextFiles, TextFiles.code, runtime::docs::find::fn, runtime::docs::find::read::fn; text: PathQuery, text::find_member::fn |
| `session::messages` | 0.40 | 2 | 5 | core/shared: Message; session: Tail |
| `tea_demo::runtime::watch` | 0.40 | 2 | 5 | tea_demo: Msg |
| `text::markdown::change` | 0.40 | 2 | 5 | text: Fast, Mark |
| `text::select` | 0.40 | 2 | 5 | keys: KeyModifiers; text: Range, Range.cols, text::boxtable::fn |
| `text::syntaxes` | 0.40 | 4 | 10 | text: Carry, Config, Kind, text::highlight::fn, text::markdown::split::fn, text::syntax_refs::fn |
| `core::agent::link::cmd` | 0.43 | 3 | 7 | core/shared: Api, Cmd, Kind |
| `core::docs::logs` | 0.43 | 6 | 14 | text: DocLog, Loglet, Loglets, Shared, SharedLog |
| `core::agent::terms_io` | 0.44 | 8 | 18 | core/shared: Command, Message, News, Snap; core/terms_io: Mouse, Terminals, Terminals.pane, Terminals.view; keys: KeyEvent, KeyModifiers, MouseEventKind |
| `core::docs::find::view` | 0.44 | 4 | 9 | core/find: FindMode; core/shared: Note, Symbol; text: Field, Kept |
| `setup::config::read` | 0.44 | 8 | 18 | setup: Lists, Origin, Parts.config, Parts.problems, Path, UserConfig, setup::config::merge::fn, setup::config::parts::fn, setup::config::scan::fn, setup::config::sizes::fn |
| `text::highlight` | 0.44 | 4 | 9 | core/shared: Theme, Theme.acc, Theme.acc2, Theme.add, Theme.del, Theme.dim; text: Engine.generation, Engine.set, Syntaxes, text::syntaxes::fn |
| `text::ink` | 0.44 | 8 | 18 | core/shared: Theme, Theme.acc, Theme.acc2, Theme.add, Theme.bg, Theme.del, Theme.dim, Theme.fg, Theme.line, Theme.panel, Theme.sel, core::shared::ink::fn, core::shared::theme::fn; text: Kind, text::counts::fn, text::markdown::table::fn |
| `core::agent::side_chats::forks` | 0.45 | 5 | 11 | core/shared: Choice, DiffView; core/side_chats: Out, core::agent::side_chats::fn, core::agent::side_chats::names::fn |
| `core::docs::large` | 0.45 | 10 | 22 | core/large: Draft, Saved; core/shared: Part, Ticket, Waiting; text: LineIndex, Read |
| `docs::delta` | 0.45 | 5 | 11 | text: Hue, Ink, Row, Tone, text::ink::fn, text::markdown::wrap::fn |
| `session::watch` | 0.45 | 5 | 11 | core/shared: Message, Output, State |
| `bin::zendo-mock-agent::tasks` | 0.50 | 1 | 2 | bin: bin::zendo-mock-agent::files::fn |
| `core::agent::board_link::cmd` | 0.50 | 1 | 2 | core/shared: Event |
| `core::app::tab::model` | 0.50 | 2 | 4 | keys: Pane |
| `core::docs::conflicts::explain` | 0.50 | 1 | 2 | core/shared: Api |
| `core::docs::conflicts::text` | 0.50 | 2 | 4 | core/conflicts: Version, Waiting, Waiting.after_choice, Waiting.apart, Waiting.changed, Waiting.lost, Waiting.ours, Waiting.versions |
| `core::docs::conflicts::view` | 0.50 | 1 | 2 | core/conflicts: Row |
| `core::docs::find::symbols` | 0.50 | 2 | 4 | core/shared: Symbol |
| `core::shared::board::state_posts` | 0.50 | 2 | 4 | core/shared: Post, core::shared::board::fn |
| `core::shared::large_doc` | 0.50 | 2 | 4 | core/shared: BaseHash; text: Kind |
| `core::shared::lsp::entry` | 0.50 | 2 | 4 | core/shared: Listed, core::shared::lsp::choice::fn |
| `core::shared::saved_tabs` | 0.50 | 2 | 4 | core/shared: LastDoc |
| `core::shared::telemetry` | 0.50 | 1 | 2 | keys: Pane |
| `core::shared::wrap` | 0.50 | 1 | 2 | text: text::code::fn |
| `docs::search` | 0.50 | 3 | 6 | core/shared: Note; docs: docs::search_lines::fn; text: text::find_member::fn |
| `docs::structure::check` | 0.50 | 3 | 6 | core/shared: Structure, Structure.entries, core::shared::structure::fn |
| `lsp::group` | 0.50 | 2 | 4 | procs: procs::fn |
| `lsp::messages` | 0.50 | 1 | 2 | core/shared: Kind |
| `session::output` | 0.50 | 2 | 4 | core/shared: Output; session: session::echo::fn |
| `session::screen` | 0.50 | 1 | 2 | session: Recorder |
| `setup::config::settings_read` | 0.50 | 1 | 2 | atomic: atomic::lock::fn |
| `setup::doctor::version` | 0.50 | 1 | 2 | repo: repo::fn |
| `setup::sync` | 0.50 | 1 | 2 | atomic: atomic::fn |
| `setup::sync::lock` | 0.50 | 1 | 2 | setup: setup::config::paths::fn |
| `text::code_kinds` | 0.50 | 1 | 2 | text: text::syntaxes::fn |
| `text::loglet` | 0.50 | 3 | 6 | text: Op, Op.is_noop |
| `responsiveness` | 0.53 | 8 | 15 | core/shared: Event, Trigger; keys: Pane, keys::actions::fn |
| `core::agent::names` | 0.56 | 5 | 9 | core/shared: Item, Items, Told, Told.asked, Told.complete, Told.size |
| `core::docs::conflicts` | 0.56 | 23 | 41 | core/conflicts: Explain, Light, Light.clone, Lost, Row, View, Window.len, core::docs::conflicts::explain::fn, core::docs::conflicts::text::fn, core::docs::conflicts::view::fn; core/shared: Api, BaseHash, BaseHash.clone, Stamp |
| `text::softstop` | 0.57 | 4 | 7 | text: Table, Table.bottom, Table.lines, Table.top, text::boxtable::fn |
| `core::docs::base_pick::git` | 0.60 | 3 | 5 | core/shared: Ticket |
| `core::shared::items::index` | 0.60 | 3 | 5 | core/shared: Item |
| `core::shared::tree::scan` | 0.60 | 3 | 5 | core/shared: Change, Made |
| `runtime::media::music::synth::master` | 0.60 | 3 | 5 | runtime: Svf, runtime::media::music::synth::dsp::fn |
| `text::loglets` | 0.60 | 3 | 5 | text: Loglet, Shared |
| `core::agent::background` | 0.61 | 11 | 18 | core/background: core::agent::background::view::fn; core/shared: LogFailure, Proc, core::shared::procs::fn, core::shared::session::fn |
| `core::agent::titles` | 0.62 | 5 | 8 | core/shared: TitleJob, TitleJob.old, TitleJob.opened |
| `text::windows` | 0.64 | 9 | 14 | text: Found, Found.end, Found.kind, Found.start, Found.whole, Line, LineIndex, LineIndex.block, LineIndex.bytes, LineIndex.line_at_block, LineIndex.lines, LineIndex.newline_block, LineIndex.reach, Ring, Ring.cap, Ring.held, Ring.parts, Ring.push, Ring.ranges, Ring.slice, text::windows::look::fn |
| `core::agent::transcript::laid::memory` | 0.67 | 2 | 3 | core/transcript: Entry, Entry.rows |
| `core::docs::find::rank` | 0.67 | 2 | 3 | core/shared: Ask |
| `core::shared::row_span` | 0.67 | 2 | 3 | text: text::editor::fn |
| `keys::mouse` | 0.67 | 2 | 3 | keys: KeyModifiers |
| `lsp::detect` | 0.67 | 2 | 3 | core/shared: Language, Language.name |
| `session::echo` | 0.67 | 2 | 3 | session: session::output::fn |
| `setup::config::sizes` | 0.67 | 4 | 6 | setup: setup::config::scan::fn |
| `setup::fonts::recipe` | 0.67 | 6 | 9 | atomic: atomic::in_place::fn; setup: setup::config::change::fn, setup::config::paths::fn |
| `tea_demo::core::board::tile` | 0.67 | 6 | 9 | tea_demo: Rng, Rng.below, Seed, Seed.0 |
| `tea_demo::runtime::budget` | 0.67 | 2 | 3 | tea_demo: Telemetry |
| `text::codex_hooks` | 0.67 | 2 | 3 | text: text::hooks::fn |
| `text::markdown::kept::notes` | 0.67 | 2 | 3 | text: Row |
| `text::merge3::pairs` | 0.67 | 2 | 3 | text: Hunk |
| `runtime::platform::tree_walk` | 0.69 | 9 | 13 | atomic: atomic::in_place::fn; core/shared: Scan, Scan.root, Scan.want, Want; docs: docs::tree::fn |
| `core::agent::agent_log` | 0.71 | 5 | 7 | core/shared: LogFailure, LogFailure.words |
| `core::app::forks::pending` | 0.71 | 5 | 7 | core/root: Then; core/shared: Question |
| `core::agent::recaps` | 0.73 | 8 | 11 | core/shared: RecapInput |
| `core::docs::link_open` | 0.73 | 24 | 33 | core/shared: Latest, Latest.edit, Latest.resolve, Latest.start, Latest.value, Latest.waiting, Ticket; text: Found, Found.end, Found.start, Found.target, Target, text::link_ref::fn |
| `text::markdown::table_find` | 0.73 | 11 | 15 | text: text::markdown::blocks::fn, text::markdown::fence::fn, text::markdown::table_dash::fn, text::markdown::table_grid::fn |
| `core::shared::board::events` | 0.75 | 6 | 8 | core/shared: End; text: text::session_ids::fn |
| `core::shared::tree::listing` | 0.75 | 6 | 8 | core/shared: Kind, Row |
| `runtime::platform::folder_watch` | 0.75 | 9 | 12 | atomic: atomic::in_place::fn; runtime: Given, Given.clear, Given.clone, Given.note |
| `setup::fonts` | 0.75 | 3 | 4 | setup: setup::config::paths::fn |
| `text::memo` | 0.75 | 3 | 4 | text: text::counts::fn |
| `text::merge3` | 0.75 | 3 | 4 | text: Side |
| `text::windows::edits` | 0.75 | 6 | 8 | text: Line, Windows |
| `core::docs::tabs::whose` | 0.77 | 10 | 13 | core/shared: Latest, Latest.resolve, Latest.start, Latest.value, Latest.waiting, Ticket |
| `core::shared::state` | 0.78 | 7 | 9 | core/shared: History, Saved |
| `core::agent::reviews` | 0.80 | 4 | 5 | core/shared: At, At.instant, At.local |
| `keys::event` | 0.80 | 4 | 5 | keys: KeyModifiers, KeyModifiers.contains, KeyModifiers.insert |
| `runtime::platform::frames` | 0.80 | 16 | 20 | runtime: Hold, Shared |
| `tea_demo::runtime::frames` | 0.83 | 5 | 6 | tea_demo: Telemetry |
| `runtime::platform::tree_watcher` | 0.85 | 11 | 13 | runtime: Given, Given.forget, Given.note |
| `text::ot` | 0.88 | 7 | 8 | text: text::ot::scan::fn |
| `bin::zendo-mock-lsp::main` | 1.00 | 2 | 2 |  |
| `bin::zendo-mock-lsp::script` | 1.00 | 4 | 4 |  |
| `core::agent::chat_input::composer::tools` | 1.00 | 2 | 2 |  |
| `core::agent::hold` | 1.00 | 3 | 3 |  |
| `core::agent::images` | 1.00 | 3 | 3 |  |
| `core::agent::meta` | 1.00 | 6 | 6 |  |
| `core::app::chat_view::follow` | 1.00 | 1 | 1 |  |
| `core::app::ending` | 1.00 | 5 | 5 |  |
| `core::codenav::lsp::life` | 1.00 | 1 | 1 |  |
| `core::codenav::nav::comments` | 1.00 | 4 | 4 |  |
| `core::docs::library::worktree` | 1.00 | 1 | 1 |  |
| `core::machine::codex_trust` | 1.00 | 11 | 11 |  |
| `core::machine::syntax_ask` | 1.00 | 6 | 6 |  |
| `core::machine::version` | 1.00 | 4 | 4 |  |
| `core::machine::watch_limit` | 1.00 | 8 | 8 |  |
| `core::media::attention` | 1.00 | 4 | 4 |  |
| `core::media::music` | 1.00 | 3 | 3 |  |
| `core::screen::copies` | 1.00 | 5 | 5 |  |
| `core::screen::look::fonts` | 1.00 | 11 | 11 |  |
| `core::screen::look::picker` | 1.00 | 8 | 8 |  |
| `core::screen::side` | 1.00 | 7 | 7 |  |
| `core::screen::status` | 1.00 | 3 | 3 |  |
| `core::screen::tips` | 1.00 | 5 | 5 |  |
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
| `core::shared::theme` | 1.00 | 4 | 4 |  |
| `core::shared::tree::base` | 1.00 | 1 | 1 |  |
| `core::shared::tree::worktree` | 1.00 | 1 | 1 |  |
| `keys::modifiers` | 1.00 | 2 | 2 |  |
| `keys::pane` | 1.00 | 2 | 2 |  |
| `lsp::disk` | 1.00 | 2 | 2 |  |
| `lsp::programs` | 1.00 | 5 | 5 |  |
| `lsp::queue` | 1.00 | 5 | 5 |  |
| `lsp::wire` | 1.00 | 2 | 2 |  |
| `repo` | 1.00 | 1 | 1 |  |
| `runtime::media::music::synth::dsp` | 1.00 | 4 | 4 |  |
| `runtime::media::music::synth::room` | 1.00 | 7 | 7 |  |
| `runtime::platform::block_sum` | 1.00 | 1 | 1 |  |
| `runtime::platform::budget` | 1.00 | 3 | 3 |  |
| `runtime::platform::digest` | 1.00 | 2 | 2 |  |
| `runtime::platform::given_paths` | 1.00 | 1 | 1 |  |
| `runtime::platform::tty` | 1.00 | 7 | 7 |  |
| `setup::config::cut` | 1.00 | 1 | 1 |  |
| `setup::config::merge` | 1.00 | 2 | 2 |  |
| `setup::config::scan` | 1.00 | 6 | 6 |  |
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

- 3 groups, 316 pairs inside: `agent`, `docs`, `root`

One fewest cut (`graph_component_cycle_cut`); its pairs of nodes: 11.

| Pair of groups | Pairs |
| --- | ---: |
| `agent` → `root` | 6 |
| `docs` → `root` | 5 |

### Top modules of `src/`, without the pairs of `graph_core_to_io`

- 9 groups, 147 pairs inside: `agent`, `atomic`, `board`, `docs`, `mcp`, `runtime`, `session`, `setup`, `telemetry`
- 3 groups, 391 pairs inside: `core`, `responsiveness`, `text`

One fewest cut (`graph_top_cycle_cut`); its pairs of nodes: 23.

| Pair of groups | Pairs |
| --- | ---: |
| `atomic` → `setup` | 1 |
| `mcp` → `setup` | 1 |
| `responsiveness` → `core` | 4 |
| `setup` → `runtime` | 2 |
| `text` → `core` | 15 |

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
- `core::agent::chat_input::composer::Composer → keys::event::KeyEvent` (reads, uses), weight 12
- `core::agent::chat_input::composer::Composer → text::editor::Editor` (has, reads, uses), weight 12
- `core::agent::transcript::lay::fn → text::ink::Row` (reads, uses), weight 12
- `core::agent::transcript::lay::fn → text::markdown::Rendered` (reads), weight 12
- `core::agent::transcript::lay::ItemInks → text::decor::chat::Code` (has, reads), weight 12
- `core::agent::transcript::lay::after::fn → text::ink::Row` (reads, uses), weight 12
- `core::app::after::fn → keys::Keymap` (reads), weight 12
- `core::app::at_keys::fn → keys::Keymap` (reads), weight 12
- `core::app::base_pick::fn → keys::Keymap` (reads), weight 12
- `core::app::chat::fn → keys::Keymap` (reads), weight 12
- `core::app::chat_keys::fn → keys::Keymap` (reads), weight 12
- `core::app::chip_keys::fn → keys::event::KeyEvent` (reads, uses), weight 12
- `core::app::chip_keys::fn → keys::Keymap` (reads), weight 12
- `core::app::cli::fn → keys::Keymap` (reads), weight 12
- `core::app::code_nav::hover::fn → keys::event::KeyEvent` (reads, uses), weight 12
- `core::app::code_nav::hover::fn → keys::modifiers::KeyModifiers` (reads), weight 12
- `core::app::code_nav::hover::lay::fn → text::markdown::Rendered` (reads), weight 12
- `core::app::code_nav::fn → keys::event::KeyEvent` (reads, uses), weight 12
- `core::app::code_nav::fn → keys::Keymap` (reads), weight 12
- `core::app::code_nav::fn → keys::modifiers::KeyModifiers` (reads), weight 12
- `core::app::cli::codex_keys::fn → keys::event::KeyEvent` (reads, uses), weight 12
- `core::app::cli::codex_keys::fn → keys::Keymap` (reads), weight 12
- `core::app::conflict::fn → keys::event::KeyEvent` (reads, uses), weight 12
- `core::app::conflict::fn → keys::Keymap` (reads), weight 12
- `core::app::count::fn → responsiveness::Responsiveness` (reads), weight 12
- `core::app::date_keys::fn → keys::event::KeyEvent` (reads, uses), weight 12
- `core::app::date_keys::fn → keys::Keymap` (reads), weight 12
- `core::app::field_keys::fn → keys::Keymap` (reads), weight 12
- `core::app::files_apply::fn → keys::Keymap` (reads), weight 12
- `core::app::find::fn → keys::event::KeyEvent` (reads, uses), weight 12
- `core::app::find::fn → keys::Keymap` (reads), weight 12
- `core::app::float::fn → keys::Keymap` (reads), weight 12
- `core::app::hold::fn → keys::Keymap` (reads), weight 12
- `core::app::input::fn → keys::event::KeyEvent` (reads, uses), weight 12
- `core::app::input::fn → keys::Keymap` (reads), weight 12
- `core::app::input::fn → keys::modifiers::KeyModifiers` (reads, uses), weight 12
- `core::app::modes::fn → keys::event::KeyEvent` (reads, uses), weight 12
- `core::app::modes::fn → keys::Keymap` (reads), weight 12
- `core::app::input::overlay_keys::fn → keys::event::KeyEvent` (reads, uses), weight 12
- `core::app::input::overlay_keys::fn → keys::Keymap` (reads), weight 12
- `core::app::input::overlay_keys::fn → keys::modifiers::KeyModifiers` (reads, uses), weight 12
- `core::app::questions::fn → keys::Keymap` (reads), weight 12
- `core::app::selection::fn → text::select::Selection` (reads, uses), weight 12
- `core::app::selection::copy::fn → keys::Keymap` (reads), weight 12
- `core::app::shown::Shown → text::markdown::Rendered` (reads), weight 12
- `core::app::sound::fn → keys::event::KeyEvent` (reads, uses), weight 12
- `core::app::sound::fn → keys::Keymap` (reads), weight 12
- `core::app::spec::fn → keys::Keymap` (reads), weight 12
- `core::app::step::fn → keys::Keymap` (reads), weight 12
- `core::app::syntax_question::fn → keys::event::KeyEvent` (reads, uses), weight 12
- `core::app::syntax_question::fn → keys::Keymap` (reads), weight 12
- `core::app::terminal::fn → keys::Keymap` (reads), weight 12
- `core::app::tips::fn → keys::Keymap` (reads), weight 12
- `core::app::chat_view::transcript::Transcript → text::softstop::SoftStop` (has, reads), weight 12
- `core::app::tree::fn → keys::Keymap` (reads), weight 12
- `core::app::undo::fn → keys::event::KeyEvent` (reads, uses), weight 12
- `core::app::undo::fn → keys::Keymap` (reads), weight 12
- `core::app::version::fn → keys::event::KeyEvent` (reads, uses), weight 12
- `core::app::version::fn → keys::Keymap` (reads), weight 12
- `core::app::watch_limit::fn → keys::event::KeyEvent` (reads, uses), weight 12
- `core::app::watch_limit::fn → keys::Keymap` (reads), weight 12
- `core::app::work::review::fn → keys::Keymap` (reads), weight 12
- `core::app::worktree::fn → keys::Keymap` (reads), weight 12
- `core::app::write::fn → keys::Keymap` (reads), weight 12
- `core::docs::base_pick::window::Window → text::field::Field` (has, reads, uses), weight 12
- `core::docs::base_pick::BasePick → keys::event::KeyEvent` (reads, uses), weight 12
- `core::docs::base_pick::fn → text::field::Field` (reads), weight 12
- `core::docs::editor::edits::fn → text::editor::Editor` (reads, uses), weight 12
- `core::docs::editor::geometry::Document → text::editor::Editor` (reads, uses), weight 12
- `core::docs::editor::geometry::Document → text::markdown::kept::Kept` (has, reads, uses), weight 12
- `core::docs::editor::geometry::Document → text::markdown::kept::sums::Remade` (reads), weight 12
- `core::docs::editor::geometry::make::fn → text::markdown::kept::sums::Remade` (reads, uses), weight 12
- `core::docs::editor::reader::Reader → text::softstop::SoftStop` (has, reads), weight 12
- `core::docs::editor::step::fn → text::editor::Editor` (reads, uses), weight 12
- `core::docs::editor::view_window::fn → text::markdown::kept::Kept` (reads, uses), weight 12
- `core::docs::editor::view_write_window::fn → text::decor::Decor` (reads), weight 12
- `core::docs::editor::view_write_window::fn → text::ink::Row` (reads, uses), weight 12
- `core::docs::editor::view_write_window::fn → text::markdown::kept::Kept` (reads, uses), weight 12
- `core::docs::editor::view_write_window::fn → text::markdown::kept::live::Live` (reads, uses), weight 12
- `core::docs::editor::view_write_window::fn → text::markdown::kept::view::BlockView` (reads, uses), weight 12
- `core::docs::editor::view_write_window::fn → text::markdown::Rendered` (reads), weight 12
- `core::docs::editor::view_write_window::Part → text::markdown::kept::live::Live` (reads, uses), weight 12
- `core::docs::editor::view_write_window::Part → text::markdown::kept::view::BlockView` (reads, uses), weight 12
- `core::docs::editor::writer::Writer → text::editor::Editor` (reads, uses), weight 12
- `core::docs::find::Find → text::code_kinds::CodeKinds` (has, reads, uses), weight 12
- `core::docs::find::Find → text::field::Field` (has, reads, uses), weight 12
- `core::docs::large::answer::fn → text::windows::Read` (reads, uses), weight 12
- `core::docs::large::draft::Written → text::windows::index::LineIndex` (reads), weight 12
- `core::docs::large::draft::Draft → text::windows::edits::Edits` (has, reads, uses), weight 12
- `core::docs::large::draft::Draft → text::windows::index::LineIndex` (reads), weight 12
- `core::docs::large::owner::Large → text::windows::Shape` (has, reads, uses), weight 12
- `core::docs::large::owner::Large → text::windows::Read` (has, reads, uses), weight 12
- `core::docs::large::owner::Large → text::windows::Windows` (reads, uses), weight 12
- `core::docs::large::write::Writing → text::windows::edits::Edits` (reads), weight 12
- `core::docs::library::prompt::FilePrompt → text::field::Field` (has, reads, uses), weight 12
- `core::docs::library::Library → keys::event::KeyEvent` (reads, uses), weight 12
- `core::docs::library::Library → text::field::Field` (reads), weight 12
- `core::docs::link_open::LinkAsk → text::link_ref::Found` (has, reads, uses), weight 12
- `core::docs::tree::FileTree → keys::event::KeyEvent` (reads, uses), weight 12
- `core::docs::work::Work → text::decor::delta::DiffAsk` (reads), weight 12
- `core::docs::work::Work → text::markdown::Rendered` (reads), weight 12
- `core::screen::key_seq::fn → keys::event::KeyEvent` (reads, uses), weight 12
- `core::screen::pointer::Gesture → text::select::Selection` (has, reads, uses), weight 12
- `core::screen::rekey::hints::fn → keys::pane::Pane` (reads, uses), weight 12
- `core::screen::rekey::hints::fn → keys::seq::KeySeq` (reads, uses), weight 12
- `core::screen::rekey::view::fn → keys::pane::Pane` (reads), weight 12
- `core::screen::rekey::view::fn → keys::seq::KeySeq` (reads, uses), weight 12
- `core::screen::rekey::Rekey → keys::event::KeyEvent` (reads, uses), weight 12
- `core::screen::rekey::Rekey → keys::Keymap` (reads, uses), weight 12
- `core::shared::base_hash::BaseHash → text::shared::Shared` (has, reads, uses), weight 12
- `core::shared::note::Note → text::shared::Shared` (has, reads, uses), weight 12
- `core::shared::own_text::OwnText → text::loglets::Loglets` (has, reads), weight 12
- `core::shared::read_rows::fn → text::decor::Decor` (reads), weight 12
- `core::shared::read_rows::fn → text::markdown::kept::Kept` (reads), weight 12
- `core::shared::read_rows::fn → text::markdown::kept::view::BlockView` (reads, uses), weight 12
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
- `core::ui::overlay_keys::fn → keys::Keymap` (reads), weight 12
- `core::ui::paint::fn → keys::Keymap` (reads), weight 12
- `core::ui::read_hints::fn → keys::Keymap` (reads), weight 12
- `core::ui::rekey::fn → keys::Keymap` (reads), weight 12
- `core::ui::status_keys::fn → keys::Keymap` (reads), weight 12
- `core::ui::tree::fn → keys::Keymap` (reads), weight 12
- `core::ui::watch_limit::fn → keys::Keymap` (reads), weight 12
- `docs::structure::check::fn → core::shared::structure::Structure` (reads, uses), weight 12
- `docs::tree::fn → core::shared::tree::scan::Scan` (reads, uses), weight 12
- `lsp::detect::fn → core::shared::lsp::entry::Language` (reads, uses), weight 12
- `lsp::session::fn → core::shared::lsp::client::Limits` (reads), weight 12
- `lsp::tokens::fn → core::shared::lsp::values::Token` (reads, uses), weight 12
- `main::fn → core::app::app_config::Config` (reads, uses), weight 12
- `main::run::fn → core::shared::agent_env::AgentEnv` (reads, uses), weight 12
- `main::run::fn → setup::config::layers::Layered` (reads), weight 12
- `main::run::fn → setup::config::UserConfig` (reads, uses), weight 12
- `runtime::docs::find::fn → text::code_kinds::CodeKinds` (reads), weight 12
- `runtime::docs::find::worker::fn → setup::config::layers::Layered` (reads), weight 12
- `runtime::docs::find::worker::fn → setup::config::UserConfig` (reads), weight 12
- `runtime::docs::find::worker::State → text::code_kinds::CodeKinds` (reads, uses), weight 12
- `runtime::docs::large_save::fn → text::windows::edits::Edits` (reads), weight 12
- `runtime::docs::link_resolve::fn → docs::link_find::Bases` (reads, uses), weight 12
- `runtime::docs::perform_files::fn → text::shared::Shared` (reads), weight 12
- `runtime::docs::perform_view::fn → docs::delta::Delta` (reads), weight 12
- `runtime::docs::perform_view::fn → text::decor::delta::DiffAsk` (reads, uses), weight 12
- `runtime::docs::perform_view::fn → text::decor::delta::DeltaText` (reads), weight 12
- `runtime::docs::range_read::fn → text::windows::Read` (reads), weight 12
- `runtime::docs::range_scan::fn → text::windows::index::LineIndex` (reads, uses), weight 12
- `runtime::docs::range_scan::Going → text::windows::index::LineIndex` (has, reads), weight 12
- `runtime::machine::perform_settings::fn → keys::pane::Pane` (reads), weight 12
- `runtime::machine::perform_settings::fn → setup::config::layers::Layered` (reads), weight 12
- `runtime::machine::perform_settings::fn → setup::config::UserConfig` (reads, uses), weight 12
- `runtime::platform::driver::Driver → core::app::leaving_group::Leaving` (reads), weight 12
- `runtime::platform::driver::Driver → setup::config::layers::Layered` (reads), weight 12
- `runtime::platform::driver::Driver → setup::config::UserConfig` (reads), weight 12
- `runtime::platform::driver::Driver → telemetry::Telemetry` (reads, uses), weight 12
- `runtime::platform::exit_words::fn → core::docs::writes::view::View` (reads), weight 12
- `runtime::platform::exit_words::fn → core::docs::writes::Writes` (reads), weight 12
- `runtime::platform::services::Services → session::Sessions` (has, reads, uses), weight 12
- `runtime::platform::services::Services → telemetry::Telemetry` (has, reads), weight 12
- `runtime::platform::syntax_load::fn → text::syntaxes::Engine` (reads, uses), weight 12
- `runtime::platform::syntax_load::Loader → text::syntaxes::Syntaxes` (has, reads, uses), weight 12
- `runtime::screen::pointer::Mouse → keys::mouse::MouseEvent` (reads, uses), weight 12
- `runtime::screen::pointer::fn → text::select::Selection` (reads, uses), weight 12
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
- `setup::doctor::config_checks::fn → core::shared::agent_env::AgentEnv` (reads, uses), weight 12
- `setup::doctor::consolidate::fn → core::shared::notes_repo::NotesRepo` (reads, uses), weight 12
- `setup::doctor::fix::fn → core::shared::structure::Structure` (reads, uses), weight 12
- `setup::doctor::fix::fn → docs::structure::check::Report` (reads), weight 12
- `setup::doctor::fonts::fn → core::shared::agent_env::AgentEnv` (reads, uses), weight 12
- `setup::doctor::lsp::fn → core::shared::lsp::entry::Language` (reads, uses), weight 12
- `setup::doctor::lsp_place::Place → core::shared::agent_env::AgentEnv` (reads), weight 12
- `setup::doctor::fn → core::shared::agent_env::AgentEnv` (reads), weight 12
- `setup::doctor::notes::fn → core::shared::notes_repo::NotesRepo` (reads, uses), weight 12
- `setup::doctor::off::fn → core::shared::agent_env::AgentEnv` (reads, uses), weight 12
- `setup::doctor::project::fn → core::shared::agent_env::AgentEnv` (reads), weight 12
- `setup::doctor::setup::fn → core::shared::agent_env::AgentEnv` (reads, uses), weight 12
- `setup::doctor::setup::fn → core::shared::profile::Profile` (reads, uses), weight 12
- `telemetry::fn → core::shared::telemetry::Event` (reads, uses), weight 12
- `text::field::Field → keys::event::KeyEvent` (reads, uses), weight 12
- `text::field::Field → keys::modifiers::KeyModifiers` (reads, uses), weight 12
- `text::highlight::Kind → core::shared::theme::Theme` (reads, uses), weight 12
- `text::ink::Hue → core::shared::theme::Theme` (reads, uses), weight 12
- `text::terminal::fn → keys::event::KeyEvent` (reads, uses), weight 12
- `text::terminal::fn → keys::modifiers::KeyModifiers` (reads, uses), weight 12
- `text::terminal::fn → keys::mouse::MouseEvent` (reads, uses), weight 12
- `agent::acp::Shared → core::shared::agent::questions::Pick` (has, uses), weight 8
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
- `agent::fn → text::osc52::fn` (uses), weight 8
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
- `bin::zendo-mock-panic::main::fn → runtime::platform::frames::Writer` (uses), weight 8
- `bin::zendo-mock-panic::main::fn → runtime::platform::terminal::modes::fn` (uses), weight 8
- `bin::zendo-mock-panic::main::fn → runtime::platform::terminal::panic::Restore` (uses), weight 8
- `bin::zendo-mock-panic::main::fn → runtime::platform::tty::fn` (uses), weight 8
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
- `core::agent::chat_input::composer::Composer → keys::event::KeyCode` (uses), weight 8
- `core::agent::chat_input::composer::Composer → text::edit::fn` (uses), weight 8
- `core::agent::chat_input::composer::composer_edit::EditMsg → text::editor::date::DateFormat` (has), weight 8
- `core::agent::chat_input::composer::composer_msg::Msg → keys::event::KeyEvent` (has), weight 8
- `core::agent::chat_input::composer::composer_msg::Msg → text::editor::date::DateKey` (has), weight 8
- `core::agent::side_chats::names::fn → text::session_ids::fn` (uses), weight 8
- `core::agent::side_chats::Side → text::session_ids::fn` (uses), weight 8
- `core::agent::side_chats::SideChats → text::session_ids::fn` (uses), weight 8
- `core::agent::terms_io::input::Mouse → keys::modifiers::KeyModifiers` (has), weight 8
- `core::agent::terms_io::input::Mouse → keys::mouse::MouseEventKind` (has), weight 8
- `core::agent::terms_io::terminals::Terminals → keys::event::KeyEvent` (uses), weight 8
- `core::agent::terms_io::terminals::Terminals → keys::mouse::MouseEvent` (uses), weight 8
- `core::agent::terms_io::terminals::Terminals → keys::mouse::MouseEventKind` (uses), weight 8
- `core::agent::terms_io::terminals::Terminals → text::terminal::fn` (uses), weight 8
- `core::agent::terms_io::Msg → keys::event::KeyEvent` (has), weight 8
- `core::agent::terms_io::Msg → keys::modifiers::KeyModifiers` (has), weight 8
- `core::agent::terms_io::Msg → keys::mouse::MouseEventKind` (has), weight 8
- `core::agent::transcript::lay::fn → text::decor::chat::Code` (uses), weight 8
- `core::agent::transcript::lay::fn → text::ink::Hue` (uses), weight 8
- `core::agent::transcript::lay::fn → text::ink::Ink` (uses), weight 8
- `core::agent::transcript::lay::fn → text::ink::Tone` (uses), weight 8
- `core::agent::transcript::lay::fn → text::ink::fn` (uses), weight 8
- `core::agent::transcript::lay::fn → text::markdown::fn` (uses), weight 8
- `core::agent::transcript::lay::fn → text::markdown::split::fn` (uses), weight 8
- `core::agent::transcript::lay::fn → text::markdown::wrap::fn` (uses), weight 8
- `core::agent::transcript::lay::fn → text::memo::fn` (uses), weight 8
- `core::agent::transcript::lay::fn → text::shell::fn` (uses), weight 8
- `core::agent::transcript::lay::ItemInks → text::decor::paint::Lit` (uses), weight 8
- `core::agent::transcript::lay::ItemInks → text::ink::Row` (has, uses), weight 8
- `core::agent::transcript::lay::after::fn → text::ink::Hue` (uses), weight 8
- `core::agent::transcript::lay::after::fn → text::ink::Ink` (uses), weight 8
- `core::agent::transcript::lay::after::fn → text::ink::fn` (uses), weight 8
- `core::agent::transcript::lay::after::fn → text::ink::Place` (uses), weight 8
- `core::agent::transcript::lay::after::fn → text::markdown::wrap::fn` (uses), weight 8
- `core::agent::transcript::lay::after::Part → text::ink::Tone` (has), weight 8
- `core::agent::transcript::lay::after::Part → text::ink::Place` (has), weight 8
- `core::agent::transcript::lay::chips::fn → text::ink::Hue` (uses), weight 8
- `core::agent::transcript::lay::chips::fn → text::ink::Ink` (uses), weight 8
- `core::agent::transcript::lay::chips::fn → text::ink::Tone` (uses), weight 8
- `core::agent::transcript::lay::chips::fn → text::ink::fn` (uses), weight 8
- `core::agent::transcript::lay::chips::fn → text::ink::Row` (uses), weight 8
- `core::agent::transcript::lay::questions::fn → text::ink::Hue` (uses), weight 8
- `core::agent::transcript::lay::questions::fn → text::ink::Ink` (uses), weight 8
- `core::agent::transcript::lay::questions::fn → text::ink::fn` (uses), weight 8
- `core::agent::transcript::lay::questions::fn → text::ink::Row` (uses), weight 8
- `core::agent::transcript::lay::questions::fn → text::markdown::wrap::fn` (uses), weight 8
- `core::agent::transcript::lay::steps::fn → text::ink::Hue` (uses), weight 8
- `core::agent::transcript::lay::steps::fn → text::ink::Ink` (uses), weight 8
- `core::agent::transcript::lay::steps::fn → text::ink::fn` (uses), weight 8
- `core::agent::transcript::lay::steps::fn → text::ink::Row` (uses), weight 8
- `core::agent::transcript::lay::steps::fn → text::markdown::wrap::fn` (uses), weight 8
- `core::app::after::fn → keys::pane::Pane` (uses), weight 8
- `core::app::after::fn → text::ink::Place` (uses), weight 8
- `core::app::after::fn → text::ink::Row` (uses), weight 8
- `core::app::at_keys::fn → keys::event::KeyEvent` (uses), weight 8
- `core::app::base_pick::fn → keys::event::KeyEvent` (uses), weight 8
- `core::app::base_pick::fn → text::git_ref::fn` (uses), weight 8
- `core::app::board_deliver::fn → text::session_ids::fn` (uses), weight 8
- `core::app::branch::fn → text::worktree::fn` (uses), weight 8
- `core::app::chat::fn → keys::pane::Pane` (uses), weight 8
- `core::app::chat::fn → text::zendo_dir::fn` (uses), weight 8
- `core::app::chat::inputs::fn → keys::event::KeyEvent` (uses), weight 8
- `core::app::chat::inputs::fn → text::editor::date::DateKey` (uses), weight 8
- `core::app::chat_keys::fn → keys::event::KeyEvent` (uses), weight 8
- `core::app::chat_keys::fn → keys::act::resolve::fn` (uses), weight 8
- `core::app::chat_view::ChatView → text::ink::Row` (has, uses), weight 8
- `core::app::chat_view::ChatView → text::select::fn` (uses), weight 8
- `core::app::chat_view::msg::Msg → text::ink::Row` (has), weight 8
- `core::app::chip_keys::fn → keys::event::KeyCode` (uses), weight 8
- `core::app::cli::fn → keys::event::KeyEvent` (uses), weight 8
- `core::app::cli::fn → keys::pane::Pane` (uses), weight 8
- `core::app::cli::forks::fn → text::session_ids::fn` (uses), weight 8
- `core::app::cmd::Cmd → text::decor::run::Highlight` (has), weight 8
- `core::app::code_nav::comments::fn → text::code::fn` (uses), weight 8
- `core::app::code_nav::comments::fn → text::link_ref::fn` (uses), weight 8
- `core::app::code_nav::comments::fn → text::select::fn` (uses), weight 8
- `core::app::code_nav::hover::fn → keys::event::KeyCode` (uses), weight 8
- `core::app::code_nav::hover::fn → keys::event::KeyEventKind` (uses), weight 8
- `core::app::code_nav::hover::fn → keys::pane::Pane` (uses), weight 8
- `core::app::code_nav::hover::fn → text::editor::fn` (uses), weight 8
- `core::app::code_nav::hover::fn → text::select::Region` (uses), weight 8
- `core::app::code_nav::hover::fn → text::select::fn` (uses), weight 8
- `core::app::code_nav::hover::lay::fn → text::ink::Row` (uses), weight 8
- `core::app::code_nav::hover::lay::fn → text::markdown::code::fn` (uses), weight 8
- `core::app::code_nav::hover::lay::fn → text::markdown::fn` (uses), weight 8
- `core::app::code_nav::fn → keys::event::KeyCode` (uses), weight 8
- `core::app::code_nav::fn → keys::pane::Pane` (uses), weight 8
- `core::app::code_nav::fn → keys::act::resolve::fn` (uses), weight 8
- `core::app::code_nav::fn → text::select::fn` (uses), weight 8
- `core::app::cli::codex_hooks::fn → text::codex_hooks::fn` (uses), weight 8
- `core::app::cli::codex_keys::fn → keys::event::KeyCode` (uses), weight 8
- `core::app::conflict::fn → keys::event::KeyCode` (uses), weight 8
- `core::app::count::fn → keys::pane::Pane` (uses), weight 8
- `core::app::count::fn → responsiveness::Work` (uses), weight 8
- `core::app::count::fn → responsiveness::Stamp` (uses), weight 8
- `core::app::count::fn → text::select::Region` (uses), weight 8
- `core::app::date_keys::fn → keys::event::KeyCode` (uses), weight 8
- `core::app::date_keys::fn → keys::pane::Pane` (uses), weight 8
- `core::app::date_keys::fn → text::editor::date::DateKey` (uses), weight 8
- `core::app::decor_ask::fn → text::decor::fn` (uses), weight 8
- `core::app::decor_ask::fn → text::decor::run::Highlight` (uses), weight 8
- `core::app::delta::fn → text::decor::delta::DiffAsk` (uses), weight 8
- `core::app::delta::fn → text::memo::fn` (uses), weight 8
- `core::app::field_keys::fn → keys::event::KeyEvent` (uses), weight 8
- `core::app::field_keys::fn → keys::pane::Pane` (uses), weight 8
- `core::app::field_keys::fn → text::field::Typed` (uses), weight 8
- `core::app::files::fn → text::note_names::fn` (uses), weight 8
- `core::app::files_apply::fn → keys::event::KeyEvent` (uses), weight 8
- `core::app::find::fn → keys::event::KeyCode` (uses), weight 8
- `core::app::find::fn → keys::act::resolve::fn` (uses), weight 8
- `core::app::fit::fn → text::decor::Decor` (uses), weight 8
- `core::app::fit::model::fn → text::markdown::Mark` (uses), weight 8
- `core::app::fit::model::fn → text::windows::fn` (uses), weight 8
- `core::app::float::fn → keys::event::KeyEvent` (uses), weight 8
- `core::app::float::fn → keys::pane::Pane` (uses), weight 8
- `core::app::forks::io::fn → text::session_ids::fn` (uses), weight 8
- `core::app::forks::fn → text::session_ids::fn` (uses), weight 8
- `core::app::chat_view::frozen::Live → text::ink::Row` (has), weight 8
- `core::app::hold::fn → keys::event::KeyEvent` (uses), weight 8
- `core::app::hold::fn → keys::pane::Pane` (uses), weight 8
- `core::app::info::fn → text::code::fn` (uses), weight 8
- `core::app::input::fn → keys::key::Key` (uses), weight 8
- `core::app::input::fn → keys::pane::Pane` (uses), weight 8
- `core::app::input::fn → keys::act::resolve::fn` (uses), weight 8
- `core::app::library::fn → keys::event::KeyEvent` (uses), weight 8
- `core::app::library::fn → text::shared::Shared` (uses), weight 8
- `core::app::link_open::fn → keys::pane::Pane` (uses), weight 8
- `core::app::App → keys::Keymap` (has), weight 8
- `core::app::App → responsiveness::Responsiveness` (has), weight 8
- `core::app::modes::fn → keys::event::KeyCode` (uses), weight 8
- `core::app::mouse::fn → keys::mouse::MouseEventKind` (uses), weight 8
- `core::app::mouse::fn → keys::mouse::MouseButton` (uses), weight 8
- `core::app::mouse::fn → text::select::Region` (uses), weight 8
- `core::app::mouse::fn → text::select::fn` (uses), weight 8
- `core::app::mouse::fn → text::select::Selection` (uses), weight 8
- `core::app::mouse::buttons::fn → keys::pane::Pane` (uses), weight 8
- `core::app::mouse::clicks::fn → keys::mouse::MouseEventKind` (uses), weight 8
- `core::app::mouse::clicks::fn → keys::mouse::MouseButton` (uses), weight 8
- `core::app::mouse::clicks::fn → keys::pane::Pane` (uses), weight 8
- `core::app::msg::Msg → keys::event::KeyEvent` (has), weight 8
- `core::app::new::Saved → text::loglets::Loglets` (has), weight 8
- `core::app::new::fn → responsiveness::Responsiveness` (uses), weight 8
- `core::app::new::fn → text::answers::fn` (uses), weight 8
- `core::app::new::Facts → text::editor::date::DateFormat` (has), weight 8
- `core::app::new::Machine → text::editor::date::DateFormat` (has), weight 8
- `core::app::input::overlay_keys::fn → keys::pane::Pane` (uses), weight 8
- `core::app::questions::fn → keys::event::KeyEvent` (uses), weight 8
- `core::app::read::fn → keys::pane::Pane` (uses), weight 8
- `core::app::rekey::fn → keys::event::KeyEvent` (uses), weight 8
- `core::app::say::fn → text::code::fn` (uses), weight 8
- `core::app::selection::fn → keys::modifiers::KeyModifiers` (uses), weight 8
- `core::app::selection::fn → text::find_member::fn` (uses), weight 8
- `core::app::selection::fn → text::select::Region` (uses), weight 8
- `core::app::selection::copy::fn → keys::event::KeyEvent` (uses), weight 8
- `core::app::selection::copy::fn → keys::pane::Pane` (uses), weight 8
- `core::app::shown::Shown → keys::Keymap` (has, uses), weight 8
- `core::app::shown::Shown → keys::pane::Pane` (uses), weight 8
- `core::app::shown::Shown → text::decor::Ask` (uses), weight 8
- `core::app::shown::Shown → text::decor::Decor` (has, uses), weight 8
- `core::app::shown::Shown → text::ink::Row` (has, uses), weight 8
- `core::app::shown::Shown → text::markdown::fn` (uses), weight 8
- `core::app::shown::fn → text::ink::Row` (uses), weight 8
- `core::app::sound::fn → keys::event::KeyCode` (uses), weight 8
- `core::app::sound::fn → keys::pane::Pane` (uses), weight 8
- `core::app::spec::fn → keys::pane::Pane` (uses), weight 8
- `core::app::step::fn → keys::event::KeyEvent` (uses), weight 8
- `core::app::syntax_question::fn → keys::event::KeyCode` (uses), weight 8
- `core::app::tab::fn → keys::pane::Pane` (uses), weight 8
- `core::app::tab::model::TabRun → keys::pane::Pane` (uses), weight 8
- `core::app::tab::model::Msg → keys::pane::Pane` (has), weight 8
- `core::app::target::Target → text::select::Region` (has), weight 8
- `core::app::target::Pointed → keys::modifiers::KeyModifiers` (has), weight 8
- `core::app::target::Pointed → keys::mouse::MouseEventKind` (has), weight 8
- `core::app::target::Pointed → text::select::Region` (uses), weight 8
- `core::app::tasks::fn → text::markdown::blocks::fn` (uses), weight 8
- `core::app::tasks::fn → text::select::fn` (uses), weight 8
- `core::app::terminal::fn → keys::event::KeyEvent` (uses), weight 8
- `core::app::terminal::fn → keys::pane::Pane` (uses), weight 8
- `core::app::terminal::fn → text::terminal::fn` (uses), weight 8
- `core::app::terminal_mouse::fn → keys::mouse::MouseEventKind` (uses), weight 8
- `core::app::terminal_mouse::fn → keys::mouse::MouseButton` (uses), weight 8
- `core::app::terminal_mouse::fn → text::select::Region` (uses), weight 8
- `core::app::terminal_mouse::fn → text::select::Selection` (uses), weight 8
- `core::app::tips::fn → keys::event::KeyEvent` (uses), weight 8
- `core::app::chat_view::transcript::Transcript → text::boxtable::fn` (uses), weight 8
- `core::app::chat_view::transcript::Transcript → text::softstop::Dir` (uses), weight 8
- `core::app::chat_view::transcript::Table → text::boxtable::Range` (has), weight 8
- `core::app::tree::fn → keys::event::KeyEvent` (uses), weight 8
- `core::app::tree::fn → keys::pane::Pane` (uses), weight 8
- `core::app::undo::fn → keys::event::KeyCode` (uses), weight 8
- `core::app::undo::fn → keys::pane::Pane` (uses), weight 8
- `core::app::version::fn → keys::event::KeyEventKind` (uses), weight 8
- `core::app::version::fn → text::paths::fn` (uses), weight 8
- `core::app::version::fn → text::worktree::fn` (uses), weight 8
- `core::app::watch_limit::fn → keys::event::KeyCode` (uses), weight 8
- `core::app::work::fn → text::decor::delta::DeltaText` (uses), weight 8
- `core::app::work::fn → text::fnv::fn` (uses), weight 8
- `core::app::work::fn → text::memo::fn` (uses), weight 8
- `core::app::work::fn → text::worktree::fn` (uses), weight 8
- `core::app::work::meta::fn → text::fnv::fn` (uses), weight 8
- `core::app::work::recap::fn → text::fnv::fn` (uses), weight 8
- `core::app::work::review::fn → keys::pane::Pane` (uses), weight 8
- `core::app::work::review::fn → text::fnv::fn` (uses), weight 8
- `core::app::work::title::fn → text::note_names::fn` (uses), weight 8
- `core::app::worktree::fn → keys::event::KeyEvent` (uses), weight 8
- `core::app::worktree::fn → keys::pane::Pane` (uses), weight 8
- `core::app::worktree::fn → text::fnv::fn` (uses), weight 8
- `core::app::write::fn → keys::event::KeyEvent` (uses), weight 8
- `core::app::write::fn → keys::act::resolve::fn` (uses), weight 8
- `core::app::write::fn → text::code::fn` (uses), weight 8
- `core::app::write_large::fn → keys::event::KeyEvent` (uses), weight 8
- `core::app::write_large::fn → keys::act::resolve::fn` (uses), weight 8
- `core::codenav::msgs::Msg → text::ink::Row` (uses), weight 8
- `core::codenav::nav::hover::Hover → text::ink::Row` (uses), weight 8
- `core::codenav::nav::hover::Msg → text::ink::Row` (has), weight 8
- `core::docs::base_pick::BasePick → keys::event::KeyCode` (uses), weight 8
- `core::docs::base_pick::BasePick → text::git_ref::fn` (uses), weight 8
- `core::docs::base_pick::Msg → keys::event::KeyEvent` (has), weight 8
- `core::docs::base_pick::fn → keys::event::KeyEvent` (uses), weight 8
- `core::docs::base_pick::fn → text::field::Typed` (uses), weight 8
- `core::docs::editor::edits::fn → text::edit::fn` (uses), weight 8
- `core::docs::editor::geometry::Document → text::code::fn` (uses), weight 8
- `core::docs::editor::geometry::Document → text::markdown::kept::live::Live` (has, uses), weight 8
- `core::docs::editor::geometry::Document → text::markdown::kept::notes::Annotation` (uses), weight 8
- `core::docs::editor::geometry::fn → text::memo::fn` (uses), weight 8
- `core::docs::editor::geometry::Text → text::editor::Editor` (has), weight 8
- `core::docs::editor::geometry::Text → text::markdown::Mark` (has), weight 8
- `core::docs::editor::geometry::Change → text::markdown::Mark` (has), weight 8
- `core::docs::editor::geometry::make::fn → text::markdown::kept::Kept` (uses), weight 8
- `core::docs::editor::geometry::map::fn → text::align::fn` (uses), weight 8
- `core::docs::editor::geometry::map::fn → text::markdown::kept::Kept` (uses), weight 8
- `core::docs::editor::geometry::notes::Annotated → text::markdown::kept::notes::Annotation` (has), weight 8
- `core::docs::editor::writer::pass::Seen → text::editor::Editor` (uses), weight 8
- `core::docs::editor::reader::Reader → text::boxtable::fn` (uses), weight 8
- `core::docs::editor::reader::Reader → text::boxtable::Range` (uses), weight 8
- `core::docs::editor::reader::Reader → text::softstop::Dir` (uses), weight 8
- `core::docs::editor::reader::select::fn → text::boxtable::fn` (uses), weight 8
- `core::docs::editor::step::fn → text::edit::fn` (uses), weight 8
- `core::docs::editor::view::fn → text::boxtable::Range` (uses), weight 8
- `core::docs::editor::view_window::fn → text::counts::fn` (uses), weight 8
- `core::docs::editor::view_write_rows::fn → text::editor::fn` (uses), weight 8
- `core::docs::editor::view_write_window::WindowOf → text::decor::Decor` (has), weight 8
- `core::docs::editor::view_write_window::WindowOf → text::markdown::kept::Kept` (has), weight 8
- `core::docs::editor::view_write_window::WindowOf → text::markdown::kept::live::Live` (has), weight 8
- `core::docs::editor::view_write_window::Window → text::ink::Row` (has), weight 8
- `core::docs::editor::view_write_window::fn → text::decor::paint::Lit` (uses), weight 8
- `core::docs::editor::view_write_window::fn → text::ink::Hue` (uses), weight 8
- `core::docs::editor::view_write_window::fn → text::ink::Ink` (uses), weight 8
- `core::docs::editor::view_write_window::fn → text::ink::fn` (uses), weight 8
- `core::docs::editor::view_write_window::fn → text::markdown::kept::view::BlockState` (uses), weight 8
- `core::docs::editor::writer::Draft → text::editor::Editor` (has), weight 8
- `core::docs::editor::writer::fn → text::editor::Editor` (uses), weight 8
- `core::docs::editor::writer::Writer → text::boxtable::fn` (uses), weight 8
- `core::docs::editor::writer::Writer → text::boxtable::Range` (uses), weight 8
- `core::docs::editor::writer::Writer → text::decor::fn` (uses), weight 8
- `core::docs::editor::writer::Writer → text::decor::Ask` (uses), weight 8
- `core::docs::editor::writer::Writer → text::decor::Decor` (uses), weight 8
- `core::docs::editor::writer::Writer → text::markdown::kept::Kept` (uses), weight 8
- `core::docs::editor::writer::Writer → text::memo::fn` (uses), weight 8
- `core::docs::editor::Msg → text::editor::date::DateFormat` (has), weight 8
- `core::docs::editor::Msg → text::editor::date::DateKey` (has), weight 8
- `core::docs::editor::Msg → text::loglet::Loglet` (has), weight 8
- `core::docs::editor::Msg → text::markdown::kept::Kept` (has), weight 8
- `core::docs::editor::Msg → text::shared::Shared` (has), weight 8
- `core::docs::editor::Out → text::loglet::Loglet` (has), weight 8
- `core::docs::editor::Out → text::shared::Shared` (has), weight 8
- `core::docs::field::FieldMsg → keys::event::KeyEvent` (has), weight 8
- `core::docs::find::list::dir::fn → text::find_member::fn` (uses), weight 8
- `core::docs::find::list::fn → text::find_member::fn` (uses), weight 8
- `core::docs::find::msg::Msg → keys::event::KeyEvent` (has), weight 8
- `core::docs::find::msg::News → text::markdown::kept::Kept` (has), weight 8
- `core::docs::find::msg::Out → text::field::Typed` (has), weight 8
- `core::docs::find::query::fn → text::find_member::fn` (uses), weight 8
- `core::docs::find::view::View → text::field::Field` (has), weight 8
- `core::docs::find::view::Preview → text::markdown::kept::Kept` (has), weight 8
- `core::docs::find::Find → text::find_member::fn` (uses), weight 8
- `core::docs::find::Find → text::markdown::kept::Kept` (has, uses), weight 8
- `core::docs::large::answer::fn → text::windows::Kind` (uses), weight 8
- `core::docs::large::answer::fn → text::windows::Windows` (uses), weight 8
- `core::docs::large::editing::fn → text::windows::edits::Piece` (uses), weight 8
- `core::docs::large::editing::fn → text::windows::edits::Edits` (uses), weight 8
- `core::docs::large::owner::Scanned → text::windows::Windows` (has), weight 8
- `core::docs::large::owner::Large → text::windows::look::Line` (uses), weight 8
- `core::docs::large::owner::Large → text::windows::Kind` (uses), weight 8
- `core::docs::large::owner::Large → text::windows::Refused` (uses), weight 8
- `core::docs::large::registry::Msg → text::windows::Shape` (has), weight 8
- `core::docs::large::registry::LargeDocs → text::windows::fn` (uses), weight 8
- `core::docs::large::registry::LargeDocs → text::windows::Shape` (uses), weight 8
- `core::docs::large::Scan → text::windows::index::LineIndex` (has), weight 8
- `core::docs::large::Cmd → text::windows::Read` (has), weight 8
- `core::docs::large::News → text::windows::Read` (has), weight 8
- `core::docs::library::msg::Msg → keys::event::KeyEvent` (has), weight 8
- `core::docs::library::msg::Msg → text::shared::Shared` (has), weight 8
- `core::docs::library::msg::Cmd → text::shared::Shared` (has), weight 8
- `core::docs::library::msg::News → text::markdown::kept::Kept` (has, uses), weight 8
- `core::docs::library::msg::News → text::shared::Shared` (has), weight 8
- `core::docs::library::out::Out → text::field::Typed` (has), weight 8
- `core::docs::library::prompt::fn → text::field::Field` (uses), weight 8
- `core::docs::library::Library → keys::event::KeyCode` (uses), weight 8
- `core::docs::library::Library → text::note_names::fn` (uses), weight 8
- `core::docs::library::Library → text::shared::Shared` (uses), weight 8
- `core::docs::library::Library → text::worktree::fn` (uses), weight 8
- `core::docs::link_open::LinkAsk → text::link_ref::Target` (uses), weight 8
- `core::docs::link_open::fn → text::link_ref::Found` (uses), weight 8
- `core::docs::link_open::fn → text::link_ref::fn` (uses), weight 8
- `core::docs::loads::Loads → text::shared::Shared` (has, uses), weight 8
- `core::docs::loads::fn → text::shared::Shared` (uses), weight 8
- `core::docs::logs::Logs → text::loglet::Loglet` (uses), weight 8
- `core::docs::logs::Logs → text::loglets::DocLog` (uses), weight 8
- `core::docs::logs::Logs → text::loglets::SharedLog` (has, uses), weight 8
- `core::docs::logs::Logs → text::loglets::Loglets` (uses), weight 8
- `core::docs::logs::Logs → text::shared::Shared` (uses), weight 8
- `core::docs::logs::Kept → text::loglet::Loglet` (has), weight 8
- `core::docs::logs::Kept → text::shared::Shared` (has), weight 8
- `core::docs::logs::Msg → text::loglets::Loglets` (has), weight 8
- `core::docs::Docs → text::decor::Ask` (uses), weight 8
- `core::docs::Docs → text::decor::Decor` (uses), weight 8
- `core::docs::Docs → text::ink::Row` (uses), weight 8
- `core::docs::Docs → text::markdown::kept::Kept` (uses), weight 8
- `core::docs::Docs → text::merge3::fn` (uses), weight 8
- `core::docs::Docs → text::shared::Shared` (uses), weight 8
- `core::docs::moves::Moves → text::shared::Shared` (has, uses), weight 8
- `core::docs::moves::fn → text::shared::Shared` (uses), weight 8
- `core::docs::msg::Msg → text::shared::Shared` (has), weight 8
- `core::docs::out::Out → text::field::Typed` (has), weight 8
- `core::docs::tree::msg::Msg → keys::event::KeyEvent` (has), weight 8
- `core::docs::tree::msg::Out → text::field::Typed` (has), weight 8
- `core::docs::tree::view::View → text::field::Field` (has), weight 8
- `core::docs::tree::FileTree → keys::event::KeyCode` (uses), weight 8
- `core::docs::tree::FileTree → text::field::Field` (uses), weight 8
- `core::docs::tree::FileTree → text::field::Typed` (uses), weight 8
- `core::docs::work::msg::Msg → text::decor::delta::DiffAsk` (has), weight 8
- `core::docs::work::msg::Msg → text::decor::delta::DeltaText` (has), weight 8
- `core::docs::work::msg::Cmd → text::decor::delta::DiffAsk` (has), weight 8
- `core::docs::work::msg::Cmd → text::decor::delta::DeltaText` (has), weight 8
- `core::docs::work::Work → text::ink::Row` (has, uses), weight 8
- `core::docs::work::Work → text::markdown::fn` (uses), weight 8
- `core::docs::writes::base::Base → text::shared::Shared` (has), weight 8
- `core::docs::writes::msg::Cmd → text::shared::Shared` (has), weight 8
- `core::docs::writes::msg::News → text::shared::Shared` (has), weight 8
- `core::docs::writes::msg::Msg → text::shared::Shared` (has), weight 8
- `core::docs::writes::msg::Out → text::shared::Shared` (has), weight 8
- `core::docs::writes::Waiting → text::shared::Shared` (has, uses), weight 8
- `core::docs::writes::Writes → text::merge3::fn` (uses), weight 8
- `core::docs::writes::Writes → text::shared::Shared` (has, uses), weight 8
- `core::screen::help::KeyHelp → keys::pane::Pane` (has, uses), weight 8
- `core::screen::help::Msg → keys::pane::Pane` (has), weight 8
- `core::screen::key_seq::Waiting → keys::key::Key` (has), weight 8
- `core::screen::key_seq::Waiting → keys::pane::Pane` (has), weight 8
- `core::screen::key_seq::KeySeq → keys::key::Key` (uses), weight 8
- `core::screen::key_seq::KeySeq → keys::Keymap` (uses), weight 8
- `core::screen::key_seq::KeySeq → keys::pane::Pane` (uses), weight 8
- `core::screen::key_seq::Msg → keys::event::KeyEvent` (has), weight 8
- `core::screen::key_seq::Msg → keys::pane::Pane` (has), weight 8
- `core::screen::key_seq::Seq → keys::pane::Pane` (has), weight 8
- `core::screen::key_seq::fn → keys::event::KeyCode` (uses), weight 8
- `core::screen::key_seq::fn → keys::key::Key` (uses), weight 8
- `core::screen::key_seq::fn → keys::Keymap` (uses), weight 8
- `core::screen::key_seq::fn → keys::pane::Pane` (uses), weight 8
- `core::screen::pointer::msg::Msg → keys::modifiers::KeyModifiers` (has), weight 8
- `core::screen::pointer::msg::Msg → text::select::Selection` (has), weight 8
- `core::screen::pointer::msg::Cmd → text::select::Selection` (has), weight 8
- `core::screen::pointer::msg::Out → text::select::Selection` (has), weight 8
- `core::screen::pointer::Pointer → keys::modifiers::KeyModifiers` (uses), weight 8
- `core::screen::pointer::Shown → text::select::Selection` (has), weight 8
- `core::screen::pointer::Gesture → keys::modifiers::KeyModifiers` (uses), weight 8
- `core::screen::pointer::Gesture → text::select::Region` (uses), weight 8
- `core::screen::rekey::hints::fn → keys::actions::fn` (uses), weight 8
- `core::screen::rekey::hints::fn → keys::key::Key` (uses), weight 8
- `core::screen::rekey::hints::fn → keys::Keymap` (uses), weight 8
- `core::screen::rekey::msg::Msg → keys::event::KeyEvent` (has), weight 8
- `core::screen::rekey::msg::KeysNow → keys::Keymap` (has), weight 8
- `core::screen::rekey::msg::Cmd → keys::seq::KeySeq` (has), weight 8
- `core::screen::rekey::msg::Out → keys::Keymap` (has), weight 8
- `core::screen::rekey::view::fn → keys::Keymap` (uses), weight 8
- `core::screen::rekey::view::fn → keys::seq::fn` (uses), weight 8
- `core::screen::rekey::KeyTarget → keys::pane::Pane` (has), weight 8
- `core::screen::rekey::KeyTarget → keys::seq::KeySeq` (has), weight 8
- `core::screen::rekey::FloatButton → keys::seq::KeySeq` (has), weight 8
- `core::screen::rekey::KeyFloat → keys::key::Key` (has, uses), weight 8
- `core::screen::rekey::KeyFloat → keys::seq::KeySeq` (has, uses), weight 8
- `core::screen::rekey::Rekey → keys::event::KeyCode` (uses), weight 8
- `core::screen::rekey::Rekey → keys::free::Clash` (uses), weight 8
- `core::screen::rekey::Rekey → keys::free::fn` (uses), weight 8
- `core::screen::rekey::Rekey → keys::key::Key` (uses), weight 8
- `core::screen::rekey::Rekey → keys::seq::KeySeq` (uses), weight 8
- `core::shared::base_hash::fn → text::note_hash::fn` (uses), weight 8
- `core::shared::board::compact::fn → text::session_ids::fn` (uses), weight 8
- `core::shared::board::deliver::fn → text::session_ids::fn` (uses), weight 8
- `core::shared::board::events::Msg → text::session_ids::fn` (uses), weight 8
- `core::shared::board::state::State → text::session_ids::fn` (uses), weight 8
- `core::shared::find_grep::Ask → text::find_member::fn` (uses), weight 8
- `core::shared::find_grep::Ask → text::find_member::PathQuery` (uses), weight 8
- `core::shared::find_grep::Out → text::code_kinds::CodeKinds` (has), weight 8
- `core::shared::ink::fn → text::ink::Row` (uses), weight 8
- `core::shared::large_doc::Part → text::windows::Kind` (uses), weight 8
- `core::shared::nav::Shown → text::ink::Row` (has), weight 8
- `core::shared::note::Note → text::note_hash::fn` (uses), weight 8
- `core::shared::note::Note → text::note_names::fn` (uses), weight 8
- `core::shared::paint::fn → text::editor::fn` (uses), weight 8
- `core::shared::read_rows::RowsOf → text::decor::Decor` (has), weight 8
- `core::shared::read_rows::RowsOf → text::markdown::kept::Kept` (has), weight 8
- `core::shared::read_rows::fn → text::decor::paint::Lit` (uses), weight 8
- `core::shared::read_rows::fn → text::markdown::kept::view::BlockState` (uses), weight 8
- `core::shared::row_span::RowSpan → text::editor::fn` (uses), weight 8
- `core::shared::settings::Settings → keys::KeySpec` (uses), weight 8
- `core::shared::settings::Settings → keys::Keymap` (has, uses), weight 8
- `core::shared::telemetry::Event → keys::pane::Pane` (has), weight 8
- `core::shared::tree::Tree → text::field::Field` (has), weight 8
- `core::shared::tree::Tree → text::git_ref::fn` (uses), weight 8
- `core::shared::wrap::fn → text::code::fn` (uses), weight 8
- `core::ui::back_button::fn → text::select::Region` (uses), weight 8
- `core::ui::base_pick::fn → text::markdown::themed::fn` (uses), weight 8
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
- `core::ui::codex_trust::fn → text::markdown::themed::fn` (uses), weight 8
- `core::ui::conflict::fn → text::markdown::wrap::fn` (uses), weight 8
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
- `core::ui::layout::fn → text::note_names::fn` (uses), weight 8
- `core::ui::layout::fn → text::worktree::fn` (uses), weight 8
- `core::ui::fn → text::decor::Decor` (uses), weight 8
- `core::ui::fn → text::select::Selection` (uses), weight 8
- `core::ui::overlay_keys::fn → keys::actions::fn` (uses), weight 8
- `core::ui::overlay_keys::fn → keys::pane::Pane` (uses), weight 8
- `core::ui::overlay_keys::Row → keys::actions::fn` (uses), weight 8
- `core::ui::overlay_keys::Row → keys::pane::Pane` (has), weight 8
- `core::ui::overlays::fn → text::markdown::themed::fn` (uses), weight 8
- `core::ui::paint::fn → keys::pane::Pane` (uses), weight 8
- `core::ui::paint::fn → text::markdown::themed::fn` (uses), weight 8
- `core::ui::read::fn → text::code::fn` (uses), weight 8
- `core::ui::read::fn → text::markdown::themed::fn` (uses), weight 8
- `core::ui::read::fn → text::memo::fn` (uses), weight 8
- `core::ui::read::fn → text::note_names::fn` (uses), weight 8
- `core::ui::read::fn → text::select::Region` (uses), weight 8
- `core::ui::read::fn → text::worktree::fn` (uses), weight 8
- `core::ui::read_head::fn → text::markdown::themed::fn` (uses), weight 8
- `core::ui::read_hints::fn → keys::pane::Pane` (uses), weight 8
- `core::ui::read_large::fn → text::select::Region` (uses), weight 8
- `core::ui::read_plan::fn → text::memo::fn` (uses), weight 8
- `core::ui::rekey::fn → keys::event::KeyCode` (uses), weight 8
- `core::ui::rekey::fn → keys::pane::Pane` (uses), weight 8
- `core::ui::rekey::fn → keys::seq::fn` (uses), weight 8
- `core::ui::rekey::fn → keys::seq::KeySeq` (uses), weight 8
- `core::ui::review::fn → text::markdown::themed::fn` (uses), weight 8
- `core::ui::status_keys::fn → keys::pane::Pane` (uses), weight 8
- `core::ui::status_seq::fn → keys::pane::Pane` (uses), weight 8
- `core::ui::thread::fn → text::decor::Decor` (uses), weight 8
- `core::ui::tips::fn → text::markdown::themed::fn` (uses), weight 8
- `core::ui::tree::fn → keys::pane::Pane` (uses), weight 8
- `core::ui::tree::fn → text::markdown::themed::fn` (uses), weight 8
- `core::ui::tree_head::fn → text::markdown::themed::fn` (uses), weight 8
- `core::ui::watch_limit::fn → keys::pane::Pane` (uses), weight 8
- `core::ui::watch_limit::fn → text::markdown::themed::fn` (uses), weight 8
- `core::ui::write::fn → text::code::fn` (uses), weight 8
- `core::ui::write::fn → text::memo::fn` (uses), weight 8
- `core::ui::write::fn → text::select::Region` (uses), weight 8
- `core::ui::write::write_shown::fn → text::code::fn` (uses), weight 8
- `core::ui::write::write_shown::fn → text::markdown::themed::fn` (uses), weight 8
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
- `main::fn → tea_demo::runtime::fn` (uses), weight 8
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
- `main::fn → runtime::codenav::lsp_client::fn` (uses), weight 8
- `main::fn → runtime::platform::clock::fn` (uses), weight 8
- `main::fn → runtime::platform::exit::fn` (uses), weight 8
- `main::fn → runtime::platform::fn` (uses), weight 8
- `main::fn → runtime::platform::terminal::fn` (uses), weight 8
- `main::fn → runtime::platform::terminal::modes::fn` (uses), weight 8
- `main::fn → runtime::platform::terminal::panic::Restore` (uses), weight 8
- `main::fn → runtime::platform::terminal::start::fn` (uses), weight 8
- `main::fn → runtime::platform::terminal::start::Start` (uses), weight 8
- `main::fn → setup::answers::Answers` (uses), weight 8
- `main::fn → setup::answers::fn` (uses), weight 8
- `main::fn → setup::config::paths::fn` (uses), weight 8
- `main::fn → setup::doctor::checks::fn` (uses), weight 8
- `main::fn → setup::doctor::fonts::fn` (uses), weight 8
- `main::fn → setup::doctor::notes::fn` (uses), weight 8
- `main::fn → setup::doctor::project::fn` (uses), weight 8
- `main::fn → setup::doctor::setup::fn` (uses), weight 8
- `main::fn → setup::doctor::upgrade::fn` (uses), weight 8
- `main::fn → setup::doctor::version::fn` (uses), weight 8
- `main::fn → setup::exe::fn` (uses), weight 8
- `main::fn → setup::fonts::fn` (uses), weight 8
- `main::fn → setup::fonts::recipe::fn` (uses), weight 8
- `main::fn → setup::state::fn` (uses), weight 8
- `main::fn → telemetry::Telemetry` (uses), weight 8
- `main::fn → text::session_ids::fn` (uses), weight 8
- `main::fn → text::zendo_dir::fn` (uses), weight 8
- `main::args::fn → setup::config::paths::fn` (uses), weight 8
- `main::args::fn → setup::doctor::version::fn` (uses), weight 8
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
- `main::run::fn → runtime::platform::syntax_load::fn` (uses), weight 8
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
- `mcp::fn → core::agent::side_chats::names::fn` (uses), weight 8
- `mcp::fn → core::agent::transcript::thread::fn` (uses), weight 8
- `mcp::fn → core::shared::fn` (uses), weight 8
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
- `runtime::agent::perform_board::Cursor → board::journal::Place` (has), weight 8
- `runtime::agent::perform_board::fn → board::journal::Journal` (uses), weight 8
- `runtime::agent::perform_board::fn → board::journal::Place` (uses), weight 8
- `runtime::agent::perform_forks::fn → setup::answers::Answers` (uses), weight 8
- `runtime::agent::perform_forks::fn → setup::codex_trust::fn` (uses), weight 8
- `runtime::agent::perform_forks::fn → setup::fonts::recipe::fn` (uses), weight 8
- `runtime::agent::perform_forks::fn → text::answers::fn` (uses), weight 8
- `runtime::agent::perform_forks::fn → text::session_ids::fn` (uses), weight 8
- `runtime::codenav::lsp_client::fn → lsp::session::fn` (uses), weight 8
- `runtime::codenav::lsp_client::fn → lsp::start::Start` (uses), weight 8
- `runtime::codenav::lsp_servers::Servers → lsp::start::Start` (uses), weight 8
- `runtime::codenav::lsp_servers::fn → lsp::detect::fn` (uses), weight 8
- `runtime::codenav::lsp_servers::fn → setup::config::agent_env::fn` (uses), weight 8
- `runtime::codenav::lsp_servers::fn → setup::config::lsp_choice::fn` (uses), weight 8
- `runtime::docs::find::file::fn → docs::notes::fn` (uses), weight 8
- `runtime::docs::find::file::fn → docs::search_lines::fn` (uses), weight 8
- `runtime::docs::find::file::fn → text::note_names::fn` (uses), weight 8
- `runtime::docs::find::fn → atomic::in_place::fn` (uses), weight 8
- `runtime::docs::find::TextFiles → text::code_kinds::CodeKinds` (has), weight 8
- `runtime::docs::find::pages::Pager → text::find_member::PathQuery` (has), weight 8
- `runtime::docs::find::pages::Look → docs::tree::fn` (uses), weight 8
- `runtime::docs::find::pages::Look → text::find_member::fn` (uses), weight 8
- `runtime::docs::find::pages::Look → text::find_member::PathQuery` (has), weight 8
- `runtime::docs::find::read::fn → text::find_member::fn` (uses), weight 8
- `runtime::docs::find::worker::fn → setup::config::layers::fn` (uses), weight 8
- `runtime::docs::find::worker::State → text::find_member::fn` (uses), weight 8
- `runtime::docs::large_save::fn → atomic::in_place::Step` (uses), weight 8
- `runtime::docs::large_save::fn → atomic::in_place::fn` (uses), weight 8
- `runtime::docs::large_save::fn → atomic::lock::fn` (uses), weight 8
- `runtime::docs::link_resolve::fn → atomic::in_place::fn` (uses), weight 8
- `runtime::docs::link_resolve::fn → docs::link_find::fn` (uses), weight 8
- `runtime::docs::link_resolve::fn → text::link_ref::Target` (uses), weight 8
- `runtime::docs::link_resolve::fn → text::link_ref::Found` (uses), weight 8
- `runtime::docs::link_resolve::fn → text::link_ref::fn` (uses), weight 8
- `runtime::docs::perform_backup::fn → atomic::in_place::Locked` (uses), weight 8
- `runtime::docs::perform_backup::fn → atomic::lock::fn` (uses), weight 8
- `runtime::docs::perform_docs::fn → docs::disk::fn` (uses), weight 8
- `runtime::docs::perform_docs::fn → docs::notes::fn` (uses), weight 8
- `runtime::docs::perform_docs::fn → docs::tree::fn` (uses), weight 8
- `runtime::docs::perform_docs::fn → text::fnv::fn` (uses), weight 8
- `runtime::docs::perform_docs::fn → text::note_hash::fn` (uses), weight 8
- `runtime::docs::perform_docs::fn → text::shared::fn` (uses), weight 8
- `runtime::docs::perform_files::fn → atomic::in_place::Locked` (uses), weight 8
- `runtime::docs::perform_files::fn → atomic::in_place::fn` (uses), weight 8
- `runtime::docs::perform_files::fn → atomic::stop::fn` (uses), weight 8
- `runtime::docs::perform_files::fn → docs::disk::fn` (uses), weight 8
- `runtime::docs::perform_files::fn → docs::notes::fn` (uses), weight 8
- `runtime::docs::perform_files::fn → text::code::fn` (uses), weight 8
- `runtime::docs::perform_files::fn → text::markdown::kept::Kept` (uses), weight 8
- `runtime::docs::perform_files::fn → text::markdown::fn` (uses), weight 8
- `runtime::docs::perform_link::fn → docs::link_find::Bases` (uses), weight 8
- `runtime::docs::perform_view::fn → docs::delta::fn` (uses), weight 8
- `runtime::docs::perform_view::fn → text::decor::delta::Diff` (uses), weight 8
- `runtime::docs::perform_view::fn → text::decor::fill::Filled` (uses), weight 8
- `runtime::docs::perform_view::fn → text::decor::run::Highlight` (uses), weight 8
- `runtime::docs::perform_view::fn → text::decor::run::fn` (uses), weight 8
- `runtime::docs::tab_whose::fn → text::paths::fn` (uses), weight 8
- `runtime::docs::tree_git_base::fn → setup::sync::git::fn` (uses), weight 8
- `runtime::docs::tree_git_base::fn → text::git_ref::fn` (uses), weight 8
- `runtime::docs::tree_git_read::fn → repo::fn` (uses), weight 8
- `runtime::docs::tree_git_read::fn → setup::sync::git::fn` (uses), weight 8
- `runtime::docs::tree_git_read::fn → text::git_ref::fn` (uses), weight 8
- `runtime::docs::tree_git_read::fn → text::worktree::fn` (uses), weight 8
- `runtime::machine::perform_settings::fn → agent::api::ask::LightAsk` (uses), weight 8
- `runtime::machine::perform_settings::fn → agent::api::ask::fn` (uses), weight 8
- `runtime::machine::perform_settings::fn → agent::api::fn` (uses), weight 8
- `runtime::machine::perform_settings::fn → setup::config::file_choice::fn` (uses), weight 8
- `runtime::machine::perform_settings::fn → setup::config::keys_write::fn` (uses), weight 8
- `runtime::machine::perform_settings::fn → setup::config::layers::fn` (uses), weight 8
- `runtime::machine::perform_settings::fn → setup::config::fn` (uses), weight 8
- `runtime::machine::uncovered::fn → docs::disk::fn` (uses), weight 8
- `runtime::machine::uncovered::fn → docs::tree::fn` (uses), weight 8
- `runtime::machine::uncovered::fn → repo::fn` (uses), weight 8
- `runtime::machine::uncovered::fn → text::highlight::fn` (uses), weight 8
- `runtime::platform::clipboard::fn → setup::config::paths::fn` (uses), weight 8
- `runtime::platform::disk_look::fn → atomic::in_place::fn` (uses), weight 8
- `runtime::platform::disk_look::fn → atomic::lock::fn` (uses), weight 8
- `runtime::platform::disk_look::fn → docs::notes::fn` (uses), weight 8
- `runtime::platform::disk_look::fn → docs::structure::fn` (uses), weight 8
- `runtime::platform::disk_look::fn → docs::tree::worktree::fn` (uses), weight 8
- `runtime::platform::disk_look::fn → repo::fn` (uses), weight 8
- `runtime::platform::disk_look::fn → text::zendo_dir::fn` (uses), weight 8
- `runtime::platform::driver::Driver → core::app::fit::fn` (uses), weight 8
- `runtime::platform::driver::Driver → core::app::lsp::fn` (uses), weight 8
- `runtime::platform::driver::Driver → core::app::new::fn` (uses), weight 8
- `runtime::platform::driver::Driver → core::app::side_info::fn` (uses), weight 8
- `runtime::platform::driver::Driver → core::app::step::fn` (uses), weight 8
- `runtime::platform::driver::Driver → core::app::sub::fn` (uses), weight 8
- `runtime::platform::driver::Driver → keys::event::KeyEvent` (uses), weight 8
- `runtime::platform::driver::Driver → keys::mouse::MouseEvent` (uses), weight 8
- `runtime::platform::driver::Driver → setup::config::layers::fn` (uses), weight 8
- `runtime::platform::driver::Driver → setup::config::fn` (uses), weight 8
- `runtime::platform::driver::Driver → text::decor::Decor` (uses), weight 8
- `runtime::platform::driver_screen::Screen → text::select::Region` (uses), weight 8
- `runtime::platform::executor::Executor → atomic::stop::fn` (uses), weight 8
- `runtime::platform::executor::Executor → telemetry::Telemetry` (uses), weight 8
- `runtime::platform::executor::Executor → text::decor::Decor` (uses), weight 8
- `runtime::platform::executor::Executor → text::decor::run::Highlight` (uses), weight 8
- `runtime::platform::exit::fn → core::app::step::fn` (uses), weight 8
- `runtime::platform::folder_watch::fn → atomic::in_place::fn` (uses), weight 8
- `runtime::platform::line_scan::fn → text::windows::index::LineIndex` (uses), weight 8
- `runtime::platform::fn → text::editor::date::DateFormat` (uses), weight 8
- `runtime::platform::perform::Context → text::decor::Decor` (has), weight 8
- `runtime::platform::perform::Context → text::windows::fn` (uses), weight 8
- `runtime::platform::perform::fn → procs::fn` (uses), weight 8
- `runtime::platform::perform::fn → setup::logs::fn` (uses), weight 8
- `runtime::platform::perform::fn → setup::state::fn` (uses), weight 8
- `runtime::platform::perform::fn → text::zendo_dir::fn` (uses), weight 8
- `runtime::platform::services::Services → agent::fn` (uses), weight 8
- `runtime::platform::services::Services → agent::AgentHandle` (has, uses), weight 8
- `runtime::platform::services::Services → session::Resume` (uses), weight 8
- `runtime::platform::sources_polled::fn → procs::fn` (uses), weight 8
- `runtime::platform::sources_polled::BoardEye → board::beats::Beat` (uses), weight 8
- `runtime::platform::sources_polled::BoardEye → board::journal::Journal` (uses), weight 8
- `runtime::platform::sources_polled::BoardEye → board::fn` (uses), weight 8
- `runtime::platform::syntax_load::fn → setup::config::paths::fn` (uses), weight 8
- `runtime::platform::syntax_load::fn → text::highlight::Config` (uses), weight 8
- `runtime::platform::syntax_load::fn → text::syntaxes::fn` (uses), weight 8
- `runtime::platform::syntax_load::Loader → text::highlight::Config` (has, uses), weight 8
- `runtime::platform::terminal::fn → core::app::step::fn` (uses), weight 8
- `runtime::platform::terminal::fn → core::app::sub::fn` (uses), weight 8
- `runtime::platform::terminal::fn → core::app::wake::fn` (uses), weight 8
- `runtime::platform::terminal::effects::fn → text::osc52::fn` (uses), weight 8
- `runtime::platform::terminal::frame::fn → core::app::fit::fn` (uses), weight 8
- `runtime::platform::terminal::input::fn → keys::event::KeyCode` (uses), weight 8
- `runtime::platform::terminal::input::fn → keys::event::MediaKeyCode` (uses), weight 8
- `runtime::platform::terminal::input::fn → keys::event::ModifierKeyCode` (uses), weight 8
- `runtime::platform::terminal::input::fn → keys::event::KeyEventKind` (uses), weight 8
- `runtime::platform::terminal::input::fn → keys::event::KeyEvent` (uses), weight 8
- `runtime::platform::terminal::input::fn → keys::modifiers::KeyModifiers` (uses), weight 8
- `runtime::platform::terminal::input::fn → keys::mouse::MouseEvent` (uses), weight 8
- `runtime::platform::terminal::input::fn → keys::mouse::MouseEventKind` (uses), weight 8
- `runtime::platform::terminal::input::fn → keys::mouse::MouseButton` (uses), weight 8
- `runtime::platform::terminal::modes::fn → core::ui::caret::fn` (uses), weight 8
- `runtime::platform::terminal::panic::fn → atomic::fn` (uses), weight 8
- `runtime::platform::terminal::start::fn → atomic::lock::fn` (uses), weight 8
- `runtime::platform::terminal::start::Start → setup::sync::syncer::Syncer` (has), weight 8
- `runtime::platform::terminal::start::Start → telemetry::Telemetry` (has), weight 8
- `runtime::platform::tree_git::fn → atomic::in_place::fn` (uses), weight 8
- `runtime::platform::tree_git::fn → docs::tree::fn` (uses), weight 8
- `runtime::platform::tree_git::fn → setup::sync::git::fn` (uses), weight 8
- `runtime::platform::tree_git_submodule::fn → setup::sync::git::fn` (uses), weight 8
- `runtime::platform::tree_walk::Walk → atomic::in_place::fn` (uses), weight 8
- `runtime::platform::tree_walk::Walk → docs::tree::fn` (uses), weight 8
- `runtime::platform::tree_watch::fn → docs::tree::fn` (uses), weight 8
- `runtime::platform::tree_watch::Known → docs::tree::fn` (uses), weight 8
- `runtime::platform::write_locked::fn → atomic::in_place::Locked` (uses), weight 8
- `runtime::platform::write_locked::fn → atomic::in_place::Step` (uses), weight 8
- `runtime::platform::write_locked::fn → atomic::lock::fn` (uses), weight 8
- `runtime::screen::perform_fonts::fn → setup::fonts::catalog::fn` (uses), weight 8
- `runtime::screen::perform_fonts::fn → setup::fonts::fn` (uses), weight 8
- `runtime::screen::perform_fonts::fn → setup::fonts::recipe::Recipes` (uses), weight 8
- `runtime::screen::perform_fonts::fn → setup::fonts::recipe::fn` (uses), weight 8
- `runtime::screen::perform_fonts::fn → setup::fonts::recipe::System` (uses), weight 8
- `runtime::screen::pointer::Mouse → keys::mouse::MouseEventKind` (uses), weight 8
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
- `setup::config::fn → core::shared::profile::Profile` (uses), weight 8
- `setup::config::fn → core::shared::profile::fn` (uses), weight 8
- `setup::config::fn → core::shared::setting::Setting` (uses), weight 8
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
- `setup::doctor::agent_checks::fn → agent::fn` (uses), weight 8
- `setup::doctor::agent_checks::fn → agent::AgentHandle` (uses), weight 8
- `setup::doctor::agent_checks::fn → core::shared::agent::Cmd` (uses), weight 8
- `setup::doctor::agent_checks::fn → core::shared::agent::Event` (uses), weight 8
- `setup::doctor::agent_checks::fn → core::shared::profile::Kind` (uses), weight 8
- `setup::doctor::agent_checks::fn → core::shared::profile::Profile` (uses), weight 8
- `setup::doctor::agent_checks::fn → core::shared::profile::fn` (uses), weight 8
- `setup::doctor::agent_checks::fn → keys::pane::Pane` (uses), weight 8
- `setup::doctor::checks::fn → core::shared::structure::Structure` (uses), weight 8
- `setup::doctor::checks::fn → docs::structure::fn` (uses), weight 8
- `setup::doctor::checks::fn → lsp::programs::System` (uses), weight 8
- `setup::doctor::checks::fn → repo::fn` (uses), weight 8
- `setup::doctor::checks::fn → runtime::media::music::fn` (uses), weight 8
- `setup::doctor::checks::fn → runtime::platform::syntax_load::fn` (uses), weight 8
- `setup::doctor::claude_task::fn → agent::fn` (uses), weight 8
- `setup::doctor::claude_task::fn → core::shared::agent::Cmd` (uses), weight 8
- `setup::doctor::claude_task::fn → core::shared::agent::Event` (uses), weight 8
- `setup::doctor::codex_hooks::fn → text::answers::fn` (uses), weight 8
- `setup::doctor::fix::fn → atomic::update::fn` (uses), weight 8
- `setup::doctor::fix::fn → atomic::fn` (uses), weight 8
- `setup::doctor::fix::fn → docs::delta::fn` (uses), weight 8
- `setup::doctor::fix::fn → docs::structure::check::fn` (uses), weight 8
- `setup::doctor::fix::fn → docs::structure::fn` (uses), weight 8
- `setup::doctor::fix::Problem → docs::structure::check::Issue` (has), weight 8
- `setup::doctor::fonts::fn → core::shared::profile::Kind` (uses), weight 8
- `setup::doctor::fonts::fn → core::shared::profile::fn` (uses), weight 8
- `setup::doctor::fonts::fn → keys::pane::Pane` (uses), weight 8
- `setup::doctor::fonts::fn → text::answers::fn` (uses), weight 8
- `setup::doctor::lsp::Found → core::shared::lsp::choice::Choice` (has), weight 8
- `setup::doctor::lsp::Found → core::shared::lsp::entry::Language` (has), weight 8
- `setup::doctor::lsp::fn → core::shared::lsp::choice::Choice` (uses), weight 8
- `setup::doctor::lsp::fn → core::shared::lsp::entry::fn` (uses), weight 8
- `setup::doctor::lsp::fn → lsp::programs::Server` (uses), weight 8
- `setup::doctor::lsp::fn → lsp::programs::Programs` (uses), weight 8
- `setup::doctor::lsp_place::Place → core::shared::agent_env::Sources` (has, uses), weight 8
- `setup::doctor::lsp_place::Place → core::shared::lsp::entry::Language` (uses), weight 8
- `setup::doctor::lsp_place::Place → lsp::detect::fn` (uses), weight 8
- `setup::doctor::Paths → core::shared::agent_env::AgentEnv` (has), weight 8
- `setup::doctor::fn → core::shared::profile::Kind` (uses), weight 8
- `setup::doctor::fn → core::shared::profile::fn` (uses), weight 8
- `setup::doctor::off::fn → text::answers::fn` (uses), weight 8
- `setup::doctor::project::fn → atomic::update::fn` (uses), weight 8
- `setup::doctor::project::fn → core::shared::profile::Kind` (uses), weight 8
- `setup::doctor::project::fn → core::shared::profile::fn` (uses), weight 8
- `setup::doctor::project::fn → core::shared::structure::Structure` (uses), weight 8
- `setup::doctor::project::fn → lsp::programs::System` (uses), weight 8
- `setup::doctor::project::fn → repo::fn` (uses), weight 8
- `setup::doctor::release::fn → core::machine::version::fn` (uses), weight 8
- `setup::doctor::settings::fn → core::shared::profile::Kind` (uses), weight 8
- `setup::doctor::settings::fn → core::shared::profile::Profile` (uses), weight 8
- `setup::doctor::settings::fn → core::shared::profile::fn` (uses), weight 8
- `setup::doctor::setup::fn → core::shared::notes_repo::NotesRepo` (uses), weight 8
- `setup::doctor::setup::fn → core::shared::profile::fn` (uses), weight 8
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
- `text::code::themed::fn → core::shared::theme::Theme` (uses), weight 8
- `text::field::Field → keys::event::KeyCode` (uses), weight 8
- `text::find_member::fn → core::shared::find_rules::Verdict` (uses), weight 8
- `text::find_member::fn → core::shared::find_rules::FindRules` (uses), weight 8
- `text::ink::Hue → core::shared::ink::fn` (uses), weight 8
- `text::ink::Hue → core::shared::theme::fn` (uses), weight 8
- `text::ink::Ink → core::shared::theme::Theme` (uses), weight 8
- `text::ink::Row → core::shared::theme::Theme` (uses), weight 8
- `text::markdown::Rendered → core::shared::ink::fn` (uses), weight 8
- `text::markdown::Rendered → core::shared::theme::Theme` (uses), weight 8
- `text::markdown::themed::fn → core::shared::ink::fn` (uses), weight 8
- `text::markdown::themed::fn → core::shared::theme::Theme` (uses), weight 8
- `text::select::Selection → keys::modifiers::KeyModifiers` (uses), weight 8
- `text::session_ids::fn → core::shared::fn` (uses), weight 8
- `text::terminal::fn → core::shared::fn` (uses), weight 8
- `text::terminal::fn → keys::event::KeyCode` (uses), weight 8
- `text::terminal::fn → keys::mouse::MouseEventKind` (uses), weight 8
- `text::terminal::fn → keys::mouse::MouseButton` (uses), weight 8

### `graph_core_cross_edges`

- `core::app::after::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::app::attention::fn → core::agent::side_chats::SideChats` (reads), weight 9
- `core::app::background::fn → core::agent::transcript::thread::Thread` (reads, uses), weight 9
- `core::app::background::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::app::board_deliver::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::app::board_deliver::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::branch::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::branch::fn → core::docs::tree::view::View` (reads), weight 9
- `core::app::chat::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::app::chat::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::chat_keys::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::app::chat::prompt::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::app::chat::prompt::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::chat_view::ChatView → core::agent::transcript::threads::Threads` (reads, uses), weight 9
- `core::app::chat_view::fn → core::agent::transcript::threads::Threads` (reads, uses), weight 9
- `core::app::cli::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::app::cli::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::cli::fn → core::docs::writes::Writes` (reads), weight 9
- `core::app::code_nav::comments::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::code_nav::hover::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::code_nav::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::code_nav::occurrences::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::code_nav::search::fn → core::docs::find::view::View` (reads), weight 9
- `core::app::code_nav::search::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::conflict::fn → core::docs::conflicts::view::View` (reads), weight 9
- `core::app::conflict::fn → core::docs::writes::view::View` (reads), weight 9
- `core::app::conflict::fn → core::docs::writes::Writes` (reads), weight 9
- `core::app::count::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::app::count::fn → core::docs::find::view::View` (reads), weight 9
- `core::app::decor_ask::fn → core::docs::find::view::View` (reads), weight 9
- `core::app::delta::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::events::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::app::field_keys::fn → core::docs::tree::view::View` (reads), weight 9
- `core::app::files::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::files_open::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::find::fn → core::docs::find::view::View` (reads), weight 9
- `core::app::find::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::fit::chat::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::app::fit::model::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::forks::io::fn → core::agent::side_chats::SideChats` (reads), weight 9
- `core::app::forks::fn → core::agent::side_chats::SideChats` (reads), weight 9
- `core::app::chat_view::frozen::Kept → core::agent::transcript::frozen::Frozen` (has, reads, uses), weight 9
- `core::app::info::fn → core::agent::side_chats::SideChats` (reads), weight 9
- `core::app::info::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::input::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::input::fn → core::docs::tree::view::View` (reads), weight 9
- `core::app::jumps::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::jumps::fn → core::docs::tabs::history::Went` (reads), weight 9
- `core::app::link_open::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::lsp::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::new::loaded::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::note_tabs::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::note_tabs::fn → core::docs::tabs::Tabs` (reads, uses), weight 9
- `core::app::note_tabs::fn → core::docs::tabs::View` (reads, uses), weight 9
- `core::app::overlays::fn → core::docs::conflicts::view::View` (reads), weight 9
- `core::app::overlays::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::questions::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::app::read::large::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::selection::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::shown::fn → core::agent::transcript::lay::ItemInks` (reads, uses), weight 9
- `core::app::side_chat::fn → core::agent::side_chats::SideChats` (reads), weight 9
- `core::app::side_chat::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::app::side_chat::keys::fn → core::agent::side_chats::SideChats` (reads), weight 9
- `core::app::side_info::fn → core::agent::side_chats::SideChats` (reads), weight 9
- `core::app::spec::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::app::spec::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::steps::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::app::steps::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::note_tabs::colors::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::note_tabs::colors::fn → core::docs::tree::view::View` (reads), weight 9
- `core::app::chip_keys::tools::fn → core::agent::side_chats::SideChats` (reads), weight 9
- `core::app::chip_keys::tools::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::tree::fn → core::docs::tree::view::View` (reads), weight 9
- `core::app::version::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::wake::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::app::wake::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::wake::fn → core::docs::tree::view::View` (reads), weight 9
- `core::app::work::fn → core::docs::find::view::View` (reads), weight 9
- `core::app::work::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::work::meta::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::work::names::fn → core::agent::names::Names` (reads), weight 9
- `core::app::work::names::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::app::work::recap::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::work::review::fn → core::agent::jobs::Jobs` (reads), weight 9
- `core::app::work::review::fn → core::agent::reviews::Reviews` (reads), weight 9
- `core::app::work::review::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::work::title::fn → core::agent::titles::Titles` (reads), weight 9
- `core::app::worktree::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::app::worktree::fn → core::docs::tree::view::View` (reads), weight 9
- `core::app::write_large::fn → core::docs::library::view::View` (reads), weight 9
- `core::ui::chat::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::ui::chat_input::fn → core::docs::library::view::View` (reads), weight 9
- `core::ui::conflict::fn → core::docs::conflicts::view::View` (reads), weight 9
- `core::ui::conflict::fn → core::docs::conflicts::view::Window` (reads), weight 9
- `core::ui::delta_pane::fn → core::docs::library::view::View` (reads), weight 9
- `core::ui::delta_pane::fn → core::docs::work::base::Base` (reads), weight 9
- `core::ui::delta_pane::fn → core::docs::work::view::View` (reads), weight 9
- `core::ui::find::fn → core::docs::find::view::View` (reads), weight 9
- `core::ui::find::fn → core::docs::find::view::Row` (reads, uses), weight 9
- `core::ui::find_query::fn → core::docs::find::view::View` (reads), weight 9
- `core::ui::find_symbols::fn → core::docs::find::view::View` (reads), weight 9
- `core::ui::layout::fn → core::docs::library::view::View` (reads), weight 9
- `core::ui::layout::fn → core::docs::work::view::View` (reads), weight 9
- `core::ui::read::fn → core::docs::library::view::View` (reads), weight 9
- `core::ui::read_plan::fn → core::docs::library::view::View` (reads), weight 9
- `core::ui::review::fn → core::agent::jobs::Jobs` (reads), weight 9
- `core::ui::review::fn → core::agent::reviews::Reviews` (reads), weight 9
- `core::ui::side_tabs::fn → core::agent::side_chats::SideChats` (reads), weight 9
- `core::ui::side_tabs::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::ui::status::fn → core::docs::find::view::View` (reads), weight 9
- `core::ui::status::fn → core::docs::library::view::View` (reads), weight 9
- `core::ui::status::fn → core::docs::work::view::View` (reads), weight 9
- `core::ui::tree::fn → core::docs::library::view::View` (reads), weight 9
- `core::ui::tree::fn → core::docs::tree::view::View` (reads, uses), weight 9
- `core::ui::tree_strip::fn → core::docs::tree::view::View` (reads), weight 9
- `core::agent::lift::fn → core::agent::chat_input::composer::composer_edit::EditOut` (uses), weight 6
- `core::agent::lift::fn → core::agent::chat_input::composer::composer_msg::Out` (uses), weight 6
- `core::agent::Agent → core::agent::chat_input::composer::composer_msg::Msg` (uses), weight 6
- `core::agent::Msg → core::agent::chat_input::composer::composer_edit::EditMsg` (uses), weight 6
- `core::agent::Msg → core::agent::chat_input::composer::composer_msg::Msg` (uses), weight 6
- `core::agent::Msg → core::agent::chat_input::composer::window::Msg` (uses), weight 6
- `core::agent::out::InputOut → core::agent::chat_input::composer::at::AtKey` (has), weight 6
- `core::app::after::fn → core::agent::transcript::lay::after::fn` (uses), weight 6
- `core::app::after::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::at_keys::fn → core::agent::chat_input::composer::composer_msg::Msg` (uses), weight 6
- `core::app::attention::fn → core::agent::terms_io::Msg` (uses), weight 6
- `core::app::background::fn → core::agent::transcript::thread::fn` (uses), weight 6
- `core::app::background::fn → core::agent::transcript::Msg` (uses), weight 6
- `core::app::board_deliver::fn → core::agent::side_chats::names::fn` (uses), weight 6
- `core::app::board_deliver::fn → core::agent::terms_io::Msg` (uses), weight 6
- `core::app::board_deliver::fn → core::agent::transcript::Msg` (uses), weight 6
- `core::app::branch::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::chat::fn → core::agent::terms_io::Msg` (uses), weight 6
- `core::app::chat::fn → core::docs::editor::kinds::Mode` (uses), weight 6
- `core::app::chat::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::chat::fn → core::docs::editor::Msg` (uses), weight 6
- `core::app::chat::asks::fn → core::agent::side_chats::names::fn` (uses), weight 6
- `core::app::chat::asks::fn → core::agent::transcript::Msg` (uses), weight 6
- `core::app::chat::inputs::fn → core::agent::chat_input::composer::chips::fn` (uses), weight 6
- `core::app::chat::inputs::fn → core::agent::chat_input::composer::composer_msg::Msg` (uses), weight 6
- `core::app::chat::inputs::fn → core::agent::chat_input::pane::Msg` (uses), weight 6
- `core::app::chat_keys::fn → core::agent::chat_input::composer::composer_edit::EditMsg` (uses), weight 6
- `core::app::chat_keys::fn → core::agent::chat_input::composer::composer_msg::Msg` (uses), weight 6
- `core::app::chat_keys::fn → core::agent::side_chats::names::fn` (uses), weight 6
- `core::app::chat_keys::fn → core::agent::transcript::Msg` (uses), weight 6
- `core::app::chat_keys::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::chat_keys::fn → core::docs::editor::Msg` (uses), weight 6
- `core::app::chat::prompt::fn → core::agent::transcript::thread::fn` (uses), weight 6
- `core::app::chat::prompt::fn → core::agent::transcript::thread::Thread` (uses), weight 6
- `core::app::chat::prompt::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::chat_view::settle::Then → core::agent::transcript::laid::RowPlace` (has), weight 6
- `core::app::chat_view::ChatView → core::agent::transcript::laid::RowPlace` (has, uses), weight 6
- `core::app::chat_view::ChatView → core::agent::transcript::laid::follow::fn` (uses), weight 6
- `core::app::chip_keys::fn → core::agent::chat_input::composer::chip_view::chip_rows::ChipMove` (uses), weight 6
- `core::app::chip_keys::fn → core::agent::chat_input::composer::window::Msg` (uses), weight 6
- `core::app::cli::fn → core::agent::chat_input::composer::chips::fn` (uses), weight 6
- `core::app::cli::fn → core::agent::chat_input::composer::fn` (uses), weight 6
- `core::app::cli::fn → core::agent::hold::Msg` (uses), weight 6
- `core::app::cli::fn → core::agent::side_chats::names::fn` (uses), weight 6
- `core::app::cli::fn → core::agent::terms_io::Msg` (uses), weight 6
- `core::app::cli::fn → core::agent::transcript::Msg` (uses), weight 6
- `core::app::cli::forks::fn → core::agent::side_chats::names::fn` (uses), weight 6
- `core::app::cli::forks::fn → core::agent::terms_io::Msg` (uses), weight 6
- `core::app::cli::forks::fn → core::agent::transcript::thread::fn` (uses), weight 6
- `core::app::cli::forks::fn → core::agent::transcript::Msg` (uses), weight 6
- `core::app::cmd::Cmd → core::agent::chat_input::cmd::Cmd` (uses), weight 6
- `core::app::code_nav::comments::fn → core::docs::editor::geometry::notes::Comments` (uses), weight 6
- `core::app::code_nav::comments::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::code_nav::comments::fn → core::docs::editor::Msg` (uses), weight 6
- `core::app::code_nav::hover::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::code_nav::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::code_nav::fn → core::docs::editor::Msg` (uses), weight 6
- `core::app::code_nav::occurrences::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::cli::codex_hooks::fn → core::agent::terms_io::Msg` (uses), weight 6
- `core::app::conflict::fn → core::docs::conflicts::explain::Light` (uses), weight 6
- `core::app::conflict::fn → core::docs::conflicts::Side` (uses), weight 6
- `core::app::conflict::fn → core::docs::conflicts::Msg` (uses), weight 6
- `core::app::conflict::fn → core::docs::writes::msg::Msg` (uses), weight 6
- `core::app::cursor_map::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::cursor_map::fn → core::docs::editor::read::Msg` (uses), weight 6
- `core::app::cursor_map::fn → core::docs::editor::Msg` (uses), weight 6
- `core::app::date_keys::fn → core::docs::editor::Msg` (uses), weight 6
- `core::app::date_keys::fn → core::docs::editor::Out` (uses), weight 6
- `core::app::decor_ask::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::delta::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::delta::fn → core::docs::work::msg::Msg` (uses), weight 6
- `core::app::events::fn → core::agent::chat_input::composer::composer_msg::Msg` (uses), weight 6
- `core::app::events::fn → core::agent::hold::Msg` (uses), weight 6
- `core::app::events::fn → core::agent::jobs::Msg` (uses), weight 6
- `core::app::events::fn → core::agent::side_chats::names::fn` (uses), weight 6
- `core::app::events::fn → core::agent::transcript::Msg` (uses), weight 6
- `core::app::events::fn → core::docs::editor::Msg` (uses), weight 6
- `core::app::events::said::fn → core::agent::hold::fn` (uses), weight 6
- `core::app::events::said::fn → core::agent::jobs::Out` (uses), weight 6
- `core::app::field_keys::fn → core::docs::editor::Msg` (uses), weight 6
- `core::app::files::fn → core::agent::titles::fn` (uses), weight 6
- `core::app::files::fn → core::docs::editor::kinds::Mode` (uses), weight 6
- `core::app::files::fn → core::docs::editor::read::Msg` (uses), weight 6
- `core::app::files::fn → core::docs::editor::Msg` (uses), weight 6
- `core::app::files::fn → core::docs::editor::Out` (uses), weight 6
- `core::app::files_apply::fn → core::docs::editor::Out` (uses), weight 6
- `core::app::files_apply::moves::fn → core::agent::titles::Msg` (uses), weight 6
- `core::app::files_apply::moves::fn → core::agent::transcript::Msg` (uses), weight 6
- `core::app::files_apply::moves::fn → core::docs::logs::Msg` (uses), weight 6
- `core::app::files_apply::moves::fn → core::docs::writes::msg::Msg` (uses), weight 6
- `core::app::files::news::fn → core::agent::hold::Msg` (uses), weight 6
- `core::app::files::news::fn → core::agent::jobs::Msg` (uses), weight 6
- `core::app::files::news::fn → core::agent::recaps::Msg` (uses), weight 6
- `core::app::files::news::fn → core::docs::library::msg::News` (uses), weight 6
- `core::app::files::news::fn → core::docs::writes::msg::Msg` (uses), weight 6
- `core::app::files::news::fn → core::docs::writes::msg::Out` (uses), weight 6
- `core::app::files_open::fn → core::agent::chat_input::composer::window::Msg` (uses), weight 6
- `core::app::files_open::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::files_open::fn → core::docs::editor::read::Msg` (uses), weight 6
- `core::app::files_open::fn → core::docs::editor::reader_place::TextPlace` (uses), weight 6
- `core::app::find::fn → core::agent::hold::Msg` (uses), weight 6
- `core::app::find::fn → core::agent::terms_io::Msg` (uses), weight 6
- `core::app::find::fn → core::docs::editor::kinds::Mode` (uses), weight 6
- `core::app::find::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::find::fn → core::docs::editor::Msg` (uses), weight 6
- `core::app::find::fn → core::docs::find::msg::Msg` (uses), weight 6
- `core::app::find::fn → core::docs::find::msg::Out` (uses), weight 6
- `core::app::fit::fn → core::agent::terms_io::Msg` (uses), weight 6
- `core::app::fit::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::fit::fn → core::docs::editor::read::Msg` (uses), weight 6
- `core::app::fit::fn → core::docs::editor::Msg` (uses), weight 6
- `core::app::fit::chat::fn → core::agent::transcript::laid::follow::fn` (uses), weight 6
- `core::app::fit::chat::fn → core::agent::transcript::Msg` (uses), weight 6
- `core::app::fit::chat::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::fit::model::fn → core::docs::editor::geometry::Body` (uses), weight 6
- `core::app::fit::model::fn → core::docs::editor::geometry::Change` (uses), weight 6
- `core::app::fit::model::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::fit::model::fn → core::docs::editor::Msg` (uses), weight 6
- `core::app::fit::place::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::fit::place::fn → core::docs::editor::read::Msg` (uses), weight 6
- `core::app::float::fn → core::docs::editor::Msg` (uses), weight 6
- `core::app::forks::io::Then → core::agent::side_chats::names::fn` (uses), weight 6
- `core::app::forks::io::fn → core::agent::chat_input::composer::composer_msg::Msg` (uses), weight 6
- `core::app::forks::io::fn → core::agent::side_chats::fn` (uses), weight 6
- `core::app::forks::io::fn → core::agent::side_chats::Msg` (uses), weight 6
- `core::app::forks::fn → core::agent::chat_input::composer::composer_msg::Msg` (uses), weight 6
- `core::app::forks::fn → core::agent::side_chats::names::fn` (uses), weight 6
- `core::app::forks::fn → core::agent::side_chats::Msg` (uses), weight 6
- `core::app::forks::fn → core::agent::transcript::thread::fn` (uses), weight 6
- `core::app::forks::fn → core::agent::transcript::Msg` (uses), weight 6
- `core::app::fresh::fn → core::agent::transcript::thread::fn` (uses), weight 6
- `core::app::fresh::fn → core::agent::transcript::Msg` (uses), weight 6
- `core::app::chat_view::frozen::Kept → core::agent::transcript::frozen::Msg` (uses), weight 6
- `core::app::chat_view::frozen::Kept → core::agent::transcript::thread::Thread` (uses), weight 6
- `core::app::hold::fn → core::agent::hold::Msg` (uses), weight 6
- `core::app::info::fn → core::agent::chat_input::composer::composer_msg::Msg` (uses), weight 6
- `core::app::info::fn → core::agent::transcript::thread::fn` (uses), weight 6
- `core::app::info::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::input::fn → core::agent::chat_input::composer::composer_msg::Msg` (uses), weight 6
- `core::app::input::fn → core::agent::jobs::Msg` (uses), weight 6
- `core::app::input::fn → core::agent::recaps::Msg` (uses), weight 6
- `core::app::input::fn → core::agent::terms_io::Msg` (uses), weight 6
- `core::app::input::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::jumps::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::jumps::fn → core::docs::tabs::SessionMsg` (uses), weight 6
- `core::app::jumps::fn → core::docs::tabs::Out` (uses), weight 6
- `core::app::library::fn → core::docs::library::msg::Msg` (uses), weight 6
- `core::app::library::fn → core::docs::library::out::Out` (uses), weight 6
- `core::app::library_said::fn → core::docs::library::out::Out` (uses), weight 6
- `core::app::link_open::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::link_open::fn → core::docs::editor::read::Msg` (uses), weight 6
- `core::app::mouse::fn → core::agent::jobs::Msg` (uses), weight 6
- `core::app::mouse::fn → core::agent::recaps::Msg` (uses), weight 6
- `core::app::mouse::fn → core::agent::terms_io::Msg` (uses), weight 6
- `core::app::mouse::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::mouse::fn → core::docs::editor::read::Msg` (uses), weight 6
- `core::app::mouse::buttons::fn → core::agent::terms_io::Msg` (uses), weight 6
- `core::app::mouse::clicks::fn → core::agent::chat_input::composer::chip_view::chip_rows::ChipMove` (uses), weight 6
- `core::app::mouse::clicks::fn → core::agent::chat_input::composer::window::Msg` (uses), weight 6
- `core::app::new::fn → core::agent::jobs::Msg` (uses), weight 6
- `core::app::new::fn → core::agent::recaps::Msg` (uses), weight 6
- `core::app::new::loaded::fn → core::agent::chat_input::pane::Msg` (uses), weight 6
- `core::app::new::loaded::fn → core::docs::logs::Msg` (uses), weight 6
- `core::app::note_tabs::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::note_tabs::fn → core::docs::tabs::Msg` (uses), weight 6
- `core::app::note_tabs::fn → core::docs::tabs::SessionMsg` (uses), weight 6
- `core::app::note_tabs::fn → core::docs::tabs::Out` (uses), weight 6
- `core::app::questions::fn → core::agent::transcript::ask::Choice` (uses), weight 6
- `core::app::questions::fn → core::agent::transcript::thread::Thread` (uses), weight 6
- `core::app::questions::fn → core::agent::transcript::Msg` (uses), weight 6
- `core::app::read::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::read::fn → core::docs::editor::read::Msg` (uses), weight 6
- `core::app::read::fn → core::docs::editor::Msg` (uses), weight 6
- `core::app::read::fn → core::docs::editor::Out` (uses), weight 6
- `core::app::read::large::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::read::large::fn → core::docs::large::registry::Msg` (uses), weight 6
- `core::app::say::fn → core::agent::chat_input::composer::composer_msg::Msg` (uses), weight 6
- `core::app::say::fn → core::docs::editor::kinds::Say` (uses), weight 6
- `core::app::say::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::say::fn → core::docs::editor::read::Msg` (uses), weight 6
- `core::app::say::fn → core::docs::editor::Msg` (uses), weight 6
- `core::app::selection::fn → core::agent::chat_input::composer::composer_msg::Msg` (uses), weight 6
- `core::app::selection::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::selection::fn → core::docs::editor::read::Msg` (uses), weight 6
- `core::app::selection::copy::fn → core::docs::editor::Msg` (uses), weight 6
- `core::app::selection::copy::fn → core::docs::editor::Out` (uses), weight 6
- `core::app::shown::Shown → core::agent::transcript::laid::RowPlace` (uses), weight 6
- `core::app::shown::Shown → core::agent::transcript::laid::Laid` (has, uses), weight 6
- `core::app::shown::Shown → core::agent::transcript::lay::fn` (uses), weight 6
- `core::app::shown::Shown → core::agent::transcript::lay::ItemInks` (uses), weight 6
- `core::app::shown::Shown → core::agent::transcript::lay::after::fn` (uses), weight 6
- `core::app::shown::Shown → core::agent::transcript::lay::steps::fn` (uses), weight 6
- `core::app::shown::Shown → core::docs::editor::geometry::map::fn` (uses), weight 6
- `core::app::side_chat::fn → core::agent::chat_input::composer::chips::fn` (uses), weight 6
- `core::app::side_chat::fn → core::agent::chat_input::composer::fn` (uses), weight 6
- `core::app::side_chat::fn → core::agent::chat_input::composer::composer_msg::Msg` (uses), weight 6
- `core::app::side_chat::fn → core::agent::side_chats::names::fn` (uses), weight 6
- `core::app::side_chat::fn → core::agent::side_chats::fn` (uses), weight 6
- `core::app::side_chat::fn → core::agent::side_chats::Msg` (uses), weight 6
- `core::app::side_chat::fn → core::agent::transcript::thread::fn` (uses), weight 6
- `core::app::side_chat::fn → core::agent::transcript::Msg` (uses), weight 6
- `core::app::side_chat::keys::fn → core::agent::side_chats::names::fn` (uses), weight 6
- `core::app::side_chat::keys::fn → core::agent::side_chats::Msg` (uses), weight 6
- `core::app::side_info::fn → core::agent::side_chats::names::fn` (uses), weight 6
- `core::app::side_info::fn → core::agent::transcript::thread::fn` (uses), weight 6
- `core::app::spec::fn → core::agent::chat_input::composer::composer_msg::Msg` (uses), weight 6
- `core::app::spec::fn → core::agent::terms_io::Msg` (uses), weight 6
- `core::app::spec::fn → core::agent::titles::Msg` (uses), weight 6
- `core::app::spec::fn → core::agent::transcript::thread::fn` (uses), weight 6
- `core::app::spec::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::step::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::steps::fn → core::agent::chat_input::composer::composer_msg::Msg` (uses), weight 6
- `core::app::steps::fn → core::agent::transcript::Msg` (uses), weight 6
- `core::app::syntax_question::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::note_tabs::colors::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::note_tabs::colors::fn → core::docs::tabs::whose::Whose` (uses), weight 6
- `core::app::note_tabs::colors::fn → core::docs::tabs::whose::Files` (uses), weight 6
- `core::app::note_tabs::colors::fn → core::docs::tabs::whose::Msg` (uses), weight 6
- `core::app::note_tabs::colors::fn → core::docs::tabs::SessionMsg` (uses), weight 6
- `core::app::tasks::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::tasks::fn → core::docs::editor::Msg` (uses), weight 6
- `core::app::terminal::fn → core::agent::chat_input::composer::composer_msg::Msg` (uses), weight 6
- `core::app::terminal::fn → core::agent::terms_io::Msg` (uses), weight 6
- `core::app::terminal::fn → core::docs::editor::kinds::Mode` (uses), weight 6
- `core::app::terminal::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::terminal::fn → core::docs::editor::Msg` (uses), weight 6
- `core::app::terminal_mouse::fn → core::agent::terms_io::Msg` (uses), weight 6
- `core::app::chip_keys::tools::fn → core::agent::chat_input::composer::tools::Msg` (uses), weight 6
- `core::app::chip_keys::tools::fn → core::agent::chat_input::composer::window::Msg` (uses), weight 6
- `core::app::chip_keys::tools::fn → core::agent::transcript::thread::fn` (uses), weight 6
- `core::app::chip_keys::tools::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::transcript_keys::fn → core::agent::chat_input::composer::composer_msg::Msg` (uses), weight 6
- `core::app::chat_view::transcript::places::Places → core::agent::transcript::laid::RowPlace` (has), weight 6
- `core::app::tree::fn → core::docs::tree::msg::Msg` (uses), weight 6
- `core::app::tree::fn → core::docs::tree::msg::Out` (uses), weight 6
- `core::app::undo::fn → core::agent::chat_input::composer::composer_msg::Msg` (uses), weight 6
- `core::app::undo::fn → core::docs::editor::Msg` (uses), weight 6
- `core::app::undo::fn → core::docs::editor::Out` (uses), weight 6
- `core::app::undo::fn → core::docs::writes::msg::Msg` (uses), weight 6
- `core::app::undo::fn → core::docs::writes::msg::Out` (uses), weight 6
- `core::app::wake::fn → core::agent::chat_input::pane::Msg` (uses), weight 6
- `core::app::wake::fn → core::agent::hold::fn` (uses), weight 6
- `core::app::wake::fn → core::agent::transcript::lay::after::fn` (uses), weight 6
- `core::app::watch_limit::fn → core::agent::terms_io::Msg` (uses), weight 6
- `core::app::work::fn → core::agent::chat_input::composer::composer_msg::Msg` (uses), weight 6
- `core::app::work::fn → core::agent::jobs::Msg` (uses), weight 6
- `core::app::work::fn → core::agent::recaps::Msg` (uses), weight 6
- `core::app::work::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::work::fn → core::docs::work::msg::Msg` (uses), weight 6
- `core::app::work::fn → core::docs::work::msg::Out` (uses), weight 6
- `core::app::work::meta::fn → core::agent::jobs::job::RecapJob` (uses), weight 6
- `core::app::work::meta::fn → core::agent::jobs::Msg` (uses), weight 6
- `core::app::work::meta::fn → core::agent::meta::fn` (uses), weight 6
- `core::app::work::meta::fn → core::agent::meta::Msg` (uses), weight 6
- `core::app::work::meta::fn → core::agent::meta::Meta` (uses), weight 6
- `core::app::work::names::fn → core::agent::names::fn` (uses), weight 6
- `core::app::work::names::fn → core::agent::names::Msg` (uses), weight 6
- `core::app::work::names::fn → core::agent::names::Out` (uses), weight 6
- `core::app::work::names::fn → core::agent::transcript::thread::fn` (uses), weight 6
- `core::app::work::names::fn → core::agent::transcript::Msg` (uses), weight 6
- `core::app::work::recap::fn → core::agent::jobs::job::RecapJob` (uses), weight 6
- `core::app::work::recap::fn → core::agent::jobs::Msg` (uses), weight 6
- `core::app::work::recap::fn → core::agent::recaps::Msg` (uses), weight 6
- `core::app::work::review::fn → core::agent::jobs::job::RecapJob` (uses), weight 6
- `core::app::work::review::fn → core::agent::jobs::Msg` (uses), weight 6
- `core::app::work::review::fn → core::agent::reviews::Review` (uses), weight 6
- `core::app::work::review::fn → core::agent::reviews::fn` (uses), weight 6
- `core::app::work::review::fn → core::agent::reviews::Msg` (uses), weight 6
- `core::app::work::review::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::work::title::fn → core::agent::meta::fn` (uses), weight 6
- `core::app::work::title::fn → core::agent::titles::fn` (uses), weight 6
- `core::app::work::title::fn → core::agent::titles::Msg` (uses), weight 6
- `core::app::work::title::fn → core::agent::titles::Out` (uses), weight 6
- `core::app::work::title::fn → core::docs::editor::Msg` (uses), weight 6
- `core::app::worktree::fn → core::agent::jobs::job::RecapJob` (uses), weight 6
- `core::app::worktree::fn → core::agent::jobs::Msg` (uses), weight 6
- `core::app::worktree::fn → core::agent::transcript::thread::fn` (uses), weight 6
- `core::app::write::fn → core::docs::editor::Msg` (uses), weight 6
- `core::app::write::fn → core::docs::editor::Out` (uses), weight 6
- `core::app::write_large::fn → core::docs::large::registry::Msg` (uses), weight 6
- `core::app::write_rows::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::write_rows::fn → core::docs::editor::Msg` (uses), weight 6
- `core::codenav::CodeNav → core::codenav::nav::comments::Msg` (uses), weight 6
- `core::codenav::CodeNav → core::codenav::nav::comments::Out` (uses), weight 6
- `core::codenav::CodeNav → core::codenav::nav::hover::Msg` (uses), weight 6
- `core::codenav::CodeNav → core::codenav::nav::hover::Out` (uses), weight 6
- `core::codenav::CodeNav → core::codenav::nav::occ::Msg` (uses), weight 6
- `core::codenav::CodeNav → core::codenav::nav::occ::Out` (uses), weight 6
- `core::codenav::msgs::Msg → core::codenav::nav::comments::Seen` (uses), weight 6
- `core::codenav::msgs::Msg → core::codenav::nav::comments::Msg` (uses), weight 6
- `core::codenav::msgs::Msg → core::codenav::nav::hover::Msg` (uses), weight 6
- `core::codenav::msgs::Msg → core::codenav::nav::occ::Msg` (uses), weight 6
- `core::codenav::msgs::fn → core::codenav::nav::hover::Msg` (uses), weight 6
- `core::ui::caret::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::ui::chat::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::ui::chip_view::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::ui::cli::fn → core::agent::transcript::thread::fn` (uses), weight 6
- `core::ui::conflict::fn → core::docs::conflicts::text::Row` (uses), weight 6
- `core::ui::conflict::fn → core::docs::conflicts::view::fn` (uses), weight 6
- `core::ui::find::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::ui::float::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::ui::frame::Frame → core::docs::editor::writer::pass::Pass` (has), weight 6
- `core::ui::layers::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::ui::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::ui::overlays::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::ui::screen::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::ui::status::fn → core::docs::library::prompt::FilePrompt` (uses), weight 6
- `core::ui::tab_row::fn → core::agent::transcript::lay::after::fn` (uses), weight 6
- `core::ui::tab_row::fn → core::docs::tabs::whose::Whose` (uses), weight 6
- `core::ui::thread_chips::themed::fn → core::agent::transcript::lay::chips::fn` (uses), weight 6
- `core::ui::write::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::ui::write::write_shown::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::agent::chat_input::pane::ChatPane → core::agent::chat_input::composer::Composer` (reads), weight 3
- `core::agent::chat_input::pane::ChatPane → core::agent::chat_input::composer::slash::Slash` (reads), weight 3
- `core::agent::Agent → core::agent::transcript::threads::Threads` (reads), weight 3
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
- `core::app::info::fn → core::docs::base_pick::BasePick` (reads), weight 3
- `core::app::info::fn → core::docs::Docs` (reads), weight 3
- `core::app::input::fn → core::agent::Agent` (reads), weight 3
- `core::app::input::fn → core::docs::Docs` (reads), weight 3
- `core::app::input::fn → core::screen::key_seq::KeySeq` (reads), weight 3
- `core::app::jumps::fn → core::docs::Docs` (reads), weight 3
- `core::app::link_open::fn → core::agent::Agent` (reads), weight 3
- `core::app::link_open::fn → core::docs::Docs` (reads), weight 3
- `core::app::lsp::fn → core::codenav::CodeNav` (reads), weight 3
- `core::app::lsp::fn → core::docs::Docs` (reads), weight 3
- `core::app::mouse::fn → core::agent::Agent` (reads), weight 3
- `core::app::new::loaded::fn → core::docs::Docs` (reads), weight 3
- `core::app::note_tabs::fn → core::docs::Docs` (reads), weight 3
- `core::app::overlays::fn → core::agent::Agent` (reads), weight 3
- `core::app::overlays::fn → core::docs::base_pick::BasePick` (reads), weight 3
- `core::app::overlays::fn → core::docs::Docs` (reads), weight 3
- `core::app::overlays::fn → core::machine::watch_limit::WatchLimit` (reads), weight 3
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
- `core::codenav::CodeNav → core::codenav::lsp::Lsp` (reads), weight 3
- `core::codenav::CodeNav → core::codenav::nav::View` (reads), weight 3
- `core::codenav::nav::Nav → core::codenav::nav::hover::Hover` (reads), weight 3
- `core::codenav::nav::Nav → core::codenav::nav::occ::Occ` (reads), weight 3
- `core::docs::cmd::Cmd → core::docs::conflicts::Cmd` (reads), weight 3
- `core::docs::cmd::Cmd → core::docs::library::msg::Cmd` (reads), weight 3
- `core::docs::library::Library → core::docs::library::peek::Peek` (reads), weight 3
- `core::docs::loads::fn → core::docs::library::Library` (reads), weight 3
- `core::docs::loads::fn → core::docs::writes::Writes` (reads), weight 3
- `core::docs::Docs → core::docs::editor::writer::Writer` (reads), weight 3
- `core::docs::Docs → core::docs::library::Library` (reads), weight 3
- `core::docs::Docs → core::docs::logs::Kept` (reads), weight 3
- `core::docs::Docs → core::docs::work::Work` (reads), weight 3
- `core::docs::Docs → core::docs::writes::Writes` (reads), weight 3
- `core::docs::tabs_feed::fn → core::docs::tabs::News` (reads), weight 3
- `core::media::Sound → core::media::attention::Attention` (reads), weight 3
- `core::ui::back_button::fn → core::docs::Docs` (reads), weight 3
- `core::ui::base_pick::fn → core::docs::base_pick::BasePick` (reads), weight 3
- `core::ui::chat::fn → core::agent::Agent` (reads), weight 3
- `core::ui::chat_input::fn → core::docs::Docs` (reads), weight 3
- `core::ui::chat_plan::fn → core::agent::Agent` (reads), weight 3
- `core::ui::conflict::fn → core::docs::Docs` (reads), weight 3
- `core::ui::delta_pane::fn → core::docs::Docs` (reads), weight 3
- `core::ui::find::fn → core::docs::Docs` (reads), weight 3
- `core::ui::find_query::fn → core::docs::Docs` (reads), weight 3
- `core::ui::find_symbols::fn → core::docs::Docs` (reads), weight 3
- `core::ui::float::fn → core::docs::Docs` (reads), weight 3
- `core::ui::layers::fn → core::docs::Docs` (reads), weight 3
- `core::ui::layout::fn → core::agent::Agent` (reads), weight 3
- `core::ui::layout::fn → core::docs::Docs` (reads), weight 3
- `core::ui::fn → core::screen::pointer::Shown` (reads), weight 3
- `core::ui::overlays::fn → core::docs::Docs` (reads), weight 3
- `core::ui::read::fn → core::docs::Docs` (reads), weight 3
- `core::ui::read_plan::fn → core::docs::Docs` (reads), weight 3
- `core::ui::rekey::fn → core::screen::rekey::view::Shown` (reads), weight 3
- `core::ui::review::fn → core::agent::Agent` (reads), weight 3
- `core::ui::screen::fn → core::agent::Agent` (reads), weight 3
- `core::ui::screen::fn → core::docs::Docs` (reads), weight 3
- `core::ui::side_tabs::fn → core::agent::Agent` (reads), weight 3
- `core::ui::status::fn → core::agent::Agent` (reads), weight 3
- `core::ui::status::fn → core::docs::Docs` (reads), weight 3
- `core::ui::status::fn → core::screen::pointer::Shown` (reads), weight 3
- `core::ui::status::fn → core::screen::rekey::view::Shown` (reads), weight 3
- `core::ui::thread::fn → core::agent::Agent` (reads), weight 3
- `core::ui::tree::fn → core::docs::Docs` (reads), weight 3
- `core::ui::tree_strip::fn → core::docs::Docs` (reads), weight 3
- `core::ui::write::fn → core::agent::Agent` (reads), weight 3
- `core::ui::write::fn → core::docs::Docs` (reads), weight 3
- `core::ui::write::write_shown::fn → core::docs::Docs` (reads), weight 3
- `core::agent::board::Sub → core::agent::board_link::BoardWatch` (has), weight 2
- `core::agent::chat_input::pane::fn → core::agent::chat_input::composer::composer_msg::Out` (uses), weight 2
- `core::agent::chat_input::pane::fn → core::agent::chat_input::composer::window::Out` (uses), weight 2
- `core::agent::chat_input::pane::ChatPane → core::agent::chat_input::composer::at::fn` (uses), weight 2
- `core::agent::chat_input::pane::ChatPane → core::agent::chat_input::composer::composer_edit::fn` (uses), weight 2
- `core::agent::chat_input::pane::ChatPane → core::agent::chat_input::composer::composer_msg::Msg` (uses), weight 2
- `core::agent::chat_input::pane::ChatPane → core::agent::chat_input::composer::window::Msg` (uses), weight 2
- `core::agent::chat_input::pane::ChatPane → core::agent::chat_input::composer::window::fn` (uses), weight 2
- `core::agent::chat_input::pane::Msg → core::agent::chat_input::composer::composer_edit::EditMsg` (has), weight 2
- `core::agent::chat_input::pane::Msg → core::agent::chat_input::composer::composer_msg::Msg` (has), weight 2
- `core::agent::chat_input::pane::Msg → core::agent::chat_input::composer::window::Msg` (has), weight 2
- `core::agent::chat_input::pane::Out → core::agent::chat_input::composer::composer_edit::EditOut` (has), weight 2
- `core::agent::chat_input::pane::Out → core::agent::chat_input::composer::composer_msg::Out` (has), weight 2
- `core::agent::chat_input::shown::fn → core::agent::chat_input::composer::at::fn` (uses), weight 2
- `core::agent::Agent → core::agent::board_link::fn` (uses), weight 2
- `core::agent::Agent → core::agent::hold::fn` (uses), weight 2
- `core::agent::Agent → core::agent::images::fn` (uses), weight 2
- `core::agent::Agent → core::agent::side_chats::names::fn` (uses), weight 2
- `core::agent::Agent → core::agent::side_chats::fn` (uses), weight 2
- `core::agent::Agent → core::agent::terms_io::fn` (uses), weight 2
- `core::agent::Agent → core::agent::transcript::thread::fn` (uses), weight 2
- `core::agent::Agent → core::agent::transcript::fn` (uses), weight 2
- `core::agent::Agent → core::app::chat_view::ChatView` (has, uses), weight 2
- `core::agent::Msg → core::app::chat_view::msg::Msg` (has), weight 2
- `core::agent::fn → core::agent::transcript::thread::fn` (uses), weight 2
- `core::agent::out::Out → core::app::chat_view::msg::Out` (has), weight 2
- `core::agent::view::fn → core::agent::transcript::fn` (uses), weight 2
- `core::agent::view::fn → core::app::chat_view::ChatView` (uses), weight 2
- `core::agent::view::fn → core::app::chat_view::msg::Msg` (uses), weight 2
- `core::agent::view::fn → core::app::chat_view::msg::Out` (uses), weight 2
- `core::app::events::fn → core::agent::fn` (uses), weight 2
- `core::app::input::fn → core::screen::key_seq::Seq` (uses), weight 2
- `core::app::new::fn → core::agent::start::Start` (uses), weight 2
- `core::app::sub::Sub → core::agent::board::Sub` (has), weight 2
- `core::app::sub::Sub → core::codenav::outs::Sub` (has), weight 2
- `core::codenav::CodeNav → core::codenav::lsp::State` (uses), weight 2
- `core::codenav::outs::Sub → core::codenav::lsp::Wanted` (has), weight 2
- `core::docs::cmd::Cmd → core::app::task::Task` (uses), weight 2
- `core::docs::loads::fn → core::app::task::Task` (uses), weight 2
- `core::docs::loads::fn → core::docs::editor::step::fn` (uses), weight 2
- `core::docs::Docs → core::app::cmd::Cmd` (uses), weight 2
- `core::docs::Docs → core::docs::conflicts::view::View` (uses), weight 2
- `core::docs::Docs → core::docs::editor::read::Msg` (uses), weight 2
- `core::docs::Docs → core::docs::editor::read::fn` (uses), weight 2
- `core::docs::Docs → core::docs::editor::step::fn` (uses), weight 2
- `core::docs::Docs → core::docs::find::view::View` (uses), weight 2
- `core::docs::Docs → core::docs::library::view::View` (uses), weight 2
- `core::docs::Docs → core::docs::tree::view::View` (uses), weight 2
- `core::docs::Docs → core::docs::work::view::View` (uses), weight 2
- `core::docs::msg::Msg → core::docs::editor::read::Msg` (has), weight 2
- `core::docs::out::Out → core::app::cmd::Cmd` (has), weight 2
- `core::docs::out::Out → core::app::task::Task` (has, uses), weight 2
- `core::ui::base_pick::fn → core::docs::base_pick::window::Stage` (uses), weight 2
- `core::ui::base_pick::fn → core::docs::base_pick::window::Window` (uses), weight 2
- `core::ui::rekey::fn → core::screen::rekey::view::Look` (uses), weight 2
- `core::ui::tips::fn → core::screen::tips::fn` (uses), weight 2

### `graph_split_structs`

- `tea_demo::core::app::save::Save` (LCOM4 2: {conflict} {failed, written})
- `tea_demo::core::board::tile::Tile` (LCOM4 2: {area, hue, update} {id})
- `agent::acp::Shared` (LCOM4 2: {agent_commands, drop_waiting, emit, emit_commands, end_turn, forget, intercept, options, ready, settings_of} {key_of})
- `atomic::in_place::Locked` (LCOM4 2: {back_up, backup_there, choose_backup, choose_backup_with, choose_file, choose_file_with, drop_backup, half_written, keep_beside, keep_beside_with, name_backup, read, shown, versions, write, write_with} {drop})
- `bin::zendo-mock-lsp::script::Script` (LCOM4 2: {capabilities} {result})
- `board::journal::Journal` (LCOM4 2: {alive, append, append_lines, beat, beat_path, beats, claim, compact, compact_locked, dir, land, last_beat, lock, now, path, read, read_from, read_since, stamp, state, transact, transact_lines, unbeat, write_locked} {with_limit})
- `core::agent::hold::Hold` (LCOM4 3: {n} {pressed} {stopped})
- `core::agent::side_chats::Side` (LCOM4 4: {fork, label, name, name_by} {input} {key} {waits})
- `core::agent::terms_io::terminals::Terminals` (LCOM4 3: {alternate, answered, app_cursor, arrows, busy, close_ended, count, draw, env, failed, finished, fit, forget_ask, fork_slot, free_terminal, fresh_for_quit, full_screen, in_pane, key, leave, messages, mouse, new_terminal, news, next_terminal, open, open_shell, pane_slot, paste, pending, pid, put, put_command, put_into, quit_again, quit_waits, resize, resize_pane, result, result_text, results, running, running_fork, screens, scroll, shell_env, show_full, shown, slot, slot_of_fork, started, state, step_full, step_in_chat, stop_all, text, tick, touch, with_screen, write, zendo_id} {born} {with_programs})
- `core::agent::transcript::laid::memory::Memory` (LCOM4 2: {emptied} {gone})
- `core::agent::transcript::thread::Thread` (LCOM4 3: {after_new, primed_for_next, question_waits, sent_lately, sent_lately_for_next, waiting} {asking, fit, follow, laid, push, settle} {copied, set_copied})
- `core::agent::transcript::threads::Threads` (LCOM4 2: {any_busy, busy, cycle, entry, follow, get, get_mut, index, keys, remove, rename, values, values_mut} {number})
- `core::app::commands::Commands` (LCOM4 3: {copy} {into_vec} {push})
- `core::app::shown::Shown` (LCOM4 6: {after_row, around, asks, block_at, blocks_in, clock, is_empty, item_rows, last_text, len, new_below, of, part_at, place_of, row_of, rows_of, source_at, step_at, text, texts, window, with_laid} {drawn} {keyed} {laying} {lit} {named})
- `core::app::chat_view::transcript::Transcript` (LCOM4 2: {block, cursor, drag_to, enter_at, focus, go_to_end, go_to_last_text, key, marked, move_col, move_rows, move_word, on, place, places, put, row_text, selecting, selection, set_free, show_rows, soft_stop, space, table, text, unselect} {step_at})
- `core::docs::base_pick::window::Window` (LCOM4 3: {check, dir, fetch, stage, waits} {chosen, complete, field, loading, rows, selected, step, typed} {note})
- `core::docs::editor::geometry::Document` (LCOM4 4: {annotate, comment, generation, geometries, geometry, head, head_rows, kept, key, live, live_renders, reannotated, relive, renders, reserve, with_live} {body} {path} {version})
- `core::docs::editor::writer::Writer` (LCOM4 2: {active, active_mut, annotated, annotations_asked, annotations_moved, ask_annotations, asks_external, change_document, code_line_run, commented, cursor_in, cursor_line_in, document, draw, draw_write, drop_document, edit_anchor, edit_cursor, edit_dirty, edit_line, edit_lines, edit_selected_text, edit_selection, edit_text, edit_version, edit_want_x, editor, editor_mut, end_asks, external, file, float, float_error_in, float_failed, float_in, float_number, float_open, float_opened, float_opened_in, float_rect_in, geometries, held, held_hash, held_lines, held_tags, held_text, held_version, highlight_asks_in, hold, holding, idle, keep_saved, kept_rows, last_edit, last_edit_in, lines_in, live_document, live_renders, mode, moved, not_saved, not_written, on_screen, open_float, path, path_in, place_float, read_comments, read_cursor, read_document_key, read_document_path, read_head_rows, read_last_row, read_line_count, read_place, read_places_in, read_places_moved_in, read_row_is_note, read_row_of_line, read_row_text, read_rows, read_rows_current, read_same_text, read_scroll, read_scroll_in, read_seed, read_selection, read_selection_rows, read_selection_text, read_selects, read_selects_in, read_selects_in_table, read_shows_comment, read_source_lines, read_to_shown, read_to_source, read_words, reader, reader_mut, rebase, renders, save_in, saved, saved_at, say_line_in, say_row_in, say_row_written, seen, selected_rows, selection_in, set_asks_external, set_mode, start_held, start_new, start_on, table_of, take, take_blocks, take_float, text_in, text_place_in, text_selected_in, title_line_in, touch, undoes_external, unsaved_of, version_in, write_document, writes_in, writing, written_anchor_in, written_current_in, written_docs, written_in, written_live_in, written_moved_in, written_mut, written_rows_in, written_words_in} {end_say, say, say_in, say_key, say_numbered, say_sent, say_turn_ended, say_withdrawn, start_say})
- `core::docs::find::symbols::Symbols` (LCOM4 2: {deps, from, rows, title, update, waits} {session})
- `core::docs::large::draft::Base` (LCOM4 3: {block} {stamp} {sums})
- `core::docs::large::view::View` (LCOM4 3: {doc} {follow, forget, lines, missed, moved, row, top, wheel} {path})
- `core::docs::library::disk::Watch` (LCOM4 2: {again, take_again} {busy, seen})
- `core::docs::moves::Moves` (LCOM4 2: {answered, any, asked, from, goes_to, goes_under, held_after, held_over, held_writes, hold, last_name, now, rebase, release, sent_source, source_of, to, writes_after, writes_back} {tree_move, tree_under})
- `core::screen::rekey::KeyFloat` (LCOM4 7: {choice} {first} {from_model} {message} {opened} {suggestions} {target})
- `core::screen::tips::Tips` (LCOM4 4: {config, off, open, update} {picked} {status, tip} {with_config})
- `core::shared::agent_env::AgentEnv` (LCOM4 2: {agents_error, sources} {shell_vars})
- `core::shared::find_rules::FindRules` (LCOM4 3: {excluded, included, verdicts} {order} {page, rank_by_path, rank_by_text})
- `core::shared::items::Items` (LCOM4 2: {append, at, change, change_last, change_sized, changed, changed_since, changes_since, command_before, fronts, get, index, insert, is_empty, iter, iter_from, last, last_change, last_question, last_user, len, name_from, new_conversation, open_tools, place, push, running_run, shared, stamp, stamps, to_vec, told, tool} {number})
- `core::shared::state::State` (LCOM4 3: {file} {forget_note, move_note, session, set_session, take_session} {text})
- `core::shared::tree::listing::Node` (LCOM4 2: {at} {flatten, rows})
- `core::shared::At` (LCOM4 2: {since} {today})
- `core::ui::frame::Frame` (LCOM4 3: {buttons, chips, clear_buttons, clear_pane_buttons, clear_places, cover, hits, questions} {decor} {now})
- `core::ui::screen::ScreenLayout` (LCOM4 2: {editor_area, main, note_area, pane, panes, rows, terminal_size} {layer})
- `lsp::programs::System` (LCOM4 2: {check} {install})
- `runtime::docs::find::worker::Worker` (LCOM4 3: {close, more, search, stop, walk} {halt} {poll, wait})
- `runtime::media::music::Control` (LCOM4 3: {chimes} {failed, open, report} {playing})
- `runtime::media::music::synth::dsp::Env` (LCOM4 2: {active, busy, tick} {hit, start})
- `runtime::platform::frames::Slot` (LCOM4 2: {close, lock, put, put_bytes, take} {write})
- `runtime::platform::frames::Bytes` (LCOM4 2: {flush} {write})
- `runtime::platform::terminal::frame::Writes` (LCOM4 2: {built, wrote} {drawn})
- `runtime::platform::tree_walk::Walk` (LCOM4 2: {again, all, builder, folder, keeps, walk} {dirs})
- `runtime::platform::tty::Tty` (LCOM4 2: {flush} {write})
- `session::pty::Cli` (LCOM4 5: {busy_now, drop, foreground, master_file, pid, printed, resize, scroll, stop, with_recorder, with_screen, write} {id} {last_output} {want_ready} {watch})
- `setup::config::UserConfig` (LCOM4 8: {copy} {edited, save_changes} {hint_model} {keymap, keymap_file, keymap_file_in, keymap_in, keymap_path} {name_model} {notes_repo, notes_repo_mut} {save_to} {stats})
- `setup::config::read::Reader` (LCOM4 2: {add_to_row, block, block_key, problem, settings, take, torn} {lines_of_settings})
- `setup::doctor::lsp_place::Place` (LCOM4 2: {detected} {show})
- `setup::sync::syncer::Worker` (LCOM4 2: {last, set, state, step, who} {with_locks})
- `telemetry::Telemetry` (LCOM4 4: {dir} {due, finish, finish_until, measure, record, send, tick, waiting} {every} {version})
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
- `core::agent::chat_input::composer::Composer → keys::event::KeyEvent` (reads), weight 12
- `core::agent::chat_input::composer::Composer → text::editor::Editor` (reads), weight 12
- `core::agent::transcript::lay::fn → text::ink::Row` (reads), weight 12
- `core::agent::transcript::lay::fn → text::markdown::Rendered` (reads), weight 12
- `core::agent::transcript::lay::ItemInks → text::decor::chat::Code` (reads), weight 12
- `core::agent::transcript::lay::after::fn → text::ink::Row` (reads), weight 12
- `core::app::after::fn → keys::Keymap` (reads), weight 12
- `core::app::at_keys::fn → keys::Keymap` (reads), weight 12
- `core::app::base_pick::fn → keys::Keymap` (reads), weight 12
- `core::app::chat::fn → keys::Keymap` (reads), weight 12
- `core::app::chat_keys::fn → keys::Keymap` (reads), weight 12
- `core::app::chip_keys::fn → keys::event::KeyEvent` (reads), weight 12
- `core::app::chip_keys::fn → keys::Keymap` (reads), weight 12
- `core::app::cli::fn → keys::Keymap` (reads), weight 12
- `core::app::code_nav::hover::fn → keys::event::KeyEvent` (reads), weight 12
- `core::app::code_nav::hover::fn → keys::modifiers::KeyModifiers` (reads), weight 12
- `core::app::code_nav::hover::lay::fn → text::markdown::Rendered` (reads), weight 12
- `core::app::code_nav::fn → keys::event::KeyEvent` (reads), weight 12
- `core::app::code_nav::fn → keys::Keymap` (reads), weight 12
- `core::app::code_nav::fn → keys::modifiers::KeyModifiers` (reads), weight 12
- `core::app::cli::codex_keys::fn → keys::event::KeyEvent` (reads), weight 12
- `core::app::cli::codex_keys::fn → keys::Keymap` (reads), weight 12
- `core::app::conflict::fn → keys::event::KeyEvent` (reads), weight 12
- `core::app::conflict::fn → keys::Keymap` (reads), weight 12
- `core::app::count::fn → responsiveness::Responsiveness` (reads), weight 12
- `core::app::date_keys::fn → keys::event::KeyEvent` (reads), weight 12
- `core::app::date_keys::fn → keys::Keymap` (reads), weight 12
- `core::app::field_keys::fn → keys::Keymap` (reads), weight 12
- `core::app::files_apply::fn → keys::Keymap` (reads), weight 12
- `core::app::find::fn → keys::event::KeyEvent` (reads), weight 12
- `core::app::find::fn → keys::Keymap` (reads), weight 12
- `core::app::float::fn → keys::Keymap` (reads), weight 12
- `core::app::hold::fn → keys::Keymap` (reads), weight 12
- `core::app::input::fn → keys::event::KeyEvent` (reads), weight 12
- `core::app::input::fn → keys::Keymap` (reads), weight 12
- `core::app::input::fn → keys::modifiers::KeyModifiers` (reads), weight 12
- `core::app::modes::fn → keys::event::KeyEvent` (reads), weight 12
- `core::app::modes::fn → keys::Keymap` (reads), weight 12
- `core::app::input::overlay_keys::fn → keys::event::KeyEvent` (reads), weight 12
- `core::app::input::overlay_keys::fn → keys::Keymap` (reads), weight 12
- `core::app::input::overlay_keys::fn → keys::modifiers::KeyModifiers` (reads), weight 12
- `core::app::questions::fn → keys::Keymap` (reads), weight 12
- `core::app::selection::fn → text::select::Selection` (reads), weight 12
- `core::app::selection::copy::fn → keys::Keymap` (reads), weight 12
- `core::app::shown::Shown → text::markdown::Rendered` (reads), weight 12
- `core::app::sound::fn → keys::event::KeyEvent` (reads), weight 12
- `core::app::sound::fn → keys::Keymap` (reads), weight 12
- `core::app::spec::fn → keys::Keymap` (reads), weight 12
- `core::app::step::fn → keys::Keymap` (reads), weight 12
- `core::app::syntax_question::fn → keys::event::KeyEvent` (reads), weight 12
- `core::app::syntax_question::fn → keys::Keymap` (reads), weight 12
- `core::app::terminal::fn → keys::Keymap` (reads), weight 12
- `core::app::tips::fn → keys::Keymap` (reads), weight 12
- `core::app::chat_view::transcript::Transcript → text::softstop::SoftStop` (reads), weight 12
- `core::app::tree::fn → keys::Keymap` (reads), weight 12
- `core::app::undo::fn → keys::event::KeyEvent` (reads), weight 12
- `core::app::undo::fn → keys::Keymap` (reads), weight 12
- `core::app::version::fn → keys::event::KeyEvent` (reads), weight 12
- `core::app::version::fn → keys::Keymap` (reads), weight 12
- `core::app::watch_limit::fn → keys::event::KeyEvent` (reads), weight 12
- `core::app::watch_limit::fn → keys::Keymap` (reads), weight 12
- `core::app::work::review::fn → keys::Keymap` (reads), weight 12
- `core::app::worktree::fn → keys::Keymap` (reads), weight 12
- `core::app::write::fn → keys::Keymap` (reads), weight 12
- `core::docs::base_pick::window::Window → text::field::Field` (reads), weight 12
- `core::docs::base_pick::BasePick → keys::event::KeyEvent` (reads), weight 12
- `core::docs::base_pick::fn → text::field::Field` (reads), weight 12
- `core::docs::editor::edits::fn → text::editor::Editor` (reads), weight 12
- `core::docs::editor::geometry::Document → text::editor::Editor` (reads), weight 12
- `core::docs::editor::geometry::Document → text::markdown::kept::Kept` (reads), weight 12
- `core::docs::editor::geometry::Document → text::markdown::kept::sums::Remade` (reads), weight 12
- `core::docs::editor::geometry::make::fn → text::markdown::kept::sums::Remade` (reads), weight 12
- `core::docs::editor::reader::Reader → text::softstop::SoftStop` (reads), weight 12
- `core::docs::editor::step::fn → text::editor::Editor` (reads), weight 12
- `core::docs::editor::view_window::fn → text::markdown::kept::Kept` (reads), weight 12
- `core::docs::editor::view_write_window::fn → text::decor::Decor` (reads), weight 12
- `core::docs::editor::view_write_window::fn → text::ink::Row` (reads), weight 12
- `core::docs::editor::view_write_window::fn → text::markdown::kept::Kept` (reads), weight 12
- `core::docs::editor::view_write_window::fn → text::markdown::kept::live::Live` (reads), weight 12
- `core::docs::editor::view_write_window::fn → text::markdown::kept::view::BlockView` (reads), weight 12
- `core::docs::editor::view_write_window::fn → text::markdown::Rendered` (reads), weight 12
- `core::docs::editor::view_write_window::Part → text::markdown::kept::live::Live` (reads), weight 12
- `core::docs::editor::view_write_window::Part → text::markdown::kept::view::BlockView` (reads), weight 12
- `core::docs::editor::writer::Writer → text::editor::Editor` (reads), weight 12
- `core::docs::find::Find → text::code_kinds::CodeKinds` (reads), weight 12
- `core::docs::find::Find → text::field::Field` (reads), weight 12
- `core::docs::large::answer::fn → text::windows::Read` (reads), weight 12
- `core::docs::large::draft::Written → text::windows::index::LineIndex` (reads), weight 12
- `core::docs::large::draft::Draft → text::windows::edits::Edits` (reads), weight 12
- `core::docs::large::draft::Draft → text::windows::index::LineIndex` (reads), weight 12
- `core::docs::large::owner::Large → text::windows::Shape` (reads), weight 12
- `core::docs::large::owner::Large → text::windows::Read` (reads), weight 12
- `core::docs::large::owner::Large → text::windows::Windows` (reads), weight 12
- `core::docs::large::write::Writing → text::windows::edits::Edits` (reads), weight 12
- `core::docs::library::prompt::FilePrompt → text::field::Field` (reads), weight 12
- `core::docs::library::Library → keys::event::KeyEvent` (reads), weight 12
- `core::docs::library::Library → text::field::Field` (reads), weight 12
- `core::docs::link_open::LinkAsk → text::link_ref::Found` (reads), weight 12
- `core::docs::tree::FileTree → keys::event::KeyEvent` (reads), weight 12
- `core::docs::work::Work → text::decor::delta::DiffAsk` (reads), weight 12
- `core::docs::work::Work → text::markdown::Rendered` (reads), weight 12
- `core::screen::key_seq::fn → keys::event::KeyEvent` (reads), weight 12
- `core::screen::pointer::Gesture → text::select::Selection` (reads), weight 12
- `core::screen::rekey::hints::fn → keys::pane::Pane` (reads), weight 12
- `core::screen::rekey::hints::fn → keys::seq::KeySeq` (reads), weight 12
- `core::screen::rekey::view::fn → keys::pane::Pane` (reads), weight 12
- `core::screen::rekey::view::fn → keys::seq::KeySeq` (reads), weight 12
- `core::screen::rekey::Rekey → keys::event::KeyEvent` (reads), weight 12
- `core::screen::rekey::Rekey → keys::Keymap` (reads), weight 12
- `core::shared::base_hash::BaseHash → text::shared::Shared` (reads), weight 12
- `core::shared::note::Note → text::shared::Shared` (reads), weight 12
- `core::shared::own_text::OwnText → text::loglets::Loglets` (reads), weight 12
- `core::shared::read_rows::fn → text::decor::Decor` (reads), weight 12
- `core::shared::read_rows::fn → text::markdown::kept::Kept` (reads), weight 12
- `core::shared::read_rows::fn → text::markdown::kept::view::BlockView` (reads), weight 12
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
- `core::ui::overlay_keys::fn → keys::Keymap` (reads), weight 12
- `core::ui::paint::fn → keys::Keymap` (reads), weight 12
- `core::ui::read_hints::fn → keys::Keymap` (reads), weight 12
- `core::ui::rekey::fn → keys::Keymap` (reads), weight 12
- `core::ui::status_keys::fn → keys::Keymap` (reads), weight 12
- `core::ui::tree::fn → keys::Keymap` (reads), weight 12
- `core::ui::watch_limit::fn → keys::Keymap` (reads), weight 12
- `docs::structure::check::fn → core::shared::structure::Structure` (reads), weight 12
- `docs::tree::fn → core::shared::tree::scan::Scan` (reads), weight 12
- `lsp::detect::fn → core::shared::lsp::entry::Language` (reads), weight 12
- `lsp::session::fn → core::shared::lsp::client::Limits` (reads), weight 12
- `lsp::tokens::fn → core::shared::lsp::values::Token` (reads), weight 12
- `main::fn → core::app::app_config::Config` (reads), weight 12
- `main::run::fn → core::shared::agent_env::AgentEnv` (reads), weight 12
- `main::run::fn → setup::config::layers::Layered` (reads), weight 12
- `main::run::fn → setup::config::UserConfig` (reads), weight 12
- `runtime::agent::perform_forks::fn → core::agent::side_chats::forks::ForkEdit` (reads), weight 12
- `runtime::codenav::lsp_servers::Servers → core::codenav::lsp::Key` (reads), weight 12
- `runtime::codenav::lsp_servers::Servers → core::codenav::lsp::Run` (reads), weight 12
- `runtime::codenav::lsp_servers::Servers → core::codenav::lsp::Wanted` (reads), weight 12
- `runtime::docs::find::file::fn → core::shared::find_grep::Hit` (reads), weight 12
- `runtime::docs::find::fn → text::code_kinds::CodeKinds` (reads), weight 12
- `runtime::docs::find::pages::Look → core::shared::find_grep::Ask` (reads), weight 12
- `runtime::docs::find::worker::fn → setup::config::layers::Layered` (reads), weight 12
- `runtime::docs::find::worker::fn → setup::config::UserConfig` (reads), weight 12
- `runtime::docs::find::worker::State → text::code_kinds::CodeKinds` (reads), weight 12
- `runtime::docs::large_save::fn → core::docs::large::draft::Base` (reads), weight 12
- `runtime::docs::large_save::fn → core::docs::large::Stamp` (reads), weight 12
- `runtime::docs::large_save::fn → text::windows::edits::Edits` (reads), weight 12
- `runtime::docs::link_resolve::fn → docs::link_find::Bases` (reads), weight 12
- `runtime::docs::perform_backup::fn → core::docs::conflicts::Version` (reads), weight 12
- `runtime::docs::perform_backup::fn → core::docs::conflicts::Versions` (reads), weight 12
- `runtime::docs::perform_docs::fn → core::docs::conflicts::News` (reads), weight 12
- `runtime::docs::perform_docs::fn → core::docs::editor::News` (reads), weight 12
- `runtime::docs::perform_docs::fn → core::docs::large::News` (reads), weight 12
- `runtime::docs::perform_docs::fn → core::docs::library::msg::News` (reads), weight 12
- `runtime::docs::perform_docs::fn → core::docs::tabs::News` (reads), weight 12
- `runtime::docs::perform_docs::fn → core::docs::tree::News` (reads), weight 12
- `runtime::docs::perform_docs::fn → core::docs::work::msg::News` (reads), weight 12
- `runtime::docs::perform_files::fn → core::shared::tree::base::AtBase` (reads), weight 12
- `runtime::docs::perform_files::fn → text::shared::Shared` (reads), weight 12
- `runtime::docs::perform_link::fn → core::docs::link_open::LinkAsk` (reads), weight 12
- `runtime::docs::perform_link::fn → core::docs::link_open::CodeLine` (reads), weight 12
- `runtime::docs::perform_view::fn → docs::delta::Delta` (reads), weight 12
- `runtime::docs::perform_view::fn → text::decor::delta::DiffAsk` (reads), weight 12
- `runtime::docs::perform_view::fn → text::decor::delta::DeltaText` (reads), weight 12
- `runtime::docs::range_read::fn → core::docs::large::Stamp` (reads), weight 12
- `runtime::docs::range_read::fn → core::docs::large::Check` (reads), weight 12
- `runtime::docs::range_read::fn → text::windows::Read` (reads), weight 12
- `runtime::docs::range_scan::fn → core::docs::large::Stamp` (reads), weight 12
- `runtime::docs::range_scan::fn → core::docs::large::Scan` (reads), weight 12
- `runtime::docs::range_scan::fn → text::windows::index::LineIndex` (reads), weight 12
- `runtime::docs::range_scan::Going → text::windows::index::LineIndex` (reads), weight 12
- `runtime::docs::tab_whose::fn → core::docs::tabs::whose::Files` (reads), weight 12
- `runtime::docs::tree_git_read::fn → core::shared::tree::base::BaseSaid` (reads), weight 12
- `runtime::docs::tree_git_read::fn → core::shared::tree::base::AtBase` (reads), weight 12
- `runtime::machine::perform_settings::fn → core::agent::link::cmd::Find` (reads), weight 12
- `runtime::machine::perform_settings::fn → core::screen::rekey::KeyTarget` (reads), weight 12
- `runtime::machine::perform_settings::fn → core::shared::agent_env::Sources` (reads), weight 12
- `runtime::machine::perform_settings::fn → keys::pane::Pane` (reads), weight 12
- `runtime::machine::perform_settings::fn → setup::config::layers::Layered` (reads), weight 12
- `runtime::machine::perform_settings::fn → setup::config::UserConfig` (reads), weight 12
- `runtime::platform::disk_look::fn → core::shared::disk::Look` (reads), weight 12
- `runtime::platform::driver::Driver → core::app::app_config::Config` (reads), weight 12
- `runtime::platform::driver::Driver → core::app::leaving_group::Leaving` (reads), weight 12
- `runtime::platform::driver::Driver → core::shared::agent_env::AgentEnv` (reads), weight 12
- `runtime::platform::driver::Driver → core::shared::At` (reads), weight 12
- `runtime::platform::driver::Driver → setup::config::layers::Layered` (reads), weight 12
- `runtime::platform::driver::Driver → setup::config::UserConfig` (reads), weight 12
- `runtime::platform::driver::Driver → telemetry::Telemetry` (reads), weight 12
- `runtime::platform::exit_words::fn → core::docs::Docs` (reads), weight 12
- `runtime::platform::exit_words::fn → core::docs::writes::view::View` (reads), weight 12
- `runtime::platform::exit_words::fn → core::docs::writes::Writes` (reads), weight 12
- `runtime::platform::perform::fn → core::agent::chat_input::cmd::News` (reads), weight 12
- `runtime::platform::perform::fn → core::agent::jobs::Msg` (reads), weight 12
- `runtime::platform::perform::fn → core::agent::side_chats::forks::Told` (reads), weight 12
- `runtime::platform::perform::fn → core::shared::own_text::OwnText` (reads), weight 12
- `runtime::platform::services::Services → session::Sessions` (reads), weight 12
- `runtime::platform::services::Services → telemetry::Telemetry` (reads), weight 12
- `runtime::platform::sources::Sources → core::agent::board_link::BoardWatch` (reads), weight 12
- `runtime::platform::sources::Sources → core::shared::disk::Look` (reads), weight 12
- `runtime::platform::sources::Sources → core::shared::tree::scan::Scan` (reads), weight 12
- `runtime::platform::sources_polled::BoardEye → core::agent::board_link::BoardWatch` (reads), weight 12
- `runtime::platform::syntax_load::fn → text::syntaxes::Engine` (reads), weight 12
- `runtime::platform::syntax_load::Loader → text::syntaxes::Syntaxes` (reads), weight 12
- `runtime::platform::terminal::caret::fn → core::ui::caret::Caret` (reads), weight 12
- `runtime::platform::tree_git::fn → core::shared::tree::scan::Scan` (reads), weight 12
- `runtime::platform::tree_git::fn → core::shared::tree::scan::Scanned` (reads), weight 12
- `runtime::platform::tree_walk::Walk → core::shared::tree::scan::Scan` (reads), weight 12
- `runtime::platform::tree_watch::fn → core::shared::tree::scan::Scan` (reads), weight 12
- `runtime::platform::tree_watch::Known → core::shared::tree::scan::Scan` (reads), weight 12
- `runtime::platform::writer::fn → core::docs::conflicts::Cmd` (reads), weight 12
- `runtime::screen::pointer::Mouse → keys::mouse::MouseEvent` (reads), weight 12
- `runtime::screen::pointer::fn → text::select::Selection` (reads), weight 12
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
- `setup::doctor::config_checks::fn → core::shared::agent_env::AgentEnv` (reads), weight 12
- `setup::doctor::consolidate::fn → core::shared::notes_repo::NotesRepo` (reads), weight 12
- `setup::doctor::fix::fn → core::shared::structure::Structure` (reads), weight 12
- `setup::doctor::fix::fn → docs::structure::check::Report` (reads), weight 12
- `setup::doctor::fonts::fn → core::shared::agent_env::AgentEnv` (reads), weight 12
- `setup::doctor::lsp::fn → core::shared::lsp::entry::Language` (reads), weight 12
- `setup::doctor::lsp_place::Place → core::shared::agent_env::AgentEnv` (reads), weight 12
- `setup::doctor::fn → core::shared::agent_env::AgentEnv` (reads), weight 12
- `setup::doctor::notes::fn → core::shared::notes_repo::NotesRepo` (reads), weight 12
- `setup::doctor::off::fn → core::shared::agent_env::AgentEnv` (reads), weight 12
- `setup::doctor::project::fn → core::shared::agent_env::AgentEnv` (reads), weight 12
- `setup::doctor::setup::fn → core::shared::agent_env::AgentEnv` (reads), weight 12
- `setup::doctor::setup::fn → core::shared::profile::Profile` (reads), weight 12
- `telemetry::fn → core::shared::telemetry::Event` (reads), weight 12
- `text::field::Field → keys::event::KeyEvent` (reads), weight 12
- `text::field::Field → keys::modifiers::KeyModifiers` (reads), weight 12
- `text::highlight::Kind → core::shared::theme::Theme` (reads), weight 12
- `text::ink::Hue → core::shared::theme::Theme` (reads), weight 12
- `text::terminal::fn → keys::event::KeyEvent` (reads), weight 12
- `text::terminal::fn → keys::modifiers::KeyModifiers` (reads), weight 12
- `text::terminal::fn → keys::mouse::MouseEvent` (reads), weight 12
- `core::app::after::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::app::attention::fn → core::agent::side_chats::SideChats` (reads), weight 9
- `core::app::background::fn → core::agent::transcript::thread::Thread` (reads), weight 9
- `core::app::background::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::app::board_deliver::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::app::board_deliver::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::branch::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::branch::fn → core::docs::tree::view::View` (reads), weight 9
- `core::app::chat::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::app::chat::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::chat_keys::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::app::chat::prompt::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::app::chat::prompt::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::chat_view::ChatView → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::app::chat_view::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::app::cli::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::app::cli::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::cli::fn → core::docs::writes::Writes` (reads), weight 9
- `core::app::code_nav::comments::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::code_nav::hover::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::code_nav::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::code_nav::occurrences::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::code_nav::search::fn → core::docs::find::view::View` (reads), weight 9
- `core::app::code_nav::search::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::conflict::fn → core::docs::conflicts::view::View` (reads), weight 9
- `core::app::conflict::fn → core::docs::writes::view::View` (reads), weight 9
- `core::app::conflict::fn → core::docs::writes::Writes` (reads), weight 9
- `core::app::count::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::app::count::fn → core::docs::find::view::View` (reads), weight 9
- `core::app::decor_ask::fn → core::docs::find::view::View` (reads), weight 9
- `core::app::delta::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::events::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::app::field_keys::fn → core::docs::tree::view::View` (reads), weight 9
- `core::app::files::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::files_open::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::find::fn → core::docs::find::view::View` (reads), weight 9
- `core::app::find::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::fit::chat::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::app::fit::model::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::forks::io::fn → core::agent::side_chats::SideChats` (reads), weight 9
- `core::app::forks::fn → core::agent::side_chats::SideChats` (reads), weight 9
- `core::app::chat_view::frozen::Kept → core::agent::transcript::frozen::Frozen` (reads), weight 9
- `core::app::info::fn → core::agent::side_chats::SideChats` (reads), weight 9
- `core::app::info::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::input::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::input::fn → core::docs::tree::view::View` (reads), weight 9
- `core::app::jumps::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::jumps::fn → core::docs::tabs::history::Went` (reads), weight 9
- `core::app::link_open::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::lsp::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::new::loaded::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::note_tabs::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::note_tabs::fn → core::docs::tabs::Tabs` (reads), weight 9
- `core::app::note_tabs::fn → core::docs::tabs::View` (reads), weight 9
- `core::app::overlays::fn → core::docs::conflicts::view::View` (reads), weight 9
- `core::app::overlays::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::questions::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::app::read::large::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::selection::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::shown::fn → core::agent::transcript::lay::ItemInks` (reads), weight 9
- `core::app::side_chat::fn → core::agent::side_chats::SideChats` (reads), weight 9
- `core::app::side_chat::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::app::side_chat::keys::fn → core::agent::side_chats::SideChats` (reads), weight 9
- `core::app::side_info::fn → core::agent::side_chats::SideChats` (reads), weight 9
- `core::app::spec::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::app::spec::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::steps::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::app::steps::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::note_tabs::colors::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::note_tabs::colors::fn → core::docs::tree::view::View` (reads), weight 9
- `core::app::chip_keys::tools::fn → core::agent::side_chats::SideChats` (reads), weight 9
- `core::app::chip_keys::tools::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::tree::fn → core::docs::tree::view::View` (reads), weight 9
- `core::app::version::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::wake::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::app::wake::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::wake::fn → core::docs::tree::view::View` (reads), weight 9
- `core::app::work::fn → core::docs::find::view::View` (reads), weight 9
- `core::app::work::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::work::meta::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::work::names::fn → core::agent::names::Names` (reads), weight 9
- `core::app::work::names::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::app::work::recap::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::work::review::fn → core::agent::jobs::Jobs` (reads), weight 9
- `core::app::work::review::fn → core::agent::reviews::Reviews` (reads), weight 9
- `core::app::work::review::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::work::title::fn → core::agent::titles::Titles` (reads), weight 9
- `core::app::worktree::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::app::worktree::fn → core::docs::tree::view::View` (reads), weight 9
- `core::app::write_large::fn → core::docs::library::view::View` (reads), weight 9
- `core::ui::chat::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::ui::chat_input::fn → core::docs::library::view::View` (reads), weight 9
- `core::ui::conflict::fn → core::docs::conflicts::view::View` (reads), weight 9
- `core::ui::conflict::fn → core::docs::conflicts::view::Window` (reads), weight 9
- `core::ui::delta_pane::fn → core::docs::library::view::View` (reads), weight 9
- `core::ui::delta_pane::fn → core::docs::work::base::Base` (reads), weight 9
- `core::ui::delta_pane::fn → core::docs::work::view::View` (reads), weight 9
- `core::ui::find::fn → core::docs::find::view::View` (reads), weight 9
- `core::ui::find::fn → core::docs::find::view::Row` (reads), weight 9
- `core::ui::find_query::fn → core::docs::find::view::View` (reads), weight 9
- `core::ui::find_symbols::fn → core::docs::find::view::View` (reads), weight 9
- `core::ui::layout::fn → core::docs::library::view::View` (reads), weight 9
- `core::ui::layout::fn → core::docs::work::view::View` (reads), weight 9
- `core::ui::read::fn → core::docs::library::view::View` (reads), weight 9
- `core::ui::read_plan::fn → core::docs::library::view::View` (reads), weight 9
- `core::ui::review::fn → core::agent::jobs::Jobs` (reads), weight 9
- `core::ui::review::fn → core::agent::reviews::Reviews` (reads), weight 9
- `core::ui::side_tabs::fn → core::agent::side_chats::SideChats` (reads), weight 9
- `core::ui::side_tabs::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::ui::status::fn → core::docs::find::view::View` (reads), weight 9
- `core::ui::status::fn → core::docs::library::view::View` (reads), weight 9
- `core::ui::status::fn → core::docs::work::view::View` (reads), weight 9
- `core::ui::tree::fn → core::docs::library::view::View` (reads), weight 9
- `core::ui::tree::fn → core::docs::tree::view::View` (reads), weight 9
- `core::ui::tree_strip::fn → core::docs::tree::view::View` (reads), weight 9
- `core::agent::chat_input::pane::ChatPane → core::agent::chat_input::composer::Composer` (reads), weight 3
- `core::agent::chat_input::pane::ChatPane → core::agent::chat_input::composer::slash::Slash` (reads), weight 3
- `core::agent::Agent → core::agent::transcript::threads::Threads` (reads), weight 3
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
- `core::app::info::fn → core::docs::base_pick::BasePick` (reads), weight 3
- `core::app::info::fn → core::docs::Docs` (reads), weight 3
- `core::app::input::fn → core::agent::Agent` (reads), weight 3
- `core::app::input::fn → core::docs::Docs` (reads), weight 3
- `core::app::input::fn → core::screen::key_seq::KeySeq` (reads), weight 3
- `core::app::jumps::fn → core::docs::Docs` (reads), weight 3
- `core::app::link_open::fn → core::agent::Agent` (reads), weight 3
- `core::app::link_open::fn → core::docs::Docs` (reads), weight 3
- `core::app::lsp::fn → core::codenav::CodeNav` (reads), weight 3
- `core::app::lsp::fn → core::docs::Docs` (reads), weight 3
- `core::app::mouse::fn → core::agent::Agent` (reads), weight 3
- `core::app::new::loaded::fn → core::docs::Docs` (reads), weight 3
- `core::app::note_tabs::fn → core::docs::Docs` (reads), weight 3
- `core::app::overlays::fn → core::agent::Agent` (reads), weight 3
- `core::app::overlays::fn → core::docs::base_pick::BasePick` (reads), weight 3
- `core::app::overlays::fn → core::docs::Docs` (reads), weight 3
- `core::app::overlays::fn → core::machine::watch_limit::WatchLimit` (reads), weight 3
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
- `core::codenav::CodeNav → core::codenav::lsp::Lsp` (reads), weight 3
- `core::codenav::CodeNav → core::codenav::nav::View` (reads), weight 3
- `core::codenav::nav::Nav → core::codenav::nav::hover::Hover` (reads), weight 3
- `core::codenav::nav::Nav → core::codenav::nav::occ::Occ` (reads), weight 3
- `core::docs::cmd::Cmd → core::docs::conflicts::Cmd` (reads), weight 3
- `core::docs::cmd::Cmd → core::docs::library::msg::Cmd` (reads), weight 3
- `core::docs::library::Library → core::docs::library::peek::Peek` (reads), weight 3
- `core::docs::loads::fn → core::docs::library::Library` (reads), weight 3
- `core::docs::loads::fn → core::docs::writes::Writes` (reads), weight 3
- `core::docs::Docs → core::docs::editor::writer::Writer` (reads), weight 3
- `core::docs::Docs → core::docs::library::Library` (reads), weight 3
- `core::docs::Docs → core::docs::logs::Kept` (reads), weight 3
- `core::docs::Docs → core::docs::work::Work` (reads), weight 3
- `core::docs::Docs → core::docs::writes::Writes` (reads), weight 3
- `core::docs::tabs_feed::fn → core::docs::tabs::News` (reads), weight 3
- `core::media::Sound → core::media::attention::Attention` (reads), weight 3
- `core::ui::back_button::fn → core::docs::Docs` (reads), weight 3
- `core::ui::base_pick::fn → core::docs::base_pick::BasePick` (reads), weight 3
- `core::ui::chat::fn → core::agent::Agent` (reads), weight 3
- `core::ui::chat_input::fn → core::docs::Docs` (reads), weight 3
- `core::ui::chat_plan::fn → core::agent::Agent` (reads), weight 3
- `core::ui::conflict::fn → core::docs::Docs` (reads), weight 3
- `core::ui::delta_pane::fn → core::docs::Docs` (reads), weight 3
- `core::ui::find::fn → core::docs::Docs` (reads), weight 3
- `core::ui::find_query::fn → core::docs::Docs` (reads), weight 3
- `core::ui::find_symbols::fn → core::docs::Docs` (reads), weight 3
- `core::ui::float::fn → core::docs::Docs` (reads), weight 3
- `core::ui::layers::fn → core::docs::Docs` (reads), weight 3
- `core::ui::layout::fn → core::agent::Agent` (reads), weight 3
- `core::ui::layout::fn → core::docs::Docs` (reads), weight 3
- `core::ui::fn → core::screen::pointer::Shown` (reads), weight 3
- `core::ui::overlays::fn → core::docs::Docs` (reads), weight 3
- `core::ui::read::fn → core::docs::Docs` (reads), weight 3
- `core::ui::read_plan::fn → core::docs::Docs` (reads), weight 3
- `core::ui::rekey::fn → core::screen::rekey::view::Shown` (reads), weight 3
- `core::ui::review::fn → core::agent::Agent` (reads), weight 3
- `core::ui::screen::fn → core::agent::Agent` (reads), weight 3
- `core::ui::screen::fn → core::docs::Docs` (reads), weight 3
- `core::ui::side_tabs::fn → core::agent::Agent` (reads), weight 3
- `core::ui::status::fn → core::agent::Agent` (reads), weight 3
- `core::ui::status::fn → core::docs::Docs` (reads), weight 3
- `core::ui::status::fn → core::screen::pointer::Shown` (reads), weight 3
- `core::ui::status::fn → core::screen::rekey::view::Shown` (reads), weight 3
- `core::ui::thread::fn → core::agent::Agent` (reads), weight 3
- `core::ui::tree::fn → core::docs::Docs` (reads), weight 3
- `core::ui::tree_strip::fn → core::docs::Docs` (reads), weight 3
- `core::ui::write::fn → core::agent::Agent` (reads), weight 3
- `core::ui::write::fn → core::docs::Docs` (reads), weight 3
- `core::ui::write::write_shown::fn → core::docs::Docs` (reads), weight 3

### `graph_public_model_fields`

- `core::agent::board_link::BoardLink.turns` (pub)
- `core::agent::chat_input::composer::chip_view::ChipView.label` (pub)
- `core::agent::chat_input::composer::chip_view::ChipView.lines` (pub)
- `core::agent::chat_input::composer::chip_view::ChipView.widest` (pub)
- `core::agent::chat_input::composer::chip_view::ChipView.scroll` (pub)
- `core::agent::chat_input::composer::chip_view::ChipView.at` (pub)
- `core::agent::chat_input::composer::chip_view::ChipView.style` (pub)
- `core::agent::terms_io::terminals::Terminals.view` (pub(in crate::core::agent::terms_io))
- `core::agent::terms_io::terminals::Terminals.pane` (pub(in crate::core::agent::terms_io))
- `core::agent::terms_io::terminals::Terminals.pressed` (pub(in crate::core::agent::terms_io))
- `core::agent::terms_io::terminals::Terminals.quit_asked` (pub(in crate::core::agent::terms_io))
- `core::agent::terms_io::terminals::Terminals.slots` (pub(super))
- `core::agent::terms_io::terminals::Terminals.quit_ask` (pub(super))
- `core::agent::terms_io::terminals::Terminals.asked` (pub(super))
- `core::agent::transcript::laid::memory::Memory.held` (pub(super))
- `core::agent::transcript::laid::memory::Memory.live` (pub(super))
- `core::agent::transcript::laid::memory::Memory.tick` (pub(super))
- `core::agent::transcript::laid::memory::Memory.spare` (pub(super))
- `core::agent::transcript::thread::Thread.items` (pub)
- `core::agent::transcript::thread::Thread.busy` (pub)
- `core::agent::transcript::thread::Thread.news` (pub)
- `core::agent::transcript::thread::Thread.session` (pub)
- `core::agent::transcript::thread::Thread.thinking` (pub)
- `core::agent::transcript::thread::Thread.primed` (pub)
- `core::agent::transcript::thread::Thread.files` (pub)
- `core::agent::transcript::thread::Thread.opened` (pub)
- `core::agent::transcript::thread::Thread.queue` (pub)
- `core::agent::transcript::thread::Thread.turn` (pub)
- `core::agent::transcript::thread::Thread.sent_to_cli` (pub)
- `core::agent::transcript::thread::Thread.dropped` (pub)
- `core::agent::transcript::thread::Thread.laid` (pub(super))
- `core::app::chat_view::frozen::Freeze.rows` (pub(super))
- `core::app::App.agent` (pub)
- `core::app::App.keys` (pub)
- `core::app::wake::Wakes.large_edited` (pub(in crate::core))
- `core::docs::base_pick::window::Window.label` (pub(super))
- `core::docs::base_pick::window::Window.field` (pub(super))
- `core::docs::base_pick::window::Window.branches` (pub(super))
- `core::docs::base_pick::window::Window.note` (pub(super))
- `core::docs::base_pick::window::Window.sel` (pub(super))
- `core::docs::base_pick::window::Window.moved` (pub(super))
- `core::docs::base_pick::window::Window.stage` (pub(super))
- `core::docs::editor::reader::Reader.scroll` (pub(super))
- `core::docs::editor::reader::Reader.row` (pub(super))
- `core::docs::editor::reader::Reader.col` (pub(super))
- `core::docs::editor::reader::Reader.want` (pub(super))
- `core::docs::editor::reader::Reader.anchor` (pub(super))
- `core::docs::editor::reader::Reader.at` (pub(super))
- `core::docs::large::owner::Large.doc` (pub(super))
- `core::docs::large::owner::Large.path` (pub(super))
- `core::docs::large::owner::Large.shape` (pub(super))
- `core::docs::large::owner::Large.scanned` (pub(super))
- `core::docs::large::owner::Large.reads` (pub(super))
- `core::docs::large::owner::Large.asked` (pub(super))
- `core::docs::large::owner::Large.placed` (pub(super))
- `core::docs::large::owner::Large.view` (pub(super))
- `core::docs::large::owner::Large.failed` (pub(super))
- `core::docs::large::owner::Large.changes` (pub(super))
- `core::docs::large::owner::Large.changed` (pub(super))
- `core::docs::large::owner::Large.doubt` (pub(super))
- `core::docs::large::owner::Large.spot` (pub(super))
- `core::docs::large::owner::Large.round` (pub(super))
- `core::docs::large::owner::Large.again` (pub(super))
- `core::docs::large::owner::Large.stopped` (pub(super))
- `core::docs::large::owner::Large.extended` (pub(super))
- `core::docs::large::owner::Large.pending` (pub(super))
- `core::docs::large::owner::Large.writing` (pub(super))
- `core::docs::large::owner::Large.scans` (pub(super))
- `core::docs::large::owner::Large.ended` (pub(super))
- `core::docs::large::owner::Large.wanted` (pub(super))
- `core::docs::large::registry::LargeDocs.owners` (pub(super))
- `core::docs::large::registry::LargeDocs.view` (pub(super))
- `core::docs::large::registry::LargeDocs.leaving` (pub(super))
- `core::docs::large::registry::LargeDocs.drops` (pub(super))
- `core::docs::large::write::Op.at` (pub)
- `core::docs::large::write::Op.removed` (pub)
- `core::docs::large::write::Op.added` (pub)
- `core::docs::large::write::Writing.draft` (pub(super))
- `core::docs::large::write::Writing.on` (pub(super))
- `core::docs::large::write::Writing.col` (pub(super))
- `core::docs::large::write::Writing.due` (pub(super))
- `core::docs::large::write::Writing.over` (pub(super))
- `core::docs::large::write::Writing.warned` (pub(super))
- `core::docs::large::write::Writing.refused` (pub(super))
- `core::docs::moves::Moves.0` (pub(super))
- `core::docs::moves::Moves.1` (pub(super))
- `core::docs::moves::Moves.2` (pub(super))
- `core::docs::moves::Moves.3` (pub(super))
- `core::shared::board::state::State.msgs` (pub)
- `core::shared::board::state::State.posts` (pub(super))
- `core::shared::board::state::State.post_ix` (pub(super))
- `core::shared::board::state::State.seq` (pub(super))
- `core::shared::board::state::State.last` (pub(super))
- `core::shared::history::History.common` (pub)
- `core::shared::history::History.sessions` (pub)
- `core::shared::note::Note.path` (pub)
- `core::shared::note::Note.title` (pub)
- `core::shared::note::Note.created` (pub)
- `core::shared::note::Note.modified` (pub)
- `core::shared::state::State.theme` (pub)
- `core::shared::state::State.threads` (pub)
- `core::shared::state::State.focus_dim` (pub)
- `core::shared::state::State.show_recap` (pub)
- `core::shared::state::State.layout` (pub)
- `core::shared::state::State.widths` (pub)
- `core::shared::state::State.tree` (pub)
- `core::shared::state::State.tree_all` (pub)
- `core::shared::state::State.tree_view` (pub)
- `core::shared::state::State.session` (pub)
- `core::shared::state::State.fork_numbers` (pub)
- `core::shared::state::State.column` (pub)
- `core::shared::state::State.code_column` (pub)
- `core::shared::state::State.files` (pub)
- `core::shared::state::State.recent` (pub)
- `core::shared::state::State.session_docs` (pub)
- `core::shared::state::State.moves` (pub)
- `core::shared::state::State.session_tabs` (pub)
- `core::shared::state::State.names` (pub)
- `core::shared::state::State.history` (pub)
- `core::shared::state::State.drafts` (pub)
- `core::shared::tree::changes::Changes.shown` (pub(super))
- `core::shared::tree::changes::Changes.known` (pub(super))
- `core::shared::tree::changes::Changes.bases` (pub(super))
- `core::shared::tree::Tree.view` (pub)
- `core::shared::tree::Tree.structure` (pub)
- `core::shared::tree::Tree.root` (pub)
- `core::shared::tree::Tree.sel` (pub)
- `core::shared::tree::Tree.scroll` (pub)
- `core::shared::tree::Tree.scanned` (pub)
- `core::shared::tree::Tree.named_files` (pub)
- `core::shared::tree::Tree.notes_view` (pub)
- `core::shared::tree::Tree.hint_until` (pub)
- `core::shared::tree::Tree.find` (pub)
- `core::shared::tree::Tree.find_regex` (pub)
- `core::shared::tree::Tree.notes` (pub)
- `core::shared::tree::Tree.notes_files` (pub)
- `core::shared::tree::Tree.worktree` (pub)
- `core::shared::tree::Tree.deleted` (pub)
- `core::shared::tree::Tree.main_checkout` (pub)

### `graph_decisions_outside_owner`

- `core::agent::Agent::image_said → core/link` (AgentLink.naming_off)
- `core::agent::Agent::job_tick → core/jobs` (Jobs.takes_job)
- `core::agent::Agent::name_tick → core/transcript` (Threads.get)
- `core::agent::Agent::transcript_said → core/terms_io` (Terminals.slot_of_fork)
- `core::agent::asks::unasked → core/link` (AgentLink.running, AgentLink.takes_images)
- `core::agent::chat_input::pane::ChatPane::label_image → core/composer` (Composer.chips)
- `core::agent::lift::sides_msg → core/link` (AgentLink.cannot_fork)
- `core::agent::settle::settle → core/link` (AgentLink.api_ready)
- `core::app::attention::attention_tick → core/agent` (Agent.sides)
- `core::app::attention::attention_tick → core/media` (Sound.blinks, Sound.forks)
- `core::app::attention::attention_tick → core/side_chats` (SideChats.get)
- `core::app::attention::fork_turn_ended → core/agent` (Agent.sides)
- `core::app::attention::fork_turn_ended → core/side_chats` (SideChats.session_of)
- `core::app::background::place → core/agent` (Agent.threads)
- `core::app::background::place → core/transcript` (Threads.get)
- `core::app::board_deliver::board_send → core/agent` (Agent.board_slot, Agent.threads)
- `core::app::board_deliver::board_send → core/docs` (Docs.library_view)
- `core::app::board_deliver::board_send → core/transcript` (Threads.get)
- `core::app::chat::attach_tree_file → core/agent` (Agent.view)
- `core::app::chat::inputs::attach_pasted_image → core/agent` (Agent.chip_labels)
- `core::app::chat::open_panel → core/docs` (Docs.float_open, Docs.writing)
- `core::app::chat::paste_in → core/agent` (Agent.full_screen, Agent.hold, Agent.view)
- `core::app::chat::paste_in → core/docs` (Docs.writing)
- `core::app::chat::prompt::prompt_text → core/agent` (Agent.threads)
- `core::app::chat::prompt::prompt_text → core/docs` (Docs.library_view)
- `core::app::chat::prompt::prompt_text → core/transcript` (Threads.get)
- `core::app::chat::saved_for_question → core/docs` (Docs.edit_dirty, Docs.edit_path, Docs.writing)
- `core::app::chat::send_input → core/agent` (Agent.sends_image_as_link)
- `core::app::chat::send_input → core/docs` (Docs.library_view)
- `core::app::chat::toggle_chat → core/agent` (Agent.view)
- `core::app::chat_keys::back → core/agent` (Agent.input_empty, Agent.threads)
- `core::app::chat_keys::back → core/docs` (Docs.say_key)
- `core::app::chat_keys::back → core/transcript` (Threads.get)
- `core::app::chat_keys::chat_input_msg → core/agent` (Agent.slot_runs)
- `core::app::chat_keys::clear_in_cli → core/agent` (Agent.input_text, Agent.slot_runs)
- `core::app::chat_keys::remember_input → core/agent` (Agent.history_entry)
- `core::app::chat_keys::send_to_claude_code → core/agent` (Agent.input_text)
- `core::app::chat_view::ChatView::round → core/transcript` (Threads.get)
- `core::app::chat_view::ChatView::settled → core/transcript` (Threads.get)
- `core::app::chip_keys::tools::click → core/agent` (Agent.tools_cursor)
- `core::app::chip_keys::tools::doc_msg → core/agent` (Agent.tools_cursor)
- `core::app::cli::cli_blocks → core/agent` (Agent.slot_runs)
- `core::app::cli::forks::cli_ended → core/agent` (Agent.view, Agent.zendo_id)
- `core::app::cli::forks::fork_slot → core/agent` (Agent.hold)
- `core::app::cli::open_cli → core/agent` (Agent.slot_runs, Agent.threads)
- `core::app::cli::open_cli → core/transcript` (Threads.get)
- `core::app::cli::quit_off → core/agent` (Agent.quit_waits)
- `core::app::cli::send_to_cli → core/docs` (Docs.library_view)
- `core::app::code_nav::ask → core/docs` (Docs.library_view)
- `core::app::code_nav::click_read → core/docs` (Docs.read_row_text, Docs.read_scroll)
- `core::app::code_nav::click_write → core/docs` (Docs.edit_line, Docs.edit_path)
- `core::app::code_nav::comments::answered → core/docs` (Docs.held_version)
- `core::app::code_nav::comments::seen → core/codenav` (CodeNav.ready, CodeNav.serves)
- `core::app::code_nav::comments::seen → core/docs` (Docs.float_open, Docs.held_version, Docs.library_view, Docs.read_comments, Docs.writing)
- `core::app::code_nav::follow → core/docs` (Docs.edit_version, Docs.library_view)
- `core::app::code_nav::hover::ask → core/docs` (Docs.library_view)
- `core::app::code_nav::hover::moved → core/media` (Sound.focused)
- `core::app::code_nav::open → core/docs` (Docs.writing)
- `core::app::code_nav::run → core/docs` (Docs.edit_cursor, Docs.library_view)
- `core::app::code_nav::search::open_query → core/docs` (Docs.library_view)
- `core::app::code_nav::search::show → core/docs` (Docs.library_view)
- `core::app::conflict::backup_failed → core/docs` (Docs.texts_in_no_file, Docs.writes)
- `core::app::conflict::backup_failed → core/writes` (Writes.stopped_for)
- `core::app::conflict::holds_op → core/docs` (Docs.backup_holds)
- `core::app::conflict::quit → core/docs` (Docs.texts_in_no_file, Docs.writes, Docs.writing)
- `core::app::conflict::quit → core/writes` (Writes.stopped_for, Writes.unsaved)
- `core::app::count::count_selection → core/docs` (Docs.writing)
- `core::app::cursor_map::cursor_to_editor → core/docs` (Docs.edit_lines, Docs.read_cursor, Docs.read_to_source)
- `core::app::cursor_map::cursor_to_read → core/docs` (Docs.edit_cursor, Docs.read_to_shown)
- `core::app::decor_ask::ask → core/agent` (Agent.threads, Agent.view)
- `core::app::decor_ask::ask → core/docs` (Docs.find_view, Docs.float_open, Docs.highlight_asks_in)
- `core::app::delta::ask_diff → core/docs` (Docs.library_view)
- `core::app::delta::key → core/docs` (Docs.writing)
- `core::app::events::keep_session → core/agent` (Agent.threads)
- `core::app::events::keep_session → core/transcript` (Threads.get)
- `core::app::events::question_not_sent → core/agent` (Agent.threads)
- `core::app::events::question_not_sent → core/transcript` (Threads.get)
- `core::app::field_keys::clipboard → core/docs` (Docs.float_open, Docs.writing)
- `core::app::files::start_write → core/docs` (Docs.float_open)
- `core::app::files::write_note → core/docs` (Docs.edit_path, Docs.float_open)
- `core::app::files_apply::file_done → core/docs` (Docs.as_now)
- `core::app::files_apply::moves::move_file → core/docs` (Docs.moves_into)
- `core::app::files_apply::moves::undo_move → core/docs` (Docs.held_after)
- `core::app::files_open::place_when_open → core/docs` (Docs.float_open)
- `core::app::files_open::rewrap → core/docs` (Docs.library_view)
- `core::app::files_open::shown → core/docs` (Docs.writing)
- `core::app::files_open::to_line → core/docs` (Docs.read_line_count, Docs.read_row_of_line)
- `core::app::files_open::to_name → core/docs` (Docs.read_to_shown)
- `core::app::files_open::when_open → core/docs` (Docs.library_view)
- `core::app::find::find_said → core/agent` (Agent.full_screen)
- `core::app::find::make_find_list → core/docs` (Docs.is_there, Docs.library_view, Docs.titles)
- `core::app::find::open_find_with → core/agent` (Agent.full_screen)
- `core::app::find::open_find_with → core/docs` (Docs.writing)
- `core::app::find::track_recent → core/agent` (Agent.full_screen)
- `core::app::find::track_recent → core/docs` (Docs.float_open, Docs.library_view)
- `core::app::find::track_recent → core/look` (Look.open)
- `core::app::fit::chat::settle_tail → core/agent` (Agent.threads)
- `core::app::fit::chat::settle_tail → core/transcript` (Threads.get)
- `core::app::fit::chat::settle_window → core/agent` (Agent.threads, Agent.view)
- `core::app::fit::chat::settle_window → core/transcript` (Threads.get)
- `core::app::fit::fit → core/docs` (Docs.float_open)
- `core::app::fit::fit_screen → core/docs` (Docs.writes_in)
- `core::app::fit::model::fit_document → core/docs` (Docs.library_view, Docs.read_document_key)
- `core::app::fit::model::fit_read_window → core/docs` (Docs.read_scroll_in)
- `core::app::fit::model::fit_window → core/docs` (Docs.read_scroll_in)
- `core::app::fit::model::fit_written → core/docs` (Docs.written_live_in)
- `core::app::fit::model::hold_document → core/docs` (Docs.held_version, Docs.library_view, Docs.text_of)
- `core::app::fit::model::read_rows_current → core/docs` (Docs.read_document_key, Docs.read_rows_current)
- `core::app::fit::model::send → core/docs` (Docs.path_in)
- `core::app::fit::model::send_read → core/docs` (Docs.read_same_text)
- `core::app::fit::model::written_rows_current → core/docs` (Docs.written_anchor_in, Docs.written_current_in)
- `core::app::fit::reach → core/docs` (Docs.read_scroll, Docs.writing)
- `core::app::float::close_float → core/docs` (Docs.edit_path, Docs.float_open)
- `core::app::float::open_float → core/docs` (Docs.float_open, Docs.writing)
- `core::app::forks::forks_after_turn → core/agent` (Agent.sides)
- `core::app::forks::forks_after_turn → core/side_chats` (SideChats.of)
- `core::app::info::scan_tree → core/docs` (Docs.library_view, Docs.worktree_of)
- `core::app::info::split_document → core/agent` (Agent.view)
- `core::app::info::split_document → core/docs` (Docs.library_view)
- `core::app::input::key_panes → core/agent` (Agent.at_open, Agent.slash_open)
- `core::app::input::key_panes → core/docs` (Docs.tree_view)
- `core::app::input::key_screen → core/agent` (Agent.full_screen, Agent.hold)
- `core::app::jumps::click_back → core/docs` (Docs.float_open)
- `core::app::jumps::jump_to → core/docs` (Docs.read_line_count)
- `core::app::link_open::ask_link → core/docs` (Docs.library_view)
- `core::app::link_open::open_link_at_editor → core/docs` (Docs.edit_cursor, Docs.edit_line, Docs.edit_path, Docs.float_open)
- `core::app::link_open::open_link_at_transcript → core/agent` (Agent.threads, Agent.view)
- `core::app::lsp::seen → core/codenav` (CodeNav.wants_text)
- `core::app::lsp::seen → core/docs` (Docs.held_text, Docs.held_version)
- `core::app::mouse::mouse_in → core/agent` (Agent.full_screen, Agent.hold)
- `core::app::mouse::mouse_in → core/docs` (Docs.float_open)
- `core::app::mouse::place_reader → core/docs` (Docs.read_row_text, Docs.read_scroll)
- `core::app::mouse::press → core/agent` (Agent.pane_slot)
- `core::app::mouse::wheel → core/agent` (Agent.pane_slot)
- `core::app::mouse::wheel → core/docs` (Docs.writing)
- `core::app::new::loaded::start_step → core/docs` (Docs.library_view)
- `core::app::note_tabs::click_tab → core/docs` (Docs.float_open)
- `core::app::note_tabs::colors::tabs_go → core/docs` (Docs.all_tabs)
- `core::app::note_tabs::colors::whose_msg → core/docs` (Docs.tabs)
- `core::app::note_tabs::leave_and_change → core/docs` (Docs.writing)
- `core::app::note_tabs::show_active_tab → core/docs` (Docs.shows, Docs.writing)
- `core::app::note_tabs::show_tab_of_open → core/docs` (Docs.library_view)
- `core::app::note_tabs::show_tab_of_open → core/tabs` (Tabs.active)
- `core::app::note_tabs::sync_active_tab → core/docs` (Docs.follows, Docs.library_view, Docs.read_place, Docs.writing)
- `core::app::note_tabs::tab_read → core/docs` (Docs.is_there)
- `core::app::questions::question_key → core/agent` (Agent.input_empty, Agent.threads)
- `core::app::questions::question_key → core/transcript` (Threads.get)
- `core::app::read::click_annotation → core/docs` (Docs.read_head_rows, Docs.read_row_is_note)
- `core::app::read::key_read → core/docs` (Docs.read_cursor)
- `core::app::read::large::fit → core/docs` (Docs.large_open)
- `core::app::read::large::key → core/docs` (Docs.library_view)
- `core::app::read::large::opens → core/docs` (Docs.large_shows)
- `core::app::read::read_action → core/agent` (Agent.view)
- `core::app::read::read_action → core/docs` (Docs.read_selects, Docs.say_key)
- `core::app::say::start_say → core/docs` (Docs.float_open, Docs.writing)
- `core::app::selection::add_line_to_chat → core/agent` (Agent.view)
- `core::app::selection::add_line_to_chat → core/docs` (Docs.edit_cursor, Docs.edit_line, Docs.edit_path, Docs.edit_selected_text, Docs.edit_selection)
- `core::app::selection::add_to_chat → core/agent` (Agent.view)
- `core::app::selection::copy_selection → core/docs` (Docs.read_cursor)
- `core::app::selection::mouse_to_chat → core/agent` (Agent.pane_slot, Agent.view)
- `core::app::selection::mouse_to_chat → core/docs` (Docs.edit_path, Docs.float_open, Docs.read_scroll)
- `core::app::selection::transcript_text → core/agent` (Agent.threads, Agent.view)
- `core::app::side_chat::fork_side → core/agent` (Agent.sides, Agent.threads)
- `core::app::side_chat::fork_side → core/side_chats` (SideChats.session_of)
- `core::app::side_chat::fork_side → core/transcript` (Threads.get)
- `core::app::side_chat::keys::close_children_of → core/agent` (Agent.sides)
- `core::app::side_chat::keys::close_children_of → core/side_chats` (SideChats.of)
- `core::app::side_chat::keys::close_side → core/agent` (Agent.sides)
- `core::app::side_chat::keys::close_side → core/side_chats` (SideChats.shown)
- `core::app::side_chat::reopen_sides → core/agent` (Agent.sides, Agent.threads)
- `core::app::side_chat::reopen_sides → core/side_chats` (SideChats.of)
- `core::app::side_chat::reopen_sides → core/transcript` (Threads.get)
- `core::app::side_chat::send_fork → core/agent` (Agent.sides, Agent.threads)
- `core::app::side_chat::send_fork → core/side_chats` (SideChats.session_of)
- `core::app::side_chat::send_fork → core/transcript` (Threads.get)
- `core::app::side_chat::side_refused → core/agent` (Agent.sides)
- `core::app::side_chat::side_refused → core/side_chats` (SideChats.session_of)
- `core::app::spec::float_to_spec → core/docs` (Docs.edit_path)
- `core::app::spec::note_to_spec → core/docs` (Docs.float_open, Docs.library_view)
- `core::app::spec::send_to_spec → core/agent` (Agent.view)
- `core::app::spec::send_to_spec → core/docs` (Docs.library_view)
- `core::app::spec::spec_into_input → core/agent` (Agent.chip_labels, Agent.input_text, Agent.view)
- `core::app::steps::click_step → core/agent` (Agent.view)
- `core::app::steps::step_to_chat → core/agent` (Agent.view)
- `core::app::steps::toggle_step → core/agent` (Agent.threads)
- `core::app::steps::toggle_step → core/transcript` (Threads.get)
- `core::app::syntax_question::ask_agent → core/agent` (Agent.view)
- `core::app::tasks::click_task → core/docs` (Docs.read_row_of_line, Docs.read_row_text, Docs.read_scroll, Docs.writing)
- `core::app::tasks::click_task_in_write → core/docs` (Docs.edit_cursor, Docs.edit_line)
- `core::app::terminal::insert_output → core/agent` (Agent.result_text, Agent.terminal_results)
- `core::app::terminal::open_terminal → core/docs` (Docs.float_open, Docs.writing)
- `core::app::terminal::terminal_key → core/agent` (Agent.pane_slot, Agent.threads, Agent.view)
- `core::app::terminal_mouse::press_in_session → core/agent` (Agent.full_screen)
- `core::app::terminal_mouse::press_in_session → core/look` (Look.open)
- `core::app::transcript_mouse::wheel_drag → core/agent` (Agent.view)
- `core::app::tree::moved_here → core/docs` (Docs.in_root)
- `core::app::undo::resume_log → core/docs` (Docs.edit_path)
- `core::app::undo::when_written → core/docs` (Docs.edit_path)
- `core::app::version::follow_session → core/docs` (Docs.chosen_document, Docs.shows)
- `core::app::version::open_session_doc → core/docs` (Docs.shows, Docs.writing)
- `core::app::version::peek_at → core/docs` (Docs.library_view)
- `core::app::version::peeked → core/docs` (Docs.library_view)
- `core::app::version::track_session_doc → core/docs` (Docs.body_of, Docs.follows, Docs.read_place, Docs.writing)
- `core::app::wake::settle_times → core/docs` (Docs.edit_dirty, Docs.idle, Docs.last_edit, Docs.writing)
- `core::app::watch_limit::watch_limit_msg → core/agent` (Agent.free_terminal)
- `core::app::work::ask_about_delta → core/docs` (Docs.library_view)
- `core::app::work::ask_delta_head → core/docs` (Docs.library_view)
- `core::app::work::lay_recaps → core/docs` (Docs.find_view)
- `core::app::work::meta::ask_for_meta → core/docs` (Docs.edit_path, Docs.library_view)
- `core::app::work::meta::ask_meta → core/docs` (Docs.body_of)
- `core::app::work::meta::meta_done → core/docs` (Docs.body_of)
- `core::app::work::names::ask_name → core/agent` (Agent.threads)
- `core::app::work::names::ask_name → core/transcript` (Threads.get)
- `core::app::work::recap::agent_settle → core/docs` (Docs.edit_text, Docs.float_opened)
- `core::app::work::recap::keep_recap → core/docs` (Docs.titles)
- `core::app::work::recap::recap_now → core/docs` (Docs.library_view)
- `core::app::work::review::drop_old_review → core/docs` (Docs.library_view)
- `core::app::work::review::review_now → core/docs` (Docs.edit_dirty, Docs.writing)
- `core::app::work::review::start_review → core/docs` (Docs.body_of)
- `core::app::work::title::ask_for_file → core/docs` (Docs.body_of)
- `core::app::work::title::ask_for_float → core/docs` (Docs.edit_path, Docs.edit_text)
- `core::app::work::title::name_by_title → core/docs` (Docs.free_path)
- `core::app::work::title::title_into_file → core/docs` (Docs.body_of)
- `core::app::work::title::title_into_float → core/docs` (Docs.edit_path)
- `core::app::work::title::title_on_close → core/agent` (Agent.asks_title)
- `core::app::work::title::title_on_close → core/docs` (Docs.edit_text, Docs.float_opened)
- `core::app::work::title::titled → core/docs` (Docs.edit_text, Docs.float_opened)
- `core::app::work::visit_ended → core/docs` (Docs.body_of)
- `core::app::worktree::key_confirm → core/docs` (Docs.tree_view)
- `core::app::worktree::worktree_diff → core/agent` (Agent.takes_worktree_recap)
- `core::app::worktree::worktree_recap_tick → core/agent` (Agent.takes_worktree_recap)
- `core::app::write::write_edit → core/docs` (Docs.edit_anchor, Docs.edit_path)
- `core::app::write::write_key → core/docs` (Docs.edit_path)
- `core::app::write_large::start → core/docs` (Docs.large_shows, Docs.library_view)
- `core::app::write_rows::write_vertical → core/docs` (Docs.edit_cursor, Docs.edit_want_x)
- `core::codenav::CodeNav::hover → core/lsp` (Lsp.ready)
- `core::docs::Docs::apart → core/writes` (Writes.text_of)
- `core::docs::Docs::chosen → core/editor` (Writer.unsaved_of)
- `core::docs::Docs::chosen → core/writes` (Writes.text_of)
- `core::docs::Docs::conflict_said → core/conflicts` (Conflicts.text_of_zendo)
- `core::docs::Docs::conflict_said → core/writes` (Writes.text_of)
- `core::docs::Docs::give_tree → core/library` (Library.notes_of_folder, Library.notes_rev, Library.today)
- `core::docs::Docs::keep_both → core/library` (Library.body_of)
- `core::docs::Docs::library_news → core/writes` (Writes.waiting_paths)
- `core::docs::Docs::loaded_into_editors → core/conflicts` (Conflicts.holds)
- `core::docs::Docs::loaded_into_editors → core/editor` (Writer.unsaved_of, Writer.written_docs)
- `core::docs::Docs::loaded_into_editors → core/library` (Library.text_of)
- `core::docs::Docs::loaded_into_editors → core/writes` (Writes.waits)
- `core::docs::Docs::logs_said → core/logs` (Logs.view)
- `core::docs::Docs::outside → core/library` (Library.waiting_load)
- `core::docs::Docs::writes_update → core/writes` (Writes.runs)
- `core::docs::library::Library::peek_said → core/peek` (Peek.on)
- `core::docs::loads::said → core/library` (Library.open_note)
- `core::docs::loads::said → core/writes` (Writes.unsaved)
- `core::docs::loads::save → core/library` (Library.shared_body_of, Library.waiting_load)
- `core::docs::loads::save → core/writes` (Writes.new_again)
- `core::docs::loads::seen_failed → core/library` (Library.waiting_load)
- `core::docs::loads::seen_failed → core/writes` (Writes.unsaved)

### `graph_platform_to_pillar`

- `runtime::platform::exit_words::fn → core::docs::Docs` (reads), weight 12
- `runtime::platform::exit_words::fn → core::docs::writes::view::View` (reads), weight 12
- `runtime::platform::exit_words::fn → core::docs::writes::Writes` (reads), weight 12
- `runtime::platform::perform::fn → core::agent::chat_input::cmd::News` (reads), weight 12
- `runtime::platform::perform::fn → core::agent::jobs::Msg` (reads), weight 12
- `runtime::platform::perform::fn → core::agent::side_chats::forks::Told` (reads), weight 12
- `runtime::platform::sources::Sources → core::agent::board_link::BoardWatch` (has, reads), weight 12
- `runtime::platform::sources_polled::BoardEye → core::agent::board_link::BoardWatch` (reads, uses), weight 12
- `runtime::platform::writer::fn → core::docs::conflicts::Cmd` (reads), weight 12
- `runtime::platform::driver::Driver → core::agent::background::Msg` (uses), weight 8
- `runtime::platform::driver::Driver → core::agent::board::Sub` (uses), weight 8
- `runtime::platform::driver::Driver → core::agent::chat_input::composer::composer_msg::Msg` (uses), weight 8
- `runtime::platform::driver::Driver → core::agent::cmd::Cmd` (uses), weight 8
- `runtime::platform::driver::Driver → core::agent::link::cmd::Cmd` (uses), weight 8
- `runtime::platform::driver::Driver → core::agent::Msg` (uses), weight 8
- `runtime::platform::driver::Driver → core::agent::terms_io::TermCmd` (uses), weight 8
- `runtime::platform::driver::Driver → core::agent::terms_io::Msg` (uses), weight 8
- `runtime::platform::driver::Driver → core::agent::transcript::Msg` (uses), weight 8
- `runtime::platform::driver::Driver → core::docs::cmd::Cmd` (uses), weight 8
- `runtime::platform::driver::Driver → core::docs::conflicts::Cmd` (uses), weight 8
- `runtime::platform::driver::Driver → core::docs::editor::read::Msg` (uses), weight 8
- `runtime::platform::driver::Driver → core::docs::editor::read::plain::PlainMsg` (uses), weight 8
- `runtime::platform::driver::Driver → core::docs::editor::Msg` (uses), weight 8
- `runtime::platform::driver::Driver → core::docs::find::cmd::Cmd` (uses), weight 8
- `runtime::platform::driver::Driver → core::docs::library::msg::Msg` (uses), weight 8
- `runtime::platform::driver::Driver → core::docs::library::msg::News` (uses), weight 8
- `runtime::platform::driver::Driver → core::docs::plain::PlainMsg` (uses), weight 8
- `runtime::platform::driver::Driver → core::docs::plain::TreePlain` (uses), weight 8
- `runtime::platform::driver::Driver → core::docs::plain::WorkPlain` (uses), weight 8
- `runtime::platform::driver::Driver → core::docs::plain::FindPlain` (uses), weight 8
- `runtime::platform::driver::Driver → core::docs::plain_editor::EditorPlain` (uses), weight 8
- `runtime::platform::driver::Driver → core::docs::plain_library::LibraryPlain` (uses), weight 8
- `runtime::platform::driver::Driver → core::docs::tree::msg::Msg` (uses), weight 8
- `runtime::platform::driver::Driver → core::docs::writes::msg::News` (uses), weight 8
- `runtime::platform::driver::Driver → core::media::attention::Msg` (uses), weight 8
- `runtime::platform::driver::Driver → core::media::music::Msg` (uses), weight 8
- `runtime::platform::driver::Driver → core::screen::pointer::msg::Msg` (uses), weight 8
- `runtime::platform::driver::Driver → core::screen::rekey::msg::Cmd` (uses), weight 8
- `runtime::platform::driver::Driver → core::screen::status::Msg` (uses), weight 8
- `runtime::platform::driver::Driver → core::screen::tips::Msg` (uses), weight 8
- `runtime::platform::driver_screen::Screen → core::screen::rekey::KeyTarget` (uses), weight 8
- `runtime::platform::driver_screen::Screen → core::screen::rekey::FloatButton` (uses), weight 8
- `runtime::platform::driver::steps::Terminal → core::screen::copies::Cmd` (uses), weight 8
- `runtime::platform::driver::steps::Terminal → core::screen::pointer::msg::Msg` (uses), weight 8
- `runtime::platform::executor::Executor → core::agent::cmd::Cmd` (uses), weight 8
- `runtime::platform::executor::Executor → core::agent::link::cmd::Cmd` (uses), weight 8
- `runtime::platform::executor::Executor → core::agent::Msg` (uses), weight 8
- `runtime::platform::executor::Executor → core::docs::cmd::Cmd` (uses), weight 8
- `runtime::platform::executor::Executor → core::docs::library::msg::Cmd` (uses), weight 8
- `runtime::platform::executor::Executor → core::docs::tree::Cmd` (uses), weight 8
- `runtime::platform::executor::Executor → core::docs::writes::msg::Cmd` (uses), weight 8
- `runtime::platform::exit::fn → core::docs::cmd::Cmd` (uses), weight 8
- `runtime::platform::exit::fn → core::screen::status::Msg` (uses), weight 8
- `runtime::platform::lane::fn → core::agent::chat_input::cmd::Cmd` (uses), weight 8
- `runtime::platform::lane::fn → core::agent::cmd::Cmd` (uses), weight 8
- `runtime::platform::lane::fn → core::docs::cmd::Cmd` (uses), weight 8
- `runtime::platform::lane::fn → core::docs::library::msg::Cmd` (uses), weight 8
- `runtime::platform::lane::fn → core::docs::tree::Cmd` (uses), weight 8
- `runtime::platform::lane::fn → core::screen::rekey::msg::Cmd` (uses), weight 8
- `runtime::platform::perform::fn → core::agent::agent_log::Msg` (uses), weight 8
- `runtime::platform::perform::fn → core::agent::agent_log::Cmd` (uses), weight 8
- `runtime::platform::perform::fn → core::agent::background::Msg` (uses), weight 8
- `runtime::platform::perform::fn → core::agent::background::Cmd` (uses), weight 8
- `runtime::platform::perform::fn → core::agent::cmd::Cmd` (uses), weight 8
- `runtime::platform::perform::fn → core::agent::Msg` (uses), weight 8
- `runtime::platform::perform::fn → core::codenav::outs::Cmd` (uses), weight 8
- `runtime::platform::perform::fn → core::machine::codex_trust::Msg` (uses), weight 8
- `runtime::platform::perform::fn → core::screen::copies::Msg` (uses), weight 8
- `runtime::platform::perform::fn → core::screen::look::fonts::Msg` (uses), weight 8
- `runtime::platform::perform::fn → core::screen::look::Cmd` (uses), weight 8
- `runtime::platform::services::Services → core::agent::cmd::Cmd` (uses), weight 8
- `runtime::platform::services::Services → core::agent::link::cmd::Cmd` (uses), weight 8
- `runtime::platform::services::Services → core::agent::terms_io::TermCmd` (uses), weight 8
- `runtime::platform::services::Services → core::agent::terms_io::News` (uses), weight 8
- `runtime::platform::services::Services → core::codenav::lsp::msgs::LspCmd` (uses), weight 8
- `runtime::platform::services::Services → core::codenav::outs::Cmd` (uses), weight 8
- `runtime::platform::services::Services → core::docs::cmd::Cmd` (uses), weight 8
- `runtime::platform::services::Services → core::docs::find::cmd::Cmd` (uses), weight 8
- `runtime::platform::services::Services → core::docs::find::cmd::WorkerCmd` (uses), weight 8
- `runtime::platform::services::Services → core::docs::find::msg::News` (uses), weight 8
- `runtime::platform::services::Services → core::media::Cmd` (uses), weight 8
- `runtime::platform::services::Services → core::media::music::Msg` (uses), weight 8
- `runtime::platform::sources::fn → core::docs::library::msg::News` (uses), weight 8
- `runtime::platform::sources::fn → core::docs::tree::News` (uses), weight 8
- `runtime::platform::sources::fn → core::screen::status::Msg` (uses), weight 8
- `runtime::platform::sources::Sinks → core::agent::background::Msg` (has), weight 8
- `runtime::platform::sources::Sinks → core::agent::board_link::msg::Msg` (has), weight 8
- `runtime::platform::sources::Sinks → core::docs::library::msg::News` (has), weight 8
- `runtime::platform::sources::Sinks → core::machine::syntax_ask::Msg` (has), weight 8
- `runtime::platform::sources::Sinks → core::screen::status::Msg` (has), weight 8
- `runtime::platform::sources::Sources → core::agent::board::Sub` (uses), weight 8
- `runtime::platform::sources_polled::fn → core::agent::background::Msg` (uses), weight 8
- `runtime::platform::sources_polled::fn → core::agent::board_link::msg::Msg` (uses), weight 8
- `runtime::platform::sources_polled::fn → core::agent::board_link::BoardWatch` (uses), weight 8
- `runtime::platform::sources_polled::BoardEye → core::agent::board_link::msg::Msg` (uses), weight 8
- `runtime::platform::terminal::effects::fn → core::media::attention::SafeCmd` (uses), weight 8
- `runtime::platform::terminal::effects::fn → core::media::SafeCmd` (uses), weight 8
- `runtime::platform::terminal::effects::fn → core::screen::copies::Cmd` (uses), weight 8
- `runtime::platform::terminal::effects::fn → core::screen::look::fonts::SafeCmd` (uses), weight 8
- `runtime::platform::terminal::effects::fn → core::screen::look::SafeCmd` (uses), weight 8
- `runtime::platform::terminal::start::fn → core::docs::library::msg::News` (uses), weight 8
- `runtime::platform::terminal::start::fn → core::machine::version::Msg` (uses), weight 8
- `runtime::platform::terminal::start::fn → core::media::music::Output` (uses), weight 8
- `runtime::platform::terminal::start::fn → core::media::music::Msg` (uses), weight 8
- `runtime::platform::terminal::start::fn → core::screen::tips::Msg` (uses), weight 8
- `runtime::platform::terminal::start::Start → core::media::music::Output` (has), weight 8
- `runtime::platform::tree_watch::fn → core::docs::tree::News` (uses), weight 8
- `runtime::platform::tree_watch::Sinks → core::docs::tree::News` (has), weight 8
- `runtime::platform::tree_watch::Sinks → core::machine::watch_limit::Msg` (has), weight 8
- `runtime::platform::tree_watch::Sinks → core::screen::status::Msg` (has), weight 8
- `runtime::platform::tree_watch::Known → core::docs::tree::News` (uses), weight 8
- `runtime::platform::tree_watching::Told → core::machine::watch_limit::Msg` (has), weight 8
- `runtime::platform::tree_watching::Told → core::screen::status::Msg` (has), weight 8
- `runtime::platform::tree_watching::Watching → core::machine::watch_limit::Msg` (uses), weight 8
- `runtime::platform::tree_watching::Watching → core::screen::status::Msg` (uses), weight 8
- `runtime::platform::writer::fn → core::docs::cmd::Cmd` (uses), weight 8
- `runtime::platform::writer::fn → core::docs::msg::News` (uses), weight 8
- `runtime::platform::writer::fn → core::docs::writes::msg::Cmd` (uses), weight 8
- `runtime::platform::writer::fn → core::docs::writes::msg::News` (uses), weight 8
- `runtime::platform::writer::Shared → core::docs::writes::msg::News` (has, uses), weight 8
- `runtime::platform::writer::Writer → core::docs::writes::msg::News` (uses), weight 8
- `runtime::platform::driver::Driver → runtime::agent::perform_board::Cursor` (has, reads), weight 0
- `runtime::platform::driver::Driver → runtime::screen::pointer::Mouse` (reads), weight 0
- `runtime::platform::driver_screen::Screen → runtime::screen::pointer::Mouse` (has, reads), weight 0
- `runtime::platform::driver::steps::Terminal → runtime::screen::pointer::Mouse` (has), weight 0
- `runtime::platform::driver::steps::Terminal → runtime::screen::pointer::fn` (uses), weight 0
- `runtime::platform::executor::Executor → runtime::agent::agent_gate::Release` (uses), weight 0
- `runtime::platform::executor::Executor → runtime::agent::agent_gate::AgentGate` (has), weight 0
- `runtime::platform::perform::fn → runtime::agent::perform_forks::fn` (uses), weight 0
- `runtime::platform::perform::fn → runtime::codenav::lsp_servers::fn` (uses), weight 0
- `runtime::platform::perform::fn → runtime::docs::perform_backup::fn` (uses), weight 0
- `runtime::platform::perform::fn → runtime::docs::perform_docs::fn` (uses), weight 0
- `runtime::platform::perform::fn → runtime::docs::perform_files::fn` (uses), weight 0
- `runtime::platform::perform::fn → runtime::docs::perform_link::fn` (uses), weight 0
- `runtime::platform::perform::fn → runtime::docs::perform_view::fn` (uses), weight 0
- `runtime::platform::perform::fn → runtime::docs::tree_git_base::fn` (uses), weight 0
- `runtime::platform::perform::fn → runtime::machine::perform_settings::fn` (uses), weight 0
- `runtime::platform::perform::fn → runtime::screen::perform_fonts::fn` (uses), weight 0
- `runtime::platform::services::Services → runtime::agent::board_worker::JournalWorker` (has, uses), weight 0
- `runtime::platform::services::Services → runtime::codenav::lsp_servers::Servers` (has, reads, uses), weight 0
- `runtime::platform::services::Services → runtime::docs::find::fn` (uses), weight 0
- `runtime::platform::services::Services → runtime::docs::find::worker::Settings` (uses), weight 0
- `runtime::platform::services::Services → runtime::docs::find::worker::Worker` (has, uses), weight 0
- `runtime::platform::services::Services → runtime::media::music::Speaker` (has, uses), weight 0
- `runtime::platform::services::Services → runtime::media::perform_music::fn` (uses), weight 0
- `runtime::platform::services::Services → runtime::screen::copy_worker::Copying` (has, reads, uses), weight 0
- `runtime::platform::sources::Sources → runtime::machine::syntax_watch::fn` (uses), weight 0
- `runtime::platform::syntax_load::Loader → runtime::machine::syntax_watch::fn` (uses), weight 0
- `runtime::platform::terminal::fn → runtime::screen::pointer::Mouse` (uses), weight 0
- `runtime::platform::terminal::effects::fn → runtime::screen::pointer::fn` (uses), weight 0
- `runtime::platform::terminal::frame::Shown → runtime::screen::pointer::Mouse` (has), weight 0

### `graph_root_fan_out`

- `root → core/agent` (has, reads, uses)
- `root → core/agent_log` (has, uses)
- `root → core/background` (has, reads, uses)
- `root → core/base_pick` (has, reads, uses)
- `root → core/chat_input` (uses)
- `root → core/codenav` (has, reads, uses)
- `root → core/codex_trust` (has, reads, uses)
- `root → core/composer` (uses)
- `root → core/conflicts` (reads, uses)
- `root → core/copies` (has, uses)
- `root → core/docs` (has, reads, uses)
- `root → core/editor` (has, uses)
- `root → core/find` (reads, uses)
- `root → core/help` (has, reads, uses)
- `root → core/hold` (uses)
- `root → core/jobs` (reads, uses)
- `root → core/key_seq` (has, reads, uses)
- `root → core/large` (uses)
- `root → core/library` (reads, uses)
- `root → core/link_open` (has, uses)
- `root → core/logs` (uses)
- `root → core/look` (has, reads, uses)
- `root → core/media` (has, reads, uses)
- `root → core/meta` (uses)
- `root → core/names` (reads, uses)
- `root → core/pointer` (has, reads, uses)
- `root → core/recaps` (uses)
- `root → core/rekey` (has, reads, uses)
- `root → core/reviews` (reads, uses)
- `root → core/side` (has, reads, uses)
- `root → core/side_chats` (reads, uses)
- `root → core/status` (has, reads, uses)
- `root → core/syntax_ask` (has, reads, uses)
- `root → core/tabs` (reads, uses)
- `root → core/terms_io` (uses)
- `root → core/tips` (has, reads, uses)
- `root → core/titles` (reads, uses)
- `root → core/transcript` (has, reads, uses)
- `root → core/tree` (reads, uses)
- `root → core/version` (has, reads, uses)
- `root → core/watch_limit` (has, reads, uses)
- `root → core/whose` (uses)
- `root → core/work` (reads, uses)
- `root → core/writes` (reads, uses)

### `graph_pillar_lcom4_agent`

- `core/agent: {agent, board_link, chat_input, composer, hold, images, jobs, link, meta, names, recaps, reviews, side_chats, terms_io, titles, transcript}` (part)
- `core/agent: {agent_log}` (part)
- `core/agent: {background}` (part)

### `graph_pillar_lcom4_codenav`

- `core/codenav: {codenav, comments, hover, lsp, nav, occ}` (part)

### `graph_pillar_lcom4_docs`

- `core/docs: {base_pick}` (part)
- `core/docs: {conflicts, docs, editor, find, large, library, logs, peek, tabs, tree, whose, work, writes}` (part)
- `core/docs: {link_open}` (part)

### `graph_pillar_lcom4_machine`

- `core/machine: {codex_trust}` (part)
- `core/machine: {syntax_ask}` (part)
- `core/machine: {version}` (part)
- `core/machine: {watch_limit}` (part)

### `graph_pillar_lcom4_media`

- `core/media: {attention, media, music}` (part)

### `graph_pillar_lcom4_screen`

- `core/screen: {copies}` (part)
- `core/screen: {fonts, look, picker}` (part)
- `core/screen: {help}` (part)
- `core/screen: {key_seq}` (part)
- `core/screen: {pointer}` (part)
- `core/screen: {rekey}` (part)
- `core/screen: {side}` (part)
- `core/screen: {status}` (part)
- `core/screen: {tips}` (part)

### `graph_component_cycle_cut`

- `core::agent::Agent → core::app::chat_view::ChatView` (has, uses), weight 2
- `core::agent::Msg → core::app::chat_view::msg::Msg` (has), weight 2
- `core::agent::out::Out → core::app::chat_view::msg::Out` (has), weight 2
- `core::agent::view::fn → core::app::chat_view::ChatView` (uses), weight 2
- `core::agent::view::fn → core::app::chat_view::msg::Msg` (uses), weight 2
- `core::agent::view::fn → core::app::chat_view::msg::Out` (uses), weight 2
- `core::docs::cmd::Cmd → core::app::task::Task` (uses), weight 2
- `core::docs::loads::fn → core::app::task::Task` (uses), weight 2
- `core::docs::Docs → core::app::cmd::Cmd` (uses), weight 2
- `core::docs::out::Out → core::app::cmd::Cmd` (has), weight 2
- `core::docs::out::Out → core::app::task::Task` (has, uses), weight 2

### `graph_top_cycle_cut`

- `text::highlight::Kind → core::shared::theme::Theme` (reads, uses), weight 12
- `text::ink::Hue → core::shared::theme::Theme` (reads, uses), weight 12
- `atomic::lock::fn → setup::config::paths::fn` (uses), weight 8
- `mcp::fn → setup::exe::fn` (uses), weight 8
- `responsiveness::Run → core::shared::telemetry::Trigger` (has), weight 8
- `responsiveness::Run → core::shared::telemetry::Event` (uses), weight 8
- `responsiveness::Responsiveness → core::shared::telemetry::Trigger` (uses), weight 8
- `responsiveness::Responsiveness → core::shared::telemetry::Event` (has, uses), weight 8
- `setup::doctor::checks::fn → runtime::media::music::fn` (uses), weight 8
- `setup::doctor::checks::fn → runtime::platform::syntax_load::fn` (uses), weight 8
- `text::code::themed::fn → core::shared::theme::Theme` (uses), weight 8
- `text::find_member::fn → core::shared::find_rules::Verdict` (uses), weight 8
- `text::find_member::fn → core::shared::find_rules::FindRules` (uses), weight 8
- `text::ink::Hue → core::shared::ink::fn` (uses), weight 8
- `text::ink::Hue → core::shared::theme::fn` (uses), weight 8
- `text::ink::Ink → core::shared::theme::Theme` (uses), weight 8
- `text::ink::Row → core::shared::theme::Theme` (uses), weight 8
- `text::markdown::Rendered → core::shared::ink::fn` (uses), weight 8
- `text::markdown::Rendered → core::shared::theme::Theme` (uses), weight 8
- `text::markdown::themed::fn → core::shared::ink::fn` (uses), weight 8
- `text::markdown::themed::fn → core::shared::theme::Theme` (uses), weight 8
- `text::session_ids::fn → core::shared::fn` (uses), weight 8
- `text::terminal::fn → core::shared::fn` (uses), weight 8

### `tea_components_without_shape`

- `core/attention` (no view)
- `core/base_pick` (no view)
- `core/board_link` (no view)
- `core/chat_input` (no view)
- `core/codex_trust` (no view)
- `core/comments` (no view)
- `core/composer` (no view)
- `core/hold` (no view)
- `core/hover` (no view)
- `core/images` (no view)
- `core/jobs` (no view)
- `core/key_seq` (no view)
- `core/link_open` (no view)
- `core/meta` (no view)
- `core/names` (no view)
- `core/occ` (no view)
- `core/peek` (no view)
- `core/recaps` (no view)
- `core/reviews` (no view)
- `core/side_chats` (no view)
- `core/tips` (no view)
- `core/titles` (no view)
- `core/transcript` (no view)
- `core/whose` (no view)

### `tea_edges_past_the_parent`

- `core::app::after::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::app::attention::fn → core::agent::side_chats::SideChats` (reads), weight 9
- `core::app::background::fn → core::agent::transcript::thread::Thread` (reads, uses), weight 9
- `core::app::background::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::app::board_deliver::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::app::board_deliver::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::branch::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::branch::fn → core::docs::tree::view::View` (reads), weight 9
- `core::app::chat::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::app::chat::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::chat_keys::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::app::chat::prompt::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::app::chat::prompt::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::chat_view::ChatView → core::agent::transcript::threads::Threads` (reads, uses), weight 9
- `core::app::chat_view::fn → core::agent::transcript::threads::Threads` (reads, uses), weight 9
- `core::app::cli::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::app::cli::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::cli::fn → core::docs::writes::Writes` (reads), weight 9
- `core::app::code_nav::comments::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::code_nav::hover::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::code_nav::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::code_nav::occurrences::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::code_nav::search::fn → core::docs::find::view::View` (reads), weight 9
- `core::app::code_nav::search::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::conflict::fn → core::docs::conflicts::view::View` (reads), weight 9
- `core::app::conflict::fn → core::docs::writes::view::View` (reads), weight 9
- `core::app::conflict::fn → core::docs::writes::Writes` (reads), weight 9
- `core::app::count::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::app::count::fn → core::docs::find::view::View` (reads), weight 9
- `core::app::decor_ask::fn → core::docs::find::view::View` (reads), weight 9
- `core::app::delta::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::events::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::app::field_keys::fn → core::docs::tree::view::View` (reads), weight 9
- `core::app::files::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::files_open::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::find::fn → core::docs::find::view::View` (reads), weight 9
- `core::app::find::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::fit::chat::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::app::fit::model::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::forks::io::fn → core::agent::side_chats::SideChats` (reads), weight 9
- `core::app::forks::fn → core::agent::side_chats::SideChats` (reads), weight 9
- `core::app::chat_view::frozen::Kept → core::agent::transcript::frozen::Frozen` (has, reads, uses), weight 9
- `core::app::info::fn → core::agent::side_chats::SideChats` (reads), weight 9
- `core::app::info::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::input::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::input::fn → core::docs::tree::view::View` (reads), weight 9
- `core::app::jumps::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::jumps::fn → core::docs::tabs::history::Went` (reads), weight 9
- `core::app::link_open::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::lsp::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::new::loaded::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::note_tabs::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::note_tabs::fn → core::docs::tabs::Tabs` (reads, uses), weight 9
- `core::app::note_tabs::fn → core::docs::tabs::View` (reads, uses), weight 9
- `core::app::overlays::fn → core::docs::conflicts::view::View` (reads), weight 9
- `core::app::overlays::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::questions::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::app::read::large::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::selection::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::shown::fn → core::agent::transcript::lay::ItemInks` (reads, uses), weight 9
- `core::app::side_chat::fn → core::agent::side_chats::SideChats` (reads), weight 9
- `core::app::side_chat::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::app::side_chat::keys::fn → core::agent::side_chats::SideChats` (reads), weight 9
- `core::app::side_info::fn → core::agent::side_chats::SideChats` (reads), weight 9
- `core::app::spec::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::app::spec::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::steps::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::app::steps::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::note_tabs::colors::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::note_tabs::colors::fn → core::docs::tree::view::View` (reads), weight 9
- `core::app::chip_keys::tools::fn → core::agent::side_chats::SideChats` (reads), weight 9
- `core::app::chip_keys::tools::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::tree::fn → core::docs::tree::view::View` (reads), weight 9
- `core::app::version::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::wake::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::app::wake::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::wake::fn → core::docs::tree::view::View` (reads), weight 9
- `core::app::work::fn → core::docs::find::view::View` (reads), weight 9
- `core::app::work::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::work::meta::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::work::names::fn → core::agent::names::Names` (reads), weight 9
- `core::app::work::names::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::app::work::recap::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::work::review::fn → core::agent::jobs::Jobs` (reads), weight 9
- `core::app::work::review::fn → core::agent::reviews::Reviews` (reads), weight 9
- `core::app::work::review::fn → core::docs::library::view::View` (reads), weight 9
- `core::app::work::title::fn → core::agent::titles::Titles` (reads), weight 9
- `core::app::worktree::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::app::worktree::fn → core::docs::tree::view::View` (reads), weight 9
- `core::app::write_large::fn → core::docs::library::view::View` (reads), weight 9
- `core::ui::chat::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::ui::chat_input::fn → core::docs::library::view::View` (reads), weight 9
- `core::ui::conflict::fn → core::docs::conflicts::view::View` (reads), weight 9
- `core::ui::conflict::fn → core::docs::conflicts::view::Window` (reads), weight 9
- `core::ui::delta_pane::fn → core::docs::library::view::View` (reads), weight 9
- `core::ui::delta_pane::fn → core::docs::work::base::Base` (reads), weight 9
- `core::ui::delta_pane::fn → core::docs::work::view::View` (reads), weight 9
- `core::ui::find::fn → core::docs::find::view::View` (reads), weight 9
- `core::ui::find::fn → core::docs::find::view::Row` (reads, uses), weight 9
- `core::ui::find_query::fn → core::docs::find::view::View` (reads), weight 9
- `core::ui::find_symbols::fn → core::docs::find::view::View` (reads), weight 9
- `core::ui::layout::fn → core::docs::library::view::View` (reads), weight 9
- `core::ui::layout::fn → core::docs::work::view::View` (reads), weight 9
- `core::ui::read::fn → core::docs::library::view::View` (reads), weight 9
- `core::ui::read_plan::fn → core::docs::library::view::View` (reads), weight 9
- `core::ui::review::fn → core::agent::jobs::Jobs` (reads), weight 9
- `core::ui::review::fn → core::agent::reviews::Reviews` (reads), weight 9
- `core::ui::side_tabs::fn → core::agent::side_chats::SideChats` (reads), weight 9
- `core::ui::side_tabs::fn → core::agent::transcript::threads::Threads` (reads), weight 9
- `core::ui::status::fn → core::docs::find::view::View` (reads), weight 9
- `core::ui::status::fn → core::docs::library::view::View` (reads), weight 9
- `core::ui::status::fn → core::docs::work::view::View` (reads), weight 9
- `core::ui::tree::fn → core::docs::library::view::View` (reads), weight 9
- `core::ui::tree::fn → core::docs::tree::view::View` (reads, uses), weight 9
- `core::ui::tree_strip::fn → core::docs::tree::view::View` (reads), weight 9
- `core::agent::lift::fn → core::agent::chat_input::composer::composer_edit::EditOut` (uses), weight 6
- `core::agent::lift::fn → core::agent::chat_input::composer::composer_msg::Out` (uses), weight 6
- `core::agent::out::InputOut → core::agent::chat_input::composer::at::AtKey` (has), weight 6
- `core::app::after::fn → core::agent::transcript::lay::after::fn` (uses), weight 6
- `core::app::after::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::background::fn → core::agent::transcript::thread::fn` (uses), weight 6
- `core::app::board_deliver::fn → core::agent::side_chats::names::fn` (uses), weight 6
- `core::app::branch::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::chat::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::chat::asks::fn → core::agent::side_chats::names::fn` (uses), weight 6
- `core::app::chat::inputs::fn → core::agent::chat_input::composer::chips::fn` (uses), weight 6
- `core::app::chat_keys::fn → core::agent::side_chats::names::fn` (uses), weight 6
- `core::app::chat_keys::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::chat::prompt::fn → core::agent::transcript::thread::fn` (uses), weight 6
- `core::app::chat::prompt::fn → core::agent::transcript::thread::Thread` (uses), weight 6
- `core::app::chat::prompt::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::chat_view::settle::Then → core::agent::transcript::laid::RowPlace` (has), weight 6
- `core::app::chat_view::ChatView → core::agent::transcript::laid::RowPlace` (has, uses), weight 6
- `core::app::chat_view::ChatView → core::agent::transcript::laid::follow::fn` (uses), weight 6
- `core::app::cli::fn → core::agent::chat_input::composer::chips::fn` (uses), weight 6
- `core::app::cli::fn → core::agent::chat_input::composer::fn` (uses), weight 6
- `core::app::cli::fn → core::agent::side_chats::names::fn` (uses), weight 6
- `core::app::cli::forks::fn → core::agent::side_chats::names::fn` (uses), weight 6
- `core::app::cli::forks::fn → core::agent::transcript::thread::fn` (uses), weight 6
- `core::app::code_nav::comments::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::code_nav::hover::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::code_nav::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::code_nav::occurrences::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::cursor_map::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::date_keys::fn → core::docs::editor::Out` (uses), weight 6
- `core::app::decor_ask::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::delta::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::events::fn → core::agent::side_chats::names::fn` (uses), weight 6
- `core::app::events::said::fn → core::agent::hold::fn` (uses), weight 6
- `core::app::events::said::fn → core::agent::jobs::Out` (uses), weight 6
- `core::app::files::fn → core::agent::titles::fn` (uses), weight 6
- `core::app::files::fn → core::docs::editor::Out` (uses), weight 6
- `core::app::files_apply::fn → core::docs::editor::Out` (uses), weight 6
- `core::app::files::news::fn → core::docs::writes::msg::Out` (uses), weight 6
- `core::app::files_open::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::find::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::find::fn → core::docs::find::msg::Out` (uses), weight 6
- `core::app::fit::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::fit::chat::fn → core::agent::transcript::laid::follow::fn` (uses), weight 6
- `core::app::fit::chat::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::fit::model::fn → core::docs::editor::geometry::Body` (uses), weight 6
- `core::app::fit::model::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::fit::place::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::forks::io::Then → core::agent::side_chats::names::fn` (uses), weight 6
- `core::app::forks::io::fn → core::agent::side_chats::fn` (uses), weight 6
- `core::app::forks::fn → core::agent::side_chats::names::fn` (uses), weight 6
- `core::app::forks::fn → core::agent::transcript::thread::fn` (uses), weight 6
- `core::app::fresh::fn → core::agent::transcript::thread::fn` (uses), weight 6
- `core::app::chat_view::frozen::Kept → core::agent::transcript::frozen::Msg` (uses), weight 6
- `core::app::chat_view::frozen::Kept → core::agent::transcript::thread::Thread` (uses), weight 6
- `core::app::info::fn → core::agent::transcript::thread::fn` (uses), weight 6
- `core::app::info::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::input::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::jumps::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::jumps::fn → core::docs::tabs::Out` (uses), weight 6
- `core::app::library::fn → core::docs::library::out::Out` (uses), weight 6
- `core::app::library_said::fn → core::docs::library::out::Out` (uses), weight 6
- `core::app::link_open::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::mouse::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::note_tabs::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::note_tabs::fn → core::docs::tabs::Out` (uses), weight 6
- `core::app::questions::fn → core::agent::transcript::thread::Thread` (uses), weight 6
- `core::app::read::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::read::fn → core::docs::editor::Out` (uses), weight 6
- `core::app::read::large::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::say::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::selection::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::selection::copy::fn → core::docs::editor::Out` (uses), weight 6
- `core::app::shown::Shown → core::agent::transcript::laid::RowPlace` (uses), weight 6
- `core::app::shown::Shown → core::agent::transcript::laid::Laid` (has, uses), weight 6
- `core::app::shown::Shown → core::agent::transcript::lay::fn` (uses), weight 6
- `core::app::shown::Shown → core::agent::transcript::lay::ItemInks` (uses), weight 6
- `core::app::shown::Shown → core::agent::transcript::lay::after::fn` (uses), weight 6
- `core::app::shown::Shown → core::agent::transcript::lay::steps::fn` (uses), weight 6
- `core::app::shown::Shown → core::docs::editor::geometry::map::fn` (uses), weight 6
- `core::app::side_chat::fn → core::agent::chat_input::composer::chips::fn` (uses), weight 6
- `core::app::side_chat::fn → core::agent::chat_input::composer::fn` (uses), weight 6
- `core::app::side_chat::fn → core::agent::side_chats::names::fn` (uses), weight 6
- `core::app::side_chat::fn → core::agent::side_chats::fn` (uses), weight 6
- `core::app::side_chat::fn → core::agent::transcript::thread::fn` (uses), weight 6
- `core::app::side_chat::keys::fn → core::agent::side_chats::names::fn` (uses), weight 6
- `core::app::side_info::fn → core::agent::side_chats::names::fn` (uses), weight 6
- `core::app::side_info::fn → core::agent::transcript::thread::fn` (uses), weight 6
- `core::app::spec::fn → core::agent::transcript::thread::fn` (uses), weight 6
- `core::app::spec::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::step::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::syntax_question::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::note_tabs::colors::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::note_tabs::colors::fn → core::docs::tabs::whose::Whose` (uses), weight 6
- `core::app::tasks::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::terminal::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::chip_keys::tools::fn → core::agent::transcript::thread::fn` (uses), weight 6
- `core::app::chip_keys::tools::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::chat_view::transcript::places::Places → core::agent::transcript::laid::RowPlace` (has), weight 6
- `core::app::tree::fn → core::docs::tree::msg::Out` (uses), weight 6
- `core::app::undo::fn → core::docs::editor::Out` (uses), weight 6
- `core::app::undo::fn → core::docs::writes::msg::Out` (uses), weight 6
- `core::app::wake::fn → core::agent::hold::fn` (uses), weight 6
- `core::app::wake::fn → core::agent::transcript::lay::after::fn` (uses), weight 6
- `core::app::work::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::work::fn → core::docs::work::msg::Out` (uses), weight 6
- `core::app::work::meta::fn → core::agent::meta::fn` (uses), weight 6
- `core::app::work::names::fn → core::agent::names::fn` (uses), weight 6
- `core::app::work::names::fn → core::agent::names::Out` (uses), weight 6
- `core::app::work::names::fn → core::agent::transcript::thread::fn` (uses), weight 6
- `core::app::work::review::fn → core::agent::reviews::Review` (uses), weight 6
- `core::app::work::review::fn → core::agent::reviews::fn` (uses), weight 6
- `core::app::work::review::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::app::work::title::fn → core::agent::meta::fn` (uses), weight 6
- `core::app::work::title::fn → core::agent::titles::fn` (uses), weight 6
- `core::app::work::title::fn → core::agent::titles::Out` (uses), weight 6
- `core::app::worktree::fn → core::agent::transcript::thread::fn` (uses), weight 6
- `core::app::write::fn → core::docs::editor::Out` (uses), weight 6
- `core::app::write_rows::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::codenav::CodeNav → core::codenav::nav::comments::Out` (uses), weight 6
- `core::codenav::CodeNav → core::codenav::nav::hover::Out` (uses), weight 6
- `core::codenav::CodeNav → core::codenav::nav::occ::Out` (uses), weight 6
- `core::ui::caret::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::ui::chat::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::ui::chip_view::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::ui::cli::fn → core::agent::transcript::thread::fn` (uses), weight 6
- `core::ui::conflict::fn → core::docs::conflicts::text::Row` (uses), weight 6
- `core::ui::conflict::fn → core::docs::conflicts::view::fn` (uses), weight 6
- `core::ui::find::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::ui::float::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::ui::frame::Frame → core::docs::editor::writer::pass::Pass` (has), weight 6
- `core::ui::layers::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::ui::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::ui::overlays::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::ui::screen::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::ui::status::fn → core::docs::library::prompt::FilePrompt` (uses), weight 6
- `core::ui::tab_row::fn → core::agent::transcript::lay::after::fn` (uses), weight 6
- `core::ui::tab_row::fn → core::docs::tabs::whose::Whose` (uses), weight 6
- `core::ui::thread_chips::themed::fn → core::agent::transcript::lay::chips::fn` (uses), weight 6
- `core::ui::write::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::ui::write::write_shown::fn → core::docs::editor::writer::pass::Pass` (uses), weight 6
- `core::agent::Agent → core::app::chat_view::ChatView` (has, uses), weight 2
- `core::agent::Msg → core::app::chat_view::msg::Msg` (has), weight 2
- `core::agent::out::Out → core::app::chat_view::msg::Out` (has), weight 2
- `core::agent::view::fn → core::app::chat_view::ChatView` (uses), weight 2
- `core::agent::view::fn → core::app::chat_view::msg::Msg` (uses), weight 2
- `core::agent::view::fn → core::app::chat_view::msg::Out` (uses), weight 2
- `core::docs::cmd::Cmd → core::app::task::Task` (uses), weight 2
- `core::docs::loads::fn → core::app::task::Task` (uses), weight 2
- `core::docs::Docs → core::app::cmd::Cmd` (uses), weight 2
- `core::docs::out::Out → core::app::cmd::Cmd` (has), weight 2
- `core::docs::out::Out → core::app::task::Task` (has, uses), weight 2

### `tea_components_without_alone_test`

- `core/agent` (names `core::agent::chat_input::composer::composer_msg::Msg`, `core::agent::chat_input::composer::tools::Msg`, `core::agent::chat_input::composer::window::Msg`, `core::agent::meta::Msg`, `core::agent::recaps::Cmd`, `core::agent::recaps::Msg`, `core::agent::recaps::News`, `core::agent::reviews::Msg`, `core::app::chat_view::msg::Msg`)
- `core/docs` (names `core::app::task::Task`, `core::docs::tabs::whose::Facts`, `core::docs::tabs::whose::Files`, `core::docs::tabs::whose::Msg`, `core::docs::tabs::whose::Whose`)
- `core/root` (names `core::agent::chat_input::cmd::Cmd`, `core::agent::chat_input::cmd::News`, `core::agent::chat_input::composer::composer_msg::Msg`, `core::agent::chat_input::composer::window::Msg`, `core::agent::chat_input::pane::Msg`, `core::agent::hold::Msg`, `core::agent::jobs::Out`, `core::agent::side_chats::Msg`, `core::agent::side_chats::forks::Cmd`, `core::agent::side_chats::forks::Told`, `core::agent::terms_io::Msg`, `core::agent::terms_io::News`, `core::agent::terms_io::TermCmd`, `core::agent::transcript::Msg`, `core::agent::transcript::ask::Choice`, `core::agent::transcript::frozen::Frozen`, `core::agent::transcript::frozen::Msg`, `core::agent::transcript::laid::Laid`, `core::agent::transcript::laid::Work`, `core::agent::transcript::thread::Thread`, `core::agent::transcript::threads::Threads`, `core::docs::conflicts::Cmd`, `core::docs::conflicts::Found`, `core::docs::conflicts::Msg`, `core::docs::conflicts::News`, `core::docs::conflicts::Side`, `core::docs::conflicts::Version`, `core::docs::conflicts::Versions`, `core::docs::editor::Cmd`, `core::docs::editor::Msg`, `core::docs::editor::News`, `core::docs::editor::Out`, `core::docs::editor::kinds::Mode`, `core::docs::editor::writer::pass::Pass`, `core::docs::find::cmd::Cmd`, `core::docs::find::cmd::WorkerCmd`, `core::docs::find::msg::Out`, `core::docs::large::Cmd`, `core::docs::large::Failure`, `core::docs::large::News`, `core::docs::large::Scan`, `core::docs::large::Stamp`, `core::docs::large::draft::Draft`, `core::docs::large::draft::Saved`, `core::docs::large::draft::Written`, `core::docs::large::registry::Msg`, `core::docs::large::view::View`, `core::docs::library::msg::Cmd`, `core::docs::library::msg::Msg`, `core::docs::library::msg::News`, `core::docs::library::out::Out`, `core::docs::library::worktree::TreeAct`, `core::docs::tabs::Cmd`, `core::docs::tabs::Msg`, `core::docs::tabs::SessionMsg`, `core::docs::tabs::whose::Files`, `core::docs::tabs::whose::Msg`, `core::docs::tabs::whose::Whose`, `core::docs::tree::msg::Msg`, `core::docs::work::msg::Cmd`, `core::docs::work::msg::Msg`, `core::docs::work::msg::News`, `core::docs::writes::msg::Cmd`, `core::docs::writes::msg::News`, `core::media::attention::SafeCmd`, `core::media::music::Msg`, `core::screen::look::fonts::Cmd`)

### `tea_edges_through_the_root`

- `core/agent → core/codex_trust` (routed)
- `core/agent → core/docs` (routed)
- `core/agent → core/look` (routed)
- `core/agent → core/media` (routed)
- `core/agent → core/pointer` (routed)
- `core/agent → core/rekey` (routed)
- `core/agent → core/status` (routed)
- `core/background → core/agent_log` (routed)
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
- `core/link_open → core/agent` (routed)
- `core/link_open → core/codenav` (routed)
- `core/link_open → core/docs` (routed)
- `core/link_open → core/look` (routed)
- `core/link_open → core/status` (routed)
- `core/look → core/agent` (routed)
- `core/look → core/docs` (routed)
- `core/look → core/help` (routed)
- `core/look → core/media` (routed)
- `core/look → core/status` (routed)
- `core/media → core/status` (routed)
- `core/pointer → core/agent` (routed)
- `core/pointer → core/codenav` (routed)
- `core/pointer → core/docs` (routed)
- `core/pointer → core/link_open` (routed)
- `core/pointer → core/look` (routed)
- `core/pointer → core/status` (routed)
- `core/rekey → core/help` (routed)
- `core/rekey → core/status` (routed)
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
- `numbers.graph_decisions_outside_owner` (issue 363)
- `numbers.graph_platform_to_pillar` (issue 363)
- `numbers.graph_public_model_fields` (issue 363)
- `numbers.graph_root_fan_out` (issue 301)
- `numbers.graph_split_structs` (by design 2026-12-13)
- `numbers.graph_top_cycle_cut` (issue 188)
- `numbers.tea_components_without_alone_test` (issue 187)
- `numbers.tea_components_without_shape` (issue 187)
- `numbers.tea_edges_through_the_root` (issue 301)
- `alone_programs.lsp_end_all` (by design 2026-12-12)
- `alone_programs.project_structure` (by design 2026-12-12)
- `alone_programs.write_mode_copies` (by design 2026-12-12)
- `alone_programs.zz_scan` (by design 2026-12-12)
- `external_programs.crates/zendo-runtime/src/agent/acp.rs` (by design 2026-11-20)
- `external_programs.crates/zendo-runtime/src/agent/api/cli.rs` (by design 2026-11-20)
- `external_programs.crates/zendo-runtime/src/board/mod.rs` (by design 2026-11-20)
- `external_programs.crates/zendo-runtime/src/board/tools_posts.rs` (by design 2026-11-20)
- `external_programs.crates/zendo-runtime/src/docs/disk.rs` (by design 2026-11-20)
- `external_programs.crates/zendo-runtime/src/lsp/programs.rs` (by design 2026-12-10)
- `external_programs.crates/zendo-runtime/src/lsp/session.rs` (by design 2026-12-10)
- `external_programs.crates/zendo-runtime/src/runtime/agent/perform_forks.rs` (by design 2026-11-20)
- `external_programs.crates/zendo-runtime/src/runtime/media/music/output.rs` (by design 2026-11-20)
- `external_programs.crates/zendo-runtime/src/runtime/platform/clipboard.rs` (by design 2026-11-20)
- `external_programs.crates/zendo-runtime/src/runtime/platform/terminal_sound.rs` (by design 2026-11-20)
- `external_programs.crates/zendo-runtime/src/session/pty.rs` (by design 2026-11-20)
- `external_programs.crates/zendo-runtime/src/setup/fonts/recipe.rs` (by design 2026-11-20)
- `external_programs.crates/zendo-runtime/src/setup/fonts/remote.rs` (by design 2026-11-20)
- `external_programs.crates/zendo-runtime/src/setup/sync/git.rs` (by design 2026-11-20)
- `external_programs.crates/zendo-runtime/src/setup/sync/mod.rs` (by design 2026-11-20)
- `external_programs.src/bin/` (by design 2026-11-20)
- `external_programs.src/main.rs` (by design 2026-11-20)
- `external_programs.src/setup/doctor/agent_checks.rs` (by design 2026-11-20)
- `external_programs.src/setup/doctor/fonts.rs` (by design 2026-11-20)
- `external_programs.src/setup/doctor/mod.rs` (by design 2026-11-20)
- `external_programs.src/setup/doctor/setup.rs` (by design 2026-11-20)
- `external_programs.src/setup/doctor/upgrade.rs` (by design 2026-11-20)
- `own_writes.crates/zendo-runtime/src/agent/acp.rs` (by design 2026-11-18)
- `own_writes.crates/zendo-runtime/src/atomic.rs` (by design 2026-11-18)
- `own_writes.crates/zendo-runtime/src/atomic/in_place.rs` (by design 2026-12-13)
- `own_writes.crates/zendo-runtime/src/atomic/lock.rs` (by design 2026-12-13)
- `own_writes.crates/zendo-runtime/src/board/journal.rs` (by design 2026-11-18)
- `own_writes.crates/zendo-runtime/src/runtime/platform/clipboard.rs` (by design 2026-11-18)
- `own_writes.crates/zendo-runtime/src/runtime/platform/perform.rs` (by design 2026-11-18)
- `own_writes.crates/zendo-runtime/src/runtime/platform/tty.rs` (by design 2026-12-13)
- `own_writes.crates/zendo-runtime/src/session/pty.rs` (by design 2026-11-18)
- `own_writes.crates/zendo-runtime/src/setup/fonts/install.rs` (by design 2026-11-18)
- `own_writes.crates/zendo-runtime/src/setup/fonts/mod.rs` (by design 2026-11-18)
- `own_writes.crates/zendo-runtime/src/setup/state.rs` (by design 2026-11-18)
- `own_writes.crates/zendo-runtime/src/setup/sync/lock.rs` (by design 2026-12-13)
- `own_writes.crates/zendo-runtime/src/setup/sync/mirror.rs` (by design 2026-12-13)
- `own_writes.crates/zendo-runtime/src/setup/sync/pull.rs` (by design 2026-12-13)
- `own_writes.crates/zendo-runtime/src/telemetry/log.rs` (by design 2026-12-13)
- `own_writes.crates/zendo-tea-demo/src/runtime/safe_file.rs` (by design 2026-12-13)
- `own_writes.crates/zendo-tea-demo/src/runtime/telemetry.rs` (by design 2026-12-13)
- `own_writes.crates/zendo-tea-demo/src/runtime/test_folder.rs` (by design 2026-12-13)
- `own_writes.crates/zendo-test-support/src/test_folder.rs` (by design 2026-12-13)
- `own_writes.src/bin/` (by design 2026-11-18)
- `own_writes.src/setup/doctor/upgrade.rs` (by design 2026-11-18)
- `rename_writes.crates/zendo-runtime/src/atomic.rs` (by design 2026-11-29)
- `rename_writes.crates/zendo-runtime/src/atomic/backup.rs` (by design 2026-11-29)
- `rename_writes.crates/zendo-runtime/src/board/beats.rs` (by design 2026-11-29)
- `rename_writes.crates/zendo-runtime/src/board/journal.rs` (by design 2026-11-29)
- `rename_writes.crates/zendo-runtime/src/runtime/docs/perform_files.rs` (by design 2026-11-29)
- `rename_writes.crates/zendo-runtime/src/runtime/platform/perform.rs` (by design 2026-11-29)
- `rename_writes.crates/zendo-runtime/src/setup/answers.rs` (by design 2026-11-29)
- `rename_writes.crates/zendo-runtime/src/setup/fonts/install.rs` (by design 2026-11-29)
- `rename_writes.crates/zendo-runtime/src/setup/sync/` (by design 2026-12-13)
- `rename_writes.src/setup/doctor/fix.rs` (by design 2026-11-29)
- `system_calls.crates/zendo-runtime/src/board/mod.rs` (by design 2026-12-13)
- `system_calls.crates/zendo-runtime/src/procs/macos.rs` (by design 2026-12-13)
- `system_calls.crates/zendo-runtime/src/procs/mod.rs` (by design 2026-12-13)
- `system_calls.crates/zendo-runtime/src/runtime/platform/tty.rs` (by design 2026-12-13)
- `system_calls.crates/zendo-runtime/src/session/pty.rs` (by design 2026-12-13)
- `system_calls.crates/zendo-runtime/src/session/pty_io.rs` (by design 2026-12-13)
- `system_calls.crates/zendo-runtime/src/session/stops.rs` (by design 2026-12-13)
- `system_calls.crates/zendo-runtime/src/session/teller.rs` (by design 2026-12-13)
- `system_calls.crates/zendo-runtime/src/setup/config/change.rs` (by design 2026-12-13)
- `system_calls.crates/zendo-test-support/src/testing/waits.rs` (by design 2026-12-13)
- `system_calls.src/bin/zendo-mock-panic/main.rs` (by design 2026-12-13)
