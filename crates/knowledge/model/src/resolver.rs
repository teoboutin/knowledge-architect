//! Resolves a reference to what it names, or to the cause of its failure.
//!
//! [`table`] looks an entry up, [`path`] and [`planned`] look at the listing of the tree,
//! [`register`] asks which anchor carries a register and [`harness`] finds a skill, an agent or a
//! section. Each returns an [`Outcome`] and writes no finding, per `design@model@resolver-outcome`.
//! Which part of a broken reference its cause names, and what happens to a line number or a
//! fragment after the id, is explained in `design@model@an-unresolved-reference-is-reported`.
//! The causes and their texts are in resolver/cause.rs.
//!
//! [`path`] and [`planned`] read Git's answers about ignored paths from the tree they are given, so
//! [`ignore_queries`] has to ask about every path that they look up there.

use std::path::{Path, PathBuf};

use crate::entity::{self, Anchors, Candidate, Entities, Kind, Resolution, ESCAPE_ANCHOR};
use crate::finding::slashed;
use crate::manifest::{Scope, Shape, WORK_DIR, WORK_HEADING, WORK_REGISTER};
use crate::model::Model;
use crate::scan::Observation;

use crate::phases::TreeInputs;

mod cause;
pub use cause::{Cause, DocumentLink};

/// What a reference names, once it resolves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    /// An entry the entity table holds, of a table kind or a harness kind.
    Entity,
    /// A register's home under the anchor named, or every Component's under `*`. It may be
    /// missing. Whether it has to exist is for the check of the tree.
    Home,
    /// A path under a named anchor. Where the ignore rules cover it, the tree may not hold it.
    Path(PathBuf),
    /// The copies of a path under `*`, one per Component that carries it under the claimed kind.
    Carried(Vec<PathBuf>),
    /// A required document under `*`, which is accepted whether or not a Component carries it.
    Required,
    /// A path at the escape anchor, which this tree does not hold.
    Elsewhere,
    /// The path the work will create.
    Planned(PathBuf),
}

/// The path that a relative Markdown link written in `rel` names, or why no link may name it. The
/// path may not exist, and it is empty for the project's root.
///
/// `file_part` is the link's target without its fragment. A `..` may climb as far as the root, per
/// `design@check@links-are-navigation-rows`. In a working document it may climb as far as the
/// document's directory, per `design@model@plan-document-path-citation-refused`, and a link that
/// leaves it to come back is refused too.
///
/// # Errors
///
/// The link opens with a slash, holds a `.` segment or climbs too far.
pub fn link_target(rel: &Path, file_part: &str) -> Result<PathBuf, &'static str> {
    if file_part.starts_with('/') {
        return Err(LEADING_SLASH);
    }
    let document = crate::work::place(rel).map(|place| Path::new(WORK_DIR).join(place.name));
    let mut at = rel.parent().unwrap_or(Path::new("")).to_path_buf();
    for segment in file_part.split('/').filter(|s| !s.is_empty()) {
        match segment {
            "." => return Err(CURRENT_SEGMENT),
            ".." => {
                if document.as_ref() == Some(&at) {
                    return Err("it leaves the working document it is written in");
                }
                if !at.pop() {
                    return Err("it climbs above the root of the project");
                }
            }
            name => at.push(name),
        }
    }
    Ok(at)
}

/// What the resolver returns for a reference: its target, or the cause of its failure.
pub type Outcome = Result<Target, Cause>;

/// Resolves a reference of any kind but the harness kinds, which [`harness`] takes. One given here
/// is read as a table kind.
///
/// # Errors
///
/// Returns the [`Cause`] that [`planned`], [`path`], [`register`] or [`table`] gives for the
/// reference's kind.
pub fn reference(
    kind: &Kind,
    anchor: &str,
    id: &str,
    rel: &Path,
    anchors: &Anchors,
    entities: &Entities,
    tree: &TreeInputs,
) -> Outcome {
    if kind.is_planned() {
        return planned(rel, anchor, id, anchors, tree);
    }
    if kind.is_path() {
        path(rel, anchor, id, anchors, tree)
    } else if kind.is_register() {
        // `table` would refuse both: a register's home is no entry, and `*` is no anchor there.
        register(anchor, id, anchors)
    } else {
        table(kind, anchor, id, rel, anchors, entities)
    }
}

/// Judges a reference that fails as `written` again, without the line suffix or the fragment after
/// its id.
///
/// Nobody can define an entry whose id holds a line number, so the cause of the written form would
/// ask for the impossible. Where the reference resolves without the suffix, the repair is to drop
/// it. Where it still fails, the cause is the one met without the suffix, and its repair asks to
/// drop it too.
///
/// A written form that resolves is kept with its suffix, since a file's name may hold one and the
/// ignore rules may cover the path as written. A suffix with nothing before it names no target, so
/// the written outcome stands.
fn located(
    written: Outcome,
    kind: &str,
    anchor: &str,
    id: &str,
    again: impl FnOnce(&str) -> Outcome,
) -> Outcome {
    let (bare, suffix) = without_suffix(id);
    if written.is_ok() || !suffix || bare.trim_end_matches('/').is_empty() {
        return written;
    }
    match again(bare) {
        Ok(_) => Err(Cause::Located {
            form: entity::spelled(kind, anchor, bare),
        }),
        Err(inner) => Err(Cause::Suffixed(Box::new(inner))),
    }
}

/// Resolves a reference to an entry of a register, such as a `design` or a `goal`.
///
/// `rel` is the document that writes the reference. A heading of a working document resolves only
/// from a file of some working document.
///
/// # Errors
///
/// Returns the [`Cause`] for the first part that fails: an anchor nothing declares, an anchor
/// without that register, a heading of a working document cited from elsewhere, or an undefined id.
/// Where the id carries a line suffix or a fragment, the cause is [`Cause::Located`] or
/// [`Cause::Suffixed`].
pub fn table(
    kind: &Kind,
    anchor: &str,
    id: &str,
    rel: &Path,
    anchors: &Anchors,
    entities: &Entities,
) -> Outcome {
    let resolve = |id: &str| table_written(kind, anchor, id, rel, anchors, entities);
    located(resolve(id), kind.name(), anchor, id, resolve)
}

/// A reference to a table kind, its suffix read as part of the id.
fn table_written(
    kind: &Kind,
    anchor: &str,
    id: &str,
    rel: &Path,
    anchors: &Anchors,
    entities: &Entities,
) -> Outcome {
    match entities.resolve_from(anchors, kind, anchor, id, Some(rel)) {
        Resolution::Resolved => Ok(Target::Entity),
        Resolution::UnknownAnchor if kind.name() == WORK_HEADING => Err(Cause::NoWorkingDocument {
            document: anchor.to_string(),
        }),
        Resolution::UnknownAnchor => Err(Cause::TableUnknownAnchor {
            anchor: anchor.to_string(),
            listed: anchors.listed(),
        }),
        Resolution::AnchorLacksRegister { carriers } => Err(Cause::AnchorLacksKind {
            anchor: anchor.to_string(),
            kind: kind.to_string(),
            carriers: carriers.iter().map(|c| c.to_string()).collect(),
        }),
        Resolution::OutsideWork { form } => Err(Cause::OutsideWork {
            document: anchor.to_string(),
            form,
            slug: id.to_string(),
        }),
        Resolution::Undefined if kind.name() == WORK_REGISTER => Err(Cause::NoWorkingDocument {
            document: id.to_string(),
        }),
        Resolution::Undefined if kind.name() == WORK_HEADING => Err(Cause::UndefinedHeading {
            document: anchor.to_string(),
            slug: id.to_string(),
        }),
        Resolution::Undefined => {
            let register = anchors.registers().by_name(kind.name());
            Err(Cause::Undefined {
                anchor: anchor.to_string(),
                kind: kind.to_string(),
                id: id.to_string(),
                home: register
                    .map(|r| {
                        if r.dir == crate::manifest::CARRIER_DIR {
                            "home at its own directory".to_string()
                        } else {
                            format!("{} home", r.dir)
                        }
                    })
                    .unwrap_or_else(|| "register home".to_string()),
            })
        }
    }
}

/// Resolves a reference to a skill, an agent, a section of either, or a section of the primer or of
/// the root instructions.
///
/// Where a skill or an agent is missing, the cause names it and not the section, since its name is
/// what needs repair.
///
/// # Errors
///
/// Returns [`Cause::NoOwner`], [`Cause::NoOwnerSection`], [`Cause::NoNamed`] or
/// [`Cause::NoSection`] where nothing is defined under the reference. Where the id carries a line
/// suffix or a fragment, the cause is [`Cause::Located`] or [`Cause::Suffixed`].
pub fn harness(kind: &Kind, owner: &str, id: &str, entities: &Entities) -> Outcome {
    let resolve = |id: &str| harness_written(kind, owner, id, entities);
    located(resolve(id), kind.name(), owner, id, resolve)
}

/// A reference of a harness kind, its suffix read as part of the id.
fn harness_written(kind: &Kind, owner: &str, id: &str, entities: &Entities) -> Outcome {
    if entities.defines(kind, owner, id) {
        return Ok(Target::Entity);
    }
    Err(if !owner.is_empty() && !entities.defines(kind, "", owner) {
        Cause::NoOwner {
            kind: kind.to_string(),
            owner: owner.to_string(),
        }
    } else if !owner.is_empty() {
        Cause::NoOwnerSection {
            kind: kind.to_string(),
            owner: owner.to_string(),
            id: id.to_string(),
        }
    } else if kind.is_named() {
        Cause::NoNamed {
            kind: kind.to_string(),
            id: id.to_string(),
        }
    } else {
        Cause::NoSection {
            document: if kind.name() == entity::PRIMER_KIND {
                "the primer"
            } else {
                "the root CLAUDE.md"
            },
            id: id.to_string(),
        }
    })
}

/// Resolves a `register` reference to the home where an anchor keeps a register, whatever shape it
/// has, per `design@model@register-home-reference`.
///
/// `Ok` means that the manifest gives the register to that anchor. The home may be missing, and
/// whether it has to exist is for the check of the tree. A repair lists the anchors that carry the
/// register and not all of them, so that following it leads to no second refusal.
///
/// # Errors
///
/// Returns the [`Cause`] when there is no such register, or when the anchor is the escape, `*` for
/// a register that not every Component carries, unknown, a working document or one that does not
/// carry the register. Where the name carries a line suffix or a fragment, the cause is
/// [`Cause::Located`] or [`Cause::Suffixed`].
pub fn register(anchor: &str, id: &str, anchors: &Anchors) -> Outcome {
    let resolve = |id: &str| register_written(anchor, id, anchors);
    located(resolve(id), entity::REGISTER_KIND, anchor, id, resolve)
}

/// A `register` reference, its suffix read as part of the register's name.
fn register_written(anchor: &str, id: &str, anchors: &Anchors) -> Outcome {
    let registers = anchors.registers();
    // The headings of a working document have no home of their own to name.
    let named = registers.by_name(id).filter(|r| r.shape != Shape::Section);
    let Some(r) = named else {
        return Err(Cause::NoRegister {
            id: id.to_string(),
            homed: registers
                .all()
                .iter()
                .filter(|r| r.shape != Shape::Section)
                .map(|r| r.name.as_str())
                .collect::<Vec<_>>()
                .join(", "),
        });
    };
    // `*` resolves only for a register every component carries, so a repair offers it only then.
    let every = if r.scope == Scope::Component {
        ", or at `*` for every component's own home"
    } else {
        ""
    };
    let carriers = || {
        anchors
            .all()
            .iter()
            .filter(|a| !a.is_working_document && a.registers.iter().any(|n| n == id))
            .map(|a| a.name.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    };
    match anchor {
        ESCAPE_ANCHOR => Err(Cause::RegisterAtEscape {
            carriers: carriers(),
            every,
        }),
        entity::EVERY_ANCHOR if !r.components.is_empty() => Err(Cause::RegisterEveryAttached {
            id: id.to_string(),
            components: r.components.join(", "),
            carriers: carriers(),
        }),
        entity::EVERY_ANCHOR => {
            if r.scope != Scope::Component {
                Err(Cause::RegisterEveryNotAll {
                    id: id.to_string(),
                    carriers: carriers(),
                })
            } else {
                Ok(Target::Home)
            }
        }
        name => match anchors.by_name(name) {
            None => Err(Cause::RegisterUnknownAnchor {
                name: name.to_string(),
                carriers: carriers(),
                every,
            }),
            Some(a) if a.is_working_document => Err(Cause::RegisterAtDocument {
                name: name.to_string(),
                form: entity::spelled(WORK_REGISTER, "", name),
            }),
            Some(a) if !a.registers.iter().any(|n| n == id) => Err(Cause::RegisterNotCarried {
                name: name.to_string(),
                id: id.to_string(),
                carriers: carriers(),
                registers: a.registers.join(", "),
            }),
            Some(_) => Ok(Target::Home),
        },
    }
}

/// Splits `path` from the line number, `:12` or `:3-9`, or the fragment, `#a-heading`, after it,
/// and says whether there was one.
///
/// The lint on unanchored paths also asks for a file extension before the suffix and a letter after
/// the `#`, to tell a pointer from another tool's notation. A reference with an anchor is a pointer
/// whatever follows its id, so neither is asked here.
pub(crate) fn without_suffix(path: &str) -> (&str, bool) {
    // A fragment is tried first and again last, so that a path carrying both loses both, in either
    // order. An empty suffix or an open range is none.
    fn fragment(p: &str) -> Option<usize> {
        let (head, frag) = p.rsplit_once('#')?;
        let ok = !frag.is_empty()
            && frag
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        ok.then_some(head.len())
    }
    fn line(p: &str) -> Option<usize> {
        let (head, num) = p.rsplit_once(':')?;
        let digits = |t: &str| !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit());
        let ok = match num.split_once('-') {
            Some((a, b)) => digits(a) && digits(b),
            None => digits(num),
        };
        ok.then_some(head.len())
    }
    let mut bare = path;
    for strip in [fragment, line, fragment] {
        if let Some(end) = strip(bare) {
            bare = &bare[..end];
        }
    }
    (bare, bare.len() != path.len())
}

const LEADING_SLASH: &str = "a leading slash is outside the project's namespace";
const CURRENT_SEGMENT: &str = "an explicit-current segment adds nothing and survives no move";

/// Why the shape of a path is refused before anything is looked up, or `None` for a plain relative
/// path.
///
/// What a `..` or a `.` segment names depends on where the reference is written, so it breaks when
/// that file moves.
fn refused(path: &str) -> Option<&'static str> {
    if path.starts_with('/') {
        return Some(LEADING_SLASH);
    }
    if path.split('/').any(|s| s == "..") {
        return Some("an upward segment is anchored at the wrong place by definition");
    }
    if path.split('/').any(|s| s == ".") {
        return Some(CURRENT_SEGMENT);
    }
    None
}

/// Where the path of an escaped reference resolves in this tree after all, as a project-relative
/// path.
///
/// Its line suffix or fragment is ignored. It is read from the root, from each anchor's directory
/// and from the directory of `rel`, the document that writes it. A path opening with `.` or `..` is
/// read from that document first, and any other with a leading slash from the root alone. The first
/// that the listing holds is the answer.
fn resolved_here(path: &str, rel: &Path, anchors: &Anchors, tree: &TreeInputs) -> Option<PathBuf> {
    let (bare, _) = without_suffix(path);
    let segments: Vec<&str> = bare.split('/').filter(|s| !s.is_empty()).collect();
    // A path left with no name, such as `:12`, `/`, `.` or `d/..`, would stop on a base directory,
    // and the repair would name a pointer nobody meant. A `..` takes back the name before it. A
    // path that climbs and then names something is judged as any other, per
    // `design@model@escape-anchor-elsewhere`.
    let mut named = 0usize;
    for segment in &segments {
        match *segment {
            "." => {}
            ".." => named = named.saturating_sub(1),
            _ => named += 1,
        }
    }
    if named == 0 {
        return None;
    }
    // Like a relative Markdown path, so that the repair names the file its writer meant and not one
    // of another anchor.
    let document = rel.parent().unwrap_or(Path::new(""));
    let dotted = matches!(segments.first(), Some(&".") | Some(&".."));
    let mut bases: Vec<&Path> = if dotted { vec![document] } else { Vec::new() };
    bases.push(Path::new(""));
    if !bare.starts_with('/') {
        bases.extend(anchors.all().iter().map(|a| a.path.as_path()));
        if !dotted {
            bases.push(document);
        }
    }
    bases.into_iter().find_map(|base| {
        let mut at = base.to_path_buf();
        for segment in &segments {
            match *segment {
                "." => {}
                ".." => {
                    if !at.pop() {
                        return None;
                    }
                }
                name => at.push(name),
            }
        }
        (!at.as_os_str().is_empty() && tree.present.contains(&at)).then_some(at)
    })
}

/// Resolves a `path` reference against the listing of the tree.
///
/// `rel` is the document that writes the reference. It matters at the escape anchor, where a path
/// can be relative to it. A target that the ignore rules cover resolves without being looked for,
/// so `tree.ignored` has to hold Git's answers to [`ignore_queries`].
///
/// # Errors
///
/// Returns the [`Cause`] where the reference is refused:
///
/// - At the escape anchor, when this tree holds the target.
/// - At `*`, when the shape is refused, the path is a register's home or no Component holds it with
///   the claimed kind.
/// - At a named anchor, when the anchor is unknown or a working document, the shape is refused, the
///   target belongs to a working document, is a register's home or lies inside a deeper anchor, or
///   no ignore rule covers it and it is missing or of the other kind.
///
/// Where the path carries a line suffix or a fragment, the cause is [`Cause::Located`] or
/// [`Cause::Suffixed`].
pub fn path(rel: &Path, anchor: &str, path: &str, anchors: &Anchors, tree: &TreeInputs) -> Outcome {
    let resolve = |path: &str| path_written(rel, anchor, path, anchors, tree);
    located(resolve(path), entity::PATH_KIND, anchor, path, resolve)
}

/// A `path` reference, its suffix read as part of the path.
fn path_written(
    rel: &Path,
    anchor: &str,
    path: &str,
    anchors: &Anchors,
    tree: &TreeInputs,
) -> Outcome {
    // The trailing slash is the writer's claim about the target's kind; the lookup drops it.
    let claims_dir = path.ends_with('/');
    let trimmed = path.trim_end_matches('/');
    match anchor {
        ESCAPE_ANCHOR => {
            // Nothing is asserted of a foreign path, not even its shape. A path that resolves here
            // is a reference to this project, though, and the escape would silence its finding. It
            // has to be read from every place that `names_this_tree` of
            // `path@check@src/check/references/paths.rs` reads a bare path from, the document's
            // own directory included. Otherwise a file could pass here and be reported when bare.
            let Some(target) = resolved_here(trimmed, rel, anchors, tree) else {
                return Ok(Target::Elsewhere);
            };
            // The next run would report a `path` to a home, so the repair names the `register`
            // form.
            if let Some((keeper, r)) = anchors.home_target(&target) {
                return Err(Cause::HomeByPath {
                    anchor: keeper.name.to_string(),
                    register: r.name.to_string(),
                });
            }
            // A working document is cited whole, never by a path.
            let form = match document_form(&target) {
                Some(form) => form,
                None => {
                    // The deepest anchor above the target that can hold a path, per
                    // `design@check@deepest-anchor-wins`. A working document cannot, and an
                    // anchor's own directory is named from the anchor above it.
                    let mut owner = anchors.owning(&target);
                    while owner.is_working_document
                        || (owner.path == target && !target.as_os_str().is_empty())
                    {
                        owner = anchors.owning(owner.path.parent().unwrap_or(Path::new("")));
                    }
                    let under = target.strip_prefix(&owner.path).unwrap_or(&target);
                    let slash = if tree.directories.contains(&target) {
                        "/"
                    } else {
                        ""
                    };
                    format!("path@{}@{}{slash}", owner.name, slashed(under))
                }
            };
            Err(Cause::ResolvesHere { form })
        }
        entity::EVERY_ANCHOR => {
            if let Some(why) = refused(path) {
                return Err(Cause::EveryRefused { why });
            }
            // Asked before the kind and the presence of the target. Either shape of a home names
            // the same register, and the manifest says which paths are homes.
            if let Some(r) = anchors.generic_home_target(trimmed) {
                // A register attached to some Components has no form under `*`, so each home is
                // named at its own Component. The root has the only home of its own registers.
                let anchor = match r.scope {
                    Scope::OptIn => {
                        return Err(Cause::AttachedHomesByPath {
                            register: r.name.to_string(),
                            components: r.components.join(", "),
                        })
                    }
                    Scope::Root => anchors.root_name(),
                    Scope::Component => entity::EVERY_ANCHOR,
                };
                return Err(Cause::HomeByPath {
                    anchor: anchor.to_string(),
                    register: r.name.to_string(),
                });
            }
            // Accepted whether or not any Component carries the file yet. All these names are
            // files, since a register's home was answered above, so a trailing slash is refused.
            if let Some(required_dir) = anchors.required_kind(trimmed) {
                return if claims_dir != required_dir {
                    Err(Cause::RequiredKind)
                } else {
                    Ok(Target::Required)
                };
            }
            // Anything else has to be some Component's own copy. A path that reaches into a nested
            // anchor would evade the rule of the deepest anchor. An ignored copy would make the
            // verdict depend on what this machine has built. Locations and working documents are no
            // Components, per `design@model@generic-anchor-names-every-component-copy`. Presence
            // and kind are asked apart, so that a copy of the other kind gets the repair of the
            // slash.
            let carried: Vec<PathBuf> = anchors
                .all()
                .iter()
                .filter(|a| a.is_component)
                .map(|a| (a, a.path.join(trimmed)))
                .filter(|(a, t)| {
                    anchors.owning(t).path == a.path
                        && !tree.ignores(t, claims_dir)
                        && tree.present.contains(t)
                })
                .map(|(_, t)| t)
                .collect();
            if carried.is_empty() {
                Err(Cause::InNoComponent)
            } else {
                let of_the_kind: Vec<PathBuf> = carried
                    .iter()
                    .filter(|t| claims_dir == tree.directories.contains(*t))
                    .cloned()
                    .collect();
                if of_the_kind.is_empty() {
                    Err(if tree.directories.contains(&carried[0]) {
                        Cause::ClaimsFile
                    } else {
                        Cause::ClaimsDirectory
                    })
                } else {
                    Ok(Target::Carried(of_the_kind))
                }
            }
        }
        name => {
            let target = anchored_target(name, path, anchors, false)?;
            assert_target(&target, claims_dir, tree)?;
            Ok(Target::Path(target))
        }
    }
}

/// The target of a `path` or `planned` reference at a named anchor.
///
/// Both kinds follow these rules, except that a planned path to a register's home passes.
/// [`converted`] names its `register` form once the home exists.
fn anchored_target(
    name: &str,
    path: &str,
    anchors: &Anchors,
    planned: bool,
) -> Result<PathBuf, Cause> {
    let trimmed = path.trim_end_matches('/');
    let Some(a) = anchors.by_name(name) else {
        // A planned path sits at a declared anchor, so its cause offers no reserved word.
        let names = anchors.listed();
        let name = name.to_string();
        return Err(if planned {
            Cause::PlannedUnknownAnchor { name, names }
        } else {
            Cause::PathUnknownAnchor { name, names }
        });
    };
    // A link to a planned file would dangle, and a refused shape names no file. Whether the target
    // of a `path` exists is left to the check of the link.
    let link = || {
        let (bare, _) = without_suffix(path);
        let file = bare.trim_end_matches('/');
        (!planned && refused(bare).is_none() && !file.is_empty()).then(|| DocumentLink {
            target: a.path.join(file),
            claims_dir: bare.ends_with('/'),
        })
    };
    if a.is_working_document {
        return Err(Cause::AtDocument {
            name: name.to_string(),
            link: link(),
        });
    }
    // Judged as written, since a lone `/` trims to nothing and would resolve to the anchor's own
    // directory.
    if let Some(why) = refused(path) {
        return Err(Cause::Refused { why });
    }
    // A suffix alone would be read as a file of that name, and a planned one would then resolve.
    let (bare, suffix) = without_suffix(path);
    if suffix && bare.trim_end_matches('/').is_empty() {
        return Err(Cause::Refused {
            why: "a line number or a fragment alone names no path",
        });
    }
    let target = a.path.join(trimmed);
    // Before the rule of the deepest anchor, whose repair would lead to this refusal.
    if let Some(form) = document_form(&target) {
        return Err(Cause::DocumentByPath { form, link: link() });
    }
    // Before that rule too, since this cause already names the anchor that keeps the home.
    if !planned {
        if let Some((keeper, r)) = anchors.home_target(&target) {
            return Err(Cause::HomeByPath {
                anchor: keeper.name.to_string(),
                register: r.name.to_string(),
            });
        }
    }
    // A reference reaching inside another anchor breaks when that anchor moves. The anchor's own
    // directory is no target inside it: no path under its own name spells it, so an anchor above
    // has to.
    let owner = anchors.owning(&target);
    if owner.path != a.path && target != owner.path {
        return Err(Cause::InsideDeeperAnchor {
            owner: owner.name.to_string(),
        });
    }
    Ok(target)
}

/// Resolves a `planned` reference, a path that the work will create, per
/// `design@model@planned-path-form`.
///
/// It is legal in docs/work/ alone, follows the rules of a `path` reference at a named anchor and
/// fails once its target exists.
///
/// # Errors
///
/// Outside docs/work/, always [`Cause::PlannedOutsideWork`], whatever else is wrong. It carries the
/// form of a target that exists, so that the writer is not sent to a working document whose work is
/// done, and is wrapped in [`Cause::Suffixed`] where the target exists without its suffix.
///
/// Inside, the refusals of [`planned_target`], [`Cause::NowExists`] for a target that exists and
/// that no ignore rule covers, [`Cause::PointsIntoExisting`] for a suffix after a file that exists,
/// and [`Cause::Located`] or [`Cause::Suffixed`] for another suffix.
pub fn planned(
    rel: &Path,
    anchor: &str,
    path: &str,
    anchors: &Anchors,
    tree: &TreeInputs,
) -> Outcome {
    let inside = planned_in_work(anchor, path, anchors, tree);
    if in_work_directory(rel) {
        return inside;
    }
    Err(match inside {
        Err(Cause::NowExists { form, .. }) => Cause::PlannedOutsideWork { form: Some(form) },
        Err(Cause::PointsIntoExisting { form, .. }) => {
            Cause::Suffixed(Box::new(Cause::PlannedOutsideWork { form: Some(form) }))
        }
        _ => Cause::PlannedOutsideWork { form: None },
    })
}

/// A `planned` reference judged as a working document writes it.
///
/// The path is tried without its suffix first, since `a.rs:3` would pass as a file still to create
/// although `a.rs` exists. Where nothing exists without the suffix, a written form that resolves is
/// kept, and so is one whose file exists under the whole name. Any other refusal gives way to what
/// the path without its suffix meets.
fn planned_in_work(anchor: &str, path: &str, anchors: &Anchors, tree: &TreeInputs) -> Outcome {
    let (bare, suffix) = without_suffix(path);
    if suffix && !bare.trim_end_matches('/').is_empty() {
        let again = planned_written(anchor, bare, anchors, tree);
        if let Err(Cause::NowExists { form, .. }) = again {
            return Err(Cause::PointsIntoExisting {
                file: bare.to_string(),
                form,
            });
        }
        return match planned_written(anchor, path, anchors, tree) {
            written @ (Ok(_) | Err(Cause::NowExists { .. })) => written,
            Err(_) => Err(match again {
                Ok(_) => Cause::Located {
                    form: entity::spelled(entity::PLANNED_KIND, anchor, bare),
                },
                Err(inner) => Cause::Suffixed(Box::new(inner)),
            }),
        };
    }
    planned_written(anchor, path, anchors, tree)
}

/// A `planned` reference in a working document, its suffix read as part of the path.
fn planned_written(anchor: &str, path: &str, anchors: &Anchors, tree: &TreeInputs) -> Outcome {
    let claims_dir = path.ends_with('/');
    let target = planned_target(anchor, path, anchors)?;
    if tree.ignores(&target, claims_dir) {
        return Ok(Target::Planned(target));
    }
    if tree.present.contains(&target) {
        // The slash of the target's own kind, so that applying the repair raises no finding about
        // it.
        let slash = if tree.directories.contains(&target) {
            "/"
        } else {
            ""
        };
        let trimmed = path.trim_end_matches('/');
        let form = converted(anchors, anchor, &target, &format!("{trimmed}{slash}"));
        return Err(Cause::NowExists { target, form });
    }
    Ok(Target::Planned(target))
}

/// The form a planned path takes once its target exists. A register's home cannot be cited by a
/// path, per `design@model@path-to-a-home-is-reported`.
fn converted(anchors: &Anchors, anchor: &str, target: &Path, path: &str) -> String {
    match anchors.home_target(Path::new(
        target.to_str().unwrap_or("").trim_end_matches('/'),
    )) {
        Some((keeper, r)) => {
            crate::entity::spelled(crate::entity::REGISTER_KIND, &keeper.name, &r.name)
        }
        None => format!("path@{anchor}@{path}"),
    }
}

/// The target of a planned reference, or the cause that refuses it, before asking whether it
/// exists. `show` calls this too, so that both refuse the same references.
///
/// # Errors
///
/// Returns the [`Cause`] when the anchor is `*`, the escape, unknown or a working document, when
/// the shape of the path is refused or it is a suffix alone, and when the target belongs to a
/// working document or lies inside a deeper anchor.
pub fn planned_target(anchor: &str, path: &str, anchors: &Anchors) -> Result<PathBuf, Cause> {
    if anchor == ESCAPE_ANCHOR || anchor == entity::EVERY_ANCHOR {
        return Err(Cause::PlannedAtReserved {
            anchor: anchor.to_string(),
        });
    }
    anchored_target(anchor, path, anchors, true)
}

/// Whether a file lies in docs/work/, where a planned path is legal.
pub fn in_work_directory(rel: &Path) -> bool {
    rel.starts_with(WORK_DIR)
}

/// The citation, `work@<id>`, of the working document whose directory is or holds `target`, or
/// `None` where none is there.
///
/// Only the position counts, so a path to a deleted document gets the same repair. A document
/// written as one file, `docs/work/<id>.md`, has to become a directory, so its form has no suffix.
/// Files of `material/` belong to their document. The `README.md` and the retired `index.md` of
/// docs/work/ belong to none and are cited by path.
pub fn document_form(target: &Path) -> Option<String> {
    let name = crate::work::place(target)?.name;
    let id = name.strip_suffix(".md").unwrap_or(name);
    Some(entity::spelled(WORK_REGISTER, "", id))
}

/// Checks that one resolved target exists and has the claimed kind, unless the ignore rules cover
/// it, per `design@model@ignored-targets-are-not-asserted`.
///
/// `tree.ignored` holds Git's answers to [`ignore_queries`]. A target which that function did not
/// gather reads as not ignored.
///
/// # Errors
///
/// Where no ignore rule covers the target: [`Cause::Missing`] when the tree does not hold it,
/// [`Cause::ClaimsDirectory`] when it is a file claimed as a directory, and [`Cause::ClaimsFile`]
/// when it is a directory claimed as a file.
pub fn assert_target(target: &Path, claims_dir: bool, tree: &TreeInputs) -> Result<(), Cause> {
    if tree.ignores(target, claims_dir) {
        return Ok(());
    }
    // The tree lists every directory but the root, which a link can name.
    let is_root = target.as_os_str().is_empty();
    if !is_root && !tree.present.contains(target) {
        return Err(Cause::Missing {
            target: target.to_path_buf(),
        });
    }
    let is_dir = is_root || tree.directories.contains(target);
    if claims_dir && !is_dir {
        Err(Cause::ClaimsDirectory)
    } else if !claims_dir && is_dir {
        Err(Cause::ClaimsFile)
    } else {
        Ok(())
    }
}

/// Whether relative Markdown links are legal in this file: a `README.md`, an `index.md`, or a file
/// of a working document outside its `material/`.
///
/// Elsewhere a link is reported, and prose uses a backticked reference.
pub fn is_navigation(rel: &Path) -> bool {
    rel.file_name()
        .is_some_and(|n| n == "README.md" || n == "index.md")
        || crate::work::place(rel).is_some_and(|p| !p.material)
}

/// Whether a link target has a colon before any slash, which is read as the end of a URI scheme.
///
/// A file whose name holds a colon is taken for one too, so nothing checks its link.
pub fn has_scheme(target: &str) -> bool {
    target
        .split('/')
        .next()
        .is_some_and(|head| head.contains(':'))
}

/// Every spelling that a path reference or a link of this model asks the ignore rules about.
///
/// This crate spawns nothing here, per `design@check@model-then-checks`. The caller passes the
/// spellings to one `git check-ignore` and hands the answers back in `TreeInputs::ignored`.
///
/// Code that looks a new path up in those answers has to have it gathered here. A spelling that is
/// missing reads as not ignored. A generated file is then reported as missing, or, under `*`, a
/// built copy counts as a Component's own and hides a finding.
/// `an_ignored_target_is_exempt_in_every_arm_the_collector_gathers` compares this list with the
/// check for a `path` at an anchor, a `path` under `*` and a link, but not for a `planned` path.
pub fn ignore_queries(model: &Model, anchors: &Anchors) -> Vec<String> {
    let mut out = Vec::new();
    let mut ask = |target: &Path, claims_dir: bool| {
        // A link can name the project's root, which no rule ignores. Its spelling would be `/`.
        if target.as_os_str().is_empty() {
            return;
        }
        out.push(crate::git::ignore_query(target, claims_dir));
        // `TreeInputs::ignores` looks for the spelling with a slash too.
        if !claims_dir {
            out.push(crate::git::ignore_query(target, true));
        }
    };
    for doc in model.documents() {
        let nav = is_navigation(&doc.rel);
        for l in &doc.observations {
            match &l.what {
                Observation::Span(span) => {
                    let Candidate::Reference { kind, anchor, id } =
                        entity::candidate(span, anchors)
                    else {
                        continue;
                    };
                    if !kind.takes_a_path() {
                        continue;
                    }
                    // A refused shape is reported without asking. It must not reach Git, which
                    // fails the whole batch over one path outside the repository.
                    if refused(id).is_some() {
                        continue;
                    }
                    // `located` and `planned` judge a suffixed path again without its suffix, so
                    // both spellings ask. The second is tested too, since `..#a` is no upward
                    // segment and `..` is.
                    let (bare, suffix) = without_suffix(id);
                    let spellings: &[&str] = if suffix
                        && !bare.trim_end_matches('/').is_empty()
                        && refused(bare).is_none()
                    {
                        &[id, bare]
                    } else {
                        &[id]
                    };
                    for id in spellings {
                        let claims_dir = id.ends_with('/');
                        let trimmed = id.trim_end_matches('/');
                        match anchor {
                            ESCAPE_ANCHOR => {}
                            entity::EVERY_ANCHOR => {
                                for a in anchors.all() {
                                    ask(&a.path.join(trimmed), claims_dir);
                                }
                            }
                            name => {
                                if let Some(a) = anchors.by_name(name) {
                                    ask(&a.path.join(trimmed), claims_dir);
                                }
                            }
                        }
                    }
                }
                // Keep these conditions in step with `link` of
                // `path@check@src/check/references/paths.rs` and its caller, which look at the
                // ignore rules for the same links.
                Observation::Link(target)
                    if doc.is_markdown() && nav && !anchors.handbook_source(&doc.rel) =>
                {
                    if target.starts_with('#') {
                        continue;
                    }
                    let file_part = target.split('#').next().unwrap_or(target);
                    if has_scheme(file_part) {
                        continue;
                    }
                    if let Ok(resolved) = link_target(&doc.rel, file_part) {
                        ask(&resolved, file_part.ends_with('/'));
                    }
                }
                _ => {}
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

#[cfg(test)]
mod tests;
