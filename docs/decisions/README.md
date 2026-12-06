# Decisions

Settled design and process choices, one file each. Read `INDEX.md`, then only the
Decisions you need. The rules come from Decision 0002-5.

## Rules
1. **Numbered by the issue that raised it:** `NNNN-slug.md`, where NNNN is the GitHub issue
   number, zero-padded to four digits. Several Decisions from one issue are `NNNN-1-slug.md`,
   `NNNN-2-slug.md`, and so on (Decision 0002-6).
2. **Never edited.** Not for a typo, not to clarify. A change is a new Decision that
   supersedes the old one.
3. **Superseding needs the owner.** A superseding Decision names `Supersedes:` and
   `Authorised by:` the owner. An agent may draft one; only the owner authorises it.
4. **A superseded Decision is marked, not removed:** add one line under its title,
   `> Superseded by Decision MMMM on YYYY-MM-DD.`, and change nothing else.
5. **None is ever deleted.**
6. **`INDEX.md` lists every Decision** with its title and status. `cargo xtask decisions`
   generates it and checks rules 2, 4 and 5 against the base branch (`docs.yml`). When it
   reports the index stale, copy the index it prints into `INDEX.md`.

A Decision PR merged by the owner is the owner's authorisation.

## Template

```markdown
# Decision NNNN: <short title>

- **Status:** accepted
- **Date:** YYYY-MM-DD
- **Issue:** #NNNN
- **Authorised by:** owner (@SSidey)
- **Supersedes:** none | Decision MMMM

## Decision
<what is decided, stated plainly>

## Rationale
<why>

## Alternatives

| Option | Reason rejected |
|---|---|
| ... | ... |

## Consequences
<what this commits future work to; what remains of a superseded Decision>
```

A Decision that introduces a special case in simulation rules also records the owner's
reason for it (`docs/process/sim-rules.md`).
