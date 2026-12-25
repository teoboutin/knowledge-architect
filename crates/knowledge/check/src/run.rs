//! The phases of a run, for a caller that drives them itself, such as the test of an extension.
//!
//! First configure the extensions with [`crate::extension::configure`] and gather the inputs with
//! [`crate::commands::Gathered`]. Then call [`foundation`] for phases 1 to 3. If it returns `Ok`,
//! prepare each extension and call [`run_with`] for the last phase.
//!
//! `knowledge-architect-testing` publishes these to the tests of an extension.

pub use crate::check::{foundation, run_with, Phase, Report, Stop, Structure, CHECKS};
