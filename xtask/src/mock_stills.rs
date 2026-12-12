//! `cargo xtask mock-stills [fixture] [out]`: draws a perceived-view fixture as one SVG
//! still per candidate look, for the owner to judge before an engine is picked (spec 0342
//! step 1; Decision 0342-3).
//!
//! A spike behind a read-only adapter: it reads only the fixture, a perceived view
//! hand-edited with the distinctness and spread the API does not carry yet, and draws tier
//! as form, distinctness as opacity and a spread as an area. Each tile and percept is one
//! line of SVG, so a reviewer (and the test) can read the still as text.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use serde_json::Value;

/// The fixture the task draws when it is given none.
const DEFAULT_FIXTURE: &str = "xtask/tests/fixtures/mock_stills/know-your-enemy-seen.json";
/// Where the stills go when the task is given no directory.
const DEFAULT_OUT: &str = "docs/design/mocks/0342";
/// One tile's side, in pixels.
const CELL: f64 = 32.0;

/// A candidate look: how a still draws the same belief.
#[derive(Clone, Copy)]
enum Look {
    /// A terminal's glyphs on a dark ground: the look the glyph frontend has now.
    Glyph,
    /// Flat coloured tiles and plain shapes.
    Flat,
    /// The flat look with rounded tiles and blur growing as distinctness falls.
    Soft,
    /// Soft's tiles with each ground's glyph on its colour, all at full strength: distance
    /// limits how much is made out (the form), never how clearly it is drawn (owner's notes
    /// on PR #395).
    Detail,
}

const LOOKS: [(Look, &str); 4] = [
    (Look::Glyph, "glyph"),
    (Look::Flat, "flat"),
    (Look::Soft, "soft"),
    (Look::Detail, "detail"),
];

/// The least distinctness at which a kind, then a category, is made out in the detail
/// look: the mock's hand-set bands, until a rule decides how distance limits detail.
const KIND_MADE_OUT: f64 = 0.4;
const CATEGORY_MADE_OUT: f64 = 0.3;

/// A tile in sight, as the fixture holds it.
struct Tile {
    x: u64,
    y: u64,
    ground: String,
    distinctness: f64,
}

/// How specifically a percept is identified.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Tier {
    Unknown,
    Category,
    Kind,
}

/// A percept, as the fixture holds it.
struct Percept {
    id: u64,
    x: u64,
    y: u64,
    tier: Tier,
    subject: Option<String>,
    size_class: Option<String>,
    distinctness: f64,
    spread: f64,
}

/// The perceived view the stills are drawn from.
struct View {
    tile_size: f64,
    character_at: Option<(u64, u64)>,
    tiles: Vec<Tile>,
    percepts: Vec<Percept>,
}

/// Runs the task: `rest` is `[fixture] [out]`, each relative to `root` by default.
pub fn run(rest: &[String], root: &Path) -> ExitCode {
    let fixture = rest
        .first()
        .map_or_else(|| root.join(DEFAULT_FIXTURE), PathBuf::from);
    let out = rest
        .get(1)
        .map_or_else(|| root.join(DEFAULT_OUT), PathBuf::from);
    match write_stills(&fixture, &out) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("mock-stills: {error}");
            ExitCode::from(2)
        }
    }
}

fn write_stills(fixture: &Path, out: &Path) -> Result<(), String> {
    let text = std::fs::read_to_string(fixture)
        .map_err(|error| format!("{}: {error}", fixture.display()))?;
    let value: Value =
        serde_json::from_str(&text).map_err(|error| format!("{}: {error}", fixture.display()))?;
    let view = read_view(&value).ok_or_else(|| format!("{}: not a view", fixture.display()))?;
    std::fs::create_dir_all(out).map_err(|error| format!("{}: {error}", out.display()))?;
    for (look, name) in LOOKS {
        let path = out.join(format!("{name}.svg"));
        std::fs::write(&path, draw(&view, look))
            .map_err(|error| format!("{}: {error}", path.display()))?;
    }
    Ok(())
}

fn read_view(value: &Value) -> Option<View> {
    let tiles = value["tiles"]
        .as_array()?
        .iter()
        .map(|tile| {
            Some(Tile {
                x: tile["at"]["x"].as_u64()?,
                y: tile["at"]["y"].as_u64()?,
                ground: tile["ground"].as_str()?.to_owned(),
                distinctness: tile["distinctness"].as_f64()?,
            })
        })
        .collect::<Option<Vec<_>>>()?;
    let percepts = value["percepts"]
        .as_array()?
        .iter()
        .map(read_percept)
        .collect::<Option<Vec<_>>>()?;
    let at = &value["character_at"];
    Some(View {
        tile_size: value["tile_size"].as_f64()?,
        character_at: at["x"].as_u64().zip(at["y"].as_u64()),
        tiles,
        percepts,
    })
}

fn read_percept(percept: &Value) -> Option<Percept> {
    let tier = match percept["tier"].as_str()? {
        "unknown" => Tier::Unknown,
        "category" => Tier::Category,
        "kind" => Tier::Kind,
        _ => return None,
    };
    let size_class = percept["description"]["descriptors"]
        .as_array()?
        .iter()
        .find_map(|descriptor| descriptor["size_comparison"]["nearest"].as_str())
        .map(str::to_owned);
    Some(Percept {
        id: percept["id"].as_u64()?,
        x: percept["at"]["x"].as_u64()?,
        y: percept["at"]["y"].as_u64()?,
        tier,
        subject: percept["subject"].as_str().map(str::to_owned),
        size_class,
        distinctness: percept["distinctness"].as_f64()?,
        spread: percept["spread"].as_f64()?,
    })
}

/// A tile's centre, in pixels.
#[expect(clippy::cast_precision_loss, reason = "tile coordinates are small")]
fn centre(x: u64, y: u64) -> (f64, f64) {
    ((x as f64 + 0.5) * CELL, (y as f64 + 0.5) * CELL)
}

/// The still of `view` in `look`.
fn draw(view: &View, look: Look) -> String {
    let columns = view.tiles.iter().map(|tile| tile.x + 1).max().unwrap_or(0);
    let rows = view.tiles.iter().map(|tile| tile.y + 1).max().unwrap_or(0);
    let (width, height) = centre(columns, rows);
    let (width, height) = (width - CELL / 2.0, height - CELL / 2.0);
    let background = match look {
        Look::Glyph => "#101014",
        Look::Flat | Look::Soft | Look::Detail => "#1c1f1a",
    };
    let mut svg = String::new();
    let _ = writeln!(
        svg,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {width} {height}\" \
         width=\"{width}\" height=\"{height}\" font-family=\"monospace\">"
    );
    if matches!(look, Look::Soft) {
        svg.push_str(&soft_filters(&view.percepts));
    }
    let _ = writeln!(
        svg,
        "<rect width=\"{width}\" height=\"{height}\" fill=\"{background}\"/>"
    );
    for tile in &view.tiles {
        svg.push_str(&draw_tile(tile, look));
    }
    for percept in &view.percepts {
        svg.push_str(&draw_spread(percept, view.tile_size, look));
    }
    if let Some((x, y)) = view.character_at {
        let (cx, cy) = centre(x, y);
        let _ = writeln!(
            svg,
            "<text class=\"character\" x=\"{cx}\" y=\"{}\" text-anchor=\"middle\" \
             font-size=\"22\" fill=\"#ffffff\">@</text>",
            cy + 8.0
        );
    }
    for percept in &view.percepts {
        svg.push_str(&draw_percept(percept, look));
    }
    svg.push_str("</svg>\n");
    svg
}

/// One blur filter per percept in the soft look: blur grows as distinctness falls.
fn soft_filters(percepts: &[Percept]) -> String {
    let mut defs = String::from("<defs>\n");
    for percept in percepts {
        let deviation = (1.0 - percept.distinctness) * 3.0;
        let _ = writeln!(
            defs,
            "<filter id=\"blur{}\"><feGaussianBlur stdDeviation=\"{deviation:.2}\"/></filter>",
            percept.id
        );
    }
    defs.push_str("</defs>\n");
    defs
}

/// A ground's colour in the coloured looks; an unlisted ground gets a grey from its key.
fn ground_colour(ground: &str) -> String {
    match ground {
        "grass" => "#4f7a3a".to_owned(),
        "brush" => "#6b6a2e".to_owned(),
        "tree" => "#1f4d2b".to_owned(),
        "camp" => "#7a5230".to_owned(),
        other => {
            let shade = other.bytes().fold(64_u8, u8::wrapping_add) % 64 + 64;
            format!("#{shade:02x}{shade:02x}{shade:02x}")
        }
    }
}

/// A ground's glyph in the glyph look; an unlisted ground shows its key's first letter.
fn ground_glyph(ground: &str) -> String {
    match ground {
        "grass" => ".".to_owned(),
        "brush" => "\"".to_owned(),
        "tree" => "♣".to_owned(),
        "camp" => "^".to_owned(),
        other => other.chars().next().map(String::from).unwrap_or_default(),
    }
}

/// Distinctness as an `opacity` attribute, in the looks that draw it as clarity.
fn clarity(look: Look, distinctness: f64) -> String {
    match look {
        Look::Detail => String::new(),
        Look::Glyph | Look::Flat | Look::Soft => format!(" opacity=\"{distinctness}\""),
    }
}

fn soft_tile(left: f64, top: f64, ground: &str) -> String {
    format!(
        "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"8\" fill=\"{}\"/>",
        left + 1.0,
        top + 1.0,
        CELL - 2.0,
        CELL - 2.0,
        ground_colour(ground)
    )
}

fn draw_tile(tile: &Tile, look: Look) -> String {
    let (cx, cy) = centre(tile.x, tile.y);
    let (left, top) = (cx - CELL / 2.0, cy - CELL / 2.0);
    let open = format!(
        "<g class=\"tile\" data-at=\"{},{}\" data-key=\"{}\"{}>",
        tile.x,
        tile.y,
        tile.ground,
        clarity(look, tile.distinctness)
    );
    let body = match look {
        Look::Glyph => format!(
            "<text x=\"{cx}\" y=\"{}\" text-anchor=\"middle\" font-size=\"20\" \
             fill=\"#8a9a7a\">{}</text>",
            cy + 7.0,
            escape(&ground_glyph(&tile.ground))
        ),
        Look::Flat => format!(
            "<rect x=\"{left}\" y=\"{top}\" width=\"{CELL}\" height=\"{CELL}\" fill=\"{}\"/>",
            ground_colour(&tile.ground)
        ),
        // A tile's glyph only where it is made out; colour alone beyond.
        Look::Detail if tile.distinctness >= KIND_MADE_OUT => format!(
            "{}<text x=\"{cx}\" y=\"{}\" text-anchor=\"middle\" font-size=\"18\" \
             fill=\"#e8e4d0\" fill-opacity=\"0.55\">{}</text>",
            soft_tile(left, top, &tile.ground),
            cy + 6.0,
            escape(&ground_glyph(&tile.ground))
        ),
        Look::Soft | Look::Detail => soft_tile(left, top, &tile.ground),
    };
    format!("{open}{body}</g>\n")
}

/// A non-zero spread as a dashed area around the believed tile; nothing for zero.
fn draw_spread(percept: &Percept, tile_size: f64, look: Look) -> String {
    if percept.spread <= 0.0 {
        return String::new();
    }
    let (cx, cy) = centre(percept.x, percept.y);
    let radius = (percept.spread / tile_size + 0.5) * CELL;
    format!(
        "<circle class=\"spread\" data-id=\"{}\" cx=\"{cx}\" cy=\"{cy}\" r=\"{radius}\" \
         fill=\"#d8d0b0\" fill-opacity=\"0.18\" stroke=\"#d8d0b0\" stroke-dasharray=\"4 4\"{}/>\n",
        percept.id,
        clarity(look, percept.distinctness)
    )
}

/// The tier a percept is drawn at: in the detail look, the held tier capped by how much
/// its distinctness lets the character make out; in the others, the held tier.
fn shown_tier(percept: &Percept, look: Look) -> Tier {
    let made_out = if percept.distinctness >= KIND_MADE_OUT {
        Tier::Kind
    } else if percept.distinctness >= CATEGORY_MADE_OUT {
        Tier::Category
    } else {
        Tier::Unknown
    };
    match look {
        Look::Detail => percept.tier.min(made_out),
        Look::Glyph | Look::Flat | Look::Soft => percept.tier,
    }
}

fn draw_percept(percept: &Percept, look: Look) -> String {
    let (cx, cy) = centre(percept.x, percept.y);
    let tier = shown_tier(percept, look);
    // A key only when the percept is made out as what is held; a kind seen too far off for
    // its kind fits no held category here, so it shows as a creature (`c`) with no key.
    let subject = percept.subject.as_ref().filter(|_| tier == percept.tier);
    if matches!(look, Look::Detail) {
        return draw_detail_percept(percept, tier, subject.map(String::as_str), cx, cy);
    }
    let (form, key_attribute) = match (&tier, subject) {
        (Tier::Unknown, _) | (_, None) => (
            "silhouette",
            format!(
                " data-size-class=\"{}\"",
                percept.size_class.as_deref().unwrap_or_default()
            ),
        ),
        (Tier::Category, Some(subject)) => ("generic", format!(" data-key=\"{subject}\"")),
        (Tier::Kind, Some(subject)) => ("kind", format!(" data-key=\"{subject}\"")),
    };
    let filter = match look {
        Look::Soft => format!(" filter=\"url(#blur{})\"", percept.id),
        Look::Glyph | Look::Flat | Look::Detail => String::new(),
    };
    let label = percept.subject.as_deref().unwrap_or_default();
    let body = match (look, form) {
        (Look::Glyph, "silhouette") => glyph_text(cx, cy, "?", "#c0c0c0"),
        (Look::Glyph, "generic") => glyph_text(cx, cy, &initial(label, false), "#d0a060"),
        (Look::Glyph, _) => glyph_text(cx, cy, &initial(label, true), "#f0e0a0"),
        (_, "silhouette") => format!(
            "<ellipse cx=\"{cx}\" cy=\"{cy}\" rx=\"12\" ry=\"9\" fill=\"#0a0a0a\"/>\
             <text x=\"{cx}\" y=\"{}\" text-anchor=\"middle\" font-size=\"8\" \
             fill=\"#c0c0c0\">≈{}</text>",
            cy + 20.0,
            percept.size_class.as_deref().unwrap_or_default()
        ),
        (_, "generic") => format!(
            "<path d=\"M{cx} {} L{} {cy} L{cx} {} L{} {cy} Z\" fill=\"#d0a060\" \
             stroke=\"#3a2a10\"/>{}",
            cy - 12.0,
            cx + 12.0,
            cy + 12.0,
            cx - 12.0,
            caption(cx, cy, label)
        ),
        _ => format!(
            "<circle cx=\"{cx}\" cy=\"{cy}\" r=\"12\" fill=\"#f0e0a0\" stroke=\"#3a3010\"/>\
             <text x=\"{cx}\" y=\"{}\" text-anchor=\"middle\" font-size=\"12\" \
             fill=\"#3a3010\">{}</text>{}",
            cy + 4.0,
            escape(&initial(label, true)),
            caption(cx, cy, label)
        ),
    };
    format!(
        "<g class=\"percept\" data-id=\"{}\" data-form=\"{form}\"{key_attribute}{}{filter}>\
         {body}</g>\n",
        percept.id,
        clarity(look, percept.distinctness)
    )
}

/// A percept in the detail look: one bare glyph, like the character's `@`, at full strength. `?` for
/// something, `c` for a creature not made out further, a category's small initial, a
/// kind's capital.
fn draw_detail_percept(
    percept: &Percept,
    tier: Tier,
    subject: Option<&str>,
    cx: f64,
    cy: f64,
) -> String {
    let size_class = percept.size_class.as_deref().unwrap_or_default();
    let (form, attribute, glyph, label) = match (tier, subject) {
        (Tier::Unknown, _) => (
            "silhouette",
            format!(" data-size-class=\"{size_class}\""),
            "?".to_owned(),
            format!("≈{size_class}"),
        ),
        (Tier::Category | Tier::Kind, None) => (
            "generic",
            format!(" data-size-class=\"{size_class}\""),
            "c".to_owned(),
            format!("≈{size_class}"),
        ),
        (Tier::Category, Some(key)) => (
            "generic",
            format!(" data-key=\"{key}\""),
            initial(key, false),
            key.to_owned(),
        ),
        (Tier::Kind, Some(key)) => (
            "kind",
            format!(" data-key=\"{key}\""),
            initial(key, true),
            key.to_owned(),
        ),
    };
    format!(
        "<g class=\"percept\" data-id=\"{}\" data-form=\"{form}\"{attribute}>\
         <text x=\"{cx}\" y=\"{}\" text-anchor=\"middle\" font-size=\"26\" font-weight=\"bold\" \
         fill=\"#f0e0a0\" stroke=\"#15130f\" stroke-width=\"3\" paint-order=\"stroke\">{}</text>{}\
         </g>\n",
        percept.id,
        cy + 9.0,
        escape(&glyph),
        caption(cx, cy, &label)
    )
}

fn glyph_text(cx: f64, cy: f64, glyph: &str, colour: &str) -> String {
    format!(
        "<text x=\"{cx}\" y=\"{}\" text-anchor=\"middle\" font-size=\"22\" \
         font-weight=\"bold\" fill=\"{colour}\">{}</text>",
        cy + 8.0,
        escape(glyph)
    )
}

fn caption(cx: f64, cy: f64, label: &str) -> String {
    format!(
        "<text x=\"{cx}\" y=\"{}\" text-anchor=\"middle\" font-size=\"8\" \
         fill=\"#f0f0f0\">{}</text>",
        cy + 22.0,
        escape(label)
    )
}

/// A key's first letter: capital for a kind, small for a category.
fn initial(key: &str, capital: bool) -> String {
    let letter = key.chars().next().unwrap_or('?');
    if capital {
        letter.to_uppercase().collect()
    } else {
        letter.to_lowercase().collect()
    }
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
