//! The failure of a command that panics, for each kind of answer.
use super::{Cmd, Context, FileOp, Msg, Own, Refusal, caught, guarded, name_of};
use crate::core::app::{SafeCmd, Task, Visible};
use crate::core::chat_input::{Cmd as ChatCmd, Msg as ChatMsg, News};
use crate::core::docs::large as docs_large;
use crate::core::shared::disk::Opened;
use crate::core::shared::tree::base::AtBase;
use crate::core::terms_io::TermCmd;
use crate::core::{
    agent, app, attention, conflicts, docs, fonts, jobs, library, pointer, recaps, status, tabs,
    tips, tree, work, writes,
};
use crate::runtime::perform;
use crate::text::decor::{DeltaText, DiffAsk};
use crate::text::windows;
use crate::text::windows::Read;
use ratatui::layout::Rect;
use tokio::sync::mpsc;

fn panics(_: Cmd, _: &Context) -> Vec<Msg> {
    panic!("a defect in a command");
}

fn failed(command: Cmd) -> Vec<Msg> {
    guarded(panics, command, &Context::default())
}

// COMMAND-2, FAIL-1, FAIL-2: a write that panics answers as a write that failed: the core shows
// the failure and keeps the text as not saved.
#[test]
fn a_write_that_panics_answers_with_its_failure() {
    let note = failed(Cmd::docs(writes::Cmd::Write {
        path: "/r/a.md".into(),
        body: "text".into(),
        base: None,
        queued: false,
        new: false,
    }));
    assert!(
        matches!(&note[..], [Msg::Docs(docs::News::Writes(writes::News::Written { path, result: Err(error) }))] if path.ends_with("a.md") && error.contains("a defect in a command")),
        "{note:?}"
    );
    let state = failed(Cmd::Write {
        file: Own::State,
        text: "{}".into(),
    });
    assert!(
        matches!(&state[..], [Msg::Wrote { file: Own::State, failure: Some(error) }] if error.contains("a defect in zendo")),
        "{state:?}"
    );
    let file = failed(Cmd::File(FileOp::Delete {
        path: "/r/a.md".into(),
    }));
    assert!(
        matches!(
            &file[..],
            [Msg::FileDone {
                op: FileOp::Delete { .. },
                result: Err(Refusal::Failed(_))
            }]
        ),
        "{file:?}"
    );
}

// COMMAND-2, FAIL-1: an answer that holds no failure ends the wait of the core, and the failure
// comes beside it; a command with no answer tells its failure alone. The name is the kind of the
// command, with none of its data.
#[test]
fn a_read_that_panics_ends_the_wait_and_tells_the_failure() {
    let wrap = app::Wrap::Prose(80);
    let open = failed(Cmd::docs(library::Cmd::OpenDocument {
        ticket: 7,
        path: "/r/a.md".into(),
        text: Some("a secret text".into()),
        wrap,
        visible: Visible {
            line: 0,
            lead: 0,
            height: 10,
            margin: 2,
        },
    }));
    assert!(
        matches!(&open[..], [Msg::Docs(docs::News::Library(library::News::Opened { ticket: 7, kept: None, read: None, .. })), Msg::Status(status::Msg::CommandFailed { command, error })] if command == "OpenDocument" && error.contains("a defect in a command")),
        "{open:?}"
    );
    let tips = failed(Cmd::Tips {
        ask: tips::Cmd::Load(Default::default()),
        layers: Default::default(),
    });
    assert!(
        matches!(&tips[..], [Msg::Status(status::Msg::CommandFailed { command, .. })] if command == "Tips"),
        "{tips:?}"
    );
    assert_eq!(
        name_of(&Cmd::Safe(SafeCmd::Attention(attention::SafeCmd::Ring))),
        "Attention"
    );
}

// A6b draft (read off the loop), FAIL-1, COMP-6: a scan or a read of a large document that panics
// answers with its ticket and the failure, through the docs group, so that the document does not
// wait for it.
#[test]
fn a_read_of_a_large_document_that_panics_answers_its_ticket() {
    use crate::core::docs::News::Large;
    use crate::core::docs::large::{self, Failure, News};
    let ticket = app::Latest::<()>::default().start().0;
    let read = Read {
        kind: windows::Kind::Place,
        bytes: 0..64,
    };
    let part = docs_large::Part::Place;
    let answer = failed(Cmd::Large(large::LargeCmd::Read {
        doc: 2,
        part,
        ticket,
        path: "/r/big.md".into(),
        read,
        check: Box::default(),
    }));
    assert!(
        matches!(&answer[..], [Msg::Docs(Large(News::Read { doc: 2, ticket: t, answer: Err(Failure::Failed(error)), .. }))] if *t == ticket && error.contains("a defect")),
        "{answer:?}"
    );
    let scan = failed(Cmd::Large(large::LargeCmd::Index {
        doc: 2,
        ticket,
        path: "/r/big.md".into(),
        known: None,
        held: Vec::new(),
    }));
    assert!(
        matches!(
            &scan[..],
            [Msg::Docs(Large(News::Indexed {
                doc: 2,
                answer: Err(Failure::Failed(_)),
                ..
            }))]
        ),
        "{scan:?}"
    );
}

// A command that does not panic gives its messages as they are.
#[test]
fn a_command_that_ends_gives_its_messages() {
    fn tells(_: Cmd, _: &Context) -> Vec<Msg> {
        vec![Msg::Tick]
    }
    assert!(matches!(
        &guarded(
            tells,
            Cmd::Safe(SafeCmd::Attention(attention::SafeCmd::Ring)),
            &Context::default()
        )[..],
        [Msg::Tick]
    ));
}

// COMMAND-2, FAIL-1 (R2C-20): each command whose answer the core waits for gives that answer
// when it panics, so the wait of the core ends: the answer of "nothing found" with the failure
// beside it, or the answer that holds the failure.
#[test]
fn each_command_with_an_answer_gives_it_when_it_panics() {
    let told = |messages: &[Msg]| matches!(messages.last(), Some(Msg::Status(status::Msg::CommandFailed { error, .. })) if error.contains("a defect in a command"));
    let state = failed(Cmd::LoadState { root: "/r".into() });
    assert!(
        matches!(&state[..], [Msg::StateLoaded(saved), _] if saved.state.show_recap)
            && told(&state),
        "the state of a first start: {state:?}"
    );
    let files = failed(Cmd::agent(ChatCmd::ListFiles { session: 2 }));
    assert!(
        matches!(&files[..], [Msg::Agent(agent::Msg::Chat(ChatMsg::News(News::FilesListed { session: 2, files }))), _] if files.is_empty())
            && told(&files),
        "{files:?}"
    );
    let read = || {
        Cmd::agent(jobs::Cmd::Recaps(recaps::Cmd::Input {
            candidates: Vec::new(),
            auto: true,
        }))
    };
    assert_eq!(name_of(&read()), "RecapInput");
    let recap = failed(read());
    assert!(
        matches!(
            &recap[..],
            [
                Msg::Agent(agent::Msg::Jobs(jobs::Msg::Read(recaps::News::Input {
                    auto: true,
                    input: None
                }))),
                _
            ]
        ) && told(&recap),
        "{recap:?}"
    );
    let dropped = failed(Cmd::agent(ChatCmd::DroppedFiles {
        text: "a.md".into(),
    }));
    assert!(
        matches!(&dropped[..], [Msg::Agent(agent::Msg::Chat(ChatMsg::News(News::Dropped { text, files: None }))), _] if text == "a.md")
            && told(&dropped),
        "{dropped:?}"
    );
    let structure = failed(Cmd::docs(tree::Cmd::LoadStructure { root: "/r".into() }));
    assert!(
        matches!(&structure[..], [Msg::Docs(docs::News::Tree(tree::News::Structure(now)))] if matches!(&now.structure, Some(Err(error)) if error.contains("a defect in a command"))),
        "{structure:?}"
    );
}

// COMMAND-2, FAIL-1 (R2C-20): each command of the library whose answer it waits for gives that
// answer when it panics, with the failure beside it: the folders of a question, the marks of the
// tree.
#[test]
fn each_command_of_the_library_with_an_answer_gives_it_when_it_panics() {
    let told = |messages: &[Msg]| matches!(messages.last(), Some(Msg::Status(status::Msg::CommandFailed { error, .. })) if error.contains("a defect in a command"));
    let folders = failed(Cmd::docs(library::Cmd::ListFolders {
        root: "/r".into(),
        parent: "docs".into(),
    }));
    assert!(
        matches!(&folders[..], [Msg::Docs(docs::News::Library(library::News::Folders { parent, .. })), _] if parent == "docs")
            && told(&folders),
        "{folders:?}"
    );
    let marks = failed(Cmd::docs(library::Cmd::HashFiles {
        ticket: app::Latest::<()>::default().start().0,
        root: "/r".into(),
        known: Vec::new(),
    }));
    assert!(
        matches!(
            &marks[..],
            [
                Msg::Docs(docs::News::Library(library::News::Marked { .. })),
                _
            ]
        ),
        "{marks:?}"
    );
}

// COMMAND-2, FONT-38: a set of a font that panics ends the wait of the font list with its own
// answer, which holds the failure for the flash line.
#[test]
fn a_set_of_a_font_that_panics_gives_its_answer() {
    let font = failed(Cmd::Fonts(fonts::Cmd::Set {
        recipes: "/r/fonts.toml".into(),
        terminal: "kitty".into(),
        family: "Iosevka Term".into(),
        name: "Iosevka".into(),
    }));
    assert!(
        matches!(&font[..], [Msg::Fonts(fonts::Msg::Set { family, name, result: Err(error) })] if family == "Iosevka Term" && name == "Iosevka" && error.contains("a defect in a command")),
        "{font:?}"
    );
}

// COMMAND-2, FAIL-1, SUB-3 (R2C-20): a look and a scan that the core asked for run on threads of
// the sources: a panic there sends the failure too, and the scan its answer, which the tree
// waits for.
#[test]
fn a_look_and_a_scan_that_panic_send_their_failure() {
    use crate::core::shared::tree::{Scan, Want};
    let (sink, mut answers) = mpsc::unbounded_channel();
    caught(
        &sink,
        &Cmd::docs(library::Cmd::LookAtDisk(Default::default())),
        || panic!("a defect in a look"),
    );
    let look = answers.try_recv();
    assert!(
        matches!(&look, Ok(Msg::Status(status::Msg::CommandFailed { command, error })) if command == "LookAtDisk" && error.contains("a defect in a look")),
        "{look:?}"
    );
    let scan = Scan {
        root: "/r".into(),
        want: Want::Under {
            under: "docs".into(),
            text: false,
        },
        notes: None,
        named: Vec::new(),
    };
    caught(&sink, &Cmd::docs(tree::Cmd::ScanTree(scan.clone())), || {
        panic!("a defect in a scan")
    });
    let (answer, failure) = (answers.try_recv(), answers.try_recv());
    assert!(
        matches!(&answer, Ok(Msg::Docs(docs::News::Tree(tree::News::Scanned(found)))) if found.scan == scan && matches!(&found.changes, Some(Err(error)) if error.contains("a defect in a scan"))),
        "{answer:?}"
    );
    assert!(matches!(
        failure,
        Ok(Msg::Status(status::Msg::CommandFailed { .. }))
    ));
    caught(
        &sink,
        &Cmd::Safe(SafeCmd::Attention(attention::SafeCmd::Ring)),
        || {},
    );
    assert!(
        answers.try_recv().is_err(),
        "a work that ends sends nothing"
    );
}

// COMMAND-2, FAIL-1, VIEW-7 (D26-1), COMP-6: a diff of the delta pane that panics answers through
// the docs group that it failed, with the key of its input: the model can ask again and keeps the
// diff it shows. The failure keeps the name `Diff` that the command had before the docs group.
#[test]
fn a_diff_that_panics_answers_that_it_failed() {
    use crate::core::work::{Cmd as WorkCmd, News};
    let ask = DiffAsk {
        key: 7,
        path: "/r/a.md".into(),
        label: String::new(),
        old: String::new(),
        new: String::new(),
        width: 40,
    };
    let answers = failed(Cmd::docs(WorkCmd::Diff(Box::new(ask))));
    let failed_diff = |command: &str| command == "Diff";
    assert!(
        matches!(&answers[..], [Msg::Docs(docs::News::Work(News::DiffFailed(7))), Msg::Status(status::Msg::CommandFailed { command, .. })] if failed_diff(command)),
        "{answers:?}"
    );
}

// COMMAND-2, FAIL-1, WORK-8, COMP-6: the text of the changes of the note keeps the name
// `DeltaText` of the command before the docs group: a failure of it shows that name.
#[test]
fn the_text_of_the_changes_keeps_its_name() {
    let ask = DeltaText {
        label: String::new(),
        rel: "a.md".into(),
        old: String::new(),
        new: String::new(),
    };
    let answers = failed(Cmd::docs(work::Cmd::DeltaText(Box::new(ask))));
    assert!(
        matches!(&answers[..], [Msg::Status(status::Msg::CommandFailed { command, .. })] if command == "DeltaText"),
        "{answers:?}"
    );
}

// COMMAND-2, FAIL-1, WRITE-23, COMP-6: a command of a backup that panics answers through the docs
// group with the failure, which the question of the backup shows, and no status failure comes;
// the kind keeps the name `Reconcile` for a status failure in case the answer stops holding it.
#[test]
fn a_command_of_a_backup_that_panics_answers_its_failure() {
    use crate::core::conflicts::{Cmd as BackupCmd, Found};
    let look = Cmd::docs(BackupCmd::Look {
        path: "/r/a.md".into(),
    });
    assert_eq!(name_of(&look), "Reconcile");
    let answers = failed(look);
    let failure = |found: &Found| matches!(found, Found::Failed(error) if error.contains("a defect in a command"));
    assert!(
        matches!(&answers[..], [Msg::Docs(docs::News::Conflicts(conflicts::News::Found { path, found }))] if path.ends_with("a.md") && failure(found)),
        "{answers:?}"
    );
}

// COMMAND-2, FAIL-1, NAMES-15, NAMES-19, NAMES-21: the commands of the link keep the names that
// they had before the agent group; the search and the check of the light model that panic find no
// light model, and a question to it that panics answers with the failure, which the link shows
// once.
#[test]
fn the_commands_of_the_link_keep_their_names_and_answer_when_they_panic() {
    use crate::core::link::{Cmd as LinkCmd, Find, Msg as LinkMsg, News as LinkNews, Question};
    use crate::core::shared::agent::Cmd as AgentCmd;
    use crate::core::shared::agent::api::Api;
    use crate::setup::config::Kind;
    let api = Api {
        path: "claude".into(),
        model: "haiku".into(),
        effort: None,
        env: Default::default(),
    };
    let find = Find {
        kind: Kind::Claude,
        names: None,
        hints: None,
        env: Default::default(),
    };
    let start = LinkCmd::StartAgent {
        command: "agent".into(),
        env: Default::default(),
        root: "/r".into(),
        log: "/r/log".into(),
    };
    let forget = AgentCmd::Forget { key: "k".into() };
    let names: Vec<String> = [
        start,
        LinkCmd::Agent(forget),
        LinkCmd::FindApi(find.clone()),
        LinkCmd::CheckApi(api.clone()),
    ]
    .into_iter()
    .map(|cmd| name_of(&Cmd::agent(cmd)))
    .collect();
    assert_eq!(names, ["StartAgent", "Agent", "FindApi", "CheckApi"]);
    let news = |messages: Vec<Msg>| match &messages[..] {
        [Msg::Agent(agent::Msg::Link(LinkMsg::News(news))), ..] => format!("{news:?}"),
        other => panic!("no news of the link: {other:?}"),
    };
    assert_eq!(
        news(failed(Cmd::agent(LinkCmd::FindApi(find)))),
        "ApiFound { names: None, hints: None }"
    );
    assert_eq!(
        news(failed(Cmd::agent(LinkCmd::CheckApi(api.clone())))),
        "ApiChecked(None)"
    );
    let ask = Cmd::agent(LinkCmd::AskApi {
        api,
        question: Question::Image("/a.png".into()),
        prompt: "name".into(),
        image: None,
    });
    assert_eq!(name_of(&ask), "AskApi");
    let answers = failed(ask);
    assert!(
        matches!(&answers[..], [Msg::Agent(agent::Msg::Link(LinkMsg::News(LinkNews::Answer { question: Question::Image(_), result: Err(error) })))] if error.contains("a defect in a command")),
        "{answers:?}"
    );
}

// COMMAND-2, FAIL-1, WRITE-20, TICKET-1: the question of a backup to the light model that panics
// answers its ticket through the docs group with the failure, which the question shows, and keeps
// the name `AskApi` that it had before the backups asked it.
#[test]
fn a_question_of_a_backup_to_the_light_model_that_panics_answers_its_ticket() {
    use crate::core::conflicts::Cmd as BackupCmd;
    use crate::core::shared::agent::api::Api;
    let api = Api {
        path: "claude".into(),
        model: "haiku".into(),
        effort: None,
        env: Default::default(),
    };
    let ask = Cmd::docs(BackupCmd::Explain {
        api,
        ticket: 3,
        prompt: "why".into(),
    });
    assert_eq!(name_of(&ask), "AskApi");
    let answers = failed(ask);
    assert!(
        matches!(&answers[..], [Msg::Docs(docs::News::Conflicts(conflicts::News::Explained { ticket: 3, answer: Err(error) }))] if error.contains("a defect in a command")),
        "{answers:?}"
    );
}

// COMMAND-2, FAIL-1, TABS-21, COMP-6: a question whose files the tabs show that panics shows its
// failure by the name `TabsWhose`, as before it went through the docs group.
#[test]
fn a_question_of_the_tabs_that_panics_keeps_its_name() {
    let ticket = app::Latest::<()>::default().start().0;
    let ask = Cmd::docs(docs::Cmd::Tabs {
        session: 0,
        ask: tabs::Cmd::Whose {
            ticket,
            files: Default::default(),
        },
    });
    assert_eq!(name_of(&ask), "TabsWhose");
    let answers = failed(ask);
    assert!(
        matches!(&answers[..], [Msg::Status(status::Msg::CommandFailed { command, .. })] if command == "TabsWhose"),
        "{answers:?}"
    );
}

// COMMAND-2, FAIL-1, BUDGET-1, DOC-23, COMP-6: the commands of the editor keep the names that they
// had before the docs group: a failure of the room of a save shows `Spare`, and of the message of
// an annotation `Annotation`.
#[test]
fn the_commands_of_the_editor_keep_their_names() {
    use crate::core::editor::Cmd as EditorCmd;
    let spare = failed(Cmd::docs(EditorCmd::Spare { bytes: 64 }));
    assert!(
        matches!(&spare[..], [Msg::Status(status::Msg::CommandFailed { command, .. })] if command == "Spare"),
        "{spare:?}"
    );
}

// COMMAND-2, FAIL-1, COMP-6, TICKET-1: the commands of the find panel keep the names that they had
// before the docs group: `Find` for its worker, `FindMeta` for the titles of files and
// `FindPreview` for the file of its preview, whose failure answers its ticket with no file.
#[test]
fn the_commands_of_the_find_panel_keep_their_names() {
    use crate::core::find::{Cmd as FindCmd, News, WorkerCmd};
    let find = |ask| Cmd::docs(ask);
    assert_eq!(
        name_of(&find(FindCmd::Worker(WorkerCmd::Stop { seq: 1 }))),
        "Find"
    );
    assert_eq!(
        name_of(&find(FindCmd::Titles { paths: Vec::new() })),
        "FindMeta"
    );
    // The titles that a failure leaves unread: none, and the failure beside them.
    let titles = failed(find(FindCmd::Titles { paths: Vec::new() }));
    assert!(
        matches!(&titles[..], [Msg::Docs(docs::News::Find(News::Titles(read))), Msg::Status(_)] if read.is_empty()),
        "{titles:?}"
    );
    let ticket = app::Latest::<()>::default().start().0;
    let preview = failed(find(FindCmd::Preview {
        ticket,
        path: "/r/a.md".into(),
        line: 0,
        width: 80,
        height: 20,
    }));
    assert!(
        matches!(&preview[..], [Msg::Docs(docs::News::Find(News::Preview { ticket: t, note: None, kept: None })), Msg::Status(status::Msg::CommandFailed { command, .. })] if *t == ticket && command == "FindPreview"),
        "{preview:?}"
    );
}

// WORK-17, FAIL-1: a read of the base of the delta that panics answers its ticket with a missing
// base and the failure, so that the delta says why and shows no new file.
#[test]
fn a_read_of_the_delta_base_that_panics_says_why() {
    use crate::core::work::{Cmd as WorkCmd, News};
    let ticket = app::Latest::<()>::default().start().0;
    let ask = Cmd::docs(WorkCmd::Read {
        rel: "a.md".into(),
        ticket,
        root: "/r".into(),
        rev: None,
    });
    assert_eq!(
        name_of(&ask),
        "Read",
        "the name of the read before the docs group"
    );
    let read = failed(ask);
    let why = |read: &AtBase| {
        read.text.is_none()
            && read
                .said
                .unread
                .as_deref()
                .is_some_and(|m| m.contains("a defect"))
    };
    assert!(
        matches!(&read[..], [Msg::Docs(docs::News::Work(News::Read { rel, read, .. })), ..] if rel == "a.md" && why(read)),
        "{read:?}"
    );
}

// COMMAND-2, COMMAND-10, FAIL-1 (issue #186): the loop writes the escapes, the bell and the read
// of the screen to its terminal, and the executor aborts the task of a cancel, before `perform`.
// `perform` refuses such a command with a panic, and in the program the guard gives its failure to
// the core as a message, so a command that reaches `perform` by a defect shows: the read of the
// screen by COMMAND-2, and the safe commands by COMMAND-10.
#[test]
fn a_command_that_the_runtime_takes_before_perform_fails_in_perform() {
    use crate::text::select::{Region, Selection};
    let ticket = app::Latest::<()>::default().start().0;
    let selection = Selection::start(Region::Note, Rect::default(), 0, 0);
    let before = [
        Cmd::Safe(SafeCmd::Fonts(fonts::SafeCmd::Escape("\x1b[1m".into()))),
        Cmd::Safe(SafeCmd::Attention(attention::SafeCmd::Ring)),
        Cmd::Pointer(pointer::Cmd::ReadScreen(selection)),
        Cmd::Safe(SafeCmd::Cancel(Task::Preview, ticket)),
    ];
    for command in before {
        let name = name_of(&command);
        let answer = guarded(perform::perform, command, &Context::default());
        assert!(
            matches!(&answer[..], [Msg::Status(status::Msg::CommandFailed { command, error })] if *command == name && error.contains("handled before perform")),
            "{name}: {answer:?}"
        );
    }
}

// FAIL-1, COMP-6: a command of the terminals keeps the name `Term` in a failure, as before it went
// through the agent group.
#[test]
fn a_command_of_the_terminals_keeps_its_name() {
    assert_eq!(name_of(&Cmd::agent(TermCmd::StopAll)), "Term");
}

// FAIL-1, COMP-6, TICKET-1: a question about the checkouts of the forks that panics shows its
// failure by the name of the command of the forks, as before it went through the agent group, and
// answers the side chats with a failure of its ticket, so that the action that waits for it waits
// no more.
#[test]
fn a_fork_command_that_panics_is_named_by_the_forks() {
    use crate::core::side_chats::{Cmd as ForkCmd, Msg as Sides, Told};
    let ask = ForkCmd::Number {
        parent: 0,
        start: 0,
        ticket: 1,
    };
    let answers = failed(Cmd::agent(ask));
    let ended = |m: &Msg| {
        matches!(
            m,
            Msg::Agent(agent::Msg::Sides(Sides::Told(Told::Failed { ticket: 1 })))
        )
    };
    assert!(
        matches!(&answers[..], [m, Msg::Status(status::Msg::CommandFailed { command, .. })] if ended(m) && command == "Forks"),
        "{answers:?}"
    );
    let dirty = failed(Cmd::agent(ForkCmd::Dirty {
        dirs: Vec::new(),
        ticket: 2,
    }));
    assert!(
        matches!(
            &dirty[..],
            [
                Msg::Agent(agent::Msg::Sides(Sides::Told(Told::Failed { ticket: 2 }))),
                _
            ]
        ),
        "{dirty:?}"
    );
}

// FAIL-1, FORK-10, ASK-2: a look at an edit of a fork that panics asks the user, as for an edit
// outside its worktree, beside the failure: the agent of the fork does not wait for an answer
// that never comes.
#[test]
fn a_failed_look_at_an_edit_of_a_fork_asks_the_user() {
    use crate::core::side_chats::{Cmd as ForkCmd, ForkEdit, Msg as Sides, Told};
    let edit = ForkEdit {
        key: "(fork 0-1)".into(),
        request: 4,
        title: "Edit".into(),
        choices: Vec::new(),
        tree: "/r/.worktrees/0-1".into(),
        paths: Vec::new(),
        blind: false,
    };
    let answers = failed(Cmd::agent(ForkCmd::Edit(Box::new(edit))));
    let asks = |m: &Msg| matches!(m, Msg::Agent(agent::Msg::Sides(Sides::Told(Told::Edit { edit, outside: true }))) if edit.request == 4);
    assert!(
        matches!(&answers[..], [m, Msg::Status(status::Msg::CommandFailed { command, .. })] if asks(m) && command == "Forks"),
        "{answers:?}"
    );
}

// COMMAND-2, FAIL-1, COMP-6, TICKET-1: the commands of the chat inputs keep the names that they
// had before the agent group: `ListFiles`, `OpenChip` and `DroppedFiles`. The open of the file of
// a chip that panics answers its ticket with the failure, which the chip window shows
// (CLAUDE-53).
#[test]
fn the_commands_of_the_chat_inputs_keep_their_names() {
    assert_eq!(
        name_of(&Cmd::agent(ChatCmd::ListFiles { session: 0 })),
        "ListFiles"
    );
    let text = "a.md".to_string();
    assert_eq!(
        name_of(&Cmd::agent(ChatCmd::DroppedFiles { text })),
        "DroppedFiles"
    );
    let ticket = app::Latest::<()>::default().start().0;
    let open = Cmd::agent(ChatCmd::OpenChip {
        session: 1,
        ticket,
        label: "a.md".into(),
        path: "/r/a.md".into(),
        image: false,
    });
    assert_eq!(name_of(&open), "OpenChip");
    let opened = failed(open);
    assert!(
        matches!(&opened[..], [Msg::Agent(agent::Msg::Chat(ChatMsg::News(News::ChipOpened { session: 1, ticket: t, opened: Opened::Failed(error), .. })))] if *t == ticket && error.contains("a defect in a command")),
        "{opened:?}"
    );
}

// COMMAND-10, FAIL-8: each guard runs its work as a guarded work, so the hook of a panic leaves
// the terminal to the loop, which goes on; a panic of a safe command still sends its failure. The
// test changes no hook of the process.
#[test]
fn each_guard_runs_its_work_as_guarded() {
    use crate::runtime::terminal::Restore;
    fn depth(_: Cmd, _: &Context) -> Vec<Msg> {
        vec![Msg::Status(status::Msg::Say(Restore::depth().to_string()))]
    }
    let (sink, mut told) = mpsc::unbounded_channel();
    let mut depths = Vec::new();
    let ticket = app::Latest::<()>::default().start().0;
    super::safe(&sink, SafeCmd::Cancel(Task::Step, ticket), |_| {
        depths.push(Restore::depth())
    });
    let structure = Cmd::docs(tree::Cmd::LoadStructure { root: "/r".into() });
    caught(&sink, &structure, || depths.push(Restore::depth()));
    let answer = guarded(depth, structure, &Context::default());
    assert_eq!(depths, [1, 1], "the work of `safe` and of `caught`");
    assert!(
        matches!(&answer[..], [Msg::Status(status::Msg::Say(d))] if d == "1"),
        "{answer:?}"
    );
    assert_eq!(Restore::depth(), 0, "no work runs now");
    super::safe(&sink, SafeCmd::Cancel(Task::Step, ticket), |_| {
        panic!("a defect in a cancel")
    });
    let got = told.try_recv();
    assert!(
        matches!(&got, Ok(Msg::Status(status::Msg::CommandFailed { command, error })) if command == "Cancel" && error.contains("a defect in a cancel")),
        "{got:?}"
    );
}
