//! The answers of the mock language server to the messages of the client, by its script.

use crate::script::Script;
use crate::{Log, Out, script};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::time::Duration;
use std::{process, thread};

pub struct Mock {
    script: Script,
    pub log: Log,
    out: Out,
    /// The requests answered after the handshake.
    served: usize,
    /// The answers that wait for the cancel of their request (`hold`), by the id of the request,
    /// with their method.
    held: HashMap<String, (Value, String)>,
}

impl Mock {
    pub fn new(script: Script, log: Log, out: Out) -> Mock {
        Mock {
            script,
            log,
            out,
            served: 0,
            held: HashMap::new(),
        }
    }

    /// A message of the client: a request, a notification, or an answer to a request of the mock.
    pub fn message(&mut self, message: &Value) {
        let Some(method) = message["method"].as_str() else {
            let mut line = message.clone();
            line["answer"] = message.get("id").cloned().unwrap_or(Value::Null);
            return self.log.line(line);
        };
        let mut line = json!({"method": method, "params": message["params"]});
        if let Some(id) = message.get("id") {
            line["id"] = id.clone();
        }
        self.log.line(line);
        match message.get("id") {
            Some(id) => self.request(id.clone(), method, &message["params"]),
            None => self.notification(method, &message["params"]),
        }
    }

    fn request(&mut self, id: Value, method: &str, params: &Value) {
        if !matches!(method, "initialize" | "shutdown") {
            if self.script.exit_after.is_some_and(|n| self.served >= n) {
                eprintln!("the mock ends after {} requests", self.served);
                process::exit(1);
            }
            self.served += 1;
        }
        if method == "initialize" {
            self.script.noise.iter().for_each(|text| self.out.raw(text));
            self.asks("early", &self.script.early);
        }
        if self.script.silent.iter().any(|m| m == method) {
            return;
        }
        let result = match method {
            "initialize" => {
                json!({"capabilities": self.script.capabilities(), "serverInfo": {"name": "zendo-mock-lsp"}})
            }
            "shutdown" => Value::Null,
            _ => self.script.result(method, params),
        };
        let answer = json!({"jsonrpc": "2.0", "id": id, "result": result});
        if self.script.hold.iter().any(|m| m == method) {
            self.held
                .insert(id.to_string(), (answer, method.to_string()));
            return;
        }
        let (out, log, method) = (self.out.clone(), self.log.clone(), method.to_string());
        let wait = self.script.delay.get(&method).copied().unwrap_or(0);
        let send = move || {
            thread::sleep(Duration::from_millis(wait));
            out.send(answer);
            log.line(json!({"sent": method}));
        };
        if wait == 0 {
            send();
        } else {
            thread::spawn(send);
        }
    }

    fn notification(&mut self, method: &str, params: &Value) {
        match method {
            "initialized" => self.after_handshake(),
            "textDocument/didChange" => self.works("check-", &self.script.on_change),
            "exit" if !self.script.no_exit => process::exit(0),
            "$/cancelRequest" => {
                if let Some((answer, method)) = self.held.remove(&params["id"].to_string()) {
                    self.out.send(answer);
                    self.log.line(json!({"sent": method}));
                }
            }
            _ => {}
        }
    }

    /// The progress steps and the requests of the script; then, for `deaf`, no more reads.
    fn after_handshake(&self) {
        self.works("", &self.script.progress);
        self.asks("ask", &self.script.ask);
        if self.script.deaf {
            self.log.line(json!({"deaf": true}));
            loop {
                thread::sleep(Duration::from_secs(3600));
            }
        }
    }

    /// The works of the progress `steps`, with the ids `create-<prefix><n>` and the tokens
    /// `<prefix><n>`, or `work-<n>` with no prefix.
    fn works(&self, prefix: &str, steps: &[script::Step]) {
        let progress = |token: &Value, value: Value| json!({"jsonrpc": "2.0", "method": "$/progress", "params": {"token": token, "value": value}});
        for (n, step) in steps.iter().enumerate() {
            let token = step.token.clone().unwrap_or_else(|| {
                json!(if prefix.is_empty() {
                    format!("work-{n}")
                } else {
                    format!("{prefix}{n}")
                })
            });
            self.out.send(json!({"jsonrpc": "2.0", "id": format!("create-{prefix}{n}"), "method": "window/workDoneProgress/create", "params": {"token": token}}));
            let mut begin = json!({"kind": "begin", "title": step.title});
            if let Some(first) = step.percents.first() {
                begin["percentage"] = json!(first);
            }
            self.out.send(progress(&token, begin));
            step.percents.iter().skip(1).for_each(|p| {
                self.out
                    .send(progress(&token, json!({"kind": "report", "percentage": p})))
            });
            if step.end {
                self.out.send(progress(&token, json!({"kind": "end"})));
            }
        }
    }

    /// A request of each method, with the ids `<prefix>-<n>`.
    fn asks(&self, prefix: &str, methods: &[String]) {
        for (n, method) in methods.iter().enumerate() {
            let params = match method.as_str() {
                "workspace/configuration" => json!({"items": [{"section": "rust-analyzer"}]}),
                "client/registerCapability" => json!({"registrations": []}),
                _ => json!({}),
            };
            self.out.send(json!({"jsonrpc": "2.0", "id": format!("{prefix}-{n}"), "method": method, "params": params}));
        }
    }
}
