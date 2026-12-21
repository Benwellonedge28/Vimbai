# Ownership

This file owns the heligman pollard contract in Actuarial `mortality/models`. Planned Rust target: `src/mortality/models/heligman_pollard.rs`. See pinned [Actuarial design](../../../ACTUARIAL-DESIGN.md) at source line 489. This is not an implemented target at the pin.

Exact planned placement: [pinned master](../../../ACTUARIAL-DESIGN.md) at source line 501; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Retain vetted aggregate table and approved vintage only. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

Reconciliation rule: A pre-supplied aggregate table result descriptor records source edition and unavailable member ranges explicitly, without generating projections.

# Integration

```text
Approved precomputed actuarial model outputs
   ↓
heligman pollard
   ↓
Financial model references only
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid mortality/models records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved table edition, cohort interval and exact state identity. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use supplied approved aggregate actuarial parameters, no individual or mechanistic inference.

# Errors

Use typed TableMissing / InvalidProbability / CoverageMissing / UnsupportedTransition outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `model_ref`, `edition`, `cohort_ref`, `coverage`, `status`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): Synthetic output table expects rows A,B but B unavailable; return A metadata and B unavailable, not complete result.

See [D144-B](../../../ACTUARIAL-ACCEPTANCE-144.md#d144-b) (NotRun). Verify compatible exact mass and distinct absent versus qualified zero. Include one explicit violation of the file-level invariant and compare scoped outcomes.
