use super::*;

/// The anchor whose goals home holds `rel`, or `None` where `rel` is in no goals home: the
/// home's single file, or any file under its directory shape, the `README.md` head included.
pub(super) fn goals_home_owner<'a>(rel: &Path, anchors: &'a Anchors) -> Option<&'a table::Anchor> {
    let owner = anchors.owning(rel);
    let home = anchors.home(owner, &Kind::new(GOAL_REGISTER))?;
    (rel == home.file || rel.starts_with(&home.dir)).then_some(owner)
}

/// The finding on a reference written in the goals home that is not a goal or a register's home
/// of the root, per `design@check@goals-home-cites-only-goals-and-root-homes`.
///
/// `target` is the reference's kind and the anchor it names, and `None` for a harness reference,
/// which names no anchor and is refused whatever it names. The project's root alone carries the
/// register `goal`, so the home's owner is the root, and a goal's reference, which names no anchor,
/// is read at it. A reference that resolves to nothing is reported apart, as its repair, so this
/// judges the anchor as written, except a `path` or a `planned` reference, which `judge_part` does
/// not resolve in a goals home and which gets this finding alone.
pub(super) fn goals_home_citation(
    rel: &Path,
    line: u32,
    span: &str,
    owner: &table::Anchor,
    target: Option<(&Kind, &str)>,
) -> Option<Finding> {
    if let Some((kind, anchor)) = target {
        if admitted_in_goals_home(owner, kind.name(), anchor) {
            return None;
        }
    }
    Some(at(
        ReferencesFinding::GoalsHomeCitation {
            span: span.to_string(),
            owner: owner.name.clone(),
            level: Default::default(),
        },
        rel,
        line,
    ))
}

/// Whether a reference of `kind` naming `anchor` may stand in the goals home `owner` keeps, the
/// root's: a goal, which every goal is of the root, or a register's home of the root.
pub(super) fn admitted_in_goals_home(owner: &table::Anchor, kind: &str, anchor: &str) -> bool {
    kind == GOAL_REGISTER || (kind == table::REGISTER_KIND && anchor == owner.name)
}

/// The finding at a site for a reference the resolver refuses, as [`reported`] writes it, except
/// in a goals home, where its repair is `GOALS_HOME_REPAIR` unless that would lose a repair the
/// citation check admits there, per `design@check@goals-home-cites-only-goals-and-root-homes`.
///
/// `refused_here` is whether the citation check refuses the reference itself: any repair that
/// keeps the reference then keeps a citation that check refuses. On an admitted one, a goal or a
/// register's home of the root, the causes [`names_an_admitted_form`] answers keep their repair.
/// Every other cause an admitted reference can meet names a form the goals home refuses: a plan
/// document for an item register, an entry for a register its entries carry, or another anchor
/// for a register the root does not carry.
pub(super) fn reported_in(
    cause: &resolve::Cause,
    rel: &Path,
    line: u32,
    span: &str,
    in_goals_home: bool,
    refused_here: bool,
) -> Finding {
    let goals_home = in_goals_home && (refused_here || !names_an_admitted_form(cause));
    unresolved(cause, rel, line, span, goals_home)
}

/// Whether the repair of `cause`, met by a reference the goals home admits, names that reference
/// or no form at all, so the goals home admits what it asks for: an undefined goal, defined in the
/// goals home; a register name the project does not know, repaired by naming one it does; a
/// reference that resolves once its line suffix or fragment is dropped, whose form keeps the
/// written kind and anchor; and a suffixed reference whose form without the suffix meets one of
/// the first two, whose repair adds the suffix's removal.
fn names_an_admitted_form(cause: &resolve::Cause) -> bool {
    match cause {
        resolve::Cause::Undefined { .. }
        | resolve::Cause::NoRegister { .. }
        | resolve::Cause::Located { .. } => true,
        resolve::Cause::Suffixed(inner) => names_an_admitted_form(inner),
        _ => false,
    }
}

/// Whether a malformed span's own repair names a form the goals home admits: the span's kind is
/// `goal`, or it is a `register` span naming a register the project's root alone carries after an
/// anchor. These are the two shapes `table::candidate` repairs with a form the goals home admits,
/// `goal@<id>` and `register@<register>`; every other malformed span is repaired with a form that
/// names an anchor, a harness kind or an entry of another register, all refused in a goals home.
///
/// The first branch names `goal` alone, not every root register: a malformed `principle` span is
/// repaired with `principle@<id>`, a principle, which a goals home refuses, per
/// `design@check@goals-home-cites-only-goals-and-root-homes`. The second keeps every root
/// register, since the home of each is a register's home of the root, which the goals home admits.
pub(super) fn names_a_goal_form(span: &str, anchors: &Anchors) -> bool {
    let Some((head, rest)) = span.split_once('@') else {
        return false;
    };
    let root_register = |name: &str| anchors.registers().is_root_register(name);
    head == GOAL_REGISTER
        || (head == table::REGISTER_KIND
            && rest
                .split_once('@')
                .is_some_and(|(_, id)| root_register(id)))
}
