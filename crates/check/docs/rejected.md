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
with the wrong code. The exemption half of the argument: a manifest row naming the exempt directory
could name any directory, which `design@check@the-regime-has-no-opt-out` refuses.

### One link shape, the plain inline form with a spaceless target, so that the scanner stays one pattern `##single-link-shape`

`live`. A row written in another shape was not silent: an angle-bracketed target was read with its
brackets and an existing file was reported as missing, which a test in a navigation README showed. A
directory home's README written with link definitions would have been reported as linking none of
its subdocuments. Both are wrong findings, where `design@check@links-are-navigation-rows` had judged the gap to be a silence.

### A model generic over the extension's observation type, `Model<E>` with the extension's observations in each document's list `##model-generic-over-extension`

`live`. It scans each document once, and the extension's observations are typed and sit beside
`check`'s. It loses because the type parameter reaches every type and every check signature that
touches a document, to carry data `check` never reads: at the split, 18 of the 28 Rust files of the
`check`'s library and binary named `Model`, `Document`, `Observation` or `Located` (`git grep -lwE`).
Two extensions would also need a hand-written composition of their two types.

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

### The staged tree as `git ls-files -s` lists it `##ls-files-staged-tree`

`live`. It lists an entry staged with `git add -N` at stage 0 with the empty blob, the line a staged
empty file also gives, and `git commit` records no such entry. Measured on git 2.43.0: `ls-files -s`
listed both, `git diff --cached` and `git write-tree` the empty file alone.

### The kind named `rejected-alternative` `##kind-named-rejected-alternative`

`live`. It names what most entries are. The span is 12 characters longer, `-alternative`, in a
reference that never crosses a line break, the slug already names the design, and the owner reported
finding a register of alternatives alone a bit odd.

### A `rejected` entry made reachable by its own citation of a goal `##entry-reachable-by-citing-a-goal`

`live`. It keeps reachable an entry whose design lost to a goal alone, and its citation passes the
revisit test. It loses at a fork, which no goal ranks: the owner ranked writing a head of absence
for a design not built above an entry that a goal alone makes reachable, per
`design@check@orphan-rejected-entry`. It is the candidate if heads of absence prove to be written
only to satisfy the check.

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

### A rule that citations run one way, from goals down to issues, checked by the checker `##citation-direction-checked`

`live`. Clustering reads an edge either way, so the rule buys only acyclicity, which serves a
transitive membership that merges the clusters. It would fail 287 edges of this repository at ed9dd60 and
591 of thaum's at edd2cb5d, a design head citing its `rejected` entries and a goal refining another among them, as
counted with the scripts the message of the commit "[review] Repairs of the transcript review of one search of the whole record, with the scripts of its measurements" holds.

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
