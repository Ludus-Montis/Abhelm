//! The content schema: the JSON Schema of a valid content file, generated from the
//! annotated raw content types so it can't drift from what the loader accepts (Decisions
//! 0004-7, 0105-1).

use schemars::Schema;
use schemars::generate::SchemaSettings;
use schemars::transform::RecursiveTransform;
use serde_json::Value;

use crate::raw::RawContentFile;

/// The file name of the content file schema, under `schema/` (Decision 0105-3).
pub const CONTENT_FILE_SCHEMA: &str = "content-file.schema.json";

/// The `format` values JSON Schema defines; the generator's own (`double`, `int32`) are
/// removed, since editors would warn on them.
const STANDARD_FORMATS: [&str; 19] = [
    "date-time",
    "date",
    "time",
    "duration",
    "email",
    "idn-email",
    "hostname",
    "idn-hostname",
    "ipv4",
    "ipv6",
    "uri",
    "uri-reference",
    "iri",
    "iri-reference",
    "uuid",
    "uri-template",
    "json-pointer",
    "relative-json-pointer",
    "regex",
];

/// The JSON Schema every content file is checked against.
///
/// It is derived from the raw stage's types: a field added there appears here, and
/// `deny_unknown_fields` becomes `additionalProperties: false`.
pub fn content_file_schema() -> Value {
    SchemaSettings::draft2020_12()
        .with_transform(RecursiveTransform(remove_non_standard_format))
        .into_generator()
        .into_root_schema_for::<RawContentFile>()
        .to_value()
}

fn remove_non_standard_format(schema: &mut Schema) {
    let standard = schema
        .get("format")
        .and_then(Value::as_str)
        .is_none_or(|format| STANDARD_FORMATS.contains(&format));
    if !standard {
        schema.remove("format");
    }
}
