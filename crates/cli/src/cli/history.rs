//! The arguments of `history`, per `design@cli@arguments-parse-through-clap`. Its logic is
//! `knowledge_architect_history`: one typed command per subcommand, behind one entry.

use clap::{Args, Subcommand};

use std::ffi::OsString;
use std::path::PathBuf;

use knowledge_architect_history::{
    parse_days, parse_size, BackupsArgs, Command, ListLargePathsArgs, RewordArgs, DEFAULT_MIN_BYTES,
};

/// The arguments of `history`.
#[derive(Args)]
pub struct HistoryArgs {
    /// Which of the subcommands to run, with its own arguments.
    #[command(subcommand)]
    pub verb: HistoryVerb,
}

// Each command line is adapted from the triocfd tool's `history` subcommand, never copied:
// `design@history@reword-takes-each-message-from-a-file` and
// `design@history@list-large-paths-takes-a-size-alone` argue their departures.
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
}

/// The arguments of `history list-large-paths`.
#[derive(Args)]
pub struct HistoryListLargePathsArgs {
    /// The size a blob is reported at or above: bytes, or a number with a K, M or G suffix for
    /// KiB, MiB or GiB.
    #[arg(long = "min-bytes", value_name = "SIZE", value_parser = parse_size, default_value_t = DEFAULT_MIN_BYTES)]
    pub min_bytes: u64,
    /// The revision the branch was cut from: the range is `merge-base(<base>, HEAD)..HEAD`. It
    /// overrides the manifest's `[history] base`, and is needed where no manifest declares one.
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
    /// overrides the manifest's `[history] base`, and is needed where no manifest declares one.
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

impl HistoryVerb {
    /// The subcommand as the history crate's type holds it.
    ///
    /// # Errors
    ///
    /// A commit of `--message-for` that is not UTF-8, which the caller prints before it exits 2,
    /// nothing written.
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
