//! `zendo tea-demo`: a small app that is the example of the architecture of the zendo book
//! (`docs/book`). It uses no code of zendo, and zendo uses none of its code (TEA-1); the command
//! is the only common place. The rules are in `docs/zendo/tea-demo/tea-demo.md`.

mod core;
mod runtime;

pub use runtime::run;
