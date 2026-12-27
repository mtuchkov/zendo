//! The answers of a server to the requests of the connection (ADR 0037): each becomes the event of
//! its ticket, with the chars of its columns from the texts of zendo or the files on disk. The
//! item of a call hierarchy asks its calls with the same ticket (NAV-29).

use super::{Conn, Pending, Texts, Want};
use crate::core::shared::lsp::client::{Answer, Event};
use crate::lsp::answers::{files, hover_text, places};
use crate::lsp::symbols::{self, Raw, first_item, occurrences, raws};
use crate::lsp::tokens::{comment_lines, decode};
use serde_json::Value;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

impl Conn {
    /// The answer to the request `id`: the event of its ticket, when the ticket still wants it.
    pub(super) async fn answered(&mut self, id: u64, m: &Value) {
        let Some(Pending { ticket, want, text }) = self.pending.remove(&id) else {
            return;
        };
        if self.tickets.get(&ticket) == Some(&id) {
            self.tickets.remove(&ticket);
        }
        let result = &m["result"];
        if let Some(e) = m.get("error") {
            let why = e["message"]
                .as_str()
                .unwrap_or("an error without a message")
                .to_string();
            return self.emit(Event::Answer {
                ticket,
                answer: Answer::Failed(why),
            });
        }
        if let Want::Prepare { outgoing } = want {
            return self.prepared(ticket, outgoing, result);
        }
        let raws = match &want {
            Want::Calls { outgoing, from } => raws(result, Some((*outgoing, from))),
            Want::Symbols => raws(result, None),
            _ => Vec::new(),
        };
        let needed = match &want {
            Want::Places => files(result),
            Want::Tokens(path) | Want::Occurrences(path) => vec![path.clone()],
            Want::Calls { .. } | Want::Symbols => symbols::files(&raws),
            Want::Hover | Want::Prepare { .. } => Vec::new(),
        };
        let needed = needed
            .into_iter()
            .filter(|p| text.as_ref().is_none_or(|(own, _)| own != p))
            .collect();
        let mut texts = self.texts(needed).await;
        texts.extend(text);
        let answer = self.answer(want, result, raws, &texts);
        self.emit(Event::Answer { ticket, answer });
    }

    /// The answer of `want` from `result` and the symbols `raws`, with the chars of its columns
    /// from `texts`.
    fn answer(&self, want: Want, result: &Value, raws: Vec<Raw>, texts: &Texts) -> Answer {
        let lines: HashMap<&Path, Vec<&str>> = texts
            .iter()
            .map(|(p, t)| (p.as_path(), t.lines().collect()))
            .collect();
        let line = |path: &Path, k: usize| {
            lines
                .get(path)
                .and_then(|l| l.get(k))
                .map(|l| l.to_string())
        };
        match want {
            Want::Places => Answer::Places(places(result, self.encoding, &line)),
            Want::Hover => Answer::Hover(hover_text(result)),
            Want::Tokens(path) => {
                let data: Vec<u32> = result["data"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|n| n.as_u64())
                    .map(|n| n as u32)
                    .collect();
                let tokens = decode(&data, &self.legend, self.encoding, &|k| line(&path, k));
                Answer::Comments(comment_lines(&tokens, &|k| line(&path, k)))
            }
            Want::Occurrences(path) => {
                Answer::Occurrences(occurrences(result, self.encoding, &|k| line(&path, k)))
            }
            Want::Calls { .. } | Want::Symbols | Want::Prepare { .. } => {
                Answer::Symbols(symbols::symbols(raws, self.encoding, &line))
            }
        }
    }

    /// The item of the function at the place of a request of calls came: its calls are asked with
    /// the same ticket; no item: no call.
    fn prepared(&mut self, ticket: u64, outgoing: bool, result: &Value) {
        let Some(item) = first_item(result) else {
            return self.emit(Event::Answer {
                ticket,
                answer: Answer::Symbols(Vec::new()),
            });
        };
        if self.calls(ticket, item, outgoing).is_err() {
            self.emit(Event::Answer {
                ticket,
                answer: Answer::Failed("the input of the server broke".into()),
            });
        }
    }

    /// The texts of `paths` as zendo has them: the text that zendo gave, else the file on disk, as
    /// `Disk` reads it.
    async fn texts(&self, paths: Vec<PathBuf>) -> Texts {
        let (given, disk): (Vec<PathBuf>, Vec<PathBuf>) =
            paths.into_iter().partition(|p| self.docs.contains_key(p));
        let mut out: Texts = given
            .into_iter()
            .filter_map(|p| self.docs.get(&p).map(|(_, t)| (p.clone(), t.clone())))
            .collect();
        out.extend(self.disk.answer(disk).await);
        out
    }
}
