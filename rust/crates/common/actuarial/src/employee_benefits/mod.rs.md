# Ownership

This file owns the employee benefits module surface contract in Actuarial `employee_benefits`. Planned Rust target: `src/employee_benefits/mod.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at pinned source line 867. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `benefit_validation`, `death_in_service`, `deferred_compensation`, `disability_obligation`, `gratuity_projection`, `long_service_award`, `long_term_leave_projection`, `post_employment_medical`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

The facade exposes only declared employee-benefit financial calculation contracts and their aggregate scope; it must not turn validation success into benefit award, payroll action, or an Accounting obligation.

# Integration

```text
Qualified HR and benefit model inputs
   ↓
employee benefits module surface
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

File-specific proposed acceptance (NotRun): Route an approved synthetic long-service aggregate projection USD40 through its declared financial child and retain projected status. Submit the same result to the facade as proof of awarded USD40 and require no award or journal receipt.

Shared acceptance context: See [D144-E](../../ACTUARIAL-ACCEPTANCE-144.md#d144-e) (NotRun). Contrast reported zero with missing, projected and actual status in pinned candidate and legacy results. Include one explicit violation of the file-level invariant and compare scoped outcomes.
