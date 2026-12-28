# Batch 218 — Collective specialist implementation entry qualification

Design-only consolidation of existing G4 evidence. Common frozen; Accounting independent; Ledger Core unchanged. No fresh repository retrieval. Prerequisite descriptions are proposed handoff checks, not admitted graph edges.

## currency

Prerequisite qualification: Money, identifiers, precision. Verify exact provider binding against existing G3 and sequencing registers before implementation. Do not introduce local substitute types.

Working design SHA-256: `d5890fc7f3bd3e4f0fccc56c32777760727215493ab251ce9df54b2209729a7e`.

- FC-440: `specifications/currency/IDENTITY-AND-DENOMINATION.md`
- FC-441: `test_vectors/currency/vectors.json`
- FC-442: `tests/currency/contracts.rs`

Positive: Same currency and edition, exact amount 1.23.

Negative: Unknown currency edition: unresolved.

Metamorphic: Conversion round trip only with exact inverse and no quantisation.

Oracle: independently reviewed exact identity or explicit synthetic fixture semantics; pin editions and expected typed outcomes. Register once in FC-438; FC-419 manifest binds exact bytes. All three cases not run.

Entry decision: open. Require provider evidence, approved normative edition, independently reviewed expected results, Rust test discovery and execution, resource failure checks and reviewer approval. Reject duplicate foundational implementations.

## financial_instruments

Prerequisite qualification: Money, contracts, financial mathematics. Verify exact provider binding against existing G3 and sequencing registers before implementation. Do not introduce local substitute types.

Working design SHA-256: `b2cfaef47f327e929dd427cf7b5a562d4277b80a446f94c350116c87740f1f97`.

- FC-443: `specifications/financial_instruments/PAYOFF-SEMANTICS.md`
- FC-444: `test_vectors/financial_instruments/vectors.json`
- FC-445: `tests/financial_instruments/contracts.rs`

Positive: Long call strike 10 spot 12 quantity 1: payoff 2.

Negative: Unsupported payoff: typed failure.

Metamorphic: Short payoff negates long under identical terms.

Oracle: independently reviewed exact identity or explicit synthetic fixture semantics; pin editions and expected typed outcomes. Register once in FC-438; FC-419 manifest binds exact bytes. All three cases not run.

Entry decision: open. Require provider evidence, approved normative edition, independently reviewed expected results, Rust test discovery and execution, resource failure checks and reviewer approval. Reject duplicate foundational implementations.

## units

Prerequisite qualification: exact arithmetic, dimensional validation. Verify exact provider binding against existing G3 and sequencing registers before implementation. Do not introduce local substitute types.

Working design SHA-256: `8f97112ba70d3b30e28dedca3b6dcf56cc3fd9de5b47adc1d32b15126981ca3f`.

- FC-446: `specifications/units/DIMENSIONAL-ALGEBRA.md`
- FC-447: `test_vectors/units/vectors.json`
- FC-448: `tests/units/contracts.rs`

Positive: 2 metres = 200 centimetres.

Negative: Metres to seconds: incompatible dimension.

Metamorphic: Exact inverse conversion restores value.

Oracle: independently reviewed exact identity or explicit synthetic fixture semantics; pin editions and expected typed outcomes. Register once in FC-438; FC-419 manifest binds exact bytes. All three cases not run.

Entry decision: open. Require provider evidence, approved normative edition, independently reviewed expected results, Rust test discovery and execution, resource failure checks and reviewer approval. Reject duplicate foundational implementations.

## commodities

Prerequisite qualification: units, classification, identifiers. Verify exact provider binding against existing G3 and sequencing registers before implementation. Do not introduce local substitute types.

Working design SHA-256: `da7e11716a3b09956470f27c4f2dfd20f86436cb1cae9d3a65da0ce51b848c7a`.

- FC-449: `specifications/commodities/REFERENCE-SEMANTICS.md`
- FC-450: `test_vectors/commodities/vectors.json`
- FC-451: `tests/commodities/contracts.rs`

Positive: 100 kg wet mass at 20% wet-basis moisture: 80 kg dry mass.

Negative: Missing moisture basis: unresolved.

Metamorphic: Dry mass plus water mass equals wet mass.

Oracle: independently reviewed exact identity or explicit synthetic fixture semantics; pin editions and expected typed outcomes. Register once in FC-438; FC-419 manifest binds exact bytes. All three cases not run.

Entry decision: open. Require provider evidence, approved normative edition, independently reviewed expected results, Rust test discovery and execution, resource failure checks and reviewer approval. Reject duplicate foundational implementations.

## jurisdiction

Prerequisite qualification: identifiers, temporal applicability. Verify exact provider binding against existing G3 and sequencing registers before implementation. Do not introduce local substitute types.

Working design SHA-256: `f435093012e3d8f44dadfb9a254209545bb366376cfce6b1e774c0951ab29db8`.

- FC-452: `specifications/jurisdiction/AUTHORITY-AND-VALIDITY.md`
- FC-453: `test_vectors/jurisdiction/vectors.json`
- FC-454: `tests/jurisdiction/contracts.rs`

Positive: Synthetic authority valid [2020,2022), query 2021: applicable.

Negative: Conflicting authorities: ambiguous.

Metamorphic: Input permutation preserves candidate set.

Oracle: independently reviewed exact identity or explicit synthetic fixture semantics; pin editions and expected typed outcomes. Register once in FC-438; FC-419 manifest binds exact bytes. All three cases not run.

Entry decision: open. Require provider evidence, approved normative edition, independently reviewed expected results, Rust test discovery and execution, resource failure checks and reviewer approval. Reject duplicate foundational implementations.

## calendar

Prerequisite qualification: civil dates, durations. Verify exact provider binding against existing G3 and sequencing registers before implementation. Do not introduce local substitute types.

Working design SHA-256: `654c3bcb5c8fb5778eafe5fbbd5c662fb5a6d6c4631f00956c0fb18a78375e8a`.

- FC-455: `specifications/calendar/TEMPORAL-CONVENTIONS.md`
- FC-456: `test_vectors/calendar/vectors.json`
- FC-457: `tests/calendar/contracts.rs`

Positive: Gregorian 2000-02-29 valid.

Negative: Gregorian 1900-02-29 invalid.

Metamorphic: ACT/365F one day equals 1/365.

Oracle: independently reviewed exact identity or explicit synthetic fixture semantics; pin editions and expected typed outcomes. Register once in FC-438; FC-419 manifest binds exact bytes. All three cases not run.

Entry decision: open. Require provider evidence, approved normative edition, independently reviewed expected results, Rust test discovery and execution, resource failure checks and reviewer approval. Reject duplicate foundational implementations.

## classification

Prerequisite qualification: identifiers, versioned reference data. Verify exact provider binding against existing G3 and sequencing registers before implementation. Do not introduce local substitute types.

Working design SHA-256: `fe27014ea8be6788d30d175928653956f16ed62621535f818630fc8a54c549a8`.

- FC-458: `specifications/classification/SCHEME-SEMANTICS.md`
- FC-459: `test_vectors/classification/vectors.json`
- FC-460: `tests/classification/contracts.rs`

Positive: Synthetic A→B→C hierarchy: A ancestor of C.

Negative: Cycle A→B→A: invalid.

Metamorphic: Input permutation preserves ancestor relation.

Oracle: independently reviewed exact identity or explicit synthetic fixture semantics; pin editions and expected typed outcomes. Register once in FC-438; FC-419 manifest binds exact bytes. All three cases not run.

Entry decision: open. Require provider evidence, approved normative edition, independently reviewed expected results, Rust test discovery and execution, resource failure checks and reviewer approval. Reject duplicate foundational implementations.

## standards

Prerequisite qualification: editions, jurisdiction, applicability. Verify exact provider binding against existing G3 and sequencing registers before implementation. Do not introduce local substitute types.

Working design SHA-256: `f7201f2a248916013ef0ae73b0878b9ddeeba403ad2a38d1ce0b7ea9afab17e5`.

- FC-461: `specifications/standards/EDITION-AND-ADOPTION.md`
- FC-462: `test_vectors/standards/vectors.json`
- FC-463: `tests/standards/contracts.rs`

Positive: Synthetic edition E1 effective [2020,2022), query 2021: E1.

Negative: Unknown edition: unresolved.

Metamorphic: Later edition does not change pinned historical result.

Oracle: independently reviewed exact identity or explicit synthetic fixture semantics; pin editions and expected typed outcomes. Register once in FC-438; FC-419 manifest binds exact bytes. All three cases not run.

Entry decision: open. Require provider evidence, approved normative edition, independently reviewed expected results, Rust test discovery and execution, resource failure checks and reviewer approval. Reject duplicate foundational implementations.

## market_data

Prerequisite qualification: currency, units, timestamps, provenance. Verify exact provider binding against existing G3 and sequencing registers before implementation. Do not introduce local substitute types.

Working design SHA-256: `a849c597e4fecc9e04d1433129be7f7ad9afb64519c840d40f4c65d69a34f734`.

- FC-464: `specifications/market_data/OBSERVATION-PROVENANCE.md`
- FC-465: `test_vectors/market_data/vectors.json`
- FC-466: `tests/market_data/contracts.rs`

Positive: Synthetic observation effective 1 recorded 2, cutoff 3: eligible.

Negative: Recorded 4 cutoff 3: exclude.

Metamorphic: Permutation preserves ambiguity of conflicting equal-ranked observations.

Oracle: independently reviewed exact identity or explicit synthetic fixture semantics; pin editions and expected typed outcomes. Register once in FC-438; FC-419 manifest binds exact bytes. All three cases not run.

Entry decision: open. Require provider evidence, approved normative edition, independently reviewed expected results, Rust test discovery and execution, resource failure checks and reviewer approval. Reject duplicate foundational implementations.

## valuation

Prerequisite qualification: Money, market data, financial mathematics. Verify exact provider binding against existing G3 and sequencing registers before implementation. Do not introduce local substitute types.

Working design SHA-256: `3045af12fdb9f4ad6cebf72b0e0785de58545fc33758f824b92ca8327c49e57f`.

- FC-467: `specifications/valuation/MEASUREMENT-MODELS.md`
- FC-468: `test_vectors/valuation/vectors.json`
- FC-469: `tests/valuation/contracts.rs`

Positive: 2 units at 3 USD/unit: 6 USD.

Negative: Missing qualified price: failure.

Metamorphic: Exact quantity scaling scales linear measurement.

Oracle: independently reviewed exact identity or explicit synthetic fixture semantics; pin editions and expected typed outcomes. Register once in FC-438; FC-419 manifest binds exact bytes. All three cases not run.

Entry decision: open. Require provider evidence, approved normative edition, independently reviewed expected results, Rust test discovery and execution, resource failure checks and reviewer approval. Reject duplicate foundational implementations.

## financial_math

Prerequisite qualification: precision, rounding, numerical algorithms. Verify exact provider binding against existing G3 and sequencing registers before implementation. Do not introduce local substitute types.

Working design SHA-256: `218b0f17d48169e27b5efb7ada154f7de305db556af3962b06a7409e27886365`.

- FC-470: `specifications/financial_math/FINANCIAL-MODELS.md`
- FC-471: `test_vectors/financial_math/vectors.json`
- FC-472: `tests/financial_math/contracts.rs`

Positive: 100 at 10% for 2 periods: 121.

Negative: Zero denominator: typed failure.

Metamorphic: Zero discount rate preserves cash flows.

Oracle: independently reviewed exact identity or explicit synthetic fixture semantics; pin editions and expected typed outcomes. Register once in FC-438; FC-419 manifest binds exact bytes. All three cases not run.

Entry decision: open. Require provider evidence, approved normative edition, independently reviewed expected results, Rust test discovery and execution, resource failure checks and reviewer approval. Reject duplicate foundational implementations.

## actuarial

Prerequisite qualification: statistics, financial mathematics, temporal primitives. Verify exact provider binding against existing G3 and sequencing registers before implementation. Do not introduce local substitute types.

Working design SHA-256: `e1f2363dbfb940229a9b7ddf42a8b029d9dffc3bdfd8e7a1ae08566d847da187`.

- FC-473: `specifications/actuarial/LIFE-CONTINGENT-MODELS.md`
- FC-474: `test_vectors/actuarial/vectors.json`
- FC-475: `tests/actuarial/contracts.rs`

Positive: Conditional survival 9/10 then 4/5: 18/25.

Negative: Probability 11/10: invalid.

Metamorphic: Survival nonincreasing under valid probabilities.

Oracle: independently reviewed exact identity or explicit synthetic fixture semantics; pin editions and expected typed outcomes. Register once in FC-438; FC-419 manifest binds exact bytes. All three cases not run.

Entry decision: open. Require provider evidence, approved normative edition, independently reviewed expected results, Rust test discovery and execution, resource failure checks and reviewer approval. Reject duplicate foundational implementations.

## economic_events

Prerequisite qualification: identifiers, temporal semantics, classification. Verify exact provider binding against existing G3 and sequencing registers before implementation. Do not introduce local substitute types.

Working design SHA-256: `37d3f24788d4f49d273d19b1820c84c09ffa0dca620018085479d3c0e2bb36f1`.

- FC-476: `specifications/economic_events/OCCURRENCE-SEMANTICS.md`
- FC-477: `test_vectors/economic_events/vectors.json`
- FC-478: `tests/economic_events/contracts.rs`

Positive: Synthetic occurrence with stable ID and edition: preserve identity.

Negative: Missing required occurrence evidence: unresolved.

Metamorphic: Correction retains original occurrence reference.

Oracle: independently reviewed exact identity or explicit synthetic fixture semantics; pin editions and expected typed outcomes. Register once in FC-438; FC-419 manifest binds exact bytes. All three cases not run.

Entry decision: open. Require provider evidence, approved normative edition, independently reviewed expected results, Rust test discovery and execution, resource failure checks and reviewer approval. Reject duplicate foundational implementations.

## contracts

Prerequisite qualification: identifiers, Money, calendars. Verify exact provider binding against existing G3 and sequencing registers before implementation. Do not introduce local substitute types.

Working design SHA-256: `69f8222732852db14264345d5b55777538433f9df261089a58c963037ae20d4c`.

- FC-479: `specifications/contracts/TERM-SEMANTICS.md`
- FC-480: `test_vectors/contracts/vectors.json`
- FC-481: `tests/contracts/contracts.rs`

Positive: Synthetic interval [1,3), query 2: valid.

Negative: End before start: invalid.

Metamorphic: Adjacent half-open intervals do not overlap.

Oracle: independently reviewed exact identity or explicit synthetic fixture semantics; pin editions and expected typed outcomes. Register once in FC-438; FC-419 manifest binds exact bytes. All three cases not run.

Entry decision: open. Require provider evidence, approved normative edition, independently reviewed expected results, Rust test discovery and execution, resource failure checks and reviewer approval. Reject duplicate foundational implementations.

## statistics

Prerequisite qualification: numerical precision, approximation contracts. Verify exact provider binding against existing G3 and sequencing registers before implementation. Do not introduce local substitute types.

Working design SHA-256: `ed8ddddc1445cd1a8dbff014bd7bff21691eee26b0067fcfcb9e0ea3db661c59`.

- FC-482: `specifications/statistics/STATISTICAL-MODELS.md`
- FC-483: `test_vectors/statistics/vectors.json`
- FC-484: `tests/statistics/contracts.rs`

Positive: Population variance of [1,3]: 1.

Negative: Empty sample: typed failure.

Metamorphic: Translation preserves exact variance.

Oracle: independently reviewed exact identity or explicit synthetic fixture semantics; pin editions and expected typed outcomes. Register once in FC-438; FC-419 manifest binds exact bytes. All three cases not run.

Entry decision: open. Require provider evidence, approved normative edition, independently reviewed expected results, Rust test discovery and execution, resource failure checks and reviewer approval. Reject duplicate foundational implementations.

## internationalisation

Prerequisite qualification: locale, currency, formatting. Verify exact provider binding against existing G3 and sequencing registers before implementation. Do not introduce local substitute types.

Working design SHA-256: `1a4a31dd138773641a5484758f0fcd93f090239625972ca6412c67351cf7b906`.

- FC-485: `specifications/internationalisation/PRESENTATION.md`
- FC-486: `test_vectors/internationalisation/vectors.json`
- FC-487: `tests/internationalisation/contracts.rs`

Positive: Qualified en-US display of 1234.50: 1,234.50.

Negative: Ambiguous unqualified separator: reject.

Metamorphic: Qualified exact parse/display round trip.

Oracle: independently reviewed exact identity or explicit synthetic fixture semantics; pin editions and expected typed outcomes. Register once in FC-438; FC-419 manifest binds exact bytes. All three cases not run.

Entry decision: open. Require provider evidence, approved normative edition, independently reviewed expected results, Rust test discovery and execution, resource failure checks and reviewer approval. Reject duplicate foundational implementations.

## Shared admission

FC-419 binds fixture bytes; FC-438 registers specialist tests once. Verify actual Cargo discovery and executed test counts. G6 applies throughout; G7 requires independent evidence. Record commit, lock digest, toolchain, target, features, fixture digest, command, exit status, log digest and reviewer. No test execution or gate closure. No candidate extension admitted.

## Inherited evidence
- `G4-SPECIALIST-CONFORMANCE-QUALIFICATION.md` SHA-256 `054d80af86ce47340b650b01dcf5e1f1fe5364710a41d7b4cf1606deee98cbbd`
- `G3-COLLECTIVE-INTERFACE-BINDING-REGISTER.md` SHA-256 `8368922af2e9b3cd48ca4652d151e8261eb9393d0bfea9768de721dacc615c58`
- `COLLECTIVE-IMPLEMENTATION-SEQUENCING.md` SHA-256 `494c7bcbe321044f250fc11a924ad56bbc8d9e0224903b4f2786c4bf0b07454e`
- `COMMON-COLLECTIVE-FOUNDATIONAL-IMPLEMENTATION-QUALIFICATION.md` SHA-256 `5e11791b044a350c258b28088f1ffc12f37f77db46bc4661037856200c616a2c`
