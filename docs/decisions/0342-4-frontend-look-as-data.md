# Decision 0342-4: A frontend's look is data: a theme

- **Status:** accepted
- **Date:** 2026-12-11
- **Issue:** #342
- **Authorised by:** owner (@SSidey), design round on #342; merging this PR authorises it
- **Supersedes:** none

## Decision
1. The glyph frontend reads its look from a **theme**: a JSON file mapping held subject
   keys and ground keys to glyphs, each identification tier's fallback form, colours,
   distinctness bands, and each trust mark's style. The current table becomes the
   **default theme**, built into the binary. A player can pass another theme file.
2. The default theme gives `heard` its own colour, yellow (#333), so no mark relies on
   bold alone.
3. A theme keys only by what the perceived view carries (Decision 0342-2): subject keys,
   tiers, trust marks and distinctness. A later sprite or tile frontend uses the same keys
   for its tileset.

## Rationale
The owner asked for a frontend's look to be swappable without code, as Dwarf Fortress
allows (#279). Keying the theme by belief alone keeps a theme from leaking truth.

## Alternatives
| Option | Reason rejected |
|---|---|
| A colour per glyph class in code, a file later | Leaves #333's colour, and every later one, in code |
| Leave theming to the engine round | The glyph frontend is what is played until then (#341) |

## Consequences
- `glyphs.rs`'s match tables move into `frontends/abhelm-glyph/themes/default.json`.
- An unknown key falls back to its tier's form, then to `?`.
