# Ownership

This file owns the medical cost projection contract in Actuarial `morbidity`. Planned Rust target: `src/morbidity/medical_cost_projection.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at pinned source line 548. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Use supplied financial amounts and aggregate claim volumes; no clinical decisions. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

Use only authorized de-identified aggregate claim volumes and supplied financial unit cost on compatible periods; do not estimate incidence, causation, diagnoses, or care need.

# Integration

```text
Externally supplied aggregate insurance inputs
   ↓
medical cost projection
   ↓
Financial morbidity assumptions
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid morbidity records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved table edition, cohort interval and exact state identity. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use supplied approved aggregate actuarial parameters, no individual or mechanistic inference.

# Errors

Use typed TableMissing / InvalidProbability / CoverageMissing / UnsupportedTransition outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `cohort_ref`, `measure`, `period`, `source_ref`, `coverage`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): For approved synthetic aggregate claim volume 8 and planned unit USD20, produce modeled expense USD160. Supply unit cost from a different approved coverage period and require a basis mismatch instead of a projection.

Shared acceptance context: See [D144-B](../../ACTUARIAL-ACCEPTANCE-144.md#d144-b) (NotRun). Verify compatible exact mass and distinct absent versus qualified zero. Include one explicit violation of the file-level invariant and compare scoped outcomes.
