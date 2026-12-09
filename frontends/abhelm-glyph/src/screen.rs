//! The glyph screen: what the glyph frontend draws for one advance. Until spec 0137 fills the
//! perceived view, it shows only the clock and why the advance stopped (spec 0003 step 7a).

use abhelm_api::{Advance, StopReason};
use ratatui::Frame;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::text::Line;
use ratatui::widgets::{Block, Paragraph};
use ratatui::{Terminal, TerminalOptions, Viewport};

/// A screen's size in cells: 80 by 45, which the 8×8 font at twice its size makes 1280×720.
pub const SCREEN_SIZE: (u16, u16) = (80, 45);

/// Draws the screen for `advance` of the scenario `scenario_name` onto `canvas`.
pub fn draw(canvas: &mut Frame, scenario_name: &str, advance: &Advance) {
    let lines = vec![
        Line::from(format!("tick {}", advance.tick.0)),
        Line::from(format!("stopped: {}", reason_text(advance.reason))),
        Line::from(""),
        Line::styled(
            "Nothing perceived yet: the view fills once perception is built.",
            Style::new().fg(Color::DarkGray),
        ),
    ];
    let block = Block::bordered()
        .title(format!(" abhelm-glyph · {scenario_name} "))
        .border_style(Style::new().fg(Color::Cyan));
    canvas.render_widget(Paragraph::new(lines).block(block), canvas.area());
}

/// Why an advance stopped, in words.
pub fn reason_text(reason: StopReason) -> &'static str {
    match reason {
        StopReason::NeedsDecision => "needs a decision",
        StopReason::TicksElapsed => "ticks elapsed",
        StopReason::TickReached => "tick reached",
        StopReason::NoControlledCharacter => "no controlled character",
    }
}

/// The screen for `advance`, drawn off-terminal through ratatui's test backend.
pub fn render(scenario_name: &str, advance: &Advance) -> std::io::Result<Buffer> {
    let (width, height) = SCREEN_SIZE;
    let area = Rect::new(0, 0, width, height);
    let mut terminal = Terminal::with_options(
        TestBackend::new(width, height),
        TerminalOptions {
            viewport: Viewport::Fixed(area),
        },
    )
    .map_err(std::io::Error::other)?;
    terminal
        .draw(|canvas| draw(canvas, scenario_name, advance))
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
