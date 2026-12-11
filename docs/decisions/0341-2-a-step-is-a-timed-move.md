# Decision 0341-2: A step is a timed move in eight directions, never refused

- **Status:** accepted
- **Date:** 2026-12-11
- **Issue:** #341
- **Authorised by:** owner (@SSidey), design round on #341; merging this PR authorises it
- **Supersedes:** none

## Decision
1. `Command::Move(Direction)` asks the controlled character to **step** one tile in one of
   eight directions. In the sim it is an action, `Action::Step(Direction)`.
2. A step's duration is its length divided by the mover's **walking pace**: the tile size
   for an orthogonal step, the tile size × √2 for a diagonal one. The walking pace is a
   speed (`Speed`, metres per second in content), authored for now on whatever can walk
   (the scenario's character); speed derivation (design 03) replaces the authored value
   later.
3. A step is **never refused** up front. It resolves at its end: the mover enters the tile
   if it is on the map and holds no body; otherwise the mover stays. Either way the time is
   spent and the clock moves on.
4. Ground kinds don't block movement yet.
5. Travelling to a chosen tile (pathing) is a later design (#352).
6. `Direction` is a step on the tile grid, as `TilePosition` is a place on it: both are
   the grid's types, not a new assumption that space is 2D (Decision 0342-1). When the
   sim's space gains height (#213), `Direction` gains vertical steps with `TilePosition`.

## Rationale
One rule over every step: the diagonal costs more by the same length-over-pace rule, not a
special case. Refusing a step into an unseen body would tell the player something the
character cannot perceive; spending the time and staying is what the character would
experience (the owner: "step is spent, the tick moves over so time still passes").

## Alternatives

| Option | Reason rejected |
|---|---|
| Four directions, a fixed duration | Grid-shaped, and a constant to unpick |
| Move to a tile, pathed by the sim | Pathing is its own bounded-work design; later |
| Refuse a blocked step | Leaks an unseen occupant through the refusal |
| Trees block now | More to decide; not needed to walk, target and slay |

## Consequences
- `abhelm_quantities` gains `Speed` if it lacks it (Decision 0009-2).
- Two steps into the same tile resolving on the same tick are applied in the ordered apply
  (Decision 0004-2): the first by apply order enters, the second finds it held and stays.
