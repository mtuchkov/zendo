//! The messages that zendo sends to a server (ADR 0037).

use super::{Incoming, initialize, kind_of, notification, reply, request};
use serde_json::json;
use std::path::Path;

fn root() -> &'static Path {
    Path::new("/r/a b")
}

// LSP-23: the table `options` of the entry goes to the server as its `initializationOptions`.
#[test]
fn initialize_gives_the_options_of_the_entry() {
    let options = json!({"checkOnSave": false, "cargo": {"features": "all"}});
    let p = initialize(root(), (42, "1.2.3"), options.as_object());
    assert_eq!(p["initializationOptions"], options);
}

#[test]
fn initialize_asks_for_utf8_and_names_the_root() {
    let p = initialize(Path::new("/r/a b"), (42, "1.2.3"), None);
    assert!(
        p.get("initializationOptions").is_none(),
        "no options: no key"
    );
    assert_eq!(p["processId"], 42);
    assert_eq!(p["rootUri"], "file:///r/a%20b");
    assert_eq!(
        p["workspaceFolders"],
        json!([{"uri": "file:///r/a%20b", "name": "a b"}])
    );
    let caps = &p["capabilities"];
    assert_eq!(
        caps["general"]["positionEncodings"],
        json!(["utf-8", "utf-16"])
    );
    assert_eq!(caps["window"]["workDoneProgress"], true);
    let text = &caps["textDocument"];
    for kind in [
        "definition",
        "typeDefinition",
        "implementation",
        "references",
        "hover",
        "synchronization",
    ] {
        assert!(text[kind].is_object(), "{kind}");
    }
    assert_eq!(
        text["hover"]["contentFormat"],
        json!(["markdown", "plaintext"])
    );
    let tokens = &text["semanticTokens"];
    assert_eq!(
        (&tokens["requests"]["full"], &tokens["formats"]),
        (&json!(true), &json!(["relative"]))
    );
    assert!(
        tokens["tokenTypes"]
            .as_array()
            .unwrap()
            .contains(&json!("comment"))
    );
    assert!(
        tokens["tokenModifiers"]
            .as_array()
            .unwrap()
            .contains(&json!("documentation"))
    );
}

#[test]
fn the_requests_of_a_server_get_their_answers() {
    let id = json!(5);
    assert_eq!(
        reply(
            &id,
            "window/workDoneProgress/create",
            &json!({"token": "a"}),
            root()
        ),
        json!({"jsonrpc": "2.0", "id": 5, "result": null})
    );
    assert_eq!(
        reply(&id, "client/registerCapability", &json!({}), root())["result"],
        json!(null)
    );
    let config = reply(
        &id,
        "workspace/configuration",
        &json!({"items": [{"section": "a"}, {"section": "b"}]}),
        root(),
    );
    assert_eq!(config["result"], json!([null, null]));
    let other = reply(&json!("x"), "window/showDocument", &json!({}), root());
    assert_eq!(
        (&other["id"], &other["error"]["code"]),
        (&json!("x"), &json!(-32601))
    );
    assert!(other.get("result").is_none());
    let folders = reply(&id, "workspace/workspaceFolders", &json!(null), root());
    assert_eq!(
        folders["result"],
        json!([{"uri": "file:///r/a%20b", "name": "a b"}]),
        "the folder that initialize names"
    );
}

#[test]
fn requests_and_notifications_carry_their_method() {
    assert_eq!(
        request(3, "shutdown", json!(null)),
        json!({"jsonrpc": "2.0", "id": 3, "method": "shutdown"}),
        "no params where null"
    );
    assert_eq!(
        notification("exit", json!(null)),
        json!({"jsonrpc": "2.0", "method": "exit"})
    );
    assert_eq!(
        notification("m", json!({"a": 1}))["params"],
        json!({"a": 1})
    );
}

#[test]
fn a_message_of_the_server_is_a_request_a_notification_or_an_answer() {
    assert_eq!(kind_of(&json!({"id": 1, "method": "m"})), Incoming::Request);
    assert_eq!(kind_of(&json!({"method": "m"})), Incoming::Notification);
    assert_eq!(
        kind_of(&json!({"id": 1, "result": null})),
        Incoming::Answer(1)
    );
    assert_eq!(
        kind_of(&json!({"id": 1, "error": {"code": 1}})),
        Incoming::Answer(1)
    );
    assert_eq!(
        kind_of(&json!({"id": "s", "result": 1})),
        Incoming::Other,
        "zendo sends only numbers"
    );
    assert_eq!(kind_of(&json!([1])), Incoming::Other);
}
