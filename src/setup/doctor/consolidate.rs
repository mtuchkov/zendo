//! `zendo notes consolidate`: the notes of one project from the folders of all machines in the notes
//! repo go into the folder of this machine, by Claude.

use super::notes::{
    delete_emptied, inside, list, notes_folder, report_answer, sync_lock, sync_now,
};
use super::{CONSOLIDATE_PROMPT, Out, Path, PathBuf, Paths, claude_task, config, same_file};
use crate::setup::sync;
use crate::setup::sync::{LOCATION_FILE, Location};
use std::fs;

/// A folder of the notes repo with the notes of the project: its location, and its notes.
type Folder = (PathBuf, Location, Vec<PathBuf>);

pub(super) async fn consolidate(
    paths: &Paths,
    agent_flag: Option<String>,
    n: &config::NotesRepo,
    o: &mut Out,
) -> bool {
    let Some(origin) = origin(paths, o) else {
        return false;
    };
    let Some(to) = notes_folder(paths, n, o) else {
        return false;
    };
    // Get the folders of the other machines first.
    if !pull_first(n, o) {
        return false;
    }
    let sources = sources_of(n, &origin, &to);
    if sources.is_empty() {
        o.ok(
            "consolidate",
            format!("{origin}: no other folders with notes"),
        );
        return true;
    }
    let files: Vec<PathBuf> = sources.iter().flat_map(|(_, _, f)| f.clone()).collect();
    o.ok(
        "consolidate",
        format!(
            "{origin}: {} notes in {} other folders into {}",
            files.len(),
            sources.len(),
            to.display()
        ),
    );
    let prompt = consolidate_prompt(paths, n, &origin, &to, &sources);
    let allowed = |p: &Path| inside(p, &to) || files.iter().any(|f| same_file(p, f));
    let Some(answer) = claude_task(
        paths,
        agent_flag,
        "notes-consolidate",
        prompt,
        &allowed,
        (
            "only the target folder and the listed notes may change",
            "is consolidating the notes…",
        ),
        o,
    )
    .await
    else {
        return false;
    };
    report_answer(&answer, o);
    let gone = delete_emptied(&files);
    forget_emptied(&sources);
    o.ok(
        "consolidated",
        format!(
            "{gone} of {} notes moved into {}",
            files.len(),
            to.display()
        ),
    );
    sync_now(
        n,
        &format!(
            "notes: consolidate {origin} into {} {}",
            n.machine,
            paths.root.display()
        ),
        o,
    );
    true
}

/// The origin of the repository of `paths`, which finds the folders of its project; none without
/// one, which zendo names.
fn origin(paths: &Paths, o: &mut Out) -> Option<String> {
    let origin = sync::origin_of(&paths.root);
    if origin.is_none() {
        o.fail(
            "origin",
            format!("{} has no git origin", paths.root.display()),
        );
        o.hint("Consolidation finds the folders of one project by its origin. Run it in a repository with `origin`.");
    }
    origin
}

/// Pull the notes repo `n` under the sync lock; false when another zendo holds the lock, or on a
/// conflict, which zendo names.
fn pull_first(n: &config::NotesRepo, o: &mut Out) -> bool {
    let Some(lock) = sync_lock("consolidate", o) else {
        return false;
    };
    let pulled = sync::pull_push(&n.path);
    drop(lock);
    if let sync::State::Conflict(e) = pulled {
        o.fail("sync", format!("conflict in the notes repo: {e}"));
        return false;
    }
    true
}

/// The other folders of the notes repo `n` with notes of the project of `origin`, without the
/// folder `to`.
fn sources_of(n: &config::NotesRepo, origin: &str, to: &Path) -> Vec<Folder> {
    let here = to.canonicalize().unwrap_or(to.to_path_buf());
    sync::locations(&n.path)
        .into_iter()
        .filter(|(d, l)| {
            l.origin.as_deref() == Some(origin) && d.canonicalize().unwrap_or(d.clone()) != here
        })
        .map(|(d, l)| {
            let f = sync::notes_in(&d);
            (d, l, f)
        })
        .filter(|(_, _, f)| !f.is_empty())
        .collect()
}

/// The prompt that consolidates the notes of `sources` into the folder `to`.
fn consolidate_prompt(
    paths: &Paths,
    n: &config::NotesRepo,
    origin: &str,
    to: &Path,
    sources: &[Folder],
) -> String {
    let text = sources
        .iter()
        .map(|(d, l, f)| {
            format!(
                "{} (machine {}, repository at {}):\n{}",
                d.display(),
                l.machine,
                l.path,
                list(f)
            )
        })
        .collect::<Vec<_>>()
        .join("\n\n");
    CONSOLIDATE_PROMPT
        .replace("{{ORIGIN}}", origin)
        .replace("{{TO}}", &to.display().to_string())
        .replace("{{ROOT}}", &paths.root.display().to_string())
        .replace("{{MACHINE}}", &n.machine)
        .replace("{{SOURCES}}", &text)
}

/// A folder of `sources` with no notes left: remove its location file, so that it does not come up
/// again.
fn forget_emptied(sources: &[Folder]) {
    for (d, _, _) in sources {
        if sync::notes_in(d).is_empty() {
            let _ = fs::remove_file(d.join(LOCATION_FILE));
            let _ = fs::remove_dir(d);
        }
    }
}
