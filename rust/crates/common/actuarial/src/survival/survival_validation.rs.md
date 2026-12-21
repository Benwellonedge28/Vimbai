# Ownership

This file owns the survival validation contract in Actuarial `survival`. Planned Rust target: `src/survival/survival_validation.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at pinned source line 522. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Check eligible values, monotonic intervals and physical privacy boundaries. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

Validate only a supplied aggregate contract-persistence schedule, its exact financial scope and supported coverage; no person-level or biological information is accepted.

# Integration

```text
Approved aggregate probability tables
   ↓
survival validation
   ↓
Contingent financial factors
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid survival records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved table edition, cohort interval and exact state identity. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use supplied approved aggregate actuarial parameters, no individual or mechanistic inference.

# Errors

Use typed TableMissing / InvalidProbability / CoverageMissing / UnsupportedTransition outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `table_ref`, `cohort_ref`, `interval`, `probability`, `basis`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): For synthetic Open aggregate contract persistence factors 1, 4/5, and 3/5, verify covered period ordering. Replace P3 with missing and expect an incomplete schedule, while replacing it with approved 9/10 under an explicitly nonincreasing basis yields an inconsistency.

Shared acceptance context: See [D144-B](../../ACTUARIAL-ACCEPTANCE-144.md#d144-b) (NotRun). Verify compatible exact mass and distinct absent versus qualified zero. Include one explicit violation of the file-level invariant and compare scoped outcomes.
