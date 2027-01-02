# Share 4: 21 entries, 99 citing places

Read at ca6ecd21a, in the checkout the brief names. Nothing was changed there.

Each of the 21 entries was read whole, and each of the 99 places with the lines around it. 96 places hold as they are. Three need a repair, which takes four edits (`result.json`), since one pointer moves.
No quotation, released changelog or sample text holds an old identifier, so every `keep` list is empty.

## Names I changed

| Entry | Proposed in the share | Mine | Why |
| --- | --- | --- | --- |
| `grounding@knowledge-architect@name-policy` | `what-justifies-reserving-a-crates-io-name` | `crates-io-policy-on-reserving-a-name` | The entry quotes what the policy forbids, and lists no justifications. "What justifies" suggests that every reservation needs one, which is the too strict reading that the owner corrected, per docs/design/versions-and-releases.md:363. |
| `design@transcript@transcript-labels-in-code` | `each-line-says-who-wrote-it` | `each-printed-line-is-labelled-by-author` | In a transcript "line" also means a line of the stored file, and the entry says that those do not tell ("most lines marked `user` are a tool's result or a text of the harness"). Three of the five citations stand beside code or leads about stored lines. |
| `issue@git@paths-are-decoded-outside-the-listings` | `non-utf-8-and-backslash-names-lose-their-answer` | `non-utf-8-and-backslash-names-get-a-wrong-answer` | The entry says "Each answers for another name, or for none, without an error". "Lose" leaves out the first case, which is the worse one. |
| `issue@cli@discover-and-read-project-knowledge` | `too-many-commands-read-the-record` | `can-fewer-commands-read-the-record` | It is an open question (`kind: question`). "Too many" gives an answer that the entry does not have. The owner's remark came before `list` replaced `issues` and `anchors`. |

The other 17 are true of their entries and not in use. I searched the whole tree outside docs/work/ for all 21.

## Titles

- `some-commands-print-...`: "Some commands print and choose an exit code where they could return a result". "Most" contradicts its section "What exists".
- `crates-io-policy-on-reserving-a-name`: "What does crates.io's policy say about reserving a name?", for the reason in the table. This is the weakest of the three.
- `what-makes-a-redaction-miss`: "What can make the redaction miss something, or replace too much?". The entry opens with both. The identifier names only the first, which I left as an exception for the text.

## Edits

1. crates/cli/README.md, two edits that belong together. The paragraph on a mistake in redact.toml ended with a pointer to `show-redacts-private-data`, which says nothing of it. It now points to `design@transcript@user-level-redaction-file`, and the old pointer moves to "It is a help and no guarantee".
2. crates/testing/tests/transcript.rs, opening comment. It gave the entry on what the reader is for as the ground of what the command answers. The modules test what other entries of the same page explain, so it now cites the page.
3. crates/knowledge/query/docs/design/interface.md:70. It promised "measurements" on the unconfigured manifest. The issue has one observed false pass and a proposal. Its count is of lines that print.

## For you to decide

**The issue on commands that print holds a second problem.** Three of its seven citations want only the section "A manifest that nobody configured gives a false pass": crates/knowledge/check/src/commands/mod.rs:11, crates/knowledge/model/docs/design/the-crate.md:328 and crates/knowledge/query/docs/design/interface.md:71.
Under the new name, mod.rs reads "Nothing enforces this, per `some-commands-print-...`", and a reader could not guess why. The passages are supported, so I propose no edit. I recommend an issue of its own, for example `a-manifest-nobody-configured-gives-a-false-pass`, and these three citations moved to it. crates/cli/src/create.rs:9 mentions both problems.

**`dev-builds-optimise-only-dependencies` can become false at a release**, since release.md step 9 measures the choice again each time. Renaming it then is what the design of identifiers expects.

**`redact-option-guarantees-nothing`** does not say that the entry also lists what is replaced. I kept it, since it corrects the dangerous reading.

## Noticed outside the task

- verification-and-builds.md:403 says that level one lengthened CI "on every system we tested", and that `design@knowledge-architect@development-optimisation` holds the comparison. That entry has only the Linux job today. At f5da679a7 docs/design/build-and-tests.md:436 described that CI run on Linux, Windows and macOS. I did not look for its figures. Either the sentence or the entry could be completed.
- crates/transcript/src/command.rs:232 says that `transcript` checks a date again "since options can be built without that". `a-value-alone-is-checked-while-parsing` tells that we dropped such a second check for combinations, as nobody knew of a program that needed it. I left the comment alone, because our own tests call the library with options that they build, and the entry speaks of combinations there.

## Not read or not checked

- docs/work/ and the generated files, as the brief says, except the README of this plan and the lines of names-*.md that name my entries.
- I did not check measurements, quotations of the owner or behaviour behind the entries, except where a citing passage raised a doubt. I ran no tests.
- Citations were found by the identifier as text. A passage that relies on an entry without citing it would be missed.
