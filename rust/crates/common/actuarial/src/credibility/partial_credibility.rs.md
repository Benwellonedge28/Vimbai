# Ownership

This file owns the partial credibility contract in Actuarial `credibility`. Planned Rust target: `src/credibility/partial_credibility.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at pinned source line 783. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Preserve explicit complement and underlying approved expectation basis. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

Within a single approved scope and valuation date, blend compatible aggregate experience and prior values with an approved partial weight strictly between zero and one. Preserve both evidence references. No missing prior may be treated as zero or ignored.

# Integration

```text
Qualified aggregate exposures and approved priors
   ↓
partial credibility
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

Reject an absent prior as MissingPrior and a prior from another valuation revision as IncompatibleBasis; neither failure returns an estimate.

# Serialization

Version boundary fields `cohort_ref`, `model_ref`, `exposure`, `weight`, `coverage`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

Primary family acceptance: [D144-A](../../ACTUARIAL-ACCEPTANCE-144.md#d144-a) (NotRun).

File-specific acceptance (NotRun): For an approved 1/4 experience share, blend synthetic aggregate USD120 experience with USD80 prior on the same validated basis. Expect exact USD90 and both separate evidence references. Give the prior another valuation revision and expect IncompatibleBasis with no monetary result.

Related regression: See [D144-D](../../ACTUARIAL-ACCEPTANCE-144.md#d144-d) (NotRun). Remove one qualified observed cell or denominator and retain unresolved estimate rather than manufacture zero. Include one explicit violation of the file-level invariant and compare scoped outcomes.

All examples are synthetic aggregate financial calculations. No result authorizes coverage, initiates payment, or produces a ledger posting.
