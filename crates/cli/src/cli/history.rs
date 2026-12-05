//! The arguments of `history`, per `design@cli@arguments-parse-through-clap`. Its logic is
//! `knowledge_architect_history`: one typed command per subcommand, behind one entry.

use clap::{Args, Subcommand};

use knowledge_architect_history::{parse_size, Command, ListLargePathsArgs, DEFAULT_MIN_BYTES};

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
    /// The blobs the branch adds at or above a size, each with every path it is added under, the
    /// commits that add it there, and whether HEAD holds a file at that path; writes nothing.
    ListLargePaths(HistoryListLargePathsArgs),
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

impl HistoryVerb {
    /// The subcommand as the history crate's type holds it.
    pub(super) fn typed(&self) -> Command {
        match self {
            HistoryVerb::ListLargePaths(a) => Command::ListLargePaths(ListLargePathsArgs {
                base: a.base.clone(),
                min_bytes: a.min_bytes,
            }),
        }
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
            verb.typed(),
            Command::ListLargePaths(ListLargePathsArgs {
                base: Some("origin/main".to_string()),
                min_bytes: 7,
            })
        );
    }
}
