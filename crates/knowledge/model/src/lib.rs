//! What knowledge-architect reads of a project: its manifest, the walk git supplies, the parse of
//! each document, the entity table over them, and what a reference resolves to.
//!
//! Internal. Only the items that a promised crate re-exports are kept stable. The rest may change
//! in any release without a changelog entry, per
//! `design@knowledge-architect@this-repository-s-consumer-interface`.
//!
//! A tool builds a [`Model`], asks [`foundation::complete_working_tree`] whether it can be trusted,
//! and reads it. The checks of a document's content are in `knowledge-architect-check`.
//!
//! Three duties stay with the caller:
//!
//! - Call [`extension::contribute`] before [`Model::build`]. Otherwise a manifest table that nobody
//!   reads goes unreported, and files that an extension generates are read as documents.
//! - Compare the version that the manifest pins with the running program. This library does not
//!   refuse another version.
//! - Before showing what cites an entry, ask [`foundation::broken_citations`] and pass these on. Each could be a
//!   reference to the entry, and nothing else says that the list lacks it.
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
//! Public items are grouped by what a caller is doing. Every one is named in this file, so moving
//! an item between files changes no public path. See `design@knowledge-architect@api-facade`.
//!
//! | module | for |
//! | --- | --- |
//! | the crate root | the nouns every consumer meets: [`Manifest`], [`Model`], [`Document`], [`ModelFinding`] and [`Custom`], [`MANIFEST_NAME`], [`component_dir`]; and the internal variants of a finding, [`Found`] and each family's enum |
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

// Refuses a `pub` item that the re-exports below leave out.
#![warn(unreachable_pub)]

// Makes cargo rebuild this crate when another checkout builds it, per
// `design@knowledge-architect@a-build-is-tied-to-its-checkout`. Outside this repository the
// variable is unset, and nothing changes.
const _: Option<&str> = option_env!("KNOWLEDGE_ARCHITECT_CHECKOUT");

mod changelogs;
mod citation_free;
mod contribution;
mod design;
mod edition;
mod entity;
mod exploration;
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
mod work;

// The modules reach Git as `crate::git`, and only through the shared crate, per
// `principle@git-is-reached-through-the-shared-library`.
use knowledge_architect_git as git;

pub use entity::{EntityFinding, HeadingHome, Misplacement};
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
        another_version, nearest_root, normalise_list, normalise_one, Component, Components,
        LocationDecl, Pin, Register, Registers, Scope, Shape, Walk, ASSUMPTION_REGISTER,
        COMPONENT_DOCUMENTS, GOAL_REGISTER, HARNESSES, ISSUE_REGISTER, PRINCIPLE_REGISTER,
        REJECTED_REGISTER, WORK_REGISTER,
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
    pub use crate::model::{historical_excerpt, snapshot_checker_dirs, work_material};
    pub use crate::survey::{from_listing, survey, Outside, Survey};
    pub use crate::walk::{keeping_row, live_files, skipped};
}

// `check` and `query` use these types as they are. The narrower view that an extension needs is
// `issue@check@an-extension-cannot-see-which-register-a-document-belongs-to`.
/// The entity table, the anchors, and the records over them.
pub mod table {
    pub use crate::design::{
        DeclarationKind, DesignDeclaration, DesignHeading, DesignSubject, DesignTag, HeadingMeaning,
    };
    pub use crate::entity::{
        candidate, is_anchor_name, is_entity_id, is_entry_id, is_reserved_anchor, spelled, Anchor,
        Anchors, Candidate, Entities, Home, Kind, Resolution, Site, EVERY_ANCHOR, REGISTER_KIND,
    };
    pub use crate::foundations::{
        append_applications, Application, Foundations, Host, NOTICE as FOUNDATIONS_NOTICE,
    };
    pub use crate::inventory::{InventoryEntry, RegisterInventory};
    pub use crate::model::DumpRow;
    pub use crate::passages::{linked_documents, Passage};
    pub use crate::records::{
        edges, labels, near_labels, records, supplement_heading, EntryKey, Holders, Inbound,
        IssueBody, Record, Supplement, RELIES_ON_LABEL, RETIRED_CONSTRAINS_LABEL,
        SUPPLEMENT_SECTION,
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
/// [`reference`](resolve::reference) returns an [`Outcome`](resolve::Outcome), which holds a
/// [`Target`](resolve::Target) or a [`Cause`](resolve::Cause). A caller prints [`texts`](resolve::Cause::texts) of a cause, or
/// [`texts_at`](resolve::Cause::texts_at) where it knows which document writes the reference. `rel`
/// is that document.
pub mod resolve {
    pub use crate::resolver::{
        assert_target, document_form, has_scheme, ignore_queries, in_work_directory, is_navigation,
        link_target, path, planned, planned_target, reference, register, table, Cause,
        DocumentLink, Outcome, Target,
    };
}

/// The files the checker generates, and the paths they sit at.
pub mod generated {
    pub use crate::index::{generated_paths, label, register_index_paths, rel_from};
}

/// Phases 1 to 3: whether the model can be trusted.
pub mod foundation {
    pub use crate::exploration::{broken_citations, BrokenCitation};
    pub use crate::phases::{
        complete_working_tree, foundation, local_document_ignored, worktrees_ignored,
        CheckedStructure, Gathered, Phase, Stop, TreeInputs, LOCAL_DOCUMENT_RULE, PRIVATE_RULES,
        WORKTREES_RULE,
    };
}

/// A crate's changelog: which crates hold one, the parse of its file, the preamble the manifest
/// determines, and the assembled file of the whole project. The findings over them are checks',
/// none a phase's.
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

/// The directory this crate was compiled from.
///
/// Hand it to the walk with those of the other libraries your binary links. The string literals of
/// the source below it are then read as data, per
/// `design@check@checker-directories-are-compiled-in`. For a published crate the directory lies
/// outside the project, and nothing is exempt.
pub fn component_dir() -> std::path::PathBuf {
    std::path::PathBuf::from(CRATE_DIR)
}

/// This crate's directory at build time. A binary compares it with the tree it runs over, to refuse
/// a build from another checkout.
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

    /// `unreachable_pub` says nothing of a published module or a glob, since each makes the items
    /// behind it reachable. Items would then become public without being named here.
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

    /// A form that slipped through would let the test above pass over a module it should refuse.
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
