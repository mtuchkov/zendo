//! The language servers in the app (docs/zendo/language-servers.md, ADR 0037): the parent gives
//! the servers what a step leaves, the news of the runtime and the requests of navigation, and
//! does what they ask: a command, a word in the flash line (COMP-3, COMP-5).
//!
//! Navigation (`code_nav.rs`) takes each answer of its kind: a request that ends because its
//! server stopped or failed comes as `Answer::Failed`. When the user left the document of the
//! request, navigation drops that answer quietly, with no word in the flash line.
use super::{App, Cmd, Commands, Instant, Path, PathBuf, Sub};
use crate::core::lsp::{Held, Msg as LspMsg, News, Other, Out as LspOut, Seen, Shows, Want};
use crate::lsp::client::Kind;

/// The servers of the languages of `[lsp]` of the config `user`.
pub(crate) fn of_config(user: &crate::setup::config::UserConfig) -> crate::core::lsp::Lsp {
    crate::core::lsp::Lsp::of(crate::lsp::languages(&user.lsp))
}

/// The checkout of agent session `n`: its worktree, or the main checkout while it has none.
pub(crate) fn checkout_of(app: &App, n: usize) -> PathBuf {
    app.docs
        .worktree_of(n)
        .map_or_else(|| app.cfg.root.clone(), |wt| app.cfg.root.join(wt))
}

/// The end of each step: the servers follow the active checkout, the document and the text of the
/// note pane, and the time.
pub(crate) fn follow(app: &mut App, cmds: &mut Commands) {
    crate::core::app::code_nav::follow(app, cmds);
    let seen = seen(app);
    let outs = app.lsp.update(LspMsg::Follow(seen));
    let asked = apply(app, cmds, outs);
    debug_assert!(
        asked.is_none(),
        "a step sends no request: no function waits for an answer of the servers here"
    );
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
    let active =
        crate::core::app::new::knows_session(app).then(|| checkout_of(app, app.state.session));
    let held = app.docs.writer().held().map(|(path, editor)| {
        let version = editor.version();
        // The text as a save writes it: with a new line at its end.
        let text = app
            .lsp
            .wants_text(path, version)
            .then(|| editor.text() + "\n");
        Held {
            path: path.to_path_buf(),
            version,
            text,
        }
    });
    Seen {
        now: app.now.instant,
        allowed,
        root: app.cfg.root.clone(),
        active,
        held,
    }
}

/// News of the runtime about the servers. No news makes a request go, so no `Asked` comes back;
/// if one ever did, no root function waits for it, and the fallback tells it
/// (docs/milestones/structural-refactor.md).
pub(crate) fn lsp_news(app: &mut App, cmds: &mut Commands, news: News) {
    let outs = app.lsp.update(LspMsg::News(news, app.now.instant));
    if apply(app, cmds, outs).is_some() {
        // The kind of `Msg::Lsp`: a copy of the news would cost a clone of each answer.
        crate::core::app::unhandled::unhandled_kind(app, cmds, crate::core::app::Msg::LSP_KIND);
    }
}

/// What the servers ask of the app. The answer that a request went (`Asked`) goes back to the
/// function that sent the message, which waits for it.
fn apply(app: &mut App, cmds: &mut Commands, outs: Vec<LspOut>) -> Option<Asked> {
    let mut asked = None;
    for out in outs {
        match out {
            LspOut::Do(command) => cmds.push(Cmd::Lsp(command)),
            LspOut::Say(text) => crate::core::app::info::flash(app, text),
            LspOut::Asked { indexing } => asked = Some(Asked { indexing }),
            LspOut::Answered(want, answer) => {
                crate::core::app::code_nav::answered(app, cmds, want, answer)
            }
        }
    }
    asked
}

/// A request that went to its server: the name of the server while it is in its first indexing,
/// which holds the answer back (NAV-24).
pub(crate) struct Asked {
    pub indexing: Option<String>,
}

/// The message `msg` of a request to the servers, and whether the request went.
fn request(app: &mut App, cmds: &mut Commands, msg: LspMsg) -> Option<Asked> {
    let outs = app.lsp.update(msg);
    apply(app, cmds, outs)
}

/// Ask the server of the open document about the name at the char `column` of the line `line`,
/// both from 0 (NAV-1, NAV-2). The server has the text of the note pane first (LSP-17). Some when
/// the request went: the server of its language runs and answered its handshake.
pub(crate) fn ask(
    app: &mut App,
    cmds: &mut Commands,
    kind: Kind,
    line: usize,
    column: usize,
) -> Option<Asked> {
    follow(app, cmds);
    send(app, cmds, kind, line, column)
}

/// `ask` with the servers as they follow the app already: the end of a step asks the hover of a
/// pause of the pointer (NAV-11).
pub(crate) fn send(
    app: &mut App,
    cmds: &mut Commands,
    kind: Kind,
    line: usize,
    column: usize,
) -> Option<Asked> {
    let path = app.docs.library_view().current.cloned()?;
    request(
        app,
        cmds,
        LspMsg::Ask {
            kind,
            path,
            line,
            column,
            at: app.now.instant,
        },
    )
}

/// A request at no place of a file, to the server of `path`: the calls of a call item, or the
/// symbols of the project (NAV-29, NAV-33). Some when the request went.
pub(crate) fn other(
    app: &mut App,
    cmds: &mut Commands,
    path: PathBuf,
    other: Other,
) -> Option<Asked> {
    request(
        app,
        cmds,
        LspMsg::Other {
            path,
            other,
            at: app.now.instant,
        },
    )
}

/// The request of the kind `want` that waits is not wanted any more (NAV-7).
pub(crate) fn cancel(app: &mut App, cmds: &mut Commands, want: Want) {
    let outs = app.lsp.update(LspMsg::Cancel(want));
    let asked = apply(app, cmds, outs);
    debug_assert!(
        asked.is_none(),
        "a cancel sends no request: no function waits for an answer of the servers here"
    );
}

/// The server of the document of the note pane is ready: it is not in its first indexing (NAV-15,
/// NAV-40).
pub(crate) fn ready(app: &App) -> bool {
    app.docs
        .library_view()
        .current
        .is_some_and(|p| app.lsp.ready(p))
}

/// The name of the server of the file `file` while it is in its first indexing, without a file a
/// server of the active checkout: the list of the Symbols tab says so (NAV-35, NAV-40).
pub fn indexing(app: &App, file: Option<&Path>) -> Option<String> {
    app.lsp.view(file).indexing
}

/// The servers that run: the subscriptions of the core (SUB-1).
pub fn subs(app: &App) -> impl Iterator<Item = Sub> {
    app.lsp.running().into_iter().map(Sub::Lsp)
}

/// The state of the server of the language `language` in `checkout`.
pub fn state<'a>(app: &'a App, checkout: &Path, language: &str) -> &'a crate::core::lsp::State {
    app.lsp.state(&crate::core::lsp::Key {
        checkout: checkout.to_path_buf(),
        language: language.into(),
    })
}

/// What the right end of the tab row shows (NAV-4, LSP-16).
pub fn shows(app: &App) -> Option<Shows> {
    app.lsp.view(None).server
}

/// The time of the next timed change of the servers.
pub(crate) fn wake_at(app: &App) -> Option<Instant> {
    app.lsp.wake_at(app.now.instant)
}

/// The tab row shows a server that reads the code: its animation moves (NAV-4, VIEW-9).
pub(crate) fn animates(app: &App) -> bool {
    matches!(shows(app), Some(Shows::Reading { .. }))
}
