---
name: capture
description: "Turn an idea, bug, out-of-scope find, open question or 'remind me when…' into a GitHub issue on Ludus-Montis/abhelm, labelled needs-triage, without acting on it. Use when the owner says 'capture that', 'make an issue', 'remind me when…', 'park this', when a design question can't be settled in this session, or when you notice something outside your current step; or when invoked as /capture."
argument-hint: "<what to capture>"
---

# Capturing an issue

One issue per item. Don't fix the item, and don't widen your current work to include it.

1. **Search first** for a duplicate:
   `gh api -X GET search/issues -f q='repo:Ludus-Montis/abhelm is:issue is:open <words>' --jq '.items[] | "\(.number) \(.title)"'`.
   If one exists, comment on it instead.
2. **Write the body**, standalone (the next reader has none of this conversation):
   - what and why, in two or three sentences
   - where it came from (the PR, issue, session or doc section)
   - for a question: the options known so far, and **Raise when:** the trigger to bring it
     back (a spec, a feature, a date, or "next design round")
   - for a bug: steps to reproduce, expected against actual
   - end with the footer from CLAUDE.md's GitHub rules
3. **Create it:**
   `gh api repos/Ludus-Montis/abhelm/issues -f title='<short imperative or question>' -F body=@<file> -f 'labels[]=needs-triage'`,
   adding `-f 'labels[]=question'` for a question or `-f 'labels[]=bug'` for a bug. If a
   label doesn't exist yet, leave it out and name it in the body (`github-sync` creates
   labels; agents don't).
4. Reply with the issue's link in one line, and carry on with what you were doing.
