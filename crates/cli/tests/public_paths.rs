//! Every public path of the library a consumer names, per `design@knowledge-architect@api-facade`.
//!
//! A path that leaves the facade fails this file's build. `path@testing@tests/extension_api.rs` drives
//! what an extension uses, and this holds the whole list, the items it never touches included.

#![allow(unused_imports)]

#[cfg(target_os = "linux")]
use knowledge_architect::cli::Operation;
use knowledge_architect::cli::{
    complete_working_tree, history, history_without_manifest, init, locate, locate_typed, mcp,
    output::write, refuse_a_foreign_build, refuse_another_version, run, this_library,
    ChangelogArgs, CheckArgs, Command, CommitsArgs, Embedding, Gathered, GroundArgs, GuidanceArgs,
    HistoryArgs, HistoryBackupsArgs, HistoryListLargePathsArgs, HistoryMoveCommitsArgs,
    HistoryRewordArgs, HistorySquashScatteredArgs, HistoryVerb, IdArgs, IndexArgs, InitArgs,
    InspectArgs, IssuesArgs, Library, NewComponentArgs, OrientArgs, RecordArgs, ResolveArgs,
    ResumeArgs, ShowArgs, TranscriptArgs, TranscriptListArgs, TranscriptSearchArgs,
    TranscriptShowArgs, TranscriptVerb, TripwiresArgs, Vcs, VerificationArgs, VerifyArgs,
    WorklistArgs, WorktreeArgs, WorktreeFeatureArgs, WorktreeListArgs, WorktreePruneArgs,
    WorktreeReleaseArgs, WorktreeTakeArgs, WorktreeVerb,
};
use knowledge_architect::document::{
    md, rs, Frontmatter, Literals, Located, Observation, Parsed, Prose, Scope, ScopeKind, SlugSite,
    Trouble,
};
use knowledge_architect::extension::{
    configure, label, normalise_list, normalise_one, rel_from, slashed, DumpRow, Entry, EntryKind,
    Extension, ExtensionReport, Generated, Inputs, Outside, Prepared, Purpose, Resolution,
    Revision, Snapshot, Tree,
};
use knowledge_architect::{
    component_dir, CommitId, Custom, Document, FindError, Finding, Fix, Manifest, Model,
    ModelFinding, Position, Region, Source, CHECKER_VERSION, MANIFEST_NAME,
};

/// The claim: the types `model` holds are one type across the two crates, so a dependent of either
/// passes them to the other.
#[test]
fn a_type_the_model_crate_holds_is_one_type_across_the_crates() {
    fn manifest(m: Manifest) -> knowledge_architect_model::Manifest {
        m
    }
    fn outside(o: Outside) -> knowledge_architect_model::listing::Outside {
        o
    }
    let _ = (manifest, outside);
}
