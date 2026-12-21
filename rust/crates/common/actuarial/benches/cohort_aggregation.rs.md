# Ownership

This file owns the cohort aggregation contract in Actuarial `benches`. Planned Rust target: `benches/cohort_aggregation.rs`. See pinned [Actuarial design](../ACTUARIAL-DESIGN.md) at source line 1351. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Vary aggregate counts/weights and conserve eligible coverage. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

# Integration

```text
Seeded approved synthetic financial cohorts
   ↓
cohort aggregation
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

See [D144-H](../ACTUARIAL-ACCEPTANCE-144.md#d144-h) (related regression evidence; primary module case: [D144-A](../ACTUARIAL-ACCEPTANCE-144.md#d144-a)) (NotRun). Keep row counts constant while altering one qualified cohort reference; block activation. Include one explicit violation of the file-level invariant and compare scoped outcomes.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/actuarial/ACTUARIAL-DESIGN.md#L1351) declares this planned module, not an active implementation. Extend [D144-A](../ACTUARIAL-ACCEPTANCE-144.md#d144-a) using isolated synthetic fixtures only.

Aggregate two independently qualified synthetic business cohorts with exact weights; removing an eligible claim cohort leaves coverage incomplete, not renormalized. Compare exact split with serial reference.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
