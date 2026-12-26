# Lossless Wire representation qualification

## Batch 123 — Lossless Wire representation qualification

Fresh complete source: `rust/crates/common/src/document_money.rs`, commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`, blob `fabb46fc940676e3b61a220314d82361ecbcc5a0`. Numeric exchange rates pass through as_f64 and to_string; unsupported types and empty strings become absent. Null and missing are also absent. Positive-rate validation exists and must be preserved. Currency normalization is trim/uppercase, not identity validation. This is a Common boundary helper, not a fresh inspection of Wire itself. Batch 122 money.rs evidence remains applicable.

### Normative proposal

Wire owns schema-specific decoding and canonical external bytes; Common owns reusable decimal/integer/text primitives and Money semantics. Preserve exact numeric lexemes before generic JSON conversion, or require decimal strings on new authoritative schemas. Reject malformed types, duplicate object keys, nonfinite tokens and unsupported schema editions. Distinguish missing, null, invalid and explicit zero; optional null policy must be schema-defined. Preserve six-place boundary where explicitly required, never silently truncate higher precision: reject or explicitly quantise under approved policy with residual evidence. Rate precision is independently specified. Preserve original committed bytes and schema edition; canonicalization of new records must not rewrite historical commitments. Canonical decimal rules must define sign, zero, exponent, trailing zeros and scale semantics; numeric equality does not imply byte equality. Require explicit field ordering, UTF-8 and normalization policy, framing and version binding. Never normalize identifiers merely because presentation text can be normalized. Unknown fields must follow edition-specific reject/preserve rules. Bound input bytes, nesting, exponent and coefficient work through caller budgets before expansion; return typed failure without partial authoritative result. Offline replay uses original schema and reference editions. No reverse dependency from Common to Wire or Ledger Core. No new graph edges or status promotion.

### Acceptance gates

Exact large integer and fractional input; tiny and huge exponents under qualified budgets; negative zero policy; malformed and absent fields distinct; duplicate keys rejected before map collapse; unknown edition rejected; stable canonical bytes across targets; historical commitment unchanged; interrupted decoding no partial posting; resource exhaustion typed; compatibility adapters preserve original evidence. Actual Rust parser features, Wire call sites, canonical byte vectors and offline migration remain unverified.

| Contract | Registered path | Required qualification |
|---|---|---|
| FC-005 | `src/numeric/decimal/canonical.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-032 | `src/monetary/conversion/exact.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-033 | `src/monetary/conversion/loss_detection.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-034 | `src/monetary/conversion/quantized.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-092 | `src/encoding/canonical/decimal.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-093 | `src/encoding/canonical/integer.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-094 | `src/encoding/canonical/ordering.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-095 | `src/encoding/canonical/text.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-096 | `src/encoding/structured/extraction.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-097 | `src/encoding/structured/presence.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-098 | `src/encoding/structured/validation.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-117 | `src/encoding/canonical/mod.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-118 | `src/encoding/mod.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-119 | `src/encoding/structured/mod.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-412 | `specifications/CANONICAL-ENCODING.md` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-431 | `tests/encoding/cases.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |

Executed 1210 Python Decimal/JSON assertions: 201 signed values × three scales × two decoding routes, plus four large/exponent lexemes. All passed. This is a restricted reference model, not Rust or canonical byte conformance.


## Batch 146 — Monetary Wire boundary

See `assurance/MONETARY-WIRE-BOUNDARY-CONTRACT.md` for fresh document_money.rs evidence, exact decoding, schema-specific quantisation, canonical encoding proposal and 1210 Python reference assertions plus two negative checks. Wire implementation and historical compatibility remain unverified; G2 open.


## Batch 172 — G2 qualification

See `assurance/G2-EXACT-MONEY-WIRE-QUALIFICATION.md`. Fresh pinned money.rs source; ten corrective groups and explicit Rust acceptance requirements. G2 remains open; no Rust execution or source modification.
