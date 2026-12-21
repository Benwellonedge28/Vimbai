# Ownership

This file owns the mortality projection contract in Actuarial `mortality`. Planned Rust target: `src/mortality/mortality_projection.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at pinned source line 492. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Consume approved table for contingent financial modeling only, not disease or biological forecasting. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

Accept only externally approved aggregate financial payout probabilities for compatible contractual basis; never derive or predict a person's outcome or a disease process.

# Integration

```text
Approved aggregate actuarial observations
   ↓
mortality projection
   ↓
Financial mortality table consumers
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid mortality records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved table edition, cohort interval and exact state identity. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use supplied approved aggregate actuarial parameters, no individual or mechanistic inference.

# Errors

Use typed TableMissing / InvalidProbability / CoverageMissing / UnsupportedTransition outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `table_ref`, `cohort_ref`, `period`, `measure`, `coverage`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): At fixed synthetic USD80 modeled benefit and owner-prepared aggregate weight 1/4, expect USD20 tagged projected. Remove the compatible table approval and require no qualified amount, not payment or actuarial event inference.

Shared acceptance context: See [D144-B](../../ACTUARIAL-ACCEPTANCE-144.md#d144-b) (NotRun). Verify compatible exact mass and distinct absent versus qualified zero. Include one explicit violation of the file-level invariant and compare scoped outcomes.
