# Decision 0342-5: The H1 look: soft tiles, figures as glyphs, nothing faded

- **Status:** accepted
- **Date:** 2026-12-12
- **Issue:** #342
- **Authorised by:** owner (@SSidey), judging spec 0342's mock stills on PR #395; merging this PR authorises it
- **Supersedes:** none

## Decision
The look the H1 map is drawn in, picked from the mock stills of spec 0342 step 1 (the
`detail` still in `docs/design/mocks/0342/`):
1. **Tiles** are soft: rounded cells in their ground's colour.
2. **A tile's object shows where it is made out.** A near tile draws its ground's glyph on
   its colour (grass, a tree, a camp). Beyond what the character makes out, only the colour
   remains (Decision 0342-6).
3. **Figures are glyphs.** The character and every percept are drawn as bare glyphs in one
   shared style, the character's `@` included: no disc, frame or badge behind them.
4. **Nothing on the map is faded or blurred.** No opacity, ghosting or blur stands for
   distance, distinctness or knowledge. Uncertainty shows as form (Decision 0342-6) and as a
   spread's area.
5. **No captions on the map.** What a thing is taken to be and what is perceived about it
   belong in Inspect, not as text under the figure.
6. **A spread** is drawn as a dashed area around the believed tile. Which percepts keep one
   (all of them, or only those the player chooses to watch) is open in #397.

## Rationale
The owner judged three candidate looks and a fourth built from their notes. Soft tiles read
well. Blur and opacity were painful to look at, and they wrongly suggested that knowledge or
distance makes a thing harder to *see*, when it should make it harder to *make out*.
Glyphs in the character's own style keep every figure on the map equal.

## Alternatives
| Option | Reason rejected |
|---|---|
| `glyph` (terminal glyphs on a dark ground) | Ground reads as noise. Distance shown by fading |
| `flat` (flat tiles, discs and diamonds) | Shapes behind figures and captions crowd the map. Distance shown by fading |
| `soft` (rounded tiles, blur as distinctness falls) | The tiles were liked; the blur was not |

## Consequences
- The glyph frontend's theme (Decision 0342-4) follows this look. Spec 0342 steps 4 and 5
  build it.
- Ground colours stay fixed per ground for now. Colour as the character perceives it
  (colourblindness, monochromacy) is #300. It needs colourable art: in a 2.5D view, grass
  on a tile could stand as an upright piece of art like a creature (engine direction for #5,
  within Decision 0342-1).
- The engine spike (#5) follows this look.
