---
kind: task
---
# Write a reference on designing tools that agents use

The owner wants to hold a design session "to try to formulate a few useful principles and remarks about writing tools aimed at agents, and make that
into a published reference of our handbook". They asked for this issue on 25 December 2026, for "one of these days". "It is
important for us because most of our tools are aimed at agents, but it can serve anyone too."

## The remark it starts from

The owner made it when they accepted the output of `klarch list`, which had replaced two other commands.

> these commands are mostly intended at usage by agents. And they are not standard knowledge that agents learn of. They only learn about it fresh in
> each session from documentation. Hence an api change there never breaks anyone's habits.

They "think there are quite a few more aspects that specifically apply to cli tools written for agentic use".

In the session, ask how far this goes. Agents have no habit to break, but three things can still hold an old command, namely a project's own
instructions, its scripts, and a session that read the old documentation before the upgrade. An agent also guesses. It expects what other
tools do, as `design@cli@init-follows-cargo-init` assumes.

## Material for the session

We proposed these. The owner has not discussed them as a set. Each comes from something we met in our own tools.

| Question | Where we met it |
| --- | --- |
| When is a tool worth the documentation that brings it to agents? The owner says this has "lots of aspects to account for". | `design@methodology@improvement-opportunities` |
| How long may an answer be, and how does the reader learn that it was cut? | `design@query@list-finds-what-show-reads`, `design@query@show-prints-whole-unless-asked-without-supplement` |
| What does an empty or successful answer lead an agent to believe? | `design@knowledge-architect@attention-after-automation`, `design@query@reverse-lookup` |
| What should a refusal say, when the agent will act on it at once? | `design@check@finding-names-the-repair` |
| Which output may change freely, and what do scripts need to be stable? | `design@knowledge-architect@printed-output-internal-unless-named`, `design@cli@exit-code-ladder` |
| What goes in the help, and what in the instructions? | `design@cli@what-belongs-in-the-help` |
| What if the agent's shell hides a failure or leaves a command running? | `grounding@harnesses@bash-tool-shell`, `grounding@harnesses@commands-outliving-an-agent` |
| When should one call answer several questions, or one command several needs? | `design@query@show-several-references`, `design@query@search-finds-a-phrase` |
| How do we learn which tools agents misuse? | Counts from saved sessions, as in `issue@query@record-queries-through-mcp` |

## What to decide

- Which of these are principles that would help someone design another tool, and which are only choices of ours.
- Who the reference is for. The owner sees it as useful to anyone, so it cannot assume our tools.
- Whether it covers command lines alone, or also servers that offer tools through MCP.
