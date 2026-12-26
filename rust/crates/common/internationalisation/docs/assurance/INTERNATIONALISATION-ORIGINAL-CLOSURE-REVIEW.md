# Batch 84 — Internationalisation original closure review

Status: proposed reconciliation; not D4. Source: repository Benwellonedge28/Vimbai, pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3, rust/crates/common/internationalisation/INTERNATIONALISATION-DESIGN.md, blob 027a0a043adc0c03874e80f8c0e63d54b5bc2bbc. Opening 16,000 characters reviewed, not full clause comparison. Source findings below are reported by the original design, not freshly verified consumer code.

## Evidence and ownership
Original sections 1–11 distinguish presentation from semantic authority; R1 prohibits internal workspace dependencies for Common family. Retain root-internal module proposal pending package approval. Original examples: favorable_adverse combines English labels with sign policy; numbers::money rounds f64 to two places; currencies::decimal_places defaults unknown codes to two. Preserve legacy interfaces until migration; semantic variance owner decides classification, Internationalisation renders stable message keys. Money owns exact values; Currency owns denomination and quantum; Calendar owns temporal validation; Units owns dimensions. Wire owns canonical serialization; Identity owns identifier equivalence; Security owns access decisions. Unicode diagnostics are not authentication. Platform owns dataset distribution and UI owns accessibility and rendering. No external translation service required.

## Existing trace dispositions
OVL-057: explicit locale and immutable edition for presentation and parsing; canonical financial bytes independent of locale. OVL-107: linguistic dataset semantic validation belongs here, acquisition and activation orchestration belong to platform. XO-59: no change to Ledger Core or journal interchange. All statuses retained; no new edges or FC identifiers.

## Proposed contracts
Locale resolution returns requested and resolved tags, explicit fallback chain and edition. Unknown locale must not silently use host defaults. Decimal parsing returns exact lexical value plus locale and parser revision, or typed ambiguous/invalid/resource error; grouping and digit policy explicit. Display rounding is non-mutating and labelled when precision is reduced. Currency symbols never establish identity. Date parsing returns candidates for Calendar validation; no implicit zone. Unicode normalization applies only to declared text fields; canonical IDs and signed bytes are untouched. Message formatting uses typed arguments, versioned plural rules and escaped untrusted text; missing translation explicit. Collation is versioned and never controls financial ordering. Offline missing edition returns unavailable; atomic immutable snapshot publication by platform, no network in pure functions. Resource budgets bound input, fallback depth and output expansion; no silent truncation. Preserve historical presentation evidence separately from canonical records.

## Acceptance vectors (not executed)
- en-US 1,234.50 and de-DE 1.234,50 parse to exact 1234.50 under explicit policies; absent locale rejects ambiguous input.
- Currency symbol $ alone cannot resolve denomination.
- Display 1.234567 as 1.23 without changing stored amount or digest.
- Unknown currency must not acquire default two-place precision.
- Ambiguous 03/04/2026 requires explicit date convention and Calendar validation.
- Bidirectional controls in display text cannot mutate identifier bytes.
- Missing translation returns declared fallback and provenance.
- Locale dataset update leaves committed bytes unchanged; old edition remains resolvable or explicitly unavailable.
- Malformed grouping and mixed digits rejected according to declared policy.
- Resource exhaustion returns typed failure, never partial canonical data.

## Remaining gates
Full original clause comparison, fresh consumer and dependency-rule inspection, individual FC bindings, package approval, migration and executable independent verification. No source edits or tests. No D4 promotion.
