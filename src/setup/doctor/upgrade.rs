//! Versions and upgrades: from GitHub or from a local clone.
use super::{BTreeMap, Build, HTTPS_REPO, Out, Path, PathBuf, SSH_REPO, UPDATE_EVERY, after_upgrade, config, run};

/// The commit this binary was built from: put in by build.rs, else the one
/// `cargo install --git` recorded.
pub fn installed_commit() -> Option<String> {
    if let Some(c) = option_env!("ZENDO_COMMIT") {
        return Some(c.to_string());
    }
    recorded_commit()
}

pub(super) fn built_dirty() -> bool {
    option_env!("ZENDO_DIRTY") == Some("1")
}

/// A folder is the zendo repository: a git work tree with the zendo package and its mock agent.
pub fn is_zendo_repo(dir: &Path) -> bool {
    let cargo = std::fs::read_to_string(dir.join("Cargo.toml")).unwrap_or_default();
    crate::repo::is_repo(dir) && cargo.lines().any(|l| l.trim() == "name = \"zendo\"") && (dir.join("src/bin/zendo-mock-agent/main.rs").exists() || dir.join("src/bin/zendo-mock-agent.rs").exists())
}

/// The clone this binary was built from, when it was built from your own copy
/// (not from cargo's checkout of GitHub) and the copy is still there.
pub fn local_clone() -> Option<PathBuf> {
    let src = PathBuf::from(option_env!("ZENDO_SRC")?);
    let from_cargo = src.components().any(|c| c.as_os_str() == "checkouts") && src.to_string_lossy().contains(".cargo");
    (!from_cargo && is_zendo_repo(&src)).then_some(src)
}

pub(super) fn recorded_commit() -> Option<String> {
    let home = std::env::var_os("CARGO_HOME").map(PathBuf::from).or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cargo")))?;
    let roots = [std::env::var_os("CARGO_INSTALL_ROOT").map(PathBuf::from), Some(home)];
    for root in roots.into_iter().flatten() {
        let Ok(text) = std::fs::read_to_string(root.join(".crates2.json")) else { continue };
        let Ok(j) = serde_json::from_str::<serde_json::Value>(&text) else { continue };
        for key in j["installs"].as_object().into_iter().flat_map(|m| m.keys()) {
            if let Some(src) = key.strip_prefix("zendo ")
                && let Some(sha) = src.rsplit('#').next().filter(|_| src.contains("#")) {
                    return Some(sha.trim_end_matches(')').to_string());
                }
        }
    }
    None
}

/// A program of the upgrade starts in the data folder of zendo: git and cargo take settings from
/// the folder where they start, and the folder of the user can be one that the user does not
/// trust (CMD-22).
pub(super) fn in_data_dir(mut c: std::process::Command) -> std::process::Command {
    let dir = config::data_dir();
    let _ = std::fs::create_dir_all(&dir);
    c.current_dir(dir);
    c
}

/// The arguments of git for the newest commit of `repo`, from the data folder of zendo (CMD-22).
pub(super) fn ls_remote(repo: &str) -> Vec<String> {
    let dir = config::data_dir();
    let _ = std::fs::create_dir_all(&dir);
    ["-C", &dir.display().to_string(), "ls-remote", repo, "refs/heads/main"].map(str::to_string).to_vec()
}

pub(super) async fn remote_head(repo: &str, env: &BTreeMap<String, String>, secs: u64) -> Option<String> {
    let args = ls_remote(repo);
    let (ok, out) = run("git", &args.iter().map(String::as_str).collect::<Vec<_>>(), env, secs).await?;
    ok.then(|| out.split_whitespace().next().map(str::to_string)).flatten()
}

pub(super) fn same_commit(a: &str, b: &str) -> bool {
    !a.is_empty() && !b.is_empty() && (a.starts_with(b) || b.starts_with(a))
}

pub(super) fn repos() -> Vec<String> {
    match std::env::var("ZENDO_REPO") {
        Ok(r) => vec![r],
        Err(_) => vec![HTTPS_REPO.into(), SSH_REPO.into()],
    }
}

/// Git and cargo settings for builds from GitHub: no prompts, a kept build folder.
pub(super) fn git_env() -> BTreeMap<String, String> {
    let mut env = BTreeMap::new();
    env.insert("CARGO_NET_GIT_FETCH_WITH_CLI".to_string(), "true".to_string());
    if std::env::var("CARGO_TARGET_DIR").is_err() {
        env.insert("CARGO_TARGET_DIR".into(), config::build_dir().display().to_string());
    }
    env.insert("GIT_TERMINAL_PROMPT".to_string(), "0".to_string());
    if std::env::var("GIT_SSH_COMMAND").is_err() {
        // No new host key without the user (ADR 0023): an unknown GitHub host fails, and HTTPS goes
        // first anyway.
        env.insert("GIT_SSH_COMMAND".into(), "ssh -o BatchMode=yes -o ConnectTimeout=5".into());
    }
    env
}

/// `zendo --version`: the version, the commit, uncommitted changes, and the local copy it came from.
pub fn version_line() -> String {
    version_line_in(&std::env::var("HOME").unwrap_or_default())
}

/// The version line for the home folder `home`, which shows as `~`.
pub(super) fn version_line_in(home: &str) -> String {
    let Some(c) = installed_commit() else { return format!("zendo {}", env!("CARGO_PKG_VERSION")) };
    let mut parts = vec![c[..7.min(c.len())].to_string()];
    if built_dirty() {
        parts[0].push_str("+changes");
    }
    if let Some(src) = local_clone() {
        let shown = src.display().to_string();
        let shown = match shown.strip_prefix(home).filter(|_| !home.is_empty()) {
            Some(rest) => format!("~{rest}"),
            None => shown,
        };
        parts.push(format!("local: {shown}"));
    }
    format!("zendo {} ({})", env!("CARGO_PKG_VERSION"), parts.join(", "))
}

/// The version for the help: only the version, and the details of `version_line` only for a build
/// with uncommitted changes (PANES-31).
pub fn help_version() -> String {
    help_version_for(built_dirty(), &std::env::var("HOME").unwrap_or_default())
}

pub(super) fn help_version_for(dirty: bool, home: &str) -> String {
    if dirty { version_line_in(home) } else { format!("zendo {}", env!("CARGO_PKG_VERSION")) }
}

/// For a build from your clone: the clone has `head` and it is in the history of the build.
pub(super) fn clone_has(src: &Path, head: &str, built: &str) -> bool {
    let ok = |args: &[&str]| std::process::Command::new("git").arg("-C").arg(src).args(args).output().is_ok_and(|o| o.status.success());
    ok(&["cat-file", "-e", &format!("{head}^{{commit}}")]) && ok(&["merge-base", "--is-ancestor", head, built])
}

/// The answer of the last check while it is younger than `UPDATE_EVERY`: the head of main, or
/// `None` when GitHub did not answer. `None` outside: time to ask GitHub (CMD-20).
pub(super) fn cached_head(cached: Option<(u64, String)>, now: u64) -> Option<Option<String>> {
    let (_, head) = cached.filter(|(at, _)| now.saturating_sub(*at) < UPDATE_EVERY.as_secs())?;
    Some(Some(head).filter(|h| !h.is_empty()))
}

/// The head of main on GitHub, from the first repository that answers within 5 s.
async fn github_head() -> Option<String> {
    let env = git_env();
    for r in repos() {
        if let Some(h) = remote_head(&r, &env, 5).await {
            return Some(h);
        }
    }
    None
}

/// On start: is there a newer commit on main? Asks GitHub at most once a day and never waits longer
/// than 5 s; until the next day, the answer of that check holds, also when GitHub did not answer
/// (CMD-4, CMD-20). `None` for builds not installed from git, and for a release build (CMD-34).
pub async fn update_available() -> Option<String> {
    if std::env::var("ZENDO_NO_UPDATE_CHECK").is_ok() || crate::setup::exe::release_build() {
        return None;
    }
    let mine = installed_commit()?;
    let cache = config::data_dir().join("update.json");
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok()?.as_secs();
    let cached: Option<(u64, String)> = std::fs::read_to_string(&cache)
        .ok()
        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
        .and_then(|j| Some((j["checked"].as_u64()?, j["head"].as_str()?.to_string())));
    let head = match cached_head(cached, now) {
        Some(head) => head?,
        None => {
            let fresh = github_head().await;
            let _ = std::fs::create_dir_all(config::data_dir());
            let _ = std::fs::write(&cache, serde_json::json!({ "checked": now, "head": fresh.clone().unwrap_or_default() }).to_string());
            fresh?
        }
    };
    if same_commit(&mine, &head) {
        return None;
    }
    // Built from your clone, and main is already in it (you may be ahead): nothing to suggest.
    if let Some(src) = local_clone()
        && clone_has(&src, &head, &mine) {
            return None;
        }
    Some(head[..7.min(head.len())].to_string())
}

/// What the new program runs after an upgrade, to bring the state to its version (CMD-8).
pub(super) const AFTER_UPGRADE: [&str; 2] = ["doctor", "--fix"];

/// Built from your clone: pull it (fast-forward only) and build it again.
pub(super) async fn upgrade_clone(src: &Path, force: bool, terminal: bool, o: &mut Out) -> bool {
    let exe = crate::setup::exe::exe().unwrap_or_else(|| PathBuf::from("zendo"));
    let env = git_env();
    let git = |args: &[&str]| std::process::Command::new("git").arg("-C").arg(src).args(args).envs(&env).output();
    o.ok("clone", src.display().to_string());
    match git(&["pull", "--ff-only", "--quiet"]) {
        Ok(out) if out.status.success() => {}
        Ok(out) => {
            o.fail("pull", "git pull --ff-only did not work in your clone");
            o.more(String::from_utf8_lossy(&out.stderr).trim());
            o.hint("Commit or stash your changes, or pull by hand; then run `zendo upgrade` again.");
            return false;
        }
        Err(e) => {
            o.fail("git", format!("cannot run git: {e}"));
            return false;
        }
    }
    let head = git(&["rev-parse", "HEAD"]).ok().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default();
    let dirty = git(&["status", "--porcelain", "--untracked-files=no"]).is_ok_and(|o| !o.stdout.is_empty());
    let built = installed_commit().unwrap_or_default();
    if !force && !dirty && !built_dirty() && same_commit(&built, &head) {
        o.ok("latest", format!("your clone is at {} and zendo is built from it", &head[..7.min(head.len())]));
        return true;
    }
    println!("  building your clone… (a few minutes the first time, faster after that)\n");
    let status = in_data_dir(std::process::Command::new("cargo"))
        .args(["install", "--path"])
        .arg(src)
        .args(["--locked", "--force"])
        .envs(&env)
        .status();
    println!();
    if !status.is_ok_and(|s| s.success()) {
        o.fail("build", "cargo install failed; see the output above");
        return false;
    }
    let _ = std::fs::remove_file(config::data_dir().join("update.json"));
    let new = std::process::Command::new(&exe).arg("--version").output().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default();
    o.ok("upgraded", new);
    after_upgrade(&exe, terminal).status().is_ok_and(|s| s.success())
}

/// `zendo upgrade`: build the latest `main` from GitHub when it is newer, then run `zendo doctor --fix`.
/// A development build does not upgrade (CMD-29), and a release build gives the line of install.sh
/// (CMD-35). With `terminal`, `zendo doctor --fix` gets the terminal of the upgrade and asks there
/// (CMD-30); else it gets no input and skips its questions, as after the upgrade of the top bar (CMD-31).
pub async fn upgrade(force: bool, build: Build, terminal: bool) -> bool {
    let mut o = Out::new();
    o.head("zendo upgrade");
    o.ok("installed", version_line());
    if let Some(done) = super::release::instead_of_upgrade(build, &mut o) {
        return done;
    }
    // Built from your clone: the clone pulls from its own origin.
    if let Some(src) = local_clone() {
        return upgrade_clone(&src, force, terminal, &mut o).await;
    }
    let repos = repos();
    // Take the path now: after cargo replaces the file, Linux reports it as "… (deleted)".
    let exe = crate::setup::exe::exe().unwrap_or_else(|| PathBuf::from("zendo"));
    let env = git_env();

    // Find a repo URL that works, and the newest commit on main.
    let mut source = None;
    for r in &repos {
        if let Some(sha) = remote_head(r, &env, 60).await {
            source = Some((r.clone(), sha));
            break;
        }
    }
    let Some((repo, head)) = source else {
        o.fail("github", "cannot reach the zendo repository");
        o.hint("Check your SSH key (`ssh -T git@github.com`) or run `gh auth setup-git`.");
        return false;
    };
    let mine = installed_commit();
    if !force && mine.as_deref().is_some_and(|m| same_commit(m, &head)) {
        o.ok("latest", format!("you have the newest main ({})", &head[..7.min(head.len())]));
        return true;
    }
    o.ok("main", format!("{} · {}", &head[..7.min(head.len())], repo));

    println!("  building… (a few minutes the first time, faster after that)\n");
    let status = in_data_dir(std::process::Command::new("cargo"))
        .args(["install", "--git", &repo, "--locked", "--force", "zendo"])
        .envs(&env)
        .status();
    println!();
    match status {
        Ok(s) if s.success() => {}
        Ok(_) => {
            o.fail("build", "cargo install failed; see the output above");
            return false;
        }
        Err(e) => {
            o.fail("cargo", format!("cannot run cargo: {e}"));
            o.hint("Install Rust from https://rustup.rs");
            return false;
        }
    }
    // The new binary has the same path; let it check the rest.
    let new = std::process::Command::new(&exe).arg("--version").output().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default();
    let _ = std::fs::remove_file(config::data_dir().join("update.json"));
    o.ok("upgraded", format!("zendo {} → {}", env!("CARGO_PKG_VERSION"), new.trim_start_matches("zendo ")));
    after_upgrade(&exe, terminal).status().is_ok_and(|s| s.success())
}
