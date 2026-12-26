//! What the delta compares the note with, and the name of it at the top of the pane (WORK-15,
//! WORK-17).
use super::{Base, Work};
use crate::core::shared::tree::base::BaseSaid;

/// The label, the text and the identity of a base of the delta; no text: the read of the base
/// waits.
type BaseOf<'a> = (String, Option<&'a str>, u64);

impl Work {
    /// What the delta of `rel` compares with: a label, and the identity of the text, which is no
    /// hash of it (BUDGET-1). `visit` is the last visit that counted, when the state of the parent
    /// keeps one: its label, the identity of its text, and its text; `worktree` the name of the base
    /// of the worktree of the checkout of `rel`.
    pub fn base_label(
        &self,
        rel: &str,
        visit: Option<(String, u64, &str)>,
        worktree: Option<String>,
    ) -> (String, u64) {
        let (label, _, id) = self.base_of(rel, visit, worktree);
        (label, id)
    }

    /// What the delta of `rel` compares with, as `base_label` names it, and its text; no text: the
    /// read of the base waits.
    pub fn base_with_text(
        &self,
        rel: &str,
        visit: Option<(String, u64, &str)>,
        worktree: Option<String>,
    ) -> (String, Option<String>) {
        let (label, text, _) = self.base_of(rel, visit, worktree);
        (label, text.map(str::to_string))
    }

    fn base_of<'a>(
        &'a self,
        rel: &str,
        visit: Option<(String, u64, &'a str)>,
        worktree: Option<String>,
    ) -> BaseOf<'a> {
        if self.delta_base == Base::LastVisit
            && let Some((label, id, text)) = visit
        {
            return (label, Some(text), id);
        }
        let said = self.head_said(rel);
        let name = said.and_then(|s| s.base.clone()).or(worktree);
        let (label, text) = base_text(
            label_of(self.delta_base, name, said),
            self.head_of(rel),
            said,
        );
        (label, text, self.head_reads)
    }
}

/// The label and the text of the base: a file that the base does not have is a new file; a read
/// that failed gives the note against itself, and no new file (WORK-17). No text yet: none.
pub(super) fn base_text<'a>(
    label: String,
    text: Option<&'a Option<String>>,
    said: Option<&BaseSaid>,
) -> (String, Option<&'a str>) {
    match text {
        Some(Some(text)) => (label, Some(text)),
        Some(None) if said.is_some_and(|s| s.unread.is_some()) => (label, None),
        Some(None) => (format!("{label} · new file"), Some("")),
        None => (label, None),
    }
}

/// The label of the base `base`, with the name of the base of the worktree `name`: a base that
/// was not read says why, for every base; with no base of the worktree to find, git HEAD and why
/// (WORK-15, WORK-17).
pub(super) fn label_of(base: Base, name: Option<String>, said: Option<&BaseSaid>) -> String {
    let shown = match base {
        Base::LastVisit | Base::GitHead => "git HEAD".to_string(),
        Base::Worktree => {
            name.map_or_else(|| "worktree base".into(), |n| format!("worktree base {n}"))
        }
        other => other.name().to_string(),
    };
    let why = (
        said.and_then(|s| s.unread.as_deref()),
        said.and_then(|s| s.missing.as_deref()),
    );
    match (base, why) {
        (_, (Some(why), _)) => format!("vs {shown} · not read: {why}"),
        (Base::LastVisit, _) => "vs git HEAD (no visit saved yet)".into(),
        (Base::Worktree, (_, Some(why))) => format!("vs git HEAD (no worktree base: {why})"),
        _ => format!("vs {shown}"),
    }
}
