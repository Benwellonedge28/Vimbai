# Ownership

This file owns the custom mortality model contract in Actuarial `mortality/models`. Planned Rust target: `src/mortality/models/custom_mortality_model.rs`. See pinned [Actuarial design](../../../ACTUARIAL-DESIGN.md) at source line 505. This is not an implemented target at the pin.

Exact planned placement: [pinned master](../../../ACTUARIAL-DESIGN.md) at source line 505; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Register qualified external bounded inputs; no executable custom biological techniques. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

Reconciliation rule: Custom imported result must be inert, versioned metadata with declared schema rather than executable model content.

# Integration

```text
Approved precomputed actuarial model outputs
   ↓
custom mortality model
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

File-specific proposed acceptance (NotRun): A synthetic descriptor lists schema V1 and aggregate scope S but missing approved source ID; retain descriptor and unknown qualification, with no executable evaluation.

See [D144-B](../../../ACTUARIAL-ACCEPTANCE-144.md#d144-b) (NotRun). Verify compatible exact mass and distinct absent versus qualified zero. Include one explicit violation of the file-level invariant and compare scoped outcomes.
