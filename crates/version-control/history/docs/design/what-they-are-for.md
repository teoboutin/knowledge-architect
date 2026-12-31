# What the commands are for

## What do agents need when they change past commits? `subject:changing-past-commits`

Agents commit often while they work, so that nothing is lost. A
reader wants fewer commits, each with one purpose. The owner put it that the two "are not
always compatible, which further justifies the need of rewriting".

### Git's own ways expect a person

The owner reported that agents often struggle here, since most methods "are more based
on interactive tools for humans". Before these commands, each agent wrote a procedure of its own.

| Date in 2026 | What happened |
| --- | --- |
| 7 October | Three scripted rewords changed nothing, and nothing said so. An empty diff looked like success. |
| 19 October | `rebase --continue` deleted two lines of a message that began with `##`. |
| 2 November | A series of cherry-picks amended the wrong commit. |
| 14 November | Three agents wrote three procedures for the same task. The harness had refused `rebase -i`. |

So a command takes everything as arguments, shows what it will do, and says what
it did.

### What people use

These are the commands that agents ran on this machine between 6 and 23
December 2026. The counts are approximate. A second search found about two thirds as many.

| Command | Runs with `--apply` |
| --- | ---: |
| `reword` | 180 |
| `squash-scattered --fixups` | 30 |
| `move-commits --onto` | 20 |
| `squash-scattered` naming commits | 1 |
| `move-commits --after`, `list-large-paths` | 0 |

Part of the rewording came from old rules of ours that asked for exact messages.

`list-large-paths` comes from a tool for people who clean up someone else's
branch, with large files added and removed. The owner expects to use it together with `prune-dead-paths` in projects that commit larger files on purpose, per
`design@history@what-a-prune-removes`.

### Rebasing onto a main that has moved

`move-commits --onto origin/main` does it. The owner expected it to
be "rarely useful", because of conflicts. In a sample of 20 runs, 14 went through. Unlike
`git rebase` it writes the generated files again, and it leaves nothing half done.
See `design@history@when-a-rewrite-stops` for the others.

### They leave the judgement to the agent

Which commits belong together depends on what they are for, and no command
can tell. The owner does not expect commands to give a branch a good shape. They carry out
the choice.

### What we left out on purpose

- **Merge commits.** A range that holds one is refused, per `assumption@linear-branches-to-rewrite`. A replay would drop one
  of its parents.
- **A rebase started by hand.** Helping with one that stopped has no natural end, the
  owner said.
- **JSON and colour.** The reader is an agent. The owner asked for plain, short text.
- **Any need for our manifest.** The owner uses the same command in other repositories. There it
  needs `--base` and writes no generated files. So the crate does not know the
  checker. See `design@version-control@git-tools-stand-alone`.

- `relies-on` `design@version-control@git-tools-stand-alone`
