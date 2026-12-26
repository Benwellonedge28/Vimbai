# Batch 146 — Lossless monetary representation and Wire boundary contract

Fresh complete common/src/document_money.rs, pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3, blob fabb46fc940676e3b61a220314d82361ecbcc5a0. exchange_rate uses as_f64 then to_string, defaults malformed values to empty and returns None; missing/null/blank collapse. Positive rate validation exists. named_currency trims and uppercases without registry validation. Money source inherited from Batch 144. No fresh Wire source inspected.

## Normative boundary
Wire owns schema and raw token capture; Common owns exact parsing and Money identity. Accept strict decimal strings or raw decimal numeric lexemes only when schema permits; never reconstruct original precision from f64. Reject duplicate object keys before map collapse, nonfinite values, malformed tokens and unknown schema editions. Distinguish absent, explicit null, invalid and zero. Optional exchange rate may be absent only under schema policy; boolean/object/array/blank are invalid. Validate currency via qualified registry and rate direction, positivity and independent precision. No unknown rate fallback. Preserve original committed bytes and semantic edition; canonical encoding changes apply only to new qualified records. Ledger Core owns commitments, not Common.

For six-decimal amount schemas, exact representability means value times 10^6 is an integer; trailing zeros do not alter value. Reject excess precision unless explicitly authorised quantisation; preserve signed original-minus-rounded residual. Rate precision independent. Canonical new amount string proposal: ASCII decimal, no exponent, no leading plus, no unnecessary leading integer zeros, no negative zero, exactly schema scale fractional digits where fixed scale applies. Generic exact decimals use minimal fractional digits; canonical form is edition-specific. Bound input bytes, exponent expansion, digits and output allocation by caller budget, checked before materialisation. No universal fixed magnitude cap. Preserve legacy reader under explicit edition; do not silently reinterpret historical bytes.

## Canonical mapping

- FC-005 `src/numeric/decimal/canonical.rs`: qualify applicable exact representation, schema boundary or verification contract; no new admission.

- FC-032 `src/monetary/conversion/exact.rs`: qualify applicable exact representation, schema boundary or verification contract; no new admission.

- FC-033 `src/monetary/conversion/loss_detection.rs`: qualify applicable exact representation, schema boundary or verification contract; no new admission.

- FC-034 `src/monetary/conversion/quantized.rs`: qualify applicable exact representation, schema boundary or verification contract; no new admission.

- FC-092 `src/encoding/canonical/decimal.rs`: qualify applicable exact representation, schema boundary or verification contract; no new admission.

- FC-093 `src/encoding/canonical/integer.rs`: qualify applicable exact representation, schema boundary or verification contract; no new admission.

- FC-094 `src/encoding/canonical/ordering.rs`: qualify applicable exact representation, schema boundary or verification contract; no new admission.

- FC-095 `src/encoding/canonical/text.rs`: qualify applicable exact representation, schema boundary or verification contract; no new admission.

- FC-096 `src/encoding/structured/extraction.rs`: qualify applicable exact representation, schema boundary or verification contract; no new admission.

- FC-097 `src/encoding/structured/presence.rs`: qualify applicable exact representation, schema boundary or verification contract; no new admission.

- FC-098 `src/encoding/structured/validation.rs`: qualify applicable exact representation, schema boundary or verification contract; no new admission.

- FC-117 `src/encoding/canonical/mod.rs`: qualify applicable exact representation, schema boundary or verification contract; no new admission.

- FC-118 `src/encoding/mod.rs`: qualify applicable exact representation, schema boundary or verification contract; no new admission.

- FC-119 `src/encoding/structured/mod.rs`: qualify applicable exact representation, schema boundary or verification contract; no new admission.

- FC-412 `specifications/CANONICAL-ENCODING.md`: qualify applicable exact representation, schema boundary or verification contract; no new admission.

- FC-431 `tests/encoding/cases.rs`: qualify applicable exact representation, schema boundary or verification contract; no new admission.

## Executed reference evidence
Python Decimal/JSON: 1210 exact value assertions (201 signed values at scales 0,2,6 via raw numeric and string routes, four extreme lexemes); one binary float loss counterexample and one duplicate-key rejection check passed. Not Rust or Wire tests, not canonical-byte conformance.

## Required implementation regressions
Test numeric 9007199254740993 and 9007199254740993.123456, exponent 1e400 and -1e-400 under budget, -0, 1.2300000, 0.0000001, null/missing/boolean/object/blank, duplicate keys, unsupported edition, nonfinite and cancellation. Six-decimal schema rejects 0.0000001 absent explicit rounding; 1.2300000 is representable. Test rate 0.00000001 independently. Compare canonical bytes across supported targets, preserve historical commitment fixtures and verify actual consumers. No Rust compilation or tests executed. G2 remains open.
