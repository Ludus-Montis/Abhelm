//! The glyph frontend's key map and play loop (spec 0341 step 3).

use abhelm_api::{
    Advance, AdvanceError, Command, Direction, PerceivedView, Port, StopCondition, StopReason,
    Tick, Ticks,
};
use abhelm_glyph::play::{Key, WAIT_SPAN, key_intent, play};
use abhelm_play::{Intent, PlaySession};

#[test]
fn letter_and_arrow_keys_map_to_steps() {
    assert_eq!(
        key_intent(Key::Char('l')),
        Some(Intent::Step(Direction::East))
    );
    assert_eq!(key_intent(Key::Right), Some(Intent::Step(Direction::East)));
    assert_eq!(
        key_intent(Key::Char('u')),
        Some(Intent::Step(Direction::NorthEast))
    );
    assert_eq!(key_intent(Key::Up), Some(Intent::Step(Direction::North)));
    assert_eq!(
        key_intent(Key::Char('1')),
        Some(Intent::Step(Direction::SouthWest))
    );
}

#[test]
fn every_direction_has_a_letter_and_a_numpad_key() {
    let letters = "kulnjbhy";
    let digits = "89632147";
    let directions = [
        Direction::North,
        Direction::NorthEast,
        Direction::East,
        Direction::SouthEast,
        Direction::South,
        Direction::SouthWest,
        Direction::West,
        Direction::NorthWest,
    ];
    for ((letter, digit), direction) in letters.chars().zip(digits.chars()).zip(directions) {
        assert_eq!(
            key_intent(Key::Char(letter)),
            Some(Intent::Step(direction)),
            "{letter}"
        );
        assert_eq!(
            key_intent(Key::Char(digit)),
            Some(Intent::Step(direction)),
            "{digit}"
        );
    }
}

#[test]
fn dot_waits_q_quits_and_other_keys_mean_nothing() {
    assert_eq!(key_intent(Key::Char('.')), Some(Intent::Wait(WAIT_SPAN)));
    assert_eq!(key_intent(Key::Char('q')), Some(Intent::Quit));
    assert_eq!(key_intent(Key::Char('z')), None);
}

#[derive(Default)]
struct CountingPort {
    commands: Vec<Command>,
}

impl Port for CountingPort {
    fn advance(
        &mut self,
        commands: Vec<Command>,
        _until: StopCondition,
    ) -> Result<Advance, AdvanceError> {
        self.commands.extend(commands);
        Ok(Advance {
            reason: StopReason::NeedsDecision,
            tick: Tick(self.commands.len() as u64),
            perceived: PerceivedView::default(),
        })
    }
}

#[test]
fn a_scripted_key_stream_ending_in_q_runs_the_loop_and_draws_each_screen() {
    let mut session = PlaySession::start(CountingPort::default()).expect("start");
    let mut drawn = Vec::new();
    let keys = [
        Key::Char('l'),
        Key::Char('z'),
        Key::Char('.'),
        Key::Char('q'),
    ];
    play(&mut session, "test", keys, &mut drawn).expect("the loop");
    assert_eq!(
        session.port().commands,
        vec![Command::Move(Direction::East), Command::Wait(Ticks(1000))]
    );
    let text = String::from_utf8_lossy(&drawn);
    assert_eq!(text.matches("tick ").count(), 3, "start, step, wait");
}
