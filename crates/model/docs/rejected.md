# Rejected designs — model

The designs the Component model did not keep, each with the reason it was not kept. Each is cited by the
design heads of `register@model@design` whose argument covers it. An entry stays `live` while its reason
holds, and is marked `void` when it no longer does.

### A hand-rolled gitignore matcher reading the root file alone, with the walk pruning what it covered `##hand-rolled-gitignore-matcher`

`live`. It needed no `git` on the path and no process per run, and its supported subset was chosen
against thaum's own file. It loses on three counts, each measured against the tree rather than
argued: a tracked live document left the walk AND the inverse assertion when one root ignore line
matched its bare name at any depth, reproduced with a one-line `.gitignore` over a copy of
`path@testing@tests/projects/minimal/` and recorded as a defect before the reversal; a nested
`.gitignore` was not honoured at all, so a project needing one had to declare the path in the
manifest; and every pattern the matcher could not honour — a negation, `**`, `?`, a character class
— had to be refused by name, because dropping an ignore rule makes the walk read more than it should
and dropping a negation makes it read less, and both are silent. Git answers all three by
construction, and the walked-file count over thaum's tree was identical under the two.

### `#` as the reference separator, the incumbent of `` `<component>#<slug>` `` `##hash-reference-separator`

`live`. `design@model@an-entity-belongs-to-its-anchor` fixes the separator `@`. It costs no migration
of the slug references. It loses on collision: `#` is a Rust attribute opener and a markdown heading
marker, both of which sit inside code spans in thaum's tree, and `:` — the other candidate — is a
Rust path separator; `@` meets almost nothing in Rust and only email addresses in prose, which never
sit in backticks here. It entered the tree with the first migration to qualified references,
carrying no argument of its own.

### `*` read under `register` as every anchor that carries the register, so that the goals home with `*` as its anchor names the root's `##star-names-every-carrier-of-a-register`

`live`. It keeps the form the shipped text wrote resolving, and
adds no reserved word. It loses at the owner's fork, which no goal ranks. The costs weighed at that fork: `*` would read as every Component under `path` and as every
carrier under `register`, two readings of one word, and a goal would still be cited with an anchor
that each project spells with its own name.

### A reserved anchor word for the project's root, so that `register@<word>@goal` and `goal@<word>@<id>` resolve in every project `##reserved-word-for-the-root`

`live`. It names the root in every project and would give a root path a checked form too. It loses
at the owner's fork, which no goal ranks, and on a measured cost besides: `is_anchor_word` of
`path@model@src/entity.rs` covers every reserved word, so every backticked span of that word
before an `@`, as a login `root@<host>`, would be a finding in every project; and a Component or a
project named by the word would be refused. The loss covers register references only: a reserved
word for a root path stays open in
`issue@agent-skills@pointers-written-bare-to-clear-a-finding-reach-no-check`.

### The plan registers cited with no anchor, a milestone by its kind and its id alone, and the home of `spec` or `milestone` by the register alone `##plan-register-references-have-no-anchor`

`live`. It extends the form with no anchor to the registers of the anchor `plans`. It loses at a
fork: the plan registers' anchor kept over dropping it for `milestone` alone and over `spec@<id>`
beside `spec@<milestone>@<slice>`, which no goal ranks: the owner's ranking. The costs weighed
at that fork: `spec` has two carriers, `plans` and each milestone, so a spec cited by its id alone
would read the anchor from the segment count within one kind, the special case the form with no
anchor refuses.

### A kind of its own for a section, as `section@<skill>@<slug>` `##section-kind`

`live`. One kind would keep one meaning. It loses because a section's reference would no longer say
whether the section belongs to a skill or to an agent, which the owner reported as important, while
the third segment of `skill@<name>@<slug>` narrows within one kind as a path's last segment does.

### Keeping the `@` prefix as the escape `##at-prefix-escape`

`live`. It costs no migration. It loses on the census taken at the design session: the tree held 75
`@`-prefixed spans carrying three meanings — about 65 meant every component's own copy, a handful
meant a path outside the tree, three were Java annotations that were never path syntax — and the
scanner registered none of them, so a typo'd escape was invisible by construction. One mute marker
for three meanings is the confusion the anchor words dissolve.

### `syn` as the Rust parser `##syn-rust-parser`

`live`. Prototyped in thaum, where the tool was first built: it parses all 68 of its Rust files
without error, but doc comments survive only as
attributes and ordinary comments are discarded during lexing, so a rule cited in a `//` comment
inside a function body needs a second raw-text pass. One parser that answers every question beats
two that each answer half.

### Rust-analyzer's syntax crate `##rust-analyzer-syntax-crate`

`live`. Pure Rust, lossless and it keeps comments, but it is published per nightly, so adopting it
means pinning a crate of compiler internals that churns weekly.

### A hand-rolled indentation scanner, leaning on the formatter gate to normalise indentation `##hand-rolled-indentation-scanner`

`live`. Zero dependencies, and rejected because a mis-scope would be silent, which is the failure
class this tool exists to prevent. The line-prefix scanner it would have resembled was the single
cause of the four defects in thaum's tree that `design@model@grammars-not-prefixes` lists.

### `--lines` on thaum's interpretation index, a temporary copy carrying each citation's line numbers `##lines-flag-on-interpretation-index`

`live`. Refuted by a census over the file's whole history rather than by argument:
`git log -p -- docs/rules/interpretations/index.md` matches no line-numbered citing row, so in every
commit the index has ever had, the flag's output was never one of them. Every generated index gates
on data that does not move when unrelated prose shifts a line — the interpretation index carries one
row per entry, with no line and no citing list at all, and the rule index names its citing files at
file level — so per-line data stood against the argument for the file it would have sat in. What it
would have bought is answered instead by filtering `cargo klarch model` on the rule number.

### Every string literal outside the checker read as prose, bound to a name or not `##every-literal-read-as-prose`

`live`. The binding rule of `design@model@grammars-not-prefixes` decides against it. Proposed to
remove the three special cases the binding rule costs the extractor, on a measurement that found no
bound literal outside the checker carrying rule-shaped content. The measurement was wrong: built,
the checker reported six in three crates, an address, formatted figures a display test expects and a
line of tool output a parser is fed, and the class recurs wherever a test displays a three-digit
float.

### Citing an item of another plan `##cross-plan-item-citation`

`live`. It lets a plan name the exact thread of another plan it depends on. It loses because
whole-document citations already carry the dependency while few plans are open at once, and because
item citations across plans would force a design revisit of every citing plan, item by item, at the
moment a plan is retired, a moment the owner reported might not be the best for it.

### Checking the literal parts of a placeholder span `##placeholder-literal-part-check`

`live`. A span such as one whose kind is literal and whose anchor and id are placeholders would be
recorded, and its kind, its arity and a literal anchor checked. A census found no defect among the
placeholder spans of the tracked Markdown and Rust files: a `grep -ohE` of backticked spans holding
an `@` and an angle bracket over `git ls-files '*.md' '*.rs'`, each split on `@` and its kind, its
segment count and a literal anchor tested; the spans such a check would report were deliberate
illustrations of an invalid form and format strings of the checker's source. A defect found by that
census reopens this. The cost was the escape an illustration needs, and the edit of a bundled head.
A placeholder name fixed per kind lost too: the names carry meaning, as a milestone placeholder in a
slice spec's anchor does.

### `<component>` in place of the generic anchor `*` `##component-placeholder-anchor`

`live`. It reads to some writers as clearer than `*`. A span holding an angle bracket is not
recorded, so alone it makes the pointer silent; recorded as a reserved word, it is a second spelling
of what `*` means, and a typo of it is another placeholder, silent where a typo of `*` is an unknown
anchor. `*` is kept, and the owner reported still finding it a little confusing, which is the doubt
this entry keeps, against `goal@adoption-is-easy`.

### `home` as the word of the kind naming a register's home `##home-kind-word`

`live`. It matched the documents' phrase "design home", and cost the same refusal of an anchor name.
It loses at a fork, which no goal ranks: the owner ranked how `home` reads, which the owner
reported finding odd, above this match, per `design@model@register-home-reference`.

### One-word ids exempt from the lints on ids `##one-word-id-exception`

`live`. A defined id of one segment would be silent wherever it is written alone or as a word, so
the lints would report no ordinary word. It loses on the census of the design discussion, kept in
its spec, `path@elsewhere@docs/plans/specs/defined-ids-outside-references.md`: in thaum,
661 of the 713 plain hits fell on its one-word ids, its argument items and its issues named after a
feature area, such as an issue on combat cited 68 times, and under the exemption no mention of such
an issue would ever be checked. A rename to a second segment costs no capability.

### A bare root-relative path form, with a targeted check on the collision cases `##bare-root-relative-path`

`live`. It keeps prose short and costs no migration. It loses on what was counted: the required
document set gives every component the same names, so a bare `docs/`-headed reference from inside a
component silently names the project's file — twelve candidate sites in one component alone, nine of
them wrong, counted by hand when the defect was recorded. A targeted check patrols the collision;
retiring the form makes it unrepresentable, and an anchored reference is what a fixed-string grep
can find.

### A principles home in every Component `##principle-home-in-every-component`

`live`. A rule that spans Components, placed in the home of each Component it binds, is stated
piecewise: one rule, that every reference in every prose is judged with no opt-out, was stated by 13
heads across `check`, `model` and `agent-skills`, counted over the search whose generated lines the commit "[plans] The milestone on split guidelines, splits planned before the work, and plan documents as directories" records, and no head stated it as
one, so no reader saw it whole. It would change the document grammar, a register every Component
carries.

### A mark on design heads, left in their Component's design home, that makes them principles `##principles-marked-in-place`

`live`. A head marked in place keeps a rule that spans Components stated piecewise, the 13 heads
across three Components that `rejected@model@principle-home-in-every-component` counts, so no reader sees it whole. It would change the document grammar of
every design home.

### The escape refused on a target the ignore rules cover `##escape-refused-on-an-ignored-target`

`live`. An ignore pattern with no slash but a trailing one matches at any depth below its file, as
gitignore(5) says, so the rules cover foreign spellings too: in this repository, whose `.gitignore`
holds `target/` on its first line, `git check-ignore -v --no-index ventus/target/x` answers
`.gitignore:1:target/`. The refusal would then refuse a correct `path@elsewhere@<project>/<path>`,
the form `design@model@foreign-file-names-its-project` gives a file of another project; a filter
that told the two apart would read the disk, against the reason of
`design@model@ignored-targets-are-not-asserted`; and each foreign spelling would go to
`git check-ignore`, which `issue@model@a-path-git-reads-as-a-pathspec-stops-the-run-or-misreads`
shows can stop a run or misread a path.
