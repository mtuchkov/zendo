//! The repository file `zendo.toml` and the overrides files of the user over it
//! (docs/zendo/repo-config.md, docs/zendo/repo-consent.md): what the layers of a run read besides
//! the config, the records of the consent, and `ignore_repo`.

use super::read::{Problem, Raw, read_raw};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::fs;
use std::io::ErrorKind;

/// The name of the repository file at the root of the main checkout (REPO-1).
pub const FILE: &str = "zendo.toml";

/// The largest repository file that zendo reads: a larger one is no file of settings (FAIL-1).
pub const LARGEST: u64 = 1 << 20;

/// The setting of the files of the user that drops settings of the repository file (REPO-2).
pub const IGNORE: &str = "ignore_repo";

/// What the layers of a run read besides the config file (REPO-1).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sources {
    /// The profile of the run: its profile file and its overrides file apply (PROFILE-11, REPO-1).
    pub profile: Option<String>,
    /// The repository of the run, while its location is trusted (TRUST-1, REPO-6).
    pub repo: Option<RepoFile>,
}

impl Sources {
    /// The layers of the profile `name`, without a repository file.
    pub fn of_profile(name: Option<&str>) -> Self {
        Self { profile: name.map(str::to_string), repo: None }
    }
}

/// The repository file of a trusted location, and whose consent counts (REPO-6, TRUST-9).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RepoFile {
    /// The root of the main checkout: the file is there, also for a worktree (REPO-1).
    pub root: PathBuf,
    /// The home folder, for `~` in the folders of the records.
    pub home: PathBuf,
    /// The user whose records count; without a name, no record counts (TRUST-9).
    pub user: Option<String>,
    /// The hashes of the content that the user allowed with `y` in this run (REPO-5, REPO-14).
    pub allowed: Vec<String>,
}

impl RepoFile {
    pub fn path(&self) -> PathBuf {
        self.root.join(FILE)
    }
}

/// What the run did with the repository file (REPO-5, REPO-6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Use {
    /// The settings of the file are a layer of the run.
    Used,
    /// `ignore_repo = true`, or an error in `ignore_repo`, takes nothing from it (REPO-2, REPO-10).
    Ignored,
    /// The user answered `never` for the folder.
    Never,
    /// The content with this hash has no consent of the user: the question of REPO-5 asks.
    Unknown(String),
    /// There is no repository file.
    Absent,
    /// zendo cannot read the file, or it is no file of settings; the run names it (FAIL-1).
    Unread,
}

/// One record of `repo_consents`: the folder, the hash of the content of its repository file, the
/// user, the time, and the answer, `y` or `never` (REPO-5, TRUST-9).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Consent {
    Record {
        dir: String,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        hash: String,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        user: String,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        since: String,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        answer: String,
        /// The keys that zendo does not know: they stay in the file.
        #[serde(flatten)]
        rest: BTreeMap<String, toml::Value>,
    },
    /// An entry that is no record: it gives no consent, and stays in the file.
    Other(toml::Value),
}

/// The hash of the content of a repository file, as a record keeps it.
pub fn hash(bytes: &[u8]) -> String {
    use sha2::Digest;
    format!("sha256:{:x}", sha2::Sha256::digest(bytes))
}

/// What the records `consents` and the answers of the run say about the repository file of `repo`
/// with the hash `hash`: a record `never` of the user wins, then a record `y` of the user for the
/// hash, or an answer `y` of this run (REPO-6). A record of another user, or with an error, says
/// nothing.
pub(super) fn consent(consents: &[Consent], repo: &RepoFile, hash: &str) -> Use {
    let user = repo.user.as_deref().filter(|u| !u.is_empty());
    let root = super::trust::real(&repo.root);
    let at_root = |dir: &str| {
        let dir = super::agent_env::expand(dir, &repo.home);
        dir.is_absolute() && super::trust::real(&dir) == root
    };
    let mine = |c: &&Consent| match c {
        Consent::Record { dir, user: u, .. } => user == Some(u.as_str()) && at_root(dir),
        Consent::Other(_) => false,
    };
    let answers: Vec<(&str, &str)> = consents.iter().filter(mine).filter_map(|c| if let Consent::Record { answer, hash, .. } = c { Some((answer.as_str(), hash.as_str())) } else { None }).collect();
    if answers.iter().any(|(a, _)| *a == "never") {
        return Use::Never;
    }
    let yes = answers.iter().any(|(a, h)| *a == "y" && *h == hash) || repo.allowed.iter().any(|h| h == hash);
    if yes { Use::Used } else { Use::Unknown(hash.to_string()) }
}

/// What is wrong with the record `c`: it gives no consent (REPO-6, TRUST-9).
pub fn odd(c: &Consent) -> Option<String> {
    let (dir, why) = match c {
        Consent::Other(v) => return Some(format!("repo_consents: `{v}` is no record, so it gives no consent")),
        Consent::Record { dir, .. } if !dir.starts_with('~') && !Path::new(dir).is_absolute() => (dir, "is no full path".to_string()),
        Consent::Record { dir, user, .. } if user.is_empty() => (dir, "has no user".to_string()),
        Consent::Record { dir, answer, .. } if answer != "y" && answer != "never" => (dir, format!("has the answer `{answer}`, not y or never")),
        Consent::Record { dir, hash, answer, .. } if answer == "y" && hash.is_empty() => (dir, "has no hash".to_string()),
        Consent::Record { .. } => return None,
    };
    Some(format!("repo_consents: the record of `{dir}` {why}, so it gives no consent"))
}

/// What `ignore_repo` of a file of the user drops from the repository file (REPO-2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Ignore {
    /// The tables and keys of the lists, as `env` and `find.code`.
    Keys(BTreeSet<String>),
    /// The whole file: `true`, or an error (REPO-10).
    All,
}

/// `ignore_repo` of the file `raw` of the user; None when the file does not set it, an error for a
/// value that is not `true`, `false` or a list of texts (REPO-10).
pub(super) fn ignore_of(raw: &Raw) -> Option<Result<Ignore, Problem>> {
    let line = raw.at.get(IGNORE).copied();
    let error = |p: &Problem| Problem { line: p.line.or(line), error: format!("{IGNORE}: the line does not read, so zendo takes nothing from {FILE}") };
    if let Some(p) = raw.torn.get(IGNORE) {
        return Some(Err(error(p)));
    }
    let wrong = || Problem { line, error: format!("{IGNORE} is true, false, or a list of the tables and keys of {FILE}, as [\"env\", \"find.code\"]; with an error zendo takes nothing from {FILE}") };
    Some(match raw.all.get(IGNORE)? {
        toml::Value::Boolean(true) => Ok(Ignore::All),
        toml::Value::Boolean(false) => Ok(Ignore::Keys(BTreeSet::new())),
        toml::Value::Array(list) => list.iter().map(|v| v.as_str().map(str::to_string)).collect::<Option<BTreeSet<_>>>().map(Ignore::Keys).ok_or_else(wrong),
        _ => Err(wrong()),
    })
}

/// The settings of `ignore` together: the lists add up, and `All` wins (REPO-2).
pub(super) fn together(ignores: impl IntoIterator<Item = Ignore>) -> Ignore {
    ignores.into_iter().fold(Ignore::Keys(BTreeSet::new()), |a, b| match (a, b) {
        (Ignore::Keys(mut a), Ignore::Keys(b)) => {
            a.extend(b);
            Ignore::Keys(a)
        }
        _ => Ignore::All,
    })
}

/// The repository file `raw` without the tables and keys of `keys`: a dropped setting with an error
/// is no error (REPO-2).
pub(super) fn drop_keys(raw: &mut Raw, keys: &BTreeSet<String>) {
    for key in keys {
        let path: Vec<&str> = key.split('.').collect();
        if let [top] = path[..]
            && let Some(p) = raw.torn.remove(top)
        {
            raw.problems.retain(|q| *q != p);
        }
        drop_path(&mut raw.all, &path);
    }
}

/// Remove the key at `path` of `table`.
fn drop_path(table: &mut toml::Table, path: &[&str]) {
    match path {
        [] => {}
        [last] => drop(table.remove(*last)),
        [first, rest @ ..] => {
            if let Some(toml::Value::Table(inner)) = table.get_mut(*first) {
                drop_path(inner, rest);
            }
        }
    }
}

/// `ignore_repo` of the files of the user `files` together: an error takes nothing from the
/// repository file, and the check of its file names it (REPO-2, REPO-10).
pub(super) fn ignore_all(files: &[&Raw]) -> Ignore {
    together(files.iter().filter_map(|raw| ignore_of(raw)).map(|r| r.unwrap_or(Ignore::All)))
}

/// The records of `repo_consents` of the config `config`: none while a line of the list does not
/// read, so a record with an error gives no consent (REPO-6).
pub(super) fn consents_of(config: &Raw) -> Vec<Consent> {
    let whole = !config.torn.contains_key("repo_consents");
    config.all.get("repo_consents").filter(|_| whole).and_then(|v| v.clone().try_into().ok()).unwrap_or_default()
}

/// The repository file of `repo`, read under its lock in `locks`, as a layer of the run: its
/// settings without those that `ignore` drops, while the user consents to its content; what the
/// run did with it; and why zendo does not read it: no file, or a file too large for settings, as a
/// link to a device, is not read, so it cannot stop the start (REPO-1, REPO-2, REPO-6, FAIL-1).
pub(super) fn read_repo(locks: &Path, repo: &RepoFile, consents: &[Consent], ignore: &Ignore) -> (Option<Raw>, Use, Option<Problem>) {
    let path = repo.path();
    let keys = match ignore {
        Ignore::All => return (None, if path.exists() { Use::Ignored } else { Use::Absent }, None),
        Ignore::Keys(keys) => keys,
    };
    let bytes = match bytes_of(locks, &path) {
        Ok(Some(bytes)) => bytes,
        Ok(None) => return (None, Use::Absent, None),
        Err(error) => return (None, Use::Unread, Some(Problem { line: None, error })),
    };
    let used = consent(consents, repo, &hash(&bytes));
    let mut raw = read_raw(&String::from_utf8_lossy(&bytes));
    drop_keys(&mut raw, keys);
    ((used == Use::Used).then_some(raw), used, None)
}

/// The bytes of the repository file `path`, read under its lock in `locks`; None when it is not
/// there. A path that is no file, or a file too large for settings, as a link to a device, is not
/// read, so it cannot stop the start (FAIL-1). The read takes at most `LARGEST` bytes, whatever
/// the size of the file says: a file of the system can say 0 and never end.
pub(super) fn bytes_of(locks: &Path, path: &Path) -> Result<Option<Vec<u8>>, String> {
    let why = |why: String| format!("cannot read {}: {why}: zendo goes on without it", path.display());
    let large = || why(format!("it is too large for a file of settings, more than {LARGEST} bytes"));
    match fs::metadata(path) {
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(why(e.to_string())),
        Ok(meta) if !meta.is_file() => Err(why("it is no file".into())),
        Ok(meta) if meta.len() > LARGEST => Err(large()),
        Ok(_) => super::read_settings_up_to(locks, path, LARGEST).map(Some).map_err(|e| if e.kind() == ErrorKind::FileTooLarge { large() } else { why(e.to_string()) }),
    }
}

/// The overrides file of the user: `~/.zendo/config.overrides.toml` beside the config file (REPO-1).
pub fn overrides_file(config: &Path) -> PathBuf {
    config.with_file_name("config.overrides.toml")
}

/// The overrides file of the profile `name`: `~/.zendo/overrides/<name>.toml` (REPO-1).
pub fn profile_overrides_file(config: &Path, name: &str) -> PathBuf {
    config.with_file_name("overrides").join(format!("{name}.toml"))
}
