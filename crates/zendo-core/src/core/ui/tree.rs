//! The file tree pane.
use super::tree_head::{FilterOf, HeadNames, draw_filter, draw_head, tree_foot, worktree_foot};
use super::tree_rows::{Change, RowsOf, draw_rows};
use super::{
    App, Block, Cache, Constraint, Focus, Frame, Layout, Line, Paragraph, Rect, Span, Style, Theme,
    markdown,
};
use crate::core::app::info;
use crate::core::app::query;
use crate::core::shared::tree::{Row, View};
use crate::core::shared::tree_view::TreeView;
use crate::keys::Pane;
use std::path::{Path, PathBuf};
use std::rc::Rc;

/// Where the parts of the tree pane are in its area, and its rows: the same for `update`, which
/// keeps the selection in the rows and in the view, and for the draw (LAYOUT-2).
pub struct TreePlan {
    /// The area right of the strip of the view letters.
    pub inner: Rect,
    pub head: Rect,
    pub tools: Rect,
    pub body: Rect,
    pub foot_area: Rect,
    pub foot: Vec<Line<'static>>,
    pub rows: Rc<[Row]>,
}

pub fn tree_plan(app: &App, area: Rect) -> TreePlan {
    let t = info::theme(app);
    // FILES-68: the strip of view letters on the left edge; the hint stands over the tree.
    let inner = Rect {
        x: area.x + super::tree_strip::STRIP_W,
        y: area.y,
        width: area.width.saturating_sub(super::tree_strip::STRIP_W + 1),
        height: area.height,
    };
    let w = inner.width as usize;
    let tree = query::docs(app).tree_view();
    let foot = match tree
        .worktree
        .as_ref()
        .map(|p| p.display().to_string())
        .filter(|_| tree.worktree_view)
    {
        Some(wt) => {
            let recap = query::state(app)
                .files
                .get(&wt)
                .and_then(|f| f.recap.as_ref())
                .map(|r| (r.at.format("%H:%M").to_string(), r.text.as_str()));
            let writing = query::agent(app).writes_recap_of(&wt);
            worktree_foot(recap, writing, t, w)
        }
        None if tree.worktree_view => Vec::new(),
        None => tree_foot(&info::names(app).agent, (tree.about, &tree.rules), t, w),
    };
    let rows = tree.rows;
    let foot_h = if foot.is_empty() {
        0
    } else {
        foot.len() as u16 + 1
    };
    let [head, tools, body, foot_area] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Min(1),
        Constraint::Length(foot_h),
    ])
    .areas(inner);
    TreePlan {
        inner,
        head,
        tools,
        body,
        foot_area,
        foot,
        rows,
    }
}

pub(in crate::core) fn draw_tree(f: &mut Frame, app: &App, fr: &mut Cache, t: &Theme, area: Rect) {
    fr.tree_rows.clear();
    fr.tree_fold.clear();
    fr.tree_moves.clear();
    f.render_widget(Block::new().style(Style::new().bg(t.panel)), area);
    draw_tree_body(f, app, fr, t, tree_plan(app, area));
    super::tree_strip::draw_strip(f, app, fr, t, area);
}

/// The head, the rows, and the bottom of the tree.
fn draw_tree_body(f: &mut Frame, app: &App, fr: &mut Cache, t: &Theme, plan: TreePlan) {
    let TreePlan {
        inner,
        head,
        tools,
        body,
        foot_area,
        foot,
        rows,
    } = plan;
    let tree = query::docs(app).tree_view();
    let w = inner.width as usize;
    let dim = Style::new().fg(t.dim);
    if !foot.is_empty() {
        let mut lines = vec![Line::styled("─".repeat(w), Style::new().fg(t.line))];
        lines.extend(foot);
        f.render_widget(Paragraph::new(lines), foot_area);
    }
    match head_filter(app, &tree, t, rows.len()) {
        Some(filter) => draw_filter(f, fr, t, head, filter),
        None => draw_head(f, fr, t, head, head_names(app, &tree)),
    }
    // FILES-77: the Notes view has no folders to open.
    if tree.filter.is_none() && tree.view != View::Notes {
        fold_buttons(
            f,
            fr,
            t,
            Rect {
                x: tools.right().saturating_sub(7),
                width: 7,
                ..tools
            },
        );
    }

    if rows.is_empty() && tree.filter.is_some_and(|q| !q.trim().is_empty()) {
        f.render_widget(
            Paragraph::new(Line::styled(" No file name matches.", dim)),
            body,
        );
        return;
    }
    if rows.is_empty() {
        let msg = empty_text(app, &tree);
        f.render_widget(
            Paragraph::new(markdown::wrap(
                vec![Span::styled(msg, dim)],
                w.saturating_sub(1),
                " ",
                " ",
            )),
            body,
        );
        return;
    }
    // `update` kept the selection in the rows, and in the view (LAYOUT-3).
    let change = |rel: &Path| change_of(&tree, rel);
    let of = RowsOf {
        scroll: tree.scroll,
        sel: tree.sel,
        current: tree.current.as_deref(),
        focused: query::focus(app) == Focus::Tree,
        deleted: tree.deleted,
        marked: query::docs(app).library_view().marked,
        extensions: tree.extensions,
        notes: tree.view == View::Notes,
        change: &change,
    };
    draw_rows(f, fr, t, &rows, (inner, body), &of);
}

/// The text of the tree without rows, in its view.
fn empty_text(app: &App, tree: &TreeView) -> String {
    match tree.view {
        // FILES-79: the walk of the text files runs on a thread.
        View::Text | View::Worktree if tree.walking => "Reading the files…".to_string(),
        View::Text => "No text files.".to_string(),
        View::Docs => format!(
            "No .md files under a docs folder.{}",
            query::key(app, Pane::Tree, "view")
                .map(|k| format!(" Press {k} to show all."))
                .unwrap_or_default()
        ),
        View::Structure => {
            "No main materials. Mark entries with main = true in project-structure.toml."
                .to_string()
        }
        // SESSIONS-23: agent session 0 works in the main checkout.
        View::Worktree if tree.main_checkout => {
            "Agent session 0 works in the main checkout: it has no worktree.".to_string()
        }
        // FILES-31: the agent makes its worktree when it changes code the first time.
        View::Worktree | View::WorktreeChanged if tree.changes_dir.is_none() => {
            let n = query::state(app).session;
            format!(
                "Agent session {n} has no worktree yet: .worktrees/{n} comes when its agent changes code."
            )
        }
        View::Worktree => "No text files in the worktree.".to_string(),
        // ADR 0009: git reads the changes on a thread, and its error shows.
        View::WorktreeChanged if let Some(e) = tree.error => {
            format!("Cannot read the changes: {e}")
        }
        View::WorktreeChanged if tree.scanning => format!(
            "Reading the changes against {}…",
            tree.base.unwrap_or("the base")
        ),
        View::WorktreeChanged => format!("No changes against {}.", tree.base.unwrap_or("the base")),
        // NOTE-36: the notes are not read yet.
        View::Notes if info::waits_for_notes(app) => "Reading the notes…".to_string(),
        View::Notes => format!(
            "No notes yet.{}",
            query::key(app, Pane::Tree, "new_note")
                .map(|k| format!(" Press {k}."))
                .unwrap_or_default()
        ),
    }
}

/// The file name filter in the head while it is on: its text and cursor, its spans, `[.*]` and
/// whether the pattern is valid, and the count of the rows or the key that opens.
fn head_filter(app: &App, tree: &TreeView, t: &Theme, n: usize) -> Option<FilterOf> {
    let q = tree.filter?;
    let count = if q.trim().is_empty() {
        format!(
            "{}esc",
            query::key_hint(app, Pane::List, "open", " open · ")
        )
    } else {
        format!("{n} · esc")
    };
    Some(FilterOf {
        text: q.text().to_string(),
        cursor: q.cursor_width(),
        spans: super::field::spans(q, Style::new().fg(t.fg), Style::new().fg(t.fg).bg(t.sel)),
        count,
        regex: tree.regex,
        bad: tree.regex && regex::Regex::new(q).is_err(),
        focused: query::focus(app) == Focus::Tree,
    })
}

/// The names of the head: the project and the view, with the key of the next view.
fn head_names(app: &App, tree: &TreeView) -> HeadNames {
    let label = match tree.project {
        Some((name, main)) => format!("{} · {main}", name.to_uppercase()),
        None => format!("FILES · {}", tree.files.len()),
    };
    let key = format!(" · {}", query::key_text(app, Pane::Tree, "view"));
    HeadNames {
        label,
        name: view_name(tree),
        key,
        changed: tree.changes_shown.is_some(),
        armed: info::base_armed(app),
    }
}

/// The name of the view in the head of the tree; the worktree changed view names its base
/// (FILES-96).
fn view_name(tree: &TreeView) -> String {
    match tree.base.filter(|_| tree.view == View::WorktreeChanged) {
        Some(base) => format!("{} vs {base}", tree.label),
        None => tree.label.to_string(),
    }
}

/// Under the head, on the right: `[+]` opens every folder, `[-]` closes every folder (FILES-57).
fn fold_buttons(f: &mut Frame, fr: &mut Cache, t: &Theme, area: Rect) {
    let style = Style::new().fg(t.dim);
    for (i, (label, open)) in [("[+]", true), ("[-]", false)].into_iter().enumerate() {
        let r = Rect {
            x: area.x + 4 * i as u16,
            width: 3,
            ..area
        };
        f.render_widget(Paragraph::new(Line::styled(label, style)), r);
        fr.tree_fold.push((r, open));
    }
}

/// The letter of the change of the file `rel` of the worktree changed view, the place that its
/// move leads to, and the text and the button of that move (FILES-83 to FILES-85).
fn change_of(tree: &TreeView, rel: &Path) -> Option<Change> {
    let change = tree.changes.get(rel)?;
    let short = |p: &PathBuf| {
        tree.worktree
            .as_ref()
            .and_then(|wt| p.strip_prefix(wt).ok())
            .unwrap_or(p)
            .display()
            .to_string()
    };
    Some(match (&change.to, &change.from) {
        (Some(to), _) => (change.letter, Some(to.clone()), format!(" → {}", short(to))),
        (None, Some(from)) => (change.letter, Some(from.clone()), String::new()),
        (None, None) => (change.letter, None, String::new()),
    })
}
