# Searching the text of a project

`klarch search` looks through the texts themselves, where `list` looks at the titles of one register. It answers two
questions that need different promises. What does the project say about this? The answer is a short list, and may miss something. Is this
sentence gone? The answer has to be complete.

## What does the project say about a subject? `subject:search-ranks-by-words`

- `relies-on` `grounding@query@ways-to-search-a-record`

Someone about to change a behaviour asks what the record says about it, in words of their own. The author may have written
"outdated" where they think "stale". `list` wants all the words in one title or heading, and more than a third of the searches we looked at found
nothing. A `grep` for several alternatives finds too much, in the order of the files. Half of all `grep` commands went through `head`.

### Rank by the words, and let the caller supply the synonyms

Any of the words is enough to be found, and rare ones count more. This is BM25, the usual formula of full text search. The caller is an
agent, which knows the language and what it is looking for. If it gives ten to twenty words, synonyms included, this finds as much as a language model
that compares meanings. The help and the handbook therefore ask for these words. Whoever gives two or three
gets a worse answer, and nothing tells them so except a last line that suggests other words.

A model would have brought dozens of packages or more, a file of 23 MB or more and, with the best known library, a native part fetched while building. Every project
that embeds `klarch` would pay for that, for a result no better than this in our record. A table of related words is small, and did no better either.
The time a model takes was no obstacle, since the owner would accept a minute.

A model did help where the question was a whole sentence without synonyms, by three to five questions of 28, or one or two of 25 in the stricter comparison.
Consider one if callers who cannot supply synonyms come to matter, such as people at a terminal, or if the record and the questions are in different languages, which
we did not try.

### Read the project again on every run

Reading and ranking take about 0.3 seconds in our repository. An index on disk would save part of that, and could answer from an
older state of the files.

### Keep the record apart from everything else

Comments, tests and documents outnumber the entries of our record several times, and are short. In one list they pushed entries out of the first
ten places when the question was a sentence or a few words. In two lists nobody has to choose beforehand where to look. The comments still matter, since some of the
statements that a change makes false stand there.

An entry stands once, for its best passage. The sentence below it lets a reader set a row aside without opening it. Changelogs are left out,
as they tell what was true in each release.

### Compare words without their endings, by a few rules

`removed` has to find `removing`. We wrote rules for the English plural, `-ed` and `-ing` in place of a dependency. A library with the complete
rules did no better, and without any rule two questions of 28 were lost with a few words and none with many. So the rules matter little. In another language the rules do little, and the search still finds equal words. A list of words to ignore, such as `the`, made
little difference, because words that are everywhere count almost nothing.

### What we left out

- **Following citations from the best results.** It brought in a few more related entries and moved the best one down.
  `klarch show` gives the citations of an entry that looks promising.
- **Searching for a draft passage by passage.** For a changed design it found the other entries of the same commit no better than the whole
  text did.
- **An option for one component or register.** Nobody has asked for it. An answer elsewhere is often what a reader did not think of.

### An answer can still be misread

The list cannot show that nothing else matters, so its last line says that something can be missing. An agent can also open the right entry and
set it aside, as in `issue@methodology@a-searcher-misjudges-an-entry-the-work-contradicts`. We have not measured whether the command saves
reading in real work. The owner finds it less needed since the record explains whole problems in one place, and expects the need to come back when a
project grows very large.

## Is this sentence gone? `subject:search-finds-a-phrase`

A session corrected a rule and claimed that the old wording was gone, after a plain `grep`. Three reviewers showed that it still stood in
two places, broken across two lines. Sessions wrote a search for this again each time, and one of them searched for one wording and
missed the same statement in another.

### Compare the words alone

`klarch search --phrase` ignores everything between two words: a line break, the sign of a comment, punctuation, emphasis. An underscore
inside a name counts, so a name in code can be found too. The text is compared with and without the targets of links, since a target interrupts the sentence
and can itself be what somebody renames.

At first we removed the signs that can begin a line, `/`, `#`, `>` and a few more. A reviewer then found sentences that the command called gone and that were
there. A quotation inside a comment has two signs, and a wrapped line can begin with a path or a heading's name, whose sign belongs to the
sentence. A list of signs would never have been complete.

A phrase can now also match where a sentence ends between its words. That costs a glance, and a missed place costs a false claim.

### Read every file, and count the others

The ranked search reads what `check` reads. Here a copy in a shell script, in a string or below a `[walk]` row matters just as much. So this reads the
whole text of every file that Git lists. It leaves out links and submodules, what is no UTF-8 text, and
the material of working documents and saved discussions, which nobody corrects. The last line counts them. A file that cannot be
read stops the command.

Generated files are read only if nothing else has the sentence. Otherwise each sentence of the handbook would be listed twice, and the copy has to be corrected at its source. But an agent
has AGENTS.md in front of it, and copies its sentence from there. The source writes the name of the command as a placeholder, and in a project that uses `klarch` the source is not
there at all. `nowhere` was false in both cases.

Some spellings are still missed, and we found them rare enough in our four projects: the escapes `\u{2014}` and `\x20`, an HTML entity or tag between two words, the placeholder of a format
string, `\r` in a path such as `target\release`, and an accent written as a character of its own. A sentence in Chinese or Japanese that is broken over two lines is missed too, since the break counts as a space.
A project in such a language would need that repaired.

It finds one wording. A statement in other words needs the ranked search and a reader. It takes no paths and no revision, which
an earlier issue asked for along with the commit messages of a range. We left these out of the first version, and somebody who misses one can add it.

### Why one command for both, and why not `list`

An agent learns the tools of a project from its instructions at the start of every session, so each further command costs all sessions
something, and the owner wants to avoid many commands with a similar purpose. One line that says that `search` finds records about a subject
or an exact sentence is enough, and `--help` has the rest. The option names the promise that changes.

`list` stays apart. It gives the titles of one register, all that have the words, while a ranked answer crosses the registers and is never
complete. In one command the reader could take one for the other.

The two modes of `search` share little code. Ranking cuts the parsed documents into passages, and a phrase is looked for in the whole text of each file.
