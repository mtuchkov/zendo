//! The write of the choice of a repository for a language server
//! (docs/zendo/language-server-choice.md, LSP-12, LSP-18): the path of the main checkout goes into
//! `on` or `off` of `[lsp.<lang>]`, in the overrides file that REPO-3 names while an overrides file
//! or the repository file sets that entry, else in the profile file of the run when it sets it,
//! else in the config (PROFILE-23). Only the lines of the lists change (CMD-19).
use super::UserConfig;
use crate::core::shared::lsp::Entry;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use toml::de;

/// Write the main checkout `main` into `on` (or `off`, `on` false) of `[lsp.<lang>]`, and out of
/// the other list; `home` is the home folder, for `~/`. `locks`: the folder of the lock files of
/// the writes (WRITE-17). Returns the file that changed; a failure changes no file (LSP-18).
pub fn write_choice(
    locks: &Path,
    config: &Path,
    sources: &super::layers::Sources,
    lang: &str,
    main: &Path,
    on: bool,
    home: &Path,
) -> Result<PathBuf, String> {
    super::change::no_file(config)?;
    let run = super::layers::load_in(locks, config, sources);
    if let Some(off) = run.off.get("lsp") {
        return Err(format!("[lsp] has an error: {}", off.problem.error));
    }
    let merged = run.cfg.lsp.get(lang).cloned().unwrap_or_default();
    let file = super::layers::file_for_path_in(locks, config, sources, &["lsp", lang]);
    super::refuse_blind(locks, &file)?;
    super::change_in_folder(locks, &file, |bytes| {
        let own = entries(bytes, &file)?;
        let mine = own.get(lang).cloned().unwrap_or_default();
        let before = UserConfig {
            lsp: own.clone(),
            ..Default::default()
        };
        let mut after = UserConfig {
            lsp: own,
            ..Default::default()
        };
        after.lsp.insert(
            lang.to_string(),
            with_choice(&mine, &merged, main, on, home),
        );
        // A new overrides file gets the head of an overrides file (REPO-3).
        Ok(Some(super::change::with_head(
            &file,
            bytes,
            after.edited(bytes, &before)?,
        )))
    })?;
    Ok(file)
}

/// The entry `mine` of the file with the choice of `main`, for the lists that change. The base of
/// a list is the list of the file when the file sets it, read under the lock, so the path that a
/// second writer added stays; else the list of the run `run`, the profile file over the config:
/// lists replace as a whole (PROFILE-11), so a list that a profile file starts has the paths of
/// the config too.
fn with_choice(mine: &Entry, run: &Entry, main: &Path, on: bool, home: &Path) -> Entry {
    let base = Entry {
        on: mine.on.clone().or_else(|| run.on.clone()),
        off: mine.off.clone().or_else(|| run.off.clone()),
        ..Default::default()
    };
    let mut new = base.clone();
    super::lsp_choice::set_choice(&mut new, main, on, home);
    let mut out = mine.clone();
    if new.on != base.on {
        out.on = new.on;
    }
    if new.off != base.off {
        out.off = new.off;
    }
    out
}

/// The entries of `[lsp]` in the file text `bytes` of `file`, as they are: an entry of a profile
/// file may set only some keys. A table `[lsp]` that does not read is an error: zendo changes no
/// list that it cannot read.
fn entries(bytes: Option<&[u8]>, file: &Path) -> Result<BTreeMap<String, Entry>, String> {
    let raw = super::read::read_raw(&bytes.map(String::from_utf8_lossy).unwrap_or_default());
    let error = |e: String| format!("[lsp] in {} has an error: {e}", file.display());
    if let Some(p) = raw.torn.get("lsp") {
        return Err(error(p.error.clone()));
    }
    raw.all
        .get("lsp")
        .cloned()
        .map_or(Ok(BTreeMap::new()), |v| {
            v.try_into()
                .map_err(|e: de::Error| error(e.message().trim().to_string()))
        })
}

#[cfg(test)]
#[path = "lsp_write_tests.rs"]
mod tests;
