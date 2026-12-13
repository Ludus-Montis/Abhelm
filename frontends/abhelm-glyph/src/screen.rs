//! The glyph screen: what the glyph frontend draws for one advance. A *passive view*: a pure
//! render of the perceived view and a frontend-side selection, with a status line, the map
//! of the tiles in sight beside the list of percepts, and the inspect panel below them (spec
//! 0137 step 9).

use abhelm_api::{Advance, PerceptId, StopReason};
use ratatui::Frame;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Style};
use ratatui::text::Line;
use ratatui::{Terminal, TerminalOptions, Viewport};

use crate::{inspect, map, percept_list};

/// A screen's size in cells: 80 by 45, which the 8×8 font at twice its size makes 1280×720.
pub const SCREEN_SIZE: (u16, u16) = (80, 45);

/// The map panel's width in cells: twenty tiles and the border.
const MAP_WIDTH: u16 = 42;

/// Draws the screen for `advance` of the scenario `scenario_name` onto `canvas`, the percept
/// `selected` (if any) in the inspect panel.
pub fn draw(
    canvas: &mut Frame,
    scenario_name: &str,
    advance: &Advance,
    selected: Option<PerceptId>,
) {
    let [status, top, bottom] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Fill(1),
        Constraint::Fill(1),
    ])
    .areas(canvas.area());
    let [map_area, list_area] =
        Layout::horizontal([Constraint::Length(MAP_WIDTH), Constraint::Fill(1)]).areas(top);
    let status_line = format!(
        "tick {} · stopped: {}",
        advance.tick.0,
        reason_text(advance.reason)
    );
    canvas.render_widget(
        Line::styled(status_line, Style::new().fg(Color::Cyan)),
        status,
    );
    let view = &advance.perceived;
    map::draw(canvas, map_area, scenario_name, view, selected);
    percept_list::draw(canvas, list_area, view, selected);
    let inspected = view
        .percepts
        .iter()
        .find(|percept| Some(percept.id) == selected);
    inspect::draw(canvas, bottom, inspected);
}

/// Why an advance stopped, in words.
pub fn reason_text(reason: StopReason) -> &'static str {
    match reason {
        StopReason::NeedsDecision => "needs a decision",
        StopReason::TicksElapsed => "ticks elapsed",
        StopReason::TickReached => "tick reached",
        StopReason::NoControlledCharacter => "no controlled character",
        StopReason::ControlledCharacterDead => "controlled character dead",
    }
}

/// The screen for `advance` at [`SCREEN_SIZE`], nothing selected.
///
/// # Errors
/// The test backend failed to draw.
pub fn render(scenario_name: &str, advance: &Advance) -> std::io::Result<Buffer> {
    render_at(SCREEN_SIZE, scenario_name, advance, None)
}

/// The screen for `advance` at `size` (width, height), `selected` inspected, drawn
/// off-terminal through ratatui's test backend.
///
/// # Errors
/// The test backend failed to draw.
pub fn render_at(
    size: (u16, u16),
    scenario_name: &str,
    advance: &Advance,
    selected: Option<PerceptId>,
) -> std::io::Result<Buffer> {
    let (width, height) = size;
    let area = Rect::new(0, 0, width, height);
    let mut terminal = Terminal::with_options(
        TestBackend::new(width, height),
        TerminalOptions {
            viewport: Viewport::Fixed(area),
        },
    )
    .map_err(std::io::Error::other)?;
    terminal
        .draw(|canvas| draw(canvas, scenario_name, advance, selected))
        .map_err(std::io::Error::other)?;
    Ok(terminal.backend().buffer().clone())
}

/// A screen's text, one line a row, trailing spaces trimmed.
pub fn text(buffer: &Buffer) -> String {
    let width = usize::from(buffer.area.width.max(1));
    buffer
        .content()
        .chunks(width)
        .map(|row| {
            let line: String = row.iter().map(ratatui::buffer::Cell::symbol).collect();
            line.trim_end().to_owned()
        })
        .collect::<Vec<_>>()
        .join("\n")
}
