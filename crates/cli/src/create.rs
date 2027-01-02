//! `init`, `new-component` and `setup`, with no argument parser in them.
//!
//! An `Err` is a refusal. Nothing was written, and the caller prints it and exits 2. A failure after
//! the first write is printed here and gives exit 1.
//!
//! [`init`] has to be called before a program looks for a project. [`new_component`] expects a
//! manifest that the extensions have configured, and nothing enforces it, per
//! `issue@knowledge-architect@a-caller-of-our-crates-can-skip-configuring-the-manifest`. Both print what they
//! did instead of returning it. See
//! `issue@knowledge-architect@some-commands-print-instead-of-returning-a-result`.

mod command;
mod output;
mod setup;

pub(crate) use command::{check_name, init, new_component, InitOptions};
pub(crate) use setup::setup;
