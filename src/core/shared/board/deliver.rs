//! The text of a message for the agent and for the chat (BOARD-1, BOARD-8, BOARD-11).

use super::Msg;
use crate::text::session_ids;

/// The message as the agent gets it: in a tag with the sender, the id, the kind and where its
/// responses go (BOARD-11).
pub fn tagged(m: &Msg) -> String {
    let mut attrs = format!(
        "from=\"{}\" id=\"{}\" kind=\"{}\"",
        session_ids::show(m.from),
        m.id,
        m.kind.name()
    );
    if let Some(s) = m.status {
        attrs.push_str(&format!(" status=\"{}\"", s.name()));
    }
    if let Some(r) = &m.in_reply_to {
        attrs.push_str(&format!(" in_reply_to=\"{r}\""));
    }
    if m.kind.initiation() {
        attrs.push_str(&format!(" reply_to=\"{}\"", m.responses_to()));
    }
    if let Some(to) = &m.to {
        attrs.push_str(&format!(" to=\"{to}\""));
    }
    format!("<zendo_message {attrs}>\n{}\n</zendo_message>", m.text)
}

/// The message as the chat shows it: `from 3 · <name>` and the text (BOARD-11).
pub fn label(m: &Msg, name: &str) -> String {
    let from = session_ids::show(m.from);
    let who = if name.is_empty() {
        format!("from {from}")
    } else {
        format!("from {from} · {name}")
    };
    let kind = match m.status {
        Some(s) => format!("{} {}", m.kind.name(), s.name()),
        None => m.kind.name().to_string(),
    };
    format!("{who} · {kind}: {}", m.text)
}

#[cfg(test)]
#[path = "deliver_tests.rs"]
mod tests;
