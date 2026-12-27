//! The place of a run for the language servers of `zendo init` and `zendo doctor`
//! (docs/zendo/language-server-choice.md): where the choice of a repository is read and written.

use super::{Path, PathBuf, Paths, config};
use crate::core::shared::lsp::Language;
use crate::lsp;
use std::cell::OnceCell;
use std::env;

/// Where the choice of a repository is read and written: the checkout, the config, the files of the
/// run over it (the profile, the repository file, the overrides; REPO-1), the folder of the lock
/// files of the writes (WRITE-17), and the home folder for `~/`.
/// It keeps the languages that it found in the checkout, so a run looks for them once.
pub(super) struct Place {
    pub root: PathBuf,
    pub config: PathBuf,
    pub sources: config::layers::Sources,
    pub locks: PathBuf,
    pub home: PathBuf,
    /// The user trusts the location (TRUST-3): else no program of a server starts (LSP-19).
    pub trusted: bool,
    detected: OnceCell<Vec<String>>,
}

impl Place {
    pub(super) fn new(
        root: PathBuf,
        config: PathBuf,
        sources: config::layers::Sources,
        locks: PathBuf,
        home: PathBuf,
    ) -> Self {
        Place {
            root,
            config,
            sources,
            locks,
            home,
            trusted: true,
            detected: Default::default(),
        }
    }

    /// The place of the run of `paths`.
    pub(super) fn of(paths: &Paths) -> Self {
        let home = env::var_os("HOME").map_or_else(|| PathBuf::from("."), PathBuf::from);
        let place = Place::new(
            paths.root.clone(),
            config::config_path(),
            paths.env.sources(),
            paths.locks.clone(),
            home,
        );
        // TRUST-6: a run without the trust of the location goes on without it (LSP-19).
        Place {
            trusted: paths.env.untrusted.is_none(),
            ..place
        }
    }

    /// The path of `file` as the user knows it: `~/` for the home folder.
    pub(super) fn show(&self, file: &Path) -> String {
        config::lsp_choice::tilde(file, &self.home)
    }

    /// The languages of `all` that the checkout has, found at the first call of the run.
    pub(super) fn detected(&self, all: &[Language]) -> Vec<Language> {
        let names = self.detected.get_or_init(|| {
            lsp::detected(&self.root, all)
                .into_iter()
                .map(|l| l.name.clone())
                .collect()
        });
        all.iter()
            .filter(|l| names.contains(&l.name))
            .cloned()
            .collect()
    }
}
