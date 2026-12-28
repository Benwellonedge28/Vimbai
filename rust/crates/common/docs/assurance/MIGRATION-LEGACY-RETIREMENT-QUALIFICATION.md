# Batch 75 — Migration and legacy retirement qualification

Status: proposed design; no source changes or executed tests. Pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3.

## Fresh source evidence
- rust/crates/calculations/treasury_fx/src/lib.rs, blob 2fb690a8709349a85b7c183dec631719e8a5a68e: reexports Money, black_scholes_call, black_scholes_put, d1_d2, norm_cdf, norm_pdf. Preserve type identity and public paths until downstream inventory is complete.
- rust/crates/common/src/ledger.rs, blob 59a910da33250918945d6c4d50e9ce5c8f9facb4: JSON number conversion uses f64; malformed amounts become zero; absent party becomes empty; movement sign is caller-defined; first appearance ordering is preserved. Existing tests cover ordinary invoice/payment, memo and negative first movement, not malformed data. This is a party projection, not authoritative journal replay.

## Migration contracts

### MR-01 — Inventory
Requirement: Record symbol, consumer, feature, target, persisted format and policy edition; unknown consumers block retirement.

Acceptance: Compare source references and resolved Cargo graph; compile all discovered consumers.

Failure: retain previous qualified interface or reject unsafe input; record typed diagnostic; do not promote readiness.

### MR-02 — Type identity
Requirement: Retain one Money definition and reexport it; never introduce competing nominal types.

Acceptance: Compile assignment across old and new paths without conversion.

Failure: retain previous qualified interface or reject unsafe input; record typed diagnostic; do not promote readiness.

### MR-03 — Compatibility facade
Requirement: Preserve public paths and signatures for qualified legacy callers; route to one implementation only where semantics agree.

Acceptance: Compile treasury_fx reexports and compare golden vectors.

Failure: retain previous qualified interface or reject unsafe input; record typed diagnostic; do not promote readiness.

### MR-04 — Checked migration
Requirement: Introduce typed errors alongside legacy interfaces; malformed amount or missing party must not become valid zero/empty.

Acceptance: Reject malformed strings, null required amount and missing party; explicit zero remains valid.

Failure: retain previous qualified interface or reject unsafe input; record typed diagnostic; do not promote readiness.

### MR-05 — Historical preservation
Requirement: Keep original journal bytes, digest versions and reference editions; never rewrite postings for API migration.

Acceptance: Verify original commitments before and after deployment.

Failure: retain previous qualified interface or reject unsafe input; record typed diagnostic; do not promote readiness.

### MR-06 — Differential verification
Requirement: Compare legacy and candidate outputs on valid inputs; classify intended corrections separately from regressions.

Acceptance: Record exact deltas, policy approval and fixture hashes; unexplained delta blocks switch.

Failure: retain previous qualified interface or reject unsafe input; record typed diagnostic; do not promote readiness.

### MR-07 — Consumer cohorts
Requirement: Switch by explicit versioned capability at application boundary; no global mutable mode in Common.

Acceptance: Mixed old/new consumers produce qualified outputs with named versions.

Failure: retain previous qualified interface or reject unsafe input; record typed diagnostic; do not promote readiness.

### MR-08 — Projection migration
Requirement: Preserve first appearance ordering and caller movement semantics for valid data; move JSON decoding to adapter and typed aggregation to approved owner.

Acceptance: Invoice/payment/memo/negative-first fixtures plus malformed input and order tests.

Failure: retain previous qualified interface or reject unsafe input; record typed diagnostic; do not promote readiness.

### MR-09 — Offline compatibility
Requirement: Keep old decoder and immutable policy/reference editions until supported offline clients migrate.

Acceptance: Reconnect older client; unsupported critical version fails without changing stored records.

Failure: retain previous qualified interface or reject unsafe input; record typed diagnostic; do not promote readiness.

### MR-10 — Rollback
Requirement: Rollback routing and deployment, not financial facts; keep evidence and compatible readers.

Acceptance: Interrupt migration and restore prior reader; no lost or duplicated records.

Failure: retain previous qualified interface or reject unsafe input; record typed diagnostic; do not promote readiness.

### MR-11 — Retirement
Requirement: Remove legacy symbol only after inventory closure, compatibility window, approved semantic changes and passing tests.

Acceptance: Negative import check and full supported target build after removal.

Failure: retain previous qualified interface or reject unsafe input; record typed diagnostic; do not promote readiness.

### MR-12 — Independent admission
Requirement: Record commit, graph, commands, fixture digests, results, reviewer and outstanding risks.

Acceptance: Independent reviewer reproduces evidence; missing evidence blocks D4.

Failure: retain previous qualified interface or reject unsafe input; record typed diagnostic; do not promote readiness.

## Specialist migration matrix
- currency: preserve historical denominations and FX policy; compare versioned fixtures and retain old reader until consumer closure.
- units: preserve exact conversion factors; compare versioned fixtures and retain old reader until consumer closure.
- calendar: preserve historical calendar editions; compare versioned fixtures and retain old reader until consumer closure.
- jurisdiction: preserve authority claims; compare versioned fixtures and retain old reader until consumer closure.
- standards: preserve adoption editions; compare versioned fixtures and retain old reader until consumer closure.
- classification: preserve scheme and crosswalk identities; compare versioned fixtures and retain old reader until consumer closure.
- commodities: preserve grade and unit references; compare versioned fixtures and retain old reader until consumer closure.
- internationalisation: preserve presentation-only rounding; compare versioned fixtures and retain old reader until consumer closure.
- financial_instruments: preserve instrument terms; compare versioned fixtures and retain old reader until consumer closure.
- contracts: preserve obligation schedules; compare versioned fixtures and retain old reader until consumer closure.
- economic_events: preserve occurrence identities; compare versioned fixtures and retain old reader until consumer closure.
- market_data: preserve observation revisions; compare versioned fixtures and retain old reader until consumer closure.
- valuation: preserve measurement assumptions; compare versioned fixtures and retain old reader until consumer closure.
- financial_math: preserve solver and curve versions; compare versioned fixtures and retain old reader until consumer closure.
- statistics: preserve estimator versions; compare versioned fixtures and retain old reader until consumer closure.
- actuarial: preserve mortality and projection assumptions; compare versioned fixtures and retain old reader until consumer closure.

## Boundaries and sequencing
Common owns exact primitives; Wire owns JSON lexical decoding; application coordinates migration; storage owns durable migration and recovery; domains own movement policy; Ledger Core owns journal replay and commitments. Preserve ADR-012/013 and MONEY.md; no policy change by implication. W08 consumer migration precedes W09 conformance and W10 retirement. No new FC candidates or dependency edges admitted. Original OVL, CO, DA and FC registers remain unchanged. Latest HEAD and complete consumer inventory not verified.


## Batch 98 - Consumer migration evidence
Fresh pinned Treasury FX exports, Ledger Core manifest and Wire manifest reviewed. See assurance/COLLECTIVE-CONSUMER-MIGRATION-REVIEW.md for consumer-specific migration gates and acceptance cases. Preserve canonical type identity and historical ledger bytes; no source changes, executable verification or prerequisite promotion.


## Batch 119 — Consumer migration qualification

See `assurance/COLLECTIVE-CONSUMER-MIGRATION-QUALIFICATION.md` relative to Common root. Nine evidence-labelled consumer cohorts; fresh document_money source confirms lossy numeric rate decoding and malformed-as-absent behaviour. Require exact lexeme, qualified currency pair, historical schema, read-only shadow comparison, explicit cutover and rollback without rewriting commitments. 604 reference assertions passed; no Rust or consumer cutover qualification. Existing registers and Ledger Core unchanged.


## Batch 175 — G5 migration qualification

See `common/rust/crates/common/assurance/G5-CONSUMER-COMPATIBILITY-MIGRATION-QUALIFICATION.md`. Fresh pinned Common lib.rs confirms twelve public modules, three reexported symbols and seven root functions. Nine inherited consumer cohorts remain unqualified. Preserve Money identity, historical bytes and legacy adapters until approved cutover. No source changes, Rust execution, dependency admission or gate closure.
