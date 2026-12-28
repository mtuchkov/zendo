use super::steering_of;
use crate::core::shared::agent::Steering;
use crate::core::shared::profile::Kind;

// INTER-1, CLAUDE-78, CLAUDE-79, CLAUDE-14: the adapter of zendo holds messages; Claude with
// another adapter cannot steer and needs the adapter of zendo; Codex reads at its next step; any
// other agent cannot steer. The profile decides: the pinned adapter of Codex takes a steering
// request; the name and the announcement decide only for a command of the user.
#[test]
fn the_profile_and_the_announcement_decide_the_steering() {
    let cases = [
        (Kind::Claude, None, Some(1), true, Steering::Hold),
        (Kind::Claude, None, None, true, Steering::NoAdapter),
        (Kind::Codex, None, None, true, Steering::NextStep),
        (Kind::Codex, None, None, false, Steering::NextStep),
        (
            Kind::Other,
            Some("codex-acp"),
            None,
            false,
            Steering::Cannot,
        ),
        (Kind::Other, Some("my-agent"), None, true, Steering::Cannot),
        (
            Kind::Other,
            Some("codex-acp"),
            None,
            true,
            Steering::NextStep,
        ),
        (
            Kind::Other,
            Some("claude-agent-acp"),
            None,
            true,
            Steering::NoAdapter,
        ),
        (
            Kind::Other,
            Some("zendo-mock-agent"),
            Some(1),
            true,
            Steering::Hold,
        ),
        (Kind::Claude, Some("codex"), None, true, Steering::NoAdapter),
    ];
    for (kind, name, zendo, steers, want) in cases {
        assert_eq!(
            steering_of(kind, name, zendo, steers),
            want,
            "{kind:?} {name:?} {zendo:?}"
        );
    }
}
