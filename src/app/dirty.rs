//! Changes that are not committed: closing a fork or starting a new thread with them asks first,
//! with a second press within a few seconds (FORK-19, HISTORY-12).
use super::*;

/// The time in which the second press confirms.
const CONFIRM: Duration = Duration::from_secs(5);

/// The checkout at `dir` has changes of its files that are not committed; false when `dir` is no
/// checkout or git cannot say. A new file that git does not track does not count: a new thread or
/// the close of a fork leaves it where it is.
pub fn uncommitted(dir: &Path) -> bool {
    // A folder that is not a checkout of its own would show the changes of the checkout above it.
    if !dir.join(".git").exists() {
        return false;
    }
    std::process::Command::new("git")
        .args(["status", "--porcelain", "--untracked-files=no"])
        .current_dir(dir)
        .stderr(std::process::Stdio::null())
        .output()
        .is_ok_and(|o| o.status.success() && !o.stdout.is_empty())
}

impl App {
    /// The checkout of agent session `n`: the main checkout for session 0, else its worktree.
    pub(crate) fn checkout_of(&self, n: usize) -> PathBuf {
        if n == 0 { self.cfg.root.clone() } else { self.cfg.root.join(".worktrees").join(crate::board::ids::show(n)) }
    }

    /// True when `what` may go on: the checkout `dir` has no changes that are not committed, or the
    /// user did the same `what` again within a few seconds. Else the user hears why.
    pub(crate) fn confirm_dirty(&mut self, what: &str, dir: &Path) -> bool {
        let again = self.sides.confirm.take().is_some_and(|(w, at)| w == what && at.elapsed() < CONFIRM);
        if again || !uncommitted(dir) {
            return true;
        }
        self.sides.confirm = Some((what.to_string(), Instant::now()));
        self.flash(format!("{} has changes that are not committed: do it again within {} s to go on", self.rel_or(dir), CONFIRM.as_secs()));
        false
    }

    /// `dir` as the user knows it: relative to the repository, or the main checkout.
    fn rel_or(&self, dir: &Path) -> String {
        match dir.strip_prefix(&self.cfg.root) {
            Ok(r) if !r.as_os_str().is_empty() => format!("`{}`", r.display()),
            _ => "the main checkout".into(),
        }
    }
}
