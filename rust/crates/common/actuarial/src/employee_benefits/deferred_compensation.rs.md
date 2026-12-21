# Ownership

This file owns the deferred compensation contract in Actuarial `employee_benefits`. Planned Rust target: `src/employee_benefits/deferred_compensation.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at pinned source line 871. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Keep qualified payout horizon and terms independent of obligations. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

Keep schedule inputs and dates from the approved terms revision. Report an exact due-period projection and retain the source amount; no schedule projection proves an obligation was recognized or paid. Stale terms are BasisMismatch.

# Integration

```text
Qualified HR and benefit model inputs
   ↓
deferred compensation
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

File-specific proposed acceptance (NotRun): At the valuation date, terms revision 2 splits synthetic USD120 into USD40 due in year 1 and USD80 due in year 2. Return those buckets and no recognized obligation. Separately offer revision 1 with the same total but USD60 per year and require BasisMismatch when revision 2 was explicitly requested.

Shared acceptance context: See [D144-E](../../ACTUARIAL-ACCEPTANCE-144.md#d144-e) (NotRun). Contrast reported zero with missing, projected and actual status in pinned candidate and legacy results. Include one explicit violation of the file-level invariant and compare scoped outcomes.
