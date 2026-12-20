<!-- Actuarial mortality projection reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the mortality projection reference contract in Actuarial `demography`. Planned Rust target: `src/demography/mortality_projection_reference.rs`. See pinned Actuarial design at source line 869. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Use a supplied approved actuarial table, no biological mechanism modelling. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

# Integration

~~~text
Externally approved demographic aggregate inputs
   ↓
Actuarial mortality projection reference contract
   ↓
Financial cohort projections
~~~

# Scalability

No semantic limit is imposed on valid demography records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved scope, cohort edition and stable aggregate input identity. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use only qualified aggregate inputs and bound memory, with no personal data ingestion or vague fitted defaults.

# Errors

Use typed InputMissing / ScopeMismatch / UnsupportedCohort / PrecisionUnsupported outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `cohort_ref`, `period`, `measure`, `scenario_ref`, `coverage`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** **Qualified aggregate assumptions and scope (NotRun).** Two externally approved synthetic exposure cohorts use identical display labels but distinct scope IDs and valuation dates. An assumption approved for one cannot qualify the other. Weighted aggregation retains the uncovered portion explicitly, never assigning a missing driver zero or normalizing by default. A user profile does not create actuarial approval, entitlement or access. Verify the mortality projection reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.
