//! Compile the maintenance template against the same interfaces that
//! a target project pins. This wrapper also reads our own checkout variable.
//!
//! The included main belongs to the adopting project and need not use this
//! repository's xtask output helpers.

// This target links no library of its package, so it reads the variable itself.
const _: Option<&str> = option_env!("KNOWLEDGE_ARCHITECT_CHECKOUT");

include!("../../../crates/cli/src/create/scaffold/xtask-main.rs");
