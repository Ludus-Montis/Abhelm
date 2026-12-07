# 05 — Anatomy & the Physical Model

**Status:** Leaning. This is a large-scope area, so it needs a simple first version. The
shape of body plans in content is set by Decision 0078-3.

## Your position (from the notes)
- Dynamic wound resolution: skin, muscle and bone, with joints and organs as
  critical parts.
- It must work for *any* form. How do internal organs link to the requirements for
  life?
- Wounds: maiming, bleeding, breaks, internal bleeding. Healing depends on nutrition,
  hydration, rest, temperature and stress, with skills or magic to circumvent.
- Weapons aren't constrained to swords; a chair should work. Model weight, centre of
  mass and handling relative to size.
- Arrow damage depends on penetration and head shape. Wood must be usable for bows.
- Pain, pain tolerance, adrenaline, and threshold-based tolerance.
- Cut-through views of wounds, like fatality X-rays.
- Is size in metres, or relative?

## Units: absolute internally, relative in display
Use SI units in the sim (metres, kilograms, seconds, joules). Relative words
("huge", "tiny") are computed against the observer's size at display time (see
`01`). Physics, weapon handling and penetration all need absolute values.

## Body plans as graphs of parts
- **Part:** a size, a list of **tissue layers** (outer to inner, such as scale → fat
  → muscle → bone, or chitin → soft tissue), and the **functions** it provides,
  each with a capacity.
- **Connections:** `attached_to` (arm → shoulder) and `contained_in` (heart inside
  chest).
- **Functions:** locomotion, manipulation, sight, hearing, respiration,
  circulation, cognition, digestion, and so on.
- **Body plans:** humanoid, quadruped, serpent, avian, insectoid. A creature entry
  names one, and it is copied into the creature at spawn. Traits applied to the whole
  creature or to named parts make the variant (`canine` throughout, `draconic` on two
  legs). Mutation then changes the creature's own body. "Quadruped" is a classification
  derived from the current body, not a stored identity (Decision 0078-3; open questions
  in #81). All of this is data, not code.

### Life is function thresholds, not organs
A creature lives while its **required functions** stay above thresholds, for
example cognition > 0, circulation above X, and respiration within a time window.
Which parts provide those functions is data. So:
- A human dies from heart damage because the heart provides circulation.
- A golem has no circulation requirement. Its core provides cognition.
- Undead might need only cognition, plus a binding.

This answers "works for any form" without special cases.

## Wound resolution, simplified
1. An attack has a contact type (edge, point, blunt), energy and momentum, and a
   contact area. These come from the weapon's physical properties and the wielder.
2. Resolve layer by layer: penetration against each tissue's resistance gives a cut,
   pierce, bruise, fracture or severing.
3. Effects: bleeding (rate; internal or external), function loss on the part, pain,
   and shock.
4. Over time: blood volume, infection, and healing rate modified by nutrition,
   hydration, rest, temperature and stress.

Arrows fit naturally: head shape decides the contact type and area, and mass and
velocity decide the energy.

## Pain and tolerance
Per the notes, a threshold model: below the tolerance threshold there's no effect;
above it the effect is reduced by tolerance. Adrenaline can raise the threshold
temporarily and trigger abilities. The same shape works for drugs, magic
"stability", and balance and tripping.

## Items as physical objects
An item has mass, length, centre of mass, **contact features** (edges, points, flat
surfaces, each with sharpness and area), and material.
- **"Weapon" is a use, not a type.** Anything wieldable can attack.
- **Handling** is computed from mass, moment of inertia about the grip, the
  wielder's strength and size, and how good the grip is.
- **Skills transfer by technique, not item.** Use classes such as "swung edge",
  "thrust point" and "swung blunt, long" are inferred from features. A chair is a
  heavy, long, poorly gripped blunt object, so club technique partly applies. A big
  creature might wield a tree as you'd wield a staff.

## Presentation
- An anatomy view (a body diagram) with layers. Detail is gated by anatomy knowledge
  (see `01`).
- Cut-through wound views for notable hits. This is cheap if diagrams are layered
  2D.
- A paperdoll of layered sprites per equipment slot, per body template.

## Scope warning
Dwarf Fortress built this over about 20 years. For H1, aim for:
- one or two templates (humanoid, quadruped)
- three layer types (skin, muscle, bone) plus a few organs
- five functions (locomotion, manipulation, circulation, respiration, cognition)
- edge, point and blunt contact only

The **data model** should be the final shape. The **content and fidelity** should
start small.

## Open questions
- How does armour fit in? Probably as extra outer "layers" from equipment, the same
  resolution path.
- Should the guard/risk combat stance model (from the notes) get its own combat
  design doc? Yes, later.
- How much hit-location control does the player get: aimed attacks at known parts
  only?
