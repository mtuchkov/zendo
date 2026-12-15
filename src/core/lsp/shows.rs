//! What the servers show and when they need the time: the right end of the tab row (NAV-4,
//! LSP-16), the server in its first indexing that the list of the Symbols tab names (NAV-35), and
//! the time of the next timed change.
use super::{Duration, IDLE, Instant, Key, Language, Lsp, MEASURE_EVERY, Path, State};

/// What the screen draws of the servers (VIEW-1).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct View {
    /// The right end of the tab row (NAV-4, LSP-16).
    pub server: Option<Shows>,
    /// The name of the server in its first indexing that the list of the Symbols tab names
    /// (NAV-35).
    pub indexing: Option<String>,
}

/// What the right end of the tab row shows of the servers of the active checkout.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Shows {
    /// The server reads the code, since `since` (NAV-4).
    Reading { name: String, percent: Option<u32>, since: Instant },
    /// The server starts again at `next` (LSP-16).
    Waits { name: String, next: Instant },
}

impl Shows {
    /// The text at `now`, without the animation: `rust-analyzer 42%`, `rust-analyzer: starts
    /// again in 42 s`.
    pub fn text(&self, now: Instant) -> String {
        match self {
            Shows::Reading { name, percent: Some(p), .. } => format!("{name} {p}%"),
            Shows::Reading { name, percent: None, .. } => name.clone(),
            Shows::Waits { name, next } => format!("{name}: starts again in {} s", seconds(next.saturating_duration_since(now))),
        }
    }

    /// The short text at `now` for a narrow tab row: `42%`, `↻ 42 s`.
    pub fn short(&self, now: Instant) -> String {
        match self {
            Shows::Reading { percent, .. } => percent.map(|p| format!("{p}%")).unwrap_or_default(),
            Shows::Waits { next, .. } => {
                format!("↻ {} s", seconds(next.saturating_duration_since(now)))
            }
        }
    }
}

/// The whole seconds of `d`, rounded up.
fn seconds(d: Duration) -> u64 {
    d.as_millis().div_ceil(1000) as u64
}

/// The name of the server of `lang`: the file name of its program.
pub fn server_name(lang: &Language) -> String {
    let program = lang.command.first().map_or("", String::as_str);
    Path::new(program).file_name().map_or_else(|| program.to_string(), |n| n.to_string_lossy().into_owned())
}

impl Lsp {
    /// What the screen draws of the servers: the right end of the tab row, and the server of
    /// `file` while it is in its first indexing, without a file a server of the active checkout
    /// (NAV-4, NAV-35, LSP-16).
    pub fn view(&self, file: Option<&Path>) -> View {
        let indexing = file.map_or_else(|| self.indexing(), |path| self.indexing_of(path));
        View { server: self.shows(), indexing }
    }

    /// What the right end of the tab row shows of the servers of the active checkout: one that
    /// reads the code, else one that waits for its next start.
    fn shows(&self) -> Option<Shows> {
        let active = self.active.as_ref()?;
        let name = |key: &Key| self.name(key);
        let here = || self.servers.iter().filter(|(k, _)| &k.checkout == active);
        let reading = here().find_map(|(k, s)| match &s.state {
            State::Reading { percent, since, .. } => Some(Shows::Reading { name: name(k), percent: *percent, since: *since }),
            _ => None,
        });
        reading.or_else(|| {
            here().find_map(|(k, s)| match &s.state {
                State::Failed { next, .. } => Some(Shows::Waits { name: name(k), next: *next }),
                _ => None,
            })
        })
    }

    /// The name of the server of the active checkout while it is in its first indexing (NAV-24,
    /// NAV-35, NAV-40).
    pub(super) fn indexing(&self) -> Option<String> {
        let active = self.active.as_ref()?;
        self.servers.iter().find(|(k, s)| &k.checkout == active && s.first.holds()).map(|(k, _)| self.name(k))
    }

    /// The name of the server of `key`: the file name of its program.
    pub(super) fn name(&self, key: &Key) -> String {
        self.lang(&key.language).map(server_name).unwrap_or_else(|| key.language.clone())
    }

    /// The time of the next timed change after `now`: a new start, the next second of the time of
    /// a new start on the tab row, the end of the wait of a request, the idle stop, the end of the
    /// first indexing.
    pub fn wake_at(&self, now: Instant) -> Option<Instant> {
        let shown = match self.shows() {
            Some(Shows::Waits { next, .. }) if next > now => Some(next - Duration::from_secs(seconds(next - now) - 1)),
            _ => None,
        };
        let other = |k: &Key| Some(&k.checkout) != self.active.as_ref();
        let each = self.servers.iter().flat_map(|(k, s)| {
            let next = match s.state {
                State::Failed { next, .. } => Some(next),
                _ => None,
            };
            let asks = s.silent_at();
            let idle = (other(k) && !self.enough_memory()).then_some(s.used + IDLE);
            [next, asks, idle, s.first.ends_at()]
        });
        // While a server of another checkout runs, the model wakes for the next measure of the
        // memory, also while the memory is enough: a cheap step that tells when it gets short (Design).
        let measure = self.measured.filter(|_| self.other_runs()).map(|m| m + MEASURE_EVERY);
        each.chain([shown, measure]).flatten().min()
    }
}

#[cfg(test)]
#[path = "shows_tests.rs"]
mod tests;
