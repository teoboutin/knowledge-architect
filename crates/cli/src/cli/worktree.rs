//! The arguments of `worktree`, per `design@cli@arguments-parse-through-clap`. Its logic is
//! `knowledge_architect_worktree_pool`: one typed function per verb.

use std::path::Path;
use std::process::ExitCode;

use clap::{Args, Subcommand};

use knowledge_architect_worktree_pool::{
    self as pool, parse_agent, parse_take_id, FeatureArgs, ListArgs, PruneArgs, ReleaseArgs,
    TakeArgs,
};

/// The arguments of `worktree`.
#[derive(Args)]
pub struct WorktreeArgs {
    /// Which of the verbs to run, with its own arguments.
    #[command(subcommand)]
    pub verb: WorktreeVerb,
}

/// The verbs of `worktree`.
#[derive(Subcommand)]
pub enum WorktreeVerb {
    /// Lend a slot to each agent, at one commit. What a reused slot held is discarded.
    ///
    /// It prints the take id, then for each agent the slot, its path, its target directory and
    /// its scratch directory. The edits, staging, detached commits, mutation records and untracked
    /// or ignored files of a reused slot are discarded, and only its target directory stays, as a
    /// build cache. Keep findings in the scratch directory and work that has to last on a branch.
    Take(WorktreeTakeArgs),
    /// Give back the slots of a take, or some of them, with everything in them.
    ///
    /// The next take or prune discards them unrecoverably. The scratch directories stay. Release
    /// only once the agent in the slot has ended. On Linux a warning
    /// names your programs whose working directory is in the slot, and the slot is released all the
    /// same, so stop them promptly. It cannot see an agent, or a program that uses the slot from elsewhere.
    Release(WorktreeReleaseArgs),
    /// List the slots, who holds them and their size, and the scratch directories with their age.
    List(WorktreeListArgs),
    /// Delete the free slots and the scratch directories unused for a number of days.
    ///
    /// A slot goes with whatever a released lease left in it. Look at `list` first, or add
    /// `--dry-run`. A scratch directory can hold the only copy of a report, so ask the owner before
    /// deleting one that another session made, or keep them all with `--slots-only`.
    ///
    /// On Linux a slot where one of your programs still works is left and the program named.
    Prune(WorktreePruneArgs),
    /// Make a worktree on a new branch, for work that has to last.
    ///
    /// It lies under .knowledge-architect/worktrees/features/ and is no slot of the pool. The first
    /// line printed is its absolute path alone, and the second gives the branch and its commit. If
    /// the worktree cannot be made, the command removes what it had created, says what it could not
    /// remove, and exits 2.
    ///
    /// It refuses a branch or a path that exists. Branches that differ only by `/` and `+` share a
    /// path. `target/` has to be ignored, both here and at the commit the branch starts from.
    Feature(WorktreeFeatureArgs),
}

/// The arguments of `worktree take`.
#[derive(Args)]
pub struct WorktreeTakeArgs {
    /// An agent to lease a slot to, repeatable, at least one: a name of ASCII letters, digits,
    /// `-` and `_`.
    #[arg(long = "agent", value_name = "NAME", required = true, value_parser = parse_agent)]
    pub agents: Vec<String>,
    /// The commit every slot is detached at; HEAD of the worktree the command runs in by default.
    #[arg(long, value_name = "COMMIT")]
    pub at: Option<String>,
    /// One JSON object on stdout rather than lines; warnings stay on stderr.
    #[arg(long)]
    pub json: bool,
}

/// The arguments of `worktree release`: a take id with the slots of it, or `--force` with slots,
/// never both and never neither.
#[derive(Args)]
pub struct WorktreeReleaseArgs {
    /// The take id `take` printed: every lease it holds is ended, or those of the SLOTs named.
    #[arg(
        value_name = "TAKE",
        required_unless_present = "force",
        conflicts_with = "force",
        value_parser = parse_take_id
    )]
    pub take: Option<String>,
    /// A slot number of that take, as `take` printed it; a slot leased by another take is refused.
    #[arg(value_name = "SLOT")]
    pub slots: Vec<u32>,
    /// End the leases of these slots, whatever take holds them. The holder may still run, and the
    /// next take discards the slot's contents under it, which cannot be undone: the owner decides
    /// it.
    #[arg(long, value_name = "SLOT", num_args = 1..)]
    pub force: Vec<u32>,
}

/// The arguments of `worktree list`.
#[derive(Args)]
pub struct WorktreeListArgs {
    /// One JSON object, with a `slots` array and a `takes` array.
    #[arg(long)]
    pub json: bool,
}

/// The arguments of `worktree prune`.
#[derive(Args)]
pub struct WorktreePruneArgs {
    /// The days a free slot or a take directory has gone unused before it is removed; no default.
    #[arg(long = "unused-for", value_name = "DAYS")]
    pub unused_for: u64,
    /// Remove slots alone, and leave every scratch directory.
    #[arg(long)]
    pub slots_only: bool,
    /// Print what would be removed, with its size, and remove nothing.
    #[arg(long)]
    pub dry_run: bool,
}

/// The arguments of `worktree feature`.
#[derive(Args)]
pub struct WorktreeFeatureArgs {
    /// The new branch, a name `git check-ref-format --branch` accepts; its directory under
    /// `features/` writes each `/` as `+`.
    #[arg(value_name = "BRANCH")]
    pub branch: String,
    /// The commit the branch starts at; HEAD of the worktree the command runs in by default.
    #[arg(long, value_name = "COMMIT")]
    pub at: Option<String>,
}

/// One verb as the pool's typed functions take it.
#[derive(Debug)]
pub(super) enum Typed {
    Take(TakeArgs),
    Release(ReleaseArgs),
    List(ListArgs),
    Prune(PruneArgs),
    Feature(FeatureArgs),
}

impl WorktreeVerb {
    /// The verb as the pool's types hold it. The declarations refuse an agent outside the pool's
    /// words, and a `release` with both a take and `--force` or with neither.
    pub(super) fn typed(&self) -> Typed {
        match self {
            WorktreeVerb::Take(a) => Typed::Take(TakeArgs {
                agents: a.agents.clone(),
                at: a.at.clone(),
                json: a.json,
            }),
            WorktreeVerb::Release(a) => Typed::Release(match &a.take {
                Some(take) => ReleaseArgs::Take {
                    take: take.clone(),
                    slots: a.slots.clone(),
                },
                None => ReleaseArgs::Force {
                    slots: a.force.clone(),
                },
            }),
            WorktreeVerb::List(a) => Typed::List(ListArgs { json: a.json }),
            WorktreeVerb::Prune(a) => Typed::Prune(PruneArgs {
                unused_for_days: a.unused_for,
                slots_only: a.slots_only,
                dry_run: a.dry_run,
            }),
            WorktreeVerb::Feature(a) => Typed::Feature(FeatureArgs {
                branch: a.branch.clone(),
                at: a.at.clone(),
            }),
        }
    }
}

/// Run one verb over the pool of the clone that holds `root`.
pub(super) fn run(root: &Path, typed: &Typed) -> Result<ExitCode, String> {
    match typed {
        Typed::Take(args) => pool::take(root, args),
        Typed::Release(args) => pool::release(root, args),
        Typed::List(args) => pool::list(root, args),
        Typed::Prune(args) => pool::prune(root, args),
        Typed::Feature(args) => pool::feature(root, args),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The claim: each field of `worktree take` reaches the typed function, the agents in order.
    #[test]
    fn take_converts_every_field() {
        let verb = WorktreeVerb::Take(WorktreeTakeArgs {
            agents: vec!["a".to_string(), "b".to_string()],
            at: Some("HEAD~1".to_string()),
            json: true,
        });
        let Typed::Take(t) = verb.typed() else {
            panic!("not a take")
        };
        assert_eq!(t.agents, ["a", "b"]);
        assert_eq!(t.at.as_deref(), Some("HEAD~1"));
        assert!(t.json);
    }

    /// The claim: `release` converts a take id with its slots, and `--force` with its slots, to
    /// the two shapes of the pool's type.
    #[test]
    fn release_converts_its_two_shapes() {
        let release = |take: Option<&str>, slots: &[u32], force: &[u32]| {
            WorktreeVerb::Release(WorktreeReleaseArgs {
                take: take.map(str::to_string),
                slots: slots.to_vec(),
                force: force.to_vec(),
            })
            .typed()
        };
        let Typed::Release(r) = release(Some("t"), &[2], &[]) else {
            panic!("not a release")
        };
        assert_eq!(
            r,
            ReleaseArgs::Take {
                take: "t".to_string(),
                slots: vec![2]
            }
        );
        let Typed::Release(r) = release(None, &[], &[3, 4]) else {
            panic!("not a release")
        };
        assert_eq!(r, ReleaseArgs::Force { slots: vec![3, 4] });
    }

    /// The claim: `list` and `prune` reach the typed functions with their values.
    #[test]
    fn list_and_prune_convert_their_fields() {
        let Typed::List(l) = WorktreeVerb::List(WorktreeListArgs { json: true }).typed() else {
            panic!("not a list")
        };
        assert!(l.json);
        for (slots_only, dry_run) in [(true, false), (false, true)] {
            let verb = WorktreeVerb::Prune(WorktreePruneArgs {
                unused_for: 14,
                slots_only,
                dry_run,
            });
            let Typed::Prune(p) = verb.typed() else {
                panic!("not a prune")
            };
            assert_eq!(p.unused_for_days, 14);
            assert_eq!((p.slots_only, p.dry_run), (slots_only, dry_run));
        }
    }

    /// The claim: each field of `worktree feature` reaches the typed function. Mutation checked,
    /// in `typed`: `at: a.at.clone(),` of the `Feature` arm made `at: None,`; caught.
    #[test]
    fn feature_converts_every_field() {
        let verb = WorktreeVerb::Feature(WorktreeFeatureArgs {
            branch: "feat/x".to_string(),
            at: Some("HEAD~1".to_string()),
        });
        let Typed::Feature(f) = verb.typed() else {
            panic!("not a feature")
        };
        assert_eq!(
            f,
            FeatureArgs {
                branch: "feat/x".to_string(),
                at: Some("HEAD~1".to_string())
            }
        );
    }
}
