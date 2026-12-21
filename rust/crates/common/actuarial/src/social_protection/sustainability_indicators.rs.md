# Ownership

This file owns the sustainability indicators contract in Actuarial `social_protection`. Planned Rust target: `src/social_protection/sustainability_indicators.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at pinned source line 902. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Report methodology and uncertainty, not policy approval. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

Publish an indicator only with named method, threshold convention, evidence status, and aligned covered periods; historical and projected financial measures remain distinguishable.

# Integration

```text
Authorized Public Finance aggregate inputs
   ↓
sustainability indicators
   ↓
Financial social protection projections
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid social protection records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by plan edition, actuarial valuation date and stable contribution or benefit basis. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use versioned approved aggregate plans and no custody, HR or recognition effects.

# Errors

Use typed BasisMismatch / MissingActual / UnsupportedMethod / CoverageIncomplete outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `program_ref`, `cohort_ref`, `period`, `currency`, `scenario`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): Using a supplied coverage-ratio method, USD0 actually recorded inflow divided by USD100 recorded outflow returns exact observed ratio zero. Missing inflow gives no ratio, and independently projected USD80 returns modelled 0.8 without replacing the observed result or certifying policy.

Shared acceptance context: See [D144-E](../../ACTUARIAL-ACCEPTANCE-144.md#d144-e) (NotRun). Contrast reported zero with missing, projected and actual status in pinned candidate and legacy results. Include one explicit violation of the file-level invariant and compare scoped outcomes.
