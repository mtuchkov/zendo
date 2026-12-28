//! A move of a file and the answers that are on their way.
use super::{App, Cmd, Commands, FileOp, PathBuf, Refusal, docs_msg};
use crate::core::agent::{self};
use crate::core::app::Path;
use crate::core::app::SafeCmd;
use crate::core::app::msg::Msg;
use crate::core::app::new::tests;
use crate::core::app::{
    BaseHash, files, files_apply, info, library_said, query, step, version, worktree,
};
use crate::core::shared::Ticket;
use crate::core::shared::edit_mode;
use crate::core::shared::editor_io;
use crate::core::shared::file_op;
use crate::core::shared::find_io;
use crate::core::shared::find_io::WorkerCmd;
use crate::core::shared::library_io;
use crate::core::shared::library_io::Out as LibraryOut;
use crate::core::shared::note::Note;
use crate::core::shared::read_place;
use crate::core::shared::state;
use crate::core::shared::tree;
use crate::core::shared::work_io;
use crate::core::shared::writes_io;
use crate::core::times;
use crate::core::{app, docs, shared as core_shared, ui};
use crate::keys::Pane;
use crate::text::decor::Decor;
use crate::text::editor::SPARE_FROM;
use crate::text::shared as text_shared;
use std::collections::BTreeSet;
use std::sync::OnceLock;
use std::time::{Duration, Instant};
use std::{mem, path};
use zendo_test_support::testing;
use zendo_test_support::testing::screen::test_terminal;

/// The runtime tells the writes `news`: the root gives it to the docs group, as `step` does.
fn told(app: &mut App, cmds: &mut Commands, news: writes_io::News) {
    files::writes_news(app, cmds, docs::News::Writes(news));
}

/// The runtime wrote the document `path`, or could not.
fn note_written(
    app: &mut App,
    cmds: &mut Commands,
    path: PathBuf,
    result: Result<text_shared::Shared, String>,
) {
    told(app, cmds, writes_io::News::Written { path, result });
}

/// The notes that the Notes view of the tree shows, as the screen draws them (FILES-69): the notes
/// that the library holds.
fn listed(app: &mut App) -> Vec<PathBuf> {
    let mut cmds = app::Commands::default();
    super::super::tree::show_tree_view(app, &mut cmds, tree::View::Notes);
    drop(step::finish(app, cmds));
    let view = app.docs.tree_view();
    let files = view.rows.iter().filter(|row| row.kind == tree::Kind::File);
    files.map(|row| app.cfg.root.join(&row.rel)).collect()
}

/// The files whose write runs, in no order.
fn running(app: &App) -> BTreeSet<PathBuf> {
    app.docs.writes_running().into_iter().collect()
}

/// The texts whose write failed, as a quit writes them once more (WRITE-7, S76-12).
fn again_at_quit(app: &mut App) -> Vec<(PathBuf, String)> {
    let mut cmds = app::Commands::default();
    docs_msg(app, &mut cmds, docs::Msg::Quit);
    let writes = step::finish(app, cmds)
        .into_iter()
        .filter_map(|command| match command {
            Cmd::Docs(docs::Cmd::Writes(writes_io::Cmd::Write { path, body, .. })) => {
                Some((path, body.to_string()))
            }
            _ => None,
        });
    writes.collect()
}

/// The ticket of the load of the notes among `commands`.
fn load_in(commands: &[Cmd]) -> Option<Ticket> {
    commands.iter().find_map(|command| match command {
        Cmd::Docs(docs::Cmd::Library(library_io::Cmd::LoadNotes { ticket, .. })) => Some(*ticket),
        _ => None,
    })
}

#[test]
fn a_load_from_before_a_move_does_not_bring_the_old_name_back() {
    // TICKET-1: the model has the new name at once. A load of the notes that ran before the
    // move has the file under its old name: its answer is old, and one more load follows the
    // move.
    let mut app = tests::app();
    let mut cmds = app::Commands::default();
    let (old, new) = (
        PathBuf::from("/r/docs/notes/2026-11-20-a.md"),
        PathBuf::from("/r/docs/notes/2026-11-20-b.md"),
    );
    let note = |path: &Path| Note::of(path, "# A\n".to_string(), app_time());
    files::reload(&mut app, &mut cmds);
    let first = load_in(&step::finish(&mut app, mem::take(&mut cmds))).expect("a load");
    files::notes_loaded(
        &mut app,
        &mut cmds,
        first,
        vec![note(&old)],
        &[],
        Vec::new(),
    );
    files::reload(&mut app, &mut cmds);
    let flying = load_in(&step::finish(&mut app, mem::take(&mut cmds))).expect("a load that runs");
    super::move_file(&mut app, &mut cmds, &old, &new);
    let commands = step::finish(&mut app, mem::take(&mut cmds));
    let moved = commands
        .iter()
        .position(|command| matches!(command, Cmd::File(FileOp::Move { .. })))
        .expect("the move");
    let load = commands
        .iter()
        .position(|command| {
            matches!(
                command,
                Cmd::Docs(docs::Cmd::Library(library_io::Cmd::LoadNotes { .. }))
            )
        })
        .expect("a load after the move");
    assert!(moved < load, "the load runs after the move");
    files::notes_loaded(
        &mut app,
        &mut cmds,
        flying,
        vec![note(&old)],
        &[],
        Vec::new(),
    );
    assert_eq!(
        listed(&mut app),
        [new],
        "the answer from before the move changes nothing"
    );
}

fn app_time() -> chrono::DateTime<chrono::Local> {
    chrono::DateTime::from_timestamp(1_795_000_000, 0)
        .expect("a time")
        .with_timezone(&chrono::Local)
}

#[test]
fn a_name_with_a_thread_of_the_profile_is_known() {
    // NOTE-35, PROFILE-4: the thread of a note is kept under the agent with its profile; a new
    // note does not take the name of a note that has a thread in this profile.
    let mut app = tests::app();
    app.cfg.agent = "agent".into();
    app.cfg.agent_env.profile = Some("work".into());
    let path = PathBuf::from("/r/docs/notes/2026-11-20-a.md");
    assert!(!version::name_known(&app, &path));
    let threads = app.cfg.threads_key();
    let rel = info::rel(&app, &path);
    app.state.set_session(&threads, &rel, "id-1".into());
    assert!(
        version::name_known(&app, &path),
        "the thread of the profile `work`"
    );
}

#[test]
fn the_runtime_forgets_a_move_when_the_model_follows_it() {
    // FILES-13: after a move the runtime gives the waiting commands of the old name to the new
    // file; when the answer of the move comes, the model says that it follows the new name, so
    // a later file under the old name is a file of its own. For each kind of move.
    let (old, new) = (
        PathBuf::from("/r/docs/notes/2026-11-20-a.md"),
        PathBuf::from("/r/docs/notes/2026-11-20-b.md"),
    );
    for done in [None, Some("renamed")] {
        let mut app = tests::app();
        let mut cmds = app::Commands::default();
        let op = FileOp::Move {
            old: old.clone(),
            target: new.clone(),
            done,
        };
        super::file_done(&mut app, &mut cmds, op, Ok(None));
        let commands = step::finish(&mut app, mem::take(&mut cmds));
        assert!(
            commands
                .iter()
                .any(|c| matches!(c, Cmd::Safe(SafeCmd::NoteFollowed { asked }) if *asked == old)),
            "{done:?}: {commands:?}"
        );
    }
}

// COMP-6, COMP-3, NOTE-35: the runtime tells the writes that a new note took the next free name;
// the writes tell it up to the root, which makes the document follow the file, tells the user,
// and says to the runtime that the model follows the new name.
#[test]
fn a_placed_note_is_news_of_the_writes_that_the_root_follows() {
    let mut app = tests::app();
    let (asked, at) = (
        PathBuf::from("/r/docs/notes/2026-11-20-a.md"),
        PathBuf::from("/r/docs/notes/2026-11-20-a-2.md"),
    );
    let placed = writes_io::News::Placed {
        asked: asked.clone(),
        at,
    };
    let commands = step::update(&mut app, Msg::docs(placed), times::now());
    assert!(
        commands
            .iter()
            .any(|c| matches!(c, Cmd::Safe(SafeCmd::NoteFollowed { asked: a }) if *a == asked)),
        "{commands:?}"
    );
    let said = app.status.view().said.unwrap_or_default();
    assert!(said.contains("saved as"), "{said}");
}

// COMP-3: the file `notes/a.md` is deleted: the library tells its parent, the root gives the
// agent group the message to drop the thread of the file, and the chat has no thread of it.
#[test]
fn the_parent_routes_an_out_message() {
    let mut app = tests::app();
    let mut cmds = app::Commands::default();
    app.cfg.root = PathBuf::from("/r");
    let path = PathBuf::from("/r/notes/a.md");
    let key = info::rel(&app, &path);
    let now = app.now;
    drop(tests::agent_in(&mut app).update(
        agent::Msg::thread_item(key.clone(), app::Item::Info("a line".into())),
        now,
    ));
    super::file_done(
        &mut app,
        &mut cmds,
        FileOp::Delete { path, trash: None },
        Ok(None),
    );
    assert!(
        app.agent.threads().get(&key).is_none(),
        "the thread of the deleted file goes"
    );
}

// FAIL-1, FILES-13: the runtime refuses a move that the model made at once: the library and the
// visit take the old name again, the write that waits stays with the old name, and the flash
// tells why.
#[test]
fn a_refused_move_goes_back() {
    let mut app = tests::app();
    let mut cmds = app::Commands::default();
    app.cfg.root = PathBuf::from("/r");
    let (old, new) = (
        PathBuf::from("/r/docs/notes/2026-11-20-a.md"),
        PathBuf::from("/r/docs/notes/2026-11-20-b.md"),
    );
    files::reload(&mut app, &mut cmds);
    let ticket = load_in(&step::finish(&mut app, mem::take(&mut cmds))).expect("a load");
    files::notes_loaded(
        &mut app,
        &mut cmds,
        ticket,
        vec![Note::of(&old, "# A\n".to_string(), app_time())],
        &[],
        Vec::new(),
    );
    super::docs_msg(
        &mut app,
        &mut cmds,
        docs::Msg::work_start_visit(Some(old.clone())),
    );
    files::write_doc(&mut app, &mut cmds, old.clone(), "# A\n\nmine\n".into());
    super::move_file(&mut app, &mut cmds, &old, &new);
    assert!(
        listed(&mut app).contains(&new),
        "the model has the new name at once"
    );
    super::file_done(
        &mut app,
        &mut cmds,
        FileOp::Move {
            old: old.clone(),
            target: new.clone(),
            done: None,
        },
        Err(Refusal::Failed("disk full".into())),
    );
    let listed = listed(&mut app);
    assert!(listed.contains(&old) && !listed.contains(&new));
    assert_eq!(
        app.docs.visit_path(),
        Some(old.as_path()),
        "the visit has the old name"
    );
    assert!(
        running(&app) == [old.clone()].into(),
        "the write that waits keeps the old name"
    );
    let flash = app.status.view().said.unwrap_or_default();
    assert!(flash.contains("disk full"), "{flash}");
}

// FILES-13: a move waits for the runtime: until it answers, the editors and the writes keep the
// old name; a refused move onto a file that is there leaves the writes of that file as they are.
#[test]
fn a_refused_move_leaves_the_writes_of_the_target() {
    let mut app = tests::app();
    let mut cmds = app::Commands::default();
    app.cfg.root = PathBuf::from("/r");
    let (old, new) = (
        PathBuf::from("/r/docs/notes/2026-11-20-a.md"),
        PathBuf::from("/r/docs/notes/2026-11-20-b.md"),
    );
    super::docs_msg(
        &mut app,
        &mut cmds,
        docs::Msg::editor_start_on("a".into(), old.clone()),
    );
    files::write_doc(&mut app, &mut cmds, new.clone(), "# B\n".into());
    files::write_doc(&mut app, &mut cmds, old.clone(), "# A\n".into());
    super::move_file(&mut app, &mut cmds, &old, &new);
    assert_eq!(
        app.docs.edit_path(),
        Some(&old),
        "the editor waits for the answer of the move"
    );
    assert!(
        running(&app) == [old.clone(), new.clone()].into(),
        "the write of the old name waits under it"
    );
    super::file_done(
        &mut app,
        &mut cmds,
        FileOp::Move {
            old: old.clone(),
            target: new.clone(),
            done: None,
        },
        Err(Refusal::Exists),
    );
    assert!(running(&app).len() == 2, "each write keeps its file");
    assert_eq!(app.docs.edit_path(), Some(&old));
}

#[test]
fn a_file_whose_backup_waits_takes_no_move_and_no_delete() {
    // WRITE-26 (S74-7, S74-18 m13, m14): the rename of a move and the delete of the file prompt of
    // a file whose backup waits ask the runtime for nothing.
    let mut app = tests::app();
    let mut cmds = app::Commands::default();
    let path = PathBuf::from("/r/docs/notes/2026-11-20-a.md");
    let keep = docs::Msg::backup_keep(path.clone(), "# A\n".into(), false);
    app.now.local = app_time();
    docs_msg(&mut app, &mut cmds, keep);
    drop(step::finish(&mut app, mem::take(&mut cmds)));
    super::move_file(
        &mut app,
        &mut cmds,
        &path,
        Path::new("/r/docs/notes/2026-11-20-b.md"),
    );
    library_said::library_said(
        &mut app,
        &mut cmds,
        LibraryOut::File(FileOp::Delete {
            path: path.clone(),
            trash: None,
        }),
    );
    let commands = step::finish(&mut app, mem::take(&mut cmds));
    assert!(
        !commands.iter().any(|c| matches!(c, Cmd::File(_))),
        "{commands:?}"
    );
}

#[test]
fn a_load_asked_after_a_write_is_not_read_again() {
    // WRITE-31 (S75-4): the ordered lane reads a load that the core asked after a write once the
    // write ended: the end of the write asks for no second load.
    let mut app = tests::app();
    let mut cmds = app::Commands::default();
    let path = PathBuf::from("/r/docs/notes/2026-11-20-a.md");
    files::write_doc(&mut app, &mut cmds, path.clone(), "# A\n".into());
    files::reload(&mut app, &mut cmds);
    let asked = step::finish(&mut app, mem::take(&mut cmds));
    assert!(load_in(&asked).is_some(), "a load waits");
    note_written(&mut app, &mut cmds, path, Ok("# A\n".into()));
    let after = step::finish(&mut app, mem::take(&mut cmds));
    assert!(load_in(&after).is_none(), "{after:?}");
}

#[test]
fn the_ticket_of_a_load_is_kept_for_each_write() {
    // WRITE-31 (S75-9): writes W1, then a load L, then W2 of one file. The end of W1 asks for no
    // load: L runs after W1 in the ordered lane. The end of W2, while L waits, asks for one: L can
    // have read the file before W2.
    let mut app = tests::app();
    let mut cmds = app::Commands::default();
    let path = PathBuf::from("/r/docs/notes/2026-11-20-a.md");
    files::write_doc(&mut app, &mut cmds, path.clone(), "# A\n".into());
    files::reload(&mut app, &mut cmds);
    files::write_doc(&mut app, &mut cmds, path.clone(), "# A\nmore\n".into());
    let asked = step::finish(&mut app, mem::take(&mut cmds));
    assert!(load_in(&asked).is_some(), "a load waits");
    note_written(&mut app, &mut cmds, path.clone(), Ok("# A\n".into()));
    let after = step::finish(&mut app, mem::take(&mut cmds));
    assert!(
        load_in(&after).is_none(),
        "the first write asks no load: {after:?}"
    );
    note_written(&mut app, &mut cmds, path, Ok("# A\nmore\n".into()));
    let after = step::finish(&mut app, mem::take(&mut cmds));
    assert!(
        load_in(&after).is_some(),
        "the second write asks a load: {after:?}"
    );
}

#[test]
fn a_load_that_starts_after_a_look_takes_its_change() {
    // WRITE-16 (S75-9): a look sees a change while a load L1 waits; a load L2 that starts after
    // the look reads that change: its answer asks no third load.
    let mut app = tests::app();
    let mut cmds = app::Commands::default();
    files::reload(&mut app, &mut cmds);
    let first = load_in(&step::finish(&mut app, mem::take(&mut cmds))).expect("L1");
    files_apply::docs_msg(&mut app, &mut cmds, docs::Msg::library_reload_soon());
    files::reload(&mut app, &mut cmds);
    let second = load_in(&step::finish(&mut app, mem::take(&mut cmds))).expect("L2");
    let loaded = |ticket| {
        docs::Msg::library_loaded(ticket, Vec::new(), Vec::new(), Vec::new(), Vec::new(), None)
    };
    files_apply::docs_msg(&mut app, &mut cmds, loaded(first));
    files_apply::docs_msg(&mut app, &mut cmds, loaded(second));
    let after = step::finish(&mut app, mem::take(&mut cmds));
    assert!(load_in(&after).is_none(), "no third load: {after:?}");
}

#[test]
fn a_failed_load_takes_the_next_one_that_a_look_asked() {
    // WRITE-16, FAIL-1 (S75-10, X6): a look sees a change while a load waits; the load fails, and
    // the next load goes at once.
    let mut app = tests::app();
    let mut cmds = app::Commands::default();
    files::reload(&mut app, &mut cmds);
    let first = load_in(&step::finish(&mut app, mem::take(&mut cmds))).expect("L1");
    files_apply::docs_msg(&mut app, &mut cmds, docs::Msg::library_reload_soon());
    assert!(
        load_in(&step::finish(&mut app, mem::take(&mut cmds))).is_none(),
        "the look waits for the load"
    );
    files_apply::docs_msg(
        &mut app,
        &mut cmds,
        docs::Msg::library_load_failed(first, "no disk".into()),
    );
    assert!(
        load_in(&step::finish(&mut app, mem::take(&mut cmds))).is_some(),
        "the next load goes"
    );
}

#[test]
fn an_answered_write_keeps_no_load() {
    // WRITE-31 (S75-9): a write that ended has its load no more: a later write of the same text,
    // asked while a load waits, asks for a load at its end.
    let mut app = tests::app();
    let mut cmds = app::Commands::default();
    let path = PathBuf::from("/r/docs/notes/2026-11-20-a.md");
    files::write_doc(&mut app, &mut cmds, path.clone(), "# A\n".into());
    note_written(&mut app, &mut cmds, path.clone(), Ok("# A\n".into()));
    files::reload(&mut app, &mut cmds);
    files::write_doc(&mut app, &mut cmds, path.clone(), "# A\n".into());
    let asked = step::finish(&mut app, mem::take(&mut cmds));
    assert!(load_in(&asked).is_some(), "a load waits");
    note_written(&mut app, &mut cmds, path, Ok("# A\n".into()));
    let after = step::finish(&mut app, mem::take(&mut cmds));
    assert!(
        load_in(&after).is_some(),
        "the load can have read the file before the write: {after:?}"
    );
}

#[test]
fn a_failure_leaves_no_write_that_hides_a_load() {
    // WRITE-31 (S75-12, the probe of the critic): writes of A, X and Y; the end of A; a failure,
    // which answers X and Y; a load L; Y written again while L waits: its end asks for a load.
    let mut app = tests::app();
    let mut cmds = app::Commands::default();
    let path = PathBuf::from("/r/docs/notes/2026-11-20-a.md");
    for text in ["A\n", "X\n", "Y\n"] {
        files::write_doc(&mut app, &mut cmds, path.clone(), text.into());
    }
    note_written(&mut app, &mut cmds, path.clone(), Ok("A\n".into()));
    note_written(&mut app, &mut cmds, path.clone(), Err("no room".into()));
    files::reload(&mut app, &mut cmds);
    files::write_doc(&mut app, &mut cmds, path.clone(), "Y\n".into());
    assert!(
        load_in(&step::finish(&mut app, mem::take(&mut cmds))).is_some(),
        "L waits"
    );
    note_written(&mut app, &mut cmds, path, Ok("Y\n".into()));
    let after = step::finish(&mut app, mem::take(&mut cmds));
    assert!(
        load_in(&after).is_some(),
        "L can have read the file before the write: {after:?}"
    );
}

#[test]
fn a_write_that_moved_keeps_its_load() {
    // WRITE-31 (S75-12, X18): a new note got another file name: the write that waits goes with
    // it, and its end asks for the load that waited when it was asked.
    let mut app = tests::app();
    let mut cmds = app::Commands::default();
    let (asked, at) = (
        PathBuf::from("/r/docs/notes/2026-11-20-a.md"),
        PathBuf::from("/r/docs/notes/2026-11-20-a-1.md"),
    );
    files::reload(&mut app, &mut cmds);
    files::write_doc(&mut app, &mut cmds, asked.clone(), "A\n".into());
    files_apply::note_placed(&mut app, &mut cmds, &asked, &at);
    assert!(
        load_in(&step::finish(&mut app, mem::take(&mut cmds))).is_some(),
        "a load waits"
    );
    note_written(&mut app, &mut cmds, at, Ok("A\n".into()));
    let after = step::finish(&mut app, mem::take(&mut cmds));
    assert!(
        load_in(&after).is_some(),
        "the moved write asks for the load: {after:?}"
    );
}

#[test]
fn the_write_of_a_merge_keeps_its_load() {
    // WRITE-31, WRITE-12 (S75-12, X26): a change from outside merges into the write that waits;
    // the write of the merge, asked while a load waits, asks for that load at its end.
    let mut app = tests::app();
    let mut cmds = app::Commands::default();
    let path = PathBuf::from("/r/docs/notes/2026-11-20-a.md");
    files::write_doc(&mut app, &mut cmds, path.clone(), "a\nb\nc\n".into());
    note_written(&mut app, &mut cmds, path.clone(), Ok("a\nb\nc\n".into()));
    files::write_doc(&mut app, &mut cmds, path.clone(), "a mine\nb\nc\n".into());
    files::reload(&mut app, &mut cmds);
    assert!(
        load_in(&step::finish(&mut app, mem::take(&mut cmds))).is_some(),
        "a load waits"
    );
    told(
        &mut app,
        &mut cmds,
        writes_io::News::Outside {
            path: path.clone(),
            disk: "a\nb\nc theirs\n".into(),
        },
    );
    let merged = step::finish(&mut app, mem::take(&mut cmds));
    assert!(merged.iter().any(|c| matches!(c, Cmd::Docs(docs::Cmd::Writes(writes_io::Cmd::Write { body, .. })) if body == "a mine\nb\nc theirs\n")), "{merged:?}");
    note_written(
        &mut app,
        &mut cmds,
        path,
        Ok("a mine\nb\nc theirs\n".into()),
    );
    let after = step::finish(&mut app, mem::take(&mut cmds));
    assert!(load_in(&after).is_some(), "{after:?}");
}

#[test]
fn the_last_write_of_a_text_keeps_its_load() {
    // WRITE-31, WRITE-2 (S75-12): writes of Y, Z, then Y again while a load waits; the runtime does
    // only the last one: its end asks for the load, also with an earlier write of the same text.
    let mut app = tests::app();
    let mut cmds = app::Commands::default();
    let path = PathBuf::from("/r/docs/notes/2026-11-20-a.md");
    files::write_doc(&mut app, &mut cmds, path.clone(), "Y\n".into());
    files::write_doc(&mut app, &mut cmds, path.clone(), "Z\n".into());
    files::reload(&mut app, &mut cmds);
    files::write_doc(&mut app, &mut cmds, path.clone(), "Y\n".into());
    assert!(
        load_in(&step::finish(&mut app, mem::take(&mut cmds))).is_some(),
        "a load waits"
    );
    note_written(&mut app, &mut cmds, path, Ok("Y\n".into()));
    let after = step::finish(&mut app, mem::take(&mut cmds));
    assert!(load_in(&after).is_some(), "{after:?}");
}

#[test]
fn a_move_that_the_core_asks_for_takes_its_failed_write() {
    // WRITE-7, FILES-13, FLOAT-20 (S76-26): the title goes into the note, the note moves to its
    // name by the title, and the write of the title fails: when the move is done, the text that
    // waits goes with the file, so the quit writes the renamed note, not the old name.
    let mut app = tests::app();
    let mut cmds = app::Commands::default();
    let (old, new) = (
        PathBuf::from("/r/docs/notes/2026-11-20-a.md"),
        PathBuf::from("/r/docs/notes/2026-11-20-title.md"),
    );
    files::reload(&mut app, &mut cmds);
    let ticket = load_in(&step::finish(&mut app, mem::take(&mut cmds))).expect("a load");
    files::notes_loaded(
        &mut app,
        &mut cmds,
        ticket,
        vec![Note::of(&old, "# A\n".to_string(), app_time())],
        &[],
        Vec::new(),
    );
    files::change_doc(&mut app, &mut cmds, old.clone(), "# Title\n".to_string());
    super::move_file(&mut app, &mut cmds, &old, &new);
    drop(step::finish(&mut app, mem::take(&mut cmds)));
    let at = times::now();
    let answers = [
        Msg::docs(writes_io::News::Written {
            path: old.clone(),
            result: Err("2026-11-20-a.md: no room".into()),
        }),
        Msg::docs(writes_io::News::Ended {
            path: old.clone(),
            done: 1,
        }),
        Msg::FileDone {
            op: FileOp::Move {
                old: old.clone(),
                target: new.clone(),
                done: None,
            },
            result: Ok(None),
        },
    ];
    answers
        .into_iter()
        .for_each(|msg| drop(step::update(&mut app, msg, at)));
    assert_eq!(
        again_at_quit(&mut app),
        [(new, "# Title\n".to_string())],
        "the text that waits is under the new name"
    );
}

#[test]
fn a_save_while_a_move_waits_has_the_base_of_the_moved_note() {
    // WRITE-10, WRITE-18, FLOAT-20 (S76-27): the core asked for the move of a note, and the
    // editor saves before the answer, with no write out: the save has the text of the note as
    // its base, which the library holds under the new name, so it lands once in the moved file;
    // the library does not list the old name again.
    let mut app = tests::app();
    let mut cmds = app::Commands::default();
    let (old, new) = (
        PathBuf::from("/r/docs/notes/2026-11-20-a.md"),
        PathBuf::from("/r/docs/notes/2026-11-20-title.md"),
    );
    files::reload(&mut app, &mut cmds);
    let ticket = load_in(&step::finish(&mut app, mem::take(&mut cmds))).expect("a load");
    files::notes_loaded(
        &mut app,
        &mut cmds,
        ticket,
        vec![Note::of(&old, "# A\n".to_string(), app_time())],
        &[],
        Vec::new(),
    );
    super::move_file(&mut app, &mut cmds, &old, &new);
    drop(step::finish(&mut app, mem::take(&mut cmds)));
    files::write_doc(&mut app, &mut cmds, old.clone(), "# A mine\n".to_string());
    let commands = step::finish(&mut app, mem::take(&mut cmds));
    let base = commands
        .iter()
        .find_map(|command| {
            if let Cmd::Docs(docs::Cmd::Writes(writes_io::Cmd::Write { base, .. })) = command {
                Some(base.clone())
            } else {
                None
            }
        })
        .expect("the save");
    assert_eq!(
        base,
        Some(BaseHash::of("# A\n")),
        "the base is the note that moved"
    );
    assert_eq!(
        listed(&mut app),
        [new],
        "the library has the note under its new name only"
    );
}

#[test]
fn a_save_after_a_refused_move_has_the_base_of_the_note() {
    // WRITE-10 (S76-27): a move that the core asked for is refused, and the model goes back to
    // the old name: a save then takes its base under that name again.
    let mut app = tests::app();
    let mut cmds = app::Commands::default();
    let (old, new) = (
        PathBuf::from("/r/docs/notes/2026-11-20-a.md"),
        PathBuf::from("/r/docs/notes/2026-11-20-title.md"),
    );
    files::reload(&mut app, &mut cmds);
    let ticket = load_in(&step::finish(&mut app, mem::take(&mut cmds))).expect("a load");
    files::notes_loaded(
        &mut app,
        &mut cmds,
        ticket,
        vec![Note::of(&old, "# A\n".to_string(), app_time())],
        &[],
        Vec::new(),
    );
    super::move_file(&mut app, &mut cmds, &old, &new);
    drop(step::finish(&mut app, mem::take(&mut cmds)));
    let refused = Msg::FileDone {
        op: FileOp::Move {
            old: old.clone(),
            target: new.clone(),
            done: None,
        },
        result: Err(Refusal::Exists),
    };
    drop(step::update(&mut app, refused, times::now()));
    assert!(
        !app.docs.moves_from(&old) && !app.docs.moves_from(&new),
        "no move waits: both names are free again (S76-30)"
    );
    files::write_doc(&mut app, &mut cmds, old.clone(), "# A mine\n".to_string());
    let commands = step::finish(&mut app, mem::take(&mut cmds));
    let base = commands
        .iter()
        .find_map(|command| {
            if let Cmd::Docs(docs::Cmd::Writes(writes_io::Cmd::Write { base, .. })) = command {
                Some(base.clone())
            } else {
                None
            }
        })
        .expect("the save");
    assert_eq!(base, Some(BaseHash::of("# A\n")));
}

#[test]
fn the_editor_follows_a_move_that_the_core_asks_for() {
    // FLOAT-20, FILES-13 (S76-29): an editor of the note holds the old name while the move waits,
    // and the new name when it is done, so its next save does not make the old file again.
    let mut app = tests::app();
    let mut cmds = app::Commands::default();
    let (old, new) = (
        PathBuf::from("/r/docs/notes/2026-11-20-a.md"),
        PathBuf::from("/r/docs/notes/2026-11-20-title.md"),
    );
    files::reload(&mut app, &mut cmds);
    let ticket = load_in(&step::finish(&mut app, mem::take(&mut cmds))).expect("a load");
    files::notes_loaded(
        &mut app,
        &mut cmds,
        ticket,
        vec![Note::of(&old, "# A\n".to_string(), app_time())],
        &[],
        Vec::new(),
    );
    files::open_file(&mut app, &mut cmds, old.clone());
    files::start_write(&mut app, &mut cmds, false);
    super::move_file(&mut app, &mut cmds, &old, &new);
    drop(step::finish(&mut app, mem::take(&mut cmds)));
    assert_eq!(
        app.docs.edit_path(),
        Some(&old),
        "the editor holds the old name while the move waits"
    );
    let done = Msg::FileDone {
        op: FileOp::Move {
            old: old.clone(),
            target: new.clone(),
            done: None,
        },
        result: Ok(None),
    };
    drop(step::update(&mut app, done, times::now()));
    assert_eq!(
        app.docs.edit_path(),
        Some(&new),
        "the editor holds the new name"
    );
    // The move is over: a new file of the old name has no base from the moved note (S76-27).
    files::write_doc(&mut app, &mut cmds, old, "# New\n".to_string());
    let commands = step::finish(&mut app, mem::take(&mut cmds));
    let base = commands
        .iter()
        .find_map(|command| {
            if let Cmd::Docs(docs::Cmd::Writes(writes_io::Cmd::Write { base, .. })) = command {
                Some(base.clone())
            } else {
                None
            }
        })
        .expect("the write");
    assert_eq!(base, None);
}

/// An app whose library has the note `old` with "# A\n", after a load.
fn one_note(old: &Path) -> (App, app::Commands) {
    let mut app = tests::app();
    let mut cmds = app::Commands::default();
    files::reload(&mut app, &mut cmds);
    let ticket = load_in(&step::finish(&mut app, mem::take(&mut cmds))).expect("a load");
    files::notes_loaded(
        &mut app,
        &mut cmds,
        ticket,
        vec![Note::of(old, "# A\n".to_string(), app_time())],
        &[],
        Vec::new(),
    );
    (app, cmds)
}

/// The base of the save of `body` to `path` of the moved note.
fn base_of_save(app: &mut App, cmds: &mut app::Commands, path: &Path) -> Option<BaseHash> {
    files::write_doc(app, cmds, path.to_path_buf(), "# A mine\n".to_string());
    let commands = step::finish(app, mem::take(cmds));
    commands
        .iter()
        .find_map(|command| {
            if let Cmd::Docs(docs::Cmd::Writes(writes_io::Cmd::Write { base, .. })) = command {
                Some(base.clone())
            } else {
                None
            }
        })
        .expect("the save")
}

#[test]
fn a_second_move_while_the_first_waits_keeps_the_base() {
    // WRITE-10, FLOAT-20 (S76-27, B4B-172): the note moves twice before the runtime answers the
    // first move: a save of the note waits under the last name for the held move, and goes at its
    // answer with its base under the last name.
    let (a, b, c) = (
        PathBuf::from("/r/docs/notes/a.md"),
        PathBuf::from("/r/docs/notes/b.md"),
        PathBuf::from("/r/docs/notes/c.md"),
    );
    let (mut app, mut cmds) = one_note(&a);
    super::move_file(&mut app, &mut cmds, &a, &b);
    super::move_file(&mut app, &mut cmds, &b, &c);
    files::write_doc(&mut app, &mut cmds, a.clone(), "# A mine\n".to_string());
    let asked = step::finish(&mut app, mem::take(&mut cmds));
    assert!(
        !asked.iter().any(|command| matches!(
            command,
            Cmd::Docs(docs::Cmd::Writes(writes_io::Cmd::Write { .. }))
        )),
        "the save waits for the held move"
    );
    let done = |old: &PathBuf, target: &PathBuf| Msg::FileDone {
        op: FileOp::Move {
            old: old.clone(),
            target: target.clone(),
            done: None,
        },
        result: Ok(None),
    };
    drop(step::update(&mut app, done(&a, &b), times::now()));
    let went = step::update(&mut app, done(&b, &c), times::now());
    let base = went
        .iter()
        .find_map(|command| {
            if let Cmd::Docs(docs::Cmd::Writes(writes_io::Cmd::Write { path, base, .. })) = command
            {
                Some((path.clone(), base.clone()))
            } else {
                None
            }
        })
        .expect("the save");
    assert_eq!(base, (c, Some(BaseHash::of("# A\n"))));
}

#[test]
fn two_refused_moves_leave_no_move_waiting() {
    // WRITE-10, NOTE-35 (S76-33, S76-34): the note moves twice before an answer, and the runtime
    // refuses the first move; it takes both moves back: no move waits, the names are free, and a
    // save of the note takes its base under its name.
    let (a, b, c) = (
        PathBuf::from("/r/docs/notes/a.md"),
        PathBuf::from("/r/docs/notes/b.md"),
        PathBuf::from("/r/docs/notes/c.md"),
    );
    let (mut app, mut cmds) = one_note(&a);
    super::move_file(&mut app, &mut cmds, &a, &b);
    super::move_file(&mut app, &mut cmds, &b, &c);
    drop(step::finish(&mut app, mem::take(&mut cmds)));
    // The second move waits for the first, so the refusal of the first takes both back.
    let refused = Msg::FileDone {
        op: FileOp::Move {
            old: a.clone(),
            target: b.clone(),
            done: None,
        },
        result: Err(Refusal::Failed("no room".into())),
    };
    drop(step::update(&mut app, refused, times::now()));
    assert!(
        [&a, &b, &c].iter().all(|path| !app.docs.moves_from(path)),
        "no move waits"
    );
    // The next load has the note under its name, where the file stayed.
    files::reload(&mut app, &mut cmds);
    let ticket = load_in(&step::finish(&mut app, mem::take(&mut cmds))).expect("a load");
    files::notes_loaded(
        &mut app,
        &mut cmds,
        ticket,
        vec![Note::of(&a, "# A\n".to_string(), app_time())],
        &[],
        Vec::new(),
    );
    assert_eq!(
        base_of_save(&mut app, &mut cmds, &a),
        Some(BaseHash::of("# A\n")),
        "the save has its base"
    );
}

#[test]
fn a_new_note_does_not_take_the_name_of_a_waiting_move() {
    // NOTE-35 (S76-30): while the move of a note waits for its answer, its old name is taken: a
    // new note with the same title gets the next name.
    let mut app = tests::app();
    let mut cmds = app::Commands::default();
    let dir = app.docs.library_view().notes_dir.to_path_buf();
    let old = version::new_note_path(&app, "Plan");
    files::reload(&mut app, &mut cmds);
    let ticket = load_in(&step::finish(&mut app, mem::take(&mut cmds))).expect("a load");
    files::notes_loaded(
        &mut app,
        &mut cmds,
        ticket,
        vec![Note::of(&old, "# Plan\n".to_string(), app_time())],
        &[],
        Vec::new(),
    );
    super::move_file(&mut app, &mut cmds, &old, &dir.join("moved.md"));
    let new = version::new_note_path(&app, "Plan");
    assert_ne!(new, old, "the old name waits for the answer of the move");
}

/// The moves of files among `commands`: old name and target.
fn moves_in(commands: &[Cmd]) -> Vec<(PathBuf, PathBuf)> {
    commands
        .iter()
        .filter_map(|command| {
            if let Cmd::File(FileOp::Move { old, target, .. }) = command {
                Some((old.clone(), target.clone()))
            } else {
                None
            }
        })
        .collect()
}

#[test]
fn a_second_move_waits_for_the_answer_of_the_first() {
    // FILES-13, NOTE-35 (S76-34, S76-35): the core asks a second move of a note while the first
    // waits: the second goes to the runtime only when the first is done, and when the first is
    // refused, both are taken back, the last first, so the keys of the note are under its name.
    let (a, b, c) = (
        PathBuf::from("/r/docs/notes/a.md"),
        PathBuf::from("/r/docs/notes/b.md"),
        PathBuf::from("/r/docs/notes/c.md"),
    );
    let (mut app, mut cmds) = one_note(&a);
    app.state.recent = vec![state::Opened {
        path: info::rel(&app, &a),
        at: app_time(),
    }];
    super::move_file(&mut app, &mut cmds, &a, &b);
    super::move_file(&mut app, &mut cmds, &b, &c);
    assert_eq!(
        moves_in(&step::finish(&mut app, mem::take(&mut cmds))),
        [(a.clone(), b.clone())],
        "the second move waits"
    );
    let refused = Msg::FileDone {
        op: FileOp::Move {
            old: a.clone(),
            target: b.clone(),
            done: None,
        },
        result: Err(Refusal::Exists),
    };
    let after = step::update(&mut app, refused, times::now());
    assert!(
        moves_in(&after).is_empty(),
        "the second move never goes: {after:?}"
    );
    assert_eq!(
        app.state
            .recent
            .iter()
            .map(|opened| opened.path.clone())
            .collect::<Vec<_>>(),
        [info::rel(&app, &a)],
        "the keys of the note are under its name"
    );
    assert!([&a, &b, &c].iter().all(|path| !app.docs.moves_from(path)));
}

#[test]
fn a_second_move_goes_when_the_first_is_done() {
    // FILES-13 (S76-35): the answer of the first move sends the second, from the name that the
    // first gave the file.
    let (a, b, c) = (
        PathBuf::from("/r/docs/notes/a.md"),
        PathBuf::from("/r/docs/notes/b.md"),
        PathBuf::from("/r/docs/notes/c.md"),
    );
    let (mut app, mut cmds) = one_note(&a);
    super::move_file(&mut app, &mut cmds, &a, &b);
    super::move_file(&mut app, &mut cmds, &b, &c);
    drop(step::finish(&mut app, mem::take(&mut cmds)));
    let done = Msg::FileDone {
        op: FileOp::Move {
            old: a.clone(),
            target: b.clone(),
            done: None,
        },
        result: Ok(None),
    };
    let after = step::update(&mut app, done, times::now());
    assert_eq!(moves_in(&after), [(b.clone(), c.clone())]);
    assert!(app.docs.moves_from(&b) && !app.docs.moves_from(&a));
}

#[test]
fn a_delete_of_a_note_whose_move_waits_waits_for_it() {
    // FILES-13 (S76-36): the note moves twice, the second move held behind the first, and the tree
    // asks to delete the note at its last name before the answers: the file is not there yet, so
    // the delete does not go, and the screen says why; once the moves are done, it goes.
    let (a, b, c) = (
        PathBuf::from("/r/docs/notes/a.md"),
        PathBuf::from("/r/docs/notes/b.md"),
        PathBuf::from("/r/docs/notes/c.md"),
    );
    let (mut app, mut cmds) = one_note(&a);
    super::move_file(&mut app, &mut cmds, &a, &b);
    super::move_file(&mut app, &mut cmds, &b, &c);
    drop(step::finish(&mut app, mem::take(&mut cmds)));
    let deleted = |app: &mut App| {
        let mut cmds = app::Commands::default();
        library_said::library_said(
            app,
            &mut cmds,
            LibraryOut::File(FileOp::Delete {
                path: c.clone(),
                trash: None,
            }),
        );
        step::finish(app, cmds)
            .iter()
            .any(|cmd| matches!(cmd, Cmd::File(FileOp::Delete { .. })))
    };
    assert!(!deleted(&mut app), "the delete waits for the move");
    assert!(
        app.status
            .view()
            .said
            .is_some_and(|text| text.contains("waits")),
        "the screen says why"
    );
    for (old, target) in [(&a, &b), (&b, &c)] {
        let done = Msg::FileDone {
            op: FileOp::Move {
                old: old.clone(),
                target: target.clone(),
                done: None,
            },
            result: Ok(None),
        };
        drop(step::update(&mut app, done, times::now()));
    }
    assert!(deleted(&mut app), "the delete goes once the moves are done");
}

/// The note of `a` moves to `b` and then, held behind that move, to `c`; no answer came yet.
fn moving_twice(a: &Path, b: &Path, c: &Path) -> App {
    let (mut app, mut cmds) = one_note(a);
    super::move_file(&mut app, &mut cmds, a, b);
    super::move_file(&mut app, &mut cmds, b, c);
    drop(step::finish(&mut app, mem::take(&mut cmds)));
    app
}

/// The tree asks for `op`: whether it goes to the runtime.
fn goes(app: &mut App, op: FileOp) -> bool {
    let mut cmds = app::Commands::default();
    library_said::library_said(app, &mut cmds, LibraryOut::File(op));
    step::finish(app, cmds)
        .iter()
        .any(|cmd| matches!(cmd, Cmd::File(_)))
}

#[test]
fn a_rename_onto_the_name_of_a_waiting_move_waits_for_it() {
    // FILES-13 (S76-37): while the move to c.md is held, another file renamed to c.md, or a new
    // file there, would take the name first; the held move would then be refused, and its take-back
    // would give the keys of that file to the note. They do not go, and the screen says why.
    let (a, b, c) = (
        PathBuf::from("/r/docs/notes/a.md"),
        PathBuf::from("/r/docs/notes/b.md"),
        PathBuf::from("/r/docs/notes/c.md"),
    );
    let mut app = moving_twice(&a, &b, &c);
    let x = PathBuf::from("/r/docs/notes/x.md");
    assert!(
        !goes(
            &mut app,
            FileOp::Move {
                old: x.clone(),
                target: c.clone(),
                done: Some("renamed")
            }
        ),
        "the rename waits for the move"
    );
    assert!(
        app.status
            .view()
            .said
            .is_some_and(|text| text.contains("waits")),
        "the screen says why"
    );
    assert!(
        !goes(
            &mut app,
            FileOp::Make {
                path: c.clone(),
                title: None,
                template: None
            }
        ),
        "a new file there waits too"
    );
    assert!(
        !goes(
            &mut app,
            FileOp::Move {
                old: x.clone(),
                target: b.clone(),
                done: Some("renamed")
            }
        ),
        "the name of the first move waits too"
    );
    assert!(
        goes(
            &mut app,
            FileOp::Move {
                old: x,
                target: PathBuf::from("/r/docs/notes/y.md"),
                done: Some("renamed")
            }
        ),
        "another name goes"
    );
}

#[test]
fn a_rename_of_a_note_whose_move_waits_waits_for_it() {
    // FILES-13 (S76-39): the tree renames the note at its last name while its moves wait: the file
    // is not there yet, so the rename does not go.
    let (a, b, c) = (
        PathBuf::from("/r/docs/notes/a.md"),
        PathBuf::from("/r/docs/notes/b.md"),
        PathBuf::from("/r/docs/notes/c.md"),
    );
    let mut app = moving_twice(&a, &b, &c);
    assert!(
        !goes(
            &mut app,
            FileOp::Move {
                old: c,
                target: PathBuf::from("/r/docs/notes/d.md"),
                done: Some("renamed")
            }
        ),
        "the rename waits for the move"
    );
    assert!(
        app.status
            .view()
            .said
            .is_some_and(|text| text.contains("waits")),
        "the screen says why"
    );
}

#[test]
fn a_folder_operation_on_the_names_of_a_waiting_move_waits_for_it() {
    // FILES-13 (S76-40): a new folder at the target of a held move, or a rename or a delete of the
    // folder that holds the names of the moves, would make the held move fail: they wait too.
    let (a, b, c) = (
        PathBuf::from("/r/docs/notes/a.md"),
        PathBuf::from("/r/docs/notes/b.md"),
        PathBuf::from("/r/docs/notes/c.md"),
    );
    let mut app = moving_twice(&a, &b, &c);
    let notes = PathBuf::from("/r/docs/notes");
    assert!(
        !goes(&mut app, FileOp::MakeFolder { path: c.clone() }),
        "a folder at the target"
    );
    assert!(
        !goes(
            &mut app,
            FileOp::Move {
                old: notes.clone(),
                target: PathBuf::from("/r/docs/n2"),
                done: Some("renamed")
            }
        ),
        "a rename of the folder"
    );
    assert!(
        !goes(
            &mut app,
            FileOp::Delete {
                path: notes,
                trash: None
            }
        ),
        "a delete of the folder"
    );
    assert!(
        app.status
            .view()
            .said
            .is_some_and(|text| text.contains("waits")),
        "the screen says why"
    );
    assert!(
        goes(
            &mut app,
            FileOp::MakeFolder {
                path: PathBuf::from("/r/docs/notes-old")
            }
        ),
        "a folder with a longer name goes"
    );
}

#[test]
fn a_name_inside_the_target_of_a_waiting_move_waits_for_it() {
    // FILES-13 (S76-41): a new folder or file inside the name that a held move goes to, or a move
    // there, would take a path under that name first, and the held move would then fail.
    let (a, b, c) = (
        PathBuf::from("/r/docs/notes/a.md"),
        PathBuf::from("/r/docs/notes/b.md"),
        PathBuf::from("/r/docs/notes/c.md"),
    );
    let mut app = moving_twice(&a, &b, &c);
    assert!(
        !goes(
            &mut app,
            FileOp::MakeFolder {
                path: c.join("sub")
            }
        ),
        "a folder inside the target"
    );
    assert!(
        !goes(
            &mut app,
            FileOp::Make {
                path: c.join("x.md"),
                title: None,
                template: None
            }
        ),
        "a file inside the target"
    );
    let x = PathBuf::from("/r/docs/notes/x.md");
    assert!(
        !goes(
            &mut app,
            FileOp::Move {
                old: x.clone(),
                target: c.join("y.md"),
                done: Some("moved")
            }
        ),
        "a move inside the target"
    );
    assert!(
        app.status
            .view()
            .said
            .is_some_and(|text| text.contains("waits")),
        "the screen says why"
    );
    assert!(
        goes(
            &mut app,
            FileOp::Move {
                old: x,
                target: PathBuf::from("/r/docs/notes/c.md.old"),
                done: Some("renamed")
            }
        ),
        "a name beside it goes"
    );
}

#[test]
fn a_title_move_asked_before_the_answer_of_a_folder_rename_follows_the_folder() {
    // FILES-13, FLOAT-20 (B4B-190): the tree asks the rename of the folder `f` to `g`, and before
    // its answer the title moves the open note `f/a.md` to `f/b.md`. At the answer of the folder,
    // the editor and the library have the note in `g`; at the answer of the title move, which the
    // runtime did as `g/a.md` to `g/b.md`, the editor holds `g/b.md`, and the runtime forgets the
    // step from `g/a.md`.
    let at = |name: &str| PathBuf::from("/r/docs/notes").join(name);
    let (mut app, mut cmds) = one_note(&at("f/a.md"));
    files::open_file(&mut app, &mut cmds, at("f/a.md"));
    files::start_write(&mut app, &mut cmds, false);
    super::move_file(&mut app, &mut cmds, &at("f/a.md"), &at("f/b.md"));
    drop(step::finish(&mut app, mem::take(&mut cmds)));
    let done = |old: &str, target: &str, done| Msg::FileDone {
        op: FileOp::Move {
            old: at(old),
            target: at(target),
            done,
        },
        result: Ok(None),
    };
    drop(step::update(
        &mut app,
        done("f", "g", Some("renamed")),
        times::now(),
    ));
    assert_eq!(
        app.docs.edit_path(),
        Some(&at("g/a.md")),
        "the editor follows the folder"
    );
    assert_eq!(
        listed(&mut app),
        [at("g/b.md")],
        "the library has the note in the new folder"
    );
    let said = step::update(&mut app, done("f/a.md", "f/b.md", None), times::now());
    assert_eq!(
        app.docs.edit_path(),
        Some(&at("g/b.md")),
        "the editor follows the title move"
    );
    assert!(
        said.iter()
            .any(|cmd| matches!(cmd, Cmd::Safe(SafeCmd::NoteFollowed { asked }) if *asked == at("g/a.md"))),
        "{said:?}"
    );
    assert!(!app.docs.moves_wait(), "the title move ended");
}

#[test]
fn the_open_document_follows_a_renamed_folder() {
    // FILES-13, TABS-14 (B4B-243): the open note `f/a.md` in write mode, and the answer of the
    // rename of its folder `f` to `g` from the tree: the library, not only the editor, has the
    // document as `g/a.md`.
    let at = |name: &str| PathBuf::from("/r/docs/notes").join(name);
    let (mut app, mut cmds) = one_note(&at("f/a.md"));
    files::open_file(&mut app, &mut cmds, at("f/a.md"));
    files::start_write(&mut app, &mut cmds, false);
    drop(step::finish(&mut app, mem::take(&mut cmds)));
    assert_eq!(app.docs.library_view().current, Some(&at("f/a.md")));
    let done = Msg::FileDone {
        op: FileOp::Move {
            old: at("f"),
            target: at("g"),
            done: Some("renamed"),
        },
        result: Ok(None),
    };
    drop(step::update(&mut app, done, times::now()));
    assert_eq!(
        app.docs.edit_path(),
        Some(&at("g/a.md")),
        "the editor follows the folder"
    );
    assert_eq!(
        app.docs.library_view().current,
        Some(&at("g/a.md")),
        "the library follows the folder"
    );
}

#[test]
fn a_rename_of_a_folder_that_holds_a_waiting_tree_move_waits() {
    // FILES-13, S76-36 (B4B-222, B4B-244): while the rename of `p/f` to `p/g` from the tree waits,
    // a rename of the folder `p` that holds it waits too, and the screen says why; after the
    // answer it goes.
    let at = |name: &str| PathBuf::from("/r/docs/notes").join(name);
    let (mut app, _) = one_note(&at("p/f/a.md"));
    let rename = |old: &str, target: &str| FileOp::Move {
        old: at(old),
        target: at(target),
        done: Some("renamed"),
    };
    assert!(
        goes(&mut app, rename("p/f", "p/g")),
        "the first rename goes"
    );
    assert!(
        !goes(&mut app, rename("p", "q")),
        "the rename of the folder that holds it waits"
    );
    assert!(
        app.status
            .view()
            .said
            .is_some_and(|text| text.contains("waits")),
        "the screen says why"
    );
    let done = Msg::FileDone {
        op: rename("p/f", "p/g"),
        result: Ok(None),
    };
    drop(step::update(&mut app, done, times::now()));
    assert!(goes(&mut app, rename("p", "q")), "after the answer it goes");
}

#[test]
fn a_question_whose_operation_waits_stays_open_with_its_name() {
    // FILES-16, S76-36 (B4B-245): while the rename of `f` to `g` from the tree waits, the question
    // of a new file with the name `f/n` typed and `enter`: no file command goes, the screen says
    // why, and the question stays open with the typed name.
    use crate::keys::{KeyCode, KeyEvent};
    let at = |name: &str| PathBuf::from("/r/docs/notes").join(name);
    let (mut app, _) = one_note(&at("f/a.md"));
    app.cfg.root = PathBuf::from("/r");
    assert!(
        goes(
            &mut app,
            FileOp::Move {
                old: at("f"),
                target: at("g"),
                done: Some("renamed")
            }
        ),
        "the rename goes"
    );
    let mut cmds = app::Commands::default();
    worktree::new_file(&mut app, &mut cmds, false);
    let typed = "docs/notes/f/n".to_string();
    let text = |app: &App| {
        app.docs
            .library_view()
            .prompt
            .and_then(|p| p.field())
            .map(|f| f.text().to_string())
    };
    let suggested = text(&app).unwrap_or_default();
    for _ in 0..suggested.chars().count() {
        super::key_file_prompt(&mut app, &mut cmds, KeyEvent::from(KeyCode::Backspace));
    }
    typed.chars().for_each(|c| {
        super::key_file_prompt(&mut app, &mut cmds, KeyEvent::from(KeyCode::Char(c)))
    });
    super::key_file_prompt(&mut app, &mut cmds, KeyEvent::from(KeyCode::Enter));
    let said = step::finish(&mut app, cmds);
    assert!(
        !said.iter().any(|cmd| matches!(cmd, Cmd::File(_))),
        "{said:?}"
    );
    assert!(
        app.status
            .view()
            .said
            .is_some_and(|text| text.contains("waits")),
        "the screen says why"
    );
    assert_eq!(
        text(&app),
        Some(typed.clone()),
        "the question stays with the typed name"
    );
    // B4B-261, B4B-280: the line of the question on the screen shows the typed name, the way out
    // and why it waits, also on 80 columns.
    for width in [160, 80, 60] {
        let last = last_row(&mut app, width);
        assert!(
            last.contains(&typed) && last.contains("waits") && last.contains("esc cancel"),
            "{width}: {last}"
        );
    }
    // B4B-285: a key that changes nothing in the question ends the words.
    let mut cmds = app::Commands::default();
    let before = app.docs.library_view().prompt.cloned();
    super::key_file_prompt(&mut app, &mut cmds, KeyEvent::from(KeyCode::Up));
    assert_eq!(
        app.docs.library_view().prompt,
        before.as_ref(),
        "the key changes nothing in the question"
    );
    let last = last_row(&mut app, 160);
    assert!(
        last.contains(&typed) && !last.contains("waits") && last.contains("ok"),
        "{last}"
    );
}

/// The question of a new file `docs/notes/f/n`, with `enter`, while the rename of `f` to `g` from
/// the tree waits: the model, and the rename.
fn a_new_file_that_waits_for_a_rename() -> (App, FileOp) {
    use crate::keys::{KeyCode, KeyEvent};
    let at = |name: &str| PathBuf::from("/r/docs/notes").join(name);
    let (mut app, _) = one_note(&at("f/a.md"));
    app.cfg.root = PathBuf::from("/r");
    let rename = FileOp::Move {
        old: at("f"),
        target: at("g"),
        done: Some("renamed"),
    };
    assert!(goes(&mut app, rename.clone()), "the rename goes");
    let mut cmds = app::Commands::default();
    worktree::new_file(&mut app, &mut cmds, false);
    let suggested = app
        .docs
        .library_view()
        .prompt
        .and_then(|p| p.field())
        .map(|f| f.text().chars().count())
        .unwrap_or_default();
    (0..suggested).for_each(|_| {
        super::key_file_prompt(&mut app, &mut cmds, KeyEvent::from(KeyCode::Backspace))
    });
    "docs/notes/f/n".chars().for_each(|c| {
        super::key_file_prompt(&mut app, &mut cmds, KeyEvent::from(KeyCode::Char(c)))
    });
    super::key_file_prompt(&mut app, &mut cmds, KeyEvent::from(KeyCode::Enter));
    drop(step::finish(&mut app, cmds));
    assert!(
        last_row(&mut app, 160).contains("waits"),
        "the question waits"
    );
    (app, rename)
}

#[test]
fn a_question_that_waits_follows_the_rename_that_it_waits_for() {
    // FILES-16, FILES-13 (B4B-281): the question of a new file `f/n` waits for the rename of `f` to
    // `g`; at the answer of the rename the words end, the typed name follows the folder, and
    // `enter` makes the file in `g`.
    use crate::keys::{KeyCode, KeyEvent};
    let at = |name: &str| PathBuf::from("/r/docs/notes").join(name);
    let (mut app, rename) = a_new_file_that_waits_for_a_rename();
    drop(step::update(
        &mut app,
        Msg::FileDone {
            op: rename,
            result: Ok(None),
        },
        times::now(),
    ));
    let text = app
        .docs
        .library_view()
        .prompt
        .and_then(|p| p.field())
        .map(|f| f.text().to_string());
    assert_eq!(
        text.as_deref(),
        Some("docs/notes/g/n"),
        "the typed name follows the folder"
    );
    let last = last_row(&mut app, 160);
    assert!(!last.contains("waits"), "{last}");
    let mut cmds = app::Commands::default();
    super::key_file_prompt(&mut app, &mut cmds, KeyEvent::from(KeyCode::Enter));
    let said = step::finish(&mut app, cmds);
    assert!(
        said.iter().any(
            |cmd| matches!(cmd, Cmd::File(FileOp::Make { path, .. }) if *path == at("g/n.md"))
        ),
        "{said:?}"
    );
}

#[test]
fn a_question_that_waits_says_nothing_of_a_refused_rename() {
    // FILES-16, S76-36 (B4B-281): the rename that the question waits for is refused: the wait ends,
    // and the line of the question no longer says that it waits; the typed name stays.
    let (mut app, rename) = a_new_file_that_waits_for_a_rename();
    let refused = Msg::FileDone {
        op: rename,
        result: Err(app::Refusal::Failed("busy".into())),
    };
    drop(step::update(&mut app, refused, times::now()));
    let text = app
        .docs
        .library_view()
        .prompt
        .and_then(|p| p.field())
        .map(|f| f.text().to_string());
    assert_eq!(
        text.as_deref(),
        Some("docs/notes/f/n"),
        "the typed name stays"
    );
    let last = last_row(&mut app, 160);
    assert!(!last.contains("waits"), "{last}");
}

/// The last row of the screen of `app`, drawn `width` columns wide and 30 rows high.
fn last_row(app: &mut App, width: u16) -> String {
    let at = times::now();
    step::update(app, Msg::Resize { width, height: 30 }, at);
    let mut terminal = test_terminal(width, 30);
    terminal
        .draw(|f| {
            drop(ui::draw(
                f,
                app,
                at,
                read_place::Pass::Screen,
                Decor::none(),
            ))
        })
        .expect("a draw");
    let buffer = terminal.backend().buffer().clone();
    (0..width)
        .map(|x| buffer[(x, 29)].symbol().to_string())
        .collect()
}

#[test]
fn an_open_under_a_renamed_folder_goes_on_under_the_new_name() {
    // DOC-12, FILES-13 (B4B-262): `f/a.md` shows, the user opens `f/b.md`, and the answer of the
    // rename of `f` to `g` from the tree comes before the answer of the open: the open goes on as
    // `g/b.md`, and its read goes to the runtime.
    let at = |name: &str| PathBuf::from("/r/docs/notes").join(name);
    let (mut app, mut cmds) = one_note(&at("f/a.md"));
    files::open_file(&mut app, &mut cmds, at("f/a.md"));
    drop(step::finish(&mut app, mem::take(&mut cmds)));
    for (old, target, now) in [("f", "g", "g/b.md"), ("g/b.md", "g/c.md", "g/c.md")] {
        let said = open_then_move(&mut app, (&at("f/b.md"), &at(old), &at(target)));
        assert_eq!(
            app.docs.library_view().opening,
            Some(&at(now)),
            "the open follows the move of {old}"
        );
        assert!(said.iter().any(|cmd| matches!(cmd, Cmd::Docs(docs::Cmd::Library(library_io::Cmd::OpenDocument { path, .. })) if *path == at(now))), "{said:?}");
        // B4B-283, B4B-285: the open keeps its place, its write mode and its start.
        assert_eq!(
            app.docs.library_view().place,
            Some(&core_shared::Place::Line(7)),
            "the place of the open"
        );
        assert!(
            app.docs.writes_when_open(),
            "write mode starts when it shows"
        );
        assert_eq!(
            app.docs.library_view().loading.map(|(_, since)| since),
            Some(app_start()),
            "the open started when the user asked"
        );
    }
}

/// The start of the opens of `open_then_move`.
fn app_start() -> Instant {
    static START: OnceLock<Instant> = OnceLock::new();
    *START.get_or_init(|| testing::now() - Duration::from_secs(60))
}

/// The user opens `open` at line 7, in write mode, from `app_start`, unless it opens already;
/// then the tree moves `old` to `target`, and the answer comes first: the commands of the answer.
fn open_then_move(app: &mut App, (open, old, target): (&Path, &Path, &Path)) -> Vec<Cmd> {
    let mut cmds = app::Commands::default();
    if app.docs.library_view().opening.is_none() {
        let open = docs::Msg::library_open(open.to_path_buf());
        let at = core_shared::At {
            instant: app_start(),
            ..app.now
        };
        tests::docs_in(app)
            .update(open, at)
            .into_iter()
            .for_each(|out| super::docs_said(app, &mut cmds, out));
        super::docs_msg(
            app,
            &mut cmds,
            docs::Msg::library_when_open(core_shared::Place::Line(7)),
        );
        super::docs_msg(app, &mut cmds, docs::Msg::library_write_when_open());
        drop(step::finish(app, cmds));
    }
    assert!(app.docs.library_view().opening.is_some(), "the open waits");
    let done = Msg::FileDone {
        op: FileOp::Move {
            old: old.to_path_buf(),
            target: target.to_path_buf(),
            done: Some("renamed"),
        },
        result: Ok(None),
    };
    step::update(app, done, times::now())
}

#[test]
fn a_late_refusal_of_an_earlier_open_says_nothing() {
    // DOC-12, TICKET-1, FAIL-1 (B4B-284): the open of `f/b.md` goes on under new tickets while the
    // tree renames `f` to `g` and back; the refusal of its first ticket then comes: the open still
    // waits, and the screen says nothing of it.
    let at = |name: &str| PathBuf::from("/r/docs/notes").join(name);
    let (mut app, mut cmds) = one_note(&at("f/a.md"));
    files::open_file(&mut app, &mut cmds, at("f/a.md"));
    drop(step::finish(&mut app, mem::take(&mut cmds)));
    files::open_file(&mut app, &mut cmds, at("f/b.md"));
    let first = step::finish(&mut app, mem::take(&mut cmds))
        .iter()
        .find_map(|cmd| {
            if let Cmd::Docs(docs::Cmd::Library(library_io::Cmd::OpenDocument { ticket, .. })) = cmd
            {
                Some(*ticket)
            } else {
                None
            }
        })
        .expect("the open");
    for (old, target) in [("f", "g"), ("g", "f")] {
        let done = Msg::FileDone {
            op: FileOp::Move {
                old: at(old),
                target: at(target),
                done: Some("renamed"),
            },
            result: Ok(None),
        };
        drop(step::update(&mut app, done, times::now()));
    }
    let mut cmds = app::Commands::default();
    files::library_news(
        &mut app,
        &mut cmds,
        library_io::News::Opened {
            ticket: first,
            path: at("f/b.md"),
            read: None,
            kept: None,
            refused: Some("No such file or directory (os error 2)".to_string()),
        },
    );
    assert_eq!(
        app.docs.library_view().opening,
        Some(&at("f/b.md")),
        "the open of now still waits"
    );
    assert!(
        !app.status
            .view()
            .said
            .is_some_and(|text| text.contains("No such file")),
        "{:?}",
        app.status.view().said
    );
}

#[test]
fn the_note_of_a_spec_task_follows_a_renamed_folder() {
    // SPEC-11, FILES-13 (B4B-243, B4B-262): the note `f/a.md` of a spec task shows as it is; after
    // the rename of `f` to `g` from the tree it shows as it is under its new name.
    let at = |name: &str| PathBuf::from("/r/docs/notes").join(name);
    let (mut app, mut cmds) = one_note(&at("f/a.md"));
    super::docs_msg(
        &mut app,
        &mut cmds,
        docs::Msg::library_keep_as_is(at("f/a.md")),
    );
    let done = Msg::FileDone {
        op: FileOp::Move {
            old: at("f"),
            target: at("g"),
            done: Some("renamed"),
        },
        result: Ok(None),
    };
    drop(step::update(&mut app, done, times::now()));
    assert!(
        app.docs.as_is(&at("g/a.md")),
        "the note shows as it is under its new name"
    );
}

#[test]
fn the_note_of_a_spec_task_that_opens_follows_its_rename() {
    // SPEC-11, DOC-12 (B4B-312): `f/a.md` shows; the open of `f/b.md`, the note of a spec task,
    // waits when the tree renames it to `f/c.md`: the open goes on as `f/c.md`, and the note shows
    // as it is under its new name.
    let at = |name: &str| PathBuf::from("/r/docs/notes").join(name);
    let (mut app, mut cmds) = one_note(&at("f/a.md"));
    files::open_file(&mut app, &mut cmds, at("f/a.md"));
    drop(step::finish(&mut app, mem::take(&mut cmds)));
    super::docs_msg(
        &mut app,
        &mut cmds,
        docs::Msg::library_keep_as_is(at("f/b.md")),
    );
    files::open_file(&mut app, &mut cmds, at("f/b.md"));
    drop(step::finish(&mut app, mem::take(&mut cmds)));
    assert!(
        app.docs.as_is(&at("f/b.md")) && app.docs.library_view().opening == Some(&at("f/b.md"))
    );
    let done = Msg::FileDone {
        op: FileOp::Move {
            old: at("f/b.md"),
            target: at("f/c.md"),
            done: Some("renamed"),
        },
        result: Ok(None),
    };
    drop(step::update(&mut app, done, times::now()));
    assert_eq!(
        app.docs.library_view().opening,
        Some(&at("f/c.md")),
        "the open follows the file"
    );
    assert!(
        app.docs.as_is(&at("f/c.md")),
        "the note shows as it is under its new name"
    );
}

/// The question that the tree act `act` opens, with the field set to `typed` and the cursor
/// `left` chars before its end; then the tree moves `old` to `new`, from the root `/r`.
fn question_then_move(
    act: file_op::TreeAct,
    (typed, left): (Option<&str>, usize),
    (old, new): (&str, &str),
) -> App {
    use crate::keys::{KeyCode, KeyEvent};
    let (mut app, mut cmds) = one_note(&PathBuf::from("/r/docs/notes/f/a.md"));
    app.cfg.root = PathBuf::from("/r");
    let at = String::new();
    let msg = match act {
        file_op::TreeAct::New { folder } => docs::Msg::library_new_file(folder, false, at),
        file_op::TreeAct::File(rel, what) => docs::Msg::library_file_act(rel, what, false, at),
    };
    super::docs_msg(&mut app, &mut cmds, msg);
    if let Some(typed) = typed {
        let now = app
            .docs
            .library_view()
            .prompt
            .and_then(|p| p.field())
            .map(|f| f.text().chars().count())
            .unwrap_or_default();
        (0..now).for_each(|_| {
            super::key_file_prompt(&mut app, &mut cmds, KeyEvent::from(KeyCode::Backspace))
        });
        typed.chars().for_each(|c| {
            super::key_file_prompt(&mut app, &mut cmds, KeyEvent::from(KeyCode::Char(c)))
        });
    }
    (0..left)
        .for_each(|_| super::key_file_prompt(&mut app, &mut cmds, KeyEvent::from(KeyCode::Left)));
    super::docs_msg(
        &mut app,
        &mut cmds,
        docs::Msg::library_prompt_moved(old.into(), new.into()),
    );
    drop(step::finish(&mut app, cmds));
    app
}

/// The text of the field of the question, and its cursor.
fn field_of(app: &App) -> Option<(String, usize)> {
    app.docs
        .library_view()
        .prompt
        .and_then(|p| p.field())
        .map(|f| (f.text().to_string(), f.cursor()))
}

#[test]
fn a_new_name_typed_as_the_moved_path_stays() {
    // FILES-13, FILES-16 (B4B-310): a new folder or file typed as the very path that the tree
    // moves names the place that the move frees: it stays; a path under a moved folder follows it,
    // with its end `/` (B4B-313).
    use crate::core::shared::file_op::TreeAct;
    let cases = [
        (
            TreeAct::New { folder: true },
            "docs/notes/f",
            ("docs/notes/f", "docs/notes/g"),
            "docs/notes/f",
        ),
        (
            TreeAct::New { folder: false },
            "docs/notes/a.md",
            ("docs/notes/a.md", "docs/notes/b.md"),
            "docs/notes/a.md",
        ),
        (
            TreeAct::New { folder: false },
            "docs/notes/f/",
            ("docs/notes/f", "docs/notes/g"),
            "docs/notes/g/",
        ),
        (
            TreeAct::New { folder: true },
            "docs/notes/f/s",
            ("docs/notes", "docs/n2"),
            "docs/n2/f/s",
        ),
    ];
    for (act, typed, moved, want) in cases {
        let app = question_then_move(act, (Some(typed), 0), moved);
        assert_eq!(
            field_of(&app).map(|(text, _)| text).as_deref(),
            Some(want),
            "{typed} after {moved:?}"
        );
    }
}

#[test]
fn the_cursor_keeps_its_place_in_the_typed_path() {
    // TEXT-1, FILES-16 (B4B-311): the cursor after `docs/notes/f`, in `docs/notes/f/n`, stays
    // after the folder when the tree renames it to `gg`; a key then goes there.
    use crate::keys::{KeyCode, KeyEvent};
    let mut app = question_then_move(
        file_op::TreeAct::New { folder: false },
        (Some("docs/notes/f/n"), 2),
        ("docs/notes/f", "docs/notes/gg"),
    );
    assert_eq!(field_of(&app), Some(("docs/notes/gg/n".to_string(), 13)));
    let mut cmds = app::Commands::default();
    super::key_file_prompt(&mut app, &mut cmds, KeyEvent::from(KeyCode::Char('x')));
    assert_eq!(
        field_of(&app).map(|(text, _)| text).as_deref(),
        Some("docs/notes/ggx/n")
    );
    // B4B-323: a cursor inside the moved part stays at its column, at most the end of the new part.
    let app = question_then_move(
        file_op::TreeAct::New { folder: false },
        (Some("docs/notes/folder/n"), 4),
        ("docs/notes/folder", "docs/notes/f"),
    );
    assert_eq!(field_of(&app), Some(("docs/notes/f/n".to_string(), 12)));
}

#[test]
fn the_follow_of_a_typed_path_is_one_undo_step() {
    // UNDO-1, FILES-16 (B4B-322): the follow of a typed path is one change of the field: `undo`
    // takes it back first, then the typing.
    use crate::keys::{KeyEvent, KeyModifiers};
    let mut app = question_then_move(
        file_op::TreeAct::New { folder: false },
        (Some("docs/notes/f/n"), 0),
        ("docs/notes/f", "docs/notes/g"),
    );
    tests::rekeyed(&mut app, "");
    let key = query::key_seqs(&app, Pane::Field, "undo")
        .first()
        .cloned()
        .expect("the undo key");
    let mods = if key.first.ctrl {
        KeyModifiers::CONTROL
    } else {
        KeyModifiers::NONE
    };
    let mut cmds = app::Commands::default();
    super::key_file_prompt(&mut app, &mut cmds, KeyEvent::new(key.first.code, mods));
    assert_eq!(
        field_of(&app).map(|(text, _)| text).as_deref(),
        Some("docs/notes/f/n"),
        "undo takes back the follow"
    );
}

#[test]
fn the_file_of_a_question_follows_a_move() {
    // FILES-13, FILES-16 (B4B-310, B4B-313): the rename question of `f/a.md` with its name not
    // changed follows the rename of the file, name and all, so `enter` moves nothing; the move
    // question of `f/a.md` to the folder `f` follows the rename of `docs/notes`.
    use crate::core::shared::file_op::TreeAct;
    use crate::core::shared::file_prompt::FilePrompt;
    let rename = question_then_move(
        TreeAct::File(Some("docs/notes/f/a.md".into()), 'r'),
        (None, 0),
        ("docs/notes/f/a.md", "docs/notes/f/b.md"),
    );
    let prompt = rename.docs.library_view().prompt.cloned();
    assert!(
        matches!(&prompt, Some(FilePrompt::Rename(rel, name)) if rel.as_path() == path::Path::new("docs/notes/f/b.md") && name.text() == "b.md"),
        "{prompt:?}"
    );
    let moved = question_then_move(
        TreeAct::File(Some("docs/notes/f/a.md".into()), 'm'),
        (None, 0),
        ("docs/notes", "docs/n2"),
    );
    let prompt = moved.docs.library_view().prompt.cloned();
    assert!(
        matches!(&prompt, Some(FilePrompt::Move(rel, folder)) if rel.as_path() == path::Path::new("docs/n2/f/a.md") && folder.text() == "docs/n2/f"),
        "{prompt:?}"
    );
    // B4B-321: the name keeps the column of its cursor.
    let rename = question_then_move(
        TreeAct::File(Some("docs/notes/f/a.md".into()), 'r'),
        (None, 4),
        ("docs/notes/f/a.md", "docs/notes/f/bb.md"),
    );
    assert_eq!(field_of(&rename), Some(("bb.md".to_string(), 0)));
    // B4B-323: a name that the user changed stays; a rename of a folder above the file changes
    // its path, not its name.
    let changed = question_then_move(
        TreeAct::File(Some("docs/notes/f/a.md".into()), 'r'),
        (Some("x.md"), 0),
        ("docs/notes/f/a.md", "docs/notes/f/b.md"),
    );
    assert_eq!(
        field_of(&changed).map(|(text, _)| text).as_deref(),
        Some("x.md")
    );
    let above = question_then_move(
        TreeAct::File(Some("docs/notes/f/a.md".into()), 'r'),
        (None, 0),
        ("docs/notes", "docs/n2"),
    );
    let prompt = above.docs.library_view().prompt.cloned();
    assert!(
        matches!(&prompt, Some(FilePrompt::Rename(rel, name)) if rel.as_path() == path::Path::new("docs/n2/f/a.md") && name.text() == "a.md"),
        "{prompt:?}"
    );
    // B4B-323: the folder that a file goes to follows its own rename as a whole.
    let folder = question_then_move(
        TreeAct::File(Some("docs/notes/f/a.md".into()), 'm'),
        (Some("docs/notes/h"), 0),
        ("docs/notes/h", "docs/notes/k"),
    );
    assert_eq!(
        field_of(&folder).map(|(text, _)| text).as_deref(),
        Some("docs/notes/k")
    );
}

// BUDGET-1, DOC-23, COMP-6: a command of the editor goes with the commands of the root, in the
// order of the step in which the editor asked for it; another command of a child of the docs group
// goes after them, in the part of the library.
#[test]
fn a_command_of_the_editor_goes_in_the_order_of_the_root() {
    let mut app = tests::app();
    let mut cmds = app::Commands::default();
    let text = "a line of the note\n".repeat(SPARE_FROM / 19 + 1);
    let now = app.now;
    let outs =
        tests::docs_in(&mut app).update(docs::Msg::editor_start_on(text, "/r/a.md".into()), now);
    let read = docs::Cmd::Work(work_io::Cmd::Read {
        rel: "a.md".into(),
        ticket: app::Latest::<()>::default().start().0,
        root: "/r".into(),
        rev: None,
    });
    outs.into_iter()
        .chain([docs::Out::Do(read.clone())])
        .for_each(|out| super::docs_said(&mut app, &mut cmds, out));
    assert!(
        matches!(&cmds.root[..], [Cmd::Docs(docs::Cmd::Editor(_))]),
        "the room of the first save: {:?}",
        cmds.root
    );
    assert!(
        matches!(&cmds.files[..], [Cmd::Docs(docs::Cmd::Work(work_io::Cmd::Read { rel, .. }))] if rel == "a.md"),
        "{:?}",
        cmds.files
    );
}

// BUDGET-1, COMP-3: a command of the editor that comes to the root unlifted, in the out of the
// editor, goes the way of a lifted one: no arm of the router drops it.
#[test]
fn a_command_in_the_out_of_the_editor_is_not_dropped() {
    let mut app = tests::app();
    let mut cmds = app::Commands::default();
    let spare = editor_io::Cmd::Spare { bytes: 64 };
    super::docs_said(
        &mut app,
        &mut cmds,
        docs::Out::Editor(editor_io::Out::Do(spare.clone())),
    );
    assert!(
        matches!(&cmds.root[..], [Cmd::Docs(docs::Cmd::Editor(c))] if *c == spare),
        "{:?}",
        cmds.root
    );
}

// FIND-40, COMP-6: a command of the find panel goes with the commands of the root, in the order of
// the step, as the root sent it before the docs group: a stop of the search goes before the next
// command of the step.
#[test]
fn a_command_of_the_find_panel_goes_in_the_order_of_the_root() {
    let mut app = tests::app();
    let mut cmds = app::Commands::default();
    let stop = find_io::Cmd::Worker(WorkerCmd::Stop { seq: 1 });
    super::docs_said(&mut app, &mut cmds, docs::Out::Do(docs::Cmd::Find(stop)));
    assert!(
        matches!(&cmds.root[..], [Cmd::Docs(docs::Cmd::Find(_))]) && cmds.files.is_empty(),
        "root {:?}, files {:?}",
        cmds.root,
        cmds.files
    );
}

// FILES-17, FILES-87: what the library did goes to the tree through the root: a move that the
// runtime did pairs its two places for the state, and a new folder shows in the text view.
#[test]
fn the_tree_follows_the_moves_and_the_folders_of_the_library() {
    let (a, b) = (
        PathBuf::from("/r/docs/notes/a.md"),
        PathBuf::from("/r/docs/notes/b.md"),
    );
    let (mut app, mut cmds) = one_note(&a);
    let rel = |app: &App, p: &Path| {
        app.docs
            .in_root(p)
            .expect("in the store")
            .display()
            .to_string()
    };
    let kept = vec![(rel(&app, &a), rel(&app, &b))];
    super::file_done(
        &mut app,
        &mut cmds,
        FileOp::Move {
            old: a,
            target: b,
            done: None,
        },
        Ok(None),
    );
    assert_eq!(
        app.state.moves, kept,
        "the state keeps the move of the tree"
    );
    super::file_done(
        &mut app,
        &mut cmds,
        FileOp::MakeFolder {
            path: "/r/docs/new".into(),
        },
        Ok(None),
    );
    assert_eq!(app.docs.tree_view().view, tree::View::Text);
}

// DOC-1: `an_edit_changes_the_text_and_its_version`: a typed char changes the text and gives it a
// new version; the draws change neither.
#[test]
fn an_edit_changes_the_text_and_its_version() {
    use crate::core::app::query;
    use crate::keys::{KeyCode, KeyEvent, KeyModifiers};
    let mut app = tests::app();
    let at = times::now();
    let mut cmds = Commands::default();
    let note = docs::Msg::editor_start_on("# A\n\nText.".into(), "/r/a.md".into());
    files_apply::docs_msg(&mut app, &mut cmds, note);
    files_apply::docs_msg(
        &mut app,
        &mut cmds,
        docs::Msg::editor_mode(edit_mode::Mode::Write),
    );
    let before = query::docs(&app).edit_version();
    step::update(
        &mut app,
        Msg::Key(KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE)),
        at,
    );
    let (text, version) = (
        query::docs(&app).edit_text(),
        query::docs(&app).edit_version(),
    );
    assert!(
        text.contains('x') && version > before,
        "{text:?} {before} {version}"
    );
    let mut term = test_terminal(100, 30);
    for _ in 0..2 {
        term.draw(|f| {
            drop(ui::draw(
                f,
                &app,
                at,
                read_place::Pass::Screen,
                Decor::none(),
            ))
        })
        .unwrap();
    }
    assert_eq!(
        (
            query::docs(&app).edit_text(),
            query::docs(&app).edit_version()
        ),
        (text, version),
        "the draws change nothing"
    );
}

// COMP-3, COMP-5, S76-35, B4B-93: the root maps a move and a held write that waited in the docs
// group, outs of the group, to its own commands, in the part of the library after the commands of
// the root, as it sent them before.
#[test]
fn the_root_sends_a_waited_move_and_a_held_write_after_its_commands() {
    let mut app = tests::app();
    let mut cmds = Commands::default();
    let (b, c) = (
        PathBuf::from("/r/docs/notes/b.md"),
        PathBuf::from("/r/docs/notes/c.md"),
    );
    let op = FileOp::Move {
        old: b.clone(),
        target: c.clone(),
        done: None,
    };
    files_apply::docs_said(&mut app, &mut cmds, docs::Out::Move(op));
    let write = writes_io::Cmd::Write {
        path: c.clone(),
        body: "# C\n".into(),
        base: None,
        queued: false,
        new: false,
    };
    let held = docs::Out::HeldWrite(docs::Cmd::Writes(write));
    files_apply::docs_said(&mut app, &mut cmds, held);
    assert!(cmds.root.is_empty(), "{:?}", cmds.root);
    assert!(
        matches!(
            &cmds.files[..],
            [
                Cmd::File(FileOp::Move { old, target, done: None }),
                Cmd::Docs(docs::Cmd::Writes(writes_io::Cmd::Write { path, .. })),
            ] if old == &b && target == &c && path == &c
        ),
        "{:?}",
        cmds.files
    );
}

/// The folder operations among `commands`.
fn folder_ops(commands: &[Cmd]) -> Vec<FileOp> {
    let ops = commands.iter().filter_map(|command| match command {
        Cmd::File(op @ (FileOp::DeleteAll { .. } | FileOp::DeleteFolder { .. })) => {
            Some(op.clone())
        }
        _ => None,
    });
    ops.collect()
}

// FILES-129: an empty folder with a file whose text no file holds stays: another program removed
// the file while its write runs, and the delete of the empty folder names the file.
#[test]
fn an_empty_folder_with_unsaved_text_stays() {
    let mut app = tests::app();
    let mut cmds = app::Commands::default();
    let folder = PathBuf::from("/r/docs/gone");
    files::write_doc(&mut app, &mut cmds, folder.join("a.md"), "# A\n".into());
    drop(step::finish(&mut app, mem::take(&mut cmds)));
    let op = FileOp::DeleteFolder {
        path: folder,
        trash: None,
    };
    super::file_op(&mut app, &mut cmds, op);
    let commands = step::finish(&mut app, mem::take(&mut cmds));
    assert_eq!(folder_ops(&commands), [], "the folder stays");
    let said = app.status.view().said.unwrap_or_default();
    assert!(
        said.contains("unsaved text in") && said.contains("docs/gone/a.md: save it first"),
        "{said}"
    );
}

// FILES-129: while the delete of a folder waits for its answer, write mode does not start on a
// document in it, so that no text of it changes before the delete; after the answer it starts.
#[test]
fn write_mode_waits_for_the_delete_of_its_folder() {
    let note = PathBuf::from("/r/docs/notes/2026-11-20-a.md");
    let (mut app, mut cmds) = one_note(&note);
    drop(step::finish(&mut app, mem::take(&mut cmds)));
    let op = FileOp::DeleteAll {
        path: "/r/docs/notes".into(),
        count: core_shared::FolderCount::default(),
        trash: None,
        unsaved: Vec::new(),
    };
    super::file_op(&mut app, &mut cmds, op.clone());
    let commands = step::finish(&mut app, mem::take(&mut cmds));
    assert_eq!(
        folder_ops(&commands).len(),
        1,
        "the delete goes: {commands:?}"
    );
    files::start_write(&mut app, &mut cmds, false);
    drop(step::finish(&mut app, mem::take(&mut cmds)));
    assert!(!app.docs.writing(), "write mode waits");
    let said = app.status.view().said.unwrap_or_default();
    assert!(said.contains("notes/ is being deleted"), "{said}");
    let refused = Err(Refusal::Failed("busy".into()));
    super::super::library::done(&mut app, &mut cmds, op, refused);
    drop(step::finish(&mut app, mem::take(&mut cmds)));
    files::start_write(&mut app, &mut cmds, false);
    drop(step::finish(&mut app, mem::take(&mut cmds)));
    assert!(app.docs.writing(), "write mode starts after the answer");
}

// FILES-129: write mode on a document of a folder ends, after its save, when the delete of the
// folder goes, so that a key typed while the delete waits changes no text of it.
#[test]
fn write_mode_ends_when_the_delete_of_its_folder_goes() {
    use crate::core::app::query;
    use crate::keys::{KeyCode, KeyEvent, KeyModifiers};
    let note = PathBuf::from("/r/docs/notes/2026-11-20-a.md");
    let (mut app, mut cmds) = one_note(&note);
    files::start_write(&mut app, &mut cmds, false);
    drop(step::finish(&mut app, mem::take(&mut cmds)));
    assert!(app.docs.writing(), "write mode is on");
    let op = FileOp::DeleteAll {
        path: "/r/docs/notes".into(),
        count: core_shared::FolderCount::default(),
        trash: None,
        unsaved: Vec::new(),
    };
    super::file_op(&mut app, &mut cmds, op);
    drop(step::finish(&mut app, mem::take(&mut cmds)));
    assert!(!app.docs.writing(), "write mode ended");
    let x = Msg::Key(KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE));
    drop(step::update(&mut app, x, times::now()));
    let text = query::docs(&app).edit_text();
    assert!(!text.contains('x'), "no text changed: {text:?}");
}

// FILES-129: the delete of a folder names each file of unsaved text, also one outside the folder
// by its name, so that the runtime finds a link to a file in the folder.
#[test]
fn the_delete_of_a_folder_names_the_unsaved_files() {
    let mut app = tests::app();
    let mut cmds = app::Commands::default();
    let alias = PathBuf::from("/r/alias.md");
    files::write_doc(&mut app, &mut cmds, alias.clone(), "# A\n".into());
    drop(step::finish(&mut app, mem::take(&mut cmds)));
    let op = FileOp::DeleteAll {
        path: "/r/docs/x".into(),
        count: core_shared::FolderCount::default(),
        trash: None,
        unsaved: Vec::new(),
    };
    super::file_op(&mut app, &mut cmds, op);
    let commands = step::finish(&mut app, mem::take(&mut cmds));
    assert!(
        matches!(&folder_ops(&commands)[..], [FileOp::DeleteAll { unsaved, .. }] if *unsaved == [alias.clone()]),
        "{commands:?}"
    );
}
