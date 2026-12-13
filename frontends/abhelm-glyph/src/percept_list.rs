//! The list of percepts beside the map: each one's glyph and what it is taken to be, in the
//! view's order. The selected one's glyph is drawn reversed.

use abhelm_api::{Descriptor, Motion, PerceivedView, Percept, PerceptId, Posture};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph};

use crate::glyphs::{CREATURE_COLOUR, glyph, with_article};

/// What `percept` is taken to be, phrased from its description: "a grey wolf, standing
/// still", "a rat the size of a dog, lying still", "something, standing still".
pub fn phrase(percept: &Percept) -> String {
    let description = &percept.recognised.description;
    let mut words = description.identified_as.as_ref().map_or_else(
        || "something".to_owned(),
        |subject| with_article(&subject.0),
    );
    for descriptor in &description.descriptors {
        match descriptor {
            // "a grey wolf the size of a grey wolf" says nothing.
            Descriptor::SizeComparison(size)
                if description.identified_as.as_ref() != Some(&size.nearest) =>
            {
                words.push_str(" the size of ");
                words.push_str(&with_article(&size.nearest.0));
            }
            Descriptor::SizeComparison(_) => {}
            // "a wolf, standing still", "a rat, lying still": how its body is held, then
            // whether it moves (Decision 0341-5).
            Descriptor::Posture(Posture::Standing) => words.push_str(", standing"),
            Descriptor::Posture(Posture::Lying) => words.push_str(", lying"),
            Descriptor::Motion(Motion::Still) => words.push_str(" still"),
            Descriptor::Motion(Motion::Moving) => words.push_str(" and moving"),
            // "a rat, furred": a trait seen, after what it is taken to be.
            Descriptor::Trait(id) => {
                words.push_str(", ");
                words.push_str(&crate::glyphs::words(&id.0));
            }
        }
    }
    words
}

/// Draws the list of `view`'s percepts into `area`, `selected` marked.
pub fn draw(canvas: &mut Frame, area: Rect, view: &PerceivedView, selected: Option<PerceptId>) {
    let block = Block::bordered().title(" You see ");
    let width = usize::from(block.inner(area).width);
    let lines: Vec<Line> = view
        .percepts
        .iter()
        // The character knows themself; the list is what they see around them.
        .filter(|percept| !percept.is_self)
        .flat_map(|percept| entry(percept, selected == Some(percept.id), width))
        .collect();
    canvas.render_widget(Paragraph::new(lines).block(block), area);
}

/// One percept's lines: its glyph, then its description wrapped to `width` under itself.
fn entry(percept: &Percept, is_selected: bool, width: usize) -> Vec<Line<'static>> {
    let glyph_style = if is_selected {
        Style::new().add_modifier(Modifier::REVERSED)
    } else {
        Style::new().add_modifier(Modifier::BOLD)
    }
    .fg(CREATURE_COLOUR);
    let mut lines = Vec::new();
    for (index, row) in wrap(&phrase(percept), width.saturating_sub(3))
        .into_iter()
        .enumerate()
    {
        let lead = if index == 0 {
            Span::styled(
                glyph(percept.recognised.subject.as_ref()).to_string(),
                glyph_style,
            )
        } else {
            Span::raw(" ")
        };
        lines.push(Line::from(vec![lead, Span::raw("  "), Span::raw(row)]));
    }
    lines
}

/// `text` broken at spaces into rows of at most `width` characters (a longer word stands
/// alone on its row).
fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut rows: Vec<String> = Vec::new();
    for word in text.split(' ') {
        match rows.last_mut() {
            Some(row) if row.chars().count() + 1 + word.chars().count() <= width => {
                row.push(' ');
                row.push_str(word);
            }
            _ => rows.push(word.to_owned()),
        }
    }
    rows
}
