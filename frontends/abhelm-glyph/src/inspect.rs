//! The inspect panel: the selected percept's elements, not prose (spec 0137 step 9). Each
//! trait and part the character holds about what it takes the percept to be, its trust mark
//! drawn as a style: confirmed bold and bright, heard plain, visible green,
//! open `?` (Decisions 0137-5, 0275-5). The panel's title is the legend.

use abhelm_api::{Aspect, PerceivedElement, Percept, TrustMark};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph};

use crate::glyphs::{glyph, words};
use crate::percept_list::phrase;

/// Draws the inspect panel for `selected` into `area`; empty when nothing is selected.
pub fn draw(canvas: &mut Frame, area: Rect, selected: Option<&Percept>) {
    let block = Block::bordered().title(legend());
    let lines = selected.map(lines).unwrap_or_default();
    canvas.render_widget(Paragraph::new(lines).block(block), area);
}

/// The panel's title: each trust mark's word in its own style.
fn legend() -> Line<'static> {
    let marks = [
        ("confirmed", TrustMark::Confirmed),
        ("heard", TrustMark::Heard),
        ("visible", TrustMark::Visible),
    ];
    let mut spans = vec![Span::raw(" Inspect  ")];
    for (word, mark) in marks {
        spans.push(Span::styled(word, mark_style(mark)));
        spans.push(Span::raw("  "));
    }
    spans.push(Span::raw("? open "));
    Line::from(spans)
}

/// How a fact with `mark` is drawn.
pub(crate) fn mark_style(mark: TrustMark) -> Style {
    match mark {
        TrustMark::Confirmed => Style::new().add_modifier(Modifier::BOLD).fg(Color::White),
        TrustMark::Heard | TrustMark::Open => Style::new(),
        TrustMark::Visible => Style::new().fg(Color::Green),
    }
}

fn lines(percept: &Percept) -> Vec<Line<'static>> {
    let mut lines = vec![
        Line::from(format!(
            "{}  {}",
            glyph(percept.recognised.subject.as_ref()),
            capitalised(&phrase(percept))
        )),
        Line::from(""),
    ];
    if let Some(likeness) = &percept.recognised.likeness {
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
        .recognised
        .facts
        .iter()
        .filter_map(|(aspect, mark)| {
            let key = key_of(aspect)?;
            let name = if *mark == TrustMark::Open {
                "?".to_owned()
            } else {
                words(key)
            };
            Some((name, mark_style(*mark)))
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

/// `text` with its first letter in capitals: the header opens a sentence.
fn capitalised(text: &str) -> String {
    let mut chars = text.chars();
    chars
        .next()
        .map(|first| first.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}
