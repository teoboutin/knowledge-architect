//! What an extension's tests need to run the checker over a mock project, as the binary runs it.
//!
//! Part of knowledge-architect's consumer interface, per
//! `design@knowledge-architect@this-repository-s-consumer-interface`.
//!
//! A project that writes an extension adds this crate to its dev-dependencies, beside its dependency
//! on `knowledge-architect` and at the same exact version: another version brings a second `check`,
//! whose types are not those of `knowledge-architect`. A project with no extension never names it, and no crate of
//! knowledge-architect depends on it.
//!
//! # Testing an extension
//!
//! A test runs your checks over a **mock**, a small project of its own that you keep in your
//! repository. It configures the extensions, gathers the inputs and runs phases 1 to 3 with
//! [`foundation`]. Once that returns `Ok` and each extension is prepared, it runs the last phase with
//! [`run_with`], and compares what your extension reported:
//!
//! ```no_run
//! # use knowledge_architect::extension::Extension;
//! # fn the_extension() -> Box<dyn Extension> { unimplemented!() }
//! use knowledge_architect::extension::{configure, Purpose, Tree};
//! use knowledge_architect::{cli, Finding, Manifest, Model};
//! use knowledge_architect_testing::{foundation, run_with};
//!
//! let mut manifest = Manifest::load("tests/projects/a-mock".as_ref()).unwrap();
//! let mut extensions = vec![the_extension()];
//! configure(&mut manifest, &mut extensions);
//! let model = Model::build(&manifest, &[]).unwrap();
//! let gathered = cli::Gathered::over(&manifest, &model).unwrap();
//! let inputs = gathered.inputs();
//! foundation(&model, &manifest, &inputs).expect("phases 1 to 3 find nothing");
//! let prepared = extensions[0]
//!     .prepare(&manifest, &model, Tree::Checkout(manifest.root()), Purpose::Check)
//!     .unwrap();
//! let report = run_with(&model, &manifest, &inputs, &[(extensions[0].checks(), prepared.as_ref())]);
//!
//! // The findings of your extension alone.
//! let own: Vec<_> = report.findings.iter().filter_map(Finding::custom).collect();
//! let found: Vec<_> = own
//!     .iter()
//!     .map(|c| (c.check, c.name, c.source.as_ref().and_then(|s| s.path())))
//!     .collect();
//! assert_eq!(found, [("your-check", "a-finding", Some("notes/wrong.md".as_ref()))]);
//! ```
//!
//! ## What does a mock have to contain?
//!
//! Four files are enough to reach your extension. Add the files it judges.
//!
//! | File | Content |
//! | --- | --- |
//! | knowledge-architect.toml | The manifest below |
//! | README.md | A title |
//! | docs/goals.md | A title |
//! | docs/design/README.md | A title and a sentence |
//!
//! ```toml
//! [project]
//! name = "a-mock"
//! checker-version = "fixture"
//! components = []
//!
//! [walk]
//! skip-dirs = []
//! skip-files = []
//! ```
//!
//! In your own project's manifest, exclude the directory of the mocks with a `[walk] exclude` row.
//! Without it, `check` reports what the mocks do wrong as defects of your project.
//!
//! The walk reads git's listing. A new file is seen at once, unless an ignore rule covers it. A copy
//! made in a temporary directory needs `git init`. Its manifest names the version you
//! depend on instead of `"fixture"`, which is accepted inside your crate alone.
//!
//! ## How can the test survive an upgrade?
//!
//! - **Compare the findings of your extension**, as the example does. A mock of four files has no
//!   handbook, and `check` reports that. With a handbook installed, the next release that changes
//!   a page would make it stale and fail your test, with nothing wrong in your extension.
//! - **Plant only what your extension reports.** A defect that `check` itself reports ties your
//!   tests to our checks, which a release may narrow or widen.
//! - **Compare the set of findings, not their number.** Give each one's `check`, `name` and source. A
//!   failure then says which finding appeared or went away.
//! - **Do not compare our text.** What [`Finding::texts`] and the program print can change in any
//!   release without a changelog entry, the lines around your own words included. The
//!   variants of [`Finding`] other than `Custom` can change too.
//! - **Show that a silent case was looked at.** A file with nothing wrong and a file that is missing
//!   both give no finding. Assert that `model.documents()` holds the file.
//!
//! [`Finding::texts`]: knowledge_architect_check::Finding::texts
//! [`Finding`]: knowledge_architect_check::Finding
//!
//! ## What else does the report hold?
//!
//! A test reads `report.checks`, `report.not_run` and `report.summaries` rather than the printed
//! lines they produce. `report.checks` lists every check the last phase performed or was asked
//! to, `report.not_run` those the tree gave no input to, so a check ran when it is in the first and
//! not in the second, and `report.summaries` holds each extension's block of the summary.
//!
//! # Compatibility
//!
//! Under the crate's versioning policy, a breaking change to this API is major. While the
//! version is 0.x, a major change bumps 0.MINOR, so a break never ships in a patch.

// A `pub` item no consumer can reach is refused, per `design@knowledge-architect@api-facade`.
#![warn(unreachable_pub)]

// Read so that cargo rebuilds this crate when the checkout building it changes, per
// `design@knowledge-architect@a-build-is-tied-to-its-checkout`. A build outside this repository's
// cargo configuration, such as one from crates.io, sees it unset, and nothing changes.
const _: Option<&str> = option_env!("KNOWLEDGE_ARCHITECT_CHECKOUT");

pub use knowledge_architect_check::run::{
    foundation, run_with, Phase, Report, Stop, Structure, CHECKS,
};
