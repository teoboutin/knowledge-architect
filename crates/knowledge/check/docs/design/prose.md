# Check design: What is prose

## The checker's own source reads its string literals as data `subject:checker-source-literals-are-data`

Under the tool's own directories, which `design@check@checker-directories-are-compiled-in` gives
the walk, a string literal is never prose. Its comments are prose like every other file's, and
everywhere else in a tree a string literal is prose unless it is bound to a name, per `design@model@grammars-not-prefixes`.

**The tool's tests are the one place in a tree whose fixtures are rule-shaped on purpose.**
A number, a marker, a slug, a path or a version pin is written so that a test can watch a check
react to it. Read as prose each one is a live claim, and hiding each behind a named constant to
be interpolated makes the tests harder to read than the code they test. Comments stay prose
because the test modules point at decisions and paths for real, and those pointers stay checked wherever the walk reads them; `design@testing@test-files-outside-the-walk` states what it leaves out.

**Whole source rather than test modules only.** The non-test source holds no literal that cites
a rule, a finding message interpolates the number it names, and a narrower rule would cost an
attribute lookup to protect a class with zero members. This command, run at the root, prints each
line of the tool's source outside its `#[cfg(test)]` items and modules that holds a string literal
with a reference-shaped span, and prints none. It skips a span that holds a placeholder in angle
brackets before its end, as a repair text's illustration does: such a span is no reference
candidate, per `design@model@at-span-candidate-rule`, so it cites no rule:

```sh
find crates/{cli,check,git,cargo-reader,model,create,query,transcript,worktree-pool,history,work,agents,methodology,orchestration,harnesses/claude,harnesses/codex}/src -name '*.rs' | sort | perl -e '
my @files = map { chomp; $_ } <STDIN>; my %test;
for my $f (@files) { open my $h, "<", $f; local $/; my $t = <$h>; (my $d = $f) =~ s{(?:/(?:mod|lib|main))?\.rs$}{};
  while ($t =~ /#\[cfg\(test\)\]\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;/g) { $test{"$d/$1.rs"} = 1 } }
for my $f (@files) { next if grep { $f eq $_ || index($f, s{\.rs$}{/}r) == 0 } keys %test; open my $h, "<", $f;
  my ($skip, $depth, $open) = (0, 0, 0);
  while (<$h>) {
    if (/^\s*#\[cfg\(test\)\]/) { ($skip, $depth, $open) = (1, 0, 0); next }
    if ($skip) { next if /^\s*#\[/; (my $c = $_) =~ s{"(?:[^"\\]|\\.)*"|//.*}{}g; my $o = () = $c =~ /\{/g; my $x = () = $c =~ /\}/g;
      $open ||= $o; $depth += $o - $x; $skip = 0 if ($open && $depth <= 0) || (!$open && $c =~ /;\s*$/); next }
    print "$f:$.: $_" if !m{^\s*//} && /"(?:[^"\\]|\\.)*\b(?:design|rejected|issue|tripwire|goal|principle|path|register|skill|primer|agent|spec|milestone|planned|instructions|thread|argument|criterion|acceptance)@[a-z0-9*][a-z0-9*-]*(?![^\s`]*<)/ } }'
```

**Three rivals.** A fixture marker, a macro whose token tree the checker reads as data, frees
every fixture but needs a convention at each one, which a rule by the directory a file sits in
does not; it is the fallback should a literal outside the tool ever need rule-shaped bytes as
data where no binding can hold it. Literals as data in every `cfg(test)` module of every crate
would cover zero members outside the tool today, and a rule cited in another crate's unit test
would be checked by nothing: the tool's own directories over every crate's test modules, which no
goal ranks, is the owner's ranking. Reading no string literal anywhere would leave unread the 17
assertion messages in the tests of thaum's `thaum-testing` crate that cite a rule behind a marker
and are checked today.

- `relies-on` `design@model@at-span-candidate-rule`

## The directories of the checker's own source are compiled in, never declared `subject:checker-directories-are-compiled-in`

The walk reads every string literal under these directories as data, per
`design@check@checker-source-literals-are-data`, so only these directories can be exempt from reading
literals as prose. A binary's source spans several Components: `cli`'s, `check`'s, the `git` crate's, the `cargo-reader` crate's, the `model` crate's, the crates of its commands, `create`, `query`,
`transcript`, `worktree-pool` and `history`, the libraries for executable methodology,
`work`, `agents`, `methodology`, `orchestration`, `claude` and `codex`, and the Component of each
extension the binary registers. Each library exports
the directory of the Component it belongs to, evaluated at build time, and the binary hands the
list of its libraries' directories to the walk. Each is one crate whose directory is its
Component, so each library exports its own `CARGO_MANIFEST_DIR`, and `klarch` sits inside `cli`'s. An extension whose library crate sits below its Component's directory exports
that Component's directory instead, or the binary and tests beside the library would sit outside
it: a binary sees only the libraries it depends on. A binary run
through a cargo alias over `cargo run` is built from the checkout on every invocation, so each
compiled path is the tree being checked, unless another checkout shares the target directory and
the build is not tied to its checkout, which `design@check@a-foreign-build-is-refused` refuses. Once `check` is consumed as a published crate, its
directory is outside the tree and exempts nothing, which is correct: its source is then not part
of the tree. The root and the compiled path are canonicalised before
the prefix test, so a symlinked checkout does not defeat it; a symlink inside the tree is not
followed. A manifest row is not an option, because a row can be pointed at any directory, which
is the shape `design@check@the-regime-has-no-opt-out` exists to refuse: only the checker's own source
can ever be exempt, and it is exempt by construction. `klarch` links nothing of `testing`, so the test files there are outside
this list; a row of this repository's manifest takes them out of the walk whole, comments included, per
`design@testing@test-files-outside-the-walk`, which exempts no literal of a file the walk reads.

**The failure that remains is loud.** The summary block names each of the checker's directories, relative to the root when it sits under it and
absolute otherwise, even when the compiled directory no longer exists, and prints the count of
Rust files it covered, so the state is visible in every run. A directory exempts files only when
it sits inside the tree being checked: a tree that sits inside it instead, such as a project an extension's
crate keeps as a mock, is a foreign project and every literal in it is prose.


- `relies-on` `design@check@checker-source-literals-are-data`
- `relies-on` `design@check@the-regime-has-no-opt-out`
- `relies-on` `design@check@a-foreign-build-is-refused`

## A binary built from another checkout of the tool is refused before any command `subject:a-foreign-build-is-refused`

Two checkouts sharing one
target directory leave the last build's binary for both, and cargo does not rebuild it for the
other checkout, whose own package is still fresh; observed on thaum's repository, the other
checkout then runs that binary, its code and not only its compiled paths; the reproduction is in
the message of the commit "[knowledge] A binary built from another checkout of the tool is refused
before any command runs". Before any command,
the binary compares, over the project it locates, for `init` over PATH where PATH exists, and for
`history` where no manifest of the repository is found over the top level of the git repository
the working directory is in, where its own crate and each library it links were compiled with the tree it
is run over: a tree that holds the same package, by the name its `Cargo.toml` declares, at a
trailing run of the compiled directory but not at the compiled directory itself is a second
checkout, and the run exits 2 naming both directories and the `cargo clean` of every workspace
package the binary links, which rebuilds them from this one. The binary's own crate is listed
because it is rebuilt whenever anything it links is, so its compiled directory is always the last
build's; a worktree nested in the tree is a second checkout like any other. A tree holding no
copy is left alone, which covers a mock project under the tool's directory and a project
consuming a library as a published crate.

**The refusal detects, and a build tied to its checkout prevents.** A project whose every target
is tied to a variable valued at its checkout's root never runs another checkout's build, as
`design@knowledge-architect@a-build-is-tied-to-its-checkout` argues for this repository. The
refusal stays, for a binary built before the tie or outside the configuration that sets it, and
for a project that does not tie its builds. Its message names the tie beside the `cargo clean` that
recovers.

**Four limits.** Three come from reading only names and places. A second checkout that moved the
crate to another relative path is not seen, and runs, unless the build is tied to its checkout; the loud failure of
`design@check@checker-directories-are-compiled-in`, printed by `check`, still names it. A tree
holding an unrelated crate of the same name at the same relative path, one component long or
more, is taken for a copy, and refused; a binary run through an alias that builds it from the
checkout never meets one. A crate at a checkout's root is not tried, since the empty run would refuse every project whose
root package shares a name with a linked crate, so a second checkout of a project whose extension crate is its root runs. The fourth comes from where the check lives: it is part of the binary it judges, so a binary
built from a checkout older than the refusal, or from one that changed it, runs unrefused.

**The refusal, not a correction of the paths.** Finding the directories at run time would exempt
the right files and leave the other checkout's code judging this tree. Every command is refused,
not only those that read literals, because every command runs that code. `history` is refused
where no manifest is found too, by `cli::history`, per
`design@cli@history-is-handed-over-where-no-manifest-of-the-repository-is-found`: no tree of a project exists to compare
over there, and a build from another checkout runs that checkout's code wherever it runs, so it
compares over the repository whose history it reads, as `init` compares over PATH where no
manifest exists either. Each library a binary
links exports its crate directory and its package name, and the binary hands the list over, so an
extension's library is covered by listing it; this constrains every extension binary. The values
it reads are each crate's own directory and package name, beside the Component directories that
`design@check@checker-directories-are-compiled-in` compiles in.

**Every binary tests both halves over its own Components.** Over a checkout holding the tool,
the summary's checker-source line names each Component whose library the binary links and
counts the walked Rust files under them. And a tree holding one of the binary's crates at
another relative path is refused. `klarch` does this in
`path@testing@tests/binary.rs`; an extension binary does it in its own suite, because only it
links its extension's library.

## The manifest pins the checker's version, every binary that dispatches a command of the checker refuses to run over a project it does not satisfy, and a binary that dispatches none makes no call `subject:installed-binary-version-check`

Every manifest declares `[project] checker-version`: the exact version of the checker the project
runs, which is the version of the `check` library whatever binary links it, or one of the two values
of `design@check@checked-sentinel-values`. `Manifest::parse` reads it; an absent key, or a string
of none of the three forms, is a complaint opening with the key's name, and a value that is not a
string fails the parse. Each binary that dispatches a command of the checker calls
`cli::refuse_another_version` in its `main`, right after the build-origin refusal of
`design@check@a-foreign-build-is-refused`, before it dispatches any command but `init` and, where
no manifest of the repository is found, `history`, an extension's own included: a version is accepted when it equals the `check` library's, and any refusal, the key's own
complaint included, is exit 2, per `design@cli@exit-code-ladder`, naming the two versions and
which side is older. `init`, which every binary hands to `cli::init` before it locates a project,
calls no version refusal: no manifest exists to read a pin from, and the one it writes pins the
`check` library's version, per `design@create@init-command`. `history` meets the refusal like
every command where a manifest at or below the top level of the git work tree the working directory
is in is found, and calls none where no manifest is found or where the one found lies above that
top level, another repository's, as a project's manifest is over a repository of its own nested in
its directory, a submodule included, per
`design@cli@a-manifest-above-the-work-tree-is-another-repository-s`. So a run inside a project that pins another
version is still refused, and no install at user scope overrides a pin; outside every project,
`design@knowledge-architect@development-scope` admits making what knowledge-architect provides usable, doing
there what it does for a target project. `cli::run` does not refuse, so a command
driven in-process needs a key but no confirmed one. A binary that links the library and dispatches no command of the checker, such as a
maintenance crate that uses it only to find the project's root through `MANIFEST_NAME`, does not
call it: nothing it runs reads the documents by the checker's rules, and where it runs the checker,
as a gate does, it starts the project's declared checker command as a child, a binary that makes
the call, as `design@gates@recommended-gate-list` has the gates library take how the
project runs its checker.

**Why the manifest, and why required.** A shared introduction can stay
identical across versions whose guidance or checks differ. Comparing
files alone cannot detect an older binary, even with no workers enabled.
A pin in the manifest covers all these cases. It costs one more place to
edit when the pin moves, and that place cannot drift silently, since a binary differing from it
refuses at its first command. Optional, the key would leave unprotected the project that never wrote it, which is
the forgotten pin it exists for. This serves `design@knowledge-architect@adopter-upgrades`:
a project pins the version it uses, and moves when it chooses.

**The working tree only.** `commits` reads a historical tree's key, so a tree without it stops in
phase 1, and compares no historical value, so moving the pin fails no earlier commit, per
`design@check@every-commit-judged-by-the-tip-checker`. A branch that introduces the key therefore opens
with the commit that gives every manifest the key, per
`design@check@every-commit-judged-by-the-tip-checker`.

**A binary released before the key** refuses a manifest carrying it at parse, as an unknown field,
since `[project]` denies unknown keys: it runs no command, so it cannot suggest a downgrade, but
its message does not name the pin.

## A checker version that is no version is accepted only where the running binary's build confirms it `subject:checked-sentinel-values`

Two values of `[project] checker-version` are not versions, for a project's own tests and for a
tree the checker is built from:

- `"fixture"` is accepted when the project lies strictly inside `check`'s compiled directory or
  one of the directories the binary passes as its own source: a mock project of a library the
  binary links. Strictly, because an extension whose crate is the project's root passes the root
  among its directories, and a library is no mock of itself.
- `"self"` is accepted when `check`'s compiled directory lies inside, or is, the project, and the
  project's git tracks that directory's `Cargo.toml`: a tree the checker is built from. The
  tracking tells it from a project whose `CARGO_HOME` is one of its own directories, where a
  registry build's directory also lies inside the root.

Both read the paths canonicalised, as `design@check@a-foreign-build-is-refused` does, and decide
from where the running binary was built, which names no project, per
`design@model@nothing-of-a-project-is-compiled-in`. Anywhere else each is refused, so no value of
the key switches a real project's pin off, the stance `design@check@the-regime-has-no-opt-out`
takes for rules over documents. A copy of a mock project outside its library carries the version.
Accepting the same values wherever a manifest writes them would make a fixture manifest and this
repository's own pin read the same in every copy, need no build to confirm anything, and work
wherever an extension keeps its mock projects. It loses because a value open to every project is
an opt-out: an agent stuck on the refusal could write `"fixture"` in a real manifest, and the pin
the key exists for would be silently off. Doubt remains: the review of this rule found two
layouts that confirmed a sentinel on a real project, a root that is an extension's crate and a
registry inside the tree, and closed each by its own rule; a third would argue for accepting the
values everywhere again.

- `relies-on` `design@check@the-regime-has-no-opt-out`
