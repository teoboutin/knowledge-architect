//! The arguments of `history`, per `design@cli@arguments-parse-through-clap`. Its logic is
//! `knowledge_architect_history`: one typed command per subcommand, behind one entry.

use clap::{Args, Subcommand};

use std::ffi::OsString;
use std::path::PathBuf;

use knowledge_architect_history::{
    parse_days, parse_size, Anchor, BackupsArgs, Command, Destination, GatherMessage,
    ListLargePathsArgs, MoveCommitsArgs, RewordArgs, Selection, SquashScatteredArgs,
    DEFAULT_MIN_BYTES,
};

/// The arguments of `history`.
#[derive(Args)]
pub struct HistoryArgs {
    /// Which of the subcommands to run, with its own arguments.
    #[command(subcommand)]
    pub verb: HistoryVerb,
}

// Each command line is adapted from the triocfd tool's `history` subcommand, never copied:
// `design@history@reword-takes-each-message-from-a-file` argues the departures of `reword`, and
// the comment at `ListLargePathsArgs` of the history crate those of `list-large-paths`.
/// The subcommands of `history`.
#[derive(Subcommand)]
pub enum HistoryVerb {
    /// The blobs the branch adds at or above a size, each with every path it is added under, the
    /// commits that add it there, and whether HEAD holds a file at that path; writes nothing.
    ListLargePaths(HistoryListLargePathsArgs),
    /// Replace the message of named commits of the branch, each read byte for byte from a file,
    /// every tree kept, uncommitted changes admitted and untouched; the plan alone without
    /// `--apply`.
    Reword(HistoryRewordArgs),
    /// List every backup ref a rewrite left, each marked where it holds a commit no other ref
    /// holds, and drop, with `--apply`, only those whose commits another ref holds.
    Backups(HistoryBackupsArgs),
    /// Move named commits of the branch right after a destination, or, with `--onto`, every
    /// commit of the branch onto a new base; trees are merged, a conflict confined to the
    /// generated files a commit's regeneration writes resolved by writing them again; the plan
    /// alone without `--apply`.
    MoveCommits(HistoryMoveCommitsArgs),
    /// Gather named commits of the branch into one at an anchor, or, with `--fixups`, fold each
    /// `fixup!`, `amend!` and `squash!` commit into its target; the plan alone without `--apply`.
    SquashScattered(HistorySquashScatteredArgs),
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

/// The arguments of `history reword`: either `--message-for <commit> <file>`, repeated, or one
/// `<commit>` with `--message-file <file>`. The group `messages` takes one of its two arguments,
/// so the two forms refuse each other, and `<commit>` and `--message-file` require each other.
#[derive(Args)]
#[command(group(clap::ArgGroup::new("messages").required(true).args(["message_for", "message_file"])))]
pub struct HistoryRewordArgs {
    /// A commit of the branch and the file its new message is read from, byte for byte; repeat it
    /// for each commit. Held flat, each commit followed by its file, as clap gives two values per
    /// occurrence, each read as the operating system gives it, so a file whose name is not UTF-8
    /// is taken here as `--message-file` takes it; a commit that is not UTF-8 is refused by
    /// the conversion to the history crate's command, as clap refuses such a `<COMMIT>`.
    #[arg(
        long = "message-for",
        num_args = 2,
        value_names = ["COMMIT", "FILE"],
        action = clap::ArgAction::Append
    )]
    pub message_for: Vec<OsString>,
    /// The one commit whose message `--message-file` replaces.
    #[arg(value_name = "COMMIT", requires = "message_file")]
    pub commit: Option<String>,
    /// The file the new message of `<COMMIT>` is read from, byte for byte.
    #[arg(long = "message-file", value_name = "FILE", requires = "commit")]
    pub message_file: Option<PathBuf>,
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
    /// Select the backup refs older than this many days, as `30d`, whose commits another ref holds.
    #[arg(long = "older-than", value_name = "AGE", value_parser = parse_days)]
    pub older_than: Option<u64>,
    /// Select a backup ref by its full name, whose commits another ref holds; one naming a backup
    /// ref that holds a commit no other ref holds refuses the run. Repeat it for each ref.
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

/// The anchor `--anchor` names: `oldest`, `newest`, or a revision of one of the named commits.
fn anchor(value: &str) -> Anchor {
    match value {
        "oldest" => Anchor::Oldest,
        "newest" => Anchor::Newest,
        revision => Anchor::Commit(revision.to_string()),
    }
}

impl HistoryVerb {
    /// The subcommand as the history crate's type holds it.
    ///
    /// # Errors
    ///
    /// A commit of `--message-for` that is not UTF-8, and a value built by hand holding a
    /// combination the declarations refuse: `move-commits` with both `after` and `onto` or
    /// neither, `squash-scattered` with `fixups` beside commits named or an option of a gather, or
    /// with both `message_file` and `keep_anchor_message`, per
    /// `design@knowledge-architect@a-refused-argument-combination-is-a-domain-type`. The caller
    /// prints it before it exits 2, nothing written.
    pub(super) fn typed(&self) -> Result<Command, String> {
        Ok(match self {
            HistoryVerb::ListLargePaths(a) => Command::ListLargePaths(ListLargePathsArgs {
                base: a.base.clone(),
                min_bytes: a.min_bytes,
            }),
            HistoryVerb::Reword(a) => {
                let mut messages: Vec<(String, PathBuf)> = Vec::new();
                for pair in a.message_for.chunks(2) {
                    if let [commit, file] = pair {
                        let commit = commit.to_str().ok_or_else(|| {
                            format!(
                                "`--message-for {}` names no commit: a revision is UTF-8",
                                commit.to_string_lossy()
                            )
                        })?;
                        messages.push((commit.to_string(), PathBuf::from(file)));
                    }
                }
                if let (Some(commit), Some(file)) = (&a.commit, &a.message_file) {
                    messages.push((commit.clone(), file.clone()));
                }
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
                destination: match (&a.after, &a.onto) {
                    (Some(_), Some(_)) => {
                        return Err("`move-commits` takes `--after` or `--onto`, which exclude \
                             each other; nothing was written"
                            .to_string())
                    }
                    (None, Some(onto)) => Destination::Onto(onto.clone()),
                    (Some(after), None) => Destination::After(after.clone()),
                    (None, None) => {
                        return Err("`move-commits` takes `--after <REV>` or `--onto <REV>`; \
                             nothing was written"
                            .to_string())
                    }
                },
                base: a.base.clone(),
                apply: a.apply,
            }),
            HistoryVerb::SquashScattered(a)
                if a.fixups
                    && (!a.commits.is_empty()
                        || a.anchor != "oldest"
                        || a.message_file.is_some()
                        || a.keep_anchor_message) =>
            {
                return Err(
                    "`squash-scattered --fixups` takes no commit named, no `--anchor`, \
                     no `--message-file` and no `--keep-anchor-message`; nothing was written"
                        .to_string(),
                )
            }
            HistoryVerb::SquashScattered(a)
                if a.message_file.is_some() && a.keep_anchor_message =>
            {
                return Err(
                    "`--message-file` and `--keep-anchor-message` exclude each other; \
                     nothing was written"
                        .to_string(),
                )
            }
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
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The claim: the conversion carries every field. Mutations checked, in `typed`:
    /// `base: a.base.clone(),` made `base: None,`; `min_bytes: a.min_bytes,` made
    /// `min_bytes: DEFAULT_MIN_BYTES,`; each caught.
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

    /// The claim: the conversion of `reword` carries each pair of `--message-for` in order, or
    /// the commit with `--message-file`, the base and `--apply`; that of `backups` carries every
    /// field. Mutations checked, in `typed`: `messages.push((commit.to_string(),
    /// PathBuf::from(file)));` made `messages.push((file.to_string_lossy().into_owned(),
    /// PathBuf::from(commit)));`; `apply: a.apply,` made `apply: false,` in the arm of `reword`;
    /// each caught.
    #[test]
    fn reword_and_backups_convert_their_fields() {
        let verb = HistoryVerb::Reword(HistoryRewordArgs {
            message_for: ["a", "f", "b", "g"].map(OsString::from).to_vec(),
            commit: None,
            message_file: None,
            base: Some("main".to_string()),
            apply: true,
        });
        assert_eq!(
            verb.typed().expect("a command"),
            Command::Reword(RewordArgs {
                messages: vec![
                    ("a".to_string(), PathBuf::from("f")),
                    ("b".to_string(), PathBuf::from("g"))
                ],
                base: Some("main".to_string()),
                apply: true,
            })
        );
        let verb = HistoryVerb::Reword(HistoryRewordArgs {
            message_for: Vec::new(),
            commit: Some("a".to_string()),
            message_file: Some(PathBuf::from("f")),
            base: None,
            apply: false,
        });
        assert_eq!(
            verb.typed().expect("a command"),
            Command::Reword(RewordArgs {
                messages: vec![("a".to_string(), PathBuf::from("f"))],
                base: None,
                apply: false,
            })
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

    /// The claim: the conversion of `move-commits` carries the commits, `--after` or `--onto`,
    /// the base and `--apply`; that of `squash-scattered` carries `--fixups`, or the commits, the
    /// anchor read as `oldest`, `newest` or a revision, and the message, a file over the anchor's,
    /// the named messages joined by default. Mutations checked, in `typed`:
    /// `(_, Some(onto)) => Destination::Onto(onto.clone()),` made
    /// `(_, Some(onto)) => Destination::After(onto.clone()),`; `(None, true) =>
    /// GatherMessage::KeepAnchor,` made `(None, true) => GatherMessage::Joined,`; in `anchor`,
    /// `"newest" => Anchor::Newest,` removed; each caught.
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

    /// The claim (met at the adversarial review of `reword`): a file of `--message-for` whose name
    /// is not UTF-8 is carried as it is, as `--message-file` carries it, and a commit of
    /// `--message-for` that is not UTF-8 is refused, as clap refuses such a `<COMMIT>`. Mutation
    /// checked, in `typed`: `messages.push((commit.to_string(), PathBuf::from(file)));` made
    /// `messages.push((commit.to_string(), PathBuf::from(file.to_string_lossy().into_owned())));`,
    /// which reads another file; caught.
    #[cfg(unix)]
    #[test]
    fn a_message_file_whose_name_is_not_utf8_is_carried_as_it_is() {
        use std::os::unix::ffi::OsStringExt;
        let file = OsString::from_vec(b"msg-\xff".to_vec());
        let verb = |commit: OsString| {
            HistoryVerb::Reword(HistoryRewordArgs {
                message_for: vec![commit, file.clone()],
                commit: None,
                message_file: None,
                base: None,
                apply: false,
            })
        };
        assert_eq!(
            verb(OsString::from("a")).typed(),
            Ok(Command::Reword(RewordArgs {
                messages: vec![("a".to_string(), PathBuf::from(file.clone()))],
                base: None,
                apply: false,
            }))
        );
        assert!(verb(OsString::from_vec(b"\xff".to_vec())).typed().is_err());
    }
}
