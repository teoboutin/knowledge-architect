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
    /// Lease one slot per agent, at one commit, and print the take id, then each agent's slot, its
    /// path, its target directory, its scratch directory and its build job count. A free slot is
    /// reset first: its edits, staging, detached commits, mutation records and untracked or
    /// ignored files are discarded, its target directory alone kept as a build cache. A slot
    /// holds no durable work: keep findings in the take's scratch and project work on a branch.
    Take(WorktreeTakeArgs),
    /// End the leases of one take, or of named slots of it. Release relinquishes each slot's
    /// whole contents to the next take or prune, which discards them unrecoverably; the scratch
    /// directories stay. Release only once every command started in the slot has stopped.
    Release(WorktreeReleaseArgs),
    /// Each slot, its lease, its last take, kind and use, and the size of its target directory;
    /// each take directory and its age.
    List(WorktreeListArgs),
    /// Remove the free slots and the take directories unused for a number of days, a slot with
    /// whatever a released lease left in it. A take directory can hold a report's only copy: the
    /// owner decides it.
    Prune(WorktreePruneArgs),
    /// Make a feature worktree for a session's branch: a linked worktree under
    /// .knowledge-architect/worktrees/features/, on a new branch, no slot of the pool. Print its absolute path
    /// alone on the first line, then the branch and its commit. Exit 2 where it cannot make the
    /// worktree, having removed whatever it made, the error naming anything a removal left: a name
    /// git refuses as a branch's, or the branch `@`; `GIT_INDEX_FILE` set; `target/` not ignored, in
    /// the worktree it runs in or in the new one; an `--at` naming no commit; the branch or the path
    /// existing, two branches differing only by `/` and `+` sharing one path; git refusing or
    /// failing; or its output not written.
    Feature(WorktreeFeatureArgs),
}

/// The arguments of `worktree take`.
#[derive(Args)]
pub struct WorktreeTakeArgs {
    /// An agent to lease a slot to, repeatable, at least one: its name, then `=` and a kind where
    /// it prefers a free slot whose last take had that kind. A name and a kind are each one or more
    /// ASCII letters, digits, `-` and `_`.
    #[arg(long = "agent", value_name = "NAME[=KIND]", required = true, value_parser = agent)]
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

/// An agent of `take`, checked by the pool's rule while parsing, per
/// `design@knowledge-architect@a-value-alone-is-checked-while-parsing`.
fn agent(value: &str) -> Result<String, String> {
    parse_agent(value).map(|_| value.to_string())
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
    /// The verb as the pool's types hold it, or the refusal of a value clap would have refused
    /// while parsing: an agent outside the pool's words, or a `release` with both a take and
    /// `--force`, or with neither.
    pub(super) fn typed(&self) -> Result<Typed, String> {
        Ok(match self {
            WorktreeVerb::Take(a) => Typed::Take(TakeArgs {
                agents: a
                    .agents
                    .iter()
                    .map(|text| parse_agent(text))
                    .collect::<Result<_, _>>()?,
                at: a.at.clone(),
                json: a.json,
            }),
            WorktreeVerb::Release(a) => Typed::Release(match (&a.take, a.force.is_empty()) {
                (Some(take), true) => ReleaseArgs::Take {
                    take: take.clone(),
                    slots: a.slots.clone(),
                },
                (None, false) if a.slots.is_empty() => ReleaseArgs::Force {
                    slots: a.force.clone(),
                },
                (Some(_), false) => {
                    return Err("a take id and `--force` exclude each other".to_string())
                }
                _ => return Err("give a take id, or `--force` with slots".to_string()),
            }),
            WorktreeVerb::List(a) => Typed::List(ListArgs { json: a.json }),
            WorktreeVerb::Prune(a) => Typed::Prune(PruneArgs {
                unused_for_days: a.unused_for,
            }),
            WorktreeVerb::Feature(a) => Typed::Feature(FeatureArgs {
                branch: a.branch.clone(),
                at: a.at.clone(),
            }),
        })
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

    /// The claim: each field of `worktree take` reaches the typed function, an agent's kind
    /// included.
    #[test]
    fn take_converts_every_field() {
        let verb = WorktreeVerb::Take(WorktreeTakeArgs {
            agents: vec!["a".to_string(), "b=full".to_string()],
            at: Some("HEAD~1".to_string()),
            json: true,
        });
        let Ok(Typed::Take(t)) = verb.typed() else {
            panic!("not a take")
        };
        let agents: Vec<(&str, Option<&str>)> = t
            .agents
            .iter()
            .map(|e| (e.name.as_str(), e.kind.as_deref()))
            .collect();
        assert_eq!(agents, [("a", None), ("b", Some("full"))]);
        assert_eq!(t.at.as_deref(), Some("HEAD~1"));
        assert!(t.json);
    }

    /// The claim: a value of `WorktreeTakeArgs` built by hand with an agent the pool refuses is
    /// refused by the conversion, before any work.
    #[test]
    fn take_refuses_an_agent_outside_the_words() {
        let verb = WorktreeVerb::Take(WorktreeTakeArgs {
            agents: vec!["../a".to_string()],
            at: None,
            json: false,
        });
        assert!(verb.typed().is_err());
    }

    /// The claim: `release` converts a take id with its slots, and `--force` with its slots, to
    /// the two shapes of the pool's type, and refuses a value holding both or neither.
    #[test]
    fn release_converts_its_two_shapes_and_refuses_the_others() {
        let release = |take: Option<&str>, slots: &[u32], force: &[u32]| {
            WorktreeVerb::Release(WorktreeReleaseArgs {
                take: take.map(str::to_string),
                slots: slots.to_vec(),
                force: force.to_vec(),
            })
            .typed()
        };
        let Ok(Typed::Release(r)) = release(Some("t"), &[2], &[]) else {
            panic!("not a release")
        };
        assert_eq!(
            r,
            ReleaseArgs::Take {
                take: "t".to_string(),
                slots: vec![2]
            }
        );
        let Ok(Typed::Release(r)) = release(None, &[], &[3, 4]) else {
            panic!("not a release")
        };
        assert_eq!(r, ReleaseArgs::Force { slots: vec![3, 4] });
        assert!(release(Some("t"), &[], &[3]).is_err());
        assert!(release(None, &[], &[]).is_err());
        assert!(release(None, &[2], &[3]).is_err());
    }

    /// The claim: `list` and `prune` reach the typed functions with their values.
    #[test]
    fn list_and_prune_convert_their_fields() {
        let Ok(Typed::List(l)) = WorktreeVerb::List(WorktreeListArgs { json: true }).typed() else {
            panic!("not a list")
        };
        assert!(l.json);
        let Ok(Typed::Prune(p)) = WorktreeVerb::Prune(WorktreePruneArgs { unused_for: 14 }).typed()
        else {
            panic!("not a prune")
        };
        assert_eq!(p.unused_for_days, 14);
    }

    /// The claim: each field of `worktree feature` reaches the typed function. Mutation checked,
    /// in `typed`: `at: a.at.clone(),` of the `Feature` arm made `at: None,`; caught.
    #[test]
    fn feature_converts_every_field() {
        let verb = WorktreeVerb::Feature(WorktreeFeatureArgs {
            branch: "feat/x".to_string(),
            at: Some("HEAD~1".to_string()),
        });
        let Ok(Typed::Feature(f)) = verb.typed() else {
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
