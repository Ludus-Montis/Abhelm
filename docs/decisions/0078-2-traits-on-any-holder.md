# Decision 0078-2: Traits are listed on any holder, expanded at spawn, and queried both ways

- **Status:** accepted
- **Date:** 2026-12-07
- **Issue:** #78 (settles #68)
- **Authorised by:** owner (@SSidey), design round on #78
- **Supersedes:** none

## Decision
1. **Holders.** A trait may be held by a creature, by one of its parts (Decision 0078-3) or
   by an item. A trait that concerns the whole creature (`fiendish`) is held by the
   creature, not by an extra part.
2. **Listed, then expanded.** A content entry's `traits` is a set of trait ids with levels.
   The checked entry keeps exactly that **listed** set. The sim expands it through the
   trait registry when the holder spawns, and again whenever the holder gains or loses any
   trait, a grouping trait included. Removing a trait drops what it conferred, unless it is
   listed directly or conferred by another trait still held. Where a trait arrives more than
   once, the higher level wins.
3. **Grouping and mechanical traits are one kind.** A trait may confer other traits
   (`fiendish` confers `fire_affinity 2`), carry modifiers, or both. Every trait, grouping or
   not, can be queried by id on its holder.
4. **Effects run both ways between parties.** A modifier may act on its own holder or on
   another party to an interaction, and may be conditioned on the traits of any party:
   - a ring confers `+1 strength` to whoever wears it (item to creature)
   - a creature's spear attacks gain fire damage (creature to item use)
   - a `holy` sword does more harm to targets holding `fiendish` (item against target)

   What a modifier is and how modifiers combine stays open in #67. This Decision only fixes
   that its design must allow every direction above.

## Rationale
The owner's "holy against fiendish" example, plus the ring and the spear, need traits to be
visible across holders in both directions. Keeping the listed set makes runtime gain and
loss well-defined, and lets `explain` say which traits were listed and which conferred.
Since there are no templates (Decision 0078-1), #68's merge-or-override question
disappears.

## Alternatives

| Option | Reason rejected |
|---|---|
| Store the expanded set at load | Loses listed against conferred; runtime removal can't tell what to drop |
| Grouping traits and mechanical traits as separate kinds | The owner wants both and wants them to interact; one kind is the general rule |
| Grouping traits fixed at spawn | A special case without an owner's reason; "becomes fiendish" is a gain like any other |
| A body "core" part for whole-creature traits | Adds anatomy where the creature itself already holds them |

## Consequences
- `CheckedCreature` gains `traits` (listed). The registry's `expand` serves spawn and
  runtime changes alike.
- Items hold traits once items reach content. Parts hold them once bodies do (#81).
- #67 must design modifiers with a target party and conditions on any party's traits.
