//! The JSON-RPC messages between zendo and a language server (ADR 0037): the capabilities of the
//! client, requests, notifications, and the answers to the requests of a server.

use crate::core::shared::lsp::Options;
use crate::core::shared::lsp::client::Kind;
use crate::core::shared::lsp::position::uri;
use serde_json::{Value, json};
use std::path::Path;

/// What a message of the server is.
#[derive(Debug, PartialEq, Eq)]
pub enum Incoming {
    /// A request that needs an answer of zendo.
    Request,
    Notification,
    /// The answer to the request of zendo with this id.
    Answer(u64),
    /// Not a message that zendo knows.
    Other,
}

/// The kind of the message `m`.
pub fn kind_of(m: &Value) -> Incoming {
    let answer = m.get("result").is_some() || m.get("error").is_some();
    match (m.get("method").is_some(), m.get("id")) {
        (true, Some(_)) => Incoming::Request,
        (true, None) => Incoming::Notification,
        (false, Some(id)) if answer => id.as_u64().map_or(Incoming::Other, Incoming::Answer),
        _ => Incoming::Other,
    }
}

/// A request; null params are left out, as JSON-RPC 2.0 wants.
pub fn request(id: u64, method: &str, params: Value) -> Value {
    let mut m = notification(method, params);
    m["id"] = json!(id);
    m
}

/// A notification; null params are left out.
pub fn notification(method: &str, params: Value) -> Value {
    let mut m = json!({"jsonrpc": "2.0", "method": method});
    if !params.is_null() {
        m["params"] = params;
    }
    m
}

/// The answer to the request `method` of a server with the id `id`: null where the request only
/// tells zendo something, no setting for each item of `workspace/configuration`, the checkout
/// `root` for `workspace/workspaceFolders`, and the error MethodNotFound for any other request.
pub fn reply(id: &Value, method: &str, params: &Value, root: &Path) -> Value {
    let result = match method {
        "workspace/workspaceFolders" => folders(root),
        "window/workDoneProgress/create"
        | "client/registerCapability"
        | "client/unregisterCapability" => Value::Null,
        "workspace/configuration" => {
            Value::Array(vec![
                Value::Null;
                params["items"].as_array().map_or(0, Vec::len)
            ])
        }
        _ => {
            return json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32601, "message": format!("zendo does not know {method}")}});
        }
    };
    json!({"jsonrpc": "2.0", "id": id, "result": result})
}

/// The params of `initialize` for the checkout `root` and the process `pid` of zendo `version`,
/// with the `initializationOptions` of the entry, where it has them (LSP-23).
pub fn initialize(root: &Path, (pid, version): (u32, &str), options: Option<&Options>) -> Value {
    let mut params = capabilities(root, pid);
    params["clientInfo"]["version"] = version.into();
    if let Some(options) = options {
        params["initializationOptions"] = Value::Object(options.clone());
    }
    params
}

/// The params of `initialize` without the options.
fn capabilities(root: &Path, pid: u32) -> Value {
    let tokens = json!({
        "requests": {"full": true},
        "formats": ["relative"],
        "tokenTypes": ["namespace", "type", "class", "enum", "interface", "struct", "typeParameter", "parameter", "variable",
            "property", "enumMember", "function", "method", "macro", "keyword", "modifier", "comment", "string", "number", "operator"],
        "tokenModifiers": ["declaration", "definition", "readonly", "static", "documentation", "defaultLibrary"],
        "multilineTokenSupport": false,
        "overlappingTokenSupport": false,
    });
    let link = json!({"linkSupport": true});
    json!({
        "processId": pid,
        "clientInfo": {"name": "zendo"},
        "rootUri": uri(root),
        "workspaceFolders": folders(root),
        "capabilities": {
            "general": {"positionEncodings": ["utf-8", "utf-16"]},
            "window": {"workDoneProgress": true},
            "workspace": {"configuration": true, "workspaceFolders": true, "symbol": {}},
            "textDocument": {
                "synchronization": {"didSave": false, "willSave": false, "willSaveWaitUntil": false},
                "definition": link, "typeDefinition": link, "implementation": link,
                "references": {}, "documentHighlight": {}, "callHierarchy": {},
                "hover": {"contentFormat": ["markdown", "plaintext"]},
                "semanticTokens": tokens,
            },
        },
    })
}

/// The workspace folders of the checkout `root`: the checkout alone.
fn folders(root: &Path) -> Value {
    let name = root
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    json!([{"uri": uri(root), "name": name}])
}

/// The params of a request at a position of a file.
pub fn at(path: &Path, line: usize, character: u32) -> Value {
    json!({"textDocument": {"uri": uri(path)}, "position": {"line": line, "character": character}})
}

#[cfg(test)]
#[path = "messages_tests.rs"]
mod tests;

/// The method of the JSON-RPC request that asks for a `Kind`.
pub(super) fn method(kind: Kind) -> &'static str {
    match kind {
        Kind::Definition => "textDocument/definition",
        Kind::TypeDefinition => "textDocument/typeDefinition",
        Kind::Implementation => "textDocument/implementation",
        Kind::References => "textDocument/references",
        Kind::Hover => "textDocument/hover",
        Kind::Highlights => "textDocument/documentHighlight",
        Kind::Callers | Kind::Callees => "textDocument/prepareCallHierarchy",
    }
}
