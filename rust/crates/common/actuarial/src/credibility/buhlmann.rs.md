# Ownership

This file owns the buhlmann contract in Actuarial `credibility`. Planned Rust target: `src/credibility/buhlmann.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at pinned source line 785. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Pin approved variance components with exact exposure convention. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

Accept only an approved variance-component pair bound to the balanced exposure convention and valuation revision. Preserve an explicit zero between-risk variance as an observed model input; never treat it as missing or replace it with a positive default. If the supplied approved method cannot produce a result for that boundary, return its documented typed outcome.

# Integration

```text
Qualified aggregate exposures and approved priors
   ↓
buhlmann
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

Report MissingVarianceComponent for a missing component and IncompatibleExposure for unequal exposures in the balanced input. Preserve the submitted evidence in either case.

# Serialization

Version boundary fields `cohort_ref`, `model_ref`, `exposure`, `weight`, `coverage`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

Primary family acceptance: [D144-A](../../ACTUARIAL-ACCEPTANCE-144.md#d144-a) (NotRun).

File-specific acceptance (NotRun): Supply two qualified synthetic experience groups with the same scope and valuation revision, each with 10 contract-years, and an approved variance pair. Compare the result and model revision to the approved balanced-method reference. Change one exposure to 12 contract-years and assert IncompatibleExposure, not silent method switching. Removing a variance component must independently yield MissingVarianceComponent.

Related regression: See [D144-D](../../ACTUARIAL-ACCEPTANCE-144.md#d144-d) (NotRun). Remove one qualified observed cell or denominator and retain unresolved estimate rather than manufacture zero. Include one explicit violation of the file-level invariant and compare scoped outcomes.

All examples are synthetic aggregate financial calculations. No result authorizes coverage, initiates payment, or produces a ledger posting.
