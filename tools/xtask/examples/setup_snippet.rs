//! Compile the maintenance template against the same interfaces that
//! a target project pins. This wrapper also reads our own checkout variable.

// This target links no library of its package, so it reads the variable itself.
const _: Option<&str> = option_env!("KNOWLEDGE_ARCHITECT_CHECKOUT");

include!("../../../crates/create/src/scaffold/xtask-main.rs");
