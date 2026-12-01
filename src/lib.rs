//! `bioassert` library: the assertion engine behind the CLI.
//!
//! The crate is organised into layers, mirroring the assertion pipeline: [`core`] (shared types
//! and traits), [`resources`] (one module per resource family, each owning its executors and
//! suggest provider), and [`engine`] (parsing, dispatch, and reporting). [`suggest`] is the
//! inverse layer: it inspects a file and proposes a default set of assertions.

pub mod core;
pub mod engine;
pub mod resources;
pub mod suggest;
