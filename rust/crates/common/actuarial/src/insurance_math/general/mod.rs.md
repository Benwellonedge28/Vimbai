# Ownership

This file owns the insurance math / general module surface contract in Actuarial `insurance_math/general`. Planned Rust target: `src/insurance_math/general/mod.rs`. See pinned [Actuarial design](../../../ACTUARIAL-DESIGN.md) at pinned source line 637. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `agricultural_exposure`, `aviation_exposure`, `business_interruption`, `casualty_exposure`, `catastrophe_exposure`, `liability_exposure`, `marine_exposure`, `motor_exposure`, `property_exposure`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

The facade dispatches qualified administrative exposure records by an explicit approved financial category and basis. A category or currency mismatch must not silently route into a more general child.

# Integration

```text
Externally aggregated civilian insurance records
   ↓
insurance math / general module surface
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

File-specific proposed acceptance (NotRun): Given approved synthetic property exposure USD100 and reported liability exposure USD80 in separate package types, request property and get only its secured scope USD100. Relabel the liability record as property without matching category evidence and return a category mismatch.

Shared acceptance context: See [D144-C](../../../ACTUARIAL-ACCEPTANCE-144.md#d144-c) (NotRun). Compare contractual assumptions and mathematical outcomes independently of actual payment. Include one explicit violation of the file-level invariant and compare scoped outcomes.
