# Decision 0341-5: A slay stub kills what is in reach; death is a state, seen as lying still

- **Status:** accepted
- **Date:** 2026-12-11
- **Issue:** #341
- **Authorised by:** owner (@SSidey), design round on #341; merging this PR authorises it
- **Supersedes:** none

## Decision
1. `Command::Slay(Target)` is a timed action, `Action::Slay`, with an authored duration.
   It resolves at its end: if the target is a living body on the actor's tile or an
   adjacent one, the body gains the **Dead** state; otherwise nothing changes. The time is
   spent either way, and a slay is never refused up front.
2. **Death is a state on the same entity**, a component (design 09: state kinds are components): the body
   stays where it was, stops acting and leaves the scheduler. No corpse entity is made.
3. The rule covers every target, the controlled character included. A dead controlled
   character can't decide: an advance waiting for a decision returns
   `StopReason::ControlledCharacterDead`, and the play session shows the view and ends.
4. Sight reports a body's **posture** (standing, lying) and **motion** (moving while its
   action is a step, still otherwise) as perceived elements; its description lists them.
   Dead sets posture to lying. Sight never reports "dead": a body lying still may be dead,
   asleep or feigning, and telling them apart (breath, a check) is learning (#140) and
   senses (#79).

## Rationale
The owner: without knowing death, the character "may just see that it is not moving, or
not notice that it is still breathing", and "would know it is lying on the ground". Posture
and motion are general rules over every body; living creatures read "standing still" too,
which is true. Death as a component fits life as function thresholds later (design 05):
only the cause of the state changes.

## Alternatives

| Option | Reason rejected |
|---|---|
| Sight reports "dead" directly | A fact sight alone can't give |
| A corpse entity replaces the body | Loses identity; the owner wants the same entity |
| Any range, instant | Ignores reach and time, both of which combat keeps |
| Self excluded from slay | A special case with no reason |

## Consequences
- Anatomy (design 05, #81) replaces the stub's cause of death; the Dead state, posture and
  motion stay.
- What the character learns from a kill (experienced facts) is #140.
