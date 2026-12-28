//! The answer of the question at the quit: the settings of the run that it keeps, into the file of
//! the project or as REPO-3 says, and `ask_to_keep_settings = false` in the config (KEEP-3 to
//! KEEP-6). Each write changes only its line, under the lock of its file (CMD-19, FAIL-2); the
//! answer gives the words of each write that failed, which the core tells (KEEP-9).
use crate::core::app::Setting;
use crate::core::shared::setting::{Keep, Level};
use crate::runtime::perform::Context;
use crate::setup::config::{self, UserConfig, layers, project};
use crate::setup::state;
use std::fs;
use std::path::Path;

/// Keep what the answer `keep` keeps, with the config `config` and the `layers` of the run; the
/// words of each write that failed: the setting, and the error, which names the file.
pub(in crate::runtime) fn keep_settings(
    context: &Context,
    config: &Path,
    layers: &layers::Sources,
    keep: &Keep,
) -> Vec<String> {
    let locks = &context.locks;
    let project = project::of_sources(layers);
    let one = |setting: &Setting| -> Result<(), String> {
        match (keep.level, project.as_deref()) {
            (Some(Level::Project), Some(file)) => {
                hide(file)?;
                write(locks, file, setting)
            }
            (Some(Level::Project), None) => Err("the run has no main checkout".into()),
            (Some(Level::Profile), _) => {
                let file = layers::file_kept_in(locks, config, layers, setting.key());
                write(locks, &file, setting)?;
                project
                    .as_deref()
                    .map_or(Ok(()), |p| project::drop_key(locks, p, setting.key()))
            }
            (None, _) => Ok(()),
        }
    };
    let mut failed: Vec<String> = keep
        .settings
        .iter()
        .filter_map(|s| {
            one(s)
                .err()
                .map(|e| format!("{} is not kept: {e}", words(s)))
        })
        .collect();
    if keep.never_ask
        && let Err(e) = project::never_ask(locks, config)
    {
        failed.push(format!("ask_to_keep_settings = false is not written: {e}"));
    }
    failed
}

/// Make git not see the file of the project `file` before it is written: its line in
/// `.zendo/.gitignore` (REPO-1, KEEP-3).
fn hide(file: &Path) -> Result<(), String> {
    let dir = file.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(dir)
        .and_then(|()| state::ignore(dir))
        .map_err(|e| format!("cannot write {}: {e}", dir.join(".gitignore").display()))
}

/// Write `setting` into the file `file`: only its line changes (CMD-19).
fn write(locks: &Path, file: &Path, setting: &Setting) -> Result<(), String> {
    UserConfig::update(locks, file, |user| config::apply_setting(setting, user))
}

/// The words of a setting of the question.
fn words(setting: &Setting) -> String {
    match setting {
        Setting::Width(w) => format!("the text width {w}"),
        Setting::CodeWidth(w) => format!("the code width {w}"),
        other => other.key().to_string(),
    }
}

#[cfg(test)]
#[path = "perform_keep_tests.rs"]
mod tests;
