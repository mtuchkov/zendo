//! The language servers in the app (docs/zendo/language-servers.md, ADR 0037): the parent gives
//! the servers what a step leaves, the news of the runtime and the requests of navigation, and
//! does what they ask: a command, a word in the flash line (COMP-3, COMP-5).
//!
//! Navigation (`code_nav.rs`) takes each answer of its kind: a request that ends because its
//! server stopped or failed comes as `Answer::Failed`. When the user left the document of the
//! request, navigation drops that answer quietly, with no word in the flash line.
use super::*;
use crate::core::lsp::{Held, LspCmd, Msg as LspMsg, News, Other, Out as LspOut, Seen, Shows, Want};
use crate::lsp::client::{self, Answer, Kind};

/// The servers of the languages of `[lsp]` of the config `user`.
pub(crate) fn of_config(user: &crate::setup::config::UserConfig) -> crate::core::lsp::Lsp {
    crate::core::lsp::Lsp::of(crate::lsp::languages(&user.lsp))
}

/// The checkout of agent session `n`: its worktree, or the main checkout while it has none.
pub(crate) fn checkout_of(app: &App, n: usize) -> PathBuf {
    app.docs.files().worktree_of(n).map_or_else(|| app.cfg.root.clone(), |wt| app.cfg.root.join(wt))
}

/// The end of each step: the servers follow the active checkout, the document and the text of the
/// note pane, and the time.
pub(crate) fn follow(app: &mut App, cmds: &mut Commands) {
    crate::core::app::code_nav::follow(app, cmds);
    let seen = seen(app);
    let outs = app.lsp.update(LspMsg::Follow(seen));
    apply(app, cmds, outs);
    crate::core::app::code_nav::hover::follow(app, cmds);
    crate::core::app::code_nav::occurrences::follow(app, cmds);
    crate::core::app::code_nav::comments::follow(app, cmds);
}

/// What the servers see of the app now. The location is trusted when the start went on (TRUST-2)
/// and the run has the trust (`untrusted`); an error of `[lsp]` turns the servers off (PROFILE-14).
fn seen(app: &App) -> Seen {
    let env = &app.cfg.agent_env;
    let allowed = env.untrusted.is_none() && !env.off.contains_key("lsp");
    // The start knows the agent session and its worktree after the state and the first look.
    let active = crate::core::app::new::knows_session(app).then(|| checkout_of(app, app.state.session));
    let held = app.docs.writer().held().map(|(path, editor)| {
        let version = editor.version();
        // The text as a save writes it: with a new line at its end.
        let text = app.lsp.wants_text(path, version).then(|| editor.text() + "\n");
        Held { path: path.to_path_buf(), version, text }
    });
    Seen { now: app.now.instant, allowed, root: app.cfg.root.clone(), active, held }
}

/// News of the runtime about the servers.
pub(crate) fn lsp_news(app: &mut App, cmds: &mut Commands, news: News) {
    let outs = app.lsp.update(LspMsg::News(news, app.now.instant));
    apply(app, cmds, outs);
}

fn apply(app: &mut App, cmds: &mut Commands, outs: Vec<LspOut>) {
    for out in outs {
        match out {
            LspOut::Do(command) => cmds.push(Cmd::Lsp(command)),
            LspOut::Say(text) => crate::core::app::info::flash(app, text),
            LspOut::Answered(want) => crate::core::app::code_nav::answered(app, cmds, want),
        }
    }
}

/// Ask the server of the open document about the name at the char `column` of the line `line`,
/// both from 0 (NAV-1, NAV-2). The server has the text of the note pane first (LSP-17). True when
/// the request went: the server of its language runs and answered its handshake.
pub fn ask(app: &mut App, cmds: &mut Commands, kind: Kind, line: usize, column: usize) -> bool {
    follow(app, cmds);
    send(app, cmds, kind, line, column)
}

/// `ask` with the servers as they follow the app already: the end of a step asks the hover of a
/// pause of the pointer (NAV-11).
pub(crate) fn send(app: &mut App, cmds: &mut Commands, kind: Kind, line: usize, column: usize) -> bool {
    let Some(path) = app.docs.files().current().cloned() else {
        return false;
    };
    let outs = app.lsp.update(LspMsg::Ask { kind, path, line, column, at: app.now.instant });
    let asked = outs.iter().any(|out| matches!(out, LspOut::Do(LspCmd::Send(_, client::Cmd::Ask { .. }))));
    apply(app, cmds, outs);
    asked
}

/// A request at no place of a file, to the server of `path`: the calls of a call item, or the
/// symbols of the project (NAV-29, NAV-33). True when the request went.
pub(crate) fn other(app: &mut App, cmds: &mut Commands, path: PathBuf, other: Other) -> bool {
    let outs = app.lsp.update(LspMsg::Other { path, other, at: app.now.instant });
    let asked = outs.iter().any(|out| matches!(out, LspOut::Do(LspCmd::Send(..))));
    apply(app, cmds, outs);
    asked
}

/// The request of the kind `want` that waits is not wanted any more (NAV-7).
pub(crate) fn cancel(app: &mut App, cmds: &mut Commands, want: Want) {
    let outs = app.lsp.update(LspMsg::Cancel(want));
    apply(app, cmds, outs);
}

/// The server of the document of the note pane is ready: it is not in its first indexing (NAV-15,
/// NAV-40).
pub(crate) fn ready(app: &App) -> bool {
    app.docs.files().current().is_some_and(|p| app.lsp.ready(p))
}

/// The name of the server of the active checkout while it is in its first indexing (NAV-24,
/// NAV-35, NAV-40).
pub fn indexing(app: &App) -> Option<String> {
    app.lsp.indexing()
}

/// The name of the server of the file `path` while it is in its first indexing: a request on the
/// file waits for it (NAV-24, NAV-35, NAV-40).
pub fn indexing_of(app: &App, path: &Path) -> Option<String> {
    app.lsp.indexing_of(path)
}

/// The latest answer of the kind `want` (TICKET-2).
pub fn answer(app: &App, want: Want) -> Option<&Answer> {
    app.lsp.answer(want)
}

/// The servers that run: the subscriptions of the core (SUB-1).
pub fn subs(app: &App) -> impl Iterator<Item = Sub> {
    app.lsp.running().into_iter().map(Sub::Lsp)
}

/// The state of the server of the language `language` in `checkout`.
pub fn state<'a>(app: &'a App, checkout: &Path, language: &str) -> &'a crate::core::lsp::State {
    app.lsp.state(&crate::core::lsp::Key { checkout: checkout.to_path_buf(), language: language.into() })
}

/// What the right end of the tab row shows (NAV-4, LSP-16).
pub fn shows(app: &App) -> Option<Shows> {
    app.lsp.shows()
}

/// The time of the next timed change of the servers.
pub(crate) fn wake_at(app: &App) -> Option<Instant> {
    app.lsp.wake_at(app.now.instant)
}

/// The tab row shows a server that reads the code: its animation moves (VIEW-9).
pub(crate) fn animates(app: &App) -> bool {
    app.lsp.animates()
}
