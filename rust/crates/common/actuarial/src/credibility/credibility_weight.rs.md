# Ownership

This file owns the credibility weight contract in Actuarial `credibility`. Planned Rust target: `src/credibility/credibility_weight.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at pinned source line 781. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Keep exact eligible [0,1] weight and cited basis. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

Accept an already-qualified exact dimensionless weight only within the closed interval [0, 1]. A valid zero records no experience contribution; it is not missing exposure. Do not clamp an out-of-range input.

# Integration

```text
Qualified aggregate exposures and approved priors
   ↓
credibility weight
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

Reject an out-of-range weight as InvalidWeight before emitting a qualified result; a missing approved basis is MissingExposure even when a numeric weight was provided.

# Serialization

Version boundary fields `cohort_ref`, `model_ref`, `exposure`, `weight`, `coverage`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

Primary family acceptance: [D144-A](../../ACTUARIAL-ACCEPTANCE-144.md#d144-a) (NotRun).

File-specific acceptance (NotRun): Supply weights 0, 1 and 5/4 with the same authorized aggregate basis. Return exact 0 and 1 with their original basis; 5/4 must yield InvalidWeight and no output. Remove the basis from the zero input and expect MissingExposure, not a valid zero.

Related regression: See [D144-D](../../ACTUARIAL-ACCEPTANCE-144.md#d144-d) (NotRun). Remove one qualified observed cell or denominator and retain unresolved estimate rather than manufacture zero. Include one explicit violation of the file-level invariant and compare scoped outcomes.

All examples are synthetic aggregate financial calculations. No result authorizes coverage, initiates payment, or produces a ledger posting.
