//! The script of the mock language server: a JSON file whose path is the first argument of the
//! mock, or else the environment variable `ZENDO_MOCK_LSP`. No script is an empty script: the mock
//! answers the handshake and gives no place. Each key is optional:
//!
//! ```json
//! {
//!   "encoding": "utf-8",
//!   "exit_at_start": 3,
//!   "exit_after": 2,
//!   "silent": ["textDocument/hover"],
//!   "delay": {"textDocument/hover": 300},
//!   "log": "/tmp/test/log",
//!   "answers": [{"method": "textDocument/definition", "file": "src/main.rs", "line": 1,
//!                "character": 4, "result": {"uri": "file:///r/src/a.rs", "range": {}}}],
//!   "hover": "```rust\npub struct Store\n```\nThe store.",
//!   "progress": [{"title": "Indexing", "percents": [10, 42], "end": true}],
//!   "on_change": [{"title": "cargo check", "percents": [5]}],
//!   "tokens": [{"file": "src/store.rs", "data": [0, 0, 3, 5, 2]}],
//!   "legend": {"tokenTypes": ["comment"], "tokenModifiers": ["documentation"]},
//!   "ask": ["workspace/configuration"],
//!   "early": ["workspace/configuration"],
//!   "hold": ["textDocument/hover"],
//!   "noise": "a log line\n",
//!   "deaf": false,
//!   "no_exit": false,
//!   "child": false
//! }
//! ```
//!
//! - `encoding`: the position encoding of the answer of `initialize`: `utf-8` (the default),
//!   `utf-16`, or `none`, which leaves it out.
//! - `exit_at_start`: the mock ends at once with this exit code, and says so on its stderr.
//! - `exit_after`: the mock answers this many requests after the handshake, and ends with the code
//!   1 at the next one, with no answer. `shutdown` does not count.
//! - `silent`: the methods that get no answer, also `initialize`.
//! - `delay`: the milliseconds that the answer of a method waits.
//! - `log`: a file where the mock writes one JSON line for each event: first `{"pid", "cwd"}`,
//!   then `{"method", "params"}` for each request and notification that it gets, with the `id` of a
//!   request, the message with
//!   `"answer": <id>` for each answer of the client to a request of the mock, and `{"sent":
//!   <method>}` after each answer of the mock.
//! - `answers`: the result of a request: the first entry whose `method` is the method and whose
//!   `file`, `line` and `character` are those of the request; an entry without one of them takes
//!   any. `file` is the end of the path of the URI. An entry may also name the `query` and the
//!   `scope` (`searchScope`, `workspace` where the request has none) of `workspace/symbol`, and the
//!   `item`, the name of the item of `callHierarchy/incomingCalls` and `outgoingCalls`. A request
//!   with no entry gets `null`.
//! - `hover`: the markdown of each hover that no entry of `answers` takes.
//! - `progress`: after `initialized`, for each step: a `window/workDoneProgress/create` with the id
//!   `create-<n>` and the token `work-<n>`, a `begin` with the title and the first percent, a
//!   `report` for each next percent, and an `end` where `end` is true. A step may give its own
//!   `token`, a text or a number.
//! - `on_change`: at each `textDocument/didChange`, the steps of `progress` with the ids
//!   `create-check-<n>` and the tokens `check-<n>`: a check that a server runs after a change, as
//!   `cargo check` of rust-analyzer after a save.
//! - `tokens`: the data of `textDocument/semanticTokens/full` for a file.
//! - `legend`: the legend of the semantic tokens; by default the types `namespace`, `type`,
//!   `struct`, `function`, `variable`, `comment` and `keyword`, and the modifiers `declaration`,
//!   `documentation` and `readonly`.
//! - `ask`: after `initialized`, the mock sends a request of each method, with the id `ask-<n>`.
//! - `early`: at `initialize`, before its answer, the mock sends a request of each method, with the
//!   id `early-<n>`.
//! - `hold`: the methods whose answer the mock sends only when the client cancels the request: a
//!   late answer, for the test of a cancel.
//! - `noise`: a text that the mock writes on its standard output, out of any frame, before the
//!   answer of `initialize`, as a log line of a server.
//! - `deaf`: after `initialized`, the mock reads no more input, and logs `{"deaf": true}`.
//! - `no_exit`: the mock ignores `exit`; it ends at the end of its input and logs `{"eof": true}`,
//!   as it always does there.
//! - `child`: at its start the mock starts a copy of itself that sleeps, in its process group,
//!   and logs `{"child": <pid>}`.

use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::{env, fs, process};

#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
pub struct Script {
    pub encoding: Option<String>,
    pub exit_at_start: Option<i32>,
    pub exit_after: Option<usize>,
    pub silent: Vec<String>,
    pub delay: BTreeMap<String, u64>,
    pub log: Option<PathBuf>,
    pub answers: Vec<Fixed>,
    pub hover: Option<String>,
    pub progress: Vec<Step>,
    pub on_change: Vec<Step>,
    pub tokens: Vec<FileTokens>,
    pub legend: Option<Value>,
    pub ask: Vec<String>,
    pub early: Vec<String>,
    pub hold: Vec<String>,
    pub noise: Option<String>,
    pub deaf: bool,
    pub no_exit: bool,
    pub child: bool,
}

/// A fixed answer of a request.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fixed {
    method: String,
    file: Option<String>,
    line: Option<u64>,
    character: Option<u64>,
    query: Option<String>,
    scope: Option<String>,
    item: Option<String>,
    result: Value,
}

impl Fixed {
    /// The entry takes the request `method` with `params`.
    fn fits(&self, method: &str, params: &Value) -> bool {
        let uri = params["textDocument"]["uri"].as_str().unwrap_or_default();
        let at = &params["position"];
        let same = |want: Option<u64>, got: &Value| want.is_none_or(|w| got.as_u64() == Some(w));
        let text = |want: &Option<String>, got: Option<&str>| {
            want.as_deref().is_none_or(|w| got == Some(w))
        };
        let scope = params["searchScope"]
            .as_str()
            .or(params.get("query").map(|_| "workspace"));
        let place = self
            .file
            .as_ref()
            .is_none_or(|file| uri.ends_with(&format!("/{file}")))
            && same(self.line, &at["line"])
            && same(self.character, &at["character"]);
        self.method == method
            && place
            && text(&self.query, params["query"].as_str())
            && text(&self.scope, scope)
            && text(&self.item, params["item"]["name"].as_str())
    }
}

/// A work of the progress of the server.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Step {
    pub title: String,
    pub token: Option<Value>,
    #[serde(default)]
    pub percents: Vec<u32>,
    #[serde(default)]
    pub end: bool,
}

/// The semantic tokens of a file.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileTokens {
    file: String,
    data: Vec<u32>,
}

impl Script {
    /// The script of the first argument, or of `ZENDO_MOCK_LSP`; a script that cannot be read
    /// ends the mock with the code 2.
    pub fn load() -> Script {
        let Some(path) = env::args()
            .nth(1)
            .or_else(|| env::var("ZENDO_MOCK_LSP").ok())
        else {
            return Script::default();
        };
        let text = fs::read_to_string(&path).unwrap_or_else(|e| fail(&format!("{path}: {e}")));
        serde_json::from_str(&text).unwrap_or_else(|e| fail(&format!("{path}: {e}")))
    }

    /// The capabilities of the answer of `initialize`.
    pub fn capabilities(&self) -> Value {
        let legend = self.legend.clone().unwrap_or_else(|| {
            json!({"tokenTypes": ["namespace", "type", "struct", "function", "variable", "comment", "keyword"], "tokenModifiers": ["declaration", "documentation", "readonly"]})
        });
        let mut caps = json!({
            "textDocumentSync": 1, "definitionProvider": true, "typeDefinitionProvider": true, "implementationProvider": true,
            "referencesProvider": true, "hoverProvider": true, "semanticTokensProvider": {"legend": legend, "full": true},
            "documentHighlightProvider": true, "callHierarchyProvider": true, "workspaceSymbolProvider": true,
        });
        match self.encoding.as_deref().unwrap_or("utf-8") {
            "none" => {}
            name => caps["positionEncoding"] = json!(name),
        }
        caps
    }

    /// The result of the request `method` with `params`.
    pub fn result(&self, method: &str, params: &Value) -> Value {
        let uri = params["textDocument"]["uri"].as_str().unwrap_or_default();
        if let Some(fixed) = self.answers.iter().find(|f| f.fits(method, params)) {
            return fixed.result.clone();
        }
        match (method, &self.hover) {
            ("textDocument/hover", Some(markdown)) => {
                json!({"contents": {"kind": "markdown", "value": markdown}})
            }
            ("textDocument/semanticTokens/full", _) => {
                let data = self
                    .tokens
                    .iter()
                    .find(|t| uri.ends_with(&format!("/{}", t.file)))
                    .map(|t| t.data.clone());
                data.map_or(Value::Null, |data| json!({"data": data}))
            }
            _ => Value::Null,
        }
    }
}

fn fail(text: &str) -> ! {
    eprintln!("zendo-mock-lsp: {text}");
    process::exit(2)
}
