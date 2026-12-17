//! What a heartbeat of a zendo process tells of one of its sessions (ADR 0021).
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct SessionInfo {
    pub id: usize,
    pub name: String,
    /// `works`, `waits`, `idle` or `no thread`.
    pub state: String,
}
