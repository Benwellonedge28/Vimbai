<!-- Limited Fluctuation completeness evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the limited fluctuation contract in Actuarial `credibility`. The pinned owner design declares `src/credibility/limited_fluctuation.rs` at line 784.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Reference qualified aggregate deviation threshold and method. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

# Integration

~~~text
Qualified aggregate exposures and approved priors
   ↓
Limited Fluctuation completeness evidence
   ↓
Actuarial credibility outputs
~~~

# Scalability

No semantic limit is imposed on valid credibility records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by qualified dataset, period, development stage and stable aggregate cell. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Protect approved aggregates and use bounded numeric resources, no independently inferred operational cause.

# Errors

Use typed MissingExposure / IncompatibleTriangle / Undefined / UnsupportedModel outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `cohort_ref`, `model_ref`, `exposure`, `weight`, `coverage`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Claims triangle and exact conservation (NotRun). With old cohort eligible cumulative reported values USD100 then USD125, a qualified link ratio is 1.25 for that cohort. A newer origin lacks an observed development cell; do not use zero or claim it has matured. Split a compatible synthetic USD100 modelled loss into USD30 ceded and USD70 retained under approved assumptions. This says nothing about whether USD30 was accepted or received. For this typed boundary: Compare a complete local synthetic observation with a second observation missing its required owner basis. Keep the original observed values for `cohort_ref`, `model_ref`, `coverage` distinct from the unqualified observation; do not flatten the difference to one success/default. Use a local synthetic fixture; observe no source writes.
