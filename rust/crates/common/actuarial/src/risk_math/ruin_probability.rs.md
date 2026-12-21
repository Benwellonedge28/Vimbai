# Ownership

This file owns the ruin probability contract in Actuarial `risk_math`. Planned Rust target: `src/risk_math/ruin_probability.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at pinned source line 1006. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Use approved financial solvency scenario only; no institutional assurance. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

Use the approved scenario's solvency threshold, comparison operator, and horizon. A modelled capital shortfall is not an insolvency determination or permission to take action.

# Integration

```text
Authorized aggregate loss models
   ↓
ruin probability
   ↓
Actuarial portfolio risk values
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid risk math records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by qualified dataset, period, development stage and stable aggregate cell. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Protect approved aggregates and use bounded numeric resources, no independently inferred operational cause.

# Errors

Use typed MissingExposure / IncompatibleTriangle / Undefined / UnsupportedModel outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `risk_ref`, `model_rev`, `period`, `amount_currency`, `coverage`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): Under a synthetic strict capital-below-zero rule, assign terminal USD-10 mass 1/5, USD0 mass 3/10 and USD10 mass 1/2. Expect modeled probability 1/5 for that cutoff, not 1/2. Omitting the comparison operator leaves the result unresolved.

Shared acceptance context: See [D144-D](../../ACTUARIAL-ACCEPTANCE-144.md#d144-d) (NotRun). Remove one qualified observed cell or denominator and retain unresolved estimate rather than manufacture zero. Include one explicit violation of the file-level invariant and compare scoped outcomes.
