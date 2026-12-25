//! The title and the front matter that the agent adds when a file has none, as a component
//! (COMP-1, COMP-4). After write mode the file waits for a question; the component says which
//! parts the file lacks and how the answer goes in. The root gives the text of the file and
//! writes the text (COMP-7).
use std::collections::VecDeque;

pub const META_PROMPT: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../resources/add-metadata.md"
));

/// The files that wait for a title or front matter from the agent, after write mode.
#[derive(Clone, Debug, Default)]
pub struct Metadata {
    waiting: VecDeque<String>,
    /// The answer of the agent for a file, which waits for the text of the file now.
    answered: Option<Answered>,
}

/// The answer of the agent for the file `rel`, which lacked `meta`; `failed`: the error of the turn.
#[derive(Clone, Debug)]
struct Answered {
    rel: String,
    meta: Meta,
    answer: String,
    failed: Option<String>,
}

/// A message of the metadata.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Msg {
    /// After write mode, the file `rel` lacks a title or front matter.
    Ask(String),
    /// After write mode, the file `rel` lacks a title or front matter, or not: it waits when it
    /// lacks one (NOTE-22, NOTE-23).
    Want { rel: String, lacks: bool },
    /// The agent can take the next file that waits.
    Next,
    /// The turn for `rel` ended with `answer`, or failed with `failed`; `now` is the text of the
    /// file now, and `meta` what it lacked.
    Done {
        rel: String,
        meta: Meta,
        now: String,
        answer: String,
        failed: Option<String>,
    },
    /// The turn for `rel`, which lacked `meta`, ended with `answer`, or failed with `failed`: the
    /// answer waits for the text of the file now.
    Answered {
        rel: String,
        meta: Meta,
        answer: String,
        failed: Option<String>,
    },
    /// The text of the file `rel` now, none when it is not open: the answer that waits goes in.
    Now { rel: String, now: Option<String> },
}

/// What the metadata tell their parent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Out {
    /// A file waits: the agent has to run.
    Waits,
    /// Ask the agent for what the file `rel` lacks.
    Ask(String),
    /// Write `text` into the file `rel`; `what` went in.
    Write {
        rel: String,
        text: String,
        what: &'static str,
    },
    /// A line for the status bar.
    Flash(String),
    /// The answer for the file `rel` came: it needs the text of the file now.
    Text(String),
}

impl Metadata {
    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        match msg {
            Msg::Want { rel, lacks: true } => self.update(Msg::Ask(rel)),
            Msg::Want { lacks: false, .. } => vec![],
            Msg::Ask(rel) if self.waiting.contains(&rel) => vec![],
            Msg::Ask(rel) => {
                self.waiting.push_back(rel);
                vec![Out::Waits]
            }
            Msg::Next => self.waiting.pop_front().map(Out::Ask).into_iter().collect(),
            Msg::Done {
                rel,
                meta,
                now,
                answer,
                failed,
            } => done(rel, meta, &now, &answer, failed).into_iter().collect(),
            Msg::Answered {
                rel,
                meta,
                answer,
                failed,
            } => {
                let text = Out::Text(rel.clone());
                self.answered = Some(Answered {
                    rel,
                    meta,
                    answer,
                    failed,
                });
                vec![text]
            }
            Msg::Now { rel, now } => self.now(&rel, now),
        }
    }

    /// The text of the file `rel` now: the answer for it goes in; with no text, it goes.
    fn now(&mut self, rel: &str, now: Option<String>) -> Vec<Out> {
        let Some(a) = self.answered.take_if(|a| a.rel == rel) else {
            return vec![];
        };
        now.and_then(|now| done(a.rel, a.meta, &now, &a.answer, a.failed))
            .into_iter()
            .collect()
    }

    /// The file `rel` waits for its question.
    #[cfg(test)]
    pub fn waits(&self, rel: &str) -> bool {
        self.waiting.iter().any(|r| r == rel)
    }
}

/// The text with what the answer brings, or the error of the turn.
fn done(rel: String, meta: Meta, now: &str, answer: &str, failed: Option<String>) -> Option<Out> {
    let (title, front) = parse_meta(answer);
    let Some(text) = with_meta(now, meta, title.as_deref(), front.as_deref()) else {
        return failed.map(|e| {
            Out::Flash(format!(
                "no title from the agent: {}",
                e.lines().next().unwrap_or("")
            ))
        });
    };
    let what = match (title.is_some() && meta.title, front.is_some() && meta.front) {
        (true, true) => "a title and front matter",
        (true, false) => "a title",
        _ => "front matter",
    };
    Some(Out::Write { rel, text, what })
}

/// What a markdown file with the text `text` needs from the agent: a title, front matter. A note
/// gets no front matter.
pub fn needs(text: &str, note: bool) -> Option<Meta> {
    if text.trim().is_empty() {
        return None;
    }
    let (front, body) = split_front(text);
    let title = !body
        .lines()
        .find(|l| !l.trim().is_empty())
        .is_some_and(|l| l.starts_with("# "));
    let meta = Meta {
        title,
        front: front.is_none() && !note,
    };
    (meta.title || meta.front).then_some(meta)
}

/// What a file gets from the agent after write mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Meta {
    pub title: bool,
    pub front: bool,
}

/// The front matter (without its `---` lines), and the rest.
fn split_front(text: &str) -> (Option<&str>, &str) {
    if let Some(rest) = text.strip_prefix("---\n")
        && let Some(end) = rest
            .find("\n---\n")
            .map(|i| (i, i + 5))
            .or_else(|| rest.strip_suffix("\n---").map(|r| (r.len(), rest.len())))
    {
        return (Some(&rest[..end.0]), &rest[end.1..]);
    }
    (None, text)
}

/// The question for the agent on the day `today`: the parts `meta` that the file `rel` lacks,
/// and its text.
pub fn question(meta: Meta, today: &str, rel: &str, text: &str) -> String {
    let parts = [
        (meta.title, "TITLE: <the title>\n"),
        (meta.front, "FRONT MATTER:\n<the YAML lines>\n"),
    ];
    let parts: String = parts
        .iter()
        .filter(|(on, _)| *on)
        .map(|(_, part)| *part)
        .collect();
    prompt(&parts, today, rel, text)
}

/// The question for the agent: the parts that the file `rel` lacks, and its text.
pub fn prompt(parts: &str, today: &str, rel: &str, text: &str) -> String {
    META_PROMPT
        .replace("{{PARTS}}", parts)
        .replace("{{TODAY}}", today)
        .replace("{{FILE}}", rel)
        .replace("{{TEXT}}", text)
}

/// The title and the front matter in the answer of the agent.
pub fn parse_meta(answer: &str) -> (Option<String>, Option<String>) {
    let mut title = None;
    let mut front: Option<Vec<String>> = None;
    for line in answer.lines() {
        let t = line.trim_end();
        if let Some(v) = t.trim_start().strip_prefix("TITLE:") {
            let v = v
                .trim()
                .trim_matches(|c| c == '"' || c == '\'' || c == '#')
                .trim()
                .to_string();
            if !v.is_empty() {
                title = Some(v);
            }
            continue;
        }
        if t.trim_start().starts_with("FRONT MATTER:") {
            front = Some(Vec::new());
            continue;
        }
        if t.trim() == "END" {
            break;
        }
        if let Some(f) = front.as_mut()
            && !t.trim().is_empty()
            && t.trim() != "---"
            && !t.trim_start().starts_with("```")
        {
            f.push(t.to_string());
        }
    }
    (title, front.filter(|f| !f.is_empty()).map(|f| f.join("\n")))
}

/// The text with the title and the front matter in, when the file still lacks them. None: nothing to add.
fn with_meta(text: &str, meta: Meta, title: Option<&str>, front: Option<&str>) -> Option<String> {
    let (old_front, body) = split_front(text);
    let add_front = meta.front && old_front.is_none() && front.is_some();
    let has_title = body
        .lines()
        .find(|l| !l.trim().is_empty())
        .is_some_and(|l| l.starts_with("# "));
    let add_title = meta.title && !has_title && title.is_some();
    if !add_front && !add_title {
        return None;
    }
    let mut out = String::new();
    match (add_front, old_front) {
        (true, _) => out.push_str(&format!("---\n{}\n---\n\n", front.expect("checked").trim())),
        (false, Some(f)) => out.push_str(&format!("---\n{f}\n---\n")),
        _ => {}
    }
    let mut body = if add_front || add_title {
        body.trim_start_matches('\n')
    } else {
        body
    };
    if add_title {
        let t = title.expect("checked");
        // A first line that is the title without `#` becomes the title.
        if let Some((first, rest)) = body.split_once('\n')
            && first.trim().eq_ignore_ascii_case(t.trim())
        {
            body = rest.trim_start_matches('\n');
        }
        out.push_str(&format!("# {t}\n\n"));
    }
    out.push_str(body);
    Some(out)
}

#[cfg(test)]
#[path = "meta_tests.rs"]
mod tests;
