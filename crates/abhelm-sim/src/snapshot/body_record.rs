//! A creature's [`Body`] as a snapshot writes it: plain keys and tags (Decision 0004-8).

use std::collections::BTreeMap;

use abhelm_quantities::Length;
use abhelm_traits::Sense;
use serde::{Deserialize, Serialize};

use crate::body::{Body, Part, PartId, PartKindId};

/// A [`Body`]: its parts by id, and its size in metres.
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct BodyRecord {
    pub parts: BTreeMap<String, PartRecord>,
    pub size: Option<f64>,
}

/// A [`Part`].
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct PartRecord {
    pub kind: String,
    pub inside: Option<String>,
    pub revealed_by: Vec<SenseRecord>,
}

/// A [`Sense`]. A new sense is a new tag here: a format change, so bump `SAVE_VERSION`.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum SenseRecord {
    Sight,
}

/// `body` as a snapshot writes it.
pub(crate) fn body_record(body: &Body) -> BodyRecord {
    let parts = body
        .parts
        .iter()
        .map(|(id, part)| {
            let record = PartRecord {
                kind: part.kind.0.clone(),
                inside: part.inside.as_ref().map(|inside| inside.0.clone()),
                revealed_by: part
                    .revealed_by
                    .iter()
                    .map(|sense| match sense {
                        Sense::Sight => SenseRecord::Sight,
                    })
                    .collect(),
            };
            (id.0.clone(), record)
        })
        .collect();
    BodyRecord {
        parts,
        size: body.size.map(|size| size.0),
    }
}

/// The body a snapshot wrote as `record`.
pub(crate) fn body(record: BodyRecord) -> Body {
    let parts = record
        .parts
        .into_iter()
        .map(|(id, part)| {
            let part = Part {
                kind: PartKindId(part.kind),
                inside: part.inside.map(PartId),
                revealed_by: part
                    .revealed_by
                    .into_iter()
                    .map(|sense| match sense {
                        SenseRecord::Sight => Sense::Sight,
                    })
                    .collect(),
            };
            (PartId(id), part)
        })
        .collect();
    Body {
        parts,
        size: record.size.map(Length),
    }
}
