//! The arguments of `history`, per `design@cli@arguments-parse-through-clap`. The work is done by
//! `knowledge_architect_history`.

use clap::{Args, Subcommand};

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use knowledge_architect_history::{
    parse_days, parse_size, Anchor, BackupsArgs, Command, Destination, GatherMessage, KeptPaths,
    ListLargePathsArgs, MoveCommitsArgs, NewMessage, PathGroup, PruneDeadPathsArgs, RewordArgs,
    Selection, SplitByPathArgs, SquashScatteredArgs, DEFAULT_MIN_BYTES,
};

/// The arguments of `history`.
#[derive(Args)]
pub struct HistoryArgs {
    /// Which of the subcommands to run, with its own arguments.
    #[command(subcommand)]
    pub verb: HistoryVerb,
}

/// The subcommands of `history`.
#[derive(Subcommand)]
pub enum HistoryVerb {
    /// List the large files the branch adds. Exits 1 when there is none.
    ///
    /// Each comes with the paths it was added under, the commits that did, and whether HEAD still
    /// has a file there. It writes nothing.
    ListLargePaths(HistoryListLargePathsArgs),
    /// Replace the messages of commits, or edit them. The files stay the same.
    ///
    /// A new message is read from a file, byte for byte. `--replace` and `--filter` change the
    /// current messages of the commits you name. The shell runs what stands between backticks in
    /// an argument, so put such text in a file and use `--message-for`. Uncommitted changes are
    /// left alone. Without `--apply` it prints the plan.
    Reword(HistoryRewordArgs),
    /// List the backups that rewrites left, or drop some of them.
    ///
    /// Select them by age or by name, and add `--apply` to drop them. Git can then delete the old
    /// commits.
    Backups(HistoryBackupsArgs),
    /// Move commits after another one, or the whole branch onto a new base.
    ///
    /// In a project with a manifest, generated files are written again for each commit, so they
    /// cause no conflict. Any other conflict stops the command before anything moves. Without
    /// `--apply` it prints the plan.
    MoveCommits(HistoryMoveCommitsArgs),
    /// Gather commits of the branch into one, or fold each `fixup!` commit into its target.
    ///
    /// `--fixups` also folds `amend!` and `squash!` commits, and exits 0 when there is none. Without
    /// `--apply` it prints the plan.
    SquashScattered(HistorySquashScatteredArgs),
    /// Split commits that change files of several groups, such as code and records.
    ///
    /// The files that no group matches come first and keep the message. Each group follows in a commit
    /// of its own, with its name at the end of the subject. The files at HEAD stay the same, and
    /// uncommitted changes are left alone. Fold `fixup!` commits first. It exits 0 when there is
    /// nothing to split. Without `--apply` it prints the plan.
    SplitByPath(HistorySplitByPathArgs),
    /// Remove from every commit the files that the branch adds and deletes again.
    ///
    /// To get rid of a file added by mistake, delete it, commit that and run this with its path. Without
    /// a path it takes every such file, also a source that was written and replaced, and a commit
    /// that used it may no longer build. A commit that did nothing else is dropped. A file that was moved and is still at HEAD keeps its past. In a project
    /// with a manifest, so do working documents, archived discussions, issues and what `[history]
    /// keep` names. The files at HEAD stay the same, and uncommitted changes are left alone. It exits
    /// 0 when there is nothing to prune. Without `--apply` it prints the plan.
    PruneDeadPaths(HistoryPruneDeadPathsArgs),
}

/// The arguments of `history list-large-paths`.
#[derive(Args)]
pub struct HistoryListLargePathsArgs {
    /// The size a blob is reported at or above: bytes, or a number with a K, M or G suffix for
    /// KiB, MiB or GiB.
    #[arg(long = "min-bytes", value_name = "SIZE", value_parser = parse_size, default_value_t = DEFAULT_MIN_BYTES)]
    pub min_bytes: u64,
    /// The revision the branch was cut from: the range is `merge-base(<base>, HEAD)..HEAD`. It
    /// overrides the manifest's `[project] base`, and is needed where no manifest declares one.
    #[arg(long, value_name = "REV")]
    pub base: Option<String>,
}

/// The arguments of `history reword`: either `--message-for <commit> <file>`, repeated, or commits
/// with one of the other three. The group `messages` takes exactly one of its arguments, so
/// commits alone are refused. That `--message-file` takes a single commit is left to
/// `HistoryVerb::typed`, since clap cannot say it.
#[derive(Args)]
#[command(group(clap::ArgGroup::new("messages").required(true).args(["message_for", "message_file", "replace", "filter"])))]
pub struct HistoryRewordArgs {
    /// A commit of the branch and the file its new message is read from, byte for byte; repeat it
    /// for each commit
    // clap gives one flat list, each commit followed by its file. The values are `OsString` so that
    // a file name need not be UTF-8, as with `--message-file`. `typed` refuses a commit that is not.
    #[arg(
        long = "message-for",
        num_args = 2,
        value_names = ["COMMIT", "FILE"],
        action = clap::ArgAction::Append
    )]
    pub message_for: Vec<OsString>,
    /// The commits whose messages `--replace` or `--filter` edits, or the one that `--message-file`
    /// replaces.
    #[arg(value_name = "COMMIT", conflicts_with = "message_for")]
    pub commits: Vec<String>,
    /// The file the new message of `<COMMIT>` is read from, byte for byte.
    #[arg(long = "message-file", value_name = "FILE", requires = "commits")]
    pub message_file: Option<PathBuf>,
    /// Replace the text OLD by NEW in the message of each commit. OLD is no pattern, and each
    /// message must contain it exactly once. Repeat it for more texts, replaced in that order
    // One flat list as well, each OLD followed by its NEW. Either may begin with a dash.
    #[arg(
        long,
        num_args = 2,
        value_names = ["OLD", "NEW"],
        action = clap::ArgAction::Append,
        allow_hyphen_values = true,
        requires = "commits"
    )]
    pub replace: Vec<String>,
    /// Run COMMAND with `sh -c` for each commit, with the message on its input. What it prints is
    /// the new message, byte for byte. GIT_COMMIT holds the commit. It runs without `--apply` too.
    /// `sh` runs what stands between backticks even if you quoted COMMAND, so put a script that
    /// has some in a file, as in `sed -f <file>`
    #[arg(long, value_name = "COMMAND", requires = "commits")]
    pub filter: Option<String>,
    /// The revision the branch was cut from: the range is `merge-base(<base>, HEAD)..HEAD`. It
    /// overrides the manifest's `[project] base`, and is needed where no manifest declares one.
    #[arg(long, value_name = "REV")]
    pub base: Option<String>,
    /// Write: replay, verify, keep the old head in a backup ref and move the branch; without it,
    /// the plan alone.
    #[arg(long)]
    pub apply: bool,
}

/// The arguments of `history backups`.
#[derive(Args)]
pub struct HistoryBackupsArgs {
    /// Select the backup refs older than this many days, as `30d`.
    #[arg(long = "older-than", value_name = "AGE", value_parser = parse_days)]
    pub older_than: Option<u64>,
    /// Select a backup ref by its full name, whatever its age. Repeat it for each ref.
    #[arg(long, value_name = "REF")]
    pub drop: Vec<String>,
    /// Drop what is selected; without it, the listing alone.
    #[arg(long)]
    pub apply: bool,
}

/// The arguments of `history move-commits`: commits named with `--after`, or none with `--onto`.
/// The group `destination` takes one of its two arguments.
#[derive(Args)]
#[command(group(clap::ArgGroup::new("destination").required(true).args(["after", "onto"])))]
pub struct HistoryMoveCommitsArgs {
    /// The commits of the branch to move, kept in their order on the branch.
    #[arg(value_name = "COMMIT", conflicts_with = "onto")]
    pub commits: Vec<String>,
    /// The commit the named commits are placed right after: a commit of the branch not named, or
    /// the branch's merge base, which puts them first.
    #[arg(long, value_name = "REV", requires = "commits")]
    pub after: Option<String>,
    /// The new base every commit of the branch is moved onto, in its order: the rebase onto a
    /// moved main branch. It takes no commit named.
    #[arg(long, value_name = "REV")]
    pub onto: Option<String>,
    /// The revision the branch was cut from: the range is `merge-base(<base>, HEAD)..HEAD`. It
    /// overrides the manifest's `[project] base`, and is needed where no manifest declares one.
    #[arg(long, value_name = "REV")]
    pub base: Option<String>,
    /// Write: replay, verify, keep the old head in a backup ref, move the branch and bring the
    /// index and the working tree to the new tip; without it, the plan alone.
    #[arg(long)]
    pub apply: bool,
}

/// The arguments of `history squash-scattered`: commits named, or `--fixups`, which takes none of
/// the options of a gather. The group `selection` takes one of its two arguments.
#[derive(Args)]
#[command(group(clap::ArgGroup::new("selection").required(true).args(["commits", "fixups"])))]
pub struct HistorySquashScatteredArgs {
    /// The commits of the branch to gather into one, two or more.
    #[arg(value_name = "COMMIT")]
    pub commits: Vec<String>,
    /// Fold each `fixup!`, `amend!` and `squash!` commit of the branch into its target, as git's
    /// autosquash does.
    #[arg(long, conflicts_with_all = ["anchor", "message_file", "keep_anchor_message"])]
    pub fixups: bool,
    /// Where the gathered commit sits: `oldest` or `newest` of the named commits, or one of them
    /// named as a revision.
    #[arg(long, value_name = "ANCHOR", default_value = "oldest")]
    pub anchor: String,
    /// The file the gathered commit's message is read from, byte for byte, in place of the named
    /// messages joined oldest first.
    #[arg(
        long = "message-file",
        value_name = "FILE",
        conflicts_with = "keep_anchor_message"
    )]
    pub message_file: Option<PathBuf>,
    /// Keep the anchor's message, in place of the named messages joined oldest first.
    #[arg(long = "keep-anchor-message")]
    pub keep_anchor_message: bool,
    /// The revision the branch was cut from: the range is `merge-base(<base>, HEAD)..HEAD`. It
    /// overrides the manifest's `[project] base`, and is needed where no manifest declares one.
    #[arg(long, value_name = "REV")]
    pub base: Option<String>,
    /// Write: replay, verify, keep the old head in a backup ref, move the branch and bring the
    /// index and the working tree to the new tip; without it, the plan alone.
    #[arg(long)]
    pub apply: bool,
}

/// The arguments of `history split-by-path`.
#[derive(Args)]
pub struct HistorySplitByPathArgs {
    /// The commits to split. Without any, every commit of the branch.
    #[arg(value_name = "COMMIT")]
    pub commits: Vec<String>,
    /// A group and a path pattern of Git for its files, such as `records=*.md`, which matches at any
    /// depth. Patterns start at the top of the repository. Repeat it for another group, or with the
    /// same name for another pattern, such as `records=:(exclude)src`
    #[arg(long = "group", value_name = "NAME=PATTERN", required = true)]
    pub groups: Vec<String>,
    /// The revision the branch was cut from: the range is `merge-base(<base>, HEAD)..HEAD`. It
    /// overrides the manifest's `[project] base`, and is needed where no manifest declares one.
    #[arg(long, value_name = "REV")]
    pub base: Option<String>,
    /// Write: check the result, keep the old head in a backup ref and move the branch; without it,
    /// the plan alone.
    #[arg(long)]
    pub apply: bool,
}

/// The arguments of `history prune-dead-paths`.
#[derive(Args)]
pub struct HistoryPruneDeadPathsArgs {
    /// Remove only what these match: files, directories or path patterns of Git, from the top of the
    /// repository. The exact path of a file removes it even if it would be kept.
    #[arg(value_name = "PATH")]
    pub paths: Vec<String>,
    /// The revision the branch was cut from: the range is `merge-base(<base>, HEAD)..HEAD`. It
    /// overrides the manifest's `[project] base`, and is needed where no manifest declares one.
    #[arg(long, value_name = "REV")]
    pub base: Option<String>,
    /// Write: check the result, keep the old head in a backup ref and move the branch; without it,
    /// the plan alone.
    #[arg(long)]
    pub apply: bool,
}

/// The groups that `--group` gives, in the order of their first mention.
fn groups(values: &[String]) -> Result<Vec<PathGroup>, String> {
    let mut groups: Vec<PathGroup> = Vec::new();
    for value in values {
        let (name, pattern) = value.split_once('=').ok_or_else(|| {
            format!("`--group {value}` has no `=`: write `--group <name>=<pattern>`")
        })?;
        match groups.iter_mut().find(|g| g.name == name) {
            Some(group) => group.patterns.push(pattern.to_string()),
            None => groups.push(PathGroup {
                name: name.to_string(),
                patterns: vec![pattern.to_string()],
            }),
        }
    }
    Ok(groups)
}

/// The anchor `--anchor` names: `oldest`, `newest`, or a revision of one of the named commits.
fn anchor(value: &str) -> Anchor {
    match value {
        "oldest" => Anchor::Oldest,
        "newest" => Anchor::Newest,
        revision => Anchor::Commit(revision.to_string()),
    }
}

impl HistoryVerb {
    /// The subcommand in the history crate's type.
    ///
    /// # Errors
    ///
    /// A commit of `--message-for` that is not UTF-8, several commits with `--message-file`, or a
    /// `--group` without its `=`. The declarations have refused every other combination that a subcommand does not take, and
    /// nothing here looks again.
    pub(super) fn typed(&self) -> Result<Command, String> {
        Ok(match self {
            HistoryVerb::ListLargePaths(a) => Command::ListLargePaths(ListLargePathsArgs {
                base: a.base.clone(),
                min_bytes: a.min_bytes,
            }),
            HistoryVerb::Reword(a) => {
                let mut messages: Vec<(String, NewMessage)> = Vec::new();
                for pair in a.message_for.chunks(2) {
                    if let [commit, file] = pair {
                        let commit = commit.to_str().ok_or_else(|| {
                            format!(
                                "`--message-for {}` names no commit: a revision is UTF-8",
                                commit.to_string_lossy()
                            )
                        })?;
                        messages.push((commit.to_string(), NewMessage::File(file.into())));
                    }
                }
                let from = match (&a.message_file, &a.filter) {
                    (Some(_), _) if a.commits.len() > 1 => {
                        return Err(format!(
                            "`--message-file` holds the message of one commit, and {} are named: \
                             give each its own file with `--message-for <commit> <file>`",
                            a.commits.len()
                        ));
                    }
                    (Some(file), _) => NewMessage::File(file.clone()),
                    (None, Some(command)) => NewMessage::Filter(command.clone()),
                    (None, None) => NewMessage::Replace(
                        a.replace
                            .chunks(2)
                            .map(|pair| (pair[0].clone(), pair[1].clone()))
                            .collect(),
                    ),
                };
                messages.extend(a.commits.iter().map(|c| (c.clone(), from.clone())));
                Command::Reword(RewordArgs {
                    messages,
                    base: a.base.clone(),
                    apply: a.apply,
                })
            }
            HistoryVerb::Backups(a) => Command::Backups(BackupsArgs {
                older_than_days: a.older_than,
                drop: a.drop.clone(),
                apply: a.apply,
            }),
            HistoryVerb::MoveCommits(a) => Command::MoveCommits(MoveCommitsArgs {
                commits: a.commits.clone(),
                destination: match (&a.onto, &a.after) {
                    (Some(onto), _) => Destination::Onto(onto.clone()),
                    (None, Some(after)) => Destination::After(after.clone()),
                    (None, None) => unreachable!("clap requires `--after` or `--onto`"),
                },
                base: a.base.clone(),
                apply: a.apply,
            }),
            HistoryVerb::SquashScattered(a) => Command::SquashScattered(SquashScatteredArgs {
                selection: if a.fixups {
                    Selection::Fixups
                } else {
                    Selection::Named {
                        commits: a.commits.clone(),
                        anchor: anchor(&a.anchor),
                        message: match (&a.message_file, a.keep_anchor_message) {
                            (Some(file), _) => GatherMessage::File(file.clone()),
                            (None, true) => GatherMessage::KeepAnchor,
                            (None, false) => GatherMessage::Joined,
                        },
                    }
                },
                base: a.base.clone(),
                apply: a.apply,
            }),
            HistoryVerb::SplitByPath(a) => Command::SplitByPath(SplitByPathArgs {
                groups: groups(&a.groups)?,
                commits: a.commits.clone(),
                base: a.base.clone(),
                apply: a.apply,
            }),
            HistoryVerb::PruneDeadPaths(a) => Command::PruneDeadPaths(PruneDeadPathsArgs {
                paths: a.paths.clone(),
                // The caller adds it, since only the manifest knows.
                keep: None,
                base: a.base.clone(),
                apply: a.apply,
            }),
        })
    }
}

/// What every project of ours keeps in its history on purpose, as patterns of Git. Contribute asks
/// for an archived discussion to be added and removed on one branch, a working document retires with
/// its work, and messages cite the issues that a branch closes.
const KEPT_BY_OUR_METHODS: [&str; 4] = [
    ".knowledge-architect/history/",
    "docs/work/",
    "open-issues/*",
    "*/open-issues/*",
];

/// What `prune-dead-paths` keeps in the project at `root`, whose manifest declares `declared`.
pub(super) fn kept_paths(root: &Path, declared: &[String]) -> KeptPaths {
    let ours = KEPT_BY_OUR_METHODS.iter().map(ToString::to_string);
    KeptPaths {
        dir: root.to_path_buf(),
        patterns: ours.chain(declared.iter().cloned()).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An option that this conversion forgets would be accepted and ignored.
    #[test]
    fn list_large_paths_converts_its_fields() {
        let verb = HistoryVerb::ListLargePaths(HistoryListLargePathsArgs {
            min_bytes: 7,
            base: Some("origin/main".to_string()),
        });
        assert_eq!(
            verb.typed().expect("a command"),
            Command::ListLargePaths(ListLargePathsArgs {
                base: Some("origin/main".to_string()),
                min_bytes: 7,
            })
        );
    }

    #[test]
    fn reword_and_backups_convert_their_fields() {
        let verb = HistoryVerb::Reword(HistoryRewordArgs {
            message_for: ["a", "f", "b", "g"].map(OsString::from).to_vec(),
            commits: Vec::new(),
            message_file: None,
            replace: Vec::new(),
            filter: None,
            base: Some("main".to_string()),
            apply: true,
        });
        assert_eq!(
            verb.typed().expect("a command"),
            Command::Reword(RewordArgs {
                messages: vec![
                    ("a".to_string(), NewMessage::File("f".into())),
                    ("b".to_string(), NewMessage::File("g".into()))
                ],
                base: Some("main".to_string()),
                apply: true,
            })
        );
        let named =
            |commits: &[&str], file: Option<&str>, replace: &[&str], filter: Option<&str>| {
                HistoryVerb::Reword(HistoryRewordArgs {
                    message_for: Vec::new(),
                    commits: commits.iter().map(ToString::to_string).collect(),
                    message_file: file.map(PathBuf::from),
                    replace: replace.iter().map(ToString::to_string).collect(),
                    filter: filter.map(ToString::to_string),
                    base: None,
                    apply: false,
                })
                .typed()
            };
        let reword = |commits: &[&str], from: &NewMessage| {
            Ok(Command::Reword(RewordArgs {
                messages: commits
                    .iter()
                    .map(|c| (c.to_string(), from.clone()))
                    .collect(),
                base: None,
                apply: false,
            }))
        };
        assert_eq!(
            named(&["a"], Some("f"), &[], None),
            reword(&["a"], &NewMessage::File("f".into()))
        );
        assert!(named(&["a", "b"], Some("f"), &[], None).is_err());
        let pair = |a: &str, b: &str| (a.to_string(), b.to_string());
        assert_eq!(
            named(&["a", "b"], None, &["o", "n", "p", "q"], None),
            reword(
                &["a", "b"],
                &NewMessage::Replace(vec![pair("o", "n"), pair("p", "q")])
            )
        );
        assert_eq!(
            named(&["a", "b"], None, &[], Some("cat")),
            reword(&["a", "b"], &NewMessage::Filter("cat".to_string()))
        );
        let verb = HistoryVerb::Backups(HistoryBackupsArgs {
            older_than: Some(30),
            drop: vec!["r".to_string()],
            apply: true,
        });
        assert_eq!(
            verb.typed().expect("a command"),
            Command::Backups(BackupsArgs {
                older_than_days: Some(30),
                drop: vec!["r".to_string()],
                apply: true,
            })
        );
    }

    /// A pattern can hold a `=` itself.
    #[test]
    fn split_by_path_and_prune_dead_paths_convert_their_fields() {
        let split = |groups: &[&str]| {
            HistoryVerb::SplitByPath(HistorySplitByPathArgs {
                commits: vec!["a".to_string()],
                groups: groups.iter().map(ToString::to_string).collect(),
                base: Some("main".to_string()),
                apply: true,
            })
            .typed()
        };
        let group = |name: &str, patterns: &[&str]| PathGroup {
            name: name.to_string(),
            patterns: patterns.iter().map(ToString::to_string).collect(),
        };
        assert_eq!(
            split(&["r=*.md", "t=a=b", "r=:(exclude)src"]),
            Ok(Command::SplitByPath(SplitByPathArgs {
                groups: vec![group("r", &["*.md", ":(exclude)src"]), group("t", &["a=b"])],
                commits: vec!["a".to_string()],
                base: Some("main".to_string()),
                apply: true,
            }))
        );
        assert!(split(&["*.md"]).is_err());
        let prune = HistoryVerb::PruneDeadPaths(HistoryPruneDeadPathsArgs {
            paths: vec!["p".to_string()],
            base: Some("main".to_string()),
            apply: true,
        });
        assert_eq!(
            prune.typed(),
            Ok(Command::PruneDeadPaths(PruneDeadPathsArgs {
                paths: vec!["p".to_string()],
                keep: None,
                base: Some("main".to_string()),
                apply: true,
            }))
        );
    }

    #[test]
    fn move_commits_and_squash_scattered_convert_their_fields() {
        let moved = |after: Option<&str>, onto: Option<&str>, commits: &[&str]| {
            HistoryVerb::MoveCommits(HistoryMoveCommitsArgs {
                commits: commits.iter().map(|c| c.to_string()).collect(),
                after: after.map(str::to_string),
                onto: onto.map(str::to_string),
                base: Some("main".to_string()),
                apply: true,
            })
            .typed()
            .expect("a command")
        };
        assert_eq!(
            moved(Some("d"), None, &["a", "b"]),
            Command::MoveCommits(MoveCommitsArgs {
                commits: vec!["a".to_string(), "b".to_string()],
                destination: Destination::After("d".to_string()),
                base: Some("main".to_string()),
                apply: true,
            })
        );
        assert_eq!(
            moved(None, Some("origin/main"), &[]),
            Command::MoveCommits(MoveCommitsArgs {
                commits: Vec::new(),
                destination: Destination::Onto("origin/main".to_string()),
                base: Some("main".to_string()),
                apply: true,
            })
        );
        let gathered = |fixups: bool, anchor: &str, file: Option<&str>, keep: bool| {
            let Command::SquashScattered(args) =
                HistoryVerb::SquashScattered(HistorySquashScatteredArgs {
                    commits: if fixups {
                        Vec::new()
                    } else {
                        vec!["a".to_string(), "b".to_string()]
                    },
                    fixups,
                    anchor: anchor.to_string(),
                    message_file: file.map(PathBuf::from),
                    keep_anchor_message: keep,
                    base: None,
                    apply: false,
                })
                .typed()
                .expect("a command")
            else {
                panic!("not squash-scattered");
            };
            args.selection
        };
        assert_eq!(gathered(true, "oldest", None, false), Selection::Fixups);
        let named = |anchor, message| Selection::Named {
            commits: vec!["a".to_string(), "b".to_string()],
            anchor,
            message,
        };
        assert_eq!(
            gathered(false, "oldest", None, false),
            named(Anchor::Oldest, GatherMessage::Joined)
        );
        assert_eq!(
            gathered(false, "newest", None, true),
            named(Anchor::Newest, GatherMessage::KeepAnchor)
        );
        assert_eq!(
            gathered(false, "b", Some("m.txt"), false),
            named(
                Anchor::Commit("b".to_string()),
                GatherMessage::File(PathBuf::from("m.txt"))
            )
        );
    }

    /// Converting the name of the message file to UTF-8 on the way would read another file. A name
    /// on Windows is not made of bytes, per `design@knowledge-architect@platform-skips`.
    #[cfg(unix)]
    #[test]
    fn a_message_file_whose_name_is_not_utf8_is_carried_as_it_is() {
        use std::os::unix::ffi::OsStringExt;
        let file = OsString::from_vec(b"msg-\xff".to_vec());
        let verb = |commit: OsString| {
            HistoryVerb::Reword(HistoryRewordArgs {
                message_for: vec![commit, file.clone()],
                commits: Vec::new(),
                replace: Vec::new(),
                filter: None,
                message_file: None,
                base: None,
                apply: false,
            })
        };
        assert_eq!(
            verb(OsString::from("a")).typed(),
            Ok(Command::Reword(RewordArgs {
                messages: vec![("a".to_string(), NewMessage::File(file.clone().into()))],
                base: None,
                apply: false,
            }))
        );
        assert!(verb(OsString::from_vec(b"\xff".to_vec())).typed().is_err());
    }
}
