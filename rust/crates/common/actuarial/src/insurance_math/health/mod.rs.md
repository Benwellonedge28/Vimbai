# Ownership

This file owns the insurance math / health module surface contract in Actuarial `insurance_math/health`. Planned Rust target: `src/insurance_math/health/mod.rs`. See pinned [Actuarial design](../../../ACTUARIAL-DESIGN.md) at pinned source line 649. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `critical_illness`, `disability_benefits`, `health_cost_projection`, `hospital_benefits`, `long_term_care`, `medical_benefits`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

The facade exposes preaggregated insurer financial calculations only, with exact approved category and period; it cannot process health records, forecast biology, or decide a claim.

# Integration

```text
Externally approved aggregate insured benefits
   ↓
insurance math / health module surface
   ↓
Financial benefit math only
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid insurance math/health records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved schedule edition, qualified payment timing and numeric component identity. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use Common Money and Financial Math owners, bound eligible stream state and report incomplete coverage.

# Errors

Use typed InvalidBasis / UnitMismatch / CoverageMissing / PolicyUnsupported outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `benefit_ref`, `scope`, `period`, `amount_currency`, `basis`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): For an authorized benefit-plan aggregate record paid outlay USD30 under P1, a compatible child may return a financial statistic for P1. Remove period approval or add a person-level identifier and refuse qualification without returning or logging that identifier.

Shared acceptance context: See [D144-C](../../../ACTUARIAL-ACCEPTANCE-144.md#d144-c) (NotRun). Compare contractual assumptions and mathematical outcomes independently of actual payment. Include one explicit violation of the file-level invariant and compare scoped outcomes.
