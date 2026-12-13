//! The glyph frontend: a terminal view of what the character believes.
//!
//! It sees the world only through [`abhelm_api`]. `abhelm-glyph capture <scenario> <out>`
//! plays a scenario through the glyph renderer into screen pictures and `capture.json`, for
//! the showcase (spec 0003 step 7). `content/` is found beside the executable, else in the
//! working directory.
//!
//! This file is the binary's root, the one place a frontend may name its launcher,
//! [`abhelm_scenario`], which builds the sim behind the port (Decision 0026-1). The rest of
//! the frontend (`capture`, `screen`, `raster`) sees only `abhelm-api` (`xtask arch-check`).

use std::io::{IsTerminal, Read};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use abhelm_api::{Advance, AdvanceError, Command, Port, StopCondition, Tick};
use abhelm_play::PlaySession;
use abhelm_scenario::{Scenario, load_content, running_content_root, start};

use abhelm_glyph::capture::{CaptureRequest, capture};
use abhelm_glyph::play::{Key, play};

fn main() -> ExitCode {
    let arguments: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    match arguments.as_slice() {
        [verb, scenario, out] if verb.as_os_str() == "capture" => run_capture(scenario, out),
        [verb, scenario] if verb.as_os_str() == "play" => run_play(scenario),
        [] => {
            println!(
                "abhelm-glyph {}: nothing to show yet; `capture <scenario> <out>` records one",
                env!("CARGO_PKG_VERSION")
            );
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!(
                "usage: abhelm-glyph [capture <scenario.json> <out directory> | play <scenario.json>]"
            );
            ExitCode::from(2)
        }
    }
}

/// Loads the scenario and content, starts the sim behind the port and captures the run.
fn run_capture(scenario_path: &Path, out: &Path) -> ExitCode {
    let name = scenario_path
        .file_stem()
        .map_or_else(String::new, |stem| stem.to_string_lossy().into_owned());
    let result = Scenario::load(scenario_path)
        .and_then(|scenario| {
            let content = load_content(&running_content_root()?)?;
            let script = scenario.command_script()?;
            Ok((start(&scenario, &content)?, scenario, script))
        })
        .map_err(|error| error.to_string())
        .and_then(|(mut port, scenario, script)| {
            let request = CaptureRequest {
                scenario_name: &name,
                seed: scenario.seed,
                script: &script,
                last_tick: Tick(scenario.last_tick),
            };
            capture(port.as_mut(), &request, out).map_err(|error| error.to_string())
        });
    match result {
        Ok(()) => {
            println!(
                "{}: captured into {}",
                scenario_path.display(),
                out.display()
            );
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{}: {error}", scenario_path.display());
            ExitCode::FAILURE
        }
    }
}

/// Starts the sim behind the port and plays it: keys from the terminal (raw mode, one key at
/// a time), or, when stdin is not a terminal, one key per character of stdin.
fn run_play(scenario_path: &Path) -> ExitCode {
    let name = scenario_path
        .file_stem()
        .map_or_else(String::new, |stem| stem.to_string_lossy().into_owned());
    let port = Scenario::load(scenario_path)
        .and_then(|scenario| {
            let content = load_content(&running_content_root()?)?;
            start(&scenario, &content)
        })
        .map_err(|error| error.to_string());
    let result = port.and_then(|port| {
        let port = Launched(port);
        let mut session = PlaySession::start(port).map_err(|error| error.to_string())?;
        let mut out = std::io::stdout();
        if std::io::stdin().is_terminal() {
            terminal_play(&mut session, &name, &mut out)
        } else {
            let mut text = String::new();
            std::io::stdin()
                .read_to_string(&mut text)
                .map_err(|error| error.to_string())?;
            play(&mut session, &name, text.chars().map(Key::Char), &mut out)
        }
        .map_err(|error| error.to_string())
    });
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{}: {error}", scenario_path.display());
            ExitCode::FAILURE
        }
    }
}

/// Plays with the terminal in raw mode, restored afterwards.
fn terminal_play(
    session: &mut PlaySession<Launched>,
    name: &str,
    out: &mut std::io::Stdout,
) -> std::io::Result<()> {
    use ratatui::crossterm::event::{self, Event, KeyCode, KeyEventKind};
    use ratatui::crossterm::terminal::enable_raw_mode;
    enable_raw_mode()?;
    let keys = std::iter::from_fn(|| {
        loop {
            match event::read() {
                Ok(Event::Key(key)) if key.kind == KeyEventKind::Press => {
                    return Some(match key.code {
                        KeyCode::Up => Key::Up,
                        KeyCode::Down => Key::Down,
                        KeyCode::Left => Key::Left,
                        KeyCode::Right => Key::Right,
                        KeyCode::Char(c) => Key::Char(c),
                        _ => continue,
                    });
                }
                Ok(_) => {}
                Err(_) => return None,
            }
        }
    });
    let _restore = RawMode;
    play(session, name, keys, out)
}

/// Puts the terminal back out of raw mode when dropped, however the loop ends.
struct RawMode;

impl Drop for RawMode {
    fn drop(&mut self) {
        let _ = ratatui::crossterm::terminal::disable_raw_mode();
    }
}

/// The port the launcher built, which the session can own: a boxed port is not itself a
/// `Port`, so this forwards to it.
struct Launched(Box<dyn Port>);

impl Port for Launched {
    fn advance(
        &mut self,
        commands: Vec<Command>,
        until: StopCondition,
    ) -> Result<Advance, AdvanceError> {
        self.0.advance(commands, until)
    }
}
