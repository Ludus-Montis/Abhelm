//! The glyph frontend's own reading of keys: which glyph a subject or a ground is drawn as,
//! and how a key reads in words. Glyphs belong to this frontend, not to content, so another
//! frontend draws the same percept its own way (spec 0137 step 9).

use abhelm_api::{GroundId, SubjectId};
use ratatui::style::Color;

/// The colour creature glyphs are drawn in, apart from the ground's (#279).
pub const CREATURE_COLOUR: Color = Color::LightRed;

/// The glyph for a held subject: a creature kind or a classification, by its key. A key not
/// in the table, or no subject at all, is `?`.
pub fn glyph(subject: Option<&SubjectId>) -> char {
    match subject.map(|subject| subject.0.as_str()) {
        Some("grey_wolf") => 'w',
        Some("rat") => 'r',
        Some("dog") => 'd',
        Some("human") => 'h',
        Some("reptile") => 'R',
        _ => '?',
    }
}

/// The glyph for a ground; `?` for a ground not in the table.
pub fn ground_glyph(ground: &GroundId) -> char {
    match ground.0.as_str() {
        "grass" => '.',
        "brush" => '"',
        "tree" => '♣',
        "camp" => '^',
        _ => '?',
    }
}

/// A key in words: `grey_wolf` reads "grey wolf".
pub fn words(key: &str) -> String {
    key.replace('_', " ")
}

/// A key in words after its indefinite article: "a grey wolf", "an owl".
pub fn with_article(key: &str) -> String {
    let words = words(key);
    let article = if words.starts_with(['a', 'e', 'i', 'o', 'u']) {
        "an"
    } else {
        "a"
    };
    format!("{article} {words}")
}
