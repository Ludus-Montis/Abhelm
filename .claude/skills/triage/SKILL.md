---
name: triage
description: "Run an Abhelm triage session: review open needs-triage issues with the owner, group duplicates, set horizon, area and Priority, route each to a design round, to build, or to closing, and surface question issues whose Raise-when trigger now matches. Use when asked to triage, groom or prioritise the backlog ('what's waiting?', 'let's triage'), or when invoked as /triage."
---

# Triage

You propose; the owner decides. You never close an issue yourself.

1. **Gather.** List open issues labelled `needs-triage`, and open `question` issues:
   `gh api 'repos/Ludus-Montis/abhelm/issues?state=open&labels=needs-triage&per_page=100' --jq '.[] | "\(.number) \(.title)"'`.
   Read each body; skim, don't echo.
2. **Check triggers.** For each `question` issue, does its **Raise when** now match (a merged
   spec, a slice that is next, a date passed)? List those first.
3. **Propose, in one table:** issue, duplicate of (if any), horizon (`H1`–`H4`), area, a
   suggested Priority (P0–P3), and route:
   - **design:** unsettled, or feel/design feedback → which upcoming design round
   - **build:** a defect against a spec as written → the spec and step it belongs to
   - **close:** done, duplicate or won't do (the owner closes it)
4. **Ask the owner** to confirm or change the table (`AskUserQuestion` for the uncertain
   rows, recommendation first).
5. **Apply what was agreed:** add labels (`gh api repos/Ludus-Montis/abhelm/issues/N/labels -f 'labels[]=…'`;
   only existing labels), remove `needs-triage`
   (`gh api -X DELETE repos/Ludus-Montis/abhelm/issues/N/labels/needs-triage`), and comment the route on each issue. **Priority is set on the Project by the
   owner** (priority-sync copies it back). List the Priority values for them to set, unless
   a Project tool is available to you.
6. **End** with: the issues routed to design (the next `/design-round #N` to start), any
   defects ready to build, and the closes the owner should make.
