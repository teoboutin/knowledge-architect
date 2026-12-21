//! The findings of the manifest's resolution, phase 1: one variant per kind, its bricks as fields,
//! and the texts each renders, per `design@knowledge-architect@a-finding-is-an-enum-of-kinds`.
//!
//! Internal, as the text a variant renders is: a consumer reads a finding through
//! [`ModelFinding`]'s methods, and an extension builds only its `Custom`. An extension's own
//! complaint of phase 1 stays a `Custom`.

use std::path::PathBuf;

use super::{keyed_table, toml_key, Shape, CARRIER_DIR, HARNESSES, ISSUE_REGISTER, PLANS_DIR};
use crate::citation_free::Level;
use crate::entity::REGISTER_KIND;
use crate::finding::{Found, ModelFinding, RenderContext};
use crate::slashed;

/// A finding on the manifest: a declaration the resolution refuses, which then declares nothing.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ManifestFinding {
    /// `[changelog] assembled` names a path in the installer's namespace.
    AssembledInNamespace {
        /// The path, normalised.
        path: PathBuf,
    },
    /// A declared path is not spelled the way git lists one.
    PathRefused {
        /// The list it is declared in, as its caller names it.
        list: String,
        /// The path as written.
        path: PathBuf,
        /// What is wrong with it.
        why: PathRefusal,
    },
    /// An `opt-in` register's `components` names a Component that cannot carry it.
    ComponentRefused {
        /// The register.
        register: String,
        /// The name it gives.
        component: String,
        /// Why the Component cannot carry it.
        why: ComponentRefusal,
    },
    /// A location carries a name that is no register.
    LocationUnknownRegister {
        /// The location's key.
        location: String,
        /// The name it carries.
        register: String,
        /// The registers it could name, plan registers left out.
        known: Vec<String>,
    },
    /// A location carries a plan register.
    LocationPlanRegister {
        /// The location's key.
        location: String,
        /// The register.
        register: String,
    },
    /// A location carries a register the root alone carries.
    LocationRootRegister {
        /// The location's key.
        location: String,
        /// The register.
        register: String,
    },
    /// A location carries two registers at one directory.
    LocationRegistersShareDir {
        /// The location's key.
        location: String,
        /// The register refused.
        register: String,
        /// The register named first.
        other: String,
        /// The directory they share.
        dir: String,
    },
    /// A location carries a register at its own path, and another besides.
    LocationRegisterBesideCarrier {
        /// The location's key.
        location: String,
        /// The register kept, at the location's own path.
        carrier: String,
        /// The register refused.
        register: String,
    },
    /// An anchor's name cannot be spelled in a reference.
    UnspellableAnchorName {
        /// The anchor.
        anchor: Anchor,
    },
    /// An anchor wears a name the tool reserves.
    ReservedAnchorName {
        /// The anchor.
        anchor: Anchor,
    },
    /// An anchor wears the name of a kind.
    KindAnchorName {
        /// The anchor.
        anchor: Anchor,
    },
    /// Two anchors share a name.
    AnchorNameTaken {
        /// The anchor accepted first.
        first: Anchor,
        /// The anchor refused.
        second: Anchor,
    },
    /// A component row or a location spells the root's path.
    AnchorAtRoot {
        /// The anchor.
        anchor: Anchor,
    },
    /// Two anchors sit at one path.
    AnchorsAtOnePath {
        /// The path.
        path: PathBuf,
        /// The anchor accepted.
        outer: String,
        /// The anchor refused.
        inner: String,
    },
    /// A component sits inside a location.
    ComponentInLocation {
        /// The component.
        component: String,
        /// The location.
        location: String,
    },
    /// An anchor sits inside another's register directory.
    AnchorInHome {
        /// The anchor refused.
        inner: Anchor,
        /// The register whose home holds it.
        register: String,
        /// That home.
        home: PathBuf,
        /// The anchor that carries the register.
        outer: String,
    },
    /// An anchor holds register homes of another.
    AnchorHoldsHomes {
        /// The anchor refused.
        inner: Anchor,
        /// The registers whose homes it holds.
        registers: Vec<String>,
        /// The anchor that carries them.
        outer: String,
    },
    /// `[project] command` cannot be printed as one command.
    UnprintableCommand {
        /// The command as declared.
        command: String,
    },
    /// `[commits] refuse-branch-shas` is on and `[project] base` is absent, or refused.
    BranchShasWithoutBase,
    /// `[project] base` is empty, opens with `-` or holds whitespace.
    UnusableBase {
        /// The base as declared.
        base: String,
    },
    /// `[project] checker-version` is absent.
    PinAbsent,
    /// `[project] checker-version` is no version, `"fixture"` or `"self"`.
    PinNotAVersion {
        /// The value as declared.
        value: String,
    },
    /// `[agents] harness` names a harness this tool does not know.
    UnknownHarness {
        /// The harness named.
        harness: String,
    },
    /// A declared register's name is a kind of the agent harness.
    HarnessKindRegister {
        /// The register.
        name: String,
    },
    /// A declared register's name is a reserved kind: `path`, `planned` or `register`.
    ReservedKindRegister {
        /// The register.
        name: String,
    },
    /// A register competes with the area kind generated for another register.
    AreaKindCollision {
        /// The conflicting name.
        name: String,
    },
    /// The project supplied an unusable cell for its introduction.
    DiscoveryCell {
        /// The register.
        register: String,
        /// Which field needs repair.
        field: &'static str,
    },
    /// A subject register has a fixed heading layout.
    SubjectFields {
        /// The register.
        register: String,
    },
    /// A declared register's name cannot be spelled in a reference's kind segment.
    UnspellableRegisterName {
        /// The register.
        name: String,
    },
    /// A component register's directory is the carrier's own.
    ComponentRegisterAtCarrier {
        /// The register.
        name: String,
    },
    /// A declared register's directory is not one plain segment.
    UnspellableRegisterDir {
        /// The register.
        name: String,
        /// Its directory.
        dir: String,
    },
    /// A component register's directory makes its root home the plans directory.
    RegisterHomeAtPlans {
        /// The register.
        name: String,
        /// Its directory.
        dir: String,
    },
    /// Two component registers share a home directory.
    RegistersShareDir {
        /// The register refused.
        register: String,
        /// The register kept.
        other: String,
        /// The directory.
        dir: String,
    },
    /// A directory register carries a name it cannot carry.
    CarriedRefused {
        /// The directory register.
        register: String,
        /// The name it carries.
        carried: String,
        /// Why it cannot.
        why: CarriedRefusal,
    },
    /// A directory register carries more than one register.
    CarriesTwo {
        /// The directory register.
        register: String,
        /// The register kept.
        first: String,
        /// The register refused.
        extra: String,
    },
    /// A table is declared for a plan register.
    PlanRegisterDeclared {
        /// The register.
        register: String,
    },
    /// A table of a built-in register sets keys a built-in register fixes.
    BuiltInSets {
        /// The register.
        register: String,
        /// The keys, in the order the resolution tests them.
        keys: Vec<&'static str>,
    },
    /// A register other than `issue` sets `kinds`.
    KindsOutsideIssue {
        /// The register.
        register: String,
    },
    /// A declared register's scope is absent or unknown.
    BadScope {
        /// The register.
        register: String,
        /// The scope as declared, if any.
        scope: Option<String>,
    },
    /// A declared register's shape is absent or unknown.
    BadShape {
        /// The register.
        register: String,
        /// The shape as declared, if any.
        shape: Option<String>,
    },
    /// A heading register declares sections or metadata.
    SectionsOnHeading {
        /// The register.
        register: String,
    },
    /// A directory register declares sections or metadata.
    SectionsOnDirectory {
        /// The register.
        register: String,
    },
    /// A directory register declares no `carries`.
    NoCarries {
        /// The register.
        register: String,
    },
    /// A register that is no directory register declares `carries`.
    CarriesOnLeaf {
        /// The register.
        register: String,
        /// Its shape, a heading's or a file's.
        shape: Shape,
    },
    /// A component-scoped register names components.
    ComponentsOnComponentScope {
        /// The register.
        register: String,
    },
    /// A heading register's level is outside 2 to 6.
    LevelOutOfRange {
        /// The register.
        register: String,
        /// The level as declared.
        level: i64,
    },
    /// A heading register declares no level.
    NoLevel {
        /// The register.
        register: String,
    },
    /// A directory register declares a level.
    LevelOnDirectory {
        /// The register.
        register: String,
    },
    /// A file register declares a level.
    LevelOnFile {
        /// The register.
        register: String,
    },
    /// A top-level key of the manifest that no extension of the binary reads.
    UnreadExtensionKey {
        /// The key.
        key: String,
        /// Whether its value is a table.
        table: bool,
    },
    /// A table an extension of the binary reads is missing.
    MissingExtensionTable {
        /// The table's key.
        key: String,
    },
    /// A name of `[changelog]` that is no Component.
    ChangelogUnknownComponent {
        /// The name.
        component: String,
        /// The list it is written in.
        list: ChangelogList,
    },
    /// A category of `[changelog] categories` that cannot be read back.
    BadCategory {
        /// The category as declared.
        category: String,
        /// What is wrong with it.
        why: CategoryRefusal,
    },
    /// A version of `[changelog] unclassed` that is none.
    UnclassedNoVersion {
        /// The text as declared.
        text: String,
    },
    /// `[changelog.category-components]` names a category `[changelog] categories` does not
    /// declare.
    UndeclaredRestrictedCategory {
        /// The category.
        category: String,
    },
    /// A value of `[changelog]` that the preamble writes holds a line break.
    PreambleLineBreak {
        /// The key.
        key: PreambleKey,
        /// The value as declared.
        value: String,
    },
    /// `[changelog] assembled` names the project's root.
    AssembledAtRoot,
    /// A glob of `[walk.citation-free]` spelled unlike git's listing.
    RefusedGlob {
        /// The glob as declared.
        text: String,
        /// The list it is declared in.
        level: Level,
        /// What is wrong with it.
        why: GlobRefusal,
    },
}

/// Why a declared path is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PathRefusal {
    /// It holds a `..` segment.
    ParentSegment,
    /// It has a leading `/` or a Windows prefix.
    NotProjectRelative,
}

/// Why a Component named by an `opt-in` register cannot carry it.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ComponentRefusal {
    /// The name is no Component.
    NoComponent {
        /// The project's name, which names the root.
        root: String,
    },
    /// The register's directory is the carrier's own.
    AtCarrierDir,
    /// The home would be the root's plans directory.
    AtPlansDir,
    /// The Component keeps another register at the directory.
    DirTaken {
        /// The other register.
        other: String,
        /// The directory.
        dir: String,
    },
}

/// Why a directory register cannot carry a name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CarriedRefusal {
    /// It is no register.
    NoRegister,
    /// It is a built-in register.
    BuiltIn,
    /// Every component carries it already.
    ComponentScoped,
    /// It is a directory register.
    Directory,
}

/// A list of `[changelog]` that names Components.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ChangelogList {
    /// `components`.
    Components,
    /// The row of `[changelog.category-components]` of one category.
    CategoryComponents(String),
}

/// Why a category of `[changelog] categories` is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CategoryRefusal {
    /// It is empty, or white space alone.
    Empty,
    /// It opens or ends with white space.
    Padded,
    /// It holds a `,`, a `:` or a line break.
    Separator,
    /// It is declared twice.
    Twice,
}

/// A key of `[changelog]` the preamble writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PreambleKey {
    /// `assembled-url`.
    AssembledUrl,
    /// `assembled`.
    Assembled,
}

/// Why a glob of `[walk.citation-free]` is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GlobRefusal {
    /// It is empty.
    Empty,
    /// It opens with `/`.
    NotProjectRelative,
    /// It holds an empty segment.
    EmptySegment,
    /// It holds a `.` or a `..` segment.
    DotSegment,
}

/// An anchor as its declaration names it, which a finding on it names to say where it is
/// declared and what to rename.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Anchor {
    /// The name it would take.
    pub name: String,
    /// Its directory, project-relative; empty for the root.
    pub path: PathBuf,
    /// What declares it.
    pub declared: Declaration,
}

/// What declares an anchor.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Declaration {
    /// `[project] name`: the project's root.
    Root,
    /// The anchor `plans`, which the tool constructs.
    Plans,
    /// A row of `[project] components`.
    ComponentRow {
        /// The row as the manifest writes it.
        written: String,
    },
    /// A `[locations.<name>]` table, keyed by the anchor's name.
    Location,
}

impl Anchor {
    /// Whether it is a Component: the root or a row of `[project] components`.
    pub(crate) fn is_component(&self) -> bool {
        matches!(
            self.declared,
            Declaration::Root | Declaration::ComponentRow { .. }
        )
    }

    /// Whether it is the anchor `plans` the tool constructs.
    pub(crate) fn tool_built(&self) -> bool {
        self.declared == Declaration::Plans
    }

    /// Whether it is the project's root.
    pub(crate) fn is_root(&self) -> bool {
        self.declared == Declaration::Root
    }

    /// `component` or `location`.
    pub(crate) fn kind(&self) -> &'static str {
        if self.is_component() {
            "component"
        } else {
            "location"
        }
    }

    /// Where the declaration sits, as a finding names it.
    fn declared_at(&self) -> String {
        match &self.declared {
            Declaration::Root => "[project] name".to_string(),
            Declaration::Plans => format!("the anchor `plans` the tool constructs at {PLANS_DIR}/"),
            // A refused row is shown as the manifest writes it, per
            // `design@knowledge-architect@printed-paths-with-slashes`, so the reader finds the row to edit; an
            // empty row is shown as the TOML string `""`, since an empty span shows the reader
            // nothing.
            Declaration::ComponentRow { written } => {
                let shown = if written.is_empty() { "\"\"" } else { written };
                format!("[project] components row `{shown}`")
            }
            Declaration::Location => keyed_table("locations", &self.name),
        }
    }

    /// How a finding names its place: its path, or the root.
    fn place(&self) -> String {
        if self.path.as_os_str().is_empty() {
            "the project root".to_string()
        } else {
            format!("`{}`", slashed(&self.path))
        }
    }

    /// What a finding tells the project to rename so that the anchor takes another name: the name
    /// comes from the project's name, a Component's directory, whose last segment it is, or a
    /// location's table key, so each is renamed where it is declared. The anchor `plans` the tool
    /// constructs is never refused by its name, so it is never named here.
    fn renamed(&self) -> String {
        if self.is_root() {
            "the project in [project] name".to_string()
        } else if self.is_component() {
            format!(
                "the directory `{}` and its row in [project] components",
                slashed(&self.path)
            )
        } else {
            format!("the table {}", self.declared_at())
        }
    }
}

/// The repair of a name that is no Component of the project.
fn name_a_component(root: &str) -> String {
    format!(
        "name a component as a reference does, `{root}` or the last segment of a row of \
         [project] components, or remove the name"
    )
}

/// The repair of `[project] checker-version`.
const PIN_ACTION: &str = "write the version of the checker the project runs, \"fixture\" in a \
                          mock project inside a library's directory, or \"self\" where the \
                          checker is built from this tree";

/// The repair of two registers at one directory.
const ONE_HOME_ONE_REGISTER: &str = "give each register a directory of its own; one home answers \
                                     for one register, and the other's references resolve to \
                                     nothing";

/// The repair of a register that declares sections or metadata it cannot hold.
const SECTIONS_ACTION: &str =
    "remove sections and metadata, or set shape to `file`, whose entries take them";

/// The repair of a heading register's level.
const LEVEL_ACTION: &str = "set level to the heading level of the entries, from 2 to 6";

/// The repair of a register that is no heading register and declares a level.
const LEVEL_OFF_ACTION: &str = "remove level, or set shape to `heading`";

impl ManifestFinding {
    /// The finding on the manifest as a whole.
    pub(crate) fn on_manifest(self) -> ModelFinding {
        Found::in_file(self, super::MANIFEST_NAME).into()
    }

    /// What is wrong, and what to do about it. No context changes them.
    pub fn texts(&self, _: &RenderContext) -> (String, String) {
        let registers = |name: &str| keyed_table("registers", name);
        let locations = |name: &str| keyed_table("locations", name);
        let (what, action): (String, String) = match self {
            ManifestFinding::AssembledInNamespace { path } => (
                format!(
                    "[changelog] assembled names `{}`, in the installer's namespace",
                    slashed(path)
                ),
                "name a path outside the installer's namespace: the install deletes a file it \
                 does not ship there"
                    .into(),
            ),
            ManifestFinding::PathRefused { list, path, why } => {
                let why = match why {
                    PathRefusal::ParentSegment => "spells a `..` segment",
                    PathRefusal::NotProjectRelative => "is not project-relative",
                };
                (
                    format!("`{}` in {list} {why}", path.display()),
                    "spell the path the way git lists it, relative to the manifest's directory \
                     with no `..` and no leading `/`; the row is acted on by nothing until then"
                        .into(),
                )
            }
            ManifestFinding::ComponentRefused {
                register,
                component,
                why,
            } => {
                let (why, action) = match why {
                    ComponentRefusal::NoComponent { root } => (
                        "which is no component of this project".to_string(),
                        name_a_component(root),
                    ),
                    ComponentRefusal::AtCarrierDir => (
                        format!(
                            "whose home would be the component's docs/ itself, with \
                             `dir = \"{CARRIER_DIR}\"`"
                        ),
                        "give the register a directory of its own, or remove the name and carry \
                         the register by a location, which keeps it at the location's own path"
                            .to_string(),
                    ),
                    ComponentRefusal::AtPlansDir => (
                        format!("whose home would be the plans directory {PLANS_DIR}/"),
                        "give the register another directory; the tool constructs the anchor \
                         `plans` at that one"
                            .to_string(),
                    ),
                    ComponentRefusal::DirTaken { other, dir } => (
                        format!("which keeps the {other} register at docs/{dir}/ already"),
                        format!(
                            "give the {register} register another directory; one directory \
                             answers for one register"
                        ),
                    ),
                };
                (
                    format!(
                        "{} names the component `{component}`, {why}",
                        registers(register)
                    ),
                    action,
                )
            }
            ManifestFinding::LocationUnknownRegister { location, register, .. }
                if super::Registers::is_legacy(register) => (
                    format!("{} names the retired register `{register}`", locations(location)),
                    "Remove this opt-in after migration, or enable legacy-records during the transition".into(),
                ),
            ManifestFinding::LocationUnknownRegister {
                location,
                register,
                known,
            } => (
                format!(
                    "{} carries `{register}`, which is no register",
                    locations(location)
                ),
                format!(
                    "declare it in {}, or name one of {}",
                    registers(register),
                    known.join(", ")
                ),
            ),
            ManifestFinding::LocationPlanRegister { location, register } => (
                format!(
                    "{} carries `{register}`, a plan register",
                    locations(location)
                ),
                format!(
                    "remove it from the row; the plan anchors, which the tool constructs under \
                     {PLANS_DIR}/, carry it alone"
                ),
            ),
            ManifestFinding::LocationRootRegister { location, register } => (
                format!(
                    "{} carries `{register}`, which the project's root alone carries",
                    locations(location)
                ),
                "remove it from the row; its entries go in the root's home of the register".into(),
            ),
            ManifestFinding::LocationRegistersShareDir {
                location,
                register,
                other,
                dir,
            } => (
                format!(
                    "{} carries the {register} and {other} registers at one directory, `{dir}`",
                    locations(location)
                ),
                ONE_HOME_ONE_REGISTER.into(),
            ),
            ManifestFinding::LocationRegisterBesideCarrier {
                location,
                carrier,
                register,
            } => (
                format!(
                    "{} carries the {carrier} register at its own path, and `{register}` besides",
                    locations(location)
                ),
                "declare another location for it; the location is the home of the register it \
                 carries at its own path, and every other home would sit inside that one"
                    .into(),
            ),
            ManifestFinding::UnspellableAnchorName { anchor } => {
                // Where the name comes from decides what is edited: the project's name is a key,
                // a component's is its directory's last segment, and a location's is its table's
                // key. A component row with no last segment, `.` or an empty string once
                // normalised, spells the root's path, and the root is a component already.
                let action = if anchor.is_root() {
                    "rename the project in [project] name, in letters, digits, `.`, `-` and `_`"
                } else if anchor.is_component() && anchor.name.is_empty() {
                    "delete the row; it spells the project's root, which is a component already"
                } else if anchor.is_component() {
                    "rename the directory and its row, its last segment in letters, digits, `.`, \
                     `-` and `_`"
                } else {
                    "rename the table, in letters, digits, `.`, `-` and `_`"
                };
                // The empty name is stated in words, since an empty span shows the reader
                // nothing, with why the declaration gives none: the project's name is empty, a
                // component row with no last segment spells the root's path, and a location's key
                // is empty.
                let what = if anchor.name.is_empty() {
                    let why = if anchor.is_root() {
                        "is empty"
                    } else if anchor.is_component() {
                        "spells the project's root"
                    } else {
                        "is an empty key"
                    };
                    format!(
                        "{} {why}, so it gives the anchor no name, which cannot be spelled in a \
                         reference",
                        anchor.declared_at()
                    )
                } else {
                    format!(
                        "{} gives the anchor the name `{}`, which cannot be spelled in a \
                         reference",
                        anchor.declared_at(),
                        anchor.name
                    )
                };
                (what, action.into())
            }
            ManifestFinding::ReservedAnchorName { anchor } => (
                format!(
                    "{} gives the anchor the reserved name `{}`",
                    anchor.declared_at(),
                    anchor.name
                ),
                format!(
                    "rename {}; this word is reserved by the tool",
                    anchor.renamed()
                ),
            ),
            ManifestFinding::KindAnchorName { anchor } => (
                format!(
                    "{} gives the anchor the name `{}`, which is the name of a kind",
                    anchor.declared_at(),
                    anchor.name
                ),
                format!(
                    "rename {}; a reference's first segment is read as a kind before an anchor, \
                     so an anchor of this name could not be told apart from the kind",
                    anchor.renamed()
                ),
            ),
            ManifestFinding::AnchorNameTaken { first, second } => (
                format!(
                    "`{}` names 2 anchors: {} and {}",
                    second.name,
                    first.place(),
                    second.place()
                ),
                format!(
                    "rename {} or {}; a reference names its anchor by that one word, so two of \
                     them cannot share it",
                    first.renamed(),
                    second.renamed()
                ),
            ),
            ManifestFinding::AnchorAtRoot { anchor } => (
                format!("{} names the project root", anchor.declared_at()),
                "give it a directory of its own, or name the root in the `components` of each \
                 register it carries; the root is a component, which carries the component \
                 registers and those attached to it"
                    .into(),
            ),
            ManifestFinding::AnchorsAtOnePath { path, outer, inner } => (
                format!(
                    "two anchors sit at `{}`: `{outer}`, `{inner}`",
                    slashed(path)
                ),
                "move one; the deepest anchor owns every document under its path, and at one \
                 path nothing decides which of the two that is"
                    .into(),
            ),
            ManifestFinding::ComponentInLocation {
                component,
                location,
            } => (
                format!("the component `{component}` sits inside the location `{location}`"),
                "move one out of the other; a location carries a subset of the registers and a \
                 component carries them all, so nesting gives one document two homes"
                    .into(),
            ),
            ManifestFinding::AnchorInHome {
                inner,
                register,
                home,
                outer,
            } => (
                format!(
                    "the {} `{}` sits inside the {register} register's directory `{}` of \
                     `{outer}`",
                    inner.kind(),
                    inner.name,
                    slashed(home)
                ),
                "move it out; the directory is the register's home in one shape and reserved \
                 in the other, and every file under the anchor would be read as an entry or a \
                 subdocument of it"
                    .into(),
            ),
            ManifestFinding::AnchorHoldsHomes {
                inner,
                registers,
                outer,
            } => (
                format!(
                    "the {} `{}` at `{}` holds the {} of `{outer}`",
                    inner.kind(),
                    inner.name,
                    slashed(&inner.path),
                    list_homes(registers)
                ),
                "move it out; the deepest anchor owns every document under its path, so each \
                 slug defined in those homes would be misplaced against an anchor that carries \
                 no such register"
                    .into(),
            ),
            ManifestFinding::UnprintableCommand { command } => (
                format!("[project] command {command:?} cannot be printed as one command"),
                "declare a non-empty command on one line, with no backtick".into(),
            ),
            ManifestFinding::BranchShasWithoutBase => (
                "[commits] refuse-branch-shas is on, and [project] base is absent: `commits` \
                 refuses the SHAs of the branch, merge-base(<base>, HEAD)..HEAD, and has no base"
                    .into(),
                "declare [project] base, the revision the project's branches merge into, such as \
                 \"origin/main\", named alike in every clone; or turn the option off"
                    .into(),
            ),
            ManifestFinding::UnusableBase { base } => (
                format!(
                    "[project] base {base:?} names no revision a command can hand git: it is \
                     empty, opens with `-` or holds whitespace"
                ),
                "declare the revision the project's branches merge into, such as \"origin/main\", \
                 or name a ref whose short name opens with `-` by its full name"
                    .into(),
            ),
            ManifestFinding::PinAbsent => (
                "[project] checker-version is absent".into(),
                PIN_ACTION.into(),
            ),
            ManifestFinding::PinNotAVersion { value } => (
                format!(
                    "[project] checker-version {value:?} is not a version, \"fixture\" or \"self\""
                ),
                PIN_ACTION.into(),
            ),
            ManifestFinding::UnknownHarness { harness } => (
                format!("[agents] harness `{harness}` is no harness this tool knows"),
                format!(
                    "list any combination of {}, or an empty list for no agent configuration",
                    HARNESSES.join(", ")
                ),
            ),
            ManifestFinding::HarnessKindRegister { name } => (
                format!(
                    "`{name}` is a kind of the agent harness, a skill, an agent or a section of \
                     the primer or of the root CLAUDE.md"
                ),
                "rename the register; a reference whose kind segment is this word names the \
                 harness's entity and never reaches the register"
                    .into(),
            ),
            ManifestFinding::ReservedKindRegister { name } if super::Registers::is_legacy(name) => {
                (
                    format!("The retired register name `{name}` remains reserved"),
                    "Choose a different name so that old citations keep their meaning".into(),
                )
            }
            ManifestFinding::ReservedKindRegister { name } => {
                let what = if matches!(name.as_str(), crate::entity::AREA | crate::entity::GROUP) { "a design collection" } else if name == REGISTER_KIND {
                    "a register's home"
                } else {
                    "a file or directory"
                };
                (
                    format!("`{name}` is the reserved kind of {what}"),
                    "rename the register; a reference whose kind segment is this word resolves \
                     against the tree and never reaches the register"
                        .into(),
                )
            }
            ManifestFinding::UnspellableRegisterName { name } => (
                format!("`{name}` cannot be spelled in a reference's kind segment"),
                "name it in lower-case words joined by hyphens; a register nothing can point \
                 at is one every pointer misses in silence"
                    .into(),
            ),
            ManifestFinding::ComponentRegisterAtCarrier { name } => (
                format!(
                    "the {name} register's directory `{CARRIER_DIR}` puts its home at each \
                     component's docs/, beside the component's other homes"
                ),
                "give the register a directory of its own, or scope it `opt-in` and declare a \
                 location that carries it at its own path"
                    .into(),
            ),
            ManifestFinding::UnspellableRegisterDir { name, dir } => (
                format!(
                    "the {name} register's directory `{dir}` is not one plain segment of \
                     lower-case letters and digits, in words joined by hyphens"
                ),
                "rename it in lower-case letters and digits, as words joined by hyphens".into(),
            ),
            ManifestFinding::RegisterHomeAtPlans { name, dir } => (
                format!(
                    "the {name} register's directory `{dir}` makes its home at the root \
                     {PLANS_DIR}/"
                ),
                "give the register another directory; the plans directory is the anchor \
                 `plans`, which the tool constructs, and one directory answers for one anchor"
                    .into(),
            ),
            ManifestFinding::RegistersShareDir {
                register,
                other,
                dir,
            } => (
                format!("the {register} and {other} registers share the home directory `{dir}`"),
                ONE_HOME_ONE_REGISTER.into(),
            ),
            ManifestFinding::CarriedRefused {
                register,
                carried,
                why,
            } => {
                let why = match why {
                    CarriedRefusal::NoRegister => "is no register",
                    CarriedRefusal::BuiltIn => "is a built-in register",
                    CarriedRefusal::ComponentScoped => "is carried by every component already",
                    CarriedRefusal::Directory => "is a directory register",
                };
                (
                    format!("{} carries `{carried}`, which {why}", registers(register)),
                    "name an `opt-in` register of the heading or file shape; each entry carries \
                     it at the entry's own directory"
                        .into(),
                )
            }
            ManifestFinding::CarriesTwo {
                register,
                first,
                extra,
            } => (
                format!(
                    "{} carries `{extra}` besides `{first}`",
                    registers(register)
                ),
                "name one register; an entry keeps what it carries at its own directory, and \
                 one directory answers for one register"
                    .into(),
            ),
            ManifestFinding::PlanRegisterDeclared { register } => (
                format!("{} declares a plan register", registers(register)),
                format!(
                    "delete the table; `{register}` is carried by the plan anchors alone, which \
                     the tool constructs under {PLANS_DIR}/ with a fixed layout"
                ),
            ),
            ManifestFinding::BuiltInSets { register, keys } => (
                format!(
                    "{} sets {} on a built-in register",
                    registers(register),
                    keys.join(", ")
                ),
                format!(
                    "remove {} from the table; a built-in register's storage is fixed, and a \
                     register stored otherwise is declared under a name of its own",
                    keys.join(", ")
                ),
            ),
            ManifestFinding::KindsOutsideIssue { register } => (
                format!(
                    "{} sets kinds, which only [registers.{ISSUE_REGISTER}] takes",
                    registers(register)
                ),
                "remove kinds from the table".into(),
            ),
            ManifestFinding::BadScope { register, scope } => (
                format!(
                    "{} declares scope {}; a declared register takes `component` or `opt-in`",
                    registers(register),
                    scope.as_deref().unwrap_or("nothing")
                ),
                "set scope to `component`, carried by every component, or to `opt-in`, carried \
                 by the components it names and the locations that name it"
                    .into(),
            ),
            ManifestFinding::AreaKindCollision { name } => (
                format!("`{name}` already names the areas of a subject register"),
                "choose a different register name".into(),
            ),
            ManifestFinding::DiscoveryCell { register, field } => (
                format!("{}.discovery.{field} needs a nonempty line of text", registers(register)),
                "supply one line without vertical bars, backticks or handbook directives".into(),
            ),
            ManifestFinding::SubjectFields { register } => (
                format!("{} declares fields outside the subject layout", registers(register)),
                "remove level, metadata and sections. Use level-two subjects and freely titled internal headings".into(),
            ),
            ManifestFinding::BadShape { register, shape } => (
                format!(
                    "{} declares shape {}; a declared register takes `subject`, `heading`, `file` or \
                     `directory`",
                    registers(register),
                    shape.as_deref().unwrap_or("nothing")
                ),
                "set shape to `subject`, `heading`, `file` or `directory`".into(),
            ),
            ManifestFinding::SectionsOnHeading { register } => (
                format!(
                    "{} declares sections or metadata on a heading register, which has neither",
                    registers(register)
                ),
                SECTIONS_ACTION.into(),
            ),
            ManifestFinding::SectionsOnDirectory { register } => (
                format!(
                    "{} declares sections or metadata on a directory register, whose entries \
                     are directories",
                    registers(register)
                ),
                SECTIONS_ACTION.into(),
            ),
            ManifestFinding::NoCarries { register } => (
                format!(
                    "{} declares no carries; a directory register names the registers each of \
                     its entries carries",
                    registers(register)
                ),
                "set carries to the registers each entry carries".into(),
            ),
            ManifestFinding::CarriesOnLeaf { register, shape } => (
                format!(
                    "{} declares carries on a {} register; only a directory register's entries \
                     carry registers",
                    registers(register),
                    if *shape == Shape::Subject { "subject" } else if *shape == Shape::Heading {
                        "heading"
                    } else {
                        "file"
                    }
                ),
                "remove carries, or set shape to `directory`".into(),
            ),
            ManifestFinding::ComponentsOnComponentScope { register } => (
                format!(
                    "{} names components, and its scope `component` makes every component \
                     carry it",
                    registers(register)
                ),
                "remove components, or set scope to `opt-in` to have only the components it \
                 names carry it"
                    .into(),
            ),
            ManifestFinding::LevelOutOfRange { register, level } => (
                format!(
                    "{} declares level {level}; a heading register's entries sit at a heading \
                     level from 2 to 6",
                    registers(register)
                ),
                LEVEL_ACTION.into(),
            ),
            ManifestFinding::NoLevel { register } => (
                format!(
                    "{} declares no level; a heading register declares the heading level its \
                     entries sit at, from 2 to 6",
                    registers(register)
                ),
                LEVEL_ACTION.into(),
            ),
            ManifestFinding::LevelOnDirectory { register } => (
                format!(
                    "{} declares a level on a directory register, whose entries are directories",
                    registers(register)
                ),
                LEVEL_OFF_ACTION.into(),
            ),
            ManifestFinding::LevelOnFile { register } => (
                format!(
                    "{} declares a level on a file register, whose entries are files",
                    registers(register)
                ),
                LEVEL_OFF_ACTION.into(),
            ),
            ManifestFinding::UnreadExtensionKey { key, table } => (
                if *table {
                    format!(
                        "[{}] is a table no extension of this binary reads",
                        toml_key(key)
                    )
                } else {
                    format!(
                        "`{}` is a top-level key no extension of this binary reads",
                        toml_key(key)
                    )
                },
                "delete it, or run the binary that registers the extension it belongs to; a \
                 declaration nothing reads looks like a check in force"
                    .into(),
            ),
            ManifestFinding::MissingExtensionTable { key } => (
                format!(
                    "[{}] is missing, and an extension this binary registers reads it",
                    toml_key(key)
                ),
                "declare it; a manifest cannot switch an extension off by leaving its table out"
                    .into(),
            ),
            ManifestFinding::ChangelogUnknownComponent { component, list } => {
                let list = match list {
                    ChangelogList::Components => "components".to_string(),
                    ChangelogList::CategoryComponents(category) => {
                        format!("category-components {category}")
                    }
                };
                (
                    format!("`{component}` in [changelog] {list} names no Component"),
                    "name a Component the manifest declares, by the basename of its directory or \
                     the project's name for the root; the name declares nothing until then"
                        .into(),
                )
            }
            ManifestFinding::BadCategory { category, why } => {
                let why = match why {
                    CategoryRefusal::Empty => "is empty",
                    CategoryRefusal::Padded => "opens or ends with white space",
                    CategoryRefusal::Separator => "holds a `,`, a `:` or a line break",
                    CategoryRefusal::Twice => "is declared twice",
                };
                (
                    format!("the category `{category}` in [changelog] categories {why}"),
                    "write each category once, as words with no `,`, `:` or line break; an entry \
                     of it is read as of no declared category until then"
                        .into(),
                )
            }
            ManifestFinding::UnclassedNoVersion { text } => (
                format!("`{text}` in [changelog] unclassed is no version"),
                "write the version as its heading writes it, three numbers joined by `.`".into(),
            ),
            ManifestFinding::UndeclaredRestrictedCategory { category } => (
                format!(
                    "[changelog.category-components] names `{category}`, which [changelog] \
                     categories does not declare"
                ),
                "declare the category in [changelog] categories, or remove its row; the row \
                 restricts nothing until then"
                    .into(),
            ),
            ManifestFinding::PreambleLineBreak { key, value } => {
                let (key, what) = match key {
                    PreambleKey::AssembledUrl => ("assembled-url", "URL"),
                    PreambleKey::Assembled => ("assembled", "path"),
                };
                (
                    format!("`{value}` in [changelog] {key} holds a line break"),
                    format!(
                        "write the {what} on one line; the preamble would read the text after \
                         the line break as a line of its own, and the key declares nothing until \
                         then"
                    ),
                )
            }
            ManifestFinding::AssembledAtRoot => (
                "[changelog] assembled names the project's root, which no file can be written at"
                    .into(),
                "name the file the assembled changelog is written to, or remove the key for \
                 `CHANGELOG.md` at the root"
                    .into(),
            ),
            ManifestFinding::RefusedGlob { text, level, why } => {
                let why = match why {
                    GlobRefusal::Empty => "is empty",
                    GlobRefusal::NotProjectRelative => "is not project-relative",
                    GlobRefusal::EmptySegment => "holds an empty segment",
                    GlobRefusal::DotSegment => "spells a `.` or a `..` segment",
                };
                (
                    format!("`{text}` in [walk.citation-free] {} {why}", level.key()),
                    "spell the glob the way git lists a path, relative to the manifest's \
                     directory, with no leading `/`, no `.` or `..` segment and no empty segment; \
                     the glob declares nothing until then"
                        .into(),
                )
            }
        };
        (what, action)
    }
}

/// `design home`, `design and goal homes`, `design, goal and issue homes`.
pub(super) fn list_homes(registers: &[impl AsRef<str>]) -> String {
    let names: Vec<&str> = registers.iter().map(AsRef::as_ref).collect();
    match names.as_slice() {
        [one] => format!("{one} home"),
        [head @ .., last] => format!("{} and {last} homes", head.join(", ")),
        [] => String::new(),
    }
}
