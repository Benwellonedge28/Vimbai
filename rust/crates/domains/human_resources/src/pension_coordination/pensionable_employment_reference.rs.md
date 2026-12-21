<!-- Qualify pensionable employment reference in human resources pension coordination; planned design only, no implementation claimed. -->

# Ownership

This file owns pensionable employment reference administrative evidence status, stable source links and retained decisions in human resources pension coordination.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Separation of eligibility, enrolment decision, effective coverage, payroll deduction and independent provider receipt. Prevent duplicate overlaps without preventing legitimate non-overlapping re-enrolment. Limit dependant/beneficiary evidence to need-to-know. For pensionable employment reference, verify active plan, covered participant, exact validity and minimum disclosure. Eligibility or deduction alone cannot establish coverage or provider receipt. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped pension coordination source references
   ↓
Qualify pensionable employment reference in human resources pension coordination
   ↓
Authorized human resources pension coordination reviewer
~~~

# Scalability

Page by the stable pensionable employment reference identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior pensionable employment reference readback state unchanged. Never infer a pass.

# Serialization

Version `WorkerId`, `PlanId`, `EligibilityEdition`, `EnrollmentRef`, `EffectivePeriod`, `ProviderReceipt`, `RestrictedRef`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** At Rev176 F, verify the exact pensionable employment reference evidence and independent status. One eligible worker enrolls for January; a duplicate overlapping request is rejected, a later non-overlapping enrolment is allowed. Deduction does not prove coverage or fund receipt.
