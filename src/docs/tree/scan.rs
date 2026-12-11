//! The scans of the file tree. A scan is a value: the tree says which files it needs, the runtime
//! walks the disk or asks git away from the UI loop, and the tree takes the answer only if it
//! still waits for it (ADR 0009, ADR 0028, FILES-79).
use super::worktree::{Change, changes, text_files};
use super::*;

/// What the tree needs from the disk for its view.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scan {
    pub root: PathBuf,
    pub want: Want,
    /// The notes folder outside the repository; its markdown files come with the scan (FILES-25).
    pub notes: Option<PathBuf>,
    /// The paths that the project structure names: the scan tells which ones are files.
    pub named: Vec<PathBuf>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Want {
    /// The markdown files under `under`; with `text`, the other text files and the folders too.
    /// `.gitignore`, `.git/info/exclude`, the global gitignore and hidden files are skipped.
    Under { under: PathBuf, text: bool },
    /// Each text file and folder of the repository, or the text files of the worktree.
    Text { worktree: Option<PathBuf> },
    /// The text files of the worktree, with no folders; none without a worktree.
    Worktree { worktree: Option<PathBuf> },
    /// The files that differ from the base of the worktree, as git tells them.
    Changes { worktree: PathBuf },
}

/// The answer to a scan; the paths are relative to the root.
#[derive(Clone, Debug, PartialEq)]
pub struct Scanned {
    pub scan: Scan,
    pub files: Vec<PathBuf>,
    pub dirs: Vec<PathBuf>,
    pub notes_files: Vec<PathBuf>,
    /// The paths of `scan.named` that are files.
    pub named_files: Vec<PathBuf>,
    pub changes: Option<Result<Vec<Change>, String>>,
    /// The folder tree and the lower-case paths of the text and the worktree views, made away
    /// from the UI loop (BUDGET-1).
    pub made: Made,
}

/// Does a scan, with what the view makes of its files: it reads the disk and can run git, so it
/// runs away from the UI loop.
pub fn perform(scan: Scan) -> Scanned {
    answer(scan).with_made()
}

/// Does a scan, without what the view makes of its files: what a source compares with its last
/// answer.
pub fn answer(scan: Scan) -> Scanned {
    let notes_files = scan.notes.as_deref().map(notes_in).unwrap_or_default();
    let (mut files, mut dirs, mut changed) = (Vec::new(), Vec::new(), None);
    match &scan.want {
        Want::Under { under, text } => (files, dirs) = walk_under(&scan.root, under, *text),
        Want::Text { worktree } => (files, dirs) = walk(&scan.root, worktree.as_deref()),
        Want::Worktree { worktree: Some(wt) } => files = text_files(&scan.root.join(wt)).into_iter().map(|p| wt.join(p)).collect(),
        Want::Worktree { worktree: None } => {}
        Want::Changes { worktree } => changed = Some(changes(&scan.root.join(worktree))),
    }
    let named_files = scan.named.iter().filter(|rel| scan.root.join(rel).is_file()).cloned().collect();
    Scanned { scan, files, dirs, notes_files, named_files, changes: changed, made: Made::default() }
}

impl Scanned {
    /// The answer with what its view makes of the files as the scan found them: the text view the
    /// tree of the files and the folders, a worktree view the tree of the files; both the
    /// lower-case paths (BUDGET-1). The docs view filters the files first, and the changed view
    /// has a few: the tree makes them.
    pub fn with_made(mut self) -> Scanned {
        self.made = match &self.scan.want {
            Want::Text { worktree: None } => Made::text(&self.files, &self.dirs),
            Want::Text { worktree: Some(_) } | Want::Worktree { .. } => Made::worktree(&self.files),
            Want::Under { .. } | Want::Changes { .. } => Made::default(),
        };
        self
    }
}

/// The markdown files under `under`, and with `text` the other text files and the folders.
fn walk_under(root: &Path, under: &Path, text: bool) -> (Vec<PathBuf>, Vec<PathBuf>) {
    let (mut files, mut dirs) = (Vec::new(), Vec::new());
    let walk = ignore::WalkBuilder::new(under).hidden(true).git_ignore(true).git_global(true).git_exclude(true).require_git(false).parents(true).build();
    for entry in walk.flatten() {
        let p = entry.path();
        let Ok(rel) = p.strip_prefix(root) else { continue };
        if text && entry.file_type().is_some_and(|t| t.is_dir()) && !rel.as_os_str().is_empty() {
            dirs.push(rel.to_path_buf());
        }
        let md = p.extension().is_some_and(|e| e == "md");
        if entry.file_type().is_some_and(|t| t.is_file()) && (md || text && is_text(p)) && !crate::atomic::is_backup(p) {
            files.push(rel.to_path_buf());
        }
    }
    files.sort();
    (files, dirs)
}

/// The text files and the folders under the root, or under the worktree `wt` in it.
fn walk(root: &Path, wt: Option<&Path>) -> (Vec<PathBuf>, Vec<PathBuf>) {
    let dir = wt.map_or_else(|| root.to_path_buf(), |w| root.join(w));
    let walk = ignore::WalkBuilder::new(&dir).hidden(true).git_ignore(true).git_global(true).git_exclude(true).require_git(false).parents(wt.is_none()).build();
    let (mut files, mut dirs) = (Vec::new(), Vec::new());
    for e in walk.flatten() {
        let Ok(rel) = e.path().strip_prefix(root) else { continue };
        if rel.as_os_str().is_empty() {
            continue;
        }
        match e.file_type() {
            Some(t) if t.is_dir() && wt.is_none() => dirs.push(rel.to_path_buf()),
            Some(t) if t.is_file() && is_text(e.path()) && !crate::atomic::is_backup(rel) => files.push(rel.to_path_buf()),
            _ => {}
        }
    }
    files.sort();
    (files, dirs)
}

/// The markdown files of the notes folder `dir`, relative to it; hidden files are skipped.
fn notes_in(dir: &Path) -> Vec<PathBuf> {
    let walk = ignore::WalkBuilder::new(dir).hidden(true).require_git(false).build();
    let mut files: Vec<PathBuf> = walk
        .flatten()
        .filter(|e| e.file_type().is_some_and(|t| t.is_file()) && e.path().extension().is_some_and(|x| x == "md"))
        .filter_map(|e| e.path().strip_prefix(dir).ok().map(Path::to_path_buf))
        .collect();
    files.sort();
    files
}

impl Tree {
    /// The scan of the view that shows now, to give to the runtime; none while the same scan
    /// runs. The tree keeps the rows of the same view until the answer comes.
    pub fn scan(&mut self, root: &Path) -> Option<Scan> {
        let want = self.want(root);
        self.ask(root, want)
    }

    /// The scan of only `under`, a folder in `root`; paths stay relative to `root`. Outside a
    /// repo, zendo walks only the notes folder and not the whole home folder.
    pub fn scan_in(&mut self, root: &Path, under: &Path) -> Option<Scan> {
        self.ask(root, Want::Under { under: under.to_path_buf(), text: self.view == View::Text })
    }

    pub(super) fn want(&self, root: &Path) -> Want {
        // FILES-79: the text views open each file to see that it is text.
        if self.view == View::Text || self.view == View::Worktree && self.worktree.is_some() {
            return Want::Text { worktree: self.worktree.clone().filter(|_| self.view == View::Worktree) };
        }
        match self.changes_dir() {
            _ if !self.view.is_worktree() => Want::Under { under: root.to_path_buf(), text: false },
            Some(worktree) if self.view == View::WorktreeChanged => Want::Changes { worktree },
            worktree => Want::Worktree { worktree },
        }
    }

    fn ask(&mut self, root: &Path, want: Want) -> Option<Scan> {
        let scan = Scan { root: root.to_path_buf(), want, notes: self.notes.clone(), named: self.named() };
        if self.pending.as_ref() == Some(&scan) {
            return None;
        }
        match &scan.want {
            Want::Under { .. } => {}
            Want::Text { .. } => {
                if self.shown_text.as_ref() != Some(&scan.want) {
                    self.listing.set(Vec::new(), Vec::new());
                }
                self.drop_changes();
                self.deleted.clear();
            }
            Want::Worktree { .. } => self.listing.dirs_mut().clear(),
            Want::Changes { worktree } => {
                self.listing.dirs_mut().clear();
                if self.git.shown.as_ref() != Some(worktree) {
                    self.listing.files_mut().clear();
                    self.deleted.clear();
                    self.drop_changes();
                }
            }
        }
        self.root = root.to_path_buf();
        self.pending = Some(scan.clone());
        self.watched = Some(scan.clone());
        Some(scan)
    }

    /// The answer to a scan, at the time `now`. False for the answer to a scan that the tree
    /// does not wait for any more: the view or the session changed since (TICKET-1).
    pub fn scanned(&mut self, answer: Scanned, now: Instant) -> bool {
        // The answer to the scan that the tree waits for, or a later result of the same scan
        // from the source that watches the files.
        let waited = self.pending.as_ref() == Some(&answer.scan);
        if !waited && (self.pending.is_some() || self.watched.as_ref() != Some(&answer.scan)) {
            return false;
        }
        self.pending = None;
        let Scanned { scan, files, dirs, notes_files, named_files, changes, made } = answer;
        self.named_files = named_files.into_iter().collect();
        match scan.want {
            Want::Under { under, .. } => {
                let all = under != scan.root;
                let files = files.into_iter().filter(|rel| all || self.view != View::Docs || self.docs.is_match(rel)).collect();
                self.listing.set(files, dirs);
                self.drop_changes();
                self.notes_files = notes_files;
            }
            Want::Text { .. } if self.want(&scan.root) != scan.want => return false,
            Want::Text { .. } => {
                self.listing.set_made(files, dirs, made);
                self.shown_text = Some(scan.want);
                self.notes_files = notes_files;
            }
            Want::Worktree { .. } => {
                self.drop_changes();
                self.deleted.clear();
                // The worktree view has no folders (`ask`); `made` has no tree of the folders.
                let dirs = std::mem::take(self.listing.dirs_mut());
                self.listing.set_made(files, dirs, made);
            }
            Want::Changes { worktree } => {
                if self.view != View::WorktreeChanged || self.changes_dir().as_ref() != Some(&worktree) {
                    return false;
                }
                self.take_changes(worktree, changes.unwrap_or_else(|| Err("git stopped without an answer".into())));
            }
        }
        self.scanned = Some(now);
        if let Some(rel) = self.reveal.take() {
            self.reveal(&rel);
        }
        true
    }

    /// A scan, done at once on the calling thread: for the unit tests.
    #[cfg(test)]
    pub fn scan_wait(&mut self, root: &Path) {
        if let Some(scan) = self.scan(root) {
            self.scanned(perform(scan), Instant::now());
        }
    }

    /// The walk of the text files runs now.
    pub fn walking(&self) -> bool {
        matches!(&self.pending, Some(Scan { want: Want::Text { .. }, .. }))
    }

    /// Never filled, or asked to fill again; not while a scan runs (ADR 0009). The changes of
    /// the files after the first scan come from the source of the tree (SUB-3).
    pub fn stale(&self) -> bool {
        self.pending.is_none() && self.scanned.is_none()
    }

    /// The scan that the tree shows: the source of the tree does it again from time to time.
    pub fn watched(&self) -> Option<&Scan> {
        self.watched.as_ref()
    }

    /// The time at which the tree is stale: `now` for a tree that was never filled, and none
    /// while a scan runs or the tree is filled.
    pub fn stale_at(&self, now: Instant) -> Option<Instant> {
        self.stale().then_some(now)
    }

    /// The files whose path has every word of `q`, in any case; more words in the file name come first.
    pub(super) fn found(&self, q: &str) -> Vec<Row> {
        if self.find_regex {
            let Ok(re) = regex::RegexBuilder::new(q).case_insensitive(true).build() else { return Vec::new() };
            let rows = self.listing.files().iter().filter(|f| re.is_match(&f.to_string_lossy()));
            return rows.map(|f| Row { rel: f.clone(), name: f.display().to_string(), depth: 0, kind: Kind::File, section: false }).collect();
        }
        let words: Vec<String> = q.split_whitespace().map(str::to_lowercase).collect();
        let lower = self.listing.lower();
        let mut hits: Vec<(std::cmp::Reverse<usize>, &PathBuf)> = self
            .listing
            .files()
            .iter()
            .zip(lower.iter())
            .filter(|(_, (path, _))| words.iter().all(|w| path.contains(w.as_str())))
            .map(|(f, (_, name))| (std::cmp::Reverse(words.iter().filter(|w| name.contains(w.as_str())).count()), f))
            .collect();
        hits.sort();
        hits.into_iter().map(|(_, f)| Row { rel: f.clone(), name: f.display().to_string(), depth: 0, kind: Kind::File, section: false }).collect()
    }
}

/// The text view lists a file up to this size.
const TEXT_MAX: u64 = 2 << 20;

/// A text file: not too large, and its head is UTF-8 without a NUL byte.
pub fn is_text(p: &Path) -> bool {
    use std::io::Read;
    let small = std::fs::metadata(p).is_ok_and(|m| m.len() <= TEXT_MAX);
    let mut head = Vec::with_capacity(4096);
    let read = small && std::fs::File::open(p).and_then(|f| f.take(4096).read_to_end(&mut head)).is_ok();
    // A char may be cut at the end of the head: that is no error.
    read && !head.contains(&0) && std::str::from_utf8(&head).map_or_else(|e| e.error_len().is_none(), |_| true)
}
