# What agents do when they write code

## Old forms are kept for users who do not exist `subject:keeps-compatibility-for-nobody`

### Seen. The owner "regularly had to prevent" it, and nobody counted

Something changes, and the agent keeps the old version working beside the new one. It leaves an alias, a near copy of a
function, a reader for the old format or a fallback, without asking who would still use it. It still looks
careful when nobody asked for it. When a break is accepted, the same concern can come back as a wish to migrate every case automatically.

The owner's reports date from early December 2026 at the latest, and the third case from later that month.

- Agents kept compatibility for functions that were public only so that our own crates could call each other. See
  `design@methodology@consumer-interface-argued-from-goals`.
- They filled changelogs with changes that no user could meet, per
  `design@knowledge-architect@this-repository-s-consumer-interface`.
- The checker still accepted a block in AGENTS.md that no release ever had. Our test projects kept using it, so their tests passed on a
  layout that new projects do not get. See `principle@compatibility-and-converters-need-a-reason`.

The user who might still need the old form can be an invented one, as in `habit@agents@invents-a-ground`.

### What helps

- Asking who still needs the old form, and comparing with the last release instead of the last commit. Often no release had it.
- Saying which interfaces users are meant to rely on. One plausible reason for the habit is that nothing told the agents.
- Removing the old form in the same change when all its callers are ours.

0.12 had a flat rule against it, added on 6 December 2026. Whether it helped was not looked at. It excluded the adapter that lets two large parts change one
after the other. 0.13 prefers changing both sides together and allows that adapter. And some old forms do have users, or a promise that covers them. A project that promised to read its old files has
to go on reading them.
