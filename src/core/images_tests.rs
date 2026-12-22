use super::{IMAGE_PREFIX, ImageNames, Msg, Out, PathBuf, image_name};

// CLAUDE-37: the name is the last line with letters, in lowercase words, not longer than 24 chars.
#[test]
fn the_name_of_an_image_is_short_lowercase_words() {
    assert_eq!(image_name("Login Form").as_deref(), Some("login form"));
    assert_eq!(
        image_name("Here it is:\n`error dialog`.\n").as_deref(),
        Some("error dialog")
    );
    assert_eq!(
        image_name("terminal-window with very long words").as_deref(),
        Some("terminal-window with")
    );
    assert_eq!(
        image_name("abcdefghijklmnopqrstuvwxyz0").as_deref(),
        Some("abcdefghijklmnopqrstuvwx")
    );
    assert_eq!(image_name("\n...\n"), None);
}

// COMP-4, ADR 0008, CLAUDE-37, NAMES-15: the API names the image when it answers; else a throwaway
// session does, where the agent takes images; its answer comes in parts and goes with the turn.
#[test]
fn the_name_of_an_image_comes_in_parts() {
    let (mut m, path) = (ImageNames::default(), PathBuf::from("/tmp/a.png"));
    let pasted = |api, sessions| Msg::Pasted {
        path: path.clone(),
        api,
        sessions,
    };
    assert_eq!(m.update(pasted(true, true)), [Out::AskApi(path.clone())]);
    assert_eq!(m.update(pasted(false, false)), [], "no way to ask");
    let key = format!("{IMAGE_PREFIX}/tmp/a.png");
    assert_eq!(
        m.update(pasted(false, true)),
        [Out::Ask {
            key: key.clone(),
            path: path.clone()
        }]
    );
    for (key, text) in [(&key, "sun"), (&key, "set"), (&"other".to_string(), "lost")] {
        m.update(Msg::Text {
            key: key.clone(),
            text: text.into(),
        });
    }
    assert_eq!(
        m.update(Msg::Ended {
            key: key.clone(),
            ok: true
        }),
        [
            Out::Forget(key.clone()),
            Out::Named {
                path: path.clone(),
                name: "sunset".into()
            }
        ]
    );
    assert_eq!(m.update(Msg::Ended { key, ok: true }), [], "the turn went");
    assert!(m.idle());
    assert_eq!(
        m.update(Msg::Answer {
            path: path.clone(),
            answer: "red car".into()
        }),
        [Out::Named {
            path,
            name: "red car".into()
        }]
    );
}
