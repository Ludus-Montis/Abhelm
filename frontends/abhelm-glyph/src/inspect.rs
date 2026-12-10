//! The inspect panel: the selected percept's elements, not prose (spec 0137 step 9). Each
//! trait and part the character holds about what it takes the percept to be, its trust mark
//! drawn as a style: confirmed bold, heard plain, assumed dim, open `?` (Decision 0137-5).

use abhelm_api::{Aspect, PerceivedElement, Percept, TrustMark};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph};

use crate::glyphs::{glyph, words};
use crate::percept_list::description;

/// Draws the inspect panel for `selected` into `area`; empty when nothing is selected.
pub fn draw(canvas: &mut Frame, area: Rect, selected: Option<&Percept>) {
    let block = Block::bordered().title(" Inspect ");
    let lines = selected.map(lines).unwrap_or_default();
    canvas.render_widget(Paragraph::new(lines).block(block), area);
}

fn lines(percept: &Percept) -> Vec<Line<'static>> {
    let mut lines = vec![
        Line::from(format!(
            "{}  {}",
            glyph(percept.subject.as_ref()),
            description(percept)
        )),
        Line::from(""),
    ];
    if let Some(likeness) = &percept.likeness {
        let differing = likeness.differing.iter().map(|element| {
            let name = match element {
                PerceivedElement::Trait(id) => words(&id.0),
                PerceivedElement::Part(id) => words(&id.0),
                PerceivedElement::Size => "size".to_owned(),
            };
            (name, Style::new())
        });
        lines.push(row("differs", differing.collect()));
    }
    let traits = marked(percept, |aspect| match aspect {
        Aspect::Trait(id) => Some(&id.0),
        Aspect::Part(_) => None,
    });
    let parts = marked(percept, |aspect| match aspect {
        Aspect::Part(id) => Some(&id.0),
        Aspect::Trait(_) => None,
    });
    lines.push(row("traits", traits));
    lines.push(row("parts", parts));
    lines
}

/// The facts whose aspect `key_of` picks, each named and styled by its trust mark.
fn marked(percept: &Percept, key_of: impl Fn(&Aspect) -> Option<&String>) -> Vec<(String, Style)> {
    percept
        .facts
        .iter()
        .filter_map(|(aspect, mark)| {
            let key = key_of(aspect)?;
            Some(match mark {
                TrustMark::Confirmed => (words(key), Style::new().add_modifier(Modifier::BOLD)),
                // Visible is styled apart in step 8 (Decision 0275-5); plain until then.
                TrustMark::Heard | TrustMark::Visible => (words(key), Style::new()),
                TrustMark::Assumed => (words(key), Style::new().add_modifier(Modifier::DIM)),
                TrustMark::Open => ("?".to_owned(), Style::new()),
            })
        })
        .collect()
}

/// A labelled row of entries two spaces apart; a lone `?` when there are none.
fn row(label: &str, entries: Vec<(String, Style)>) -> Line<'static> {
    let mut spans = vec![Span::raw(format!("{label:<9}"))];
    if entries.is_empty() {
        spans.push(Span::raw("?"));
    }
    for (index, (name, style)) in entries.into_iter().enumerate() {
        if index > 0 {
            spans.push(Span::raw("  "));
        }
        spans.push(Span::styled(name, style));
    }
    Line::from(spans)
}
