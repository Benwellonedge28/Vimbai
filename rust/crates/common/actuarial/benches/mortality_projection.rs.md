# Ownership

This file owns the mortality projection contract in Actuarial `benches`. Planned Rust target: `benches/mortality_projection.rs`. See pinned [Actuarial design](../ACTUARIAL-DESIGN.md) at pinned source line 1341. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Benchmark application of supplied aggregate tables to financial values only. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

This benchmark consumes only externally supplied synthetic insurance-benefit factors; it times financial valuation, not generation, estimation, or inference of biological events.

# Integration

```text
Seeded approved synthetic financial cohorts
   ↓
mortality projection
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

File-specific proposed acceptance (NotRun): Apply two fixed aggregate factors 1/2 and 1/4 to an approved modeled USD80 financial basis per covered period. Assert modelled USD40 and USD20 before reporting timing; omit one factor and require incomplete valuation with no successful benchmark sample.

Shared acceptance context: See [D144-H](../ACTUARIAL-ACCEPTANCE-144.md#d144-h) (NotRun). Keep row counts constant while altering one qualified cohort reference; block activation. Include one explicit violation of the file-level invariant and compare scoped outcomes.
