//! Compiles the main.rs that `klarch` gives to a new project's maintenance crate, against our
//! current libraries. A change that would break it fails here.

// Ties this target to its checkout, per
// `design@knowledge-architect@a-build-is-tied-to-its-checkout`. This package has no library that
// would.
const _: Option<&str> = option_env!("KNOWLEDGE_ARCHITECT_CHECKOUT");

include!("../../../crates/cli/src/create/scaffold/xtask-main.rs");
