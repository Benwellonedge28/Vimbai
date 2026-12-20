<!-- Actuarial asset cash flow reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the asset cash flow reference contract in Actuarial `asset_liability_math`. Planned Rust target: `src/asset_liability_math/asset_cash_flow_reference.rs`. See pinned Actuarial design at source line 1004. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Use approved dated, compatible asset flows and eligibility. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

# Integration

~~~text
Qualified asset and liability numerical inputs
   ↓
Actuarial asset cash flow reference contract
   ↓
Funding and liquidity projections
~~~

# Scalability

No semantic limit is imposed on valid asset liability math records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved schedule edition, qualified payment timing and numeric component identity. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use Common Money and Financial Math owners, bound eligible stream state and report incomplete coverage.

# Errors

Use typed InvalidBasis / UnitMismatch / CoverageMissing / PolicyUnsupported outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `scenario_ref`, `asset_ref`, `liability_ref`, `period`, `currency`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** **Coverage and contingent timing (NotRun).** A hypothetical qualified USD100 benefit at exactly 0.20 approved aggregate probability with unit discount factor gives USD20 expected value, not a claim approval, liability or cash receipt. Separately, for a USD120 eligible loss with a USD20 deductible and USD60 post-deductible covered limit under supplied synthetic terms, eligible mathematical coverage is USD60, before any real-world qualification. Explicit zero limit is zero, never unlimited. Verify the asset cash flow reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.
