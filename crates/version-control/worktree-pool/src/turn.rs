//! One command at a time works on the pool of a clone, per
//! `design@worktree-pool@one-command-at-a-time`.

use knowledge_architect_git::common_dir;
use std::fs::{File, TryLockError};
use std::io::Write as _;
use std::path::Path;
use std::time::{Duration, Instant};

/// The lock file, in the Git directory that all worktrees of the clone share. It is empty and stays
/// there. It does not end in `.lock`, since people delete such files after a crash of Git.
const FILE: &str = "klarch-worktree-turn";

/// How long a command waits before it says so.
const PATIENCE: Duration = Duration::from_secs(2);

/// The time between two attempts until then.
const POLL: Duration = Duration::from_millis(10);

/// Other commands on the same pool wait until this is dropped. The system ends it too if the process
/// dies.
///
/// Never ask for a second one while the first is held, also not through another command of this
/// crate. It would wait for ever.
pub(crate) struct Turn {
    _file: Option<File>,
}

impl Turn {
    /// Wait until no other command works on the pool of the clone that `root` lies in.
    ///
    /// If the file cannot be opened or locked, for example in a sandbox where the Git directory is
    /// read-only, the command goes on without a turn. The leases still keep two takes apart.
    pub(crate) fn wait(root: &Path) -> Turn {
        Turn {
            _file: common_dir(root).ok().and_then(|common| lock(&common)),
        }
    }

    /// End the turn, and leave time for a command that waits. Without the pause, a caller that asks
    /// for its next turn at once would nearly always get it before them.
    pub(crate) fn give_way(self) {
        drop(self);
        std::thread::sleep(POLL * 2);
    }
}

fn lock(common: &Path) -> Option<File> {
    let file = File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(common.join(FILE))
        .ok()?;
    let start = Instant::now();
    while start.elapsed() < PATIENCE {
        match file.try_lock() {
            Ok(()) => return Some(file),
            Err(TryLockError::WouldBlock) => std::thread::sleep(POLL),
            Err(TryLockError::Error(_)) => return None,
        }
    }
    // The other functions here return what the user should hear. This one is printed at once, since
    // nothing returns while we wait.
    let _ = writeln!(
        std::io::stderr(),
        "waiting for another `worktree` command in this repository to finish. If it does not, look \
         for a `klarch worktree` that hangs, for example in a Git hook"
    );
    file.lock().ok().map(|()| file)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::release::{release_leases, ReleaseArgs};
    use crate::test_support::*;
    use crate::{feature, list, prune, FeatureArgs};
    use std::sync::mpsc::channel;

    /// Each command waits for one that is at work, and goes on after it.
    #[test]
    fn every_command_waits_for_its_turn() {
        let repo = Repo::new("turn");
        let held = repo.take(&["a"], NOW).expect("a take");
        let root = repo.root();
        let commands: [(&str, &(dyn Fn() + Sync)); 5] = [
            ("take", &|| drop(repo.take(&["b"], NOW).expect("a take"))),
            ("release", &|| {
                let args = ReleaseArgs::Take {
                    take: held.take.clone(),
                    slots: Vec::new(),
                };
                release_leases(&root, &args, NOW, &mut Vec::new()).expect("released");
            }),
            ("list", &|| drop(list(&root).expect("a listing"))),
            ("prune", &|| {
                drop(prune(&root, &unused_for(0)).expect("pruned"))
            }),
            ("feature", &|| {
                let args = FeatureArgs {
                    branch: "topic".to_string(),
                    at: None,
                };
                feature(&root, &args).expect("a feature worktree");
            }),
        ];
        for (name, command) in commands {
            let turn = Turn::wait(&root);
            assert!(turn._file.is_some(), "the lock works here");
            std::thread::scope(|s| {
                let (done, finished) = channel();
                s.spawn(move || {
                    command();
                    done.send(()).expect("heard");
                });
                let early = finished.recv_timeout(Duration::from_millis(400));
                drop(turn);
                assert!(early.is_err(), "`{name}` did not wait");
                finished
                    .recv_timeout(Duration::from_secs(60))
                    .unwrap_or_else(|_| panic!("`{name}` never got its turn"));
            });
        }
    }

    /// Where the Git directory cannot be written, a command works as it would without the lock.
    #[test]
    fn a_command_goes_on_where_the_lock_file_cannot_be_opened() {
        let repo = Repo::new("no-turn");
        std::fs::create_dir(repo.root().join(".git").join(FILE)).expect("a directory in its place");
        assert!(Turn::wait(&repo.root())._file.is_none());
        repo.take(&["a"], NOW).expect("a take");
    }
}
