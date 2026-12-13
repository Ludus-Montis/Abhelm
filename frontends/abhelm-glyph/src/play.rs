//! The glyph frontend's input adapter (Decision 0341-1): keys become intents, the play
//! session advances, and the screen is redrawn from the perceived view. The key map is a pure
//! function; the loop takes its keys and its output as parameters, so neither needs a terminal.

use std::io::{self, Write};

use abhelm_api::{Direction, Port, Ticks};
use abhelm_play::{Intent, PlaySession};

use crate::screen;

/// How long `.` waits: one second of sim time (a tick is a millisecond).
pub const WAIT_SPAN: Ticks = Ticks(1000);

/// A key the player pressed, as the key map reads it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Key {
    Char(char),
    Up,
    Down,
    Left,
    Right,
}

/// What a key means, if anything: the eight directions on arrows (the four orthogonal ones),
/// `kulnjbhy` and the numpad digits, `.` to wait and `q` to quit.
pub fn key_intent(key: Key) -> Option<Intent> {
    let step = |direction| Some(Intent::Step(direction));
    match key {
        Key::Up | Key::Char('k' | '8') => step(Direction::North),
        Key::Char('u' | '9') => step(Direction::NorthEast),
        Key::Right | Key::Char('l' | '6') => step(Direction::East),
        Key::Char('n' | '3') => step(Direction::SouthEast),
        Key::Down | Key::Char('j' | '2') => step(Direction::South),
        Key::Char('b' | '1') => step(Direction::SouthWest),
        Key::Left | Key::Char('h' | '4') => step(Direction::West),
        Key::Char('y' | '7') => step(Direction::NorthWest),
        Key::Char('.' | '5') => Some(Intent::Wait(WAIT_SPAN)),
        Key::Char('q') => Some(Intent::Quit),
        Key::Char(_) => None,
    }
}

/// Draws the held advance, then takes `keys` one at a time until `q` or the keys run out;
/// each key with a meaning is an intent, and the screen is drawn after every advance.
///
/// # Errors
/// A refused advance (as an [`io::Error`]) or a failed write.
pub fn play<P: Port>(
    session: &mut PlaySession<P>,
    scenario_name: &str,
    keys: impl IntoIterator<Item = Key>,
    out: &mut impl Write,
) -> io::Result<()> {
    draw(session, scenario_name, out)?;
    // Bound: one advance and one screen per key.
    for key in keys {
        let Some(intent) = key_intent(key) else {
            continue;
        };
        let ended = session.intend(intent).map_err(io::Error::other)?;
        if ended {
            break;
        }
        draw(session, scenario_name, out)?;
    }
    Ok(())
}

/// Writes the screen for the session's held advance as text, below a cursor-home escape.
fn draw<P: Port>(
    session: &PlaySession<P>,
    scenario_name: &str,
    out: &mut impl Write,
) -> io::Result<()> {
    let buffer = screen::render(scenario_name, session.advance())?;
    write!(
        out,
        "\x1b[H\x1b[2J{}\r\n",
        screen::text(&buffer).replace('\n', "\r\n")
    )?;
    out.flush()
}
