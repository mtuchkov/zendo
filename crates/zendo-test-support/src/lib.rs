//! The support of the tests of zendo (ADR 0049): the folders of the tests (`test_folder`) and the
//! helpers of the tests that are of no one module and name no module of zendo (`testing`). Each
//! crate of zendo takes it as a dev-dependency only, so it is never shipped.
pub mod test_folder;
pub mod testing;
