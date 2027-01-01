# What a tool's result was taken to show

## When did a passing tool hide a fault, and who claimed too much? `subject:what-a-pass-hid`

On 1 January 2027 an investigator looked for cases where an agent claimed more from a tool than it had established. It matched about 20 patterns against the 4256 commit messages
on all refs and the local transcripts. 1177 sentences named a tool of ours with a result, and it read the first 330 characters of 110 of them, picked at random.

### No message was found that said a check had verified a meaning

None of the 110 did, and no pattern found one elsewhere. Most were plain and true, such as "`check` passes". The closest were 31 messages which reported that the form check of search reports had passed, some of them beside claims that every entry was graded. Patterns miss paraphrases, and a claim that was only worded more strongly because
a check had passed would leave no trace. Transcripts from before December were mostly deleted. The owner had seen a few such claims, and calls them "really rare".

### Our own descriptions said too much

From 1 October to 4 November 2026 the root instructions said "The checker verifies that a project's documents stay consistent with its code and with each other". The help of the program offered to say
"whether it still holds" until 21 December. Whether that led any agent to a wrong claim is not known.

### Faults that a pass hid

| Tool | What the result hid | Found by |
| --- | --- | --- |
| Citations | A script redirected citations in 27 files. All resolved, and six supported something that the new text did not say (687ce0656). | A reviewer |
| The form check of search reports, since retired | Two of 25 searchers had seen about 40% and 30% of their lists, and their reports passed (1ee3fbadd). | Measuring the transcripts |
| `show` | It said that nothing referred to a subject, while the one file that cited it could not be read (9ae49c0fd). | |
| Mutation runs | A full disk read as two caught mutations (10b910128). | A second run |
| Gates | All passed, and a fresh clone did not compile (an early version of e50ec6650). | |

We did not look whether somebody had claimed more in these cases, apart from the citations, where nobody did. An empty cell means that we did not look how the fault came out.

### What was done about them

Where an answer misled, the output was changed. `show` refuses when it cannot read a file, and `mutate` prints its evidence beside the verdict. Other faults were repaired in the tool itself, and the form check was dropped.
Repeating a rule in our instructions did not end false claims, per `habit@agents@states-false-things-with-confidence`.
