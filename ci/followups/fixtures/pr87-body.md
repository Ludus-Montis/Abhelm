## Summary
`abhelm-content` loads `content/` in two stages, raw → checked. Entries compose by reference and have no `parent` (Decision 0078-1). Every error is collected with its file and JSON path, and the result is the same whatever order the files come in. The sim receives only `Checked*` types.

## Spec
[Spec 0004 step 8: Staged content loading](https://github.com/Ludus-Montis/Abhelm/blob/main/specs/0004-core-tech.md#step-8-staged-content-loading)

## Architecture
- **Pattern:** *Parse, don't validate.* `raw::parse` deserialises each file strictly (`deny_unknown_fields`) into `RawContent` of `Sourced<RawCreature>`. `checked::check` turns that into `CheckedContent`: required fields present, `Seconds` → `Ticks` via `Ticks::try_from_seconds`. Each stage pushes `ContentError`s with file and `JsonPath` into one list, sorted before returning. Files are taken in path order and entries kept in `BTreeMap`s, so order never decides the result. Entries *compose by reference*: no templates, no flattened stage.
- **Why:** sim code can't receive unchecked content by construction, and authors see every error in one load. Raw fields are `Option` so each missing field is reported at its own path (`$.creatures.fox.recovery`) rather than serde's object-level "missing field".
- **Alternatives considered:** serde-only validation (references and ranges unchecked, missing-field paths point at the object); single-parent templates (built in PR #65, closed: they hide sources and can't express diamonds); mixins (need conflict rules). Reuses PR #65's raw/checked stages, error collection and format reference without `flatten.rs`, `parent`, `TemplateCycle` and the template glossary rows. `DanglingReference` stays for step 9's trait conferrals.

## Tests
`crates/abhelm-content/tests/staged_loading.rs`. Red for all: `error[E0432]: unresolved imports abhelm_content::ContentError, … abhelm_content::load` (the crate was empty on `main`). Green: `test result: ok. 6 passed`.
- Given `grey_wolf` with description and timings → `grey_wolf_loads_with_seconds_converted_to_ticks` (0.4 s → `Ticks(400)`, 0.6 s → `Ticks(600)`): green
- Given a `parent` key → `a_parent_key_is_an_unknown_field`, error at `$.creatures.dire_wolf.parent`: green
- Given an unknown field and a missing required field in two files → `errors_in_two_files_are_all_reported_with_file_and_json_path`: green
- Given reversed file order → `reversed_file_order_gives_equal_checked_content`, plus `reversed_file_order_gives_equal_errors` (duplicate id, missing field, `parent`): green
- Also `seconds_that_cannot_become_ticks_are_reported_at_their_path` (step 2's error with the entry's path): green

Local: `cargo fmt --check`, `cargo clippy -p abhelm-content --all-targets -D warnings`, `cargo xtask` glossary/docs/decisions/size-check/arch-check/banned-names all clean.

### Documentation
- README: N/A, no user-facing run or build change.
- Docs: new `docs/reference/content-format.md`, linked from `docs/index.md`. Glossary: Content file, Raw content, Sourced entry, Content error, JSON path, Dangling reference, Creature; Checked content no longer proposed. Spec 0004 `## Built` line for step 8.
- Decisions: N/A, implements 0004-7 and 0078-1 as written.

New dependencies: `serde`, `serde_json`, `serde_path_to_error` (MIT/Apache-2.0) in `abhelm-content` only.

## Rubric verdict
<!-- rubric-judge -->
```json
{"pr": 87, "verdict": "pass",
 "criteria": {
  "architecture-pattern": {"result": "pass", "note": "Parse, don't validate: strict Option raw types (raw.rs:42) become fully typed Checked* types with Ticks (checked.rs:13); fits better than the serde-only and template alternatives."},
  "general-over-special": {"result": "pass", "note": "Every field goes through the same FieldCheck::present/ticks rule (checked.rs:60-73); the root-path branch (raw.rs:89) is formatting only."},
  "order-independent": {"result": "pass", "note": "Files sorted by path (raw.rs:74), entries in BTreeMaps, errors sorted by (file, json_path) (lib.rs:34)."},
  "bounded-work": {"result": "n/a", "note": "Load-time code, no per-tick loop; only a BTreeMap get inside the loop."},
  "truth-belief": {"result": "n/a", "note": "Only abhelm-content changes; no edge to abhelm-api or a frontend."},
  "decisions-honoured": {"result": "pass", "note": "Decision 0078-1: two stages, parent is an unknown field, errors with file and JSON path, order-independent."}
 },
 "doubts": [
  "A duplicate id is kept from the file whose path sorts first; only the later file gets DuplicateId. Deterministic, but the owner may prefer both definitions reported.",
  "Two ContentFiles with the same path and different text keep input order under the stable sort; unlikely with real paths.",
  "The references-resolve check is not exercised: DanglingReference is never built until step 9 adds traits."
 ]}
```
<!-- /rubric-judge -->

**Doubts for the owner:** see the rubric's `doubts` above. The review's optional nit, a `proptest` over file permutations, is left to step 9.

Closes #41

https://claude.ai/code/session_011AyPi1zAHoBaoAz5mpXJ5s

---
_Generated by [Claude Code](https://claude.ai/code)_
