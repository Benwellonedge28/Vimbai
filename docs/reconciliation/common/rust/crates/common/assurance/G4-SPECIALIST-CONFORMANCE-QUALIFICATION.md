# Batch 174 — G4 specialist conformance qualification

Proposed Rust acceptance matrix; no executable tests or fresh repository inspection. PC-01–09 remain controlling. Synthetic fixtures are not real reference data. Each row below binds the existing specification, vectors and tests to independent expected outcomes; all cases not run.

## currency

- FC-440: `specifications/currency/IDENTITY-AND-DENOMINATION.md`
- FC-441: `test_vectors/currency/vectors.json`
- FC-442: `tests/currency/contracts.rs`

Positive: Same currency and edition, exact amount 1.23.

Negative: Unknown currency edition: unresolved.

Metamorphic: Conversion round trip only with exact inverse and no quantisation.

Oracle: independently reviewed exact identity or explicit synthetic fixture semantics; pin editions and expected typed outcomes. Register once in FC-438; FC-419 manifest binds exact bytes. All three cases not run.

Original prerequisite rows:

| FC-440 `specifications/currency/IDENTITY-AND-DENOMINATION.md` | Common ownership register → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for Common ownership register; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |
| FC-440 `specifications/currency/IDENTITY-AND-DENOMINATION.md` | applicable FC contracts → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for applicable FC contracts; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |
| FC-441 `test_vectors/currency/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |
| FC-441 `test_vectors/currency/vectors.json` | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |
| FC-442 `tests/currency/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |
| FC-442 `tests/currency/contracts.rs` | tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

## financial_instruments

- FC-443: `specifications/financial_instruments/PAYOFF-SEMANTICS.md`
- FC-444: `test_vectors/financial_instruments/vectors.json`
- FC-445: `tests/financial_instruments/contracts.rs`

Positive: Long call strike 10 spot 12 quantity 1: payoff 2.

Negative: Unsupported payoff: typed failure.

Metamorphic: Short payoff negates long under identical terms.

Oracle: independently reviewed exact identity or explicit synthetic fixture semantics; pin editions and expected typed outcomes. Register once in FC-438; FC-419 manifest binds exact bytes. All three cases not run.

Original prerequisite rows:

| FC-443 `specifications/financial_instruments/PAYOFF-SEMANTICS.md` | Common ownership register → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for Common ownership register; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |
| FC-443 `specifications/financial_instruments/PAYOFF-SEMANTICS.md` | applicable FC contracts → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for applicable FC contracts; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |
| FC-444 `test_vectors/financial_instruments/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |
| FC-444 `test_vectors/financial_instruments/vectors.json` | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |
| FC-445 `tests/financial_instruments/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |
| FC-445 `tests/financial_instruments/contracts.rs` | tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

## units

- FC-446: `specifications/units/DIMENSIONAL-ALGEBRA.md`
- FC-447: `test_vectors/units/vectors.json`
- FC-448: `tests/units/contracts.rs`

Positive: 2 metres = 200 centimetres.

Negative: Metres to seconds: incompatible dimension.

Metamorphic: Exact inverse conversion restores value.

Oracle: independently reviewed exact identity or explicit synthetic fixture semantics; pin editions and expected typed outcomes. Register once in FC-438; FC-419 manifest binds exact bytes. All three cases not run.

Original prerequisite rows:

| FC-446 `specifications/units/DIMENSIONAL-ALGEBRA.md` | Common ownership register → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for Common ownership register; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |
| FC-446 `specifications/units/DIMENSIONAL-ALGEBRA.md` | applicable FC contracts → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for applicable FC contracts; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |
| FC-447 `test_vectors/units/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |
| FC-447 `test_vectors/units/vectors.json` | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |
| FC-448 `tests/units/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |
| FC-448 `tests/units/contracts.rs` | tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

## commodities

- FC-449: `specifications/commodities/REFERENCE-SEMANTICS.md`
- FC-450: `test_vectors/commodities/vectors.json`
- FC-451: `tests/commodities/contracts.rs`

Positive: 100 kg wet mass at 20% wet-basis moisture: 80 kg dry mass.

Negative: Missing moisture basis: unresolved.

Metamorphic: Dry mass plus water mass equals wet mass.

Oracle: independently reviewed exact identity or explicit synthetic fixture semantics; pin editions and expected typed outcomes. Register once in FC-438; FC-419 manifest binds exact bytes. All three cases not run.

Original prerequisite rows:

| FC-449 `specifications/commodities/REFERENCE-SEMANTICS.md` | Common ownership register → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for Common ownership register; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |
| FC-449 `specifications/commodities/REFERENCE-SEMANTICS.md` | applicable FC contracts → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for applicable FC contracts; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |
| FC-450 `test_vectors/commodities/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |
| FC-450 `test_vectors/commodities/vectors.json` | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |
| FC-451 `tests/commodities/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |
| FC-451 `tests/commodities/contracts.rs` | tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

## jurisdiction

- FC-452: `specifications/jurisdiction/AUTHORITY-AND-VALIDITY.md`
- FC-453: `test_vectors/jurisdiction/vectors.json`
- FC-454: `tests/jurisdiction/contracts.rs`

Positive: Synthetic authority valid [2020,2022), query 2021: applicable.

Negative: Conflicting authorities: ambiguous.

Metamorphic: Input permutation preserves candidate set.

Oracle: independently reviewed exact identity or explicit synthetic fixture semantics; pin editions and expected typed outcomes. Register once in FC-438; FC-419 manifest binds exact bytes. All three cases not run.

Original prerequisite rows:

| FC-452 `specifications/jurisdiction/AUTHORITY-AND-VALIDITY.md` | Common ownership register → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for Common ownership register; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |
| FC-452 `specifications/jurisdiction/AUTHORITY-AND-VALIDITY.md` | applicable FC contracts → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for applicable FC contracts; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |
| FC-453 `test_vectors/jurisdiction/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |
| FC-453 `test_vectors/jurisdiction/vectors.json` | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |
| FC-454 `tests/jurisdiction/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |
| FC-454 `tests/jurisdiction/contracts.rs` | tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

## calendar

- FC-455: `specifications/calendar/TEMPORAL-CONVENTIONS.md`
- FC-456: `test_vectors/calendar/vectors.json`
- FC-457: `tests/calendar/contracts.rs`

Positive: Gregorian 2000-02-29 valid.

Negative: Gregorian 1900-02-29 invalid.

Metamorphic: ACT/365F one day equals 1/365.

Oracle: independently reviewed exact identity or explicit synthetic fixture semantics; pin editions and expected typed outcomes. Register once in FC-438; FC-419 manifest binds exact bytes. All three cases not run.

Original prerequisite rows:

| FC-455 `specifications/calendar/TEMPORAL-CONVENTIONS.md` | Common ownership register → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for Common ownership register; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |
| FC-455 `specifications/calendar/TEMPORAL-CONVENTIONS.md` | applicable FC contracts → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for applicable FC contracts; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |
| FC-456 `test_vectors/calendar/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |
| FC-456 `test_vectors/calendar/vectors.json` | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |
| FC-457 `tests/calendar/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |
| FC-457 `tests/calendar/contracts.rs` | tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

## classification

- FC-458: `specifications/classification/SCHEME-SEMANTICS.md`
- FC-459: `test_vectors/classification/vectors.json`
- FC-460: `tests/classification/contracts.rs`

Positive: Synthetic A→B→C hierarchy: A ancestor of C.

Negative: Cycle A→B→A: invalid.

Metamorphic: Input permutation preserves ancestor relation.

Oracle: independently reviewed exact identity or explicit synthetic fixture semantics; pin editions and expected typed outcomes. Register once in FC-438; FC-419 manifest binds exact bytes. All three cases not run.

Original prerequisite rows:

| FC-458 `specifications/classification/SCHEME-SEMANTICS.md` | Common ownership register → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for Common ownership register; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |
| FC-458 `specifications/classification/SCHEME-SEMANTICS.md` | applicable FC contracts → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for applicable FC contracts; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |
| FC-459 `test_vectors/classification/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |
| FC-459 `test_vectors/classification/vectors.json` | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |
| FC-460 `tests/classification/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |
| FC-460 `tests/classification/contracts.rs` | tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

## standards

- FC-461: `specifications/standards/EDITION-AND-ADOPTION.md`
- FC-462: `test_vectors/standards/vectors.json`
- FC-463: `tests/standards/contracts.rs`

Positive: Synthetic edition E1 effective [2020,2022), query 2021: E1.

Negative: Unknown edition: unresolved.

Metamorphic: Later edition does not change pinned historical result.

Oracle: independently reviewed exact identity or explicit synthetic fixture semantics; pin editions and expected typed outcomes. Register once in FC-438; FC-419 manifest binds exact bytes. All three cases not run.

Original prerequisite rows:

| FC-461 `specifications/standards/EDITION-AND-ADOPTION.md` | Common ownership register → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for Common ownership register; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |
| FC-461 `specifications/standards/EDITION-AND-ADOPTION.md` | applicable FC contracts → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for applicable FC contracts; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |
| FC-462 `test_vectors/standards/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |
| FC-462 `test_vectors/standards/vectors.json` | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |
| FC-463 `tests/standards/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |
| FC-463 `tests/standards/contracts.rs` | tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

## market_data

- FC-464: `specifications/market_data/OBSERVATION-PROVENANCE.md`
- FC-465: `test_vectors/market_data/vectors.json`
- FC-466: `tests/market_data/contracts.rs`

Positive: Synthetic observation effective 1 recorded 2, cutoff 3: eligible.

Negative: Recorded 4 cutoff 3: exclude.

Metamorphic: Permutation preserves ambiguity of conflicting equal-ranked observations.

Oracle: independently reviewed exact identity or explicit synthetic fixture semantics; pin editions and expected typed outcomes. Register once in FC-438; FC-419 manifest binds exact bytes. All three cases not run.

Original prerequisite rows:

| FC-464 `specifications/market_data/OBSERVATION-PROVENANCE.md` | Common ownership register → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for Common ownership register; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |
| FC-464 `specifications/market_data/OBSERVATION-PROVENANCE.md` | applicable FC contracts → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for applicable FC contracts; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |
| FC-465 `test_vectors/market_data/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |
| FC-465 `test_vectors/market_data/vectors.json` | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |
| FC-466 `tests/market_data/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |
| FC-466 `tests/market_data/contracts.rs` | tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

## valuation

- FC-467: `specifications/valuation/MEASUREMENT-MODELS.md`
- FC-468: `test_vectors/valuation/vectors.json`
- FC-469: `tests/valuation/contracts.rs`

Positive: 2 units at 3 USD/unit: 6 USD.

Negative: Missing qualified price: failure.

Metamorphic: Exact quantity scaling scales linear measurement.

Oracle: independently reviewed exact identity or explicit synthetic fixture semantics; pin editions and expected typed outcomes. Register once in FC-438; FC-419 manifest binds exact bytes. All three cases not run.

Original prerequisite rows:

| FC-467 `specifications/valuation/MEASUREMENT-MODELS.md` | Common ownership register → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for Common ownership register; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |
| FC-467 `specifications/valuation/MEASUREMENT-MODELS.md` | applicable FC contracts → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for applicable FC contracts; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |
| FC-468 `test_vectors/valuation/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |
| FC-468 `test_vectors/valuation/vectors.json` | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |
| FC-469 `tests/valuation/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |
| FC-469 `tests/valuation/contracts.rs` | tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

## financial_math

- FC-470: `specifications/financial_math/FINANCIAL-MODELS.md`
- FC-471: `test_vectors/financial_math/vectors.json`
- FC-472: `tests/financial_math/contracts.rs`

Positive: 100 at 10% for 2 periods: 121.

Negative: Zero denominator: typed failure.

Metamorphic: Zero discount rate preserves cash flows.

Oracle: independently reviewed exact identity or explicit synthetic fixture semantics; pin editions and expected typed outcomes. Register once in FC-438; FC-419 manifest binds exact bytes. All three cases not run.

Original prerequisite rows:

| FC-470 `specifications/financial_math/FINANCIAL-MODELS.md` | Common ownership register → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for Common ownership register; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |
| FC-470 `specifications/financial_math/FINANCIAL-MODELS.md` | applicable FC contracts → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for applicable FC contracts; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |
| FC-471 `test_vectors/financial_math/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |
| FC-471 `test_vectors/financial_math/vectors.json` | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |
| FC-472 `tests/financial_math/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |
| FC-472 `tests/financial_math/contracts.rs` | tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

## actuarial

- FC-473: `specifications/actuarial/LIFE-CONTINGENT-MODELS.md`
- FC-474: `test_vectors/actuarial/vectors.json`
- FC-475: `tests/actuarial/contracts.rs`

Positive: Conditional survival 9/10 then 4/5: 18/25.

Negative: Probability 11/10: invalid.

Metamorphic: Survival nonincreasing under valid probabilities.

Oracle: independently reviewed exact identity or explicit synthetic fixture semantics; pin editions and expected typed outcomes. Register once in FC-438; FC-419 manifest binds exact bytes. All three cases not run.

Original prerequisite rows:

| FC-473 `specifications/actuarial/LIFE-CONTINGENT-MODELS.md` | Common ownership register → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for Common ownership register; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |
| FC-473 `specifications/actuarial/LIFE-CONTINGENT-MODELS.md` | applicable FC contracts → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for applicable FC contracts; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |
| FC-474 `test_vectors/actuarial/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |
| FC-474 `test_vectors/actuarial/vectors.json` | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |
| FC-475 `tests/actuarial/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |
| FC-475 `tests/actuarial/contracts.rs` | tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

## economic_events

- FC-476: `specifications/economic_events/OCCURRENCE-SEMANTICS.md`
- FC-477: `test_vectors/economic_events/vectors.json`
- FC-478: `tests/economic_events/contracts.rs`

Positive: Synthetic occurrence with stable ID and edition: preserve identity.

Negative: Missing required occurrence evidence: unresolved.

Metamorphic: Correction retains original occurrence reference.

Oracle: independently reviewed exact identity or explicit synthetic fixture semantics; pin editions and expected typed outcomes. Register once in FC-438; FC-419 manifest binds exact bytes. All three cases not run.

Original prerequisite rows:

| FC-476 `specifications/economic_events/OCCURRENCE-SEMANTICS.md` | Common ownership register → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for Common ownership register; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |
| FC-476 `specifications/economic_events/OCCURRENCE-SEMANTICS.md` | applicable FC contracts → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for applicable FC contracts; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |
| FC-477 `test_vectors/economic_events/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |
| FC-477 `test_vectors/economic_events/vectors.json` | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |
| FC-478 `tests/economic_events/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |
| FC-478 `tests/economic_events/contracts.rs` | tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

## contracts

- FC-479: `specifications/contracts/TERM-SEMANTICS.md`
- FC-480: `test_vectors/contracts/vectors.json`
- FC-481: `tests/contracts/contracts.rs`

Positive: Synthetic interval [1,3), query 2: valid.

Negative: End before start: invalid.

Metamorphic: Adjacent half-open intervals do not overlap.

Oracle: independently reviewed exact identity or explicit synthetic fixture semantics; pin editions and expected typed outcomes. Register once in FC-438; FC-419 manifest binds exact bytes. All three cases not run.

Original prerequisite rows:

| FC-479 `specifications/contracts/TERM-SEMANTICS.md` | Common ownership register → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for Common ownership register; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |
| FC-479 `specifications/contracts/TERM-SEMANTICS.md` | applicable FC contracts → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for applicable FC contracts; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |
| FC-480 `test_vectors/contracts/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |
| FC-480 `test_vectors/contracts/vectors.json` | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |
| FC-481 `tests/contracts/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |
| FC-481 `tests/contracts/contracts.rs` | tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

## statistics

- FC-482: `specifications/statistics/STATISTICAL-MODELS.md`
- FC-483: `test_vectors/statistics/vectors.json`
- FC-484: `tests/statistics/contracts.rs`

Positive: Population variance of [1,3]: 1.

Negative: Empty sample: typed failure.

Metamorphic: Translation preserves exact variance.

Oracle: independently reviewed exact identity or explicit synthetic fixture semantics; pin editions and expected typed outcomes. Register once in FC-438; FC-419 manifest binds exact bytes. All three cases not run.

Original prerequisite rows:

| FC-482 `specifications/statistics/STATISTICAL-MODELS.md` | Common ownership register → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for Common ownership register; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |
| FC-482 `specifications/statistics/STATISTICAL-MODELS.md` | applicable FC contracts → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for applicable FC contracts; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |
| FC-483 `test_vectors/statistics/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |
| FC-483 `test_vectors/statistics/vectors.json` | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |
| FC-484 `tests/statistics/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |
| FC-484 `tests/statistics/contracts.rs` | tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

## internationalisation

- FC-485: `specifications/internationalisation/PRESENTATION.md`
- FC-486: `test_vectors/internationalisation/vectors.json`
- FC-487: `tests/internationalisation/contracts.rs`

Positive: Qualified en-US display of 1234.50: 1,234.50.

Negative: Ambiguous unqualified separator: reject.

Metamorphic: Qualified exact parse/display round trip.

Oracle: independently reviewed exact identity or explicit synthetic fixture semantics; pin editions and expected typed outcomes. Register once in FC-438; FC-419 manifest binds exact bytes. All three cases not run.

Original prerequisite rows:

| FC-485 `specifications/internationalisation/PRESENTATION.md` | Common ownership register → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for Common ownership register; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |
| FC-485 `specifications/internationalisation/PRESENTATION.md` | applicable FC contracts → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for applicable FC contracts; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |
| FC-486 `test_vectors/internationalisation/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |
| FC-486 `test_vectors/internationalisation/vectors.json` | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |
| FC-487 `tests/internationalisation/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |
| FC-487 `tests/internationalisation/contracts.rs` | tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

## Release protocol

Record commit, toolchain, lock digest, target, features, fixture digest, oracle review and per-case outcomes. Execute offline on supported native/mobile targets and approved WASM only. Missing, skipped or unsupported required cases block G4. Approximate models require certified error bounds; no self-generated oracle. Benchmarks do not replace correctness. No new paths admitted or prerequisite closed.
