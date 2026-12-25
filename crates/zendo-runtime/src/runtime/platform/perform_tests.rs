//! The commands on real files, each test in a folder of its own.
use crate::core::app::SafeCmd;
use crate::core::app::query;
use crate::core::shared::backup;
use crate::core::shared::backup_io;
use crate::core::shared::library_io;
use crate::core::shared::link_io;
use crate::core::shared::work_io;
use crate::core::shared::writes_io;
use std::path::{Path, PathBuf};

use super::{Context, perform};
use crate::atomic;
use crate::core::app::{
    BaseHash, Cmd, FileOp, Msg, Own, PasteInto, Refusal, Setting, Visible, step,
};
use crate::core::machine::syntax_ask;
use crate::core::media::attention as core_attention;
use crate::core::screen::look::fonts;
use crate::core::screen::rekey::KeyTarget;
use crate::core::screen::{copies, look, rekey, tips};
use crate::core::{agent, app, docs, shared};
use crate::runtime::agent::perform_agent as processes;
use crate::runtime::docs::perform_backup::reconcile;
use crate::runtime::docs::perform_docs::{files_dropped, read_recap};
use crate::runtime::docs::perform_link::link_open;
use crate::runtime::machine::perform_settings::keys_now;
use crate::runtime::platform::clipboard;
use crate::runtime::platform::clock;
use crate::runtime::platform::test_app;
use crate::runtime::screen::perform_fonts;
use crate::setup::config::layers;
use crate::text::loglet::Loglet;
use crate::text::ot;
use std::collections::BTreeMap;
use std::fs::Permissions;
use std::sync::mpsc;
use std::{fs, io, process, thread};
use zendo_test_support::test_folder;
use zendo_test_support::testing::waits;

/// A clean folder for the files of the test `name`, in the folder of the test.
fn folder(name: &str) -> PathBuf {
    let top = test_folder::temp(&format!("zendo-perform-{name}"));
    let _ = fs::remove_dir_all(&top);
    fs::create_dir_all(top.join("files")).unwrap();
    top.join("files")
}

/// The context of the commands of a test whose files are in `dir`: its lock files are beside
/// them, in the folder of the test.
fn context(dir: &Path) -> Context {
    let mut context = Context::new(dir.to_path_buf());
    context.locks = dir.with_file_name("locks");
    context
}

fn one(dir: &Path, command: Cmd) -> Msg {
    let mut messages = perform(command, &context(dir));
    assert_eq!(messages.len(), 1, "one answer for one command (COMMAND-2)");
    messages.remove(0)
}

/// The answers of the writes to `write`, as the function of the writes gives them: with no wrap
/// into the docs group (ADR 0043, COMP-6).
fn writes_to(write: writes_io::Cmd, context: &Context) -> Vec<writes_io::News> {
    super::files::write_note(context, write)
}

/// The one answer of the writes to `write` in the folder `dir`.
fn written(dir: &Path, write: writes_io::Cmd) -> writes_io::News {
    let mut answers = writes_to(write, &context(dir));
    assert_eq!(answers.len(), 1, "one answer for one command (COMMAND-2)");
    answers.remove(0)
}

fn done(dir: &Path, op: FileOp) -> Result<Option<String>, Refusal> {
    match one(dir, Cmd::File(op)) {
        Msg::FileDone { result, .. } => result,
        other => panic!("not the answer of a file operation: {other:?}"),
    }
}

#[test]
fn a_new_note_gets_a_free_name_when_a_file_is_there() {
    // NOTE-35: a new note does not take a file that is there; the core hears of the file that
    // the note got, and the commands that wait with the first name go to that file.
    let dir = folder("write-new");
    let (asked, free) = (dir.join("a.md"), dir.join("a-2.md"));
    let context = context(&dir);
    let write = |body: &str, base: Option<&str>, new| {
        writes_to(
            writes_io::Cmd::Write {
                path: asked.clone(),
                body: body.into(),
                base: base.map(BaseHash::of),
                queued: false,
                new,
            },
            &context,
        )
    };
    assert!(
        matches!(&write("mine\n", None, true)[..], [writes_io::News::Written { path, result: Ok(_) }] if *path == asked),
        "no file is there: the name of the core"
    );
    fs::write(&asked, "theirs\n").unwrap();
    let answers = write("mine\n", None, true);
    assert!(
        matches!(&answers[..], [writes_io::News::Placed { asked: a, at }, writes_io::News::Written { path, result: Ok(_) }] if *a == asked && *at == free && *path == free),
        "{answers:?}"
    );
    assert_eq!(
        (
            fs::read_to_string(&asked).unwrap(),
            fs::read_to_string(&free).unwrap()
        ),
        ("theirs\n".to_string(), "mine\n".to_string())
    );
    // A write that waited in the queue with the first name goes to the file of the note.
    let answers = write("mine two\n", Some("mine\n"), false);
    assert!(
        matches!(&answers[..], [writes_io::News::Written { path, result: Ok(_) }] if *path == free),
        "{answers:?}"
    );
    assert_eq!(fs::read_to_string(&asked).unwrap(), "theirs\n");
    // The core follows the file: the first name is the file of the other program again.
    assert!(
        perform(
            Cmd::Safe(SafeCmd::NoteFollowed {
                asked: asked.clone()
            }),
            &context
        )
        .is_empty()
    );
    let answers = write("theirs two\n", Some("theirs\n"), false);
    assert!(
        matches!(&answers[..], [writes_io::News::Written { path, result: Ok(_) }] if *path == asked),
        "{answers:?}"
    );
    assert_eq!(fs::read_to_string(&free).unwrap(), "mine two\n");
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn a_write_over_a_changed_file_does_not_happen() {
    // WRITE-10, WRITE-13, WRITE-15: the file is written only while it has the hash of the text
    // that the core knows; else the file keeps the content of the other program, and the
    // conflict message comes with it.
    let dir = folder("write-base");
    let path = dir.join("a.md");
    let write = |body: &str, base: Option<&str>| {
        written(
            &dir,
            writes_io::Cmd::Write {
                path: path.clone(),
                body: body.into(),
                base: base.map(BaseHash::of),
                queued: false,
                new: false,
            },
        )
    };
    assert!(
        matches!(write("one\n", None), writes_io::News::Written { result: Ok(text), .. } if text == "one\n"),
        "a new file"
    );
    assert!(
        matches!(write("two\n", Some("one\n")), writes_io::News::Written { result: Ok(text), .. } if text == "two\n")
    );
    fs::write(&path, "outside\n").unwrap();
    assert!(
        matches!(write("three\n", Some("two\n")), writes_io::News::Outside { disk, .. } if disk == "outside\n")
    );
    assert!(
        matches!(write("mine\n", None), writes_io::News::Outside { disk, .. } if disk == "outside\n"),
        "a file that the core does not know"
    );
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        "outside\n",
        "a refused write changes nothing"
    );
    fs::remove_file(&path).unwrap();
    assert!(
        matches!(
            write("back\n", Some("outside")),
            writes_io::News::Written { result: Ok(_), .. }
        ),
        "a file that is gone takes the write"
    );
    fs::remove_dir_all(dir).unwrap();
}

#[cfg(unix)]
#[test]
fn a_failed_write_of_a_document_keeps_the_file() {
    // FAIL-2, WRITE-3, WRITE-6, WRITE-8: the backup cannot be made in a folder that is read
    // only. The file keeps its content, no backup stays, and the answer is the failure, with the
    // name of the file (FAIL-6).
    use std::os::unix::fs::PermissionsExt;
    let dir = folder("write-fails");
    let path = dir.join("a.md");
    fs::write(&path, "one\n").unwrap();
    fs::set_permissions(&dir, Permissions::from_mode(0o555)).unwrap();
    let answer = written(
        &dir,
        writes_io::Cmd::Write {
            path: path.clone(),
            body: "two\n".into(),
            base: Some(BaseHash::of("one\n")),
            queued: false,
            new: false,
        },
    );
    fs::set_permissions(&dir, Permissions::from_mode(0o755)).unwrap();
    assert!(
        matches!(&answer, writes_io::News::Written { result: Err(error), .. } if error.starts_with("a.md: ")),
        "{answer:?}"
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), "one\n");
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 1, "no backup stays");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_move_makes_its_folder_and_keeps_a_file_that_is_there() {
    // FILES-13: the target folder is made; a target that exists is not written over.
    let dir = folder("move");
    let (a, b) = (dir.join("a.md"), dir.join("b.md"));
    fs::write(&a, "a").unwrap();
    fs::write(&b, "b").unwrap();
    assert_eq!(
        done(
            &dir,
            FileOp::Move {
                old: a.clone(),
                target: b.clone(),
                done: Some("renamed")
            }
        ),
        Err(Refusal::Exists)
    );
    assert_eq!(fs::read_to_string(&b).unwrap(), "b");
    let deep = dir.join("new/folder/a.md");
    assert_eq!(
        done(
            &dir,
            FileOp::Move {
                old: a.clone(),
                target: deep.clone(),
                done: Some("moved")
            }
        ),
        Ok(None)
    );
    assert!(!a.exists() && fs::read_to_string(&deep).unwrap() == "a");
    assert!(
        matches!(
            done(
                &dir,
                FileOp::Move {
                    old: a,
                    target: dir.join("c.md"),
                    done: None
                }
            ),
            Err(Refusal::Failed(_))
        ),
        "no file to move"
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_new_note_gets_its_title_in_the_template() {
    // FILES-10: the first heading of the template of the folder becomes the title.
    let dir = folder("make");
    let template = dir.join("template.md");
    fs::write(
        &template,
        "---\nstatus: draft\n---\n# [Title]\n\n## Scope\n",
    )
    .unwrap();
    let path = dir.join("specs/audit-log.md");
    let made = done(
        &dir,
        FileOp::Make {
            path: path.clone(),
            title: Some("Audit log".into()),
            template: Some(template),
        },
    );
    assert_eq!(
        made.clone().unwrap().as_deref(),
        Some("---\nstatus: draft\n---\n# Audit log\n\n## Scope\n")
    );
    assert_eq!(fs::read_to_string(&path).ok(), made.unwrap());
    assert_eq!(
        done(
            &dir,
            FileOp::Make {
                path: path.clone(),
                title: Some("Other".into()),
                template: None
            }
        ),
        Err(Refusal::Exists)
    );
    assert_eq!(
        done(
            &dir,
            FileOp::Make {
                path: dir.join("code.rs"),
                title: None,
                template: None
            }
        ),
        Ok(Some(String::new())),
        "a file that is not markdown is empty"
    );
    assert_eq!(
        done(
            &dir,
            FileOp::Make {
                path: dir.join("plain.md"),
                title: Some("Plain".into()),
                template: None
            }
        ),
        Ok(Some("# Plain\n\n".into()))
    );
    assert_eq!(
        done(
            &dir,
            FileOp::MakeFolder {
                path: dir.join("a/b")
            }
        ),
        Ok(None)
    );
    assert!(dir.join("a/b").is_dir());
    assert_eq!(done(&dir, FileOp::Delete { path: path.clone() }), Ok(None));
    assert!(!path.exists());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_notes_folder_that_cannot_be_read_gives_its_reason() {
    // FAIL-1: a notes folder that cannot be read is a failure with its reason, not an empty
    // list; a folder that is not there has no notes.
    let dir = folder("load-notes");
    let ticket = shared::Latest::new(()).start().0;
    let load = |notes: PathBuf| {
        one(
            &dir,
            Cmd::docs(library_io::Cmd::LoadNotes {
                ticket,
                dir: notes,
                extra: Vec::new(),
                open: None,
            }),
        )
    };
    assert!(
        matches!(load(dir.join("none")), Msg::Docs(docs::News::Library(library_io::News::Loaded { notes, .. })) if notes.is_empty()),
        "no folder: no notes"
    );
    fs::write(dir.join("a.md"), "# A\n").unwrap();
    assert!(
        matches!(load(dir.clone()), Msg::Docs(docs::News::Library(library_io::News::Loaded { notes, .. })) if notes.len() == 1)
    );
    // A file in the place of the folder cannot be read as a folder.
    let answer = load(dir.join("a.md"));
    assert!(
        matches!(&answer, Msg::Docs(docs::News::Library(library_io::News::LoadFailed { error, .. })) if error.contains("cannot read") && error.contains("a.md")),
        "{answer:?}"
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_file_that_cannot_be_looked_at_is_not_gone() {
    // WRITE-7 (S76-22): a load names a file gone only when it is not there; a file in a folder
    // that the load may not look into can be there, and a file that was deleted is gone.
    use std::os::unix::fs::PermissionsExt;
    // A run that stopped with the folder shut leaves it so: open it before the clean folder.
    let top = test_folder::temp("zendo-perform-load-gone");
    let _ = fs::set_permissions(top.join("files/shut"), Permissions::from_mode(0o755));
    let dir = folder("load-gone");
    let (shut, deleted) = (dir.join("shut"), dir.join("deleted.md"));
    fs::create_dir_all(&shut).unwrap();
    fs::write(shut.join("c.md"), "# C\n").unwrap();
    fs::set_permissions(&shut, Permissions::from_mode(0o000)).unwrap();
    let ticket = shared::Latest::new(()).start().0;
    let answer = one(
        &dir,
        Cmd::docs(library_io::Cmd::LoadNotes {
            ticket,
            dir: dir.join("notes"),
            extra: vec![shut.join("c.md"), deleted.clone()],
            open: None,
        }),
    );
    fs::set_permissions(&shut, Permissions::from_mode(0o755)).unwrap();
    assert!(
        matches!(&answer, Msg::Docs(docs::News::Library(library_io::News::Loaded { gone, .. })) if *gone == [deleted]),
        "{answer:?}"
    );
    fs::remove_dir_all(dir).unwrap();
}

/// The command that the agent group asks for after the messages `msgs`, as the root gets it.
fn asked_by_agent(msgs: Vec<agent::Msg>) -> agent::Cmd {
    let mut g = agent::Agent::default();
    let at = clock::now();
    let outs: Vec<agent::Out> = msgs.into_iter().flat_map(|m| g.update(m, at)).collect();
    outs.into_iter()
        .find_map(|o| match o {
            agent::Out::Ask(cmd) => Some(cmd),
            _ => None,
        })
        .expect("the group asks the runtime")
}

/// The stop of the background group 1, which runs `npm run dev`, as the agent group asks it.
fn stop_of_group_1() -> agent::Cmd {
    agent::Cmd::Stop {
        pgid: 1,
        force: false,
        label: "npm run dev".into(),
    }
}

#[test]
fn a_group_that_zendo_may_not_stop_gets_no_signal() {
    // BG-3, COMP-6: the groups 0 and 1 are never a background process: no signal goes out, the
    // background processes hear the refusal, and the log of the agent has it.
    let dir = folder("stop-refused");
    let context = Context::new(dir.clone());
    let answers = perform(Cmd::Agent(stop_of_group_1()), &context);
    let refused = agent::Stop::refused(1, "npm run dev".into());
    assert!(
        matches!(&answers[..], [Msg::Agent(agent::Msg::Stop(p))] if *p == refused),
        "{answers:?}"
    );
    let log = fs::read_to_string(dir.join(".zendo/agent.log")).unwrap_or_default();
    assert!(
        log.contains("refused SIGTERM to the group 1 (npm run dev)"),
        "{log}"
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_stop_by_force_writes_the_kill_signal() {
    // BG-9, BG-3: a stop with `force` is the kill signal, as its line in the log of the agent says;
    // the group 1 is never a background process, so no signal goes out.
    let dir = folder("stop-force");
    let answers = processes::stop(&dir, 1, true, "npm run dev");
    assert_eq!(answers, [agent::Stop::refused(1, "npm run dev".into())]);
    let log = fs::read_to_string(dir.join(".zendo/agent.log")).unwrap_or_default();
    assert!(
        log.contains("refused SIGKILL to the group 1 (npm run dev)"),
        "{log}"
    );
    fs::remove_dir_all(dir).unwrap();
}

/// A process in a group of its own that ignores TERM; killed when the test ends, also when it fails.
struct Deaf(process::Child);

impl Drop for Deaf {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn a_stop_by_force_kills_a_group_that_ignores_the_end() {
    // BG-9, BG-3: a stop with `force` sends the kill signal itself: a group of the test that
    // ignores TERM ends by the kill, and the line of the log says so.
    use std::io::{BufRead, BufReader};
    use std::os::unix::process::{CommandExt, ExitStatusExt};
    use std::process::{Command, Stdio};
    let dir = folder("stop-kill");
    let child = Command::new("sh")
        .args(["-c", "trap '' TERM; echo ready; exec sleep 60"])
        .stdout(Stdio::piped())
        .process_group(0)
        .spawn()
        .expect("sh starts");
    let mut deaf = Deaf(child);
    let pgid = deaf.0.id();
    let mut ready = String::new();
    let out = deaf.0.stdout.take().expect("the output of sh");
    BufReader::new(out).read_line(&mut ready).unwrap();
    assert_eq!(ready.trim(), "ready", "sh ignores TERM before the stop");
    let answers = processes::stop(&dir, pgid, true, "deaf");
    assert_eq!(answers, []);
    let mut status = None;
    waits::wait_until("the group that ignores TERM ends", || {
        status = deaf.0.try_wait().unwrap();
        status.is_some()
    });
    assert_eq!(status.and_then(|s| s.signal()), Some(9), "the kill signal");
    let log = fs::read_to_string(dir.join(".zendo/agent.log")).unwrap_or_default();
    assert!(
        log.contains(&format!("sent SIGKILL to the group {pgid} (deaf)")),
        "{log}"
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_write_of_the_state_keeps_the_ignore_file_of_its_folder() {
    // The write of a file of zendo keeps `.zendo/.gitignore`: it names the files of zendo, and
    // the lines of the user stay.
    use crate::core::app::Own;
    let dir = folder("write-ignore");
    let context = Context::new(dir.clone());
    let write = || {
        perform(
            Cmd::Write {
                file: Own::State,
                text: "{}".into(),
            },
            &context,
        )
    };
    assert!(matches!(
        &write()[..],
        [Msg::Wrote {
            file: Own::State,
            failure: None
        }]
    ));
    let ignore = dir.join(".zendo/.gitignore");
    let first = fs::read_to_string(&ignore).expect("the write made the ignore file");
    assert!(
        first.lines().any(|line| line.contains("db.json")),
        "the ignore file names the state: {first}"
    );
    // The file of the user, with a line of its own and without the names of zendo.
    fs::write(&ignore, "mine.txt\n").unwrap();
    assert!(matches!(&write()[..], [Msg::Wrote { failure: None, .. }]));
    let second = fs::read_to_string(&ignore).unwrap();
    assert!(
        second.lines().any(|line| line == "mine.txt")
            && second.lines().any(|line| line.contains("db.json")),
        "the line of the user stays, and the state is named again: {second}"
    );
    assert_eq!(
        fs::read_to_string(dir.join(".zendo/db.json")).unwrap(),
        "{}"
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_write_of_the_loglets_goes_to_their_file_that_git_does_not_see() {
    // UNDO-4: the loglets that the core gives go to `.zendo/db.log.json` as their text, and
    // `.zendo/.gitignore` names that file, so git does not see it.
    use crate::core::app::Own;
    use crate::core::shared::own_text::OwnText;
    use crate::text::loglets::{DocLog, Loglets, SharedLog};
    let dir = folder("write-loglets");
    let mut log = Loglet::default();
    log.record(ot::Op::diff("a", "ab"));
    let doc = SharedLog::new(DocLog {
        text: "ab".into(),
        log,
        at: chrono::Local::now(),
    });
    let loglets = Loglets::of(BTreeMap::from([("docs/a.md".to_string(), doc)]));
    let text = loglets.text();
    let answers = perform(
        Cmd::Write {
            file: Own::Logs,
            text: OwnText::Logs(Box::new(loglets)),
        },
        &Context::new(dir.clone()),
    );
    assert!(
        matches!(
            &answers[..],
            [Msg::Wrote {
                file: Own::Logs,
                failure: None
            }]
        ),
        "{answers:?}"
    );
    assert_eq!(
        fs::read_to_string(dir.join(".zendo/db.log.json")).unwrap(),
        text
    );
    let ignore =
        fs::read_to_string(dir.join(".zendo/.gitignore")).expect("the write made the ignore file");
    assert!(
        ignore.lines().any(|line| line == "db.log.json"),
        "the ignore file names the loglets: {ignore}"
    );
    fs::remove_dir_all(dir).unwrap();
}

/// A write of `body` over `path` with the base of the text `base`.
fn write_over(path: &Path, body: &str, base: Option<&str>) -> writes_io::News {
    written(
        path.parent().unwrap(),
        writes_io::Cmd::Write {
            path: path.to_path_buf(),
            body: body.into(),
            base: base.map(BaseHash::of),
            queued: false,
            new: false,
        },
    )
}

#[test]
fn file_that_is_not_utf8_is_not_written_over() {
    // FAIL-5, WRITE-10 (S71-1): a file that is not UTF-8 is never written from a text that
    // replaced its bytes: neither with no base nor with the base of the lossy text.
    let dir = folder("not-utf8");
    let path = dir.join("a.md");
    fs::write(&path, b"caf\xE9 latin1\n").unwrap();
    let first = write_over(&path, "typed\n", None);
    assert!(
        matches!(&first, writes_io::News::Written { result: Err(error), .. } if error.contains("UTF-8")),
        "{first:?}"
    );
    let second = write_over(
        &path,
        "caf\u{FFFD} latin1\ntyped\n",
        Some("caf\u{FFFD} latin1\n"),
    );
    assert!(
        matches!(&second, writes_io::News::Written { result: Err(_), .. }),
        "{second:?}"
    );
    assert_eq!(fs::read(&path).unwrap(), b"caf\xE9 latin1\n");
}

#[test]
fn write_after_a_failed_restore_is_refused() {
    // WRITE-26, WRITE-23 (S71-2), COMP-6: a half file beside its backup is not a change from
    // outside: the write waits for any base, and tells the writes that the backup waits; the look
    // of the backups gets the two files as the two versions of the recovery, not the half file as
    // a change.
    let dir = folder("after-restore");
    let path = dir.join("a.md");
    fs::write(&path, "one two t").unwrap();
    fs::write(dir.join("a.md~~"), "one two three\n").unwrap();
    let answer = write_over(&path, "one two three\nmore\n", Some("one two three\n"));
    assert!(
        matches!(
            &answer,
            writes_io::News::Waits { path: p } if *p == path
        ),
        "{answer:?}"
    );
    let look = backup_io::Cmd::Look { path: path.clone() };
    let looked = reconcile(&context(&dir), look);
    assert!(
        matches!(
            &looked,
            backup_io::News::Found {
                found: backup::Found::Both(_),
                ..
            }
        ),
        "{looked:?}"
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), "one two t");
}

#[test]
fn change_of_the_new_lines_at_the_end_is_a_change() {
    // WRITE-10, WRITE-13 (S71-8): the base is the hash of the bytes; a file that lost its new
    // lines at the end is a change from outside.
    let dir = folder("new-lines");
    let path = dir.join("a.md");
    fs::write(&path, "a").unwrap();
    let answer = write_over(&path, "a b\n", Some("a\n\n\n"));
    assert!(
        matches!(&answer, writes_io::News::Outside { disk, .. } if disk == "a"),
        "{answer:?}"
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), "a");
}

#[test]
fn file_that_holds_the_body_takes_the_write() {
    // NOTE-35, WRITE-10: a file that holds the body already is no conflict, whatever the base.
    let dir = folder("holds-body");
    let path = dir.join("a.md");
    fs::write(&path, "same\n").unwrap();
    let answer = write_over(&path, "same\n", Some("other\n"));
    assert!(
        matches!(&answer, writes_io::News::Written { result: Ok(_), .. }),
        "{answer:?}"
    );
}

/// The open of the file `path`: the answer of the runtime.
fn open(dir: &Path, path: &Path) -> Msg {
    let visible = Visible {
        line: 0,
        lead: 0,
        height: 10,
        margin: 2,
    };
    one(
        dir,
        Cmd::docs(library_io::Cmd::OpenDocument {
            ticket: 1,
            path: path.to_path_buf(),
            text: None,
            wrap: app::Wrap::Prose(80),
            visible,
        }),
    )
}

#[test]
fn an_open_of_a_large_file_brings_the_height_of_its_screen() {
    // DOC-27, COMP-6: the open of a file longer than the budget of its windows answers that it
    // opens from them, with the height of the screen that the command of the open gave: the docs
    // group opens its view with no read of the layout by the root.
    let dir = folder("open-large-height");
    let path = dir.join("big.log");
    fs::write(&path, "line\n".repeat(100)).unwrap();
    let mut context = context(&dir);
    context.large = 64;
    let visible = Visible {
        line: 0,
        lead: 0,
        height: 17,
        margin: 2,
    };
    let open = Cmd::docs(library_io::Cmd::OpenDocument {
        ticket: 3,
        path: path.clone(),
        text: None,
        wrap: app::Wrap::Prose(80),
        visible,
    });
    let answers = perform(open, &context);
    assert!(
        matches!(&answers[..], [Msg::Docs(docs::News::Library(library_io::News::LargeOpened { ticket: 3, path: p, budget: 64, height: 17 }))] if *p == path),
        "{answers:?}"
    );
}

#[test]
fn an_open_of_a_file_that_is_not_utf8_gives_its_reason() {
    // FAIL-6, FAIL-5 (S71-21): the open of a file that is not UTF-8 text says why it shows no
    // text, with the words of the refused write; a file that is not there is no failure.
    let dir = folder("open-not-utf8");
    let path = dir.join("a.md");
    fs::write(&path, b"caf\xE9 latin1\n").unwrap();
    let answer = open(&dir, &path);
    assert!(
        matches!(&answer, Msg::Docs(docs::News::Library(library_io::News::Opened { read: None, kept: None, refused: Some(why), .. })) if why.contains("not UTF-8")),
        "{answer:?}"
    );
    let answer = open(&dir, &dir.join("new.md"));
    assert!(
        matches!(
            &answer,
            Msg::Docs(docs::News::Library(library_io::News::Opened {
                refused: None,
                ..
            }))
        ),
        "{answer:?}"
    );
}

#[test]
fn an_open_waits_for_a_write_of_zendo() {
    // WRITE-17 (S71-22, c18): the open reads the file under the lock of zendo: it does not take
    // the file halfway through a write.
    let dir = folder("open-locked");
    let path = dir.join("a.md");
    fs::write(&path, "one\n").unwrap();
    let held = atomic::lock(&dir.with_file_name("locks"), &path).unwrap();
    fs::write(&path, "ha").unwrap();
    let (d, p) = (dir.clone(), path.clone());
    let ((met, meets), (free, freed)) = (mpsc::channel::<()>(), mpsc::channel::<()>());
    let opener = thread::spawn(move || {
        // The open met the lock: the write ends then, not after a time.
        atomic::on_first_pause(move || {
            let _ = met.send(());
            let _ = freed.recv();
        });
        open(&d, &p)
    });
    let _ = meets.recv();
    fs::write(&path, "the whole text\n").unwrap();
    drop(held);
    drop(free);
    let answer = opener.join().unwrap();
    assert!(
        matches!(&answer, Msg::Docs(docs::News::Library(library_io::News::Opened { read: Some(note), .. })) if note.body() == "the whole text\n"),
        "{answer:?}"
    );
}

#[test]
fn a_new_note_over_a_file_that_is_not_utf8_goes_beside_it() {
    // NOTE-35, FAIL-5 (S71-22, c8): a new note does not take a file that is not UTF-8: it gets
    // the next free name, and the bytes of the file stay.
    let dir = folder("new-over-latin1");
    let (asked, free) = (dir.join("a.md"), dir.join("a-2.md"));
    fs::write(&asked, b"caf\xE9\n").unwrap();
    let answers = writes_to(
        writes_io::Cmd::Write {
            path: asked.clone(),
            body: "mine\n".into(),
            base: None,
            queued: false,
            new: true,
        },
        &context(&dir),
    );
    assert!(
        matches!(&answers[..], [writes_io::News::Placed { at, .. }, writes_io::News::Written { path, result: Ok(_) }] if *at == free && *path == free),
        "{answers:?}"
    );
    assert_eq!(fs::read(&asked).unwrap(), b"caf\xE9\n");
}

#[test]
fn a_command_follows_the_moves_that_the_core_has_not_followed() {
    // FILES-13 (S76-31): two moves of one note before the core follows the first: a command of
    // the first name goes to the file under its last name; after a move back, to the name.
    let context = Context::new(PathBuf::from("/r"));
    let (a, b, c) = (
        PathBuf::from("/r/a.md"),
        PathBuf::from("/r/b.md"),
        PathBuf::from("/r/c.md"),
    );
    context.placed.lock().unwrap().insert(a.clone(), b.clone());
    context.placed.lock().unwrap().insert(b.clone(), c.clone());
    assert_eq!(
        (
            context.real(a.clone()),
            context.real(b.clone()),
            context.real(c.clone())
        ),
        (c.clone(), c.clone(), c.clone())
    );
    context.placed.lock().unwrap().insert(b.clone(), a.clone());
    assert_eq!(context.real(a.clone()), a, "a move back ends at the name");
    context.placed.lock().unwrap().insert(a.clone(), b.clone());
    assert_eq!(
        context.real(a.clone()),
        b,
        "after a, b, a and b again the file is at b"
    );
}

#[test]
fn a_move_after_the_move_of_its_folder_goes_inside_the_new_folder() {
    // FILES-13 (B4B-190): the folder `f` moved to `g`, and the core, which has not followed it yet,
    // moves `f/a.md` to `f/b.md`: the move goes from `g/a.md` to `g/b.md`, its step is under
    // `g/a.md`, where the step of the folder leads, and the follow of the core's name ends it.
    let root = test_folder::temp("zendo-move-inside-a-moved-folder");
    let context = Context::new(root.clone());
    let at = |name: &str| root.join(name);
    fs::create_dir_all(at("g")).unwrap();
    fs::write(at("g/a.md"), "# A\n").unwrap();
    context.placed.lock().unwrap().insert(at("f"), at("g"));
    let answers = super::perform(
        Cmd::File(FileOp::Move {
            old: at("f/a.md"),
            target: at("f/b.md"),
            done: None,
        }),
        &context,
    );
    let moved = (at("g/b.md").exists(), at("f").exists());
    let placed = context.placed.lock().unwrap();
    let (real, inside, folder) = (
        placed.real(at("f/a.md")),
        placed.inside(at("f/b.md")),
        placed.inside(at("f")),
    );
    drop(placed);
    super::perform(
        Cmd::Safe(SafeCmd::NoteFollowed {
            asked: at("f/a.md"),
        }),
        &context,
    );
    let after = context.real(at("g/a.md"));
    let _ = fs::remove_dir_all(&root);
    assert!(
        matches!(&answers[..], [Msg::FileDone { result: Ok(_), .. }]),
        "{answers:?}"
    );
    assert_eq!(
        moved,
        (true, false),
        "the note is g/b.md, and no folder f comes back"
    );
    assert_eq!(
        (real, inside, folder),
        (at("g/b.md"), at("g/b.md"), at("f"))
    );
    assert_eq!(
        after,
        at("g/a.md"),
        "the follow of the core's name ends the step"
    );
}

#[test]
fn a_save_of_another_file_does_not_follow_an_older_move() {
    // FILES-13, WRITE-10 (S76-32): while the move of note.md to title.md waits for the core, the
    // tree renames c.md to note.md, and c.md is saved, in the order of the lane, on real files:
    // the save goes to the file of c, now note.md, not on to title.md, which the older move made.
    let dir = folder("placed-steps");
    let (note, title, c) = (dir.join("note.md"), dir.join("title.md"), dir.join("c.md"));
    fs::write(&note, "# A\n").unwrap();
    fs::write(&c, "# C\n").unwrap();
    let context = context(&dir);
    let moved = |old: &Path, target: &Path, done| {
        perform(
            Cmd::File(FileOp::Move {
                old: old.to_path_buf(),
                target: target.to_path_buf(),
                done,
            }),
            &context,
        )
    };
    drop(moved(&note, &title, None));
    drop(moved(&c, &note, Some("renamed")));
    let saved = writes_to(
        writes_io::Cmd::Write {
            path: c.clone(),
            body: "# C mine\n".into(),
            base: Some(BaseHash::of("# C\n")),
            queued: false,
            new: false,
        },
        &context,
    );
    assert!(
        matches!(&saved[..], [writes_io::News::Written { result: Ok(_), .. }]),
        "{saved:?}"
    );
    assert_eq!(
        (
            fs::read_to_string(&note).unwrap(),
            fs::read_to_string(&title).unwrap()
        ),
        ("# C mine\n".to_string(), "# A\n".to_string())
    );
    fs::remove_dir_all(dir).unwrap();
}

// WRITE-17, ADR 0029: a setting of the config takes the lock of the config in the folder of the
// locks of the runtime, the folder of the command line too: while a second zendo holds it, the
// setting fails and the config stays; then it goes in place into the config.
#[test]
fn a_setting_takes_the_lock_of_the_runtime() {
    use crate::core::app::Setting;
    let dir = folder("set-config");
    let config = dir.join("config.toml");
    fs::write(&config, "sound = true\n").unwrap();
    let context = context(&dir);
    let set = || {
        perform(
            Cmd::SetConfig {
                config: config.clone(),
                layers: Default::default(),
                setting: Setting::Sound(false),
            },
            &context,
        )
    };
    let held = atomic::lock(&context.locks, &config).unwrap();
    assert!(
        matches!(
            &set()[..],
            [Msg::ConfigSet {
                failure: Some(_),
                ..
            }]
        ),
        "a second zendo holds the lock"
    );
    assert_eq!(
        fs::read_to_string(&config).unwrap(),
        "sound = true\n",
        "the config stays"
    );
    drop(held);
    assert!(matches!(&set()[..], [Msg::ConfigSet { failure: None, .. }]));
    assert_eq!(fs::read_to_string(&config).unwrap(), "sound = false\n");
}

// PROFILE-23, WRITE-17, A3R-60: a setting with the profile file of the run chooses its file and
// changes it under the one folder of the locks of the runtime. While a second zendo holds the
// profile file, of which the run has no whole text, the setting is refused, and neither file changes.
#[test]
fn a_setting_chooses_and_changes_its_file_under_the_locks_of_the_runtime() {
    use crate::core::app::Setting;
    let dir = folder("set-profile");
    let config = dir.join("config.toml");
    let profile = layers::profile_file(&config, "work");
    fs::create_dir_all(profile.parent().unwrap()).unwrap();
    fs::write(&config, "sound = true\n").unwrap();
    fs::write(&profile, "music = false\n").unwrap();
    let context = context(&dir);
    let held = atomic::lock(&context.locks, &profile).unwrap();
    fs::write(profile.with_file_name("work.toml~~"), "music = false\n").unwrap();
    fs::write(&profile, "mus").unwrap();
    let set = perform(
        Cmd::SetConfig {
            config: config.clone(),
            layers: layers::Sources::of_profile(Some("work")),
            setting: Setting::Sound(false),
        },
        &context,
    );
    drop(held);
    assert!(
        matches!(
            &set[..],
            [Msg::ConfigSet {
                failure: Some(_),
                ..
            }]
        ),
        "the held profile refuses the setting"
    );
    assert_eq!(
        fs::read_to_string(&config).unwrap(),
        "sound = true\n",
        "the config stays"
    );
    assert_eq!(
        fs::read_to_string(&profile).unwrap(),
        "mus",
        "the profile stays"
    );
}

// WRITE-17, A3R-72, COMP-6: the reads after a change of the keys, and the read of the tips, take
// the locks of the runtime: a write of a second zendo that is halfway in that folder ends first,
// and the reads get the whole text; the command of the tips answers with a message of the tips.
#[test]
fn the_reads_of_the_settings_take_the_locks_of_the_runtime() {
    let dir = folder("settings-reads");
    let (config, keymap) = (dir.join("config.toml"), dir.join("keys.toml"));
    fs::write(
        &config,
        format!("keymap = {:?}\n", keymap.display().to_string()),
    )
    .unwrap();
    fs::write(&keymap, "[read]\n").unwrap();
    let context = context(&dir);
    let now = atomic::meet_halfway(
        &context.locks,
        &keymap,
        Some(b"[read]\nas"),
        b"[read]\nask = [\"alt-x\"]\n",
        || keys_now(&context.locks, &config, &Default::default(), keymap.clone()),
    );
    assert!(
        now.problems.is_empty(),
        "the whole keymap: {:?}",
        now.problems
    );
    // The config too: its whole text names the keymap file (A3R-81).
    let named = format!("keymap = {:?}\n", keymap.display().to_string());
    let now = atomic::meet_halfway(
        &context.locks,
        &config,
        Some(b"keym"),
        named.as_bytes(),
        || keys_now(&context.locks, &config, &Default::default(), keymap.clone()),
    );
    assert_eq!(
        now.file,
        Some(keymap.display().to_string()),
        "the whole config"
    );
    let theirs = format!(
        "keymap = {:?}\ntips = false\n",
        keymap.display().to_string()
    );
    let tips = atomic::meet_halfway(
        &context.locks,
        &config,
        Some(b"tip"),
        theirs.as_bytes(),
        || {
            super::tips(
                tips::Cmd::Load(config.clone()),
                &Default::default(),
                &context,
            )
        },
    );
    assert!(
        matches!(tips, tips::Msg::Loaded(false)),
        "the whole config: {tips:?}"
    );
}

// FILES-100: the diff of the recap of a worktree comes back with the name of the base that it was
// asked against, for the prompt of the recap.
#[test]
fn the_recap_diff_keeps_the_name_of_its_base() {
    let dir = folder("recap-base");
    let answer = one(
        &dir,
        Cmd::docs(library_io::Cmd::WorktreeDiff {
            root: dir.clone(),
            wt: "none".into(),
            base: Some("refs/heads/topic".into()),
            name: "topic".into(),
        }),
    );
    assert!(
        matches!(&answer, Msg::Docs(docs::News::Library(library_io::News::WorktreeDiff { name, .. })) if name == "topic"),
        "{answer:?}"
    );
    let _ = fs::remove_dir_all(dir.parent().unwrap());
}

// WORK-15, WORK-17: the delta reads git HEAD with the rules of a base: the answer tells a text, a
// new file, and a file that was not read, as in a worktree that is gone.
#[test]
fn the_head_of_the_delta_is_read_as_a_base() {
    let dir = folder("delta-head");
    let git = |args: &[&str]| {
        assert!(
            process::Command::new("git")
                .args(["-c", "user.name=t", "-c", "user.email=t@t"])
                .args(args)
                .current_dir(&dir)
                .output()
                .unwrap()
                .status
                .success(),
            "{args:?}"
        )
    };
    git(&["init", "-q", "-b", "main"]);
    fs::write(dir.join("a.md"), "# a\n").unwrap();
    git(&["add", "-A"]);
    git(&["commit", "-q", "-m", "a"]);
    let read = |rel: &str| {
        let ticket = app::Latest::<()>::default().start().0;
        let ask = work_io::Cmd::Read {
            rel: rel.into(),
            ticket,
            root: dir.clone(),
            rev: None,
        };
        match super::view::work(&context(&dir), ask) {
            work_io::News::Read { read, .. } => *read,
            other => panic!("not the text of a base: {other:?}"),
        }
    };
    assert!(read("a.md").text.as_deref() == Some("# a\n"));
    let new = read("new.md");
    assert!(new.text.is_none() && new.said.unread.is_none());
    let gone = read(".worktrees/9/a.md");
    assert!(
        gone.text.is_none() && gone.said.unread.is_some(),
        "a worktree that is gone"
    );
    let _ = fs::remove_dir_all(dir.parent().unwrap());
}

/// A repository file `text` at `<dir>/main` with the consent of the user, as the layers of a run
/// with the profile `profile`.
fn team(dir: &Path, text: &str, profile: Option<&str>) -> layers::Sources {
    use crate::setup::config::repo_file::{RepoFile, hash};
    fs::create_dir_all(dir.join("main")).unwrap();
    fs::write(dir.join("main/zendo.toml"), text).unwrap();
    let repo = RepoFile {
        root: dir.join("main"),
        home: dir.to_path_buf(),
        user: Some("u".into()),
        allowed: vec![hash(text.as_bytes())],
    };
    layers::Sources {
        profile: profile.map(str::to_string),
        repo: Some(repo),
    }
}

// REPO-3: `a change of a team setting goes into the overrides`: a change of a setting that the
// repository file sets goes into the overrides file of the run, the one of the profile while a
// profile applies; a change of a setting that an overrides file sets goes into the last one that
// sets it; any other change goes as PROFILE-23 says. The repository file and the other lines stay.
#[test]
fn a_change_of_a_team_setting_goes_into_the_overrides() {
    use crate::core::app::Setting;
    use crate::setup::config::repo_file::{overrides_file, profile_overrides_file};
    let dir = folder("team-setting");
    let config = dir.join("config.toml");
    let text = "# the sound of the team\nsound = false\n";
    let layers = team(&dir, text, None);
    fs::write(&config, "# mine\ntips = true\n").unwrap();
    let context = context(&dir);
    let set = |layers: &layers::Sources, setting| {
        perform(
            Cmd::SetConfig {
                config: config.clone(),
                layers: layers.clone(),
                setting,
            },
            &context,
        )
    };
    assert!(matches!(
        &set(&layers, Setting::Sound(true))[..],
        [Msg::ConfigSet { failure: None, .. }]
    ));
    let over = fs::read_to_string(overrides_file(&config)).unwrap();
    assert!(
        over.contains("sound = true") && over.starts_with("# zendo overrides"),
        "a head of its own: {over}"
    );
    let same = || {
        (
            fs::read_to_string(dir.join("main/zendo.toml")).unwrap(),
            fs::read_to_string(&config).unwrap(),
        )
    };
    assert_eq!(
        same(),
        (text.to_string(), "# mine\ntips = true\n".to_string()),
        "the repository file and the config keep every byte"
    );
    // With the profile `work`: the last overrides file that sets the sound gets the change.
    fs::create_dir_all(dir.join("profiles")).unwrap();
    fs::write(dir.join("profiles/work.toml"), "").unwrap();
    let work = layers::Sources {
        profile: Some("work".into()),
        ..layers.clone()
    };
    set(&work, Setting::Sound(false));
    assert!(
        fs::read_to_string(overrides_file(&config))
            .unwrap()
            .contains("sound = false")
            && !profile_overrides_file(&config, "work").exists()
    );
    fs::remove_file(overrides_file(&config)).unwrap();
    set(&work, Setting::Sound(true));
    assert!(
        fs::read_to_string(profile_overrides_file(&config, "work"))
            .unwrap()
            .contains("sound = true")
    );
    // A setting that no layer after the config sets goes into the config (PROFILE-23).
    set(&work, Setting::TipsOff);
    assert_eq!(
        same(),
        (text.to_string(), "# mine\ntips = false\n".to_string())
    );
}

// REPO-4, FAIL-2: `a failed write of an override counts for the run`: while the write of the
// overrides file fails, the change is not saved, the message names the file, and no file changes;
// in the app the sound that the user turned on stays on for the run, and the failure shows.
#[test]
fn a_failed_write_of_an_override_counts_for_the_run() {
    use crate::core::app::Setting;
    use crate::setup::config::repo_file::overrides_file;
    let dir = folder("team-setting-fails");
    let config = dir.join("config.toml");
    let layers = team(&dir, "sound = false\n", None);
    fs::write(&config, "tips = true\n").unwrap();
    let context = context(&dir);
    // The user turns the sound on in the app: off, then on, as the button does.
    let mut app = test_app::app();
    let toggle = || Msg::sound(core_attention::Msg::ToggleSound);
    let cmds: Vec<Cmd> = (0..2)
        .flat_map(|_| step::update(&mut app, toggle(), clock::now()))
        .collect();
    let setting = cmds.iter().rev().find_map(|c| {
        if let Cmd::SetConfig { setting, .. } = c {
            Some(setting.clone())
        } else {
            None
        }
    });
    assert_eq!(
        (query::sound(&app).attention().sound(), setting.clone()),
        (true, Some(Setting::Sound(true)))
    );
    let held = atomic::lock(&context.locks, &overrides_file(&config)).unwrap();
    let set = perform(
        Cmd::SetConfig {
            config: config.clone(),
            layers,
            setting: setting.unwrap(),
        },
        &context,
    );
    drop(held);
    let failure = match &set[..] {
        [
            Msg::ConfigSet {
                failure: Some(f), ..
            },
        ] => f.clone(),
        other => panic!("the write fails: {other:?}"),
    };
    assert!(failure.contains("config.overrides.toml"), "{failure}");
    assert!(!overrides_file(&config).exists());
    assert_eq!(
        (
            fs::read_to_string(&config).unwrap(),
            fs::read_to_string(dir.join("main/zendo.toml")).unwrap()
        ),
        ("tips = true\n".into(), "sound = false\n".into())
    );
    for msg in set {
        step::update(&mut app, msg, clock::now());
    }
    let shown = query::status(&app).view().said.unwrap_or_default();
    assert!(
        query::sound(&app).attention().sound(),
        "the sound stays on for the run"
    );
    assert!(
        shown.starts_with("sound on; not saved: ") && shown.contains("config.overrides.toml"),
        "{shown}"
    );
}

// REPO-1, REKEY-27: a write of the keys without the layers of the run would go into the wrong
// file: it fails, and writes no file.
#[test]
fn a_write_of_the_keys_without_the_layers_fails_and_writes_nothing() {
    use crate::keys::{KeySeq, Pane};
    let dir = folder("keys-no-layers");
    let config = dir.join("config.toml");
    let key = KeySeq::parse("alt-x").unwrap();
    let target = KeyTarget {
        pane: Pane::Read,
        action: "ask",
        key,
    };
    let ask = rekey::Cmd::Write {
        config,
        target,
        keys: vec![key],
        word: "ask".into(),
    };
    let got = perform(Cmd::Rekey { ask, layers: None }, &context(&dir));
    assert!(
        matches!(&got[..], [Msg::Rekey(rekey::Msg::Written { result: Err(e), .. })] if e == "no layers of the run"),
        "{got:?}"
    );
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 0, "no file is written");
}

// REPO-3: the keys of an action that the repository file sets go into the overrides file of the run;
// the repository file and the config stay.
#[test]
fn a_change_of_a_team_key_goes_into_the_overrides() {
    use crate::keys::{KeySeq, Pane};
    use crate::setup::config::repo_file::overrides_file;
    let dir = folder("team-keys");
    let config = dir.join("config.toml");
    let text = "[keys.read]\nask = [\"alt-a\"]\n";
    let layers = team(&dir, text, None);
    fs::write(&config, "tips = true\n").unwrap();
    let key = KeySeq::parse("alt-x").unwrap();
    let target = KeyTarget {
        pane: Pane::Read,
        action: "ask",
        key,
    };
    let ask = rekey::Cmd::Write {
        config: config.clone(),
        target,
        keys: vec![key],
        word: "ask".into(),
    };
    let got: rekey::Msg<()> = super::rekey(ask, true, &layers, &context(&dir));
    assert!(
        matches!(got, rekey::Msg::Written { result: Ok(_), .. }),
        "{got:?}"
    );
    let over = fs::read_to_string(overrides_file(&config)).unwrap();
    assert!(
        over.contains("[keys.read]") && over.contains("alt-x"),
        "{over}"
    );
    assert_eq!(
        (
            fs::read_to_string(&config).unwrap(),
            fs::read_to_string(dir.join("main/zendo.toml")).unwrap()
        ),
        ("tips = true\n".into(), text.into())
    );
}

// REPO-3: while the repository file names a keymap file, the keys of an action that no `[keys]` of
// the layers sets go into `[keys]` of the overrides file of the run, which applies over every
// keymap file; the keymap file of the team and the config stay.
#[test]
fn a_change_of_a_key_under_a_team_keymap_goes_into_the_overrides() {
    use crate::keys::{KeySeq, Pane};
    use crate::setup::config::repo_file::overrides_file;
    let dir = folder("team-keymap");
    let config = dir.join("config.toml");
    fs::write(dir.join("team.toml"), "[read]\nask = [\"alt-a\"]\n").unwrap();
    let layers = team(
        &dir,
        &format!("keymap = \"{}\"\n", dir.join("team.toml").display()),
        None,
    );
    fs::write(&config, "tips = true\n").unwrap();
    let key = KeySeq::parse("alt-x").unwrap();
    let target = KeyTarget {
        pane: Pane::Read,
        action: "ask",
        key,
    };
    let ask = rekey::Cmd::Write {
        config: config.clone(),
        target,
        keys: vec![key],
        word: "ask".into(),
    };
    let got: rekey::Msg<()> = super::rekey(ask, true, &layers, &context(&dir));
    assert!(
        matches!(got, rekey::Msg::Written { result: Ok(_), .. }),
        "{got:?}"
    );
    let over = fs::read_to_string(overrides_file(&config)).unwrap_or_default();
    assert!(
        over.contains("[keys.read]") && over.contains("alt-x"),
        "{over}"
    );
    assert_eq!(
        (
            fs::read_to_string(&config).unwrap(),
            fs::read_to_string(dir.join("team.toml")).unwrap()
        ),
        ("tips = true\n".into(), "[read]\nask = [\"alt-a\"]\n".into())
    );
}

// REPO-3: a key under a keymap file of a later layer goes into the overrides file of the run: the
// one of the profile while a profile applies, also when only `config.overrides.toml` names the
// keymap file.
#[test]
fn a_key_under_a_later_keymap_goes_into_the_overrides_file_of_the_run() {
    use crate::setup::config::layers::{Sources, keys_override};
    use crate::setup::config::repo_file::profile_overrides_file;
    let dir = folder("later-keymap");
    let config = dir.join("config.toml");
    fs::write(&config, "tips = true\n").unwrap();
    fs::create_dir_all(dir.join("profiles")).unwrap();
    fs::write(dir.join("profiles/work.toml"), "width = 90\n").unwrap();
    fs::write(
        dir.join("config.overrides.toml"),
        format!("keymap = \"{}\"\n", dir.join("team.toml").display()),
    )
    .unwrap();
    let got = keys_override(
        &context(&dir).locks,
        &config,
        &Sources::of_profile(Some("work")),
        ("read", "ask"),
    );
    assert_eq!(got, Some(profile_overrides_file(&config, "work")));
    assert_eq!(
        keys_override(
            &context(&dir).locks,
            &config,
            &Sources::of_profile(None),
            ("read", "ask")
        ),
        Some(dir.join("config.overrides.toml"))
    );
}

// REPO-3, CMD-19: without a config file there is no overrides file either: the change is refused,
// and no file of the current folder gets it.
#[test]
fn no_config_file_has_no_overrides_file() {
    use crate::core::app::Setting;
    let dir = folder("team-no-config");
    let layers = team(&dir, "sound = false\n", None);
    let file = layers::file_for_in(&context(&dir).locks, Path::new(""), &layers, "sound");
    assert_eq!(file, PathBuf::new());
    let set = perform(
        Cmd::SetConfig {
            config: PathBuf::new(),
            layers,
            setting: Setting::Sound(true),
        },
        &context(&dir),
    );
    assert!(
        matches!(
            &set[..],
            [Msg::ConfigSet {
                failure: Some(_),
                ..
            }]
        ),
        "{set:?}"
    );
}

// SYNTAX-4, REPO-3: a decline goes into the file of the run that `[highlight]` goes to, here the
// overrides file under a repository file that sets `[highlight]`; a list goes as a whole, so that
// file gets the extensions that the run declines already with the new ones, and the config and
// the repository file stay.
#[test]
fn a_decline_keeps_the_declined_extensions_of_the_run() {
    use crate::core::app::Setting;
    use crate::setup::config::repo_file::overrides_file;
    let dir = folder("team-declined");
    let config = dir.join("config.toml");
    let team_text = "[highlight]\nlanguages = [\"rust\"]\n";
    let layers = team(&dir, team_text, None);
    fs::write(&config, "[highlight]\ndeclined = [\"foo\"]\n").unwrap();
    let set = perform(
        Cmd::SetConfig {
            config: config.clone(),
            layers,
            setting: Setting::Declined(vec!["bar".into()]),
        },
        &context(&dir),
    );
    assert!(
        matches!(&set[..], [Msg::ConfigSet { failure: None, .. }]),
        "{set:?}"
    );
    let over: toml::Table = fs::read_to_string(overrides_file(&config))
        .unwrap()
        .parse()
        .unwrap();
    let declined = over
        .get("highlight")
        .and_then(|h| h.get("declined"))
        .cloned();
    assert_eq!(
        declined,
        Some(toml::Value::from(vec!["bar", "foo"])),
        "{over}"
    );
    assert_eq!(
        (
            fs::read_to_string(&config).unwrap(),
            fs::read_to_string(dir.join("main/zendo.toml")).unwrap()
        ),
        (
            "[highlight]\ndeclined = [\"foo\"]\n".into(),
            team_text.into()
        )
    );
}

// SYNTAX-4, REPO-3, ADR 0043: the search for the extensions without a syntax names the file that a
// decline in zendo goes to, for the instructions of the agent: the overrides file while the
// repository file sets `[highlight]`, else the config. The function of the question answers with
// no wrap, and the arm of `perform` gives it the layers of the command and wraps it once.
#[test]
fn the_search_of_the_syntaxes_names_the_file_of_a_decline() {
    use crate::core::machine::syntax_ask::{Cmd as SyntaxCmd, Msg as SyntaxMsg};
    use crate::setup::config::repo_file::overrides_file;
    let dir = folder("team-highlight-file");
    let config = dir.join("config.toml");
    fs::write(&config, "[highlight]\ndeclined = [\"foo\"]\n").unwrap();
    for (team_text, file) in [
        (
            "[highlight]\nlanguages = [\"rust\"]\n",
            overrides_file(&config),
        ),
        ("width = 90\n", config.clone()),
    ] {
        let layers = team(&dir, team_text, None);
        let ask = || SyntaxCmd::FindUncovered {
            root: dir.join("no-repository"),
            declined: Vec::new(),
            key: "highlight",
            config: config.clone(),
        };
        let got = super::syntax(ask(), &layers, &context(&dir));
        assert!(
            matches!(&got, SyntaxMsg::Found { file: f, .. } if *f == file),
            "{got:?}"
        );
        let wrapped = one(&dir, Cmd::Syntax { ask: ask(), layers });
        assert!(
            matches!(&wrapped, Msg::Syntax(SyntaxMsg::Found { file: f, .. }) if *f == file),
            "{wrapped:?}"
        );
    }
}

#[test]
fn the_room_for_a_save_answers_through_the_docs_group() {
    // BUDGET-1, COMP-6: the room for the text of the next save comes back in the news of the docs
    // group for the editor, which the group gives to it; the runtime does not know where the
    // editor is.
    use crate::core::shared::editor_io::{Cmd as EditorCmd, News};
    let answer = perform(
        Cmd::docs(EditorCmd::Spare { bytes: 64 }),
        &Context::default(),
    );
    assert!(
        matches!(&answer[..], [Msg::Docs(docs::News::Editor(News::Spare(room)))] if room.capacity() >= 64),
        "{answer:?}"
    );
}

#[test]
fn a_command_whose_success_tells_nothing_answers_only_its_failure() {
    // COMMAND-8, FAIL-1, FAIL-6, #354: in a repository whose `.zendo` is a file, a line of the log
    // gives one failure that names the log file; in one whose `.zendo` is a folder, it gives no
    // message.
    let append = |lines: &[&str]| {
        let lines = lines.iter().map(|line| line.to_string()).collect();
        Cmd::Agent(asked_by_agent(vec![agent::Msg::log_lines(lines)]))
    };
    let broken = folder("log-broken");
    fs::write(broken.join(".zendo"), "a file in the place of the folder").unwrap();
    let lines = ["zendo: one", "zendo: two"];
    let answers = perform(append(&lines), &Context::new(broken.clone()));
    let named = agent::LogLines::failed(broken_log(&broken));
    assert!(
        matches!(&answers[..], [Msg::Agent(agent::Msg::LogLines(l))] if *l == named),
        "one failure that names the log file: {answers:?}"
    );
    // ADR 0043: the function of the log answers with the answer of the lines of the log only,
    // with no wrap of the group or of the root.
    let failed = processes::logged(&broken, &["zendo: three".to_string()]);
    assert_eq!(failed, Some(named));
    let fine = folder("log-fine");
    fs::create_dir(fine.join(".zendo")).unwrap();
    let answers = processes::logged(&fine, &lines.map(String::from));
    assert!(
        answers.is_none(),
        "a line that zendo appends gives no message: {answers:?}"
    );
    let written = fs::read_to_string(fine.join(".zendo").join("agent.log")).unwrap();
    assert_eq!(written, "zendo: one\nzendo: two\n");
    fs::remove_dir_all(broken).unwrap();
    fs::remove_dir_all(fine).unwrap();
}

/// The failure of the log of the agent in `root`, whose `.zendo` is a file: the folder cannot be
/// made, so each line fails with that error.
fn broken_log(root: &Path) -> shared::LogFailure {
    let error = fs::create_dir_all(root.join(".zendo")).unwrap_err();
    shared::LogFailure {
        file: root.join(".zendo").join("agent.log"),
        error: error.to_string(),
    }
}

#[test]
fn a_stop_whose_line_of_the_log_fails_tells_the_background_processes() {
    // COMMAND-8, FAIL-1, #354: the log of a stop is a message of the background processes when
    // zendo cannot append it; the group 1 gets no signal (BG-3).
    let dir = folder("stop-log-broken");
    fs::write(dir.join(".zendo"), "a file in the place of the folder").unwrap();
    // ADR 0043: the function of the background processes answers with the answers of a process
    // only, with no wrap.
    let answers = processes::stop(&dir, 1, false, "npm run dev");
    let expected = [
        agent::Stop::refused(1, "npm run dev".into()),
        agent::Stop::log_failed(broken_log(&dir)),
    ];
    assert_eq!(answers, expected);
    fs::remove_dir_all(dir).unwrap();
}

// COMMAND-8, FAIL-6: when no tool of the clipboard takes the text, one failure names the tools that
// zendo tried. The tools are a parameter: the test changes no variable of the process.
#[test]
fn a_copy_that_no_tool_takes_names_the_tools() {
    let tools: [(&str, &[&str]); 2] = [
        ("zendo-no-such-copy-tool", &[]),
        ("zendo-no-such-copy-tool-2", &["--in"]),
    ];
    let answer = super::copied("hello", &tools);
    assert!(
        matches!(&answer, Some(copies::Msg::Failed { tools }) if *tools == ["zendo-no-such-copy-tool", "zendo-no-such-copy-tool-2"]),
        "one failure of the copies, with no wrap, that names the tools: {answer:?}"
    );
}

// COMMAND-8: a copy that a tool takes gives no message. The tool is the program of this test,
// which lists its tests and ends well: the test starts no other program.
#[test]
fn a_copy_that_a_tool_takes_tells_nothing() {
    use std::env;
    let exe = env::current_exe().expect("the program of the test");
    let tool = exe.to_str().expect("a path of text");
    let tools: [(&str, &[&str]); 2] = [("zendo-no-such-copy-tool", &[]), (tool, &["--list"])];
    let answer = super::copied("hello", &tools);
    assert!(answer.is_none(), "{answer:?}");
}

// LINK-4, COMP-6, ADR 0043: the open of a web address answers with the news of the search of the
// link, with no wrap of the root; the opener of the test takes the address.
#[test]
fn an_open_of_a_link_answers_the_search_of_the_link() {
    use crate::core::shared::link_io::{Cmd as LinkOpenCmd, News};
    let context = Context {
        opener: |_| Ok(()),
        ..Context::default()
    };
    let news = link_open(LinkOpenCmd::Open("https://example.com".into()), &context);
    assert!(
        matches!(&news, News::Opened { target, failure: None } if target == "https://example.com"),
        "{news:?}"
    );
}

// CLAUDE-16, COMP-6, ADR 0043: the files of a paste answer with the news of the chat inputs, and
// the agent group wraps them once into its own message; `perform` wraps the message of the group
// into the message of the root.
#[test]
fn a_command_of_the_agent_group_answers_its_child() {
    use crate::core::agent;
    use zendo_core::core::shared::agent::ChatAsk;
    let ask = || ChatAsk::DroppedFiles {
        text: "no file".into(),
    };
    let news = files_dropped("no file".into());
    let dropped = r#"Dropped { text: "no file", files: None }"#;
    assert_eq!(format!("{news:?}"), format!("FilesDropped({dropped})"));
    let group = processes::perform(agent::Cmd::ChatInput(ask()), &Context::default());
    let once = format!("FilesDropped(FilesDropped({dropped}))");
    assert_eq!(format!("{group:?}"), format!("[{once}]"));
    let root = perform(Cmd::agent(ask()), &Context::default());
    assert_eq!(format!("{root:?}"), format!("[Agent({once})]"));
}

// WORK-12, COMP-6, ADR 0043: the input of a recap answers with its own answer, which the agent
// group gives the jobs; with no file that needs a recap there is no input.
#[test]
fn the_input_of_a_recap_answers_the_jobs() {
    use zendo_core::core::agent::RecapRead;
    let dir = folder("recap-input");
    let answer = read_recap(&[], true, &context(&dir));
    assert_eq!(answer, RecapRead::read(true, None), "{answer:?}");
    fs::remove_dir_all(dir.parent().unwrap()).unwrap();
}

// NOTE-35, COMP-6, ADR 0043: a new note over a file that is there answers through the dispatch of
// `perform` with the place of the note before its write, each in the news of the docs group: the
// core follows the file before it hears of the write.
#[test]
fn a_new_note_over_a_file_answers_its_place_before_its_write() {
    let dir = folder("dispatch-placed");
    let (asked, free) = (dir.join("a.md"), dir.join("a-2.md"));
    fs::write(&asked, "theirs\n").unwrap();
    let write = writes_io::Cmd::Write {
        path: asked.clone(),
        body: "mine\n".into(),
        base: None,
        queued: false,
        new: true,
    };
    let answers = perform(Cmd::docs(write), &context(&dir));
    assert!(
        matches!(&answers[..], [Msg::Docs(docs::News::Writes(writes_io::News::Placed { asked: a, at })), Msg::Docs(docs::News::Writes(writes_io::News::Written { path, result: Ok(_) }))] if *a == asked && *at == free && *path == free),
        "{answers:?}"
    );
    fs::remove_dir_all(dir.parent().unwrap()).unwrap();
}

// ADR 0043, COMP-6: the type of each function that performs the commands of an owner holds only the
// answers of that owner; a function that answers with a message of the root again does not build.
const _: fn(docs::Cmd, &Context) -> Vec<docs::News> = super::docs_group;
const _: fn(&Context, writes_io::Cmd) -> Vec<writes_io::News> = super::files::write_note;
const _: fn(&Context, work_io::Cmd) -> work_io::News = super::view::work;
const _: fn(agent::Cmd, &Context) -> Vec<agent::Msg> = processes::perform;
const _: fn(&Path, u32, bool, &str) -> Vec<agent::Stop> = processes::stop;
const _: fn(&Path, &[String]) -> Option<agent::LogLines> = processes::logged;
const _: fn(link_io::Cmd, &Context) -> link_io::News = link_open;

// FONT-34, ADR 0043, COMP-6: a look at the fonts answers the font list with no wrap, and the
// dispatch of `perform` wraps the answer once into the message of the root. The look runs where
// FONT-34 lists nothing: no font in the folders and no recipe of the terminal.
#[test]
fn a_look_at_the_fonts_answers_the_font_list() {
    let dir = folder("fonts-look");
    let look = || fonts::Cmd::Look {
        dirs: vec![dir.join("no-fonts")],
        recipes: dir.join("no-recipes.toml"),
        terminal: "none".into(),
    };
    let seen = perform_fonts::fonts(look(), &context(&dir).locks);
    assert!(
        matches!(&seen, fonts::Msg::Seen { installed, missing: true, works: false, current: None } if installed.is_empty()),
        "no font and no recipe: {seen:?}"
    );
    let answers = perform(Cmd::Look(look::Cmd::Look(look())), &context(&dir));
    assert!(
        matches!(
            &answers[..],
            [Msg::Look(look::Msg::Fonts(fonts::Msg::Seen { .. }))]
        ),
        "{answers:?}"
    );
    fs::remove_dir_all(dir.parent().unwrap()).unwrap();
}

// ADR 0043, COMP-6: a command of the settings answers with the message of its owner only: the
// tips, the question about the syntaxes, the change of a key and the font list.
const _: fn(tips::Cmd, &layers::Sources, &Context) -> tips::Msg = super::tips;
const _: fn(syntax_ask::Cmd, &layers::Sources, &Context) -> syntax_ask::Msg = super::syntax;
const _: fn(rekey::Cmd, bool, &layers::Sources, &Context) -> rekey::Msg<()> = super::rekey;
const _: fn(fonts::Cmd, &Path) -> fonts::Msg = perform_fonts::fonts;

// ADR 0043, COMP-6: a command of the root answers with the data of a message of the root, and only
// the arm of `perform` builds that message: no function of a command of the root can build the
// message of a child.
const _: fn(&Path, Own, &str) -> io::Result<()> = super::write_own;
const _: fn(&Context, &FileOp) -> Result<Option<String>, Refusal> = super::file;
const _: fn(&Context, &Path, &layers::Sources, &Setting) -> Option<String> = super::set_config;
const _: fn(PasteInto) -> super::Pasted = super::read_clipboard;

// ADR 0043, COMP-6: a copy that no tool takes answers the copies only, through the sink of the
// worker of the copies.
const _: fn(&str, &[clipboard::Tool]) -> Option<copies::Msg> = super::copied;
