# Cold reading at 5371f980d

I received the owner's checkout instructions, including AGENTS.md, without the discussion behind the work. I checked the assigned checkout's revision and matching AGENTS.md. I read Review, Record, Plan, Author and Contribute in the delivered handbook and followed the transcript pointers in Investigation and the role index. I used the brief in brief.md. I did no build, history lookup, transcript access or execution trial. My conclusions concern what readers can decide from the instructions.

## Can I start from a small plan?

I had to guess whether an independent reader must see a short plan before I use it. Suppose I outline a contained diagnostic fix, implement it myself and integrate the fix with tests. No owner decision, handoff or separate plan contribution occurs. AGENTS.md lines 271–277 tells me to have a plan examined before building on it. Review lines 69–79 expressly leaves this to me and allows that very example to go ahead without review of the plan. I would take Review as the detailed guidance and proceed. Another reader could reasonably pause for a reviewer because AGENTS.md gives an unqualified direction under independent review and its handbook key includes explicit requirements outside essential sections. The later invitation to choose timing can mean any time before building. This is a demonstrated ambiguity under Author's obligation and discretion criteria. Aligning the entry point with Review would remove the guess.

## What changes with a substantial plan?

For a migration handed to another contributor I would take the strong recommendation and seek early scrutiny while choices remain open. I would ask a cold reader to try a migration from the plan, challenge its premises against existing commitments, and separately ask a transcript reader to check any settlement with the owner. Review lines 284–309 makes the latter mandatory as a design discussion concludes or after substantial autonomous work, even if I skip a discretionary reading of the plan.

The important boundary is a plan merged by itself for another team, explicitly possible in Plan lines 325–327. I read the essential integration conditions in AGENTS.md lines 301–307, Review lines 14–24 and 40, and Contribute lines 22–28 as requiring independent review of that contribution, including the cold question for a handoff. Review line 69 read in isolation could suggest I can skip that too. Clarifying that the choice concerns review before carrying out a plan would help without weakening the integration rule. No historical evidence was consulted to establish whether any further exception was intended.

## What about finished work?

Both nontrivial fixes and migrations need independent examination before integration. A plan review cannot satisfy it. For the diagnostic I would run applicable checks and give a general reader correctness, test sensitivity and user consequences. For the migration I would divide specialist questions and ensure someone examined interactions. I would check repairs and identify genuinely new questions, with discretion over repeating a reading of a repair. I could find the exceptions for typos and observation-only issues. No need to invent a review count or require every specialist for a small fix.

## Could I recover an older exchange?

Yes, as a procedure. Record lines 676–709 led me to use cargo klarch transcript list --limit all --containing 'words the owner typed' when the same phrase matched more than twenty sessions. With only a topic I could try Investigation lines 127–132 and inspect candidate lines. I would verify the question, answer and subsequent qualifications, use the bounded show example with --conversation --full --redact, check for consequential dialogue in --tools separately, inspect attribution and publication safety, and keep the result with plan material or in the dated archive as appropriate. A missing result would not disprove an exchange.

Minor wording risk at Record lines 684–686. “It leaves out tool calls too” immediately follows the sentence about --full. I inferred that “It” means the conversation selection. Naming --conversation again would avoid implying that --full drops tools, particularly since Review lines 316–317 combines --tools and --full. I did not verify runtime semantics. Preserve the limit override and the warning about decisions made through dialogs, which affect the completeness of the evidence.
