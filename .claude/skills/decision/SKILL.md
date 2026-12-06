---
name: decision
description: "Draft an Abhelm Decision record (docs/decisions/NNNN[-k]-slug.md, numbered by its issue) or a superseding one, plus its INDEX.md line, for the owner to authorise by merging. Use when a choice has been settled with the owner and needs recording, when asked to supersede or amend a Decision, or when invoked as /decision. Never edits an existing Decision's text."
argument-hint: "#<issue> <title> | supersede <NNNN-k>"
---

# Drafting a Decision

Rules: `docs/decisions/README.md`. Only the owner authorises; the merge of the PR carrying
the draft is that authorisation.

1. **Find its issue.** A Decision is numbered by the issue that raised it. With no issue,
   create one (`/capture`). If the issue already has Decisions, take the next `-k`.
2. **Check the ground:** read `docs/decisions/INDEX.md` and every Decision the new one
   touches. If the new choice contradicts one, it must **supersede** it explicitly. Never
   quietly diverge.
3. **Write it** from the template: Decision, Rationale, Alternatives (with the reason each
   was rejected), Consequences. For a special case in simulation rules, record the owner's
   reason. Keep it to what was decided; the discussion stays out.
4. **Superseding:** the new file names `Supersedes: Decision MMMM`. Under the old file's
   title, add only `> Superseded by Decision NNNN on YYYY-MM-DD.` Change nothing else in it,
   and set its INDEX.md status to `superseded by NNNN`.
5. Add the INDEX.md line, in number order.
6. It ships in the current design round's `docs:` PR, or on its own `chore/decision-<slug>`
   branch, with `Closes #N` when it settles the issue.
