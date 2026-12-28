use super::{Cmd, SafeCmd};
use crate::core::agent::{Agent, Msg as AgentMsg, Out as AgentOut};
use crate::core::screen::rekey::{Cmd as RekeyCmd, KeyTarget};
use crate::core::shared::agent::api::Api;
use crate::core::shared::large_read::Cmd as LargeCmd;
use crate::core::shared::{Latest, Ticket};
use crate::core::times;
use crate::keys;
use crate::keys::Pane;
use std::path::PathBuf;

/// A command of the change of a key, with no layers.
fn rekey(ask: RekeyCmd) -> Cmd {
    Cmd::Rekey {
        ask,
        layers: Default::default(),
    }
}

// WRITE-1, REKEY-4: the write of the keys goes in the lane of the writes, in the order of the
// writes of the config; the question to the light model runs beside it, so that its wait holds
// no write.
#[test]
fn a_write_of_the_keys_is_in_order_and_a_question_is_not() {
    let key = keys::KeySeq::parse("alt-t").expect("a key");
    let target = KeyTarget {
        pane: Pane::Global,
        action: "toggle_tree",
        key,
    };
    let write = RekeyCmd::Write {
        config: "config".into(),
        target,
        keys: vec![key],
        word: "w".into(),
    };
    assert!(rekey(write).in_order(), "a write of the keys");
    let api = Api {
        path: "claude".into(),
        model: "haiku".into(),
        effort: None,
        env: Default::default(),
    };
    let ask = RekeyCmd::Ask {
        api,
        generation: 1,
        prompt: "keys".into(),
    };
    assert!(!rekey(ask).in_order(), "a question to the light model");
}

// WRITE-1, WRITE-20, ASYNC-4: a command of a backup goes in the lane of the writes; the question
// of a backup to the light model runs beside it, so that its wait holds no write, and goes with the
// commands of the root.
#[test]
fn a_command_of_a_backup_is_in_order_and_its_question_to_the_light_model_is_not() {
    use crate::core::docs;
    use crate::core::shared::backup_io::Cmd as BackupCmd;
    let look = docs::Cmd::Conflicts(BackupCmd::Look {
        path: "/r/a.md".into(),
    });
    assert!(Cmd::Docs(look.clone()).in_order() && !look.with_root());
    let api = Api {
        path: "claude".into(),
        model: "haiku".into(),
        effort: None,
        env: Default::default(),
    };
    let explain = docs::Cmd::Conflicts(BackupCmd::Explain {
        api,
        ticket: 1,
        prompt: "why".into(),
    });
    assert!(!Cmd::Docs(explain.clone()).in_order() && explain.with_root());
}

/// The scan, a read and the save of the large document 1, with the ticket `ticket`.
fn large_asks(ticket: Ticket) -> [LargeCmd; 3] {
    use crate::core::shared::large_doc::Part;
    use crate::core::shared::large_draft::Draft;
    use crate::core::shared::large_read::Scan;
    use crate::text::windows::{Kind, Read};
    let path = PathBuf::from("/r/big.log");
    let read = Read {
        kind: Kind::Head,
        bytes: 0..8,
    };
    [
        LargeCmd::Index {
            doc: 1,
            ticket,
            path: path.clone(),
            known: None,
            held: Vec::new(),
        },
        LargeCmd::Read {
            doc: 1,
            part: Part::Head,
            ticket,
            path: path.clone(),
            read,
            check: Box::default(),
        },
        LargeCmd::Save {
            doc: 1,
            ticket,
            path,
            draft: Box::new(Draft::new(&Scan::default())),
            copy: None,
        },
    ]
}

// WRITE-1, DOC-31: the save of the edits of a large document goes in the lane of the writes, in
// order with the writes of the documents; its scan and its reads run beside them.
#[test]
fn the_save_of_a_large_document_is_in_order_and_its_scan_and_reads_are_not() {
    let ticket = Latest::<()>::default().start().0;
    let [index, read, save] = large_asks(ticket).map(Cmd::docs);
    assert!(!index.in_order() && !read.in_order() && save.in_order());
}

// TICKET-7: the scan, a read and the save of a large document name the task of their document and
// part, which a cancel of the docs group names the same way.
#[test]
fn a_command_of_a_large_document_names_the_task_of_its_part() {
    use crate::core::app::Task;
    use crate::core::shared::large_doc::Part;
    let ticket = Latest::<()>::default().start().0;
    let tasks = large_asks(ticket).map(|ask| Cmd::docs(ask).task());
    assert_eq!(
        tasks,
        [Part::Index, Part::Head, Part::Save].map(|part| Some((Task::Large(1, part), ticket)))
    );
}

// WRITE-1, FONT-35: the set of a font writes the file of the recipes in the lane of the writes;
// the look at the fonts reads beside it, and the loop writes an escape sequence itself.
#[test]
fn a_set_of_a_font_is_in_order_and_a_look_is_not() {
    use crate::core::screen::look;
    use crate::core::screen::look::fonts::{Cmd as FontsCmd, SafeCmd as FontsSafe};
    let set = FontsCmd::Set {
        recipes: "recipes.toml".into(),
        terminal: "kitty".into(),
        family: "Iosevka Term".into(),
        name: "Iosevka Term".into(),
    };
    assert!(Cmd::Look(look::Cmd::Set(set)).in_order(), "a set of a font");
    let seen = FontsCmd::Look {
        dirs: Vec::new(),
        recipes: "recipes.toml".into(),
        terminal: "kitty".into(),
    };
    assert!(
        !Cmd::Look(look::Cmd::Look(seen)).in_order(),
        "a look at the fonts"
    );
    let escape = FontsSafe::Escape("\x1b[1m".into());
    assert!(
        !Cmd::Safe(SafeCmd::Look(look::SafeCmd::Fonts(escape))).in_order(),
        "an escape sequence"
    );
}

// JUMP-3, LINK-4: the search of a link reads after the writes that were asked for before it; a web
// address goes to the program of the system beside them.
#[test]
fn a_search_of_a_link_is_in_order_and_an_open_is_not() {
    use crate::core::docs;
    use crate::core::shared::link_ask::NoLink;
    use crate::core::shared::link_io::{Cmd as LinkCmd, LinkAsk};
    let ask = Box::new(LinkAsk {
        found: Vec::new(),
        dirs: Vec::new(),
        notes: "notes".into(),
        doc: None,
    });
    let (ticket, _) = Latest::<()>::default().start();
    let find = LinkCmd::Find {
        ticket,
        or: NoLink::Nothing,
        ask,
    };
    assert!(
        Cmd::docs(docs::Cmd::Link(find)).in_order(),
        "a search of a link"
    );
    let open = LinkCmd::Open("https://example.com".into());
    assert!(
        !Cmd::docs(docs::Cmd::Link(open)).in_order(),
        "a web address"
    );
}

// NOTE-35, FILES-13, ADR 0042: the core follows the file of a new note after the writes that it
// asked for before, so `NoteFollowed` keeps its order; a cancel goes at once, the event of the
// telemetry goes to its writer, and the loop writes the bell and an escape sequence itself.
#[test]
fn only_the_follow_of_a_note_keeps_its_order_among_the_safe_commands() {
    use crate::core::app::Task;
    use crate::core::media::{self, attention};
    use crate::core::screen::look;
    use crate::core::screen::look::fonts;
    use crate::core::shared::telemetry::{Event, Trigger};
    use chrono::DateTime;
    let follow = SafeCmd::NoteFollowed {
        asked: "/r/docs/new.md".into(),
    };
    assert!(Cmd::Safe(follow).in_order(), "the follow of a note");
    let event = Event {
        at: DateTime::UNIX_EPOCH,
        pane: Pane::Global,
        action: "quit",
        trigger: Trigger::Key,
        wait: None,
    };
    let others = [
        SafeCmd::Cancel(Task::Step, Latest::<()>::default().start().0),
        SafeCmd::Record(event),
        SafeCmd::Sound(media::SafeCmd::Attention(attention::SafeCmd::Ring)),
        SafeCmd::Look(look::SafeCmd::Fonts(fonts::SafeCmd::Escape(
            "\x1b[1m".into(),
        ))),
    ];
    for other in others {
        assert!(!Cmd::Safe(other.clone()).in_order(), "{other:?}");
    }
}

// PANES-13, COMMAND-8, ADR 0042: a copy is no command of the lane: no write of a document waits
// behind a tool of the clipboard; the line of the log of the start keeps its order, as the
// signals of a quit do.
#[test]
fn a_copy_is_out_of_the_lane_and_the_log_of_the_start_is_in_it() {
    use crate::core::screen::copies;
    assert!(!Cmd::Copies(copies::Cmd::Copy("word".into())).in_order());
    let mut group = Agent::default();
    let lines = AgentMsg::log_lines(vec!["zendo: trusted".into()]);
    let log = group.update(lines, times::now()).pop();
    let Some(AgentOut::Ask(log)) = log else {
        panic!("the log asks the runtime: {log:?}")
    };
    assert!(Cmd::Agent(log).in_order());
}
