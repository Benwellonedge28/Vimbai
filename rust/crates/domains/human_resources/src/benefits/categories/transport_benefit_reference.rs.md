<!-- Qualify transport benefit reference in human resources benefits / categories; planned design only, no implementation claimed. -->

# Ownership

This file owns transport benefit reference administrative evidence, qualification and original identity links in human resources benefits / categories.

# Does not own

This file does not own issuance of grants or identity credentials, HR decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative read/evidence qualification only. Separation of eligibility, enrolment decision, effective coverage, payroll deduction and independent provider receipt. Prevent duplicate overlaps without preventing legitimate non-overlapping re-enrolment. Limit dependant/beneficiary evidence to need-to-know. For transport benefit reference, verify active plan, covered participant, exact validity and minimum disclosure. Eligibility or deduction alone cannot establish coverage or provider receipt. Keep transport benefit reference status separate from owner-confirmed effects.

# Integration

~~~text
Qualified scoped benefits / categories source references
   ↓
Qualify transport benefit reference in human resources benefits / categories
   ↓
Authorized human resources benefits / categories reviewer
~~~

# Scalability

Use scope-bound indexed pages against one recorded cut and clearly label incomplete transport benefit reference evidence.

# Determinism

Freeze authoritative scope, effective and recorded dates, evidence version and original operation identity.

# Resource safety

Use safe Rust contracts with explicit budgets; check viewer purpose and redact protected details or foreign records.

# Errors

EvidenceMissing, ScopeConflict or outcome unknown leaves earlier transport benefit reference evidence untouched; never promote to a pass.

# Serialization

Version `WorkerId`, `PlanId`, `EligibilityEdition`, `EnrollmentRef`, `EffectivePeriod`, `ProviderReceipt`, `RestrictedRef`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** At Rev176 F, prove exactly the transport benefit reference input and qualification status. One eligible worker enrolls for January; a duplicate overlapping request is rejected, a later non-overlapping enrolment is allowed. Deduction does not prove coverage or fund receipt.
