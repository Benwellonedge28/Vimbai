# Ownership

This file owns the post employment medical contract in Actuarial `employee_benefits`. Planned Rust target: `src/employee_benefits/post_employment_medical.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at pinned source line 869. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Use approved insured aggregate inputs; no clinical content. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

Use only approved aggregate plan-cost values by currency and coverage period; never ingest clinical details or infer individual eligibility. Never replace a missing period with zero; return CoverageIncomplete.

# Integration

```text
Qualified HR and benefit model inputs
   ↓
post employment medical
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

File-specific proposed acceptance (NotRun): Supply approved plan-cost rows USD30 and USD0 for quarters 1 and 2, with both evidence references. Return USD30 in covered costs and two covered quarters. Remove quarter 2 and retain USD30 as partial with a named coverage gap; do not report a complete annual or quarterly result.

Shared acceptance context: See [D144-E](../../ACTUARIAL-ACCEPTANCE-144.md#d144-e) (NotRun). Contrast reported zero with missing, projected and actual status in pinned candidate and legacy results. Include one explicit violation of the file-level invariant and compare scoped outcomes.
