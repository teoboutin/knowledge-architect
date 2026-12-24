//! What knowledge-architect reads of a project: its manifest, the walk git supplies, the parse of
//! each document, the entity table over them, and what a reference resolves to.
//!
//! Internal: knowledge-architect's own crates use this library, and it is not intended for use
//! outside knowledge-architect. Its API, except an item a crate in the consumer interface
//! re-exports, may change in any release, with no entry in its changelog, per
//! `design@knowledge-architect@this-repository-s-consumer-interface`.
//!
//! It holds what a tool over a project's documents needs. A tool builds a [`Model`], asks
//! [`foundation::complete_working_tree`] whether it can be trusted, and reads it. The checks of a
//! document's content are the package `knowledge-architect-check`, which depends on this one; a
//! project that only runs the checker names the package `knowledge-architect` alone.
//!
//! The gate judges what the manifest declares against what the tool hands it. A manifest table
//! belongs to an extension, so a tool over a project with one calls [`extension::contribute`] before
//! [`Model::build`], or a table no extension claims goes unreported, and the files the extension generates are walked.
//! The version a manifest pins is the binary's to refuse, not this library's.
//!
//! ```no_run
//! use knowledge_architect_model::{foundation, Manifest, Model};
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let manifest = Manifest::find(std::env::current_dir()?.as_path())?;
//! let model = Model::build(&manifest, &[])?;
//! // Refuses a model phases 1 to 3 stop, naming the phase.
//! let (_, checked) = foundation::complete_working_tree(&manifest, &model)?;
//! let entities = checked.entities();
//! # let _ = entities;
//! # Ok(())
//! # }
//! ```
//!
//! The public items are grouped by what a consumer is doing, and each is named below, so this
//! file is the public surface and moving an item between files changes no public path, per
//! `design@knowledge-architect@api-facade`.
//!
//! | module | for |
//! | --- | --- |
//! | the crate root | the nouns every consumer meets: [`Manifest`], [`Model`], [`Document`], [`ModelFinding`] and [`Custom`], [`MANIFEST_NAME`], [`component_dir`]; and the internal variants of a finding, [`Found`] and each family's enum with its bricks |
//! | [`declared`] | what a manifest declares: the registers, their shapes, the names of the built-in ones, and the Components, [`Component`](declared::Component) and [`Components`](declared::Components) |
//! | [`document`] | reading a document's parse: prose regions, scopes, code spans, observations |
//! | [`listing`] | what the tree holds beside the walked documents, and how the walk filters it |
//! | [`table`] | the entity table, the anchors, and the records over them |
//! | [`resolve`] | what a reference names, or why it names nothing |
//! | [`generated`] | the files the checker generates and the paths they sit at |
//! | [`handbook`] | ownership and collection of handbook sources and outputs |
//! | [`foundation`] | phases 1 to 3: whether the model can be trusted |
//! | [`extension`] | what an extension gives phase 1 |
//! | [`changelog`] | a crate's changelog: the crates that hold one, its parse, its preamble and the assembled file |

// A `pub` item no consumer can reach is refused, so an item is public only through the re-exports
// below, as `check`'s facade is, per `design@knowledge-architect@api-facade`.
#![warn(unreachable_pub)]

// Read so that cargo rebuilds this crate when the checkout building it changes, per
// `design@knowledge-architect@a-build-is-tied-to-its-checkout`. A build outside this repository's
// cargo configuration, such as one from crates.io, sees it unset, and nothing changes.
const _: Option<&str> = option_env!("KNOWLEDGE_ARCHITECT_CHECKOUT");

mod changelogs;
mod citation_free;
mod contribution;
mod design;
mod edition;
mod entity;
mod finding;
mod foundations;

/// Source and output ownership for projects that adopt the handbook.
pub mod handbook {
    pub use crate::edition::{
        classify, from_documents, navigation, published, shadows_published, Files, Kind,
        DEFINITIONS, OUTPUT, SOURCE,
    };
}
mod goal_titles;
mod index;
mod inventory;
mod manifest;
mod model;
mod passages;
mod phases;
mod plan;
mod project_map;
mod records;
mod reliance;
mod resolver;
mod scan;
mod source;
mod subjects;
mod survey;
mod tree;
mod walk;

// Every git invocation is the `git` crate's, per
// `principle@git-is-reached-through-the-shared-library`. Named `git` here, so the modules that ask it
// read `crate::git::...`.
use knowledge_architect_git as git;

pub use entity::{
    EntityFinding, EntryRefusal, HarnessKind, HeadingHome, Misplacement, SectionFile,
};
pub use finding::{
    escaped, finding_lines, slashed, sort_by_source, CommitId, Custom, Fix, Found, Judged,
    ModelFinding, Position, Region, RenderContext, Source,
};
pub use goal_titles::goal_titles;
pub use manifest::{
    Anchor, CategoryRefusal, ChangelogList, ComponentRefusal, Declaration, FindError, GlobRefusal,
    Manifest, ManifestFinding, PathRefusal, PreambleKey, MANIFEST_NAME,
};
pub use model::{Document, Model};
pub use project_map::ComponentLine;
pub use tree::{TreeFinding, WalkList};
pub use walk::{NameRefusal, WalkRow};

/// What a manifest declares.
pub mod declared {
    pub use crate::changelogs::ChangelogTable;
    pub use crate::citation_free::{CitationFree, Glob, Level};
    pub use crate::manifest::{
        another_version, nearest_root, normalise_list, normalise_one, owned_path, Component,
        Components, LocationDecl, Pin, Register, Registers, Scope, Shape, Walk, AGENT_DOCUMENT,
        ASSUMPTION_REGISTER, COMPONENT_DOCUMENTS, GOAL_REGISTER, HARNESSES, ISSUE_REGISTER,
        ITEM_REGISTER, LOCAL_AGENT_DOCUMENT, OWNED_PREFIX, PLAN_REGISTER, PRINCIPLE_REGISTER,
        REJECTED_REGISTER,
    };
}

/// The parse of a document, per `design@check@an-extension-builds-its-own-model`.
pub mod document {
    pub use crate::scan::{Located, Observation, SlugSite};
    pub use crate::source::{Frontmatter, Literals, Parsed, Prose, Scope, ScopeKind, Trouble};

    /// The markdown grammar.
    pub mod md {
        pub use crate::source::md::parse;
    }

    /// The Rust grammar.
    pub mod rs {
        pub use crate::source::rs::parse;
    }
}

/// What the tree holds beside the walked documents, and how the walk filters it.
pub mod listing {
    pub use crate::model::{historical_excerpt, plan_material, snapshot_checker_dirs};
    pub use crate::survey::{from_listing, survey, Outside, Survey};
    pub use crate::walk::{keeping_row, live_files, skipped};
}

// The entity table and the anchors are published as they are, since `check` and `query` each need
// them across a crate boundary. A second set of public types over them lost on the session's
// ranking alone, no goal ranking the two; the narrow view an extension is to get is `check`'s, per
// `issue@check@an-extension-cannot-see-which-register-a-document-belongs-to`.
/// The entity table, the anchors, and the records over them.
pub mod table {
    pub use crate::design::{
        DeclarationKind, DesignDeclaration, DesignHeading, DesignSubject, DesignTag, HeadingMeaning,
    };
    pub use crate::entity::{
        candidate, is_anchor_name, is_entity_id, is_entry_id, is_reserved_anchor, spelled, Anchor,
        Anchors, Candidate, Constructed, Entities, Home, Kind, Resolution, Site, EVERY_ANCHOR,
        INSTRUCTIONS_KIND, REGISTER_KIND,
    };
    pub use crate::foundations::{
        append_applications, Application, Foundations, Host, NOTICE as FOUNDATIONS_NOTICE,
    };
    pub use crate::inventory::{InventoryEntry, RegisterInventory};
    pub use crate::model::DumpRow;
    pub use crate::passages::{linked_documents, Passage};
    pub use crate::records::{
        edges, labelled_lists, labelled_lists_in, near_labels, records, supplement_heading,
        EntryKey, Inbound, IssueBody, LabelledList, ListItem, Record, Supplement, APPLIES_TO_LABEL,
        RELIES_ON_LABEL, RETIRED_CONSTRAINS_LABEL, SUPPLEMENT_SECTION,
    };
    pub use crate::reliance::{DirectReliance, DirectReliances, RelianceProblem, RelianceReason};
    pub use crate::subjects::{
        Area, AreaContents, CustomAnnotation, CustomSubject, Explanations, GroundingAnnotation,
        GroundingSubject, Landmark, Opening, StructureProblem, Subject, SubjectInspection,
        SubjectRegister,
    };
}

/// What a reference names, or why it names nothing, with no finding attached.
///
/// [`reference`](resolve::reference) resolves a candidate of an anchored kind by the function of its
/// kind, and [`harness`](resolve::harness) one of a harness kind. Each returns an
/// [`Outcome`](resolve::Outcome): a [`Target`](resolve::Target), or a [`Cause`](resolve::Cause), whose
/// [`texts`](resolve::Cause::texts) a consumer prints or writes into a finding of its own, or
/// [`texts_at`](resolve::Cause::texts_at) where it knows the document that writes the reference.
/// `rel` names the document that writes the reference.
pub mod resolve {
    pub use crate::resolver::{
        assert_target, harness, has_scheme, ignore_queries, in_plans_directory, is_navigation,
        path, plan_link, planned, planned_target, reference, refused, register, table, Cause,
        Outcome, PlanLink, Target,
    };
}

/// The files the checker generates, and the paths they sit at.
pub mod generated {
    pub use crate::index::{generated_paths, label, register_index_paths, rel_from};
}

/// Phases 1 to 3: whether the model can be trusted.
pub mod foundation {
    pub use crate::phases::{
        complete_working_tree, foundation, local_document_ignored, worktrees_ignored,
        CheckedStructure, Gathered, Phase, Stop, TreeInputs, WORKTREES_RULE,
    };
}

/// A crate's changelog: the crates that hold one, the parse of its file, the preamble the manifest
/// determines and its read with no manifest, and the assembled file of the whole project, with the
/// refusal its writers share, why it has no place for an entry, and its layout with no header over
/// chosen sections. Every finding over them is a check's, none a phase's.
pub mod changelog {
    pub use crate::changelogs::{
        assembled_body_by_table, assembled_file, assembled_text, changelog_crates,
        expected_preamble, hand_written, no_place, parse, read_preamble, refusal, unplaced,
        CargoTrouble, CargoUnreadable, Changelog, Class, Crate, Crates, Entry, Heading, NoPlace,
        ReadPreamble, Refused, Section, Tag, Unread, Version, WrittenTree, CHANGELOG_FILE,
        GENERATED_HEADER, KEPT_OUT_CHANGELOG_REPAIR, NEXT_RELEASE,
    };
}

/// What an extension gives phase 1.
pub mod extension {
    pub use crate::contribution::{contribute, Contribution};
}

/// The directory of the Component this library belongs to: its own crate directory, evaluated at
/// build time.
///
/// A binary that links this library hands it to the walk beside the directories of its other
/// libraries, so the string literals of this crate's source are read as data, per
/// `design@check@checker-directories-are-compiled-in`. Once the library is consumed as a published
/// crate, the directory is outside the tree being checked and exempts nothing.
pub fn component_dir() -> std::path::PathBuf {
    std::path::PathBuf::from(CRATE_DIR)
}

/// This crate's directory at build time, which a binary's refusal of a build from another
/// checkout compares with the tree it runs over.
pub const CRATE_DIR: &str = env!("CARGO_MANIFEST_DIR");

/// This crate's package name, as its `Cargo.toml` declares it.
pub const PACKAGE: &str = env!("CARGO_PKG_NAME");

#[cfg(test)]
mod facade_tests {
    /// The statements of this file, each with its comments taken off.
    fn statements(source: &str) -> Vec<String> {
        let code: Vec<&str> = source
            .lines()
            .map(|line| line.split("//").next().unwrap_or(""))
            .collect();
        code.join(" ")
            .split(';')
            .map(|s| s.split_whitespace().collect::<Vec<_>>().join(" "))
            .collect()
    }

    /// Whether a statement publishes a module of the tree, or a glob.
    fn publishes_the_tree(statement: &str) -> bool {
        let last = statement.rsplit(['{', '}']).next().unwrap_or("").trim();
        let module = last.starts_with("pub mod ");
        let glob = statement.contains("pub use ") && statement.contains('*');
        module || glob
    }

    /// The claim: this file names every public module with its body, so the public surface is read
    /// here and is not computed from the module tree, per
    /// `design@knowledge-architect@api-facade`. `unreachable_pub` is silent on both forms it
    /// refuses, since each makes the items behind it reachable.
    #[test]
    fn the_facade_publishes_no_module_of_the_tree_and_no_glob() {
        let source = include_str!("lib.rs");
        let code = &source[..source
            .find("#[cfg(test)]\nmod facade_tests")
            .expect("this module")];
        for statement in statements(code) {
            assert!(!publishes_the_tree(&statement), "{statement}");
        }
    }

    /// The claim: each spelling of the two forms is refused, a comment after it and a list holding
    /// a glob included, and a role module with its body is not.
    #[test]
    fn every_spelling_of_a_published_module_or_a_glob_is_refused() {
        for source in [
            "pub mod scan;",
            "pub mod scan; // a comment",
            "pub use crate::scan::*;",
            "pub use crate::scan::{Located, *};",
            "pub use crate::scan::{\n    Located,\n    *,\n};",
        ] {
            assert!(
                statements(source).iter().any(|s| publishes_the_tree(s)),
                "{source}"
            );
        }
        for source in [
            "mod scan;",
            "pub mod table { pub use crate::entity::{Kind}; }",
        ] {
            assert!(
                !statements(source).iter().any(|s| publishes_the_tree(s)),
                "{source}"
            );
        }
    }
}
