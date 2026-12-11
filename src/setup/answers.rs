//! The answers of the user to the questions of doctor and of the trust of the hooks of zendo, each
//! with the fingerprint of the state that it was about (CMD-32): a question comes again only when
//! the state differs. One file in the data folder of zendo, `answers.json`.
use std::path::{Path, PathBuf};

/// The question of the trust of the hooks of zendo in Codex (CODEXCLI-6, CODEXCLI-10).
pub const CODEX_TRUST: &str = "codex_trust";
/// The question whether the agents of doctor start without the variables of a profile (PROFILE-21).
pub const PROFILE_ENV: &str = "profile_env";
/// The question whether an agent may find the font recipe of the terminal (FONT-22).
pub const FONT_RECIPE: &str = "font_recipe";

/// The mark of the question of the font recipe of `terminal`: it is asked again only in that
/// terminal (CMD-33).
pub fn recipe_mark(terminal: &str) -> String {
    format!("{FONT_RECIPE}:{terminal}")
}

/// The fingerprint of a state of its `parts`.
pub fn fingerprint(parts: &[&str]) -> String {
    use sha2::Digest;
    // A part as JSON, so that the parts `a`, `b` and the part `ab` differ.
    let digest = sha2::Sha256::digest(serde_json::json!(parts).to_string().as_bytes());
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

/// The file of the answers and the folder of its lock; none: nothing is remembered, as in a test.
/// Each change reads, edits and writes the file under its lock, so that two writers at the same
/// time, as doctor and the app, keep both changes (WRITE-17).
#[derive(Clone, Debug, Default)]
pub struct Answers(Option<(PathBuf, PathBuf)>);

impl Answers {
    pub fn at(path: PathBuf, locks: PathBuf) -> Self {
        Answers(Some((path, locks)))
    }

    pub const fn none() -> Self {
        Answers(None)
    }

    /// The answers of this machine, in the data folder of zendo, under the locks of the user.
    pub fn of_machine() -> Self {
        Answers::at(crate::setup::config::data_dir().join("answers.json"), crate::atomic::user_locks())
    }

    /// The answers in the file; nothing when there is none.
    fn all(&self) -> serde_json::Value {
        self.0.as_ref().map(|(path, _)| read(path)).unwrap_or_default()
    }

    /// The answer to `question` for the state `fingerprint`, if the user gave one.
    pub fn get(&self, question: &str, fingerprint: &str) -> Option<bool> {
        let answer = &self.all()[question];
        (answer["fingerprint"].as_str() == Some(fingerprint)).then(|| answer["yes"].as_bool()).flatten()
    }

    /// The user said no to `question` for the state `fingerprint`. For the trust and the font recipe
    /// only a no is kept: their yes leaves its own mark, a record of trust or a working recipe.
    pub fn said_no(&self, question: &str, fingerprint: &str) -> bool {
        self.get(question, fingerprint) == Some(false)
    }

    /// Forget the answer to `question`: what it was about is done, as a trust that a check finds.
    pub fn forget(&self, question: &str) -> std::io::Result<()> {
        self.edit(|all| drop(all.as_object_mut().map(|map| map.remove(question))))
    }

    /// The questions whose yes did not persist: they come again at the next start (CMD-33).
    pub fn retries(&self) -> Vec<String> {
        self.all()[RETRY].as_array().map(|all| all.iter().filter_map(|q| q.as_str().map(str::to_string)).collect()).unwrap_or_default()
    }

    /// The yes to `question` did not persist, as a record of trust that failed (CMD-33).
    pub fn mark_retry(&self, question: &str) -> std::io::Result<()> {
        self.edit(|all| {
            let list = &mut all[RETRY];
            if !list.is_array() {
                *list = serde_json::json!([]);
            }
            let marks = list.as_array_mut().expect("an array");
            if !marks.iter().any(|q| q == question) {
                marks.push(question.into());
            }
        })
    }

    /// The question was asked again, or its state is fine: no mark.
    pub fn drop_retry(&self, question: &str) -> std::io::Result<()> {
        self.edit(|all| {
            if let Some(marks) = all.get_mut(RETRY).and_then(serde_json::Value::as_array_mut) {
                marks.retain(|q| q != question);
            }
        })
    }

    /// Remember the answer `yes` to `question` for the state `fingerprint`.
    pub fn remember(&self, question: &str, fingerprint: &str, yes: bool) -> std::io::Result<()> {
        self.edit(|all| all[question] = serde_json::json!({ "fingerprint": fingerprint, "yes": yes }))
    }

    /// Change the answers with `change`: read, edit and write under the lock of the file. A file
    /// that is not JSON counts as empty; one that does not change is not written.
    fn edit(&self, change: impl FnOnce(&mut serde_json::Value)) -> std::io::Result<()> {
        let Some((path, locks)) = self.0.as_ref() else { return Ok(()) };
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        crate::atomic::update(locks, path, |old| {
            let before: serde_json::Value = old.and_then(|b| serde_json::from_slice(b).ok()).filter(serde_json::Value::is_object).unwrap_or_else(|| serde_json::json!({}));
            let mut all = before.clone();
            change(&mut all);
            Ok::<_, std::convert::Infallible>((all != before).then(|| all.to_string().into_bytes()))
        })?
        .map_err(|e| match e {})
    }
}

/// The key of the questions to ask again (CMD-33).
const RETRY: &str = "ask_again";

/// The mark of the upgrade of the top bar in the data folder `dir` (CMD-31).
const MARK: &str = "after-upgrade";

/// The upgrade of the top bar starts the new zendo next: mark it, so that the new zendo asks the
/// questions that the upgrade skipped (CMD-31).
pub fn mark_upgrade(dir: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    crate::atomic::write(&dir.join(MARK), "")
}

/// This start follows the upgrade of the top bar: the mark goes, so that only this start asks.
pub fn take_upgrade_mark(dir: &Path) -> bool {
    std::fs::remove_file(dir.join(MARK)).is_ok()
}

/// The answers in the file at `path`; nothing when it is not there or not JSON.
fn read(path: &Path) -> serde_json::Value {
    std::fs::read_to_string(path).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

#[cfg(test)]
#[path = "answers_tests.rs"]
mod tests;
