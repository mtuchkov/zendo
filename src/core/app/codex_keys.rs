//! The keys and the clicks of the popups of the machine: the trust of the hooks of zendo in Codex
//! (CODEXCLI-6) and the font recipe (CMD-31).
use super::*;
use crate::core::codex_trust::Answer;

/// A key of the popup `top` of the machine.
pub(crate) fn key(app: &mut App, cmds: &mut Commands, top: crate::core::app::overlays::Overlay, k: &KeyEvent) {
    match top {
        crate::core::app::overlays::Overlay::RecipeQuestion => key_recipe(app, cmds, k),
        _ => key_trust(app, cmds, k),
    }
}

/// A key of the popup of the trust: `yes` and `ok` trust, `other` trusts in Codex, `no` and `esc`
/// do not.
fn key_trust(app: &mut App, cmds: &mut Commands, k: &KeyEvent) {
    use crate::keys::QuestionAct;
    let chosen = match app.keys.get::<QuestionAct>(k) {
        Some(QuestionAct::Yes | QuestionAct::Ok) => Some(Answer::Trust),
        Some(QuestionAct::Other) => Some(Answer::InCodex),
        Some(QuestionAct::No) => Some(Answer::No),
        _ => (k.code == KeyCode::Esc).then_some(Answer::No),
    };
    if let Some(chosen) = chosen {
        super::codex_hooks::answer(app, cmds, chosen);
    }
}

/// A key of the popup of the font recipe: `yes` and `ok` say yes, `no` and `esc` no.
fn key_recipe(app: &mut App, cmds: &mut Commands, k: &KeyEvent) {
    use crate::keys::QuestionAct;
    let yes = match app.keys.get::<QuestionAct>(k) {
        Some(QuestionAct::Yes | QuestionAct::Ok) => Some(true),
        Some(QuestionAct::No) => Some(false),
        _ => (k.code == KeyCode::Esc).then_some(false),
    };
    if let Some(yes) = yes {
        super::codex_hooks::answer_recipe(app, cmds, yes);
    }
}

/// A click on an answer of a popup of the machine.
pub(crate) fn click(app: &mut App, cmds: &mut Commands, p: &crate::core::app::target::Pointed) {
    use crate::core::app::target::Target;
    if let Some(chosen) = p.find(|t| if let Target::CodexAnswer(a) = t { Some(*a) } else { None }) {
        super::codex_hooks::answer(app, cmds, chosen);
    } else if let Some(yes) = p.find(|t| if let Target::RecipeAnswer(yes) = t { Some(*yes) } else { None }) {
        super::codex_hooks::answer_recipe(app, cmds, yes);
    }
}
