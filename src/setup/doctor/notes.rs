//! `zendo notes`: move notes into the notes repo, and consolidate them by origin; and the check of
//! the notes repo in `zendo doctor`.
use super::consolidate::consolidate;
use super::{
    Duration, MOVE_PROMPT, Out, Path, PathBuf, Paths, UserConfig, claude_task, config, same_file,
};
use crate::setup::sync;
use crate::setup::sync::SyncLock;
use std::fs;

/// `zendo notes move` and `zendo notes consolidate`.
pub async fn notes(paths: &Paths, agent_flag: Option<String>, action: &str) -> bool {
    let mut o = Out::new();
    o.head(&format!("zendo notes {action}"));
    let Some(n) = UserConfig::load().notes_repo().cloned() else {
        o.fail("notes repo", "off");
        o.hint("Turn it on: zendo setup --notes-repo <folder or git URL>");
        return false;
    };
    match action {
        "move" => move_notes(paths, agent_flag, &n, &mut o).await,
        _ => consolidate(paths, agent_flag, &n, &mut o).await,
    }
}

pub(super) fn list(files: &[PathBuf]) -> String {
    files
        .iter()
        .map(|f| format!("- {}", f.display()))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Delete the notes that Claude emptied; the count.
pub(super) fn delete_emptied(files: &[PathBuf]) -> usize {
    files
        .iter()
        .filter(|f| {
            fs::read_to_string(f).is_ok_and(|t| t.trim().is_empty()) && fs::remove_file(f).is_ok()
        })
        .count()
}

pub(super) fn inside(p: &Path, dir: &Path) -> bool {
    let canon = |p: &Path| {
        p.canonicalize().ok().or_else(|| {
            p.parent()
                .and_then(|d| d.canonicalize().ok())
                .zip(p.file_name())
                .map(|(d, n)| d.join(n))
        })
    };
    match (canon(p), dir.canonicalize().ok()) {
        (Some(p), Some(d)) => p.starts_with(d),
        _ => false,
    }
}

/// The sync lock, after a wait for the background sync of other zendo processes (NOTESREP-15).
pub(super) fn sync_lock(action: &str, o: &mut Out) -> Option<SyncLock> {
    let path = sync::lock_path();
    let lock = SyncLock::take_within(
        &path,
        &format!("zendo notes {action}"),
        Duration::from_secs(30),
    );
    if lock.is_none() {
        let who = sync::holder(&path).unwrap_or_else(|| "pid unknown".into());
        o.fail(
            "sync",
            format!("another zendo ({who}) syncs the notes repo for more than 30 s"),
        );
        o.hint("Run the command again later. `zendo doctor` shows who syncs.");
    }
    lock
}

/// Commit the notes repo, then pull and push, and say how it went.
pub(super) fn sync_now(n: &config::NotesRepo, message: &str, o: &mut Out) {
    let Some(_lock) = sync_lock("sync", o) else {
        return;
    };
    match sync::commit(&n.path, &n.path, message) {
        Err(e) => o.fail("commit", e),
        Ok(_) => match sync::pull_push(&n.path) {
            sync::State::Synced => o.ok("sync", "pushed"),
            s => o.warn("sync", s.label().unwrap_or_default()),
        },
    }
}

/// The folder of this machine and of this repository in the notes repo `n`, made when it is not
/// there; none on an error, which zendo names.
pub(super) fn notes_folder(paths: &Paths, n: &config::NotesRepo, o: &mut Out) -> Option<PathBuf> {
    match config::notes::prepare(&n.path, &n.machine, &paths.root) {
        Ok(d) => Some(d),
        Err(e) => {
            o.fail("notes repo", e.to_string());
            None
        }
    }
}

/// The prompt that moves the notes `files` of the repository into the folder `to` of the notes
/// repo `n`.
fn move_prompt(paths: &Paths, n: &config::NotesRepo, to: &Path, files: &[PathBuf]) -> String {
    MOVE_PROMPT
        .replace("{{TO}}", &to.display().to_string())
        .replace("{{ROOT}}", &paths.root.display().to_string())
        .replace("{{MACHINE}}", &n.machine)
        .replace("{{FILES}}", &list(files))
}

pub(super) async fn move_notes(
    paths: &Paths,
    agent_flag: Option<String>,
    n: &config::NotesRepo,
    o: &mut Out,
) -> bool {
    let files: Vec<PathBuf> = sync::notes_in(&paths.repo_notes)
        .into_iter()
        .filter(|f| fs::read_to_string(f).is_ok_and(|t| !t.trim().is_empty()))
        .collect();
    if files.is_empty() {
        o.ok(
            "move",
            format!("no notes in {}", paths.repo_notes.display()),
        );
        return true;
    }
    let Some(to) = notes_folder(paths, n, o) else {
        return false;
    };
    o.ok(
        "move",
        format!(
            "{} notes from {} to {}",
            files.len(),
            paths.repo_notes.display(),
            to.display()
        ),
    );
    let prompt = move_prompt(paths, n, &to, &files);
    let allowed = |p: &Path| inside(p, &to) || files.iter().any(|f| same_file(p, f));
    let Some(answer) = claude_task(
        paths,
        agent_flag,
        "notes-move",
        prompt,
        &allowed,
        (
            "only the target folder and the listed notes may change",
            "is moving the notes…",
        ),
        o,
    )
    .await
    else {
        return false;
    };
    report_answer(&answer, o);
    let gone = delete_emptied(&files);
    o.ok(
        "moved",
        format!(
            "{gone} of {} notes; {} left in {}",
            files.len(),
            files.len() - gone,
            paths.repo_notes.display()
        ),
    );
    if gone > 0 {
        o.hint("The moved notes are gone from this repository: commit that change here.");
    }
    sync_now(
        n,
        &format!(
            "notes: move {} notes of {} into {}",
            gone,
            paths.root.display(),
            n.machine
        ),
        o,
    );
    true
}

pub(super) fn report_answer(answer: &str, o: &mut Out) {
    let a = answer.trim();
    if !a.is_empty() {
        o.line("›", "36", "claude", a.lines().next().unwrap_or(""));
        o.more(a.lines().skip(1).take(6).collect::<Vec<_>>().join("\n"));
    }
}

pub(super) fn notes_repo_check(n: &config::NotesRepo, o: &mut Out) {
    if !sync::is_work_tree(&n.path) {
        o.fail(
            "notes repo",
            format!("{} is not a git repository", n.path.display()),
        );
        o.hint("Run `zendo setup --notes-repo <folder or git URL>`, or `zendo setup --notes-repo off`.");
        return;
    }
    let remote = sync::origin_of(&n.path);
    o.ok(
        "notes repo",
        format!(
            "{} · {} · sync every {} s",
            n.path.display(),
            remote.as_deref().unwrap_or("no remote"),
            n.sync_seconds
        ),
    );
    if remote.is_none() {
        o.warn("notes sync", "no remote: the notes stay on this machine");
    }
    if n.path.join(".git/rebase-merge").exists() || n.path.join(".git/rebase-apply").exists() {
        o.fail("notes sync", "a rebase is in progress in the notes repo");
        o.hint(format!(
            "Finish it in {}: git status, then git rebase --continue or --abort.",
            n.path.display()
        ));
    }
    // NOTESREP-18: who syncs now, and an index.lock that a killed git left.
    let lock = sync::lock_path();
    if let Some(who) = sync::holder(&lock) {
        o.ok("notes sync", format!("syncing now: {who}"));
    }
    if sync::stale_index_lock(&n.path, &lock) {
        o.fail(
            "notes sync",
            ".git/index.lock is older than a minute and no zendo syncs: every commit fails",
        );
        o.hint(format!(
            "Check that no git runs in {}, then remove {}.",
            n.path.display(),
            n.path.join(".git/index.lock").display()
        ));
    }
}
