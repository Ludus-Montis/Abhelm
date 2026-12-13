//! One scheduler batch through gather/apply (Decision 0004-2): every finished step and slay
//! is applied in one keyed order, so neither creation order nor the batch's order decides
//! who enters a contested tile or whether a body dies before it acts (Decision 0341-5).

use abhelm_quantities::Tick;
use abhelm_storage::EntityId;

use crate::action::{Action, RepeatAction, Underway};
use crate::event_log::WorldEvent;
use crate::random::{RngStream, draw};
use crate::resolution::gather;
use crate::scheduler::Batch;

use super::{AdvanceError, Sim};

/// The stream that orders the actions applied in one batch. Its key predates slays (it
/// ordered steps alone), and stays so that runs recorded before keep their draws.
const APPLY_ORDER: RngStream = RngStream::new("step_order");

/// What one actor finished this batch, and what it does again each time it is ready.
type Finished = (EntityId, Option<Action>, Option<Action>);

impl Sim {
    /// One batch: gather what each living actor finished and does next from the same state,
    /// apply the finished actions in the keyed order, then log and re-queue in the gathered
    /// order. A dead actor is dropped here when its last queued tick pops (lazy removal, as
    /// for a despawned one), and one that died in this batch is not queued again.
    pub(super) fn resolve(&mut self, batch: &Batch) -> Result<(), AdvanceError> {
        let living: Vec<EntityId> = batch
            .actors
            .iter()
            .copied()
            .filter(|&actor| !self.is_dead(actor))
            .collect();
        let gathered = gather(&self.world, &living, |world, actor| {
            let repeat = world.get::<RepeatAction>(actor).map(|repeat| repeat.0);
            let underway = world.get::<Underway>(actor).map(|underway| underway.0);
            (actor, underway.or(repeat), repeat)
        });
        self.apply_actions(batch.tick, &gathered);
        for (actor, _, repeat) in gathered {
            self.world.remove::<Underway>(actor);
            self.event_log
                .append(batch.tick, WorldEvent::ActionResolved { actor })?;
            if self.is_dead(actor) {
                continue;
            }
            match repeat {
                Some(action) => {
                    let duration = self.duration_of(actor, action)?;
                    self.scheduler.schedule(actor, duration)?;
                }
                None if actor == self.controlled => self.awaiting_decision = true,
                None => {}
            }
        }
        Ok(())
    }

    /// Applies the steps and slays that finished this batch, one at a time in an order drawn
    /// from the seed, the tick and the actor (Decisions 0004-2, 0004-6). A tie in the draw,
    /// one in 2^64, breaks by id. An actor slain earlier in the order does nothing.
    fn apply_actions(&mut self, tick: Tick, gathered: &[Finished]) {
        let mut acting: Vec<_> = gathered
            .iter()
            .filter_map(|&(actor, finished, _)| match finished {
                Some(action @ (Action::Step(_) | Action::Slay(_))) => Some((
                    draw(self.seed, APPLY_ORDER, tick.0, actor.to_bits()),
                    actor.to_bits(),
                    actor,
                    action,
                )),
                _ => None,
            })
            .collect();
        acting.sort_by_key(|&(drawn, bits, ..)| (drawn, bits));
        for (.., actor, action) in acting {
            if self.is_dead(actor) {
                continue;
            }
            match action {
                Action::Step(direction) => self.space.step(&mut self.world, actor, direction),
                Action::Slay(Some(target)) => self.slay(actor, target),
                Action::Slay(None) | Action::Wait(_) => {}
            }
        }
    }
}
