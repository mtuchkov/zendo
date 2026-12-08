//! Git for the notes repo: no prompts, a time limit, pull and push.
use super::*;

pub fn is_work_tree(dir: &Path) -> bool {
    git(dir, &["rev-parse", "--is-inside-work-tree"], Duration::from_secs(5)).is_ok_and(|o| o == "true")
}

/// Run git in `repo` with no prompts, and kill it after `limit`: its output, trimmed.
pub fn git(repo: &Path, args: &[&str], limit: Duration) -> Result<String, String> {
    run(repo, args, limit).map(|out| String::from_utf8_lossy(&out).trim().to_string())
}

/// Run git in `repo` with no prompts, and kill it after `limit`: its output as git gives it.
/// Threads read its output while it runs: an output larger than the pipe buffer would else block
/// git until the limit. A git that fails with no message says how it ended (FAIL-6).
pub(super) fn run<S: AsRef<OsStr>>(repo: &Path, args: &[S], limit: Duration) -> Result<Vec<u8>, String> {
    fed(repo, args, None, limit)
}

/// As `run`, with `input` on the standard input of git: no list of paths goes on the command line
/// (B4B-12).
pub(super) fn fed<S: AsRef<OsStr>>(repo: &Path, args: &[S], input: Option<Vec<u8>>, limit: Duration) -> Result<Vec<u8>, String> {
    let mut child = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(args)
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_SSH_COMMAND", std::env::var("GIT_SSH_COMMAND").unwrap_or_else(|_| "ssh -o BatchMode=yes -o ConnectTimeout=5".into()))
        .stdin(if input.is_some() { Stdio::piped() } else { Stdio::null() })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("git: {e}"))?;
    if let (Some(bytes), Some(mut pipe)) = (input, child.stdin.take()) {
        std::thread::spawn(move || std::io::Write::write_all(&mut pipe, &bytes));
    }
    let name = args.iter().map(|a| a.as_ref().to_string_lossy()).find(|a| !a.starts_with('-')).unwrap_or_default();
    let (stdout, stderr) = (drain(child.stdout.take()), drain(child.stderr.take()));
    let end = Instant::now() + limit;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if Instant::now() >= end => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("git {name} took more than {} s", limit.as_secs()));
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(10)),
            Err(e) => return Err(e.to_string()),
        }
    };
    let bytes = |h: std::thread::JoinHandle<Vec<u8>>| h.join().unwrap_or_default();
    if status.success() {
        return Ok(bytes(stdout));
    }
    match first_line(String::from_utf8_lossy(&bytes(stderr)).trim()) {
        e if e.is_empty() => Err(format!("git {name} ended with {status}")),
        e => Err(e),
    }
}

/// A thread that reads `pipe` to its end.
fn drain(pipe: Option<impl std::io::Read + Send + 'static>) -> std::thread::JoinHandle<Vec<u8>> {
    std::thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(mut p) = pipe {
            let _ = p.read_to_end(&mut buf);
        }
        buf
    })
}

pub(super) fn first_line(s: &str) -> String {
    s.lines().find(|l| !l.trim().is_empty() && !l.starts_with("hint:")).unwrap_or(s).to_string()
}

#[derive(Clone, Debug, PartialEq)]
pub enum State {
    /// Nothing pushed yet in this run.
    Starting,
    /// Everything is pushed.
    Synced,
    /// Commits wait for the network.
    Offline(String),
    /// No remote: commits stay local.
    Local,
    /// `git pull --rebase` had a conflict. Sync stopped; the files are as they were.
    Conflict(String),
    /// Another git problem.
    Failed(String),
    /// At exit, another zendo held the sync lock: this folder syncs at the next start.
    Busy(String),
}

impl State {
    pub fn label(&self) -> Option<String> {
        match self {
            State::Starting | State::Synced => None,
            State::Offline(_) => Some("notes: offline, will sync".into()),
            State::Local => Some("notes: no remote, local only".into()),
            State::Conflict(e) => Some(format!("notes: sync stopped (conflict): {e}")),
            State::Failed(e) => Some(format!("notes: {e}")),
            State::Busy(who) => Some(format!("notes: another zendo ({who}) syncs now; this folder syncs at the next start")),
        }
    }
}

/// Pull with rebase, then push, with the lock files of zendo of the user (`atomic::user_locks`).
pub fn pull_push(repo: &Path) -> State {
    pull_push_in(repo, &crate::atomic::user_locks())
}

/// Pull with rebase, then push. The pull runs in the stage of the sync, and zendo lands what it
/// brought in the notes under the lock files in `locks` (`land`): no git reads or writes a note.
/// A conflict aborts the rebase and stops, and the notes stay as they are (NOTESREP-3).
pub fn pull_push_in(repo: &Path, locks: &Path) -> State {
    let net = Duration::from_secs(30);
    if git(repo, &["remote"], Duration::from_secs(5)).is_ok_and(|r| r.is_empty()) {
        return State::Local;
    }
    // `symbolic-ref` also names the branch of a repo without commits.
    let branch = git(repo, &["symbolic-ref", "--short", "HEAD"], Duration::from_secs(5)).unwrap_or_else(|_| "main".into());
    // Empty output: the remote does not have the branch yet (a new notes repo).
    let heads = match git(repo, &["ls-remote", "--heads", "origin", &branch], net) {
        Ok(h) => h,
        Err(e) => return State::Offline(e),
    };
    if !heads.is_empty()
        && let Err(state) = pull(repo, locks, &branch) {
            return state;
        }
    if git(repo, &["rev-parse", "-q", "--verify", "HEAD"], Duration::from_secs(5)).is_err() {
        return State::Synced; // no commits yet: nothing to push
    }
    match git(repo, &["push", "-q", "-u", "origin", &branch], net) {
        Ok(_) => State::Synced,
        Err(e) => State::Offline(e),
    }
}

/// The pull into the stage, and the notes get what it brought.
fn pull(repo: &Path, locks: &Path, branch: &str) -> Result<(), State> {
    let stage = Stage::of(repo).map_err(State::Failed)?;
    stage.follow().map_err(State::Failed)?;
    stage.settle(locks)?;
    if let Err(e) = stage.run_for(&["pull", "-q", "--rebase", "--autostash", "origin", branch], Duration::from_secs(30)) {
        if repo.join(".git/rebase-merge").exists() || repo.join(".git/rebase-apply").exists() {
            // The notes that both sides changed, for the status (NOTESREP-3).
            let both = stage.git(&["diff", "--name-only", "--diff-filter=U"]).map(|o| String::from_utf8_lossy(&o).lines().collect::<Vec<_>>().join(", "));
            let _ = stage.git(&["rebase", "--abort"]);
            return Err(State::Conflict(both.ok().filter(|b| !b.is_empty()).map_or(e, |b| format!("{b} changed here and on another machine: pull and merge them in the notes repo"))));
        }
        return Err(State::Offline(e));
    }
    stage.settle(locks)
}

/// True when the branch has commits that the remote does not have, or no upstream yet.
pub(super) fn ahead(repo: &Path) -> bool {
    match git(repo, &["rev-list", "--count", "@{u}..HEAD"], Duration::from_secs(5)) {
        Ok(n) => n != "0",
        Err(_) => git(repo, &["rev-parse", "HEAD"], Duration::from_secs(5)).is_ok(),
    }
}

#[cfg(test)]
#[path = "git_tests.rs"]
mod tests;
