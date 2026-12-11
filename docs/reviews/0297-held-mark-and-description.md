# Slice review: spec 0297, A fact keeps how it is held; a percept carries its description

- **Date:** 2026-12-11
- **Reviewed with:** the owner, after cascade #312 built steps 1–3 (PRs #314, #319, #320)
- **Capture:** PR #320, commit `6a59986`, scenario `know-your-enemy-seen` (stills `first`,
  `recognised`, `likened`, `categorised`; tick 1000)
- **Against:** spec 0297's behaviours and steps 1–3, Decisions 0297-1 and 0297-2, and the
  capture's belief-and-truth table

## What reads well
- **`described`:** the giant rat's Inspect header and its line in You see read "A rat the
  size of a dog". `giant_rat` appears nowhere.
- **`category-described`:** the snake reads "A reptile the size of a human", with `scaled`
  visible (green) and its parts `?`.
- **`carried-keeps-held`:** the legend has dropped `assumed`. The rat is still likened to a
  rat and carries `carries sickness` and `flees when cornered` over from what the character
  holds about rats.
- **Truth and belief:** the giant rat does not flee when cornered (its true traits are
  `carries_sickness` and `furred`), yet the panel shows it as a belief carried over from
  rats, which is what the slice means to show.

## What doesn't
1. **Heard looks the same as confirmed** ([#333](https://github.com/Ludus-Montis/abhelm/issues/333)).
   Confirmed text is bold white and heard text is unstyled (`inspect.rs`), and the capture
   font does not show bold. In the `likened` still, `carries sickness` (heard),
   `head leg tail torso` (confirmed) and the two legend words are all the same grey. The
   slice's central point can't be seen.
2. **The capture comment does not report this spec's behaviours**
   ([#334](https://github.com/Ludus-Montis/abhelm/issues/334)). The scenario declares
   `0297/carried-keeps-held`, `0297/described` and `0297/category-described`, but the
   comment lists only the 0137 behaviours, which have stills. Its stills header also names
   stills the capture no longer makes.
3. **The `differs size` line repeats the header**
   ([#335](https://github.com/Ludus-Montis/abhelm/issues/335)). Under "A rat the size of a
   dog" it adds nothing, and it is not the line of thought anyone takes on seeing the
   creature.

**What the walk needed:** a still with a heard fact next to a confirmed one, and each
declared behaviour's result. Finding 2 covers both.

## What the owner decided
- Heard gets its own colour; try yellow (#333). No design round. Colours become frontend
  configuration later, with #279.
- The capture comment reports every declared behaviour and names only the stills made
  (#334).
- The `differs` line is dropped; the likeness stays in the data (#335).

## Proposed milestone captures
None: the next capture after #333 and #335 shows the slice as intended.

## Triage (same session)
#333 build (H1, frontend, P2), #335 build (H1, frontend, P2; one glyph step with #333),
#334 build (H1, infra, P2). Each needs a spec step before `/implement-step`.
