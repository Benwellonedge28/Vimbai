# Ownership

This file owns the death in service contract in Actuarial `employee_benefits`. Planned Rust target: `src/employee_benefits/death_in_service.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at pinned source line 873. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Consume externally approved aggregate contingent benefit data only. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

Accept only externally approved aggregate benefit amounts and supplied valuation eligibility, labelled as a financial projection. Do not infer causes, outcomes for an individual, or payment. Incompatible approval scope is BasisMismatch.

# Integration

```text
Qualified HR and benefit model inputs
   ↓
death in service
   ↓
Actuarial benefit estimates
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid employee benefits records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by plan edition, actuarial valuation date and stable contribution or benefit basis. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use versioned approved aggregate plans and no custody, HR or recognition effects.

# Errors

Use typed BasisMismatch / MissingActual / UnsupportedMethod / CoverageIncomplete outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `benefit_ref`, `cohort_ref`, `period`, `amount_currency`, `basis`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): Feed approved aggregate contingent USD25 for valuation V1 and scope C1, plus USD25 from C2. Only the authorized C1 projection is present. Change the C1 input to lack matching approval; do not return a qualified USD25, an individual outcome, or a payment record.

Shared acceptance context: See [D144-E](../../ACTUARIAL-ACCEPTANCE-144.md#d144-e) (NotRun). Contrast reported zero with missing, projected and actual status in pinned candidate and legacy results. Include one explicit violation of the file-level invariant and compare scoped outcomes.
