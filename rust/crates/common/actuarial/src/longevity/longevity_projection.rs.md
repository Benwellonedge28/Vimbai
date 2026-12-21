# Ownership

This file owns the longevity projection contract in Actuarial `longevity`. Planned Rust target: `src/longevity/longevity_projection.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at pinned source line 532. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Apply eligible supplied scenario expected financial payments, no medical projections. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

Project supported synthetic financial benefits using adopted owner-supplied factors, with exact period amounts and qualified coverage. Do not produce population predictions or individualized results.

# Integration

```text
Approved aggregate actuarial tables
   ↓
longevity projection
   ↓
Contingent valuation inputs
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid longevity records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved table edition, cohort interval and exact state identity. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use supplied approved aggregate actuarial parameters, no individual or mechanistic inference.

# Errors

Use typed TableMissing / InvalidProbability / CoverageMissing / UnsupportedTransition outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `table_ref`, `scenario_ref`, `cohort_ref`, `period`, `factor`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): For planned USD50 per period, apply eligible owner-supplied factor 4/5 at P1 and 3/5 at P2, producing modeled USD40 and USD30. Remove P2 approval and return P1 only as explicitly partial with no complete aggregate.

Shared acceptance context: See [D144-B](../../ACTUARIAL-ACCEPTANCE-144.md#d144-b) (NotRun). Verify compatible exact mass and distinct absent versus qualified zero. Include one explicit violation of the file-level invariant and compare scoped outcomes.
