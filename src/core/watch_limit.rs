//! The question of the limit of the watches of the file tree (docs/zendo/files/files-watch.md,
//! FILES-94 to FILES-98, FILES-100): when the limit stops the watch, the tree walks at its
//! interval and zendo asks once in the run whether to raise the limit. An answer types the command
//! in the F5 terminal and does not run it: the user runs it and types the password there.

/// What the question of the limit gets.
#[derive(Clone, Debug, PartialEq)]
pub enum Msg {
    /// The limit stopped the watch of the folders of the tree: their number, and the limit where
    /// the system tells it.
    Heard { folders: usize, limit: Option<u64> },
    Answer(Answer),
}

/// The answers of the question (FILES-95).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Answer {
    UntilRestart,
    Permanent,
    NotNow,
}

/// What the question asks of its parent.
#[derive(Clone, Debug, PartialEq)]
pub enum Out {
    /// Type the command in the F5 terminal, and do not run it.
    Type(String),
}

/// The question that shows.
#[derive(Clone, Debug, PartialEq)]
pub struct Ask {
    pub folders: usize,
    pub limit: u64,
    /// The limit that the answers set (FILES-100).
    pub new: u64,
}

impl Ask {
    /// The words of the question (FILES-95).
    pub fn text(&self) -> String {
        format!(
            "The file tree watches {} folders, and the limit of the watches of the computer is {}. Raise it to {}?",
            grouped(self.folders as u64),
            grouped(self.limit),
            grouped(self.new)
        )
    }
}

/// The question of the limit: the one that shows, and whether the run asked it.
#[derive(Debug, Default)]
pub struct WatchLimit {
    asking: Option<Ask>,
    asked: bool,
}

impl WatchLimit {
    pub fn asking(&self) -> Option<&Ask> {
        self.asking.as_ref()
    }

    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        match msg {
            Msg::Heard { folders, limit: Some(limit) } if !self.asked => {
                (self.asking, self.asked) = (Some(Ask { folders, limit, new: new_limit(limit, folders) }), true);
                Vec::new()
            }
            Msg::Heard { .. } => Vec::new(),
            Msg::Answer(answer) => {
                let Some(ask) = self.asking.take() else { return Vec::new() };
                command(answer, ask.new).map(Out::Type).into_iter().collect()
            }
        }
    }
}

/// The least power of two that is at least the limit plus twice the folders (FILES-100).
pub fn new_limit(limit: u64, folders: usize) -> u64 {
    limit.saturating_add(2 * folders as u64).next_power_of_two()
}

/// The command of an answer: the limit until the restart of the computer (FILES-96), or written
/// to `/etc/sysctl.d` and loaded (FILES-97); none for not now.
fn command(answer: Answer, new: u64) -> Option<String> {
    let set = format!("fs.inotify.max_user_watches={new}");
    let file = "/etc/sysctl.d/90-zendo-inotify.conf";
    match answer {
        Answer::UntilRestart => Some(format!("sudo sysctl -w {set}")),
        Answer::Permanent => Some(format!("echo {set} | sudo tee {file} && sudo sysctl -p {file}")),
        Answer::NotNow => None,
    }
}

/// A number with a comma between each group of three digits.
fn grouped(n: u64) -> String {
    let digits = n.to_string();
    let first = digits.len() % 3;
    let groups = std::iter::once(&digits[..first]).filter(|g| !g.is_empty()).chain(digits.as_bytes()[first..].chunks(3).map(|c| std::str::from_utf8(c).unwrap_or_default()));
    groups.collect::<Vec<_>>().join(",")
}

#[cfg(test)]
#[path = "watch_limit_tests.rs"]
mod tests;
