# 02 — Knowledge & Learning

**Status:** Leaning. This is the core system and the main subject of H1.

## Your position
- Skills, abilities and proficiencies emerge from behaviour, not from a points tree.
- One holistic system, with "inspiration" producing discoveries that feel natural or
  experimental.
- Encourage self-exploration over looking up the optimal meta: carrot, not stick.
- The "don't know → get to know" loop: find a person or resource, then pay their
  price (materials, a task, an obligation, a royalty).
- Intelligence affects retention; cartography and notes make knowledge more
  permanent.
- Keyword dialogue builds into knowledge.

## Proposal: one learning model with two kinds of knowledge

| | Declarative (facts) | Procedural (proficiency) |
|---|---|---|
| Examples | "Wolves fear fire", "this ridge leads to town", "the sword pattern" | Swordplay, smithing technique, skinning, swimming |
| Gained by | Observation, conversation, reading, teaching, experiment | Practice, teaching, (some) study |
| Can be written down | **Yes**: journals, maps, books | No, only *notes about* it |
| Decay | Forgetting curve; reinforced by recall and re-reading | Slower, with a floor near your peak ("never fully forget how to ride a bike") |
| Tradeable | Yes: sell maps, books, information | Only by teaching |

The floor on procedural decay addresses the main complaint about skill rust in
Cataclysm: DDA. Lapsed skill comes back quickly; it never resets.

### Facts have subjects and depth
Facts attach to subjects (a creature kind, a place, a pattern, a topic) at
increasing depth. For a creature, for example:

`recognise → habits → anatomy → weaknesses → lore`

Depth drives the identification tiers and inspect panels in `01`.

### Each fact records
Strength, source (seen / told / read / inferred), when it was last reinforced, and
whether it is recorded somewhere. Recording a fact makes the *journal* hold it. The
character can re-read to restore it.

## Acquisition channels
1. **Observation:** seeing, fighting, butchering or dissecting (ties into hunting),
   watching someone work.
2. **Practice:** doing the thing.
3. **Study:** books, scrolls, your own journal.
4. **Teaching:** NPCs with knowledge and a price.
5. **Conversation:** keyword topics (see below).
6. **Experiment and inspiration:** combining known facts and trying things. A
   failure still teaches you something.

## Anti-grind
Learning gain is a function of **novelty** (new context, new target), **challenge**
(difficulty relative to current skill), and **outcome** (success, or instructive
failure), with diminishing returns on repeating the same thing in the same context.
Jump-spamming teaches nothing after the first few jumps.

## Meta-resistance: seeded truths
To make discovery self-driven and stop a wiki from solving it: **keep the core
physics constant, but seed some truths per world.** Examples include herb and
reagent effects, some creature weaknesses, regional customs, and the meaning of
ancient glyphs. Noita and some alchemy games do this. The community can share
*methods* ("try boiling unknown bark"), not answers. This may be the single
strongest lever for "carrot, not stick".

## Discoverability without hand-holding
- **Open questions.** When the character holds partial prerequisites, the journal
  records a hunch: "This bark smells like the poultice the healer used. I wonder…"
  These are leads, not quest markers.
- **The referral chain.** NPCs hold beliefs about *who knows what*. Asking a villager
  something they don't know yields "ask the elder". The elder may say "the archive in
  Xyz". This emerges from the shared belief model; it isn't scripted.
- **Inspect "?" slots.** These show that more is knowable without saying what.

## Teaching and prices
Teachers have knowledge, a disposition, and price types:
- materials or coin
- a task ("clear the warren")
- an obligation ("teach this to someone else", "never teach it to the Ost clans")
- a royalty (a share of sales of what you make with their teaching)

The sim tracks obligations, and breaking them affects reputation. This makes
knowledge a social economy, not just a stat.

## Dialogue as knowledge
Morrowind-style keyword topics, where **topics are the character's known facts.**
You can only ask about what you know of. Answers add facts, which can be wrong,
partial or contradictory. Dialogue becomes the main way of moving knowledge around.

## Journals
- Writing needs literacy, materials and in-game time. That makes it a real decision,
  not free.
- Recommended: auto-entries (the character records what they learn) plus free-text
  player annotations.
- Journals are items. They can be lost, stolen, burned, soaked, copied, sold, or
  found on your previous character's corpse (see `06`).

## Explicit abilities
The notes mention explicit learnable skills, such as a rechargeable bar that
produces ammunition. These are procedural knowledge unlocked through tomes,
teachers, inspiration or faction paths, then improved by use, all within the same
model.

## Working draft: the knowledge model (H1)

> Under discussion. Examples and a mental-stats proposal to react to.

### Subjects, aspects and depth
- **Subjects** sit in a taxonomy: `Beast → Canine → Wolf → Grey wolf`. (The taxonomy is
  not authored: Decision 0137-2 recognises by best overlap of perceived elements with
  held kinds and classifications, and carries facts over, each keeping how it is held: Decision 0297-1.) Knowing a
  parent partly covers unknown children. A new canine is recognisably "canine", and
  canine anatomy partly transfers. This is also what drives the identification
  fallback in `01`.
- **Aspects** depend on the subject type and are defined in data:

| Subject type | Aspects |
|---|---|
| Creature | Recognition, Behaviour, Anatomy, Weaknesses & uses, Lore |
| Place | Appearance, Location, Routes, History |
| Item / craft | Concept, Pattern, Appraisal (plus the separate *procedural* technique) |
| People / culture | Recognition, Customs, Language, History |
| Plant / material | Recognition, Properties, Preparation |

- **Depth** is how far into an aspect you know (roughly 0–4).

### Names are facts too
A name is **just another fact about a subject**, learned, faded, distorted and
traded like any other. Knowing a name, recognising the thing on sight, and knowing
what it is like are **separate facts that can each be held without the others**.

**Two kinds of name:**
- **Known-by names**: what something is called, and **by whom**. A subject can have
  many, and each is held with its own evidence and trust, and can be wrong:
  - **Given names.** An individual's name works the same for a beast as for a
    person: knowing a wolf is "Wolvar" is like knowing a man is "Stark".
  - **Nicknames and epithets.** "Old Torn-Ear", "the Butcher of the Mill".
  - **Regional names.** Different regions, cultures and settlements call the same
    thing by different names: the Uun word for wolf, or what one village calls the
    beast that the next village calls Wolvar. A name records **who uses it**, so
    using the local name is itself a sign of local knowledge, and asking with the
    wrong one may get a blank look or a referral ("in Xyz they'd know it as…").
- **True name**: one per instance (and, for kinds, possibly one per kind),
  **generated per world** and otherwise unknown. It can be learned (a sage, an old
  text, a hard-won insight) and then **used**. What using it does is open (see the
  questions below).

**Subjects include individuals.** The taxonomy goes down to the instance:
`Beast → Canine → Wolf → Grey wolf → Wolvar`. An individual inherits what you
know of its kind, and holds its own facts: its names, where it was last seen, the
scar on its muzzle.

**Names decouple from recognition and description.** Each of these is a valid
state of belief:

| What you hold | What you lack | In play |
|---|---|---|
| Stories about "wolves" (Lore, Behaviour, heard) | Recognition | You've heard of wolves but can't tell one on sight: the stories never described them. You see "a grey canine beast" and don't connect it |
| A vivid description: huge, silent, terrifying (heard) | Any name | You can recognise it from the description, and dread it, but can't ask anyone about it by name |
| Wolf, well known | That *this* wolf is "Wolvar" | You know what you're looking at, not that it's the one you were sent for |
| The name "Wolvar" ("a beast that took the miller's son") | Its kind, its look | You can ask about Wolvar, but you might walk past it |

**Linking is learning.** Two subjects you hold separately (the beast in the stories,
the wolf you saw) become one only when you learn a link between them: "the wolf with
the torn ear *is* Wolvar". The link is a fact with evidence and trust like any other.
It can be **wrong** (you killed the wrong wolf), and it can **fade**. Until linked,
the character simply treats them as two things, and so does the view.

**The player can link facts themselves.** Links don't only come from being told. The
player can put together what the character holds (a description of a beast with no
name, and a name with no description) and assert "these are the same". A
player-made link enters as a **hypothesis**, like an insight: untested and neutral in
colour until something confirms or breaks it (seeing the torn ear, someone reacting
to the name, the beast answering to it). The same works for regional names: linking
"the Uun word" to "wolf" is a hypothesis until confirmed.

**What names unlock:**
- **Dialogue.** A name is a keyword topic, so knowing only a name still lets you ask
  about it. Knowing only a description makes asking harder ("the big quiet one?").
- **Identification.** The `Individual` tier in `01` needs a name linked to what you
  can recognise.
- **Quests and referrals.** "Find Wolvar" is a task you can hold without being able
  to fulfil it yet. Closing the gap (who has seen it, what it looks like) is the
  "don't know → get to know" loop.

### Example: the grey wolf
| Event | Gain | What changes in play |
|---|---|---|
| Glimpsed at a distance | Recognition 1 (via Canine) | "A grey canine beast" with a canine sprite |
| Fought one | Behaviour 1, Anatomy 1 | Its lunge wind-up is readable. Condition shows as "limping" |
| Butchered the carcass | Anatomy 2 | "Its foreleg tendon is cut". Better pelt and meat yield. Aimed strikes at known parts |
| Dissected it, with no general anatomy | Anatomy facts at *location* level only | "A fist-sized organ in the chest, near the spine". You can aim there, but you don't know why it matters |
| Dissected it, with quadruped anatomy known | The organ is *identified* as the heart, linked to circulation | The heart is a known vital target. The knowledge transfers to other quadrupeds |
| A hunter tells you about them | Behaviour 2 | "They test the weakest first". You can see which wolf leads the pack |
| Read a bestiary | Lore 1, Weaknesses 1 | "Grey wolves of the Uun shun fire". This could be *wrong* (misbelief) |

#### Anatomy is layered: where, what, why
Body-plan families (quadruped, biped, …) carry **general anatomy** knowledge, which
lets you *identify* what you find. Without it, dissection teaches only *where*
things are. With it, you learn *what* they are and *why they matter* (their link
to vital functions; see `05`). Hit-location aiming works off whatever you know:
"that spot in the chest" or "the heart".

### Example: the lone tree on the hill
| Event | Gain | What changes in play |
|---|---|---|
| Seen while walking | Appearance 1 | "A lone tree on a hill, to your right" |
| Walked from camp past it | Location 1, Routes (camp ↔ tree) | It appears in Memory. "The tree on the path back to camp" |
| Three weeks pass, not written down | Clarity fades to Hazy | The Memory layer shows it faded, with a positional "?" range. The route is uncertain |
| Noted in your journal while there | Recorded | The journal map keeps it at your cartography accuracy. Re-reading restores clarity |

### Example: the sword
| State | Result |
|---|---|
| Concept 1 (you've seen swords), no Pattern, no technique | A crude sword: wrong balance, poor edge geometry |
| A smith teaches Pattern 2 | Correct geometry. Still soft or brittle until technique grows by practice |
| Appraisal 1 | You can tell a good blade from a bad one when buying |

### Clarity: continuous fading
Separate **what you learned** (depth) from **how well you still hold it**
(clarity, a continuous 0–1 value decaying on a forgetting curve). There are no hard
stages. As clarity falls, a growing share of detail drops away, finest first. The
remainder also becomes **untrustworthy**: fading memories can *distort*, for
example a misremembered weakness or a landmark placed in the wrong spot, before
they're forgotten entirely. The labels below are display descriptions only.

| Roughly | Shown to the player as |
|---|---|
| High | "I remember vividly…" / "I recall clearly…" |
| Middle | "I'm familiar with…" (fine details going) |
| Low | "I vaguely recall…" (gaps, possible distortion) |
| Very low | "It seems familiar" (unreliable) |
| Gone | Nothing, but a trace remains, so relearning is faster |

Faster relearning is the "savings" effect from memory research. Recording holds
clarity in the journal, and reading restores it.

#### Three ways a memory can end up
Not everything fades to nothing. Each fact settles into one of three end states:

| End state | When | Effect |
|---|---|---|
| **Retained** | Stability passes a "lifelong" threshold: heavily reinforced, experienced first-hand, or emotionally charged | Stops decaying. Kept indefinitely |
| **Distorted** | Low clarity combined with weak evidence (heard or read), conflicting facts, or poor vividness | **Kept, but wrong**, held with false confidence. Shown as if true until challenged |
| **Forgotten** | Neither of the above | Gone, but leaves a trace, so relearning is faster |

**Recovering is easy.** Any contact with the truth (re-reading your journal,
seeing the thing again, being corrected by a trusted source, testing it) snaps a
distorted fact back cheaply, and a forgotten one relearns fast. Distortion creates
surprises, not grind.

### Evidence and trust
Each fact carries **evidence**, meaning how the character came by it. This is your
proposed ladder:

`Heard / read  →  Seen  →  Experienced`

Evidence feeds **trust**, along with:
- **Source reliability.** This is itself knowledge: you *learn* which people and
  books can be trusted.
- **Testing by use.** Acting on a fact and seeing it hold confirms it. Seeing it
  fail marks it false.
- **Contradiction.** Conflicting facts flag each other as disputed until one is
  tested.
- **Reflection.** Thinking it over, or journalling, tightens trust using what else
  you know.

Facts can be **wrong or deliberately misleading** from the start (lies, myths,
outdated books, enemy deception), as well as becoming wrong through distortion.

Scouting fits naturally. Sneaking up and watching gives knowledge at "seen", or
upgrades something "heard" or "read" to "seen".

### UI: the view just changes
Default feedback is **subtle**. Nothing pops up; the view changes:
- New knowledge shows up in the UI. A newly known anatomy target highlights when
  you aim.
- **Brightness follows clarity.** Well-known facts are bright; old ones grey out.
- **Colour follows trust.** Untested is neutral or grey, confirmed is solid, and
  *known incorrect is red*.
- A **game log** records every change, for players who want to look.

### Mental statistics (proposal)
Built on the Abbrew definitions (Intelligence = Recall, Wits = Awareness, Will =
Resolve, Vis = Foresight), extended for learning.

| Stat | Role in knowledge |
|---|---|
| **Intelligence** | **The depth ceiling**: complex aspects need enough Intelligence to reach deeper levels. **Absorption capacity**: how much new detail you can take in per learning window (below). **Recall**: pulling up Hazy or Faint facts in the moment |
| **Wits** | **Pickup speed**: how fast observation and live information turn into knowledge. **Threat detection**: noticing *that* something is coming, from where, and when (see `03`) |
| **Visualisation** | **Vividness**: decay rate of visual and spatial facts (appearance, location, routes, patterns). A strong visualiser has a good mental map. A trait could remove the "mental picture" entirely (aphantasia), forcing reliance on journals. **Foresight (as in Abbrew)**: picturing *what* the coming threat is, as a sword swing or a knee to the gut. It also feeds magic (picturing concepts) |
| **Will** | **Focus**: how long you can study or practise before fatigue. **Mental defence**: resisting manipulation, misinformation, and magic that *corrupts or erases* memories. The offence/defence split of Will could apply here: devoting Will to defence protects your knowledge |

### Absorption capacity and consolidation
You suggested that Intelligence sets how much can be retained in one go, with
overflow losing resolution:
- Each learning window has an **absorption capacity** set by Intelligence. A fight,
  a lesson or a book chapter is a window, refreshed by rest.
- Detail beyond capacity is still learned, but **enters at lower clarity**. You got
  the gist and missed the specifics.
- **Rest consolidates.** Sleeping raises the stability of what was learned that day
  (memory research supports this). Exhaustion and stress therefore hurt learning,
  which ties knowledge into the survival sim.

## Learning gain (from the interview)

### The core rule: you learn what you perceive
Every learning opportunity passes a **perception gate**. Can this character notice
the thing to be learned? The gate checks Wits, Intelligence and *related existing
knowledge* against how subtle the thing is. This one rule covers:
- **Far beyond you.** You get nothing extra, only what you can normally pick up. A
  non-lethal duel with a swordmaster might reveal a new technique, or you might
  miss it entirely because your sword knowledge is too thin to recognise it.
- **Failure teaches only if you see why.** If the gate fails on the *cause*, the
  failure just hurts.
- **Resistance to gaming.** Repeatedly losing to something far above you yields
  nothing you can't perceive.

### What sets the size of a gain
`gain ≈ channel base × novelty × challenge × style affinity × stats`. It's then
limited by **absorption capacity** (Intelligence); overflow enters at lower
clarity.

- **Novelty, with a cooldown.** First encounters teach the most, but spread out.
  Learning builds across encounters rather than in one big burst. Novelty recovers
  slowly over time.
- **Repetition** gradually reduces effectiveness, but **never to zero**.
- **The learning window is rolling and fatigue-based.** A mental fatigue meter fills
  as you learn and drains with rest. Absorption capacity shrinks as it fills, and
  Will (focus) slows how fast it fills. Other fatigue (physical, hunger, stress)
  also pushes towards rest.
- **Challenge.** Tasks below your skill give little *growth*. But mastery makes
  trivial tasks *fast*: action durations shrink with proficiency (see `03`,
  `04`).
- **Outcome**, behind the perception gate. Successes reinforce. Failures teach when
  the cause is perceived.

### Channels and learning styles
| Channel | Evidence level | Notes |
|---|---|---|
| Study (books, being told) | Heard / read | Can reach depth quickly, but untrusted until tested |
| Observation, scouting | Seen | Gated by Wits |
| Practice, combat, crafting | Experienced | Main route for procedural skill. Trusted |
| Teaching | Depends on the method | **The teacher's quality sets the speed, and *their own* depth sets how far they can take you.** Pure book-learning from a teacher lands as heard/read/studied. Guided practice lands as experienced. Anything that needs use to master still needs your own use |
| Experiment | Experienced | Player-led; see below |
| Insight | Hypothesis (untested) | See below |

**Learning styles** are affinities per channel. They're **innate** (background,
traits) and **grow** with how the character actually learns over a lifetime.

### When an experience becomes knowledge
1. **Event:** perceived at a given evidence level and depth.
2. **Learned immediately** at that level, but **fragile** (low stability). It starts
   decaying.
3. **Rest consolidates:** stability rises, capacity refreshes, and insights may
   surface.
4. **Reflection and testing temper it:** trust rises (or the fact is proven false),
   and stability rises further.

### Insight and experiment
Knowledge forms a **loose graph**. Besides solid links, there are **tenuous links**
(seeded per world; see "Meta-resistance") that act as *suggestions*. Insights
can arise from:
- **connecting known facts**, once related knowledge is deep enough
- **rest and reflection**, weighted towards what was learned recently
- **pressure**: near-death or desperate moments can trigger a breakthrough
- **player experiments**: trying unusual combinations

An insight arrives as a **hypothesis** (untested, neutral colour) and must be tested
to be trusted. Experimentation lets the player **partly bypass** what the character
knows, but the results stay below what real knowledge gives. As with the crude sword,
it's possible but not the best.

### Procedural skills: broad skill plus techniques
- A **broad proficiency** (Swords, Smithing) grows through use.
- **Techniques** within it (a feint, a riposte, pattern-welding) are learned
  individually, each with its own depth and clarity, and transfer by use class
  (see `05`).
- **Explicit styles and schools** (a named fencing style, a guild's methods)
  **require knowledge of them** to learn: you have to know they exist, and be shown
  or study them.

### Statistics grow through the same system
**Decided:** statistics grow through use, like any procedural skill. Using a
statistic hard (lifting, reacting under pressure, studying) grows its Rank. Score
(aptitude) stays fixed, following Abbrew's split.

### Score and Rank (from Abbrew)
Abbrew splits **Score** (aptitude, fixed at creation, which sets rates) from
**Rank** (accumulated investment, uncapped, which drives Tier). That fits "you
become what you do". In Abhelm, Rank could grow *through use*: studying trains
Intelligence's Rank, and being forced to react trains Wits. Aptitude stays innate.
To be decided alongside the wider stat design.

## Open questions
- Are facts discrete (a list of known statements) or continuous (a strength per
  subject and depth)? Leaning: discrete facts, with strength.
- How visible are numbers? Is proficiency shown as numbers, descriptors ("novice",
  "journeyman"), or not at all?
- How does intelligence enter: retention rate, learning speed, inspiration chance?
- Can the player write *false* notes? (Free text naturally allows it.)
- **True names: what does using one do?** Command, bind, summon, protect against,
  find, or just identify beyond doubt? Does it tie into magic (`07`) or Will's mental
  defence? Can a true name be guarded, changed, or learned by others about *you*?
- Do kinds have true names as well as instances?
- How are true names generated: a seeded per-world language (as with seeded truths),
  or per-culture naming rules?
