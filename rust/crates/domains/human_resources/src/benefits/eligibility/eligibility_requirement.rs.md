<!-- Qualify eligibility requirement in human resources benefits / eligibility; planned design only, no implementation claimed. -->

# Ownership

This file owns eligibility requirement administrative evidence, qualification and original identity links in human resources benefits / eligibility.

# Does not own

This file does not own issuance of grants or identity credentials, HR decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative read/evidence qualification only. Separation of eligibility, enrolment decision, effective coverage, payroll deduction and independent provider receipt. Prevent duplicate overlaps without preventing legitimate non-overlapping re-enrolment. Limit dependant/beneficiary evidence to need-to-know. Qualify eligibility requirement using independently authorized reviewer, scope, reason and expected revision. Any pending or unsupported decision remains inert. Keep eligibility requirement status separate from owner-confirmed effects.

# Integration

~~~text
Qualified scoped benefits / eligibility source references
   ↓
Qualify eligibility requirement in human resources benefits / eligibility
   ↓
Authorized human resources benefits / eligibility reviewer
~~~

# Scalability

Use scope-bound indexed pages against one recorded cut and clearly label incomplete eligibility requirement evidence.

# Determinism

Freeze authoritative scope, effective and recorded dates, evidence version and original operation identity.

# Resource safety

Use safe Rust contracts with explicit budgets; check viewer purpose and redact protected details or foreign records.

# Errors

EvidenceMissing, ScopeConflict or outcome unknown leaves earlier eligibility requirement evidence untouched; never promote to a pass.

# Serialization

Version `WorkerId`, `PlanId`, `EligibilityEdition`, `EnrollmentRef`, `EffectivePeriod`, `ProviderReceipt`, `RestrictedRef`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** At Rev176 F, prove exactly the eligibility requirement input and qualification status. One eligible worker enrolls for January; a duplicate overlapping request is rejected, a later non-overlapping enrolment is allowed. Deduction does not prove coverage or fund receipt.
