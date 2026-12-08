//! The content schema: the JSON Schema of a content file, generated from the raw content
//! types, so it can't drift from what the loader accepts (Decision 0004-7).

use serde_json::Value;

use crate::raw::RawContentFile;

/// The file name of the content file schema, under `content/schema/`.
pub const CONTENT_FILE_SCHEMA: &str = "content-file.schema.json";

/// The JSON Schema every content file is checked against.
///
/// It is derived from the raw stage's types: a field added there appears here, and
/// `deny_unknown_fields` becomes `additionalProperties: false`.
pub fn content_file_schema() -> Value {
    schemars::schema_for!(RawContentFile).to_value()
}
