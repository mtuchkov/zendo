//! The runtime: what does the IO for the core (chapter 1 of the zendo book). It gives each event
//! to `update` as a message with its time, and does the commands that `update` returns. Each
//! pillar has its handler in a folder of its own, over the platform, which belongs to no pillar
//! (ADR 0045).
mod agent;
pub mod codenav;
pub mod docs;
mod machine;
pub mod media;
pub mod platform;
pub mod screen;
