//! Find the programs that still work in a slot, through `/proc`. Why `release` only names them and
//! what the search misses is in `design@worktree-pool@release-names-what-still-runs`.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// What the links in `/proc/self/ns/` read outside every sandbox and container. Linux gives its
/// first namespaces these fixed numbers, per `grounding@knowledge-architect@termination-evidence`.
/// In another one the search finds nothing outside it and reports no error.
const FIRST_NAMESPACES: [(&str, &str); 2] =
    [("pid", "pid:[4026531836]"), ("user", "user:[4026531837]")];

/// The programs that ran when it was made, and where each worked.
pub(crate) struct Search {
    /// The number, the working directory and the command of each.
    found: Vec<(u32, PathBuf, String)>,
    /// Why programs may be missing from `found`. `None` if the search could see all of this user's.
    pub(crate) blind: Option<&'static str>,
}

impl Search {
    /// Look at every process under `proc`. `me` is the process that asks. It and those that started
    /// it are left out, so that a command typed inside the slot does not name its own shell.
    pub(crate) fn new(proc: &Path, me: u32) -> Search {
        let Ok(entries) = std::fs::read_dir(proc) else {
            return Search {
                found: Vec::new(),
                blind: Some("cannot see on this system whether a program still works in a slot"),
            };
        };
        let ours = with_ancestors(proc, me);
        let mut found: Vec<_> = entries
            .flatten()
            .filter_map(|e| e.file_name().to_str()?.parse::<u32>().ok())
            .filter(|pid| !ours.contains(pid))
            // A process can end while we look, and we cannot read those of other users.
            .filter_map(|pid| {
                let cwd = std::fs::read_link(proc.join(pid.to_string()).join("cwd")).ok()?;
                Some((pid, cwd, command(proc, pid)))
            })
            .collect();
        found.sort_unstable();
        let sees_all = FIRST_NAMESPACES.iter().all(|(kind, first)| {
            std::fs::read_link(proc.join("self/ns").join(kind)).is_ok_and(|l| l == Path::new(first))
        });
        Search {
            found,
            blind: (!sees_all).then_some(
                "this command runs in a sandbox or a container and cannot see programs outside \
                 it, which may still work in a slot",
            ),
        }
    }

    /// The programs that work in `slot` or below it, one on each line, with a line break before
    /// each. `None` does not prove that nothing uses the slot. A program can use it from another
    /// directory, and an agent of a harness is no process of its own.
    pub(crate) fn working_in(&self, slot: &Path) -> Option<String> {
        // The kernel gives the working directory with every link resolved.
        let slot = slot.canonicalize().unwrap_or_else(|_| slot.to_path_buf());
        let lines: String = self
            .found
            .iter()
            .filter(|(_, cwd, _)| cwd.starts_with(&slot))
            .map(|(pid, _, command)| format!("\n  {pid}  {command}"))
            .collect();
        (!lines.is_empty()).then_some(lines)
    }
}

/// The programs on this system.
pub(crate) fn search() -> Search {
    Search::new(Path::new("/proc"), std::process::id())
}

/// `pid` and the processes above it.
fn with_ancestors(proc: &Path, pid: u32) -> BTreeSet<u32> {
    let mut seen = BTreeSet::new();
    let mut next = Some(pid);
    while let Some(pid) = next.filter(|pid| seen.insert(*pid)) {
        next = std::fs::read_to_string(proc.join(pid.to_string()).join("status"))
            .ok()
            .and_then(|status| {
                let parent = status.lines().find_map(|l| l.strip_prefix("PPid:"))?;
                parent.trim().parse().ok()
            });
    }
    seen
}

/// The command line of `pid` on one line, shortened, since that of a compiler can fill a screen.
fn command(proc: &Path, pid: u32) -> String {
    const LONGEST: usize = 100;
    let bytes = std::fs::read(proc.join(pid.to_string()).join("cmdline")).unwrap_or_default();
    let text: String = String::from_utf8_lossy(&bytes)
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    let text = text.trim();
    if text.is_empty() {
        return "(its command cannot be read)".to_string();
    }
    if text.chars().count() <= LONGEST {
        return text.to_string();
    }
    let start: String = text.chars().take(LONGEST).collect();
    format!("{start}...")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A system without `/proc` must not look like one where nothing runs.
    #[test]
    fn a_system_without_proc_says_that_it_cannot_see() {
        let dir = tempfile::TempDir::with_prefix("klarch-no-proc-").unwrap();
        let search = Search::new(&dir.path().join("proc"), 1);
        let said = search.blind.expect("a reason");
        assert!(said.contains("cannot see on this system"), "{said}");
    }

    /// A directory stands in for `/proc`, since a test cannot enter a sandbox on every machine.
    /// Process 10 asks, 9 started it, and 20 is a leftover. All three work in slot 1. 30 works in
    /// slot 10, whose path begins the same. Windows refuses the names that the kernel gives the links
    /// here, and has no `/proc`, per `design@knowledge-architect@platform-skips`.
    #[cfg(unix)]
    #[test]
    fn a_leftover_is_named_and_a_sandbox_is_said() {
        use std::os::unix::fs::symlink;
        let dir = tempfile::TempDir::with_prefix("klarch-proc-").unwrap();
        let root = dir.path().canonicalize().unwrap();
        let (proc, slot, other) = (root.join("proc"), root.join("1"), root.join("10"));
        std::fs::create_dir_all(slot.join("src")).unwrap();
        std::fs::create_dir_all(&other).unwrap();
        for (pid, parent, cwd) in [
            (9, 0, &slot),
            (10, 9, &slot),
            (20, 1, &slot),
            (30, 1, &other),
        ] {
            let at = proc.join(pid.to_string());
            std::fs::create_dir_all(&at).unwrap();
            std::fs::write(at.join("status"), format!("Name:\tx\nPPid:\t{parent}\n")).unwrap();
            std::fs::write(at.join("cmdline"), "cargo\0test\0--workspace\0").unwrap();
            let cwd = if pid == 20 {
                cwd.join("src")
            } else {
                cwd.clone()
            };
            symlink(cwd, at.join("cwd")).unwrap();
        }
        let ns = proc.join("self/ns");
        std::fs::create_dir_all(&ns).unwrap();
        symlink("pid:[4026531836]", ns.join("pid")).unwrap();
        symlink("user:[4026531837]", ns.join("user")).unwrap();

        // The path of a pool can go through a link, and the kernel gives the resolved one.
        let link = root.join("link");
        symlink(&slot, &link).unwrap();
        let search = Search::new(&proc, 10);
        let leftover = Some("\n  20  cargo test --workspace".to_string());
        assert_eq!(search.working_in(&link), leftover);
        assert_eq!(search.blind, None);

        for kind in ["pid", "user"] {
            let link = ns.join(kind);
            let first = std::fs::read_link(&link).unwrap();
            std::fs::remove_file(&link).unwrap();
            symlink(format!("{kind}:[4026532847]"), &link).unwrap();
            let search = Search::new(&proc, 10);
            assert_eq!(search.working_in(&slot), leftover, "{kind}");
            assert!(search.blind.expect(kind).contains("sandbox"));
            std::fs::remove_file(&link).unwrap();
            symlink(first, &link).unwrap();
        }
    }
}
