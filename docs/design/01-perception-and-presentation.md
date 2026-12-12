# 01 — Perception & Presentation

**Status:** Leaning. This is the most important open design problem.

## The problem

The player and the character know different things. The early notes worry that the
only faithful way to show this is a text adventure, where the game describes only
what the character understands ("a huge lizard", then "a dragon"). The developer is
not an artist, so the solution has to be cheap to produce.

## Reframe: the renderer is the character's mind

Split the game into two layers:

- **Truth:** the simulation's ground-truth world state.
- **Belief:** what a given agent perceives, remembers and knows about that world.

**The frontend only ever renders Belief.** It never sees Truth. Text, glyphs, tiles
and UI panels are all just *ways of rendering beliefs*. So the question "text
adventure or graphics?" becomes "which renderer?", and the answer can change or
combine without touching the core design.

Bonuses:
- NPCs run on the same belief model. That gives rumours, misinformation, and the
  "villager → elder → library" chain of who-knows-what (see `02`).
- It can be enforced in code: the frontend crate simply has no access to truth types
  (see `08`).

## Key insight for a non-artist

**Detailed art leaks truth.** If the sprite looks like a dragon, the player knows
it's a dragon, whatever the label says. Abstract, low-fidelity visuals are not a
compromise here; they *serve* the core idea. Glyphs and generic sprites read as "a
big reptile-ish thing", which is exactly what an ignorant character perceives.

## Presentation options

| Option | Knowledge-gap fidelity | Art cost | Tactical readability | Notes |
|---|---|---|---|---|
| A. Pure text (interactive fiction) | Perfect | None | Poor | Narrow audience. Hard for tactical combat and spatial exploration. |
| B. Glyphs/ASCII + text log | High | Minimal | Good | Dwarf Fortress, Caves of Qud, CDDA. A glyph is naturally a category. |
| C. 2D tiles + text log + inspect panels | High (with fallbacks) | Low–moderate | Good | Qud's tile mode, UnReal World. Recommended target. |
| D. Detailed 2D/3D art | Low (art leaks) | High | Good | Off-theme and off-budget. |

**Recommendation: C, with B as a free option.** Both read the same belief data, so a
glyph renderer works as the prototype and stays as an alternative display mode, as
Qud does.

## Techniques

### 1. Identification tiers with a sprite fallback chain
> Every frontend draws a thing's form chain: the most specific form its made-out elements
> and held knowledge support. Distance limits what is made out, never how clearly it is
> drawn (Decisions 0342-6 to 0342-8; 0342-3 is superseded). Ground is recognised like creatures (Decision 0341-4), and a
> view draws only what the perceived view carries (Decision 0342-2). A frontend's look is a theme keyed by
> belief (Decision 0342-4).
> The first slice sets the tier by recognition over held subjects, not by distance
> (Decision 0137-2), and names each perceived thing by a percept id (Decision 0137-3).

Every perceived entity has an identification tier:

```
Unknown  →  Category   →  Kind     →  Variant            →  Individual
"a shape"   "a reptile"   "a dragon"  "a juvenile red dragon"  "Vharuun"
```

Rendering uses the most specific asset *at or below* the character's tier:
individual → kind → category → size-class silhouette. **Only category art is
required.** Specific art is optional polish, and the knowledge system *reduces*
your art budget.

The `Individual` tier needs a known name *linked* to what the character recognises.
Knowing the name "Vharuun" without that link leaves a dragon at `Variant`. Names are
facts like any other (see "Names are facts too" in `02`).

### 2. Generated descriptions
Descriptions are built from known properties, phrased relative to the observer:
"huge" means huge *to this character*. Truth stays in absolute units (see `05`). The
text log is the character's voice, which is where the text-adventure flavour lives
without the whole game being text.

### 3. Three spatial layers
- **Sight:** what's perceived right now, shown at its identification tier.
- **Memory:** places seen before, drawn faded or sketch-like, decaying over time.
  This is the classic roguelike "remembered tiles", with forgetting added.
- **Record:** the journal map. It's drawn by the character, and its accuracy depends
  on cartography skill and tools: distortion, missing features, wrong labels. It
  persists as long as the journal does.

#### The journal map: auto-drawn, with constrained notes (decided)
- **The character auto-draws** what they survey, with accuracy limited by
  cartography skill and tools.
- **Player notes are constrained by what the character knows.** A note can only be
  placed:
  - where the character **is**, or
  - at a location the character still **remembers** (Memory strength above a
    threshold; decay applies).

  This stops "see it once, annotate everything later". Wait too long and the
  memory has faded too far to place the note, or it lands imprecisely.
- **Skill shapes note quality.** Cartography governs positional accuracy (how far
  off a pin lands from a remembered spot) and how much detail the map can hold.
  Scribe or literacy skill governs how much text a note can hold and how legible it
  is when re-read (or read by others).
- **Writing costs** in-game time and materials (ink, paper, charcoal), as in `02`.
- Players can still keep notes on real paper. That's their own memory, which the
  principles allow, and it's out of scope to prevent.

The player's own memory is allowed (by the design principle that knowledge never
limits the freedom to try). A lost character *can* be walked home by an attentive
player. The game just won't help with markers. Player attention is a legitimate
skill.

### 4. Directions and orientation
On screen, the character always knows left and right. Absolute directions ("north")
in text, maps and quest directions depend on navigation knowledge or tools (a sun
reading, a compass). Quests give descriptions, not markers.

### 5. No health bars
Enemy condition is shown as descriptors whose precision scales with anatomy and
medicine knowledge: "it's limping" → "its left foreleg is lame" → "its tendon is cut
and it's bleeding heavily".

### 6. Gated inspect panels
Inspecting a creature, item, plant or ruin shows only known facts, with "?" slots
hinting that more could be learned. These open questions double as discovery
prompts (see `02`).

### 7. Appraisal
Items display what the character can tell. A non-smith sees "a sword". A smith sees
"a well-made sword, slightly soft temper" (see `04`).

### 8. Misbelief (later)
Beliefs can be *wrong*: "wolves fear fire" may not hold for these wolves. This is
powerful but adds scope, so plan for it in the data model and build it later.

## Worked examples

- **Dragon.** Sight shows a large-reptile category sprite labelled "huge lizard".
  After a bestiary read or an encounter it becomes a "dragon", with a dragon sprite
  if one exists. Deeper study reveals weaknesses in the inspect panel and as combat
  indicators.
- **Ruin.** "A stone structure" → "a ruin" → "a Haelian ruin". At the last tier,
  recalled facts appear ("Haelian ruins are often warded; bring salt"; the detail is
  illustrative). The Haelians are a people of Erden (see `07`). The setting uses its
  own peoples rather than elves and dwarves, and peoples move through identification
  tiers like anything else: "tall, pale folk" → "Haelians".
- **Landmark.** "A lone tree on a hill, to your right" → (once remembered) "the lone
  tree on the hill; the road to Xyz passes it".

## Open questions
- Grid tiles or freeform positions? **Tiles for now**, behind a space module that can
  change (Decision 0137-4). The space is headed for 3D, shown as a 2D projection
  (Decision 0342-1; #213).
- Which look for H1: **soft tiles, bare glyph figures, nothing faded** (Decision 0342-5); the engine spike (#5) follows it.
- How is travel played at world scale, and how does a character get lost and un-lost? (#350)
- How does Memory decay show visually? Not by fading (Decision 0342-5); open in #139.
- What is the memory threshold for placing a note, and how does positional error
  scale with cartography skill?
- How much flavour in the text voice? Could vocabulary vary with intelligence or
  culture?
- Should the parry "front-on view" from the early notes be a separate engagement
  view? (Deferred to the combat design.)
