use super::*;

/// The anchor whose goals home holds `rel`, or `None` if no goals home does. The home is a single
/// file, or a directory with every file in it.
pub(super) fn goals_home_owner<'a>(rel: &Path, anchors: &'a Anchors) -> Option<&'a table::Anchor> {
    let owner = anchors.owning(rel);
    let home = anchors.home(owner, &Kind::new(GOAL_REGISTER))?;
    (rel == home.file || rel.starts_with(&home.dir)).then_some(owner)
}

/// The finding on a reference that a goals home may not cite, per
/// `design@check@goals-home-cites-only-goals-and-root-homes`.
///
/// `target` is its kind and its anchor. Pass `None` for a harness reference, which is always
/// refused. Whether the reference resolves is reported apart, except for a `path` or a `planned`
/// one, which `judge_part` does not resolve here.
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

/// Whether a goals home may cite this. It may cite any goal, and the home of a register at `owner`,
/// which is the root.
pub(super) fn admitted_in_goals_home(owner: &table::Anchor, kind: &str, anchor: &str) -> bool {
    kind == GOAL_REGISTER || (kind == table::REGISTER_KIND && anchor == owner.name)
}

/// The finding on a reference that the resolver refuses, like [`reported`]. In a goals home, its
/// repair must not propose a citation refused there.
///
/// `refused_here` says that the citation check refused the reference itself. Any repair that keeps
/// it would then fail again.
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

/// Whether the repair of `cause` keeps to what a goals home may cite, for a reference that it may.
///
/// A cause that is not listed gets the repair of the goals home. If you add one whose own repair
/// would serve there, list it.
fn names_an_admitted_form(cause: &resolve::Cause) -> bool {
    match cause {
        resolve::Cause::Undefined { .. }
        | resolve::Cause::NoRegister { .. }
        | resolve::Cause::Located { .. } => true,
        resolve::Cause::Suffixed(inner) => names_an_admitted_form(inner),
        _ => false,
    }
}

/// Whether the repair that `table::candidate` gives a malformed span is legal in a goals home. That
/// is so for a `goal` span, and for a register of the root written after an anchor.
///
/// Any other root register does not qualify as a kind. A malformed `work` span, for example, is
/// repaired with a working document's reference, which a goals home refuses.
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
