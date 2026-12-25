//! What the commands read of the environment of the process. It is a value that the caller hands
//! in, so that a test can choose one without a process of its own.
//!
//! The maintenance tool compiles this file too, per
//! `design@knowledge-architect@internals-included-not-exported`.

use std::ffi::OsString;
use std::path::PathBuf;

/// The environment variables that the commands use, as they are set. An empty one counts as unset.
///
/// A command reads no other variable, except that Git reads its own and that Windows chooses the
/// temporary directory that `show --redact` replaces. The hostname is always that of the machine.
#[derive(Clone, Debug, Default)]
pub struct Environment {
    /// Whether the rules of Windows apply for the home directory, the user name and the place of
    /// `redact.toml`.
    pub windows: bool,
    /// `CLAUDE_CONFIG_DIR`, the directory of Claude Code. Without it, `.claude` in `home`.
    pub claude_config_dir: Option<OsString>,
    /// `CODEX_HOME`, the directory of Codex. Without it, `.codex` in `home_dir`.
    pub codex_home: Option<OsString>,
    /// The home directory as the standard library finds it, also without `HOME`. Only the search
    /// for Codex uses it.
    pub home_dir: Option<PathBuf>,
    /// `HOME`.
    pub home: Option<OsString>,
    /// `USERPROFILE`.
    pub userprofile: Option<OsString>,
    /// `USER`.
    pub user: Option<OsString>,
    /// `USERNAME`.
    pub username: Option<OsString>,
    /// `XDG_CONFIG_HOME`.
    pub xdg_config_home: Option<OsString>,
    /// `APPDATA`.
    pub appdata: Option<OsString>,
    /// `TMPDIR`.
    pub tmpdir: Option<OsString>,
}

impl Environment {
    /// The environment of this process.
    #[must_use]
    pub fn of_the_process() -> Environment {
        let var = std::env::var_os;
        Environment {
            windows: cfg!(windows),
            claude_config_dir: var("CLAUDE_CONFIG_DIR"),
            codex_home: var("CODEX_HOME"),
            home_dir: std::env::home_dir(),
            home: var("HOME"),
            userprofile: var("USERPROFILE"),
            user: var("USER"),
            username: var("USERNAME"),
            xdg_config_home: var("XDG_CONFIG_HOME"),
            appdata: var("APPDATA"),
            tmpdir: var("TMPDIR"),
        }
    }
}

/// The value of a variable, unless it is empty.
pub(crate) fn set(value: &Option<OsString>) -> Option<&OsString> {
    value.as_ref().filter(|v| !v.is_empty())
}
