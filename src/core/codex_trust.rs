//! The questions of the machine in popups: the trust of the hooks of zendo in Codex (CODEXCLI-6 to
//! CODEXCLI-8), and, after the upgrade of the top bar, the font recipe (CMD-31). Each answer is kept
//! with the state that it was about, and a question comes again only when the state differs
//! (CMD-32). A component (COMP-1, COMP-4): the root gives it its messages and does what it tells
//! (COMP-3); it asks the runtime with its own command, which the root wraps in `Cmd::Codex`
//! (COMP-5, COMP-6).
use std::path::PathBuf;

/// A start of Codex that waits: the slot of its terminal, and its first prompt (HANDOFF-5).
#[derive(Clone, Debug, PartialEq, Eq)]
struct Start {
    n: usize,
    prompt: Option<String>,
}

/// What the questions ask the runtime about the machine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cmd {
    /// Does the Codex config trust the hooks of zendo, and did the user say no for its state? With
    /// `needs_home`, as after an upgrade, a machine without a Codex home has no question (CMD-31).
    Check {
        config: PathBuf,
        answers: Option<PathBuf>,
        needs_home: bool,
    },
    /// Record the trust of the hooks of zendo in the Codex config (CODEXCLI-7); a record that fails
    /// leaves a mark in the file `answers`, so that the next start asks again (CMD-33).
    Record {
        config: PathBuf,
        answers: Option<PathBuf>,
    },
    /// The user answered `question` about `state`: keep a `no` (CMD-32), and drop the mark of the
    /// question in the file `answers` (CMD-33).
    Answered {
        answers: PathBuf,
        question: Question,
        state: String,
        no: bool,
    },
    /// Does the font recipe of `terminal` in `recipes` work, and did the user say no for it?
    Recipe {
        answers: Option<PathBuf>,
        recipes: PathBuf,
        terminal: String,
    },
}

/// The question that an answer is about; the runtime knows its name and its mark in the file of
/// the answers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Question {
    /// The trust of the hooks of zendo in Codex.
    Trust,
    /// The font recipe of this terminal: its mark names the terminal (CMD-33).
    Recipe(String),
}

/// The answer of the runtime.
#[derive(Clone, Debug)]
pub enum Told {
    Checked {
        trusted: bool,
        state: String,
        said_no: bool,
    },
    /// No Codex home: no question about Codex (CMD-31).
    NoCodex,
    /// The record is done, or the error that stopped it; the config is then as it was.
    Recorded { error: Option<String> },
    Recipe {
        works: bool,
        state: String,
        said_no: bool,
        terminal: String,
    },
}

/// The answers of the popup of the trust.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    /// zendo records the trust.
    Trust,
    /// Codex shows its own review of the hooks in the `F5` terminal (CODEXCLI-8).
    InCodex,
    No,
}

/// A message of the questions.
#[derive(Clone, Debug)]
pub enum Msg {
    /// Codex of slot `n` starts once zendo knows whether its config trusts the hooks of zendo
    /// (CODEXCLI-6); `prompt`: its first prompt (HANDOFF-5).
    Wait { n: usize, prompt: Option<String> },
    /// The questions of a start: the trust of the hooks, on a machine with a Codex home, and the
    /// font recipe of a terminal in a file of recipes (CMD-31, CMD-33).
    AtStart {
        trust: bool,
        recipe: Option<(PathBuf, String)>,
    },
    /// What the runtime found on the machine, or did to it.
    Told(Told),
    /// The answer of the popup of the trust (CODEXCLI-6, CODEXCLI-8, CMD-32).
    Answer(Answer),
    /// The answer of the popup of the font recipe: yes or no (CMD-31, CMD-32).
    RecipeAnswer(bool),
}

/// What the questions tell the root.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Out {
    /// What the runtime has to do.
    Ask(Cmd),
    /// Start Codex of slot `n`, with the hooks of zendo or without them.
    Start {
        n: usize,
        prompt: Option<String>,
        hooks: bool,
    },
    /// Run Codex with the hooks of zendo in the `F5` terminal for its review of the hooks
    /// (CODEXCLI-8), and say `before`, as why, with what to do there.
    Review { before: String },
    /// Run `zendo setup fonts` of the program `zendo` for `terminal` in the `F5` terminal (CMD-31).
    Fonts { terminal: String, zendo: PathBuf },
}

/// The files of the machine that the questions are about, the starts of Codex that wait, and the
/// popups that show.
#[derive(Clone, Debug, Default)]
pub struct CodexTrust {
    /// None: zendo does not look at the trust, as in a test that reads no file of the home.
    config: Option<PathBuf>,
    /// The file of the answers; none: zendo keeps no answer.
    answers: Option<PathBuf>,
    /// The program `zendo`, for `zendo setup fonts` in the `F5` terminal.
    zendo: PathBuf,
    /// A check or a record of the trust runs: no second one starts.
    busy: bool,
    /// The popup of the trust shows, about this state.
    asking: Option<String>,
    /// The starts of Codex that wait for the trust: each starts after the answer.
    waiting: Vec<Start>,
    /// The popup of the font recipe shows, about this state and terminal.
    recipe: Option<(String, String)>,
    /// A check of the font recipe runs: its answer counts once (TICKET-1).
    recipe_check: bool,
}

impl CodexTrust {
    pub fn of(config: Option<PathBuf>, answers: Option<PathBuf>, zendo: PathBuf) -> Self {
        CodexTrust {
            config,
            answers,
            zendo,
            ..Default::default()
        }
    }

    /// The questions after the message, and what they tell, in their order.
    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        let mut out = Vec::new();
        match msg {
            Msg::Wait { n, prompt } if self.config.is_none() => out.push(Out::Start {
                n,
                prompt,
                hooks: false,
            }),
            Msg::Wait { n, prompt } => {
                self.waiting.push(Start { n, prompt });
                self.check(false, &mut out);
            }
            Msg::AtStart { trust, recipe } => self.at_start(trust, recipe, &mut out),
            Msg::Told(told) => self.told(told, &mut out),
            Msg::Answer(answer) => self.answer(answer, &mut out),
            Msg::RecipeAnswer(yes) => self.answer_recipe(yes, &mut out),
        }
        out
    }

    /// A check or a record runs, or the popup asks: what comes now waits.
    pub fn pending(&self) -> bool {
        self.busy || self.asking.is_some()
    }

    /// The popup of the trust shows.
    pub fn asking(&self) -> bool {
        self.asking.is_some()
    }

    /// The popup of the font recipe shows.
    pub fn asking_recipe(&self) -> bool {
        self.recipe.is_some()
    }

    /// Check the trust, unless a check, a record or the popup is there already.
    fn check(&mut self, needs_home: bool, out: &mut Vec<Out>) {
        let Some(config) = self.config.clone().filter(|_| !self.pending()) else {
            return;
        };
        self.busy = true;
        out.push(Out::Ask(Cmd::Check {
            config,
            answers: self.answers.clone(),
            needs_home,
        }));
    }

    /// After the upgrade of the top bar, the questions that it skipped (CMD-31), and the ones whose
    /// yes did not persist (CMD-33).
    fn at_start(&mut self, trust: bool, recipe: Option<(PathBuf, String)>, out: &mut Vec<Out>) {
        if trust {
            self.check(true, out);
        }
        if let Some((recipes, terminal)) = recipe {
            self.recipe_check = true;
            out.push(Out::Ask(Cmd::Recipe {
                answers: self.answers.clone(),
                recipes,
                terminal,
            }));
        }
    }

    /// What the runtime found or did; it counts only while the model waits for it: a check or a
    /// record of the trust, or the check of the font recipe (TICKET-1).
    fn told(&mut self, told: Told, out: &mut Vec<Out>) {
        let waits = match told {
            Told::Recipe { .. } => std::mem::take(&mut self.recipe_check),
            _ => std::mem::take(&mut self.busy),
        };
        if !waits {
            return;
        }
        match told {
            Told::Checked { trusted: true, .. } | Told::Recorded { error: None } => {
                self.start_waiting(true, out)
            }
            Told::Checked { said_no: true, .. } | Told::NoCodex => self.start_waiting(false, out),
            Told::Checked { state, .. } => self.asking = Some(state),
            Told::Recorded { error: Some(error) } => {
                let before = format!(
                    "could not record the trust of the hooks of zendo in the Codex config: {error}. "
                );
                out.push(Out::Review { before });
                self.start_waiting(false, out);
            }
            Told::Recipe {
                works: false,
                said_no: false,
                state,
                terminal,
            } => self.recipe = Some((state, terminal)),
            Told::Recipe { .. } => {}
        }
    }

    /// The answer of the popup of the trust; the record of *trust* drops the mark of the question,
    /// or sets it when it fails (CMD-33).
    fn answer(&mut self, answer: Answer, out: &mut Vec<Out>) {
        let Some(state) = self.asking.take() else {
            return;
        };
        match (answer, self.config.clone()) {
            (Answer::Trust, Some(config)) => {
                self.busy = true;
                let answers = self.answers.clone();
                out.push(Out::Ask(Cmd::Record { config, answers }));
            }
            (Answer::InCodex, _) => {
                self.answered(Question::Trust, state, false, out);
                out.push(Out::Review {
                    before: String::new(),
                });
                self.start_waiting(false, out);
            }
            _ => {
                self.answered(Question::Trust, state, true, out);
                self.start_waiting(false, out);
            }
        }
    }

    /// The answer of the popup of the font recipe: yes runs `zendo setup fonts` for the terminal of
    /// the popup (CMD-31); a no is kept for the terminal (CMD-32).
    fn answer_recipe(&mut self, yes: bool, out: &mut Vec<Out>) {
        let Some((state, terminal)) = self.recipe.take() else {
            return;
        };
        self.answered(Question::Recipe(terminal.clone()), state, !yes, out);
        if yes {
            let zendo = self.zendo.clone();
            out.push(Out::Fonts { terminal, zendo });
        }
    }

    /// The user answered `question` about `state`: a no is kept (CMD-32); a yes leaves its own
    /// mark, a record of trust or a working recipe, or a new mark when it does not persist (CMD-33).
    fn answered(&self, question: Question, state: String, no: bool, out: &mut Vec<Out>) {
        if let Some(answers) = self.answers.clone() {
            out.push(Out::Ask(Cmd::Answered {
                answers,
                question,
                state,
                no,
            }));
        }
    }

    /// Start each start of Codex that waited, in their order, with the hooks of zendo or without.
    fn start_waiting(&mut self, hooks: bool, out: &mut Vec<Out>) {
        let starts = std::mem::take(&mut self.waiting).into_iter();
        out.extend(starts.map(|Start { n, prompt }| Out::Start { n, prompt, hooks }));
    }
}

#[cfg(test)]
#[path = "codex_trust_tests.rs"]
mod tests;
