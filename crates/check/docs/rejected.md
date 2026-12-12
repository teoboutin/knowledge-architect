# Rejected designs — check

The designs the Component `check` did not keep, each with the reason it was not kept. Each is cited by the
design heads of `register@check@design` whose argument covers it. An entry stays `live` while its
reason holds, and is marked `void` when it no longer does.

### `check` and `commits` refusing a pipe on stdout `##check-refusing-a-pipe`

`live`. It was meant to stop `cargo klarch check | tail -n 10 && git commit`, which commits over a
failing tree because a shell without `pipefail` takes the exit status of `tail`. It was built and reviewed, and it
loses because it cannot stop that chain in a shell without `pipefail`, where a process inside a
pipeline does not set the pipeline's status; under the option, which the setup sets in the `claude`
harness's shell per `design@agent-skills@harness-shell-fails-on-a-pipe`, the chain stops whatever
the checker prints, and a refusal adds nothing. Reproduced with the refusal in place,
`bash -c 'cargo klarch check | tail -n 3 && echo commit'` printed the refusal, then `commit`, and
exited 0. The chained command still ran, now over a tree the checker had not judged at all. Two
further costs were measured. The test was `is_fifo` on stdout, and ksh93 builds its pipelines from
sockets, so `klarch check | tail` under ksh93 was not refused. And every caller that captures the
output had to give the child a regular file: `cargo x gates` and the test helpers of thaum's two
checker binaries; the runner's side, now the gates library's, is its own entry,
`rejected@gates@streams-through-one-file`. The merge is guarded either way by the range check of `design@check@one-command-judges-messages-after-the-commit`.

### A `commit` subcommand that runs the checks and then `git commit` `##commit-subcommand`

`live`. It would judge the tree and the message at the moment of committing. It loses on three
counts. It has to offer `git commit`'s interface: `-a`, `-m` and `-F`, the editor, pathspecs,
`--amend`, `-p`. A session can still call `git commit` directly, so it guards nothing a session does
not opt into. And judging a message before the commit exists repeats the reason the `commit-msg`
hook below lost: under an amend or a reword, HEAD is the commit being replaced.

### A `commit-msg` hook judging each message before the commit exists `##commit-msg-hook`

`live`. It repaired a message by an edit of the draft rather than by an amend, and cost 0.62 s per
commit against 1.6 s for `commits HEAD~1..HEAD` after it; the figures and the two refusals are in
the message of the change that removed the hook. It loses on three counts. The range check runs in
the gates and in CI before every merge, so the hook guarded nothing the merge does not. It judged a
message against HEAD as the parent, which under an amend or a reword is the commit being replaced: a
rebase rewording two messages that `commits` accepted was refused by it twice and needed
`--no-verify`. And it was per-clone configuration every clone had to install and every session had
to check.

### Selecting a subset of the checks with `--only`, one family per check `##only-flag-check-subset`

`live`. It let a reviewer run the checks of its own axis and let a run that read no rule text
resolve no release. It loses to the phases: the checks cross them, so a selection is honoured only
with a second bookkeeping saying which part of a check a stop withheld; every consumer was a
reviewer on a tree the gate already passes, where the selected and the full run print one verdict;
and resolving releases at the last phase gives every early stop the no-network property the
selection gave one run. What it bought was measured: a full run over thaum's tree against a
references-only one, with the GNU time command, and the figures are in the message of the change
that removed the selection. A full run of `cargo klarch check` over thaum's tree growing past a few
seconds is what would reopen it.

### `cargo klarch index` prints the diff it would apply, and `--write` applies it `##index-diff-with-write-flag`

`live`. This is the `cargo fmt` / `cargo fmt --check` shape, and it lost to a prior-art survey
rather than to reasoning. `fmt`, `gofmt` and `prettier` each build the check into the generator, and
the discriminator is that **none of them had a separate verifier to build it into anything else**.
Here the `generated` check of `cargo klarch check` is a gate that already names the first differing
line, so the split those tools could not make is already made, and a second command answering the
same question in its own format would leave nothing to say which of the two was right.

### A fixture marker, a macro whose token tree the checker reads as data `##fixture-marker-macro`

`live`. It frees every fixture and needs a convention at each one, which the rule of `design@check@checker-source-literals-are-data`, by the directory a file sits in, does not. It is the recorded fallback should a literal outside the tool
ever need rule-shaped bytes as data where no binding can hold it.

### Moving the tool's unit tests under a `tests/` directory and excluding the directory `##unit-tests-moved-under-tests`

`live`. Integration tests reach only public items. Measured: 31 files carry a test module, 349
tests, most over private functions, so the move makes those public or drops the tests.

### Literals as data in every `cfg(test)` module of every crate `##literals-as-data-in-every-crate`

`live`. Zero members outside the tool today. Under it, a rule cited in another crate's unit test
would be checked by nothing. The tool's own directories over every crate's test modules, which no
goal ranks: the owner's ranking.

### Reading no string literal anywhere `##no-string-literal-read`

`live`. Measured: 17 assertion messages in the tests of thaum's `thaum-testing` crate cite a rule
behind a marker and are checked today. Each would become text nothing reads.

### The binary finding the checker's directories at run time, from the tree or its manifest, in place of refusing a binary built elsewhere `##run-time-checker-directory-discovery`

`live`. Reproduced on thaum's repository: a binary built from a second checkout into the first one's
target directory, run in the first, printed a verdict string changed only in the second, so the
other checkout's code runs and not only its compiled paths; correct paths would still judge the tree
with the wrong code. The exemption half of the argument is the entry "A manifest row naming the
exempt directory".

### A manifest row naming the exempt directory `##exempt-directory-manifest-row`

`live`. A row can be pointed at any directory, and the tree declaring it decides what conformance
means, which `design@check@the-regime-has-no-opt-out` refuses. The compiled path can name only the
checker's own source.

### A `theme` metadata key in place of group subdirectories `##theme-metadata-key`

`live`. It keeps every entry in one flat directory and regroups by editing one line. It loses on two
counts: a subdirectory is visible to `ls` and to a listing without parsing any file, and a group
that is not part of an entry's id makes regrouping a `git mv` that breaks no reference — which a
metadata key would also have to promise, and could not, without a second rule saying the key is not
part of the id.

### The index introduction as a string in the manifest `##index-introduction-in-manifest`

`live`. It would make the whole of a generated index generated, with nothing hand-written beside it.
It loses because the introduction is prose about the project and belongs in markdown, and because a
hand-written README is also what keeps the instance directory in git: an empty directory is not a
thing git tracks, so a register with no entries would have no home at all.

### An optional index, generated only where a project asks for one `##optional-index`

`live`. It was argued on churn: a generated file in every instance is a file that goes stale and
fails the gate. It loses once the README holds the directory open, because the rows change only on
create, delete, retitle, regroup and a metadata change — not on a wording edit — so the churn the
argument feared does not happen. An optional index is also an opt-out, which
`design@check@the-regime-has-no-opt-out` refuses.

### Per-instance register options declared at the root, in the project's own instance `##instance-options-at-root`

`live`. It puts every option in one place beside the manifest, with no second configuration file to
find. It loses on where the file would sit: the root component's own issue directory would carry the
groups of every other component's issue instance, which is the one-home failure written into the
layout.

### One link shape, the plain inline form with a spaceless target, so that the scanner stays one pattern `##single-link-shape`

`live`. A row written in another shape was not silent: an angle-bracketed target was read with its
brackets and an existing file was reported as missing, which a test in a navigation README showed. A
directory home's README written with link definitions would have been reported as linking none of
its subdocuments. Both are wrong findings, where `design@check@links-are-navigation-rows` had judged the gap to be a silence.

### An open set of issue kinds, the label read off each entry as written `##open-issue-kind-set`

`live`. It was the incumbent: the listing derived an entry's label from the tag its own title
carried rather than matching a list, because an entry written with a kind nobody anticipated is
intended, and matching against a list made such an entry fall through to a label that is also a real
kind. It loses once the kind decides which subsections an entry owes: an unanticipated kind then
owes the wrong three, silently, and no reader can tell. A closed list makes an unknown kind a
finding naming the list and an addition a reviewed manifest diff; the failure case the open set was
written against — a wrong label — cannot occur once an unknown kind is refused.

### A model generic over the extension's observation type, `Model<E>` with the extension's observations in each document's list `##model-generic-over-extension`

`live`. It scans each document once, and the extension's observations are typed and sit beside
`check`'s. It loses because the type parameter reaches every type and every check signature that
touches a document, to carry data `check` never reads: at the split, 18 of the 28 Rust files of the
`check`'s library and binary named `Model`, `Document`, `Observation` or `Located` (`git grep -lwE`).
Two extensions would also need a hand-written composition of their two types.

### A type-erased slot per document, a map from extension name to a boxed value that each extension downcasts `##type-erased-document-slot`

`live`. It keeps one model and needs no type parameter. It loses because the extension keeps the
same data outside `check` with its type checked at compile time, so the slot adds a downcast that
can fail at run time and gains nothing.

### The sentinels `"fixture"` and `"self"` accepted wherever a manifest writes them `##sentinels-accepted-everywhere`

`live`. It made a fixture manifest and this repository's own pin read the same in every copy, needed
no build to confirm anything, and worked wherever an extension keeps its mock projects. It loses
because a value open to every project is an opt-out: an agent stuck on the refusal could write
`"fixture"` in a real manifest, and the pin the key exists for would be silently off. Recorded
because doubt remains on `design@check@checked-sentinel-values`: its review found two layouts that confirmed a sentinel on a
real project, a root that is an extension's crate and a registry inside the tree, and closed each by
its own rule; a third would argue for this one again.

### Every path-shaped span reported as an unanchored pointer, whatever its first segment names `##every-path-shaped-span-reported`

`live`. It let no backticked pointer pass unregistered, a pointer written after its target's
directory left the tree included, and it needed no read of the tree. It loses on a census of a
project new to the tool, in the message of the commit "Report an unanchored path or a retired slug
form only where it names something of this project": nearly all its findings there
were another tool's notation (fixture paths of tests, paths on the user's machine, example paths in
a changelog), each to be rewritten or anchored at `elsewhere` before the project passed, and the one
real pointer, a stale one, is reported too when only a span whose first segment names something of
this tree is reported.

### The ignore rules asked whether an unanchored path's first segment is ignored, and an ignored one reported `##ignored-first-segment-reported`

`live`. It kept a pointer into a build output a finding. It loses on three reproductions made by the
review of the change that proposed it: `git check-ignore` refuses a spelling through a tracked
symlink, so one backticked span through a symlink made `check` and `commits` exit 2 instead of
giving a verdict; a whitelist `.gitignore`, `/*` then its exceptions, covers every root name, so
`application/json` and `origin/main` were findings again; and the batch grows with the spans times
the places each is read from, which on a synthetic tree of 60 components and 20 000 distinct spans
made the run take about nine seconds, against half a second when the listing alone answers.

### The slug reference the `@` grammar replaced reported wherever it names something of this project `##retired-slug-reference-reported`

`live`. It reported a backticked `<word>#<id>` or `#<id>` as the form it was, wherever its id was an
entry some register defines or its word an anchor or a kind, and left silent a span that named
nothing here. Its reason: without it, a slug reference the migration to the `@` grammar missed, or
one copied out of a commit history that holds the form, would be checked by nothing. It loses
because no released checker read the form as a reference: the `@` grammar landed before the first
release, so only the histories written before it hold the form, this repository's and thaum's, the
latter at least 500 commits back on the owner's report; the owner reported a copy from there as
unlikely, and a slip of the same shape as very likely caught by review. thaum's history holds the
form in 63 of the 500 messages before its commit e95c4210, "[knowledge] Record the core and family
split: three new heads, five rewritten in place", as this command counts, run in thaum:
`git rev-list -500 e95c4210^ | while read c; do git log -1 --format=%B $c | grep -qP '\x60(\.?[A-Za-z0-9][A-Za-z0-9._-]*)?#[a-z0-9][a-z0-9-]{2,}\x60' && echo; done | wc -l`.

### The retired slug reference reported whatever it names `##retired-slug-reference-always-reported`

`live`. It reported every backticked `<word>#<id>` and `#<id>`, a copied form whose entry has left
the tree and whose word is no anchor included. It loses because the form was this grammar's alone:
in a project that never used it, every match is that project's own notation, such as an issue
number `#123` or a preprocessor directive `#include`, and in the census of the commit "Report an
unanchored path or a retired slug form only where it names something of this project", its one
finding was an issue number.

### The interpretation entry number kept as a retired form permanently, a bare `R` followed by digits reported wherever prose holds it `##permanent-interpretation-number-form`

`live`. It was kept because a retired form must stay visible or the migration is unfinishable, and
it was read in every prose region, Rust comments included. It loses because the migration is
finished, the tree holds no such span, and the number is thaum's own register's: kept, the lint
would have had to move into thaum's extension when `check` was split from the rules half. The
commit history holds the form in 65 of the 500 messages before that split, counted with the lint's
own pattern.

### CLAUDE.md required in every component, whatever the project declares `##claude-md-in-every-component`

`live`. Its argument was that what a component carries is compiled in, because a project free to
declare its own set is checked against nothing, and CLAUDE.md is where a component's contracts for a
developer are routed, so requiring it guarantees them a home. It loses for the agent document alone:
the declaration that removes it removes nothing else, so every other document is still compiled in
and checked. Doubt remains on the second half of the argument, and
`issue@check@a-home-for-developer-contracts-outside-agent-configuration` records it.

### A struct literal of `Inputs` in each caller, accepting a break per new input `##inputs-struct-literal`

`live`. `design@check@inputs-are-gathered` gathers the inputs instead. The checker surface of v0.1
added two inputs and broke all five literals in thaum's rules extension; each later input would do
the same.

### The items only `check`'s own tests use kept public under `#[doc(hidden)]` `##doc-hidden-test-items`

`live`. It publishes a second contract that nothing states, beside the one the facade states.

### The items only `check`'s own tests use gated behind a `testing` feature `##testing-feature-for-test-items`

`live`. A unit-test module inside the crate reaches them with no feature and no second surface, and
the crate declares no feature, so this one would exist for `check`'s own tests alone.

### A default body that does nothing on every hook added to the extension traits `##no-op-hook-defaults`

`live`. A judging hook defaulted to nothing turns a compile error into a check that silently does
not run, with exit 0.

### The primer delivered by a session-start hook that prints it `##session-start-hook-primer`

`live`. `design@check@primer-import-line` delivers the primer instead, by an import line in the
root CLAUDE.md. A hook needs the installer to edit the user's settings file, which belongs to the
user, and it needs a shell. It is kept because a doubt remains: the import is verified for the main
session and a subagent of the `claude` harness, and another context or harness might not follow it.

### The primer's import line accepted below the root CLAUDE.md's first line `##import-in-prose-by-parser`

`live`. A line below the first counts only where the harness evaluates it, outside every fence, indented
code block and comment, so the check would have to read the file as the harness's markdown parser
does, which is not documented as CommonMark. A hand-written scanner of fences and comments passed three
shapes the harness does not evaluate: a four-backtick fence holding a three-backtick line, a
three-backtick line with an info string read as a close, and a comment opened mid-line. A CommonMark
parser is right only as far as it matches the harness's. The last line is no exception, since an
unclosed fence runs to the end of the document.

### An install record file listing what the installer wrote `##install-record-file`

`live`. The checker would read a committed file of its own format to know which installed files are
its own. It is one more committed file, which can itself be edited, while the prefix makes ownership
readable from a path alone with no record and no history.

### The staged tree as `git ls-files -s` lists it `##ls-files-staged-tree`

`live`. It lists an entry staged with `git add -N` at stage 0 with the empty blob, the line a staged
empty file also gives, and `git commit` records no such entry. Measured on git 2.43.0: `ls-files -s`
listed both, `git diff --cached` and `git write-tree` the empty file alone.

### A third `extension::Tree` variant for the index `##third-tree-variant-for-index`

`live`. The index is read through the same git objects as a commit, so the third arm reads what the
second reads. It is what `design@knowledge-architect@ne-minimal` would ask of a new tree, and `design@check@an-extension-reads-a-snapshot` records the cost of not taking it: an extension's commit-mode handling runs under `check --staged` without
the extension deciding anything.

### `index --staged` writing the staged rows into the working-tree file `##index-staged-writes-working-file`

`live`. After it, plain `check` fails, since the working-tree file no longer matches the working
tree, and `check --staged` fails until the file is staged.

### The paragraphs of a compiled document, with `show` printing each one that cites a head `##paragraphs-with-show-printing-them`

`live`. It needed no migration of any project. It delivers a rejected design only to a session that
runs `show` on the right head, and the case that prompted the register is a session that did not
read the right head; it also leaves nothing for a plan item, a review finding or a commit message to
cite, since a paragraph has no slug.

### The kind named `rejected-alternative` `##kind-named-rejected-alternative`

`live`. It names what most entries are. The span is 12 characters longer, `-alternative`, in a
reference that never crosses a line break, the slug already names the design, and the owner reported
finding a register of alternatives alone a bit odd.

### The home keeping the file name of the rejected-alternatives document `##home-keeping-the-old-file-name`

`live`. It would leave the file a reader already knows. Every pointer to the file changed anyway,
since a `path` span to a register's home is a finding whose repair is the `register` form, so it
saves no edit, and it leaves a home named otherwise than its kind: the new name reads better and
avoids a confusion point.

### A validity marker the checker reads `##validity-marker-checked`

`live`. It would make `void` mechanical. When the register was built no entry of this repository
was marked `void`, so it would protect none.

### A `--fix` that converts the paragraphs of a rejected-alternatives document into `rejected` entries `##fix-converting-old-entries`

`live`. It would make the migration one command. Converting an entry chooses its slug and its
citing heads, and a fix never makes a choice, per `design@check@fix-scope`.

### A goal citing a `rejected` entry to make it reachable `##goal-citing-a-rejected-entry`

`live`. It would keep reachable an entry whose design lost to a goal alone. A goal does not change
when a design it did not keep goes `void`, so the citation fails the revisit test of the installed
reference rule and is decoration, and a goal is written only on the owner's word.

### A `rejected` entry made reachable by its own citation of a goal `##entry-reachable-by-citing-a-goal`

`live`. It keeps reachable an entry whose design lost to a goal alone, and its citation passes the
revisit test. It loses at a fork, which no goal ranks: the owner ranked writing a head of absence
for a design not built above an entry that a goal alone makes reachable, per
`design@check@orphan-rejected-entry`. It is the candidate if heads of absence prove to be written
only to satisfy the check.

### No check of uncited `rejected` entries `##no-orphan-check`

`live`. It would leave the citations to review. An entry that no head cites is the case the
register exists to end: a design session reads the heads, and an uncited entry reaches it only
through `show`.

### A listing in `show` of the plain words that are an entry's id, instead of a finding `##plain-word-mention`

`live`. `cargo klarch show` would list where an entry's id is written as a plain word, and no
check would report it. Its premise was the noise of the first census, 713 plain hits in thaum and
none meant as a pointer in the sample. The second census defeated it in thaum, where it sorted the
hits: every plain hit that was no pointer came from a slug naming a subject, which the rename repairs, and the rest were pointers
written in words, which a listing leaves unchecked. Both censuses are kept in the spec of the
design discussion, `path@elsewhere@docs/plans/specs/defined-ids-outside-references.md`. It is the first candidate where the owner rules
a finding of the plain-word lint to be on a word that is neither a pointer nor a subject slug.

### No finding on a backticked bare id, only a listing `##bare-id-listing-only`

`live`. A backticked span that is exactly a defined id would be listed by `show` and reported by
nothing. It loses on the census of the design discussion, kept in its spec,
`path@elsewhere@docs/plans/specs/defined-ids-outside-references.md`: with ids of two segments and plan items
read inside their plan, the bare ids it found were pointers, one here and about 11 in thaum, which a
listing leaves silent until a reviewer reads them, against 3 in thaum that were not.

### An option of `check` and `commits` that prints the verdict alone `##verdict-only-output`

`live`. It was proposed so that a session that wants only the verdict line has no reason to pipe
the checker's output and chain on the pipe. It removes that motive for a session that uses it, and
stops no pipe: a session that pipes anyway still chains on the filter's status in a shell without
`pipefail`. The shell option stops the chain for every command a session runs.

### A rule that citations run one way, from goals down to issues, checked by the checker `##citation-direction-checked`

`live`. Clustering reads an edge either way, so the rule buys only acyclicity, which serves a
transitive membership that merges the clusters. It would fail 287 edges of this repository at ed9dd60 and
591 of thaum's at edd2cb5d, a design head citing its `rejected` entries and a goal refining another among them, as
counted with the scripts the message of the commit "[review] Repairs of the transcript review of one search of the whole record, with the scripts of its measurements" holds.

### A check failing the tree on a subject whose cluster is above the bound `##split-enforced-by-a-check`

`live`. The bound rests on the loads agents read with no strain reported, not on a measurement of
recall, so a gate on it would fail a tree on a number with no basis; the notice of `klarch worklist`
and a split as a fix of its own carry the incentive instead.

### `commits` refusing a change of a file under harvested/ other than the freezing move and a deletion `##commits-refuses-a-change-under-harvested`

`live`. It loses to the review before a merge: a check cannot reliably cover every sequence of
actions a session may take on the frozen files, and a review handles those sequences more flexibly.
It was built, and a sequence it admits stays: a slice moved out of harvested/, edited while live,
and moved back, each commit passing, the record rewritten; refusing the move out would also refuse
the removal of a mistaken harvest or of a stray file. An adversarial reviewer's three edits of the
frozen record, which the clause's first wording admitted, only narrowed it to this one. The design
kept is `design@check@a-frozen-file-is-guarded-by-the-review`.

### A generated file compared with its text byte for byte, line endings included `##generated-file-compared-by-exact-bytes`

`live`. A drift of line endings alone is then named too. It is refuted by a run on Linux: in a project that declares no line endings, a clone made with
`git clone -c core.autocrlf=true`, which holds CRLF where the commit holds LF, fails the check at every
index, with nothing changed. Git for Windows sets
`core.autocrlf` to `true` by default.

### One citation-free level, refusing every reference `##one-citation-free-level`

`live`. It keeps the declaration one list and its rule one sentence. It refuses the citations the
installed copies hold on purpose, of the shipped skills, agents and primer, which every installing
project holds and which a test of the checker holds to resolve within the shipped set, per
`design@model@section-homes-carry-slugs`: under it, the installed copies cannot be declared, and a
second declaration that does nearly the same would follow. The citations it would refuse are listed
by `git grep -n -E '(skill|agent|primer)@' -- .claude/knowledge-architect .claude/agents .claude/skills`,
counting the installed copies' lines alone.

### The level `entries` applied to the source of the shipped text, with its `%%` comments exempt `##citation-free-entries-over-the-source`

`live`. It keeps the installed copies out of every read. It loses on what the source holds: the
build's placeholders and the fragments it inlines, which the read would have to render as the
install does to judge the text an installing project reads; and its `%%` comment lines, which cite
this repository's entries on purpose and which the build removes, so the read would need an
exemption for a syntax that this repository's source alone holds, in a checker whose rules are the
same in every tree, per `design@check@the-regime-has-no-opt-out`. The installed copies hold the
text as an installing project reads it, with no such line.

### A principle's `**Relies on:**` list that holds principles alone `##principle-relies-on-principles-only`

`live`. It rested on the premise that a principle, which states no single built shape, stands on
none, and would have had the checker refuse a head in a principle's list. The premise is false: a
principle can state a rule and rely on a built fact, as `principle@no-history-beyond-the-branch`,
which passes the principle standard, argues from `design@check@check-reads-no-range-of-history`. It
would change the grammar of the list every project writes.

### The installed files repaired before the gate of phases 1 to 3, from a comparison made apart from the findings `##installed-repairs-before-the-gate`

`live`. `--fix` would have two sources of fixes: the installed set compared again before the model
is built, and the findings of the check after it, so each judgement of an installed file is made
twice, the two can disagree, and a reader of the report cannot see which finding a write repaired.
Its gain, an install over a tree that phases 1 to 3 stop, is the repair of a pin move whose manifest
phase 1 refuses, which `design@check@fixes-after-a-full-check` gives up.

### An extension that drives the run itself: it scans, runs the checks, adds its findings and prints `##extension-drives-the-run`

`live`. An extension would call a function that scans the project and runs the checks, add its own
findings to those returned, and call a function that prints them. It loses what the hooks of
`design@check@an-extension-plugs-in-through-phased-hooks` give at fixed points of the run: its
manifest tables claimed before the manifest is judged, its declared and generated paths known before
the walk, its judgement of each commit's tree and message inside the loop of `commits`, a snapshot
handed to it, and every other command of `cli::run`, `index`, `check --staged` and `show` among them,
which a binary that registers it gets with no code of its own. A driver per extension would also
repeat the checker's sequence and could drift from it.

### A fix as a trait object, which applies itself `##fix-as-a-trait-object`

`live`. Each finding would carry an object whose own method writes its repair. No test can compare
such a fix with an expected one, the one applier cannot check what it would write before it writes,
so it cannot refuse a kind `design@check@fix-scope` does not list, and two fixes of one file cannot be
found to conflict.
