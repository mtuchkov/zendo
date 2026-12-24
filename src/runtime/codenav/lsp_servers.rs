//! The language servers of the runtime (ADR 0037): a long-lived service that runs the server of
//! each `Sub::Code` of the core, gives it the commands of the core, and tells its events as
//! messages (SUB-2, SUB-3). A new start of a server is a new subscription; a subscription that is
//! gone drops the handle of its server, which stops it. The look for the languages of a checkout
//! is a command that runs away from the loop (`look`). The events of the servers go through the
//! sink of the servers, which wraps them into the message of the root (ADR 0043).
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::core::app::Sub;
use crate::core::codenav;
use crate::core::codenav::lsp::{Looked, LspCmd, News, Run, Wanted};
use crate::core::shared::lsp::{Language, client};
use crate::lsp;
use crate::lsp::Start;
use crate::runtime::codenav::lsp_client::{self, Server};
use crate::runtime::platform::sink::Sink;
use crate::setup::config;
use crate::setup::config::lsp_choice;
use std::{env, fs};
use tokio::runtime::Handle;

pub struct Servers {
    sink: Sink<News>,
    on: BTreeMap<Run, Server>,
    /// The version of zendo that a server hears at its start, which the root gives (ADR 0049).
    pub(in crate::runtime) version: &'static str,
}

impl Servers {
    pub fn new(sink: Sink<News>) -> Self {
        Servers {
            sink,
            on: BTreeMap::new(),
            version: "",
        }
    }

    /// Start the server of each new `Sub::Code` of `wanted`, and stop the one of each that is gone
    /// (SUB-2). Without a runtime of tokio no server starts: a step of a test with no runtime.
    pub fn sync(&mut self, wanted: &[Sub]) {
        let now: BTreeMap<&Run, &Wanted> = wanted
            .iter()
            .filter_map(|sub| {
                if let Sub::Code(codenav::Sub::Server(w)) = sub {
                    Some((&w.run, w))
                } else {
                    None
                }
            })
            .collect();
        self.on.retain(|run, _| now.contains_key(run));
        if Handle::try_current().is_err() {
            return;
        }
        for (run, w) in now {
            if !self.on.contains_key(run) {
                let server = self.start(w);
                self.on.insert(run.clone(), server);
            }
        }
    }

    /// The server of `wanted`, with a task that tells its events until its last one.
    fn start(&self, wanted: &Wanted) -> Server {
        let start = Start {
            language: wanted.run.key.language.clone(),
            command: wanted.command.clone(),
            root: wanted.run.key.checkout.clone(),
            limits: wanted.limits,
            options: wanted.options.clone(),
            version: self.version,
        };
        let (server, mut events) = lsp_client::start(start);
        let (sink, run) = (self.sink.clone(), wanted.run.clone());
        tokio::spawn(async move {
            while let Some(event) = events.recv().await {
                sink.send(News::Event(run.clone(), event));
            }
        });
        server
    }

    /// A command of the core for the server of its start, while it runs.
    pub fn send(&self, run: &Run, command: client::Cmd) {
        if let Some(server) = self.on.get(run) {
            server.send(command);
        }
    }

    /// At the exit: each server gets the stop, and the exit does not wait for it: the writes of the
    /// documents keep the whole time limit of the exit (B4B-3, WRITE-7). A server ends by its stop
    /// while the program ends, and the end of the runtime ends its process group.
    pub fn finish(&mut self) {
        self.on
            .values()
            .for_each(|server| server.send(client::Cmd::Stop));
        self.on.clear();
    }
}

/// A command of the core for the servers that runs away from the loop: the look for the languages
/// of a checkout, and the free memory. The answer is the news of the servers only, which the
/// dispatch of `perform` wraps (ADR 0043, COMP-6). A command for a server goes to `Servers::send`.
pub fn perform(command: LspCmd) -> Option<News> {
    match command {
        LspCmd::Look { checkout, langs } => {
            let looked = look(&checkout, &langs);
            Some(News::Found { checkout, looked })
        }
        LspCmd::Send(..) => None,
        LspCmd::Memory => Some(News::Memory(free_memory())),
    }
}

/// The free memory in bytes (LSP-15): on Linux the smaller of `MemAvailable` of `/proc/meminfo`
/// and the least room left in a memory limit of the cgroup of zendo or of one above it (cgroup v2), so that a container
/// with a small limit on a large machine counts as short; none elsewhere, which the core counts as
/// short.
pub fn free_memory() -> Option<u64> {
    let read = |path: &Path| fs::read_to_string(path).ok();
    let host = read(Path::new("/proc/meminfo"))
        .as_deref()
        .and_then(mem_available);
    // A limit can sit on the cgroup of zendo or on one above it: the least room counts.
    let group = read(Path::new("/proc/self/cgroup"))
        .as_deref()
        .and_then(cgroup_dir)
        .and_then(|dir| {
            let leaf = Path::new("/sys/fs/cgroup").join(dir.trim_start_matches('/'));
            let room = |d: &Path| {
                let free = read(&d.join("memory.stat"))
                    .as_deref()
                    .and_then(inactive_file)
                    .unwrap_or(0);
                cgroup_room(
                    &read(&d.join("memory.max"))?,
                    &read(&d.join("memory.current"))?,
                    free,
                )
            };
            leaf.ancestors()
                .take_while(|d| d.starts_with("/sys/fs/cgroup"))
                .filter_map(room)
                .min()
        });
    match (host, group) {
        (Some(host), Some(group)) => Some(host.min(group)),
        (host, group) => host.or(group),
    }
}

/// The folder of the cgroup v2 of the text of `/proc/self/cgroup`: the line `0::<path>`.
pub fn cgroup_dir(text: &str) -> Option<&str> {
    text.lines().find_map(|line| line.strip_prefix("0::"))
}

/// The room left in a cgroup with the limit `max` and the use `current`, of which the page cache
/// `free` can be freed; none without a limit.
pub fn cgroup_room(max: &str, current: &str, free: u64) -> Option<u64> {
    let max: u64 = max.trim().parse().ok()?;
    let current: u64 = current.trim().parse().ok()?;
    Some(max.saturating_sub(current.saturating_sub(free)))
}

/// The page cache that the system can free, `inactive_file` of the text of `memory.stat`, in bytes.
pub fn inactive_file(text: &str) -> Option<u64> {
    text.lines()
        .find_map(|l| l.strip_prefix("inactive_file "))
        .and_then(|n| n.trim().parse().ok())
}

/// `MemAvailable` of the text of `/proc/meminfo`, in bytes.
pub fn mem_available(text: &str) -> Option<u64> {
    let line = text.lines().find(|l| l.starts_with("MemAvailable:"))?;
    let mut words = line.split_whitespace().skip(1);
    let number: u64 = words.next()?.parse().ok()?;
    let unit = match words.next() {
        Some("kB") => 1024,
        None => 1,
        Some(_) => return None,
    };
    number.checked_mul(unit)
}

/// What the choice of the languages `langs` in `checkout` needs from the disk (LSP-2, LSP-8): the
/// real folder of the main checkout of its repository, the lists of each language as real
/// folders, and the languages that the checkout has; nothing outside a repository. The core makes
/// the choice (`Looked::on`).
pub fn look(checkout: &Path, langs: &[Language]) -> Looked {
    let home = env::var_os("HOME").map_or_else(|| PathBuf::from("/"), PathBuf::from);
    let Some(main) = config::main_checkout(checkout) else {
        return Looked::default();
    };
    let real = lsp_choice::real;
    let listed = langs
        .iter()
        .map(|l| (l.name.clone(), l.listed(&home).through(real)))
        .collect();
    let has = lsp::detected(checkout, langs)
        .into_iter()
        .map(|l| l.name.clone())
        .collect();
    Looked {
        main: Some(real(&main)),
        listed,
        has,
    }
}

#[cfg(test)]
#[path = "lsp_servers_tests.rs"]
mod tests;
