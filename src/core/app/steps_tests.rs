//! The view of a click on the file of a step.
use super::*;

/// A change of one part of the model.
type Part = fn(&mut App, &mut Commands);

// INTER-9, TICKET-1 (A5R-40, A5R-50): each part of the view of a click counts alone: the
// session, the document, the mode, the view of the tree and the session view. A change of one of
// them makes another view, where the answer of the click opens nothing.
#[test]
fn each_part_of_the_view_of_a_click_counts() {
    use crate::core::app::files_apply::docs_msg;
    let parts: [(&str, Part); 5] = [
        ("session", |app, _| app.state.session = 1),
        ("document", |app, cmds| {
            docs_msg(
                app,
                cmds,
                crate::core::docs::Msg::Library(crate::core::library::Msg::Open {
                    path: "/elsewhere/b.md".into(),
                    at: app.now.instant,
                }),
            )
        }),
        ("mode", |app, cmds| {
            docs_msg(
                app,
                cmds,
                crate::core::docs::Msg::Editor(crate::core::editor::Msg::Mode(Mode::Write)),
            )
        }),
        ("tree view", |app, _| app.state.tree_view = "text".into()),
        ("session view", |app, cmds| {
            crate::core::app::events::agent_msg(
                app,
                cmds,
                crate::core::agent::Msg::Terms(crate::core::terms_io::choice::Msg::View(Some(0))),
            )
        }),
    ];
    let unseen: Vec<&str> = parts
        .into_iter()
        .filter(|(_, change)| {
            let mut app = crate::core::app::new::tests::app();
            let before = view_of(&app);
            change(&mut app, &mut Commands::default());
            view_of(&app) == before
        })
        .map(|(name, _)| name)
        .collect();
    assert!(
        unseen.is_empty(),
        "a change that the view of the click does not see: {unseen:?}"
    );
}
