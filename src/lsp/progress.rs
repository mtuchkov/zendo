//! The progress of a language server while it reads the code (ADR 0037, NAV-4): the works that the
//! server opens with `$/progress` and a `begin`, reports on, and ends.

use serde_json::Value;

/// The state of the works of a server: the titles of the open works, the one that changed last at
/// the end, and the percentage of that work. While a work is open, the server reads the code; the
/// core tells the checks among them by their titles (LSP-23).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Progress {
    pub titles: Vec<String>,
    pub percent: Option<u32>,
}

impl Progress {
    /// True while a work is open: the server reads the code (NAV-4).
    pub fn reading(&self) -> bool {
        !self.titles.is_empty()
    }

    /// The title of the work that changed last.
    pub fn title(&self) -> Option<&String> {
        self.titles.last()
    }
}

/// The works that are open, by their tokens, the one that changed last at the end.
#[derive(Default)]
pub struct Works {
    open: Vec<(String, String, Option<u32>)>,
}

impl Works {
    /// The state after the params of a `$/progress`; none when they change no work.
    pub fn apply(&mut self, params: &Value) -> Option<Progress> {
        // The JSON of the token: the text "1" and the number 1 are two tokens.
        let token = match &params["token"] {
            t @ (Value::String(_) | Value::Number(_)) => t.to_string(),
            _ => return None,
        };
        let value = &params["value"];
        let percent = value["percentage"].as_u64().and_then(|p| u32::try_from(p).ok());
        let at = self.open.iter().position(|(t, _, _)| *t == token);
        match (value["kind"].as_str()?, at) {
            ("begin", _) => {
                at.map(|k| self.open.remove(k));
                self.open.push((token, value["title"].as_str().unwrap_or_default().to_string(), percent));
            }
            ("report", Some(k)) => {
                let (token, title, old) = self.open.remove(k);
                self.open.push((token, title, percent.or(old)));
            }
            ("end", Some(k)) => drop(self.open.remove(k)),
            _ => return None,
        }
        Some(self.state())
    }

    /// True while a work is open: the server reads the code.
    pub fn reading(&self) -> bool {
        !self.open.is_empty()
    }

    fn state(&self) -> Progress {
        let titles = self.open.iter().map(|(_, t, _)| t.clone()).collect();
        Progress { titles, percent: self.open.last().and_then(|(_, _, p)| *p) }
    }
}

#[cfg(test)]
#[path = "progress_tests.rs"]
mod tests;
