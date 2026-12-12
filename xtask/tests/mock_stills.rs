//! `cargo xtask mock-stills [fixture] [out]`: mock SVG stills of the candidate looks, drawn
//! from a perceived-view fixture only (spec 0342 step 1; Decision 0342-3).
//!
//! The fixture is the `know-your-enemy-seen` view at tick 1000, hand-edited with what the
//! API cannot carry yet: an unknown percept, a distinctness on each percept (one at 0.3) and
//! a 2 m spread on the reptile.

mod support;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;
use support::{fixture, repository};

const LOOKS: [&str; 4] = ["glyph", "flat", "soft", "detail"];

/// The looks that draw distinctness as clarity; `detail` draws it as how much is made out.
const CLARITY_LOOKS: [&str; 3] = ["glyph", "flat", "soft"];

fn view_fixture() -> PathBuf {
    repository().join("xtask/tests/fixtures/mock_stills/know-your-enemy-seen.json")
}

fn view() -> Value {
    let text = std::fs::read_to_string(view_fixture()).expect("the fixture reads");
    serde_json::from_str(&text).expect("the fixture is JSON")
}

/// Runs the task on the fixture into a fresh directory and returns each look's SVG.
fn stills(name: &str) -> Vec<(&'static str, String)> {
    let out = fixture(name);
    let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .arg("mock-stills")
        .arg(view_fixture())
        .arg(&out)
        .output()
        .expect("xtask starts");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    LOOKS
        .iter()
        .map(|look| {
            let path = out.join(format!("{look}.svg"));
            let text = std::fs::read_to_string(&path)
                .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
            (*look, text)
        })
        .collect()
}

/// Every value of `attribute` on elements of `class`, in document order.
fn attribute_values(svg: &str, class: &str, attribute: &str) -> Vec<String> {
    svg.lines()
        .filter(|line| line.contains(&format!("class=\"{class}\"")))
        .filter_map(|line| attribute_value(line, attribute))
        .collect()
}

fn attribute_value(line: &str, attribute: &str) -> Option<String> {
    let start = line.find(&format!(" {attribute}=\""))? + attribute.len() + 3;
    let length = line.get(start..)?.find('"')?;
    line.get(start..start + length).map(str::to_owned)
}

/// The line of the percept with `id`.
fn percept_line(svg: &str, id: u64) -> &str {
    svg.lines()
        .find(|line| {
            line.contains("class=\"percept\"") && line.contains(&format!(" data-id=\"{id}\""))
        })
        .unwrap_or_else(|| panic!("no percept {id} in:\n{svg}"))
}

fn position(value: &Value) -> String {
    format!("{},{}", value["x"], value["y"])
}

#[test]
fn each_look_draws_every_tile_and_percept_and_nothing_else() {
    let view = view();
    let tiles: BTreeSet<String> = view["tiles"]
        .as_array()
        .expect("tiles")
        .iter()
        .map(|tile| position(&tile["at"]))
        .collect();
    let percepts: BTreeSet<String> = view["percepts"]
        .as_array()
        .expect("percepts")
        .iter()
        .map(|percept| percept["id"].to_string())
        .collect();

    for (look, svg) in stills("mock_stills_draws_the_view") {
        let drawn_tiles: Vec<String> = attribute_values(&svg, "tile", "data-at");
        let drawn_percepts: Vec<String> = attribute_values(&svg, "percept", "data-id");
        assert_eq!(drawn_tiles.len(), tiles.len(), "{look}: a tile drawn twice");
        assert_eq!(
            drawn_tiles.into_iter().collect::<BTreeSet<_>>(),
            tiles,
            "{look}"
        );
        assert_eq!(drawn_percepts.len(), percepts.len(), "{look}");
        assert_eq!(
            drawn_percepts.into_iter().collect::<BTreeSet<_>>(),
            percepts,
            "{look}"
        );
    }
}

#[test]
fn no_still_holds_a_key_absent_from_the_fixture() {
    let text = std::fs::read_to_string(view_fixture()).expect("the fixture reads");
    assert!(
        !text.contains("giant_rat"),
        "the fixture must be belief only"
    );

    for (look, svg) in stills("mock_stills_hold_only_fixture_keys") {
        assert!(!svg.contains("giant_rat"), "{look}");
        assert!(!svg.contains("giant_snake"), "{look}");
        for attribute in ["data-key", "data-size-class"] {
            for class in ["tile", "percept"] {
                for key in attribute_values(&svg, class, attribute) {
                    assert!(
                        text.contains(&format!("\"{key}\"")),
                        "{look}: `{key}` is not in the fixture"
                    );
                }
            }
        }
    }
}

#[test]
fn tier_draws_as_form_distinctness_as_opacity_and_spread_as_an_area() {
    let view = view();
    for (look, svg) in stills("mock_stills_tier_distinctness_spread")
        .into_iter()
        .filter(|(look, _)| CLARITY_LOOKS.contains(look))
    {
        let tile_opacities: BTreeSet<(String, String)> = svg
            .lines()
            .filter(|line| line.contains("class=\"tile\""))
            .filter_map(|line| {
                attribute_value(line, "data-at").zip(attribute_value(line, "opacity"))
            })
            .collect();
        for tile in view["tiles"].as_array().expect("tiles") {
            let expected = (
                position(&tile["at"]),
                tile["distinctness"]
                    .as_f64()
                    .expect("a distinctness")
                    .to_string(),
            );
            assert!(
                tile_opacities.contains(&expected),
                "{look} tile {expected:?}"
            );
        }
        for percept in view["percepts"].as_array().expect("percepts") {
            let id = percept["id"].as_u64().expect("an id");
            let line = percept_line(&svg, id);
            let form = attribute_value(line, "data-form");
            let expected_form = match percept["tier"].as_str() {
                Some("unknown") => "silhouette",
                Some("category") => "generic",
                Some("kind") => "kind",
                other => panic!("tier {other:?}"),
            };
            assert_eq!(form.as_deref(), Some(expected_form), "{look} percept {id}");
            if expected_form == "silhouette" {
                let size_class =
                    percept["description"]["descriptors"][0]["size_comparison"]["nearest"].as_str();
                assert_eq!(
                    attribute_value(line, "data-size-class").as_deref(),
                    size_class,
                    "{look} percept {id}"
                );
                assert_eq!(attribute_value(line, "data-key"), None, "{look}");
            } else {
                assert_eq!(
                    attribute_value(line, "data-key").as_deref(),
                    percept["subject"].as_str(),
                    "{look} percept {id}"
                );
            }
            let opacity: f64 = attribute_value(line, "opacity")
                .and_then(|value| value.parse().ok())
                .unwrap_or_else(|| panic!("{look} percept {id}: no opacity"));
            let distinctness = percept["distinctness"].as_f64().expect("a distinctness");
            assert!((opacity - distinctness).abs() < 1e-9, "{look} percept {id}");

            let spread = percept["spread"].as_f64().expect("a spread");
            let areas = attribute_values(&svg, "spread", "data-id");
            assert_eq!(
                areas.contains(&id.to_string()),
                spread > 0.0,
                "{look} percept {id}: spread {spread}"
            );
        }
    }
}

/// A glyph's style: every attribute of its `<text>` but where it is.
fn glyph_style(line: &str) -> Vec<String> {
    let text = line
        .get(line.find("<text").expect("a glyph")..)
        .unwrap_or_default();
    let text = text
        .get(..text.find('>').unwrap_or(text.len()))
        .unwrap_or_default();
    text.split_whitespace()
        .skip(1)
        .filter(|attribute| {
            !attribute.starts_with("x=")
                && !attribute.starts_with("y=")
                && !attribute.starts_with("class=")
        })
        .map(str::to_owned)
        .collect()
}

/// The tier the `detail` look draws: the held tier, capped by how much distinctness lets the
/// character make out (the mock's bands: 0.4 for a kind, 0.3 for a category).
fn detail_tier(tier: &str, distinctness: f64) -> &str {
    let cap = if distinctness >= 0.4 {
        "kind"
    } else if distinctness >= 0.3 {
        "category"
    } else {
        "unknown"
    };
    let rank = |tier: &str| {
        ["unknown", "category", "kind"]
            .iter()
            .position(|t| *t == tier)
    };
    if rank(tier) <= rank(cap) { tier } else { cap }
}

#[test]
fn the_detail_look_draws_at_full_strength_and_distance_limits_the_form() {
    let view = view();
    let (_, svg) = stills("mock_stills_detail")
        .into_iter()
        .find(|(look, _)| *look == "detail")
        .expect("a detail still");
    assert!(!svg.contains(" opacity=\""), "nothing is faded:\n{svg}");
    assert!(!svg.contains("feGaussianBlur"), "nothing is blurred");

    for tile in view["tiles"].as_array().expect("tiles") {
        let at = position(&tile["at"]);
        let line = svg
            .lines()
            .find(|line| line.contains(&format!(" data-at=\"{at}\"")))
            .unwrap_or_else(|| panic!("no tile {at}"));
        let near = tile["distinctness"].as_f64().expect("a distinctness") >= 0.4;
        assert_eq!(
            line.contains("<text"),
            near,
            "tile {at}: its glyph only where it is made out, colour alone beyond"
        );
    }

    let character = svg
        .lines()
        .find(|line| line.contains("class=\"character\""))
        .expect("the character");
    let mut forms = Vec::new();
    for percept in view["percepts"].as_array().expect("percepts") {
        let id = percept["id"].as_u64().expect("an id");
        let line = percept_line(&svg, id);
        assert!(
            !line.contains("<circle") && !line.contains("<ellipse"),
            "percept {id}: a bare glyph, like the character's @"
        );
        assert_eq!(
            line.matches("<text").count(),
            1,
            "percept {id}: its glyph alone, no caption under it"
        );
        assert_eq!(
            glyph_style(line),
            glyph_style(character),
            "percept {id}: drawn in the character's style"
        );
        let tier = detail_tier(
            percept["tier"].as_str().expect("a tier"),
            percept["distinctness"].as_f64().expect("a distinctness"),
        );
        let expected_form = match tier {
            "unknown" => "silhouette",
            "category" => "generic",
            _ => "kind",
        };
        assert_eq!(
            attribute_value(line, "data-form").as_deref(),
            Some(expected_form),
            "percept {id}"
        );
        let held = percept["tier"].as_str() == Some(tier);
        assert_eq!(
            attribute_value(line, "data-key").as_deref(),
            if held {
                percept["subject"].as_str()
            } else {
                None
            },
            "percept {id}: a key only when it is made out as what is held"
        );
        forms.push(expected_form);
    }
    forms.sort_unstable();
    forms.dedup();
    assert_eq!(
        forms,
        ["generic", "kind", "silhouette"],
        "the still shows every form"
    );
}

#[test]
fn the_committed_stills_are_the_ones_the_fixture_draws() {
    let committed = repository().join("docs/design/mocks/0342");
    for (look, svg) in stills("mock_stills_committed") {
        let path = committed.join(format!("{look}.svg"));
        let text = std::fs::read_to_string(Path::new(&path))
            .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        assert_eq!(
            text, svg,
            "{look}: run `cargo xtask mock-stills` and commit it"
        );
    }
}
