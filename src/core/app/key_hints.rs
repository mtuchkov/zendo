//! The suggestions of the light model in the key float (docs/zendo/panes/key-hints.md, ADR 0013):
//! one question in the background for each clash; the answer of an older question goes, and the
//! keys of the model pass the free-key rules before they show.
use super::*;
use crate::agent::api::Question;
use crate::keys::{ACTIONS, KeySeq, Keymap, Pane};

/// A key clashed: one question to the model, as a command; the float does not wait (REKEY-3,
/// REKEY-4, REKEY-6). The clash started the question in the model (`rekey::Msg::Message`).
pub(super) fn hints_ask(app: &mut App, cmds: &mut Commands, pressed: KeySeq) {
    let (generation, api, keymap) = app.rekey.question();
    let (Some(api), Some(f)) = (api, app.rekey.float()) else { return };
    let prompt = prompt(keymap, f.target(), pressed, f.message().unwrap_or_default(), &crate::core::app::info::names(app));
    cmds.push(Cmd::AskApi { api: api.clone(), question: Question::Keys(generation), prompt, image: None });
}

/// The answer of the current question gives the checked keys of the model; an answer of an
/// older question, or an error, changes nothing (REKEY-5, REKEY-7, REKEY-13).
pub(crate) fn hints_answer(app: &mut App, generation: u64, text: Option<String>) {
    let text = text.filter(|_| generation == app.rekey.question().0);
    let (Some(text), Some(t)) = (text, app.rekey.float().map(|f| f.target())) else { return };
    let words = answer_keys(&text, |first| crate::keys::begins(&app.keys, t.pane, first));
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let keys = crate::keys::checked(&app.keys, t.pane, t.action, &words);
    app.rekey.update(super::rekey::Msg::Suggested { generation, keys: keys.into_iter().take(3).collect() });
}

/// The keys of an answer of the model: a line, or a part of it between commas, is one key; else
/// each word of it. Two keys with a space are a sequence only where `starts` takes its first key,
/// as `g` of `g d`; else they are two keys, as `alt-t f7` (NAV-19).
fn answer_keys(text: &str, starts: impl Fn(crate::keys::Key) -> bool) -> Vec<String> {
    let trim = |w: &str| w.trim_matches(|c| matches!(c, '`' | '"' | '\'' | '.' | ' ')).to_string();
    // A mark of a list before the key, as `- alt-y`, is no key.
    let unmarked = |w: &str| trim(["- ", "* "].iter().find_map(|m| w.trim_start().strip_prefix(m)).unwrap_or(w));
    let words = |w: String| match crate::keys::KeySeq::parse(&w) {
        Ok(k) if !k.is_seq() || starts(k.first) => vec![w],
        _ => w.split_whitespace().map(trim).collect(),
    };
    text.split(['\n', ',']).map(unmarked).flat_map(words).filter(|w| !w.is_empty()).collect()
}

/// The keymap in effect as the keymap file writes it: `[pane]`, then `action = key, key`.
pub(super) fn keymap_text(map: &Keymap) -> String {
    Pane::ALL
        .iter()
        .map(|p| {
            let rows: Vec<String> = ACTIONS.iter().filter(|a| a.pane == *p).map(|a| format!("{} = {}", a.name, map.keys_of(*p, a.name).iter().map(KeySeq::spec).collect::<Vec<_>>().join(", "))).collect();
            format!("[{}]\n{}\n", p.name(), rows.join("\n"))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The question for the model: the keymap, the action, the old key, the pressed key and why it
/// clashed.
fn prompt(keymap: &str, t: rekey::KeyTarget, pressed: KeySeq, why: &str, names: &crate::setup::config::Names) -> String {
    let help = names.fill(ACTIONS.iter().find(|a| a.pane == t.pane && a.name == t.action).map_or("", |a| a.help));
    format!(
        "You suggest keys for zendo, a terminal app. The keys of an action of a pane come first, then the \
         global keys; where the user types text (write, chat), a key needs ctrl or alt. esc stays fixed. A key \
         can be a sequence of two keys with a space, as g d; a key alone cannot be the first key of a sequence \
         of the same pane.\n\n\
         The keymap in effect:\n{keymap}\n\
         The user changes the key {old} of the action {action} ({help}) in the pane {pane}. The user pressed \
         {new}, but it clashes: {why}.\n\n\
         Suggest three free keys for this action that keep the sense of {old} and {new}; short keys first. \
         Answer only with the keys, one on each line, as the keymap writes them: alt-t, ctrl-shift-y, f7.",
        old = t.key.spec(),
        action = t.action,
        pane = t.pane.name(),
        new = pressed.spec(),
    )
}



#[cfg(test)]
#[path = "key_hints_tests.rs"]
mod tests;
