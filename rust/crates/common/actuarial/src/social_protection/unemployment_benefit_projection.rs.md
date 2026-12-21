<!-- Actuarial unemployment benefit projection contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the unemployment benefit projection contract in Actuarial `social_protection`. Planned Rust target: `src/social_protection/unemployment_benefit_projection.rs`. See pinned Actuarial design at source line 885. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Keep authorized hypothetical volumes and actual benefits independent. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

# Integration

~~~text
Authorized Public Finance aggregate inputs
   ↓
Actuarial unemployment benefit projection contract
   ↓
Financial social protection projections
~~~

# Scalability

No semantic limit is imposed on valid social protection records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by plan edition, actuarial valuation date and stable contribution or benefit basis. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use versioned approved aggregate plans and no custody, HR or recognition effects.

# Errors

Use typed BasisMismatch / MissingActual / UnsupportedMethod / CoverageIncomplete outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `program_ref`, `cohort_ref`, `period`, `currency`, `scenario`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** **Pension legacy and projection (NotRun).** Preserve the existing Group Accounting calculator's legacy interpretation of reported zero actual return by substituting expected return at that boundary only. In the new qualified input, actual USD0 remains observed zero, with missing separately unqualified. A synthetic projected plan asset USD80 and obligation USD100 may give funding ratio 0.8 only when basis and date agree; ratio is not a compliance finding or posted deficit. Verify the unemployment benefit projection result tracks its own scoped evidence; an unavailable owner result stays unresolved.
