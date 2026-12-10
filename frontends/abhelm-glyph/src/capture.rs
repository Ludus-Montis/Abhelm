//! The glyph capture (spec 0003 step 7a): a scenario's command script played on the port,
//! one screen drawn and rasterised every [`TICKS_PER_SCREEN`], and `capture.json` naming the
//! moments the showcase cuts its stills at. After the last screen comes one inspect screen per
//! percept, in list order (spec 0137 step 9). It sees only the port (`abhelm-api`).

use std::fmt;
use std::path::Path;

use abhelm_api::{Advance, AdvanceError, Command, CommandScript, Port, StopCondition, Tick};

use crate::{raster, record, screen};

/// The clock's step between screens: 33 ticks, about 30 screens a second of play.
pub const TICKS_PER_SCREEN: u64 = 33;

/// What a capture is of: the scenario's name and seed, its script and its last tick.
pub struct CaptureRequest<'script> {
    pub scenario_name: &'script str,
    pub seed: u64,
    pub script: &'script CommandScript,
    pub last_tick: Tick,
}

/// A capture that couldn't finish.
#[derive(Debug)]
pub enum CaptureError {
    /// The port refused an advance.
    Advance(AdvanceError),
    /// A screen or `capture.json` couldn't be written.
    Io(std::io::Error),
}

impl fmt::Display for CaptureError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CaptureError::Advance(error) => write!(formatter, "advance refused: {error}"),
            CaptureError::Io(error) => write!(formatter, "could not write: {error}"),
        }
    }
}

impl std::error::Error for CaptureError {}

/// The ticks a screen is drawn on: every [`TICKS_PER_SCREEN`] from 0, then the last tick.
pub fn screen_ticks(last_tick: Tick) -> Vec<Tick> {
    let mut ticks: Vec<Tick> = (0..=last_tick.0)
        .step_by(usize::try_from(TICKS_PER_SCREEN).unwrap_or(usize::MAX))
        .map(Tick)
        .collect();
    if ticks.last() != Some(&last_tick) {
        ticks.push(last_tick);
    }
    ticks
}

/// Plays `request` on `port` and writes `screen<NNNNNNNN>.ppm` for each screen tick and
/// `capture.json` into `out` (created if missing). Commands are given at their ticks, as
/// [`CommandScript::run`] gives them.
///
/// # Errors
/// [`CaptureError`]: a refused advance, or a file that couldn't be written.
pub fn capture(
    port: &mut dyn Port,
    request: &CaptureRequest,
    out: &Path,
) -> Result<(), CaptureError> {
    std::fs::create_dir_all(out).map_err(CaptureError::Io)?;
    let screens = screen_ticks(request.last_tick);
    let entries = &request.script.entries;
    let (mut next_entry, mut pending) = (0, Vec::new());
    let (mut last_text, mut last_view) = (String::new(), None);
    let (mut views, mut digests) = (Vec::new(), Vec::new());
    // Bound: one advance per screen tick and per script entry, in tick order.
    for (index, &screen_tick) in screens.iter().enumerate() {
        while let Some(&(tick, command)) = entries.get(next_entry)
            && tick < screen_tick
        {
            advance(port, &mut pending, tick)?;
            pending.push(command);
            next_entry += 1;
        }
        let advanced = advance(port, &mut pending, screen_tick)?;
        let buffer = screen::render(request.scenario_name, &advanced).map_err(CaptureError::Io)?;
        let picture = out.join(format!("screen{index:08}.ppm"));
        std::fs::write(picture, raster::ppm(&buffer)).map_err(CaptureError::Io)?;
        last_text = screen::text(&buffer);
        digests.push(screen_digest(&last_text));
        views.push(record::view(&advanced.perceived));
        last_view = Some(advanced);
        while let Some(&(tick, command)) = entries.get(next_entry)
            && tick == screen_tick
        {
            pending.push(command);
            next_entry += 1;
        }
    }
    if !pending.is_empty() {
        advance(port, &mut pending, request.last_tick)?;
    }
    let inspected = match &last_view {
        Some(last) => write_inspect_screens(request.scenario_name, last, out)?,
        None => 0,
    };
    write_views(request, &screens, &views, out)?;
    write_record(request, &screens, inspected, &last_text, &digests, out)
}

/// `views.json`: the perceived view at each capture moment, `key` null without commands.
fn write_views(
    request: &CaptureRequest,
    screens: &[Tick],
    views: &[serde_json::Value],
    out: &Path,
) -> Result<(), CaptureError> {
    let at = |index: &serde_json::Value| {
        index
            .as_u64()
            .and_then(|index| usize::try_from(index).ok())
            .and_then(|index| views.get(index))
            .cloned()
            .unwrap_or(serde_json::Value::Null)
    };
    let moments = moments(screens, request.script);
    let record = serde_json::json!({
        "first": at(&moments["first"]),
        "key": at(&moments["key"]),
        "midpoint": at(&moments["midpoint"]),
        "last": at(&moments["last"]),
    });
    let json = serde_json::to_string_pretty(&record).map_err(std::io::Error::other);
    std::fs::write(
        out.join("views.json"),
        json.map_err(CaptureError::Io)? + "\n",
    )
    .map_err(CaptureError::Io)
}

/// After the last screen, one `inspect<NN>.ppm` per percept of `last`, in list order, each
/// with that percept selected. Returns how many were written.
fn write_inspect_screens(
    scenario_name: &str,
    last: &Advance,
    out: &Path,
) -> Result<usize, CaptureError> {
    let percepts = &last.perceived.percepts;
    for (index, percept) in percepts.iter().enumerate() {
        let buffer = screen::render_at(screen::SCREEN_SIZE, scenario_name, last, Some(percept.id))
            .map_err(CaptureError::Io)?;
        let picture = out.join(format!("inspect{index:02}.ppm"));
        std::fs::write(picture, raster::ppm(&buffer)).map_err(CaptureError::Io)?;
    }
    Ok(percepts.len())
}

/// A screen's digest (FNV-1a, as the snapshot's) without its status line, the first line,
/// whose tick changes every screen: two screens with one digest show the same thing.
fn screen_digest(text: &str) -> String {
    let body = text.split_once('\n').map_or("", |(_, rest)| rest);
    let hash = body.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("{hash:016x}")
}

/// Advances to `tick`, giving the pending commands.
fn advance(
    port: &mut dyn Port,
    pending: &mut Vec<Command>,
    tick: Tick,
) -> Result<Advance, CaptureError> {
    port.advance(std::mem::take(pending), StopCondition::UntilTick(tick))
        .map_err(CaptureError::Advance)
}

/// The screen a moment's still is cut from: `first`, `key` (the first screen on or after the
/// script's last command; none without commands), `midpoint` and `last`.
pub fn moments(screens: &[Tick], script: &CommandScript) -> serde_json::Value {
    let last = screens.len().saturating_sub(1);
    let key = script
        .entries
        .last()
        .and_then(|&(tick, _)| screens.iter().position(|&screen| screen >= tick));
    serde_json::json!({ "first": 0, "key": key, "midpoint": screens.len() / 2, "last": last })
}

fn write_record(
    request: &CaptureRequest,
    screens: &[Tick],
    inspect_screens: usize,
    last_text: &str,
    digests: &[String],
    out: &Path,
) -> Result<(), CaptureError> {
    let record = serde_json::json!({
        "scenario": request.scenario_name,
        "seed": request.seed,
        "last_tick": request.last_tick.0,
        "ticks_per_screen": TICKS_PER_SCREEN,
        "screens": screens.len(),
        "inspect_screens": inspect_screens,
        "moments": moments(screens, request.script),
        "last_screen": last_text,
        "screen_digests": digests,
    });
    let json = serde_json::to_string_pretty(&record).map_err(std::io::Error::other);
    std::fs::write(
        out.join("capture.json"),
        json.map_err(CaptureError::Io)? + "\n",
    )
    .map_err(CaptureError::Io)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use abhelm_api::{
        Advance, Command, CommandScript, Description, IdentificationTier, PerceivedView, Percept,
        PerceptId, StopReason, Tick, Ticks, TilePosition,
    };

    use super::{moments, screen_digest, screen_ticks, write_inspect_screens};

    fn script_at(ticks: &[u64]) -> CommandScript {
        CommandScript {
            entries: ticks
                .iter()
                .map(|&tick| (Tick(tick), Command::Wait(Ticks(1))))
                .collect(),
        }
    }

    #[test]
    fn without_commands_there_is_no_key_moment() {
        let screens = screen_ticks(Tick(100));
        assert_eq!(
            moments(&screens, &script_at(&[]))["key"],
            serde_json::Value::Null
        );
    }

    #[test]
    fn the_key_moment_is_the_first_screen_on_or_after_the_last_command() {
        // Screens at 0, 33, 66, 99, 100.
        let screens = screen_ticks(Tick(100));
        assert_eq!(moments(&screens, &script_at(&[0, 40]))["key"], 2);
        assert_eq!(moments(&screens, &script_at(&[66]))["key"], 2);
        assert_eq!(moments(&screens, &script_at(&[100]))["key"], 4);
    }

    #[test]
    fn a_screens_digest_ignores_the_status_line() {
        let a = screen_digest("tick 33 · stopped: tick reached\nmap\nrow");
        let b = screen_digest("tick 66 · stopped: tick reached\nmap\nrow");
        assert_eq!(a, b);
        assert_ne!(
            a,
            screen_digest("tick 66 · stopped: tick reached\nmap\nrow2")
        );
    }

    fn unknown_at(id: u64, x: u32) -> Percept {
        Percept {
            id: PerceptId(id),
            at: TilePosition { x, y: 0 },
            tier: IdentificationTier::Unknown,
            subject: None,
            likeness: None,
            size_comparison: None,
            description: Description::default(),
            facts: BTreeMap::new(),
        }
    }

    #[test]
    fn a_replay_ends_with_one_inspect_screen_per_percept() {
        let out = std::env::temp_dir().join("abhelm_glyph_inspect_screens");
        let _ = std::fs::remove_dir_all(&out);
        std::fs::create_dir_all(&out).ok();
        let last = Advance {
            reason: StopReason::TickReached,
            tick: Tick(10),
            perceived: PerceivedView {
                percepts: vec![unknown_at(1, 1), unknown_at(2, 2)],
                ..PerceivedView::default()
            },
        };
        let written = write_inspect_screens("replay", &last, &out).ok();
        assert_eq!(written, Some(2));
        assert!(out.join("inspect00.ppm").is_file());
        assert!(out.join("inspect01.ppm").is_file());
        assert!(!out.join("inspect02.ppm").exists());
    }
}
