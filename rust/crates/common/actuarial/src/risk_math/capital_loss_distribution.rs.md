# Ownership

This file owns the capital loss distribution contract in Actuarial `risk_math`. Planned Rust target: `src/risk_math/capital_loss_distribution.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at pinned source line 1007. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Use externally approved insured capital loss distribution and define scope. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

Require covered, uniquely identified scenarios using one approved capital basis, valuation interval, loss orientation and currency. A zero-loss scenario counts toward coverage; missing mass does not qualify the distribution.

# Integration

```text
Authorized aggregate loss models
   ↓
capital loss distribution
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

File-specific proposed acceptance (NotRun): For a synthetic approved USD distribution, carry probability 3/4 at USD0 and 1/4 at USD80; expect mass 1 and unchanged exact weights. Remove the zero-loss scenario and expect coverage of 1/4 with no qualified distribution, not a reweighted USD80 point mass.

Shared acceptance context: See [D144-D](../../ACTUARIAL-ACCEPTANCE-144.md#d144-d) (NotRun). Remove one qualified observed cell or denominator and retain unresolved estimate rather than manufacture zero. Include one explicit violation of the file-level invariant and compare scoped outcomes.
