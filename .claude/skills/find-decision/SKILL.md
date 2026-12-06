---
name: find-decision
description: "Find the Abhelm Decisions that settle a topic and return their numbers and one-line rulings, without loading every Decision into the conversation. Use when asked which Decision covers something ('did we decide the tick length?'), before proposing a change that may contradict one, or when invoked as /find-decision."
argument-hint: "[topic words]"
allowed-tools: Read, Grep, Glob
context: fork
agent: Explore
---

# Find the Decisions on a topic

The topic is: **$ARGUMENTS**

You start with no conversation history; everything you need is in the repo.

1. Search `docs/decisions/INDEX.md` for the topic's words and close synonyms (Grep,
   case-insensitive), then search `docs/decisions/*.md` bodies the same way.
2. Read at most the five best matches in full (they are short).
3. Follow any `Superseded by` line to the Decision that replaced it.
4. If none bears on it, check `docs/design/` for a leaning or open status on the topic.

Return only this, best first:

| Decision | Ruling in one line | Status |
|---|---|---|

Status is `in force` or `superseded by NNNN`. If nothing bears on the topic, say so in one
line, and name the closest `docs/design/` section and its status.
