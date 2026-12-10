---
name: cascade
description: "Run Abhelm spec steps without the owner starting each by hand: a coordinator session starts one fresh cloud session per ready step (every ready step at once, no cap), keeps one cascade record issue, and starts more as steps report back. In fully auto mode (only when the owner says so) it pulls from every ready step by Project Priority. Use when asked to cascade a spec, 'run the steps back to back', 'go fully auto', 'keep going on your own', 'pick up cascade #N', 'how is the cascade doing?', or when invoked as /cascade."
argument-hint: "#<spec issue> | auto | continue #<cascade issue> | status #<cascade issue> | stop #<cascade issue>"
---

# Running a cascade

Each step still runs in its own session (`/implement-step`), and the owner still merges
every PR. The coordinator starts sessions, keeps the record and waits. It never builds a
step itself and never merges. Rules: `docs/process/workflow.md` ("Build").

**Models.** The coordinator only does bookkeeping, so it runs on Sonnet: the owner picks
Sonnet when starting `/cascade`. Step sessions run on Sonnet too, unless their step says
`**Model:** opus`. Design rounds stay on Opus.

## Modes
- `/cascade #NNNN`: the steps of spec NNNN.
- `/cascade auto`: **only when the owner has said so in this conversation.** It covers every
  ready step issue across specs, in Project Priority order (ties: spec step order, then
  issue number). It never runs a design round.

## The record
One issue labelled `cascade` (titled `Cascade: spec NNNN` or `Cascade: auto`). The
coordinator is the only writer of its body and edits it in place. Step sessions write only
comments. The body:

```markdown
**State:** running | paused | blocked on <what> | done
**Mode:** spec NNNN | auto
**Standing rules (owner's only):** stop at <step / when only merges remain>; stacking allowed on one unmerged need; splits allowed
**Ready:** <step — base>
**Running:** <step — session link — check id>
**Done:** <step — PR link — outcome>
**Waiting on the owner:** <merges, questions, design rounds>
**Still to come:** <steps whose needs aren't met>
**Gotchas:** <anything a step session must know>
```

The first word of **State** also sets the record's Project Status
(`.github/workflows/cascade-status.yml`): `running` is In progress, `paused` or `blocked` is
Next, `done` is Done. Keep that word exact.

The record is **blocked by** each step issue it covers: a GitHub issue dependency, so the
record links every step and shows how many are still open. A step issue can't be a sub-issue
of the record as well, because it already has its spec's issue as its parent (Decision
0002-7). Link a step with:

```bash
gh api repos/Ludus-Montis/abhelm/issues/<record>/dependencies/blocked_by -F issue_id=$(gh api repos/Ludus-Montis/abhelm/issues/<step issue> --jq .id)
```

`issue_id` is the step issue's database id, not its number. A link that already exists is
refused; that is fine.

## Working out Ready
A step is ready when:
- every step in its **Needs** has an open PR or is merged, with at most one unmerged (its
  base is then that PR's branch; otherwise `main`), **and**
- its **Touches** don't overlap a running step's (one path equal to or under the other).
  `README.md`, `docs/index.md` and the spec file don't count.
- In auto mode, also: it doesn't need a design round, and no open question blocks it.

## Starting
1. Create or read the record. Confirm the standing rules with the owner once, at the start.
   In spec mode, link every step issue of the spec as blocking the record (see "The
   record"). In auto mode, link each step as you start it.
2. For **every** ready step (no cap), `create_session` with:
   - `source_url` `https://github.com/Ludus-Montis/abhelm` and `source_revision` the step's base
   - `title` `Cascade #C: spec NNNN step <id>`, `tags` `["cascade:<C>"]`
   - `model` `"sonnet"`, or `"opus"` when the step has `**Model:** opus`
   - `prompt` exactly `Run the implement-step skill with these arguments: /implement-step
     #<step issue> (cascade #C)`, or `... /implement-step spec NNNN step <id> (cascade #C)`
     when the step has no issue. `create_session` refuses a prompt that opens with `/`.
     A stacked step adds: `This step is stacked on the unmerged PR #<n> (branch <base>):
     branch from it and target it as the PR base.`
3. Comment `Started step <id>: <session link>` on the record, and move the step to
   Running. Write the body once, then end the turn: the coordinator waits idle.

Schedule no fallback or backup check (`send_later`): step sessions report back, and the
owner runs `/cascade status #C` to look in. A wake after an hour idle rebuilds the whole
context for a check that usually finds nothing.

If `create_session` is refused for a depth limit, set State to blocked, post
`Start a new session with: /cascade continue #C`, tell the owner, and stop. Never retry in a
loop.

## Step sessions (the `(cascade #C)` suffix)
They build as `/implement-step` says. At the end, they:
- comment on the record: `Step <id>: done | blocked | failed — <PR link> — touched outside: <paths or none>`
- `send_message` to the coordinator session (its id is in the record's first comment)
  saying only that the step reported

A step that needs the owner (the spec is silent, a design choice, a pillar bent) reports
**blocked** and stops.

## Waking (a step's report)
1. Read the step's comment on the record; that is the truth. Move it to Done, adding any
   paths it touched outside its Touches.
2. **Blocked** → set State to `paused`, list it under "Waiting on the owner", notify the
   owner, and start nothing new until they answer.
3. Otherwise, work out Ready again and start every ready step.
4. Never start a step twice.
5. **Stop** when the stop point is reached, or nothing is ready and everything left waits
   on merges, design or the owner. Set State, then give the owner every PR in order
   (from Done) and what is waiting on them. In auto mode, use a push notification if one
   is available.

## Status, pause, stop
- `/cascade status #C`: summarise the record in five lines. For a Running step with no
  report, read its session's status (`get_session`); stalled or failed, tell the owner.
- `/cascade stop #C` (owner only): set State to `paused`, and start nothing more.
- A coordinator summarised more than once hands over: it posts
  `/cascade continue #C` on the record and stops.
