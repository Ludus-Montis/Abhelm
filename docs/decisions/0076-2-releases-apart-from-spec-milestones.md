# Decision 0076-2: Releases are cut by version, never by a spec's milestone

> Superseded by Decision 0344-4 on 2026-12-11.

- **Status:** accepted
- **Date:** 2026-12-07
- **Issue:** #76
- **Authorised by:** owner (@SSidey)
- **Supersedes:** none

## Decision
`release.yml` proposes a changelog PR when the owner runs it by hand (with a version, or
none for Unreleased), or when a milestone titled as a version (`v0.1.0` or `0.1.0`)
closes. A spec's milestone closing never cuts a release, and any other title is skipped
with a notice. The workflow uses GitHub-owned actions only, pinned to a full commit SHA,
and installs git-cliff from PyPI at a pinned version.

## Rationale
The workflow took any closed milestone's title as the version, so closing
`Spec 0003: Project infrastructure` would have tried to tag `vSpec 0003: ...`. Spec
milestones now close on their own (Decision 0076-1), so the two must not share a trigger.
Its third-party actions were also outside the Actions policy that every other workflow
keeps, and the policy stops such a run before it starts.

## Alternatives

| Option | Reason rejected |
|---|---|
| Releases by hand only | A version milestone is a useful way to gather a release's work; keeping it costs one check |
| Map a spec milestone to a version | Specs aren't releases: several may make one, and infrastructure makes none |
| Keep the third-party actions | The Actions policy blocks them, as it did CI before it moved to GitHub-owned actions |

## Consequences
- A changelog PR opened with `GITHUB_TOKEN` starts no checks; the owner pushes to it, or
  closes and reopens it, to run them.
- Decision 0002-8 (changelog generated) stands: only what starts a release changes.
