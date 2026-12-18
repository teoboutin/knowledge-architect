//! Judgement that remains with each participant in a record search.
use super::{Builtin, Condition, Purpose, Role};

pub(super) fn builtin(purpose: Purpose) -> Vec<Builtin> {
    use Condition::*;
    use Role::*;
    let occasion = match purpose {
        Purpose::Design => {
            "Supply the settled proposal, discussion evidence, subjects, affected files \
            or components and decisions relied on or likely to change. Keep \
            alternatives visible so a conflict can surface before deciding."
        }
        Purpose::Audit => {
            "Supply the milestone and slice or the spec, planned files and baseline. \
            Treat a doubted specification seed as a gap. Judge changed premises and \
            retain gaps and fit evidence."
        }
        Purpose::Intake => {
            "Supply the received files, clusters and single findings. Keep their \
            citations as seeds so proposed changes can be traced to evidence."
        }
    };
    let review = match purpose {
        Purpose::Intake => {
            "Start with clusters and single findings. Open original files on doubt. Keep \
            all intake citations as seeds."
        }
        _ => {
            "Read the work in full. Doubt seeds the work neither relies on nor may \
            change. Give each number, reference, reason and the still-relevant entries \
            reached only through it."
        }
    };
    vec![
        (Main, "scope", &[], occasion),
        (
            Main,
            "selection",
            &[],
            "Use the configured project methodology and its additions. External guidance \
            cannot silently replace them. Keep inputs stable through verification. \
            Check the independent seed review against the work. Make a missed entry a seed \
            if the work changes it. Otherwise pull it in alone. Keep relevant \
            neighbours of dropped seeds as pull-ins.",
        ),
        (
            Main,
            "verification",
            &[],
            "Check conclusions independently or delegate that check. Read entries \
            needing action whole. Inspect lighter verdicts for hidden demands and \
            reopen doubtful downgrades. Carry decisions, search evidence and outside \
            findings into the durable record. An unfinished reply, timeout or \
            cancellation keeps the worker's lease. Inspect the take, slot and \
            scratch, establish that its activity stopped, then release the take. \
            Continue with a fresh operation, never a replayed launch.",
        ),
        (
            Main,
            "routing",
            &[DecisionPending],
            "Resolve what the record settles. Take decisions reserved to the owner, \
            including irreversible actions, to the owner with alternatives and \
            consequences. Preserve the affected work while waiting.",
        ),
        (
            Main,
            "recheck",
            &[InputChanged],
            "Identify the affected selection and coverage. Repeat those checks against \
            current inputs before relying on them.",
        ),
        (SeedReviewer, "scope", &[], review),
        (
            SeedReviewer,
            "selection",
            &[],
            "Read the entire listing, recovering missing ranges. Judge only from listing \
            titles, triggers, re-entry points and firing clauses. Do not open the \
            entries. Consult planned file comments if needed. \
            Identify excluded entries that bear or might bear, including revived \
            alternatives and standing issues. Give the reference, reason and whether \
            the work changes it. Goals are already included. Return both seed doubts \
            and omissions, even if empty, and list outside findings separately.",
        ),
        (
            Searcher,
            "coverage",
            &[],
            "Read the work and every assigned entry with its context. Recover missing \
            ranges before grading. Read a title-only source or an omitted supplement \
            whole before relying on it. Grade each assigned identity once. Give context \
            and repeated entries no extra verdict. Use the assigned checkout, Git \
            history and project tools as the assignment needs. Leave shared refs, \
            configuration and other checkouts unchanged.",
        ),
        (
            Searcher,
            "verdicts",
            &[],
            "Use constrains for a relevant rule, guiding principle or premise. Use \
            respect when it limits the work and none \
            otherwise. Use conflicts for threatened goals (goal-setting) or other \
            reversals (check-reversal). For a conflict explain which choice, guidance or \
            premise to revisit. If evidence challenges a premise, identify its dependants. \
            A case outside its scope alone leaves it intact. Use brings-back for revived rejected designs \
            (new-argument-needed). Issues can be closes (close-with-the-work), touches \
            or worsens (respect or none), depends-on or trigger-met (rule-before-work). \
            Use fires with rule-before-work for a triggered tripwire. Use unrelated \
            with none when nothing bears, except for seeds and their citers. For those \
            use constrains with none and explain the seed connection.",
        ),
        (
            Searcher,
            "report",
            &[],
            "Follow the assigned report format. Name the affected subjects. Use a dash \
            only for unrelated or constrains with none. Quote at least eight contiguous \
            whole words of the entry verbatim, including markup, or all of a shorter \
            entry. Explain what meets the work or why the subjects differ. Resolve \
            doubts the evidence answers. Reserve owner-question for decisions only \
            the owner can take, with alternatives and consequences. Include \
            decisions with grounds and outside findings, even when empty. Flag strained \
            clusters. Report only work actually done.",
        ),
        (
            Searcher,
            "repair",
            &[ReportRejected],
            "Recheck diagnosed lines against their sources. Repair the whole report \
            without losing other findings. Passing syntax checks cannot establish \
            relevance.",
        ),
    ]
}
