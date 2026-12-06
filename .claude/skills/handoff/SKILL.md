---
name: handoff
description: "Hand unfinished Abhelm work to another agent or a later session through GitHub (pushed commits, a draft PR, a hand-off comment), or pick up someone else's hand-off. Use when a session must stop before its work is done, when its context has been summarised more than once, when asked to 'hand off', 'wrap up for now' or 'continue #N', or when invoked as /handoff."
argument-hint: "[pick up #<PR or issue>]"
---

# Hand-offs

The remote is the only shared memory: a hand-off exists only once it is pushed.

## Leaving
1. Commit what you have on your Conventional Branch, even if red, with a `wip:`-free
   Conventional message (e.g. `test(sim): add failing wound-depth scenario`). Push it.
2. Open a **draft** PR if there isn't one (`/implement-step` step 6, with `-F draft=true`).
3. Post one comment on the PR (or on the issue, for a design session) from this template:

```markdown
## Handoff
- **Done:** <what is built and passing>
- **Next:** <the exact next action, and the command to start it>
- **Open:** <questions; link the issues you captured>
- **State:** <red/green; anything uncommitted or odd; branch base>
- **Touched outside the step:** <paths, or none>
```

4. Tell the owner the link and the next command. Say another agent has taken the work
   only if you started it and can give its session link. A local agent stops when the
   device does.

A design session hands off through what it wrote: the spec, the Decisions and the issues,
pushed in its `docs:` PR. Not a summary of the discussion.

## Picking up
1. Read the PR or issue, its latest `## Handoff` comment (the newest wins), and the step in
   its spec. Don't re-read the whole thread.
2. Check out the branch (`git fetch origin <branch> && git checkout <branch>`), and run only
   the test the hand-off names.
3. Continue from **Next**. Don't re-plan what the spec settles.
