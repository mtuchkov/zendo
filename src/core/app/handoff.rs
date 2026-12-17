//! The command line of the hand-off of the thread to the command-line tool of the agent.
use crate::core::shared::profile::{Kind, Profile};
use crate::core::shared::session;

/// The command line of the hand-off (`ctrl-o`), from a profile: only Claude Code gets the options
/// of Claude Code (CODEXCLI-1, CODEXCLI-2).
pub fn handoff_command(profile: &Profile) -> Option<session::Command> {
    let args = profile.handoff?.iter().map(|s| s.to_string()).collect();
    Some(session::Command {
        program: profile.cli.into(),
        args,
        claude: profile.kind == Kind::Claude,
        codex: (profile.kind == Kind::Codex).then_some(false),
    })
}
