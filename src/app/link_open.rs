//! Open a link of the note or of the transcript (docs/zendo/panes/links.md, ADR 0031): the parser
//! gives the candidates at the cursor, the first whose target exists opens, a file in a tab of the
//! note pane, a web address in the program of the system.
use super::*;
use crate::docs::tree::worktree;
use crate::text::link_ref::{Found, Target, links_at};
use crate::text::select::{Region, Selection};

/// What a link opens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Opening {
    /// A file, with the line of the link.
    File(PathBuf, Option<u32>),
    Url(String),
    /// The target of a markdown or a note link that does not exist (LINK-11).
    Missing(String),
}

/// Where the targets of a text are: the folders of a relative path in order, the notes, the home
/// folder, and the document of the text (LINK-7).
pub(crate) struct Bases<'a> {
    pub dirs: &'a [PathBuf],
    pub notes: &'a Path,
    pub home: Option<&'a Path>,
    pub doc: Option<&'a Path>,
}

/// The first candidate whose target exists: a path in the first folder that has it, a note, a
/// heading, a web address. Where none exists, the target of the first explicit link is missing
/// (LINK-3, LINK-7, LINK-11, JUMP-3).
pub(crate) fn resolve(found: &[Found], b: &Bases) -> Option<Opening> {
    let hit = found.iter().find_map(|f| match &f.target {
        Target::Url(u) => Some(Opening::Url(u.clone())),
        Target::Note(n) => note_file(b.notes, n).map(|p| Opening::File(p, None)),
        Target::Path { path, line, .. } => find_file(path, b.dirs, b.home).map(|p| Opening::File(p, *line)),
        Target::Heading { path, slug } => {
            let p = if path.is_empty() { b.doc.map(Path::to_path_buf) } else { find_file(path, b.dirs, b.home) }?;
            heading_line(&p, slug).map(|l| Opening::File(p, Some(l)))
        }
    });
    hit.or_else(|| found.iter().find(|f| f.explicit).map(|f| Opening::Missing(label(&f.target))))
}

/// The line, from 1, of the heading of the markdown `file` with the slug, as GitHub finds it: a
/// second heading of the same name has `-1`, `%20` is a space; a `#` line in a code block or in the
/// front matter is none (JUMP-3).
fn heading_line(file: &Path, slug: &str) -> Option<u32> {
    if file.extension().is_none_or(|e| e != "md") {
        return None;
    }
    let want = slug.replace("%20", "-");
    let text = std::fs::read_to_string(file).ok()?;
    let mut seen = std::collections::HashMap::<String, usize>::new();
    let line = headings(&text).find_map(|(i, h)| {
        let base = crate::text::link_ref::slug(h);
        let n = seen.entry(base.clone()).or_default();
        let s = if *n == 0 { base } else { format!("{base}-{n}") };
        *n += 1;
        (s == want).then_some(i)
    })?;
    Some(line as u32 + 1)
}

/// The headings of a markdown text, by line index, without the `#` marks around them; not in a
/// code block or in the front matter.
fn headings(text: &str) -> impl Iterator<Item = (usize, &str)> {
    let front = if text.starts_with("---\n") { text.lines().skip(1).position(|l| l == "---").map_or(0, |e| e + 2) } else { 0 };
    let mut fence: Option<&str> = None;
    text.lines().enumerate().skip(front).filter_map(move |(i, l)| {
        let t = l.trim_start();
        let mark = ["```", "~~~"].into_iter().find(|m| t.starts_with(m));
        match (fence, mark) {
            (None, Some(m)) => fence = Some(m),
            (Some(f), Some(m)) if f == m => fence = None,
            _ => {}
        }
        let h = t.trim_start_matches('#');
        (fence.is_none() && mark.is_none() && h.len() < t.len() && h.starts_with(' ')).then(|| (i, h.trim().trim_end_matches('#')))
    })
}

/// The file of a path: from home, absolute, or in the first base that has it.
fn find_file(path: &str, bases: &[PathBuf], home: Option<&Path>) -> Option<PathBuf> {
    let p = match path.strip_prefix("~/") {
        Some(rest) => vec![home?.join(rest)],
        None if Path::new(path).is_absolute() => vec![PathBuf::from(path)],
        None => bases.iter().map(|b| b.join(path)).collect(),
    };
    p.into_iter().find(|p| p.is_file())
}

/// The note whose file name ends with `name` (NOTE-11), the first by name.
fn note_file(notes: &Path, name: &str) -> Option<PathBuf> {
    let mut all: Vec<PathBuf> = std::fs::read_dir(notes).ok()?.filter_map(|e| e.ok().map(|e| e.path())).collect();
    all.sort();
    all.into_iter().find(|p| p.is_file() && p.file_stem().is_some_and(|s| s.to_string_lossy().ends_with(name)))
}

fn label(t: &Target) -> String {
    match t {
        Target::Url(u) => u.clone(),
        Target::Note(n) => format!("[[{n}]]"),
        Target::Path { path, .. } => path.clone(),
        Target::Heading { path, slug } => format!("{path}#{slug}"),
    }
}

impl App {
    /// The checkout of the active agent session: its worktree, or the main checkout.
    pub(crate) fn session_root(&self) -> PathBuf {
        worktree::of(&self.cfg.root, self.state.session).map_or_else(|| self.cfg.root.clone(), |wt| self.cfg.root.join(wt))
    }

    /// Open the link at the char `col` of `text`; `doc` is the document of the text. False when no
    /// link is there (LINK-1, LINK-8).
    pub(crate) fn open_link_in(&mut self, texts: &[(String, usize)], doc: Option<&Path>) -> bool {
        let mut bases: Vec<PathBuf> = doc.and_then(Path::parent).map(Path::to_path_buf).into_iter().collect();
        bases.push(self.session_root());
        let notes = self.session_path(&self.files.store().dir);
        let home = std::env::var_os("HOME").map(PathBuf::from);
        // A note link counts in markdown and in the transcript, not in code: `[[bin]]` of TOML.
        let notes_ok = doc.is_none_or(|d| d.extension().is_some_and(|e| e == "md"));
        let found = |t: &str, col| links_at(t, col).into_iter().filter(|f| notes_ok || !matches!(f.target, Target::Note(_))).collect::<Vec<_>>();
        let b = Bases { dirs: &bases, notes: &notes, home: home.as_deref(), doc };
        let Some(o) = texts.iter().find_map(|(t, col)| resolve(&found(t, *col), &b)) else { return false };
        match o {
            Opening::File(p, Some(line)) if self.shows(&p) => self.jump_in_doc(line),
            // The open document itself: it shows already; the keys go to it.
            Opening::File(p, None) if self.shows(&p) => self.focus = Focus::Note,
            Opening::File(p, line) => self.open_in_tab(p, line),
            Opening::Url(u) => {
                if let Err(e) = (self.opener)(Path::new(&u)) {
                    self.flash(format!("could not open {u}: {e}"));
                }
            }
            Opening::Missing(t) => self.flash(format!("{t} is not found")),
        }
        true
    }

    /// `enter` in read mode, or a ctrl-click there: the link under the read cursor (LINK-8).
    pub(crate) fn open_link_at_reader(&mut self) -> bool {
        let Some(note) = self.note().cloned() else { return false };
        let src: Vec<&str> = note.body.lines().collect();
        // The rows of the last draw must be of this document.
        if src.is_empty() || self.frame.read_rows().len() != src.len() {
            return false;
        }
        let (line, col) = cursor_map::shown_to_source(self.frame.read_text(), self.frame.read_rows(), &src, self.reader.cursor());
        let text = src.get(line).copied().unwrap_or_default().to_string();
        self.open_link_in(&[(text, col)], Some(&note.path))
    }

    /// The left button is up: the selection ends; a click with ctrl and no drag opens the link under
    /// the cursor that the click placed (LINK-1, LINK-9). A drag with ctrl stays a free selection.
    pub(crate) fn release_left(&mut self, m: KeyModifiers) {
        // Only a click that placed a cursor in the text of the note in read mode or in the
        // transcript: no button, tab, overlay or other pane.
        let in_text = |s: Selection| (s.region == Region::Note && self.mode == Mode::Read) || self.pointer.rows();
        let ctrl = m.contains(KeyModifiers::CONTROL) || self.pointer.ctrl();
        // A hand that moves one char on the row during the click still clicks (LINK-9).
        let Some(s) = self.pointer.sel().filter(|s| ctrl && !self.pointer.moved() && in_text(*s)) else { return self.end_selection(m) };
        // A click, not a selection: nothing goes to the clipboard, and the link is the one of the
        // press.
        let rows = self.pointer.rows();
        self.pointer.clear();
        self.threads.transcript_mut().unselect();
        self.reader.unselect();
        if rows {
            let (dy, dx) = (s.anchor.1.saturating_sub(s.rect.y), s.anchor.0.saturating_sub(s.rect.x));
            self.threads.click(dy as usize, s.rect.height as usize, dx as usize);
        }
        self.open_link_at_click();
    }

    fn open_link_at_click(&mut self) {
        match self.key_pane() {
            crate::keys::Pane::Read => self.open_link_at_reader(),
            crate::keys::Pane::Transcript => self.open_link_at_transcript(),
            _ => false,
        };
    }

    /// `ctrl-enter` in write mode: the link under the editor cursor (LINK-8).
    pub(crate) fn open_link_at_editor(&mut self) -> bool {
        // The float of a new note keeps its text: no link opens from it.
        if self.writer.float().is_some() {
            self.flash("links open from the note pane, not from the float");
            return true;
        }
        // A heading or a line of this document is in the text as it is now (JUMP-3).
        self.save();
        let e = self.writer.editor();
        let text = e.lines.get(e.row).cloned().unwrap_or_default();
        let (col, doc) = (e.col, self.writer.path().cloned());
        self.open_link_in(&[(text, col)], doc.as_deref())
    }

    /// `enter` in the transcript, or a ctrl-click there: the link under its cursor. A path that the
    /// wrap broke is found in the row joined with the next or the previous row (ADR 0031).
    pub(crate) fn open_link_at_transcript(&mut self) -> bool {
        let tr = self.threads.transcript();
        let ((row, col), rows) = (tr.cursor(), tr.rows());
        let Some(here) = rows.get(row).cloned() else { return false };
        let mut texts = vec![(here.clone(), col)];
        if let Some(next) = rows.get(row + 1) {
            texts.push((format!("{here}{}", next.trim_start()), col));
        }
        if let Some(prev) = row.checked_sub(1).and_then(|r| rows.get(r)) {
            let prev = prev.trim_end();
            texts.push((format!("{prev}{}", here.trim_start()), (col + prev.chars().count()).saturating_sub(lead(&here))));
        }
        self.open_link_in(&texts, None)
    }
}

/// The count of the spaces at the start of a row.
fn lead(s: &str) -> usize {
    s.chars().take_while(|c| c.is_whitespace()).count()
}

#[cfg(test)]
#[path = "link_open_tests.rs"]
mod tests;
