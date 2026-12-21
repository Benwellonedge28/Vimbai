# Ownership

This file owns the buhlmann straub contract in Actuarial `credibility`. Planned Rust target: `src/credibility/buhlmann_straub.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at pinned source line 786. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Use eligible heterogeneous exposure weights without missing defaults. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

Preserve each row’s explicitly approved unequal eligible exposure and its association to the observed aggregate loss. Require one compatible exposure unit and keep uncovered rows separate; do not replace unequal exposure by count of rows.

# Integration

```text
Qualified aggregate exposures and approved priors
   ↓
buhlmann straub
   ↓
Actuarial credibility outputs
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid credibility records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by qualified dataset, period, development stage and stable aggregate cell. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Protect approved aggregates and use bounded numeric resources, no independently inferred operational cause.

# Errors

Use typed MissingExposure / IncompatibleTriangle / Undefined / UnsupportedModel outcomes. Preserve original inputs and report error or qualified approximate results separately.

Return MissingExposure for a row that lacks declared exposure and IncompatibleExposure for incompatible units without explicit authorized conversion. Neither emits a qualified adjusted estimate.

# Serialization

Version boundary fields `cohort_ref`, `model_ref`, `exposure`, `weight`, `coverage`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

Primary family acceptance: [D144-A](../../ACTUARIAL-ACCEPTANCE-144.md#d144-a) (NotRun).

File-specific acceptance (NotRun): Supply two distinct synthetic aggregate observations at USD10 and USD30 per contract-year, with eligible exposures of 1 and 3 contract-years. Assert the prepared experience statistic is exact USD25 per contract-year before applying the approved variance model. Reverse row order without changing that statistic or the qualified sources; replace the second exposure with missing and assert MissingExposure rather than a USD10 result.

Related regression: See [D144-D](../../ACTUARIAL-ACCEPTANCE-144.md#d144-d) (NotRun). Remove one qualified observed cell or denominator and retain unresolved estimate rather than manufacture zero. Include one explicit violation of the file-level invariant and compare scoped outcomes.

All examples are synthetic aggregate financial calculations. No result authorizes coverage, initiates payment, or produces a ledger posting.
