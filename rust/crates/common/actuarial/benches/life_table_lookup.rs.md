# Ownership

This file owns the life table lookup contract in Actuarial `benches`. Planned Rust target: `benches/life_table_lookup.rs`. See pinned [Actuarial design](../ACTUARIAL-DESIGN.md) at pinned source line 1340. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Measure compatible rows and coverage errors under pinned versions. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

Separate timings for an exact financial aggregate-table key hit and an explicit coverage miss. Both require a verified reference outcome on the same table revision.

# Integration

```text
Seeded approved synthetic financial cohorts
   ↓
life table lookup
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

File-specific proposed acceptance (NotRun): Time a hit for P1 with exact value zero and a miss for absent P2. Assert the hit and miss counts stay separate and reject benchmark samples if either path returns an identical default-zero response.

Shared acceptance context: See [D144-H](../ACTUARIAL-ACCEPTANCE-144.md#d144-h) (NotRun). Keep row counts constant while altering one qualified cohort reference; block activation. Include one explicit violation of the file-level invariant and compare scoped outcomes.
