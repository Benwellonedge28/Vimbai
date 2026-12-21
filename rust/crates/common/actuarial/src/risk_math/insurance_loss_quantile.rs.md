# Ownership

This file owns the insurance loss quantile contract in Actuarial `risk_math`. Planned Rust target: `src/risk_math/insurance_loss_quantile.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at pinned source line 1004. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Require defined level, model and quantile convention. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

Require an explicit approved quantile convention and level. Use that convention at a discrete jump without rounding the requested level or switching to interpolation by default.

# Integration

```text
Authorized aggregate loss models
   ↓
insurance loss quantile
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

File-specific proposed acceptance (NotRun): Under the explicitly supplied least-loss-at-cumulative-mass convention, assign USD0 mass 3/4 and USD100 mass 1/4. At level 3/4 expect USD0; at 4/5 expect USD100. Provide no convention and expect a calculation refusal, not inferred linear interpolation.

Shared acceptance context: See [D144-D](../../ACTUARIAL-ACCEPTANCE-144.md#d144-d) (NotRun). Remove one qualified observed cell or denominator and retain unresolved estimate rather than manufacture zero. Include one explicit violation of the file-level invariant and compare scoped outcomes.
