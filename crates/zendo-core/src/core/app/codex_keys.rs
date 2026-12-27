//! The keys and the clicks of the popups of the machine: the trust of the hooks of zendo in Codex
//! (CODEXCLI-6), the font recipe (CMD-31) and the syntaxes (SYNTAX-2).
use super::{App, Commands, KeyCode, KeyEvent};
use crate::core::app::target::Pointed;
use crate::core::app::{overlays, syntax_question};
use crate::core::machine::codex_trust::{Answer, Msg as TrustMsg};

/// A key of the popup `top` of the machine.
pub(in crate::core) fn key(
    app: &mut App,
    cmds: &mut Commands,
    top: overlays::Overlay,
    k: &KeyEvent,
) {
    match top {
        overlays::Overlay::RecipeQuestion => key_recipe(app, cmds, k),
        overlays::Overlay::SyntaxQuestion => syntax_question::key(app, cmds, k),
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
        super::codex_hooks::trust_msg(app, cmds, TrustMsg::Answer(chosen));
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
        super::codex_hooks::trust_msg(app, cmds, TrustMsg::RecipeAnswer(yes));
    }
}

/// A click on an answer of the popup `top` of the machine: only an answer of that popup counts,
/// not one of a popup under it.
pub(in crate::core) fn click(
    app: &mut App,
    cmds: &mut Commands,
    top: overlays::Overlay,
    p: &Pointed,
) {
    use crate::core::app::overlays::Overlay;
    use crate::core::app::target::Target;
    match top {
        Overlay::RecipeQuestion => {
            if let Some(yes) = p.find(|t| {
                if let Target::RecipeAnswer(yes) = t {
                    Some(*yes)
                } else {
                    None
                }
            }) {
                super::codex_hooks::trust_msg(app, cmds, TrustMsg::RecipeAnswer(yes));
            }
        }
        Overlay::SyntaxQuestion => syntax_question::click(app, cmds, p),
        _ => {
            if let Some(chosen) = p.find(|t| {
                if let Target::CodexAnswer(a) = t {
                    Some(*a)
                } else {
                    None
                }
            }) {
                super::codex_hooks::trust_msg(app, cmds, TrustMsg::Answer(chosen));
            }
        }
    }
}
