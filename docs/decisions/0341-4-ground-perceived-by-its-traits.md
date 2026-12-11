# Decision 0341-4: A ground is perceived by its visible traits and recognised like a creature

- **Status:** accepted
- **Date:** 2026-12-11
- **Issue:** #341
- **Authorised by:** owner (@SSidey), design round on #341; merging this PR authorises it
- **Supersedes:** none

## Decision
1. A ground lists **traits** in content (Decision 0078-2: traits on any holder), such as
   `foliage_covered`, `short`, `green` for grass. Sight reveals its visible traits.
2. A tile in sight carries a **perceived ground**, not the ground's key: a description
   (Decision 0297-2) whose descriptors are the visible traits and whose identification is
   the held ground subject matched by best overlap (Decision 0137-2), or none.
3. The scenario seeds which grounds the character holds, as it seeds creatures (Decision
   0137-5). An unheld ground reads only as what is seen ("low dense green foliage"), a
   held one with its identification ("short green foliage: grass").
4. The content's ground description text stays truth-side.
5. A frontend draws a tile from its perceived ground: by its identification when held, and
   by a mark for seen but not known otherwise (Decision 0275-5).

## Rationale
The owner: Inspect on the ground shows "just whatever they see (or otherwise sense) and have
knowledge of, e.g. the ground is covered in dense short green foliage (grass?)". Reusing
traits, recognition and descriptions makes ground one more thing the character reads
through what it knows, with no rule of its own. It also closes a leak: a tile in sight
carried its ground key, truth the character may not hold.

## Alternatives

| Option | Reason rejected |
|---|---|
| Inspect shows the ground's display name | The character would know every ground: a special case |
| Ground features as their own element kind | A second recognition path beside traits |

## Consequences
- Replaces the ground key on a tile in sight (Decision 0137-3's "tiles in sight, each with
  its position and ground kind"): the tile now carries its perceived ground.
- The glyph map's ground glyphs come from identification; every existing golden frame
  changes once.
