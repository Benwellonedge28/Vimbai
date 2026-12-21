# Ownership

This file owns the experience weighting contract in Actuarial `credibility`. Planned Rust target: `src/credibility/experience_weighting.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at pinned source line 788. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Use declared applicable historical vintages and weights. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

Use explicitly qualified, same-unit eligible exposures as weights rather than giving each aggregate row an equal vote. Return unqualified coverage when a required exposure is unresolved; do not shrink the denominator to the observed subset without a separate explicit qualified-partial outcome.

# Integration

```text
Qualified aggregate exposures and approved priors
   ↓
experience weighting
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

Distinguish MissingExposure from UndefinedWeightBasis (all declared qualified exposures are exactly zero); neither may become a qualified average.

# Serialization

Version boundary fields `cohort_ref`, `model_ref`, `exposure`, `weight`, `coverage`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

Primary family acceptance: [D144-A](../../ACTUARIAL-ACCEPTANCE-144.md#d144-a) (NotRun).

File-specific acceptance (NotRun): For disjoint approved experience aggregates with per-unit values USD10 and USD30 and eligible exposures 1 and 3 contract-years, expect USD25 per contract-year with coverage 4. Omit the second exposure and expect MissingExposure with the missing row identified, rather than returning USD10 as complete.

Related regression: See [D144-D](../../ACTUARIAL-ACCEPTANCE-144.md#d144-d) (NotRun). Remove one qualified observed cell or denominator and retain unresolved estimate rather than manufacture zero. Include one explicit violation of the file-level invariant and compare scoped outcomes.

All examples are synthetic aggregate financial calculations. No result authorizes coverage, initiates payment, or produces a ledger posting.
