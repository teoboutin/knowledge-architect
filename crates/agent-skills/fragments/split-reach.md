%% The rule on a split's reach, `design@agent-skills@split-reach-rule`, hosted by the development
%% skill and the code-shape reviewer, whose acts apply it whole, per
%% `design@agent-skills@shared-text-fragment`; the code-split scout, which proposes no cut, hosts
%% the module guidelines alone. Its one clause on Rust's visibility is admitted by
%% `design@agent-skills@language-fact-stated-where-relied-on`.
**A split keeps each item's reach, the code that can name it, and the path of each item named
outside the module.** Parts made child modules of the module keep every reach, since a child sees
every item restricted to its parent, the parent's private items included; parts made sibling modules
of the module see none of those items, so each one they share would be widened to the enclosing
module. A move changes a marker to keep an item's reach, such as `pub(super)` on an item moved from
the parent into a part, and keeps the path of an item moved into a part and named outside the module
by a re-export from the parent. Where a move widens a marker instead, as a `pub(crate)` added so
that the move builds does, a comment at the item states why the wider reach is safe: a departure
from this rule, argued at the code.
