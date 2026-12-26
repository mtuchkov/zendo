//! The language servers in the app (docs/zendo/language-servers.md, ADR 0037): the root gives the
//! code group what a step leaves, and reads what the servers show (COMP-3, COMP-5). The group
//! gives each answer to the part of navigation that waits for its kind: a request that ends
//! because its server stopped or failed comes as `Answer::Failed`, and a request whose user left
//! drops its answer quietly, with no word in the flash line.
use super::{App, Commands, Instant, Path, PathBuf, Sub};
use crate::core::app::code_nav::{comments, hover, occurrences};
use crate::core::app::codenav::code_msg;
use crate::core::app::{code_nav, new};
use crate::core::codenav::{CodeNav, Msg};
use crate::core::shared::lsp::languages;
use crate::core::shared::lsp::shows::Shows;
use crate::core::shared::settings::Settings;

/// The code group with the servers of the languages of `[lsp]` of the config `user`.
pub(in crate::core) fn of_config(user: &Settings) -> CodeNav {
    CodeNav::new(languages(&user.lsp))
}

/// The checkout of agent session `n`: its worktree, or the main checkout while it has none.
pub(in crate::core) fn checkout_of(app: &App, n: usize) -> PathBuf {
    app.docs
        .worktree_of(n)
        .map_or_else(|| app.cfg.root.clone(), |wt| app.cfg.root.join(wt))
}

/// The end of each step: the servers follow the active checkout, the document and the text of the
/// note pane, and the time.
pub(in crate::core) fn follow(app: &mut App, cmds: &mut Commands) {
    code_nav::follow(app, cmds);
    let seen = seen(app);
    let asked = code_msg(app, cmds, seen).asked;
    debug_assert!(
        asked.is_none(),
        "a step sends no request: no function waits for an answer of the servers here"
    );
    hover::follow(app, cmds);
    occurrences::follow(app, cmds);
    comments::follow(app, cmds);
}

/// What the servers see of the app now. The location is trusted when the start went on (TRUST-2)
/// and the run has the trust (`untrusted`); an error of `[lsp]` turns the servers off (PROFILE-14).
fn seen(app: &App) -> Msg {
    let env = &app.cfg.agent_env;
    let allowed = env.untrusted.is_none() && !env.off.contains_key("lsp");
    // The start knows the agent session and its worktree after the state and the first look.
    let active = new::knows_session(app).then(|| checkout_of(app, app.state.session));
    let held = app.docs.held_version().map(|(path, version)| {
        // The text as a save writes it: with a new line at its end.
        let text = app
            .codenav
            .wants_text(path, version)
            .then(|| app.docs.held_text().unwrap_or_default() + "\n");
        (path.to_path_buf(), version, text)
    });
    Msg::servers(app.now.instant, allowed, app.cfg.root.clone(), active, held)
}

/// The server of the document of the note pane is ready: it is not in its first indexing (NAV-15,
/// NAV-40).
pub(in crate::core) fn ready(app: &App) -> bool {
    app.docs
        .library_view()
        .current
        .is_some_and(|p| app.codenav.ready(p))
}

/// The name of the server of the file `file` while it is in its first indexing, without a file a
/// server of the active checkout: the list of the Symbols tab says so (NAV-35, NAV-40).
pub fn indexing(app: &App, file: Option<&Path>) -> Option<String> {
    app.codenav.indexing(file)
}

/// The servers that run: the subscriptions of the core (SUB-1).
pub fn subs(app: &App) -> impl Iterator<Item = Sub> {
    app.codenav.subs().into_iter().map(Sub::Code)
}

/// What the right end of the tab row shows (NAV-4, LSP-16).
pub fn shows(app: &App) -> Option<Shows> {
    app.codenav.server()
}

/// The time of the next timed change of the servers.
pub(in crate::core) fn wake_at(app: &App) -> Option<Instant> {
    app.codenav.wake_at(app.now.instant)
}

/// The tab row shows a server that reads the code: its animation moves (NAV-4, VIEW-9).
pub(in crate::core) fn animates(app: &App) -> bool {
    matches!(shows(app), Some(Shows::Reading { .. }))
}
