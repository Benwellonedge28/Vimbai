<!-- Actuarial benefit trigger contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the benefit trigger contract in Actuarial `insurance_math`. Planned Rust target: `src/insurance_math/benefit_trigger.rs`. See pinned Actuarial design at source line 609. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Use independently supplied confirmed or modelled trigger, clearly labeled. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

# Integration

~~~text
Qualified Insurance owner facts
   ↓
Actuarial benefit trigger contract
   ↓
Pure contract-related arithmetic
~~~

# Scalability

No semantic limit is imposed on valid insurance math records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved schedule edition, qualified payment timing and numeric component identity. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use Common Money and Financial Math owners, bound eligible stream state and report incomplete coverage.

# Errors

Use typed InvalidBasis / UnitMismatch / CoverageMissing / PolicyUnsupported outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `contract_ref`, `coverage_ref`, `period`, `measure`, `status`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** **Coverage and contingent timing (NotRun).** A hypothetical qualified USD100 benefit at exactly 0.20 approved aggregate probability with unit discount factor gives USD20 expected value, not a claim approval, liability or cash receipt. Separately, for a USD120 eligible loss with a USD20 deductible and USD60 post-deductible covered limit under supplied synthetic terms, eligible mathematical coverage is USD60, before any real-world qualification. Explicit zero limit is zero, never unlimited. Verify the benefit trigger result tracks its own scoped evidence; an unavailable owner result stays unresolved.
