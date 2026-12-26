# Searching a project

Measured on 26 December 2026, before `klarch search` existed, at c18756b66 unless a row says otherwise. An agent collected the searches,
and another surveyed the engines.

## Which way of searching finds the entry that matters? `subject:ways-to-search-a-record`

### How sessions searched without it

An investigator read the commands of 982 sessions that ended on 23 December or later, 885 of them in this project, most of them subagents.

- An investigator ran 33 `grep` commands in the median session, and took in 545 KB of text over all its tools.
- Of 979 `grep` commands whose output could be told apart, 6% found nothing and 34% gave 40 lines or more. Half of all were piped to `head`.
- 37% of the searches with `klarch list <words>` found nothing. 17% of the investigators here used it.
- About a third of the `grep` commands looked for a name in code. For those `grep` is exact, and ranking has nothing to add.

### Real questions with a known answer

The investigator also took 29 questions of this project from transcripts, each as it was written before the answer was known, with the entries or
files that turned out to matter. In 28 of them one of these was an entry of the record. A second agent, which saw the questions alone, wrote search words for each: two to five
as for an ordinary search, and ten to twenty with synonyms. The table gives how often a right entry was among the first ten. One question
is about 4%, so smaller differences mean nothing.

| Search over the record | Question as written | 2 to 5 words | 10 to 20 words |
| --- | ---: | ---: | ---: |
| Every word has to occur | | 43% | |
| BM25 | 54% | 75% | 79% |
| `shimmer`, a table of related words of 1.3 MB | 57% | 71% | 79% |
| `bge-small`, a language model of 33 MB | 64% | 68% | 68% |
| BM25 and `bge-small` together | 71% | 71% | 79% |

In 8 of the 29 questions one of the right entries was written only after the question, perhaps by the same session in the same words. That favours the comparison of
words. A reviewer ran the comparison again without those entries, over the 25 questions that remained.

| Search over the record | Question as written | 2 to 5 words | 10 to 20 words |
| --- | ---: | ---: | ---: |
| BM25 | 52% | 68% | 72% |
| `bge-small` | 56% | 64% | 60% |
| Both together | 60% | 68% | 72% |

The agent also wrote two sentences that the right entry might say. BM25 found 71% with these, where the words found 79%. Published
comparisons prefer such sentences.

`klarch search` as first built had a right entry among the ten of the record, or a right file among the ten others, in 83% of all 29 with the ten to twenty words, in 76% with
two to five and in 69% with the question as written. The second list makes this easier than the tables above.

With the entries of three other projects mixed in, BM25 found as many with ten to twenty words. That made the record twice as large, but the new entries concern other subjects. A
record that grows on its own subject would be harder.

### Variants of the same ranking

Tried on the 28 questions, in the first ten. The words are the ten to twenty unless a row says otherwise.

| Variant | Result |
| --- | --- |
| Comments and documents in a list of their own, in place of one list for all | 72% in place of 62% with a few words, 62% in place of 45% for the question as written, no difference with many words |
| The complete English ending rules, in place of our few | 79% in place of 82%, and no difference otherwise |
| No ending rules | 82% in both, and 68% in place of 75% with a few words |
| A list of words to ignore | One or two questions more or fewer |
| Entries linked by a citation moved up | 66% of all right entries in place of 59%, and a right one first in 21% in place of 36% |

### Issues and the entries that closing them changed

For 140 issues closed since 8 December, the text of the issue was the question, and the designs and findings that the closing commit changed were the
answers. A commit also changes entries for other reasons, so only the comparison counts.

| Ranking | A right entry first | In the first ten |
| --- | ---: | ---: |
| By the number of shared words | 11% | 44% |
| BM25 | 36% | 59% |
| BM25 with more words taken from the best results | 34% | 58% |
| The best of five models that compare meanings, `bge-small` | 31% | 57% |
| BM25 and `bge-small` together | 34% | 60% |
| BM25, then entries linked by a citation | 33% | 59% |

### Drafts

For 146 commits that changed several entries, the changed text of the main one was the question, and the other changed entries were the answers. BM25 had
42% of them in the first twenty with the whole text, and 43% when each paragraph was searched alone and the lists were joined. Following every citation to or from the main
entry reached 20%. The investigator tried the added Markdown of whole commits as the question, and found an entry in the first twenty for 4 of 8.

### What the engines would cost

Measured as separate programs, with other work running on the machine.

| Way | Packages | What it brings along |
| --- | ---: | --- |
| BM25 with a library for word endings | 9 | |
| `tantivy`, a search engine | 105 | |
| `shimmer` through `model2vec-rs` | 79 | 1.3 MB in the program |
| A small language model through `rten` | 41 | A file of 23 MB |
| `fastembed` | 281 | The model, a C compiler and a native library that its build downloads |

### Limits when using this for another project `tag:applicability`

The record was in English, and agents wrote both the questions and the search words. One agent chose the questions and judged which entry
mattered. On programming questions of a public
collection, a language model, `arctic-embed-xs`, found much more than BM25, and on scientific and medical ones it found less. So measure again before
applying the result to a record of another kind.

### How to repeat it

Take questions from transcripts with `klarch transcript search`, and write down the entry that answered each. Give the questions alone to an agent
that writes the words. Run `klarch search` on them and look for the entry in the first ten rows.
