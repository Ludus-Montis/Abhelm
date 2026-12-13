//! The look cursor and the target it rests on (spec 0341 step 6).

use abhelm_api::{
    Advance, AdvanceError, Command, Description, Direction, PerceivedGround, PerceivedView,
    Percept, PerceptId, Port, Recognised, StopCondition, StopReason, Target, Tick, TileInSight,
    TilePosition,
};
use abhelm_play::{Intent, PlaySession};

const SELF_AT: TilePosition = TilePosition { x: 1, y: 1 };
const RAT_AT: TilePosition = TilePosition { x: 2, y: 1 };

fn percept(id: u64, at: TilePosition, is_self: bool) -> Percept {
    Percept {
        id: PerceptId(id),
        at,
        recognised: Recognised {
            description: Description::default(),
            ..Recognised::default()
        },
        is_self,
    }
}

/// A 3x3 sight with the character at (1, 1), and these percepts besides.
fn view(others: &[Percept]) -> PerceivedView {
    let mut percepts = vec![percept(1, SELF_AT, true)];
    percepts.extend_from_slice(others);
    PerceivedView {
        character_at: Some(SELF_AT),
        tiles: (0..3)
            .flat_map(|y| (0..3).map(move |x| TilePosition { x, y }))
            .map(|at| TileInSight {
                at,
                ground: PerceivedGround::default(),
            })
            .collect(),
        percepts,
    }
}

/// A port that answers each advance with the next view it was given (the last one repeats).
struct ViewPort {
    views: Vec<PerceivedView>,
    advances: usize,
}

impl Port for ViewPort {
    fn advance(&mut self, _: Vec<Command>, _: StopCondition) -> Result<Advance, AdvanceError> {
        let perceived = self.views[self.advances.min(self.views.len() - 1)].clone();
        self.advances += 1;
        Ok(Advance {
            reason: StopReason::NeedsDecision,
            tick: Tick(self.advances as u64),
            perceived,
        })
    }
}

fn session(views: Vec<PerceivedView>) -> PlaySession<ViewPort> {
    PlaySession::start(ViewPort { views, advances: 0 }).expect("the first advance")
}

#[test]
fn cycling_a_tile_with_a_rat_moves_from_the_rat_to_the_ground_and_back() {
    let rat = percept(2, RAT_AT, false);
    let mut play = session(vec![view(&[rat])]);
    play.intend(Intent::Look(Direction::East)).expect("look");
    assert_eq!(play.cursor().map(|c| c.at), Some(RAT_AT));
    assert_eq!(
        play.stack().entries,
        vec![Target::Percept(PerceptId(2)), Target::Ground(RAT_AT)]
    );
    assert_eq!(play.target(), Some(Target::Percept(PerceptId(2))));
    play.intend(Intent::Cycle).expect("cycle");
    assert_eq!(play.target(), Some(Target::Ground(RAT_AT)));
    play.intend(Intent::Cycle).expect("cycle");
    assert_eq!(play.target(), Some(Target::Percept(PerceptId(2))));
}

#[test]
fn the_cursor_starts_on_the_self_percept() {
    let play = session(vec![view(&[percept(2, RAT_AT, false)])]);
    assert_eq!(play.cursor().map(|c| c.at), Some(SELF_AT));
    assert_eq!(play.target(), Some(Target::Percept(PerceptId(1))));
}

#[test]
fn a_look_that_would_leave_the_tiles_in_sight_keeps_the_cursor() {
    let mut play = session(vec![view(&[])]);
    play.intend(Intent::Look(Direction::NorthWest))
        .expect("look");
    assert_eq!(
        play.cursor().map(|c| c.at),
        Some(TilePosition { x: 0, y: 0 })
    );
    play.intend(Intent::Look(Direction::North)).expect("look");
    assert_eq!(
        play.cursor().map(|c| c.at),
        Some(TilePosition { x: 0, y: 0 })
    );
    play.intend(Intent::Look(Direction::West)).expect("look");
    assert_eq!(
        play.cursor().map(|c| c.at),
        Some(TilePosition { x: 0, y: 0 })
    );
}

#[test]
fn a_target_no_longer_perceived_falls_back_to_the_first_entry_of_the_cursor_tile() {
    let rat = percept(2, RAT_AT, false);
    let mut play = session(vec![view(&[rat]), view(&[])]);
    play.intend(Intent::Look(Direction::East)).expect("look");
    assert_eq!(play.target(), Some(Target::Percept(PerceptId(2))));
    play.intend(Intent::Wait(abhelm_api::Ticks(1)))
        .expect("wait");
    assert_eq!(play.cursor().map(|c| c.at), Some(RAT_AT));
    assert_eq!(play.target(), Some(Target::Ground(RAT_AT)));
}

#[test]
fn a_target_still_perceived_after_an_advance_stays_the_target() {
    let rat = percept(2, RAT_AT, false);
    let mut play = session(vec![view(std::slice::from_ref(&rat))]);
    play.intend(Intent::Look(Direction::East)).expect("look");
    play.intend(Intent::Cycle).expect("cycle");
    play.intend(Intent::Wait(abhelm_api::Ticks(1)))
        .expect("wait");
    assert_eq!(play.target(), Some(Target::Ground(RAT_AT)));
}
