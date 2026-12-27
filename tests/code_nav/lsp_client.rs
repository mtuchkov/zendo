//! The client of the Language Server Protocol against the mock language server (ADR 0037): the
//! handshake, the four requests of navigation, the hover, the progress, the text of zendo, the
//! cancel, the failures and the stop. Each test has a folder of its own with its script.

use crate::common;
use common::waits::{wait_for_async, wait_until};
use rustix::process;
use rustix::process::Pid;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::time::Duration;
use std::{fs, iter};
use tokio::runtime::Runtime;
use tokio::sync::mpsc::UnboundedReceiver;
use tokio::time;
use zendo::core::shared::lsp::client::{
    Access, Answer, Cmd, End, Event, Kind, Limits, Occurrence, Place, Progress,
};
use zendo::core::shared::lsp::position::Encoding;
use zendo::lsp::Start;
use zendo::procs;
use zendo::runtime::codenav::lsp_client::{self as client, Server};
use zendo_test_support::test_folder;

fn folder(name: &str) -> PathBuf {
    let d = test_folder::temp(&format!("zendo-lsp-{name}"));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(d.join("src")).unwrap();
    d
}

/// The mock server of the folder `dir` with the script `script`; its log is `dir/log`.
fn start(dir: &Path, script: Value) -> (Server, UnboundedReceiver<Event>) {
    with_limits(
        dir,
        script,
        Limits {
            initialize: Duration::from_secs(20),
            stop: Duration::from_secs(5),
        },
    )
}

async fn next(rx: &mut UnboundedReceiver<Event>) -> Event {
    time::timeout(Duration::from_secs(20), rx.recv())
        .await
        .expect("an event in time")
        .expect("the channel is open")
}

async fn ready(rx: &mut UnboundedReceiver<Event>) -> Encoding {
    match next(rx).await {
        Event::Ready { encoding } => encoding,
        other => panic!("not ready: {other:?}"),
    }
}

async fn answer(rx: &mut UnboundedReceiver<Event>) -> (u64, Answer) {
    loop {
        if let Event::Answer { ticket, answer } = next(rx).await {
            return (ticket, answer);
        }
    }
}

async fn ended(rx: &mut UnboundedReceiver<Event>) -> End {
    loop {
        if let Event::Ended { reason } = next(rx).await {
            return reason;
        }
    }
}

/// The messages that the mock server got, one JSON value for each line of its log.
fn log(dir: &Path) -> Vec<Value> {
    let text = fs::read_to_string(dir.join("log")).unwrap_or_default();
    text.lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect()
}

fn methods(dir: &Path) -> Vec<String> {
    log(dir)
        .iter()
        .filter_map(|m| m["method"].as_str().map(String::from))
        .collect()
}

/// Waits until the log of the mock server has a line that `found` takes, at most `WITHIN`; the
/// failure names `what` and shows the log.
async fn logged(dir: &Path, what: &str, found: impl Fn(&Value) -> bool) -> Value {
    wait_for_async(&format!("the log of the mock has {what}"), || {
        log(dir)
            .into_iter()
            .find(&found)
            .ok_or_else(|| format!("{:?}", log(dir)))
    })
    .await
}

/// True while the process `pid` runs and is no zombie, from `/proc` on Linux and libproc on macOS.
fn runs(pid: u32) -> bool {
    procs::runs(pid)
}

/// Waits until the process `pid` ends, at most `WITHIN`.
fn ends(pid: u32) {
    wait_until(&format!("the end of the process {pid}"), || !runs(pid));
}

/// The pid of the program that the mock server started, from its log.
async fn child_of(dir: &Path) -> u32 {
    let pid = logged(dir, "the pid of its program", |m| m["child"].is_u64()).await["child"]
        .as_u64()
        .unwrap() as u32;
    assert!(runs(pid), "the program of the server runs");
    pid
}

/// The mock server of the folder `dir` with the script `script` and the limits `limits`.
fn with_limits(
    dir: &Path,
    mut script: Value,
    limits: Limits,
) -> (Server, UnboundedReceiver<Event>) {
    script["log"] = json!(dir.join("log"));
    let path = dir.join("script.json");
    fs::write(&path, script.to_string()).unwrap();
    let command = vec![
        env!("CARGO_BIN_EXE_zendo-mock-lsp").to_string(),
        path.display().to_string(),
    ];
    client::start(Start {
        language: "rust".into(),
        command,
        root: dir.to_path_buf(),
        limits,
        options: None,
        version: "1.2.3",
    })
}

fn ask(ticket: u64, kind: Kind, path: &Path, line: usize, column: usize) -> Cmd {
    Cmd::Ask {
        ticket,
        kind,
        path: path.to_path_buf(),
        line,
        column,
    }
}

fn fixed(method: &str, file: &str, (line, character): (u32, u32), result: Value) -> Value {
    json!({"method": method, "file": file, "line": line, "character": character, "result": result})
}

fn location(dir: &Path, file: &str, line: u32, character: u32) -> Value {
    let uri = format!("file://{}", dir.join(file).display());
    json!({"uri": uri, "range": {"start": {"line": line, "character": character}, "end": {"line": line, "character": character + 1}}})
}

// Part of LSP-1: the server starts in the checkout, as its root, and tells its encoding; a line
// of its log before the answer costs no frame.
#[tokio::test]
async fn the_handshake_negotiates_the_encoding() {
    for (encoding, want) in [
        (json!("utf-8"), Encoding::Utf8),
        (json!("utf-16"), Encoding::Utf16),
        (json!("none"), Encoding::Utf16),
    ] {
        let dir = folder(&format!("handshake-{}", encoding.as_str().unwrap()));
        let (server, mut rx) = start(
            &dir,
            json!({"encoding": encoding, "noise": "a log line of the server\n"}),
        );
        assert_eq!(ready(&mut rx).await, want, "{encoding}");
        let init = logged(&dir, "the initialize", |m| m["method"] == "initialize").await;
        assert_eq!(
            init["params"]["capabilities"]["general"]["positionEncodings"],
            json!(["utf-8", "utf-16"])
        );
        assert_eq!(
            init["params"]["rootUri"],
            json!(format!("file://{}", dir.display()))
        );
        logged(&dir, "the initialized", |m| m["method"] == "initialized").await;
        assert_eq!(
            logged(&dir, "the folder of the server", |m| m["cwd"].is_string()).await["cwd"],
            json!(dir.display().to_string()),
            "the checkout is the folder of the server"
        );
        server.send(Cmd::Stop);
        assert_eq!(ended(&mut rx).await, End::Stopped);
    }
}

// LSP-23: the options of the entry reach the server as the `initializationOptions` of its
// `initialize`, as zendo sent them.
#[tokio::test]
async fn the_options_of_the_entry_reach_the_server() {
    let dir = folder("options");
    let path = dir.join("script.json");
    fs::write(&path, json!({"log": dir.join("log")}).to_string()).unwrap();
    let command = vec![
        env!("CARGO_BIN_EXE_zendo-mock-lsp").to_string(),
        path.display().to_string(),
    ];
    let options = json!({"checkOnSave": false, "cargo": {"features": "all"}});
    let limits = Limits {
        initialize: Duration::from_secs(20),
        stop: Duration::from_secs(5),
    };
    let (_server, mut rx) = client::start(Start {
        language: "rust".into(),
        command,
        root: dir.clone(),
        limits,
        options: options.as_object().cloned(),
        version: "1.2.3",
    });
    ready(&mut rx).await;
    let init = logged(&dir, "the initialize", |m| m["method"] == "initialize").await;
    assert_eq!(init["params"]["initializationOptions"], options);
}

// Part of NAV-2: zendo gives a char column, the server gets bytes, and its place comes back in
// chars; the same with UTF-16.
#[tokio::test]
async fn a_definition_comes_as_a_place_with_char_columns() {
    for (encoding, asked, given) in [("utf-8", 17, 9), ("utf-16", 14, 7)] {
        let dir = folder(&format!("definition-{encoding}"));
        let main = dir.join("src/main.rs");
        fs::write(&main, "fn main() {\n    let é😀 = Store;\n}\n").unwrap();
        fs::write(
            dir.join("src/store.rs"),
            "// x\n\n/// 😀 Store\npub struct Store;\n",
        )
        .unwrap();
        let answers = [fixed(
            "textDocument/definition",
            "src/main.rs",
            (1, asked),
            location(&dir, "src/store.rs", 2, given),
        )];
        let (server, mut rx) = start(&dir, json!({"encoding": encoding, "answers": answers}));
        ready(&mut rx).await;
        server.send(ask(1, Kind::Definition, &main, 1, 13));
        let place = Place {
            path: dir.join("src/store.rs"),
            line: 2,
            column: 6,
            text: "/// 😀 Store".into(),
        };
        assert_eq!(
            answer(&mut rx).await,
            (1, Answer::Places(vec![place])),
            "{encoding}"
        );
    }
}

// NAV-2: the four requests of navigation reach the server and give their places.
#[tokio::test]
async fn each_kind_of_request_asks_the_server_for_its_place() {
    let dir = folder("kinds");
    let main = dir.join("src/main.rs");
    fs::write(&main, "struct Store;\n").unwrap();
    let link = json!([{"targetUri": format!("file://{}", dir.join("src/c.rs").display()), "targetRange": location(&dir, "x", 0, 0)["range"], "targetSelectionRange": location(&dir, "x", 3, 1)["range"]}]);
    let answers = [
        fixed(
            "textDocument/definition",
            "src/main.rs",
            (0, 7),
            location(&dir, "src/a.rs", 1, 0),
        ),
        fixed(
            "textDocument/typeDefinition",
            "src/main.rs",
            (0, 7),
            location(&dir, "src/b.rs", 2, 0),
        ),
        fixed("textDocument/implementation", "src/main.rs", (0, 7), link),
        fixed(
            "textDocument/references",
            "src/main.rs",
            (0, 7),
            json!([
                location(&dir, "src/a.rs", 4, 2),
                location(&dir, "src/b.rs", 5, 3)
            ]),
        ),
    ];
    let (server, mut rx) = start(&dir, json!({"answers": answers}));
    ready(&mut rx).await;
    let at = |file: &str, line: usize, column: usize| Place {
        path: dir.join(file),
        line,
        column,
        text: String::new(),
    };
    let kinds = [
        (Kind::Definition, vec![at("src/a.rs", 1, 0)]),
        (Kind::TypeDefinition, vec![at("src/b.rs", 2, 0)]),
        (Kind::Implementation, vec![at("src/c.rs", 3, 1)]),
        (
            Kind::References,
            vec![at("src/a.rs", 4, 2), at("src/b.rs", 5, 3)],
        ),
    ];
    for (ticket, (kind, want)) in (10..).zip(kinds) {
        server.send(ask(ticket, kind, &main, 0, 7));
        assert_eq!(
            answer(&mut rx).await,
            (ticket, Answer::Places(want)),
            "{kind:?}"
        );
    }
    let references = logged(&dir, "the request of the references", |m| {
        m["method"] == "textDocument/references"
    })
    .await;
    assert_eq!(references["params"]["context"]["includeDeclaration"], true);
    server.send(ask(20, Kind::Definition, &main, 0, 0));
    assert_eq!(
        answer(&mut rx).await,
        (20, Answer::Places(vec![])),
        "no place"
    );
}

// NAV-28: the occurrences of a name come in the chars of its file, each with its access.
#[tokio::test]
async fn the_occurrences_of_a_name_come_with_their_access() {
    let dir = folder("highlights");
    let main = dir.join("src/main.rs");
    fs::write(&main, "fn f() { let é = 1; é += 2; g(é); }\n").unwrap();
    let range = |from: u32| json!({"start": {"line": 0, "character": from}, "end": {"line": 0, "character": from + 2}});
    let result = json!([{"range": range(13), "kind": 3}, {"range": range(21), "kind": 3}, {"range": range(32), "kind": 2}]);
    let (server, mut rx) = start(
        &dir,
        json!({"answers": [fixed("textDocument/documentHighlight", "src/main.rs", (0, 13), result)]}),
    );
    ready(&mut rx).await;
    server.send(ask(4, Kind::Highlights, &main, 0, 13));
    let occ = |from: usize, access| Occurrence {
        line: 0,
        from,
        to: from + 1,
        access,
    };
    let want = vec![
        occ(13, Access::Write),
        occ(20, Access::Write),
        occ(30, Access::Read),
    ];
    assert_eq!(
        answer(&mut rx).await,
        (4, Answer::Occurrences(want)),
        "the bytes of `é` are one char"
    );
}

/// An item of the call hierarchy of the function `name` at the line `line` of `file`.
fn call_item(dir: &Path, name: &str, file: &str, line: u32) -> Value {
    let range = location(dir, file, line, 3)["range"].clone();
    json!({"name": name, "kind": 12, "detail": format!("fn {name}()"), "uri": format!("file://{}", dir.join(file).display()), "range": range, "selectionRange": range})
}

// NAV-29, NAV-33: the callers of a function come through the item of the function, each at the
// place of its call with its own item; the item asks the next level, and the callees come the same
// way.
#[tokio::test]
async fn the_calls_of_a_function_come_through_its_item() {
    let dir = folder("calls");
    let main = dir.join("src/main.rs");
    fs::write(
        &main,
        "fn open() {}\nfn a() { open(); }\nfn b() { open(); }\n",
    )
    .unwrap();
    let (server, mut rx) = start(&dir, json!({"answers": call_answers(&dir)}));
    ready(&mut rx).await;
    server.send(ask(5, Kind::Callers, &main, 0, 3));
    let (ticket, Answer::Symbols(callers)) = answer(&mut rx).await else {
        panic!("no symbols")
    };
    let rows: Vec<(char, &str, &str, usize, usize)> = callers
        .iter()
        .map(|s| {
            (
                s.kind,
                s.name.as_str(),
                s.container.as_str(),
                s.place.line,
                s.place.column,
            )
        })
        .collect();
    assert_eq!(
        (ticket, rows),
        (
            5,
            vec![('F', "a", "fn a()", 1, 9), ('F', "b", "fn b()", 2, 9)]
        )
    );
    assert_eq!(
        callers[0].place.text, "fn a() { open(); }",
        "the line of the call"
    );
    let item = callers[0].item.clone().expect("a caller keeps its item");
    server.send(Cmd::Calls {
        ticket: 6,
        item: item.clone(),
        outgoing: false,
    });
    assert_eq!(
        answer(&mut rx).await,
        (6, Answer::Symbols(vec![])),
        "nothing calls `a`"
    );
    server.send(Cmd::Calls {
        ticket: 7,
        item,
        outgoing: true,
    });
    let (_, Answer::Symbols(callees)) = answer(&mut rx).await else {
        panic!("no symbols")
    };
    assert_eq!(
        (
            callees[0].name.as_str(),
            callees[0].place.path.clone(),
            callees[0].place.line
        ),
        ("open", main.clone(), 1),
        "the call in `a`"
    );
    server.send(ask(8, Kind::Callees, &main, 2, 0));
    assert_eq!(
        answer(&mut rx).await,
        (8, Answer::Symbols(vec![])),
        "no function at the place: no call"
    );
}

/// The answers of the server of `the_calls_of_a_function_come_through_its_item`: `a` and `b` call
/// `open`, nothing calls `a`, and `a` calls `open`.
fn call_answers(dir: &Path) -> [Value; 4] {
    let open = call_item(dir, "open", "src/main.rs", 0);
    let incoming = json!([
        {"from": call_item(dir, "a", "src/main.rs", 1), "fromRanges": [location(dir, "x", 1, 9)["range"]]},
        {"from": call_item(dir, "b", "src/main.rs", 2), "fromRanges": [location(dir, "x", 2, 9)["range"]]},
    ]);
    let outgoing = json!([{"to": open.clone(), "fromRanges": [location(dir, "x", 1, 9)["range"]]}]);
    [
        fixed(
            "textDocument/prepareCallHierarchy",
            "src/main.rs",
            (0, 3),
            json!([open]),
        ),
        json!({"method": "callHierarchy/incomingCalls", "item": "open", "result": incoming}),
        json!({"method": "callHierarchy/incomingCalls", "item": "a", "result": []}),
        json!({"method": "callHierarchy/outgoingCalls", "item": "a", "result": outgoing}),
    ]
}

// NAV-29, NAV-37: the symbols of the project match the query; the dependencies come only with
// their scope.
#[tokio::test]
async fn the_symbols_of_the_project_come_with_the_dependencies_on_demand() {
    let dir = folder("symbols");
    fs::write(dir.join("src/store.rs"), "pub struct Store;\n").unwrap();
    let store = json!({"name": "Store", "kind": 23, "containerName": "a::store", "location": location(&dir, "src/store.rs", 0, 11)});
    let string = json!({"name": "String", "kind": 23, "containerName": "std::string", "location": location(&dir, "std/string.rs", 3, 0)});
    let answers = [
        json!({"method": "workspace/symbol", "query": "sto", "scope": "workspace", "result": [store.clone()]}),
        json!({"method": "workspace/symbol", "query": "sto", "scope": "workspaceAndDependencies", "result": [store, string]}),
    ];
    let (server, mut rx) = start(&dir, json!({"answers": answers}));
    ready(&mut rx).await;
    let names = |answer: Answer| match answer {
        Answer::Symbols(list) => list
            .into_iter()
            .map(|s| format!("{} {} {} {}", s.kind, s.name, s.container, s.place.line))
            .collect::<Vec<_>>(),
        other => panic!("{other:?}"),
    };
    server.send(Cmd::Symbols {
        ticket: 9,
        query: "sto".into(),
        deps: false,
    });
    assert_eq!(names(answer(&mut rx).await.1), ["S Store a::store 0"]);
    server.send(Cmd::Symbols {
        ticket: 9,
        query: "sto".into(),
        deps: true,
    });
    assert_eq!(
        names(answer(&mut rx).await.1),
        ["S Store a::store 0", "S String std::string 3"]
    );
    let asked = logged(
        &dir,
        "the search of the symbols with the dependencies",
        |m| {
            m["method"] == "workspace/symbol"
                && m["params"]["searchScope"] == "workspaceAndDependencies"
        },
    )
    .await;
    assert_eq!(asked["params"]["searchKind"], "allSymbols");
}

// NAV-11, NAV-17: the hover of a name comes as its markdown.
#[tokio::test]
async fn a_hover_comes_as_markdown() {
    let dir = folder("hover");
    let main = dir.join("src/main.rs");
    fs::write(&main, "struct Store;\n").unwrap();
    let (server, mut rx) = start(
        &dir,
        json!({"hover": "```rust\npub struct Store\n```\nThe store of the notes."}),
    );
    ready(&mut rx).await;
    server.send(ask(3, Kind::Hover, &main, 0, 8));
    assert_eq!(
        answer(&mut rx).await,
        (
            3,
            Answer::Hover(Some(
                "```rust\npub struct Store\n```\nThe store of the notes.".into()
            ))
        )
    );
}

fn state(open: usize, title: Option<&str>, percent: Option<u32>) -> Event {
    Event::Progress(Progress {
        open,
        title: title.map(String::from),
        percent,
    })
}

// Part of NAV-4: the server reads the code while a work of its progress is open.
#[tokio::test]
async fn the_progress_of_the_server_comes_as_events() {
    let dir = folder("progress");
    let progress = json!([{"title": "Indexing", "percents": [10, 42], "end": true}]);
    let (_server, mut rx) = start(&dir, json!({"progress": progress}));
    ready(&mut rx).await;
    assert_eq!(next(&mut rx).await, state(1, Some("Indexing"), Some(10)));
    assert_eq!(next(&mut rx).await, state(1, Some("Indexing"), Some(42)));
    assert_eq!(next(&mut rx).await, state(0, None, None));
    let created = logged(&dir, "the answer create-0", |m| m["answer"] == "create-0").await;
    assert_eq!(
        created["result"],
        json!(null),
        "zendo answers the create of a progress"
    );
}

// Part of NAV-4: a token of text and a token of a number are two works, both open.
#[tokio::test]
async fn tokens_of_text_and_of_numbers_are_two_works() {
    let dir = folder("progress-tokens");
    let progress =
        json!([{"title": "A", "token": "1", "percents": [5]}, {"title": "B", "token": 1}]);
    let (_server, mut rx) = start(&dir, json!({"progress": progress}));
    ready(&mut rx).await;
    assert_eq!(next(&mut rx).await, state(1, Some("A"), Some(5)));
    assert_eq!(next(&mut rx).await, state(2, Some("B"), None));
}

// Part of LSP-1 (the requests that a server makes of its client): the requests of the server get
// their answers, also before the answer to initialize, and an unknown one gets an error.
#[tokio::test]
async fn the_requests_of_the_server_get_answers() {
    let dir = folder("server-requests");
    let asks = [
        "workspace/configuration",
        "client/registerCapability",
        "window/showDocument",
        "workspace/workspaceFolders",
    ];
    let (_server, mut rx) = start(
        &dir,
        json!({"ask": asks, "early": ["workspace/configuration"]}),
    );
    ready(&mut rx).await;
    let got = |id: &'static str| {
        let dir = &dir;
        async move { logged(dir, &format!("the answer {id}"), move |m| m["answer"] == id).await }
    };
    assert_eq!(got("ask-0").await["result"], json!([null]));
    assert_eq!(got("ask-1").await["result"], json!(null));
    assert_eq!(got("ask-2").await["error"]["code"], json!(-32601));
    assert_eq!(
        got("ask-3").await["result"],
        json!([{"uri": format!("file://{}", dir.display()), "name": dir.file_name().unwrap().to_str().unwrap()}])
    );
    assert_eq!(
        got("early-0").await["result"],
        json!([null]),
        "a request before the answer to initialize"
    );
}

// LSP-17: the server gets the text that zendo gives, not the file on disk.
#[tokio::test]
async fn the_text_of_zendo_reaches_the_server() {
    let dir = folder("sync");
    let main = dir.join("src/main.rs");
    fs::write(&main, "on disk\n").unwrap();
    let (server, mut rx) = start(&dir, json!({}));
    ready(&mut rx).await;
    server.send(Cmd::Open {
        path: main.clone(),
        text: "fn a() {}\n".into(),
    });
    server.send(Cmd::Change {
        path: main.clone(),
        text: "fn b() {}\n".into(),
    });
    server.send(Cmd::Close { path: main.clone() });
    logged(&dir, "the close of the document", |m| {
        m["method"] == "textDocument/didClose"
    })
    .await;
    let lines = log(&dir);
    let find = |method: &str| {
        lines
            .iter()
            .find(|m| m["method"] == method)
            .cloned()
            .unwrap()
    };
    let open = find("textDocument/didOpen")["params"]["textDocument"].clone();
    assert_eq!(
        (&open["languageId"], &open["version"], &open["text"]),
        (&json!("rust"), &json!(1), &json!("fn a() {}\n"))
    );
    assert_eq!(open["uri"], json!(format!("file://{}", main.display())));
    let change = find("textDocument/didChange")["params"].clone();
    assert_eq!(
        (
            &change["textDocument"]["version"],
            &change["contentChanges"]
        ),
        (&json!(2), &json!([{"text": "fn b() {}\n"}]))
    );
    assert_eq!(
        find("textDocument/didClose")["params"]["textDocument"]["uri"],
        open["uri"]
    );
}

// Part of NAV-7: a cancelled request tells the server, and its late answer is dropped.
#[tokio::test]
async fn a_cancelled_request_drops_its_late_answer() {
    let dir = folder("cancel");
    let main = dir.join("src/main.rs");
    fs::write(&main, "struct Store;\n").unwrap();
    let (server, mut rx) = start(
        &dir,
        json!({"hover": "late", "hold": ["textDocument/hover"]}),
    );
    ready(&mut rx).await;
    server.send(ask(1, Kind::Hover, &main, 0, 8));
    logged(&dir, "the request of the hover", |m| {
        m["method"] == "textDocument/hover"
    })
    .await;
    server.send(Cmd::Cancel { ticket: 1 });
    logged(&dir, "the answer of the mock to the hover", |m| {
        m["sent"] == "textDocument/hover"
    })
    .await;
    server.send(ask(2, Kind::Definition, &main, 0, 8));
    assert_eq!(
        answer(&mut rx).await,
        (2, Answer::Places(vec![])),
        "the answer of the cancelled hover is dropped"
    );
}

// LSP-4: a server that is missing, ends at its start, or does not answer its start ends.
#[tokio::test]
async fn a_server_that_cannot_start_ends() {
    let dir = folder("exit-at-start");
    let (_server, mut rx) = start(&dir, json!({"exit_at_start": 3}));
    let End::Failed(reason) = ended(&mut rx).await else {
        panic!("not a failure")
    };
    assert!(
        reason.contains("code 3") && reason.contains("the mock ends at its start"),
        "{reason}"
    );
    let limits = Limits {
        initialize: Duration::from_millis(300),
        stop: Duration::from_millis(300),
    };
    let command = vec![dir.join("no-such-server").display().to_string()];
    let (_server, mut rx) = client::start(Start {
        language: "rust".into(),
        command,
        root: dir.clone(),
        limits,
        options: None,
        version: "1.2.3",
    });
    assert!(matches!(ended(&mut rx).await, End::Missing(_)));
    let dir = folder("silent-initialize");
    fs::write(
        dir.join("script.json"),
        json!({"silent": ["initialize"], "log": dir.join("log")}).to_string(),
    )
    .unwrap();
    let command = vec![
        env!("CARGO_BIN_EXE_zendo-mock-lsp").to_string(),
        dir.join("script.json").display().to_string(),
    ];
    let (_server, mut rx) = client::start(Start {
        language: "rust".into(),
        command,
        root: dir.clone(),
        limits,
        options: None,
        version: "1.2.3",
    });
    let End::Failed(reason) = ended(&mut rx).await else {
        panic!("not a failure")
    };
    assert!(reason.contains("initialize"), "{reason}");
    let command = vec![env!("CARGO_BIN_EXE_zendo-mock-lsp").to_string()];
    let (_server, mut rx) = client::start(Start {
        language: "rust".into(),
        command,
        root: dir.join("gone"),
        limits,
        options: None,
        version: "1.2.3",
    });
    let End::Failed(reason) = ended(&mut rx).await else {
        panic!("a missing checkout is no missing server")
    };
    assert!(reason.contains("is not there"), "{reason}");
}

// LSP-24, ADR 0037: a stop while the server has not answered initialize ends it at once.
#[tokio::test]
async fn a_stop_while_initialize_waits_ends_the_server() {
    let dir = folder("stop-at-start");
    let limits = Limits {
        initialize: Duration::from_secs(600),
        stop: Duration::from_secs(5),
    };
    let (server, mut rx) = with_limits(&dir, json!({"silent": ["initialize"]}), limits);
    logged(&dir, "the initialize", |m| m["method"] == "initialize").await;
    server.send(Cmd::Stop);
    assert_eq!(ended(&mut rx).await, End::Stopped);
}

// LSP-4: a server that ends while a request waits ends the client.
#[tokio::test]
async fn a_server_that_ends_while_a_request_waits_ends() {
    let dir = folder("exit-after");
    let main = dir.join("src/main.rs");
    fs::write(&main, "struct Store;\n").unwrap();
    let (server, mut rx) = start(&dir, json!({"exit_after": 1}));
    ready(&mut rx).await;
    server.send(ask(1, Kind::Definition, &main, 0, 0));
    assert_eq!(answer(&mut rx).await.0, 1);
    server.send(ask(2, Kind::Definition, &main, 0, 0));
    let End::Failed(reason) = ended(&mut rx).await else {
        panic!("not a failure")
    };
    assert!(reason.contains("code 1"), "{reason}");
}

// ADR 0037 (zendo stops each server); part of LSP-16 (a server that stops answering can be
// ended): a stop sends shutdown and exit, and the process is gone, with no zombie.
#[tokio::test]
async fn a_stop_ends_the_server_and_its_process() {
    let dir = folder("stop");
    let (server, mut rx) = start(&dir, json!({}));
    ready(&mut rx).await;
    let pid = logged(&dir, "its pid", |m| m["pid"].is_u64()).await["pid"]
        .as_u64()
        .unwrap();
    server.send(Cmd::Stop);
    assert_eq!(ended(&mut rx).await, End::Stopped);
    let got = methods(&dir);
    assert_eq!(got[got.len() - 2..], ["shutdown", "exit"]);
    let pid = Pid::from_raw(pid as i32).unwrap();
    assert!(
        process::test_kill_process(pid).is_err(),
        "the process of the server is gone and reaped"
    );
}

// LSP-24, ADR 0037: a dropped handle stops its server, and the programs that the server started
// end with it.
#[tokio::test]
async fn a_dropped_handle_stops_its_server() {
    let dir = folder("drop");
    let (server, mut rx) = start(&dir, json!({"child": true}));
    ready(&mut rx).await;
    let child = child_of(&dir).await;
    drop(server);
    assert_eq!(ended(&mut rx).await, End::Stopped);
    assert!(methods(&dir).contains(&"exit".to_string()));
    ends(child);
}

// LSP-24, ADR 0037: a stop ends the programs that the server started, as cargo check.
#[tokio::test]
async fn a_stop_ends_the_programs_of_the_server() {
    let dir = folder("stop-group");
    let (server, mut rx) = start(&dir, json!({"child": true}));
    ready(&mut rx).await;
    let child = child_of(&dir).await;
    server.send(Cmd::Stop);
    assert_eq!(ended(&mut rx).await, End::Stopped);
    ends(child);
}

// LSP-24, ADR 0037: the end of the runtime of zendo ends the server and the programs that it
// started.
#[test]
fn the_end_of_the_runtime_ends_the_programs_of_the_server() {
    let dir = folder("runtime-drop");
    let runtime = Runtime::new().unwrap();
    let (server, rx, child) = runtime.block_on(async {
        let (server, mut rx) = start(&dir, json!({"child": true}));
        ready(&mut rx).await;
        let child = child_of(&dir).await;
        (server, rx, child)
    });
    drop(runtime);
    ends(child);
    drop((server, rx));
}

// Part of LSP-16 (a server that stops answering can be ended): a server that reads no more input
// gets a large text, and a stop still ends it within its limit.
#[tokio::test]
async fn a_server_that_reads_no_more_stops_within_the_limit() {
    let dir = folder("deaf");
    let main = dir.join("src/main.rs");
    let limits = Limits {
        initialize: Duration::from_secs(20),
        stop: Duration::from_millis(500),
    };
    let (server, mut rx) = with_limits(&dir, json!({"deaf": true}), limits);
    ready(&mut rx).await;
    logged(&dir, "its deaf start", |m| m["deaf"] == true).await;
    let pid = logged(&dir, "its pid", |m| m["pid"].is_u64()).await["pid"]
        .as_u64()
        .unwrap() as u32;
    server.send(Cmd::Open {
        path: main.clone(),
        text: "x".repeat(1 << 20),
    });
    server.send(Cmd::Change {
        path: main.clone(),
        text: "y".repeat(1 << 20),
    });
    server.send(ask(1, Kind::Hover, &main, 0, 0));
    server.send(Cmd::Stop);
    assert_eq!(ended(&mut rx).await, End::Stopped);
    assert!(!runs(pid), "the server is gone");
}

// LSP-24, ADR 0037: the server gets the end of its input at a stop, so a server that ignores exit
// ends by itself.
#[tokio::test]
async fn a_server_gets_the_end_of_its_input() {
    let dir = folder("eof");
    let limits = Limits {
        initialize: Duration::from_secs(20),
        stop: Duration::from_secs(10),
    };
    let (server, mut rx) = with_limits(&dir, json!({"no_exit": true}), limits);
    ready(&mut rx).await;
    server.send(Cmd::Stop);
    assert_eq!(ended(&mut rx).await, End::Stopped);
    assert!(
        log(&dir).iter().any(|m| m["eof"] == true),
        "the server saw the end of its input: {:?}",
        log(&dir)
    );
}

// Part of FILES-119, FILES-120: the server says where the comments of documentation are; the
// answer carries only their lines.
#[tokio::test]
async fn the_documentation_comments_come_from_the_semantic_tokens() {
    let dir = folder("tokens");
    let store = dir.join("src/store.rs");
    let text = "/// The store é.\n/// More.\n// a * b * c\npub struct Store;\n";
    fs::write(&store, text).unwrap();
    let data = [0, 0, 17, 5, 2, 1, 0, 9, 5, 2, 1, 0, 12, 5, 0, 1, 0, 3, 6, 0];
    let (server, mut rx) = start(
        &dir,
        json!({"tokens": [{"file": "src/store.rs", "data": data}]}),
    );
    ready(&mut rx).await;
    server.send(Cmd::Open {
        path: store.clone(),
        text: text.into(),
    });
    server.send(Cmd::Tokens {
        ticket: 4,
        path: store.clone(),
    });
    let answer = answer(&mut rx).await;
    assert_eq!(
        answer,
        (4, Answer::Comments(iter::once(0..2).collect())),
        "only the lines of the comments"
    );
}
