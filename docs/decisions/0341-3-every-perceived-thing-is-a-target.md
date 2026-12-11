# Decision 0341-3: Everything perceived on a tile is a target, cycled as a stack

- **Status:** accepted
- **Date:** 2026-12-11
- **Issue:** #341
- **Authorised by:** owner (@SSidey), design round on #341; merging this PR authorises it
- **Supersedes:** none

## Decision
1. A **target** is one `abhelm-api` type: `Target::Percept(PerceptId)` or
   `Target::Ground(TilePosition)`. Commands that act on something name a target.
2. Everything perceived on a tile is its **tile stack**: its percepts in percept id order,
   then its ground. The play session's **look cursor** moves over tiles in sight; a cycle
   intent (a key, a scroll wheel) steps through the stack under it. The target is the
   stack entry the cursor rests on.
3. The **controlled character is perceived** like anything else: a percept on its own
   tile, marked `is_self`. It can be inspected and targeted.
4. Brush and trees stay grounds this slice. When things on the ground become things
   (placed entities), they join the stack as percepts; `Target::Ground` still means the
   ground.

## Rationale
The owner's requirement is that everything within a space is perceivable and targetable,
grass as much as a wolf standing on it, and the character themself. One target type with
two shapes keeps one path through commands and Inspect; the stack makes "a wolf on grass"
two targets without a special case.

## Alternatives

| Option | Reason rejected |
|---|---|
| Every tile's ground as a percept | One shape, but a percept and an id per tile in sight |
| Make brush and trees things now | A thing kind with no body plan, more than the slice needs |
| A tile-only target, the frontend picks what's on it | The frontend would decide what a command acts on |

## Consequences
- `PerceivedView` no longer keeps `character_at` apart from the percepts; the self percept
  holds it (a step may keep the field as a derived convenience).
- A command naming a percept id no longer perceived, or a tile out of sight, acts on
  nothing: the time is spent (Decision 0341-5), never a refusal that reveals truth.
