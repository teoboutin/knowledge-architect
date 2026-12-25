//! Every public path that we promise, per
//! `design@knowledge-architect@this-repository-s-consumer-interface`. A path that disappears stops this
//! file from compiling. Add a new one here, since a public item that is missing is not promised.
//!
//! What clap parsed, inside the variants of [`Command`], is public because Rust requires it. It is
//! not promised and stays out of this list.

#![allow(unused_imports)]

use knowledge_architect::cli::{
    complete_working_tree, init, locate, output::write, refuse_a_foreign_build,
    refuse_another_version, run, this_library, Command, Embedding, Gathered, Library,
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

/// A user of `knowledge-architect` can pass these types to a function of the model crate.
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
