use super::{Api, Image, Kind, LightAsk, api_model, ask, content, find, media_type};
use std::cell::RefCell;
use std::path::{Path, PathBuf};

/// `find` with the programs `progs` on the `PATH`, by name.
fn find_with(kind: Kind, progs: &[(&str, &str)]) -> Option<Api> {
    let which = |name: &str| {
        progs
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, p)| PathBuf::from(p))
    };
    find(kind, Some("haiku".into()), &which)
}

// NAMES-15, NAMES-16, NAMES-21: the light model is the `claude` CLI on the `PATH`, for a Claude
// agent only; without `claude`, or for another agent, there is none.
#[test]
fn the_light_model_is_claude_on_the_path() {
    let claude = [("claude", "/bin/claude")];
    let api = find_with(Kind::Claude, &claude).unwrap();
    assert_eq!(
        (api.path, api.model.as_str(), api.effort),
        (PathBuf::from("/bin/claude"), "claude-haiku-5-5", None)
    );
    assert_eq!(find_with(Kind::Claude, &[]), None, "no claude");
    assert_eq!(
        find_with(Kind::Codex, &claude),
        None,
        "Codex has no light model"
    );
    assert_eq!(find_with(Kind::Other, &claude), None);
    assert_eq!(
        find(Kind::Claude, None, &|_| Some("/bin/claude".into())),
        None,
        "no model"
    );
}

// NAMES-22: zendo runs no other program for a credential: `find` looks only for `claude`, even
// when `ant` is on the `PATH`.
#[test]
fn zendo_reads_no_credential_of_another_program() {
    let asked = RefCell::new(Vec::new());
    let which = |name: &str| {
        asked.borrow_mut().push(name.to_string());
        Some(PathBuf::from(format!("/bin/{name}")))
    };
    let api = find(Kind::Claude, Some("haiku".into()), &which).unwrap();
    assert_eq!(api.path, PathBuf::from("/bin/claude"));
    assert_eq!(asked.into_inner(), ["claude"]);
}

// NAMES-18: short model names map to model identifiers; any other name passes as it is.
#[test]
fn short_model_names_map_to_model_identifiers() {
    assert_eq!(api_model("haiku"), "claude-haiku-5-5");
    assert_eq!(api_model("Sonnet"), "claude-sonnet-5-5");
    assert_eq!(api_model("opus"), "claude-opus-5-5");
    assert_eq!(api_model(" claude-3-x "), "claude-3-x");
    assert_eq!(api_model("luna"), "luna", "no OpenAI names");
}

// NAMES-21, CLAUDE-37: the content blocks of a question: the image in base64 first, then the prompt.
#[test]
fn the_content_has_the_image_and_the_prompt() {
    let img = Image {
        media: "image/png",
        data: "AAA=".into(),
    };
    let c = content("name it", Some(&img));
    assert_eq!(
        (c[0]["type"].as_str(), c[0]["source"]["data"].as_str()),
        (Some("image"), Some("AAA="))
    );
    assert_eq!(
        (c[1]["type"].as_str(), c[1]["text"].as_str()),
        (Some("text"), Some("name it"))
    );
    assert_eq!(content("name it", None).as_array().map(Vec::len), Some(1));
}

// CLAUDE-37: the media type of an image from its extension.
#[test]
fn the_media_type_comes_from_the_extension() {
    assert_eq!(media_type(Path::new("a.PNG")), "image/png");
    assert_eq!(media_type(Path::new("a.jpg")), "image/jpeg");
    assert_eq!(media_type(Path::new("a.jpeg")), "image/jpeg");
    assert_eq!(media_type(Path::new("a.gif")), "image/gif");
    assert_eq!(media_type(Path::new("a.webp")), "image/webp");
    assert_eq!(media_type(Path::new("a")), "image/png");
}

// NAMES-21: a question to a `claude` that is not there gives its error, not a panic.
#[test]
fn a_question_without_the_cli_gives_an_error() {
    let api = Api {
        path: "/no/such/claude".into(),
        model: "m".into(),
        effort: None,
        env: Default::default(),
    };
    assert!(ask(&api, &LightAsk::Keys(1), "name it", None).is_err());
}

// WRITE-20 (A7R-7): the question about lost changes has a system prompt of its own that asks for a
// short explanation; the other questions keep the one that asks for a few words.
#[test]
fn the_explanation_of_lost_changes_has_its_own_system_prompt() {
    let lost = LightAsk::Lost(1).system();
    assert!(
        lost.contains("explain") && !lost.contains("few words"),
        "{lost}"
    );
    let title = LightAsk::Title {
        opened: chrono::Local::now(),
        old: None,
    };
    for other in [
        LightAsk::Keys(1),
        LightAsk::Image("a.png".into()),
        LightAsk::Name {
            n: 0,
            id: "s".into(),
        },
        title,
    ] {
        assert!(other.system().contains("few words"), "{other:?}");
    }
}
