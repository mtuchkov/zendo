//! The settings of the run (docs/zendo/run-settings.md): the text width and the code width that
//! the width keys change for this run only (KEEP-1, PANES-22), and the question at the quit whether
//! to keep them, and where (KEEP-2 to KEEP-7, KEEP-11). The root opens the question at the quit
//! key, gives it its keys as messages, sends what an answer keeps to the runtime, and quits.
use crate::core::shared::setting::{Keep, Level, Setting};

/// The narrowest and the widest column (PANES-22).
const LIMITS: (u16, u16) = (30, 300);

/// The values of the settings of the run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Values {
    pub width: u16,
    pub code_width: u16,
}

/// The file that the answer profile writes for each setting, as the question names it (KEEP-4,
/// KEEP-13).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Files {
    pub width: String,
    pub code_width: String,
}

/// A setting of the question (KEEP-2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Name {
    Width,
    CodeWidth,
}

impl Name {
    /// The words of the setting in the question and in the status bar.
    pub fn words(self) -> &'static str {
        match self {
            Name::Width => "text width",
            Name::CodeWidth => "code width",
        }
    }

    fn of(self, values: Values) -> u16 {
        match self {
            Name::Width => values.width,
            Name::CodeWidth => values.code_width,
        }
    }

    fn setting(self, values: Values) -> Setting {
        match self {
            Name::Width => Setting::Width(values.width),
            Name::CodeWidth => Setting::CodeWidth(values.code_width),
        }
    }
}

/// An answer of the question (KEEP-3 to KEEP-5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    Project,
    Profile,
    Nowhere,
}

/// What the settings of the run get; the root builds the key actions and the quit, and the runtime
/// the answer of a keep.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Msg {
    /// The width keys: the code column or the text column `by` chars wider (PANES-22, KEEP-1).
    Wider {
        code: bool,
        by: i16,
    },
    /// The user quits: the question opens while a setting differs from its value at the start or
    /// at the last answer, else the quit goes on (KEEP-2, KEEP-7). `project`: the run has a main
    /// checkout, so the answer project can keep the settings there.
    Quit {
        project: bool,
    },
    /// The cursor of the question to the row before or after (KEEP-11).
    Up,
    Down,
    /// Mark the row under the cursor, or take its mark (KEEP-11).
    Toggle,
    Answer(Answer),
    /// `esc`: the question closes, and zendo stays open (KEEP-5).
    Back,
    /// The runtime kept the settings of an answer: the words of each write that failed (KEEP-9).
    Kept(Vec<String>),
}

/// What the settings of the run ask of the root.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Out {
    /// Say this in the status bar.
    Tell(String),
    /// Keep the settings of an answer (KEEP-3 to KEEP-6).
    Keep(Keep),
    /// Go on with the quit.
    Quit,
}

/// One row of the question as the screen shows it (VIEW-1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub name: Name,
    pub old: u16,
    pub new: u16,
    pub marked: bool,
}

/// What the screen shows of the open question (VIEW-1): the rows of the settings, the cursor (the
/// row after the settings is the row of "do not suggest again"), its mark, and whether the answer
/// project shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shown {
    pub rows: Vec<Row>,
    /// The files that the answer profile writes, each once (KEEP-13).
    pub profile: Vec<String>,
    pub cursor: usize,
    pub never: bool,
    pub project: bool,
}

/// The open question.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Question {
    rows: Vec<(Name, bool)>,
    cursor: usize,
    never: bool,
    project: bool,
}

/// The settings of the run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunSettings {
    now: Values,
    /// The values at the start, or at the last answer.
    start: Values,
    /// `ask_to_keep_settings` is not `false` (KEEP-7).
    ask: bool,
    question: Option<Question>,
    /// The keeps that wait for their answer: the quit waits for them (KEEP-9).
    keeping: usize,
    /// The words of the writes of a keep that failed, for the words after the exit (KEEP-9).
    failed: Vec<String>,
    /// The files of the answer profile.
    files: Files,
}

impl RunSettings {
    /// The settings of a run that starts with `values`; `ask`: `ask_to_keep_settings` is not
    /// `false`.
    pub fn new(values: Values, ask: bool, files: Files) -> Self {
        let clamp = |w: u16| w.clamp(LIMITS.0, LIMITS.1);
        let values = Values {
            width: clamp(values.width),
            code_width: clamp(values.code_width),
        };
        Self {
            now: values,
            start: values,
            ask,
            question: None,
            keeping: 0,
            failed: Vec::new(),
            files,
        }
    }

    /// The width of the text column of the run.
    pub fn width(&self) -> u16 {
        self.now.width
    }

    /// The width of the code column of the run.
    pub fn code_width(&self) -> u16 {
        self.now.code_width
    }

    /// The question is open.
    pub fn asking(&self) -> bool {
        self.question.is_some()
    }

    /// A keep waits for its answer: the quit waits for it (KEEP-9).
    pub fn keeping(&self) -> bool {
        self.keeping > 0
    }

    /// The words of the writes of a keep that failed (KEEP-9).
    pub fn failed(&self) -> &[String] {
        &self.failed
    }

    /// What the screen shows of the open question (VIEW-1).
    pub fn view(&self) -> Option<Shown> {
        let q = self.question.as_ref()?;
        let row = |&(name, marked): &(Name, bool)| Row {
            name,
            old: name.of(self.start),
            new: name.of(self.now),
            marked,
        };
        Some(Shown {
            rows: q.rows.iter().map(row).collect(),
            profile: self.profile_files(q),
            cursor: q.cursor,
            never: q.never,
            project: q.project,
        })
    }

    /// The settings of the run take a message (MSG-4).
    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        match msg {
            Msg::Wider { code, by } => vec![self.wider(code, by)],
            Msg::Quit { .. } if self.question.is_some() => Vec::new(),
            Msg::Quit { project } => self.quit(project),
            Msg::Up | Msg::Down | Msg::Toggle => {
                if let Some(q) = self.question.as_mut() {
                    q.step(&msg);
                }
                Vec::new()
            }
            Msg::Answer(Answer::Project) if !self.question.as_ref().is_some_and(|q| q.project) => {
                Vec::new()
            }
            Msg::Answer(answer) => self.answer(answer),
            Msg::Back => {
                self.question = None;
                Vec::new()
            }
            Msg::Kept(_) if self.keeping == 0 => Vec::new(),
            Msg::Kept(words) => {
                self.keeping -= 1;
                self.failed.extend(words.iter().cloned());
                words.into_iter().map(Out::Tell).collect()
            }
        }
    }

    /// The column of the open file `by` chars wider, for this run only (PANES-22, KEEP-1).
    fn wider(&mut self, code: bool, by: i16) -> Out {
        let name = if code { Name::CodeWidth } else { Name::Width };
        let at = match name {
            Name::Width => &mut self.now.width,
            Name::CodeWidth => &mut self.now.code_width,
        };
        *at =
            (i32::from(*at) + i32::from(by)).clamp(i32::from(LIMITS.0), i32::from(LIMITS.1)) as u16;
        Out::Tell(format!("{} {at}", name.words()))
    }

    /// The quit: the question with each setting that changed, all marked, or the quit goes on
    /// (KEEP-2, KEEP-7).
    fn quit(&mut self, project: bool) -> Vec<Out> {
        let rows: Vec<(Name, bool)> = [Name::Width, Name::CodeWidth]
            .into_iter()
            .filter(|n| n.of(self.now) != n.of(self.start))
            .map(|n| (n, true))
            .collect();
        if !self.ask || rows.is_empty() {
            return vec![Out::Quit];
        }
        self.question = Some(Question {
            rows,
            cursor: 0,
            never: false,
            project,
        });
        Vec::new()
    }

    /// An answer: the marked settings go to its level, the checkbox below the rule goes with any
    /// answer, and the quit goes on; a later quit asks only for a newer change (KEEP-3 to KEEP-6).
    fn answer(&mut self, answer: Answer) -> Vec<Out> {
        let Some(q) = self.question.take() else {
            return Vec::new();
        };
        let level = match answer {
            Answer::Project => Some(Level::Project),
            Answer::Profile => Some(Level::Profile),
            Answer::Nowhere => None,
        };
        let settings: Vec<Setting> = q
            .rows
            .iter()
            .filter(|(_, marked)| *marked && level.is_some())
            .map(|(name, _)| name.setting(self.now))
            .collect();
        self.start = self.now;
        self.ask = !q.never;
        let keep = (!settings.is_empty() || q.never).then_some(Keep {
            level: level.filter(|_| !settings.is_empty()),
            settings,
            never_ask: q.never,
        });
        self.keeping += usize::from(keep.is_some());
        keep.map(Out::Keep).into_iter().chain([Out::Quit]).collect()
    }
}

impl RunSettings {
    /// The files of the answer profile for the rows of `q`, each once (KEEP-13).
    fn profile_files(&self, q: &Question) -> Vec<String> {
        let mut files: Vec<String> = Vec::new();
        for (name, _) in &q.rows {
            let file = match name {
                Name::Width => &self.files.width,
                Name::CodeWidth => &self.files.code_width,
            };
            if !files.contains(file) {
                files.push(file.clone());
            }
        }
        files
    }
}

impl Question {
    /// A step of the cursor or a mark of the row under it (KEEP-11).
    fn step(&mut self, msg: &Msg) {
        let last = self.rows.len();
        match msg {
            Msg::Up => self.cursor = self.cursor.saturating_sub(1),
            Msg::Down => self.cursor = (self.cursor + 1).min(last),
            _ if self.cursor == last => self.never = !self.never,
            _ => self.rows[self.cursor].1 ^= true,
        }
    }
}

#[cfg(test)]
#[path = "run_settings_tests.rs"]
mod tests;
