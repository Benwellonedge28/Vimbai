# Ownership

This file owns the survival calculation contract in Actuarial `benches`. Planned Rust target: `benches/survival_calculation.rs`. See pinned [Actuarial design](../ACTUARIAL-DESIGN.md) at pinned source line 1342. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Verify aggregate table interpretation and qualified bounds before timing. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

Time interpretation of owner-prepared aggregate eligibility labels attached to synthetic financial payout records; disallow any organism-, person-, or hazard-level response modeling.

# Integration

```text
Seeded approved synthetic financial cohorts
   ↓
survival calculation
   ↓
Correctness-checked actuarial benchmarks
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid benches records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by authorized snapshot edition, stable scope and recorded version. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Stage compatibility and data updates apart from live snapshots and minimize private metadata.

# Errors

Use typed MappingMismatch / PrivacyDenied / ActivationBlocked / NotRun outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `fixture_ref`, `pin`, `scope`, `scale`, `measure`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): Benchmark a fixed two-step approved contract-persistence schedule with factors 4/5 and 1/2 and exact cumulative factor 2/5 under the fixed synthetic model. Replace the second approved factor by missing and require an incomplete-reference classification before excluding its timing sample.

Shared acceptance context: See [D144-H](../ACTUARIAL-ACCEPTANCE-144.md#d144-h) (NotRun). Keep row counts constant while altering one qualified cohort reference; block activation. Include one explicit violation of the file-level invariant and compare scoped outcomes.
