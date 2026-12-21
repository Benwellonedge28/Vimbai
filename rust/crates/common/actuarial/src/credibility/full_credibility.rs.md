# Ownership

This file owns the full credibility contract in Actuarial `credibility`. Planned Rust target: `src/credibility/full_credibility.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at pinned source line 782. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Use approved benchmark criterion, not assumed complete coverage. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

Classify full credibility only against a positive, explicitly supplied, same-unit exposure threshold from the approved method and valuation revision. An equal eligible exposure qualifies; a shortfall never becomes full through output rounding.

# Integration

```text
Qualified aggregate exposures and approved priors
   ↓
full credibility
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

Return IncompatibleExposure when threshold and observed exposure units, scope, or period differ; an absent threshold is MissingThreshold, not zero.

# Serialization

Version boundary fields `cohort_ref`, `model_ref`, `exposure`, `weight`, `coverage`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

Primary family acceptance: [D144-A](../../ACTUARIAL-ACCEPTANCE-144.md#d144-a) (NotRun).

File-specific acceptance (NotRun): With an approved minimum of 100 contract-years, classify exactly 100 as full and 99.99 as not full, using exact values before display rounding. Replace the threshold with 100 contract-months and no authorized unit conversion and expect IncompatibleExposure.

Related regression: See [D144-D](../../ACTUARIAL-ACCEPTANCE-144.md#d144-d) (NotRun). Remove one qualified observed cell or denominator and retain unresolved estimate rather than manufacture zero. Include one explicit violation of the file-level invariant and compare scoped outcomes.

All examples are synthetic aggregate financial calculations. No result authorizes coverage, initiates payment, or produces a ledger posting.
