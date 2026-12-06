//! `cargo xtask api-units [root]`: fails on a public field whose type is or contains a bare
//! `f32` or `f64` in `abhelm-api` (Decision 0009-2: units are types, so the port carries
//! `Metres`, not a float). It parses the crate's sources with `syn`.
//!
//! A field counts as public when it is `pub`, or when it belongs to a variant of an enum
//! (variant fields share the enum's visibility).

use std::path::{Path, PathBuf};

use proc_macro2::TokenTree;
use quote::ToTokens;
use syn::{Fields, Item, Visibility};

use crate::banned_names::collect_rust_files;

/// The crate whose public fields are checked.
const API_CRATE: &str = "crates/abhelm-api";
const BARE_FLOATS: [&str; 2] = ["f32", "f64"];

/// A public field with a bare float in its type.
pub struct BareFloat {
    pub path: PathBuf,
    /// `Type.field`, `Enum::Variant.field`, or with a tuple field's index.
    pub field: String,
}

/// Every bare float public field in the api crate under `root`, in path order.
pub fn check(root: &Path) -> Result<Vec<BareFloat>, String> {
    let mut files = Vec::new();
    collect_rust_files(&root.join(API_CRATE), &mut files).map_err(|error| error.to_string())?;
    files.sort();
    let mut bare_floats = Vec::new();
    for path in files {
        let source = std::fs::read_to_string(&path).map_err(|error| error.to_string())?;
        let file =
            syn::parse_file(&source).map_err(|error| format!("{}: {error}", path.display()))?;
        let mut fields = Vec::new();
        collect_fields(&file.items, &mut fields);
        bare_floats.extend(fields.into_iter().map(|field| BareFloat {
            path: path.clone(),
            field,
        }));
    }
    Ok(bare_floats)
}

/// Appends the names of the bare float public fields among `items` (and inline modules).
fn collect_fields(items: &[Item], found: &mut Vec<String>) {
    for item in items {
        match item {
            Item::Struct(item) => {
                found.extend(bare_fields(&item.ident.to_string(), &item.fields, false));
            }
            Item::Enum(item) => {
                for variant in &item.variants {
                    let owner = format!("{}::{}", item.ident, variant.ident);
                    found.extend(bare_fields(&owner, &variant.fields, true));
                }
            }
            Item::Mod(item) => {
                if let Some((_, items)) = &item.content {
                    collect_fields(items, found);
                }
            }
            _ => {}
        }
    }
}

fn bare_fields(owner: &str, fields: &Fields, always_public: bool) -> Vec<String> {
    fields
        .iter()
        .enumerate()
        .filter(|(_, field)| always_public || matches!(field.vis, Visibility::Public(_)))
        .filter(|(_, field)| mentions_bare_float(field.ty.to_token_stream()))
        .map(|(index, field)| {
            let name = field
                .ident
                .as_ref()
                .map_or_else(|| index.to_string(), ToString::to_string);
            format!("{owner}.{name}")
        })
        .collect()
}

/// Whether `f32` or `f64` appears anywhere in the type's tokens (`Option<f32>`, `[f64; 3]`).
fn mentions_bare_float(tokens: proc_macro2::TokenStream) -> bool {
    tokens.into_iter().any(|token| match token {
        TokenTree::Ident(ident) => BARE_FLOATS.iter().any(|float| ident == float),
        TokenTree::Group(group) => mentions_bare_float(group.stream()),
        TokenTree::Punct(_) | TokenTree::Literal(_) => false,
    })
}
