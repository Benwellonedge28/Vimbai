# Ownership

This file owns the long service award contract in Actuarial `employee_benefits`. Planned Rust target: `src/employee_benefits/long_service_award.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at pinned source line 868. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Separate awarded status from estimated eligible amounts. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

Represent estimated and awarded as separate states; an award status requires matching external award evidence for that plan, cohort and effective period. A mismatch is BasisMismatch and does not upgrade the estimate.

# Integration

```text
Qualified HR and benefit model inputs
   ↓
long service award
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

File-specific proposed acceptance (NotRun): Supply USD150 of projected awards for cohort C1, with a confirmed USD150 award for C2. C1 remains estimated with no award or posting receipt. Substitute a matching authorized award for C1 and return the award reference without treating it as settlement.

Shared acceptance context: See [D144-E](../../ACTUARIAL-ACCEPTANCE-144.md#d144-e) (NotRun). Contrast reported zero with missing, projected and actual status in pinned candidate and legacy results. Include one explicit violation of the file-level invariant and compare scoped outcomes.
