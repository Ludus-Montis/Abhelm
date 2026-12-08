# Decision 0105-4: The schema drops `null` per field, and durations are read without `serde(default)`

- **Status:** accepted
- **Date:** 2026-12-08
- **Issue:** #105
- **Authorised by:** owner (@SSidey), on PR #101 (option 1)
- **Supersedes:** Decision 0105-1 (only its first generator-setting bullet in §2)

## Decision
1. Each `Option` field of a raw content type drops `null` from its schema through
   `#[schemars(with = "<type>")]`, beside `#[schemars(required)]` on each field the checked
   stage requires. There is no generator setting for it.
2. No raw field takes `#[serde(default)]`, because schemars treats such a field as optional
   whatever `#[schemars(required)]` says. A duration is read as `RawSeconds` (`Seconds` read
   from a JSON number), so serde reads a missing duration as `None`, like any other
   `Option`, without `deserialize_with`.

The rest of Decision 0105-1 stands: the valid shape, `#[schemars(required)]`, `extend` for
value constraints, the one transform that removes non-standard formats, and the agreement
test with its field sweep.

## Rationale
Decision 0105-1 named `option_add_null_type = false`. schemars 1.x, which we use, has no such
setting (`Option<T>` always adds `null`), and schemars 0.8, which has it, lacks `extend`.
Per-field annotation keeps the raw types as the one source. The field sweep fails on a
required field that is missing `required` or `with`, so a missing annotation can't go
unnoticed.

## Alternatives

| Option | Reason rejected |
|---|---|
| A transform that strips `null` from every `type` | Post-processing by rule, the hidden second source 0105-1 rejected |
| Pin schemars 0.8 | Has the setting but not `extend`; `exclusiveMinimum` would need another way |
| A container-level `extend("required" = [...])` | Repeats field names as strings beside the fields |
| Raw durations as `Option<f64>` | A bare float, against Decision 0009-2 |

## Consequences
- A new required raw field needs `required` and `with`, or the field sweep fails.
- A new raw field type that needs custom reading gets its own `Deserialize` type, as
  `RawSeconds` does, rather than `deserialize_with` plus `serde(default)`.
- 0105-1 keeps everything except the `option_add_null_type` bullet.
