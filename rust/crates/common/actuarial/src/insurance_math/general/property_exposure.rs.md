# Ownership

This file owns the property exposure contract in Actuarial `insurance_math/general`. Planned Rust target: `src/insurance_math/general/property_exposure.rs`. See pinned [Actuarial design](../../../ACTUARIAL-DESIGN.md) at pinned source line 638. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Use independently valued insured sums and dates, not physical attack information. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

Use approved insured values from a single compatible currency and valuation basis and explicit category scope. Exclude noneligible or duplicate exposures with evidence; never silently convert currencies, infer physical scenarios, or approve coverage.

# Integration

```text
Externally aggregated civilian insurance records
   ↓
property exposure
   ↓
Exposure arithmetic only
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid insurance math/general records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved schedule edition, qualified payment timing and numeric component identity. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use Common Money and Financial Math owners, bound eligible stream state and report incomplete coverage.

# Errors

Use typed InvalidBasis / UnitMismatch / CoverageMissing / PolicyUnsupported outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `cohort_ref`, `measure`, `period`, `unit`, `coverage`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): At valuation V3, feed distinct approved USD100 and USD50 insured-value cells plus a retransmission of the USD100 cell. Return exact USD150 for those two identifiers, not USD250. Supply the second cell from stale V2 and mark coverage incomplete rather than treating it as current.

Shared acceptance context: See [D144-C](../../../ACTUARIAL-ACCEPTANCE-144.md#d144-c) (NotRun). Compare contractual assumptions and mathematical outcomes independently of actual payment. Include one explicit violation of the file-level invariant and compare scoped outcomes.
