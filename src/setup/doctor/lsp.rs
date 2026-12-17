//! Language servers in `zendo init` and `zendo doctor` (docs/zendo/language-server-choice.md):
//! init asks for the choice of each language of the repository that has none (LSP-6, LSP-7),
//! doctor reports the choices and the servers (LSP-9, LSP-10), and `--fix` installs a missing
//! server only where the choice is on (LSP-11). Only the install uses the network (LSP-13).
use super::{Out, Path, PathBuf, Paths, config};
use crate::core::shared::lsp::{Choice, Language, languages};
use crate::lsp::{Programs, Server};
use crate::lsp;
use std::{env, io};
use std::cell::OnceCell;
use std::io::{BufRead, Write};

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
    pub(super) fn new(root: PathBuf, config: PathBuf, sources: config::layers::Sources, locks: PathBuf, home: PathBuf) -> Self {
        Place { root, config, sources, locks, home, trusted: true, detected: Default::default() }
    }

    /// The place of the run of `paths`.
    pub(super) fn of(paths: &Paths) -> Self {
        let home = env::var_os("HOME").map_or_else(|| PathBuf::from("."), PathBuf::from);
        let place = Place::new(paths.root.clone(), config::config_path(), paths.env.sources(), paths.locks.clone(), home);
        // TRUST-6: a run without the trust of the location goes on without it (LSP-19).
        Place { trusted: paths.env.untrusted.is_none(), ..place }
    }

    /// The path of `file` as the user knows it: `~/` for the home folder.
    fn show(&self, file: &Path) -> String {
        config::lsp_choice::tilde(file, &self.home)
    }

    /// The languages of `all` that the checkout has, found at the first call of the run.
    fn detected(&self, all: &[Language]) -> Vec<Language> {
        let names = self.detected.get_or_init(|| lsp::detected(&self.root, all).into_iter().map(|l| l.name.clone()).collect());
        all.iter().filter(|l| names.contains(&l.name)).cloned().collect()
    }
}

/// The languages of a checkout, each with its choice, and its main checkout.
struct Found {
    main: PathBuf,
    langs: Vec<(Language, Choice)>,
}

/// The languages of the checkout of `place`; none outside a repository. An error in `[lsp]` is the
/// message of the setting that is off: no server starts, and no choice is asked (PROFILE-14).
fn found(place: &Place) -> Result<Option<Found>, String> {
    let run = config::layers::load_in(&place.locks, &place.config, &place.sources);
    if run.off.contains_key("lsp") {
        return Err(config::layers::off_messages(&run, &place.config).remove("lsp").unwrap_or_default());
    }
    let Some(main) = config::main_checkout(&place.root) else { return Ok(None) };
    let all = languages(&run.cfg.lsp);
    let langs = place.detected(&all).into_iter().map(|l| {
        let choice = config::lsp_choice::choice(&l, &main, &place.home);
        (l, choice)
    }).collect();
    Ok(Some(Found { main, langs }))
}

/// The name of the server of `lang`: its program.
fn server(lang: &Language) -> &str {
    lang.command.first().map_or("", String::as_str)
}

/// `zendo doctor`: the choice and the server of each language of the repository (LSP-9, LSP-10).
/// The error of `[lsp]` is among the settings that are off (PROFILE-20).
pub(super) fn check_lsp(place: &Place, programs: &dyn Programs, o: &mut Out) {
    let Ok(Some(found)) = found(place) else { return };
    for (lang, choice) in &found.langs {
        let server = server(lang);
        match choice {
            Choice::NotAsked => not_asked(place, &found.main, lang, "Run `zendo init` in a terminal, or add the folder to", o),
            Choice::Off => {
                let file = config::layers::file_of_path_in(&place.locks, &place.config, &place.sources, &["lsp", &lang.name, "off"]);
                o.ok("lsp", format!("{server}: off in this repository ([lsp.{}] off in {})", lang.name, place.show(&file)));
            }
            // LSP-19: a server runs code of the repository, and its check reads its files.
            Choice::On if !place.trusted => {
                o.warn("lsp", format!("{server}: on in this repository; not checked, as the folder is not trusted"));
                o.hint(TRUST_HINT);
            }
            Choice::On => match programs.check(&lang.command) {
                Server::Runs => o.ok("lsp", format!("{server}: on in this repository")),
                Server::Unclear(why) => {
                    o.warn("lsp", format!("{server}: on in this repository; {why}"));
                    o.hint(unclear_hint(lang));
                }
                Server::Missing(why) => {
                    o.fail("lsp", format!("{server}: on in this repository, but it does not run: {why}"));
                    o.hint(install_hint(lang));
                }
            },
        }
    }
}

/// How to go on in a location that the user does not trust (LSP-19).
const TRUST_HINT: &str = "Run `zendo doctor --fix` there in a terminal: it asks for the trust of the folder, then installs the server.";

/// What to try for a server that is there but does not answer `--version` as zendo expects: no
/// install would help, so zendo runs none.
fn unclear_hint(lang: &Language) -> String {
    format!("Run `{} --version` in the repository to see why; zendo does not install a server that is there.", server(lang))
}

/// The fix of a server that does not run.
fn install_hint(lang: &Language) -> String {
    match lang.install.is_empty() {
        true => format!("Install {} yourself: [lsp.{}] has no install command.", server(lang), lang.name),
        false => format!("`zendo doctor --fix` installs it: {}", lang.install.join(" ")),
    }
}

/// A language whose choice is not asked: the warning, and the lines that set the choice in the file
/// that a write of the choice goes to (LSP-7, LSP-9, LSP-12, REPO-3).
fn not_asked(place: &Place, main: &Path, lang: &Language, fix: &str, o: &mut Out) {
    let file = config::layers::file_for_path_in(&place.locks, &place.config, &place.sources, &["lsp", &lang.name]);
    o.warn("lsp", format!("{}: no choice for this repository yet", server(lang)));
    o.hint(format!("{fix} {}:", place.show(&file)));
    o.more(config::lsp_choice::config_lines(&lang.name, main, &place.home));
}

/// `zendo doctor --fix`: install each server that does not run where the choice is on (LSP-11,
/// CMD-15); it asks nothing.
pub(super) fn fix_lsp(place: &Place, programs: &dyn Programs, o: &mut Out) {
    // LSP-19: no program of a server starts in a location that the user does not trust; the check
    // of doctor says so.
    let Some(found) = found(place).ok().flatten().filter(|_| place.trusted) else { return };
    let on = found.langs.iter().filter(|(_, c)| *c == Choice::On).map(|(l, _)| l);
    on.filter(|l| matches!(programs.check(&l.command), Server::Missing(_))).for_each(|l| install(l, programs, o));
}

/// Install the server of `lang` with the install command of its entry, the only step that uses the
/// network (LSP-13). A failure shows the output of the command and keeps the choice (LSP-14).
fn install(lang: &Language, programs: &dyn Programs, o: &mut Out) {
    if lang.install.is_empty() {
        return o.fail("lsp", format!("{} does not run: {}", server(lang), install_hint(lang)));
    }
    let command = lang.install.join(" ");
    o.more(format!("installing {}: {command}", server(lang)));
    match programs.install(&lang.install) {
        Ok(()) => o.ok("lsp", format!("installed {} with `{command}`", server(lang))),
        Err(output) => {
            o.fail("lsp", format!("the install of {} failed: `{command}`", server(lang)));
            o.more(output);
            o.hint("The choice stays: `zendo doctor` reports the server, and `zendo doctor --fix` installs it again.");
        }
    }
}

/// Who answers the questions of init.
pub(super) enum Asker<'a, 'b> {
    /// The user in a terminal (LSP-6).
    Terminal(&'a mut Ask<'b>),
    /// No one: init prints the lines of the config (LSP-7).
    NoTerminal,
    /// The profile of the folder is not there, so the file of the choice is not known: init asks
    /// nothing and prints the lines of the config (PROFILE-3, LSP-12).
    NoProfile,
}

/// `zendo init`: ask for the choice of each language of the repository that has none (LSP-6);
/// when no one can answer, or the file of the choice is not known, print the lines of the config
/// and record nothing (LSP-7).
pub(super) fn init_lsp(place: &Place, mut asker: Asker, programs: &dyn Programs, o: &mut Out) {
    let found = match found(place) {
        Ok(Some(found)) => found,
        Ok(None) => return,
        Err(said) => return o.warn("lsp", format!("zendo asks for no language server: {said}")),
    };
    for (lang, _) in found.langs.iter().filter(|(_, c)| *c == Choice::NotAsked) {
        let why = match &mut asker {
            Asker::Terminal(ask) => match ask(&question(lang)) {
                Some(yes) => {
                    choose(place, &found.main, lang, yes, programs, o);
                    continue;
                }
                None => {
                    o.warn("lsp", format!("{}: no answer, so zendo records nothing; `zendo init` asks again", server(lang)));
                    continue;
                }
            },
            Asker::NoTerminal => "No one can answer here, so zendo records nothing: run `zendo init` in a terminal, or add the folder to",
            Asker::NoProfile => "The profile of this folder is not there, so zendo records nothing: add the folder to the file of the profile, or to",
        };
        not_asked(place, &found.main, lang, why, o);
    }
}

/// A question of init in a terminal: the answer, or none at the end of the input (LSP-6).
pub(super) type Ask<'a> = dyn FnMut(&str) -> Option<bool> + 'a;

/// The question of init for `lang` (LSP-6).
fn question(lang: &Language) -> String {
    let install = if lang.install.is_empty() { "" } else { ", and install it if it is missing" };
    format!("  Use {} for {} code navigation in this repository{install}? [y/N] ", server(lang), lang.name)
}

/// Record the answer `yes` as the choice of `lang`, then install its server on a yes when it does
/// not run (LSP-6, LSP-12). A choice that zendo cannot write stays not asked, and nothing installs
/// (LSP-18).
fn choose(place: &Place, main: &Path, lang: &Language, yes: bool, programs: &dyn Programs, o: &mut Out) {
    match config::write_choice(&place.locks, &place.config, &place.sources, &lang.name, main, yes, &place.home) {
        Err(e) => {
            o.fail("lsp", format!("could not record the choice of {}: {e}", lang.name));
            o.hint("The choice stays not asked: `zendo init` asks again.");
        }
        Ok(file) => {
            o.ok("lsp", format!("{}: {} in this repository, written to {}", server(lang), if yes { "on" } else { "off" }, place.show(&file)));
            if !yes {
                return;
            }
            if !place.trusted {
                o.warn("lsp", format!("{}: not checked and not installed, as the folder is not trusted", server(lang)));
                return o.hint(TRUST_HINT);
            }
            match programs.check(&lang.command) {
                Server::Runs => {}
                Server::Missing(_) => install(lang, programs, o),
                Server::Unclear(why) => {
                    o.warn("lsp", format!("{}: {why}", server(lang)));
                    o.hint(unclear_hint(lang));
                }
            }
        }
    }
}

/// Ask `question` on `out`, and read the answer from `input`: only `y` or `yes` is a yes, and an
/// empty line is a no. The end of the input or an error of the read is no answer (LSP-6).
pub(super) fn ask(input: &mut dyn BufRead, out: &mut dyn Write, question: &str) -> Option<bool> {
    let _ = write!(out, "{question}");
    let _ = out.flush();
    let mut line = String::new();
    match input.read_line(&mut line) {
        Ok(0) | Err(_) => None,
        Ok(_) => Some(matches!(line.trim(), "y" | "Y" | "yes" | "Yes")),
    }
}

/// Ask in the terminal: the question goes to stderr, as the other questions of zendo do.
pub(super) fn ask_in_terminal(question: &str) -> Option<bool> {
    ask(&mut io::stdin().lock(), &mut io::stderr(), question)
}

#[cfg(test)]
#[path = "lsp_tests.rs"]
mod tests;
