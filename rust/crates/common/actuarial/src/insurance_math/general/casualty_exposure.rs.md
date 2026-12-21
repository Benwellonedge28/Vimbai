# Ownership

This file owns the casualty exposure contract in Actuarial `insurance_math/general`. Planned Rust target: `src/insurance_math/general/casualty_exposure.rs`. See pinned [Actuarial design](../../../ACTUARIAL-DESIGN.md) at pinned source line 639. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Store authorized aggregated insurer measures without attack or clinical details. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

Take only authorized insurer portfolio aggregates keyed by disjoint reporting basis and period; retain the category and unit. Overlapping cells may not be summed until the owner resolves coverage, and no individual, hazard or attack details belong in this record.

# Integration

```text
Externally aggregated civilian insurance records
   ↓
casualty exposure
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

File-specific proposed acceptance (NotRun): Supply disjoint aggregate insurer administrative exposures of 3 and 7 policy-years at revision R1 and receive 10 policy-years across both approved cells. Replay 7 under an overlapping coverage key and expect a typed overlap result with qualified total suppressed; return no claim or settlement decision.

Shared acceptance context: See [D144-C](../../../ACTUARIAL-ACCEPTANCE-144.md#d144-c) (NotRun). Compare contractual assumptions and mathematical outcomes independently of actual payment. Include one explicit violation of the file-level invariant and compare scoped outcomes.
