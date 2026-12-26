# Specialist original-design reconciliation — Batch 43

Status: proposed supplement; partial original-design inspection only. Baseline `a8b5ac33941a5a008718c45c6771f0d78de503d3`. Scope Common only. Original files were located and their opening sections inspected; full original bytes are not included by this batch and full requirement equivalence is not certified.

## currency

Original: [CURRENCY-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/a8b5ac33941a5a008718c45c6771f0d78de503d3/rust/crates/common/currency/CURRENCY-DESIGN.md); blob `5182f7e3b4c568b4928582775f023bce7c8ae712`; retrieved text length 63400 characters.

Proposed contract: CurrencyId and immutable denomination revision; code lookup is contextual and fallible. Preserve active, withdrawn, historical, non-ISO and custom units. No implicit two-decimal fallback. Exact conversion uses supplied rate and explicit rounding policy; no rate acquisition. Registry updates authenticated and offline reproducible.

Acceptance vectors (not executed): Unknown code; reused code across revisions; redenomination; missing minor units; same-unit conversion; JPY/KWD; six-place wire versus display precision.

Migration: retain legacy public interfaces as adapters until consumer inventory and conformance pass; do not create a competing authority. Full original requirement mapping and approval remain pending.

## units

Original: [UNITS-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/a8b5ac33941a5a008718c45c6771f0d78de503d3/rust/crates/common/units/UNITS-DESIGN.md); blob `9d90742eb0d3b764136a062c43311490ec6462e2`; retrieved text length 98095 characters.

Proposed contract: Quantity is not Money. Dimension vectors, exact rational scale and affine offsets; distinguish absolute temperature from differences. Context-dependent packaging and density conversions require explicit evidence. Inventory valuation and costing remain outside Common.

Acceptance vectors (not executed): Reject incompatible dimensions; Celsius/Kelvin absolute and delta; exact rational round trip; package revision; unknown unit; large magnitude and resource exhaustion.

Migration: retain legacy public interfaces as adapters until consumer inventory and conformance pass; do not create a competing authority. Full original requirement mapping and approval remain pending.

## calendar

Original: [CALENDAR-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/a8b5ac33941a5a008718c45c6771f0d78de503d3/rust/crates/common/calendar/CALENDAR-DESIGN.md); blob `94e7f702d5e14c2a68409efc01699015f4f31e11`; retrieved text length 104705 characters.

Proposed contract: Separate civil date, instant, duration, calendar period and business calendar. Pin calendar and time-zone revisions; explicit ambiguity and gap policies. Runtime supplies clock evidence; pure calendar does not read wall time. Checked arithmetic and typed parse errors.

Acceptance vectors (not executed): Reject February 30 and nonfinite instants; leap-year century cases; offset validation; DST gap/fold; overflow; holiday revision; offline replay.

Migration: retain legacy public interfaces as adapters until consumer inventory and conformance pass; do not create a competing authority. Full original requirement mapping and approval remain pending.

## Dependency constraints

Currency identity and units must not depend on accounting or ledger. Money arithmetic must not depend on a mutable registry or clock. Calendar may consume immutable reference snapshots, not domain policies. Registry persistence and distribution are adapters. Any proposed package split must pass a cycle check before workspace registration. Existing ADR-012 remains unchanged.

## Qualification

Recover complete original documents, map each normative requirement to an owner and acceptance test, resolve conflicts, verify consumer compatibility, then request D4 review. No implementation or tests performed.


## Batch 77 — Currency closure review
Seven existing currency-linked findings OVL-052/057/066/107/122/129/200 have proposed dispositions in `assurance/CURRENCY-ORIGINAL-CLOSURE-REVIEW.md` under Common. Original heading inventory and static catalogue source reviewed; full clause comparison, FC binding and executable evidence pending. No register status or package allocation changed.


## Batch 78 — Units closure

Units initial closure review added; 2/16 specialist foundations now reviewed at this stage. Original body comparison remains pending.


## Batch 79 — Calendar closure

Calendar initial closure review added; 3/16 reviewed at this stage. Full comparison pending.


## Batch 80 — Jurisdiction closure review

See `assurance/JURISDICTION-ORIGINAL-CLOSURE-REVIEW.md` under Common. OVL-054, OVL-107 and OVL-154 have proposed dispositions, not closure. Fresh taxation rates source confirms default percentages, first-match selection, implicit active flag and string date comparisons. Jurisdiction supplies versioned scoped claims; Taxation and Accounting retain rule and recognition authority. 18 candidate contracts remain unbound individually; no new edges or package admission. Four of sixteen specialist initial reviews recorded; D4 unverified.


## Batch 81 — Standards closure review

See Common `assurance/STANDARDS-ORIGINAL-CLOSURE-REVIEW.md`. OVL-074, OVL-149, OVL-154 and OVL-187 receive proposed review dispositions, not closure. Fresh Accounting excerpts confirm embedded catalogue and replacement of previous assessment records; distinguish reference identity, implementation evidence and compliance. 18 candidate FCs remain individually unbound. Five of sixteen initial specialist reviews recorded. No new edges or D4 promotion.


## Batch 82 — Classification closure review

See `common/rust/crates/common/assurance/CLASSIFICATION-ORIGINAL-CLOSURE-REVIEW.md`. OVL-054, 081, 107, 193 and 197 have proposed dispositions and negative acceptance vectors; no formal closure or new dependency edges. Fresh original design opening sections inspected at pinned commit; consumer source confirmation and full clause comparison remain pending.


## Batch 83 — Commodities closure review

OVL-055 and OVL-107 reassessed; XO-47 retained. Commodity grade, quantity basis, quote basis and historical evidence are distinct from operational inventory and ledger commitment. See `assurance/COMMODITIES-ORIGINAL-CLOSURE-REVIEW.md` under Common for source evidence, acceptance vectors and unresolved gates. Initial specialist review 7/16; no formal closure or new dependencies.


## Batch 84 — Internationalisation closure supplement

See `common/rust/crates/common/assurance/INTERNATIONALISATION-ORIGINAL-CLOSURE-REVIEW.md`. OVL-057, OVL-107 and XO-59 retained; explicit locale and edition, exact parsing, presentation-only rounding, immutable canonical bytes and platform distribution separation. Original opening reviewed at pinned commit; full clauses, consumer inspection, FC bindings and executable evidence pending. No package or dependency approval. Initial specialist reviews 8/16; D4 unverified.


## Batch 85 — Financial Instruments initial closure review

See `common/rust/crates/common/assurance/FINANCIAL-INSTRUMENTS-ORIGINAL-CLOSURE-REVIEW.md`. Fresh original design evidence at pinned commit; XO-45 and OVL-058/149/151 retained. Exact terms, immutable revisions, explicit fixing and settlement evidence; no holdings, recognition, pricing or ledger execution in this foundation. Twelve proposed qualification contracts; no executable evidence, new FC or dependency edges. Initial specialist reviews: 9/16. Full original clause comparison and consumer verification pending.


## Batch 86 — Contracts original closure review

Fresh original design opening reviewed at pinned commit; blob 295e61934bf3f6b7f895f89fda4acac56a06d970. OVL-033 / XO-57 remain open. Common owns pure typed terms and revision evaluation; domain owns lifecycle and persistence. Economic Events supplies occurrence evidence, Accounting recognition, Ledger Core existing evidence binding. Twelve proposed acceptance vectors and migration gates are recorded in common/rust/crates/common/assurance/CONTRACTS-ORIGINAL-CLOSURE-REVIEW.md. No new FC or edges, no executable qualification. Initial specialist reviews 10/16; next Economic Events.


## Batch 87 — Economic Events initial closure review

See `assurance/ECONOMIC-EVENTS-ORIGINAL-CLOSURE-REVIEW.md` under Common. Fresh original design blob 20cd9052b778ea455d540bd00769872ce47399e0; opening 14,000 characters reviewed. EE-01–07 candidate bindings retained; twelve proposed acceptance vectors; distinguish occurrence, transport, recognition and commitment. No new FC or dependency edges, no register status changes, no executable qualification. Initial specialist reviews 11/16; next Market Data.


## Batch 88 — Market Data initial closure review

See `assurance/MARKET-DATA-ORIGINAL-CLOSURE-REVIEW.md` under Common. Original blob bae53cddb130fea9e866167b79fc828ba6ac73ac; opening 15,000 characters reviewed. CO-18 / DA-33 and six OVL anchors retained; twelve proposed acceptance vectors; separate observation selection from accounting policy and transport. No new FC or edges, no executable qualification. Initial specialist reviews 12/16; next Valuation.


## Batch 89 — Valuation initial closure review

See `common/rust/crates/common/assurance/VALUATION-ORIGINAL-CLOSURE-REVIEW.md` (archive-root path). Existing FC-381–400 selected anchors and FC-467–469 retained; 23 candidate bindings pending. Measurement composition belongs to Valuation; generic mathematics, statistics, actuarial models, observations and accounting recognition remain separate. Twelve proposed acceptance vectors, no execution. Fresh original opening review only; consumer source and full clauses pending. No register status or dependency edge changed. Initial specialist reviews: 13 of 16. D4 unverified.


## Batch 90 — Financial Mathematics
Fresh original design opening reviewed at pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3. See `common/rust/crates/common/assurance/FINANCIAL-MATHEMATICS-ORIGINAL-CLOSURE-REVIEW.md` for ownership, numerical failure semantics, migration and FMQ-01–12 proposed acceptance vectors. 14 of 16 initial specialist reviews completed; no D4 promotion, new FCs or dependency edges. Individual prerequisite qualification and executable tests pending.


## Batch 91 — Statistics
Fresh original design opening reviewed at pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3. See `common/rust/crates/common/assurance/STATISTICS-ORIGINAL-CLOSURE-REVIEW.md` for ownership, numerical failure semantics, migration and STQ-01–12 proposed acceptance vectors. 15 of 16 initial specialist reviews completed; no D4 promotion, new FCs or dependency edges. Individual prerequisite qualification and executable tests pending.


## Batch 92 — Actuarial
Fresh original design opening reviewed at pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3. See `common/rust/crates/common/assurance/ACTUARIAL-ORIGINAL-CLOSURE-REVIEW.md` for ownership, numerical failure semantics, migration and AQ-01–12 proposed acceptance vectors. 16 of 16 initial specialist reviews completed; no D4 promotion, new FCs or dependency edges. Individual prerequisite qualification and executable tests pending.


## Batch 93 collective verification
All sixteen initial reviews present; 487 FC path pairs match. Literal specialist references cover 28 distinct OVL and 25 distinct FC identifiers, not semantic closure. See assurance/COLLECTIVE-COMMON-VERIFICATION.md for per-review counts and remaining gates. No readiness promotion or new edges.
