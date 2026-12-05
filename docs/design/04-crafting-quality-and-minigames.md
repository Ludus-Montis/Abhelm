# 04 — Crafting, Quality & Minigames

**Status:** Principle decided; mechanics leaning.

## Your position
- Making a sword needs: knowledge of what a sword is, the pattern, skill with tools,
  the tools themselves, and materials.
- **Decided:** reward learning; don't punish ignorance. The baseline is possible,
  and prerequisites improve the result. A full set of prerequisites gives a
  "well-made" result. "Masterwork" is reserved for high proficiency.
- Minigames exist to give the player something tangible, not just "touch the button".

## Proposal: properties, not abstract tiers

Prerequisites don't add or subtract quality points. Each one feeds **concrete item
properties**, and the quality descriptor is *derived* from those properties for
display.

| Input | Affects | Missing it means |
|---|---|---|
| **Pattern** (declarative) | Geometry: balance point, edge profile, proportions | Odd balance, poor edge geometry |
| **Technique** (procedural) | Process: heat treatment, hardness/toughness, flaws | Soft or brittle, hidden flaws |
| **Tools** | Precision, which operations are possible | Rough finish, some operations impossible |
| **Materials** | The ceiling and character (iron vs steel vs star-metal) | Lower ceiling |
| **Conditions** | Time spent, workspace, fatigue, assistance | Variance |

Example output: `mass 1.3 kg, balance 14 cm from guard, edge keenness 0.6,
hardness 0.4, toughness 0.7, flaws: 1 (hidden)`.

Why properties?
- They flow directly into the wound and combat sim (see `05`). A brittle blade can
  actually shatter.
- They support **appraisal** through the perception layer: what the character
  *sees* of an item depends on their knowledge. A hidden flaw stays hidden until
  someone skilled inspects the blade, or it breaks mid-fight.
- A chair, a bow and a sword all use the same model.

## Descriptor ladder (display only)
Proposed, derived from properties against the norms for the item type:

`Improvised → Crude → Serviceable → Well-made → Fine → Masterwork`

…plus named or legendary items from exceptional circumstances. Positive tags
("balanced", "keen", "true-tempered") describe *what is good*, which fits "reward
learning" better than stacked negatives.

## Minigames

### Principles
1. **The character sets the bounds; the player plays within them.** Character skill
   and knowledge determine the window, tolerances and available actions. Player
   performance moves the result within a bounded range, for example ±1 descriptor
   tier, never above the character's ceiling. This protects the player/character
   gap.
2. **Knowledge reveals information.** The forging minigame shows heat colours
   meaningfully only if the character knows them. Otherwise the steel is just
   "glowing". The minigame itself is rendered through belief.
3. **Decisions over dexterity where possible.** Choosing when to quench, how hard to
   strike, and where to fold is tangible without being a reflex test.
4. **Always offer auto-resolve.** "Let the character do it" gives the expected result
   for their skill. That's essential for repeated tasks and for accessibility. The
   minigame becomes optional mastery, not mandatory busywork.

### The same rules apply to combat inputs
The parry and active-reload style prompts from the notes (Paper Mario, Expedition
33): window size comes from skill and current state (pain, fatigue, stability).
Predicted indicators (seeing the attack coming) come from skill and knowledge of the
opponent. Multiple attackers shrink the windows.

## Open questions
- Which crafting domain is the first prototype? Smithing is iconic; bowyery or
  butchery might be simpler.
- Does auto-resolve need a minimum proficiency, or is it always available?
- How many minigame *types* can be reused across crafts? The goal is a few generic
  ones (timing, sequencing, allocation) reskinned per craft.
