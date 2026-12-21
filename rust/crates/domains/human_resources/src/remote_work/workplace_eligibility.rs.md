<!-- Qualify workplace eligibility in human resources remote work; planned design only, no implementation claimed. -->

# Ownership

This file owns workplace eligibility administrative evidence status, stable source links and retained decisions in human resources remote work.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Schedule, actual capture, review and approved time are separate. Use exact duration and explicit local zone/offset for shift boundaries; preserve raw observations. Revisions after cutoff produce separately reviewed corrections, never rewrite completed payroll. Qualify workplace eligibility using independently authorized reviewer, scope, reason and expected revision. Any pending or unsupported decision remains inert. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped remote work source references
   ↓
Qualify workplace eligibility in human resources remote work
   ↓
Authorized human resources remote work reviewer
~~~

# Scalability

Page by the stable workplace eligibility identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior workplace eligibility readback state unchanged. Never infer a pass.

# Serialization

Version `WorkerId`, `AssignmentId`, `ObservationId`, `TimeBasis`, `ZoneRef`, `ApprovedDuration`, `RuleEdition`, `Revision`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** At Rev176 D, verify the exact workplace eligibility evidence and independent status. A worker scheduled for 8 hours records 7 approved hours. Payroll gets 7. If a later independently approved correction adds 1 hour after cutoff, it creates a separate adjustment request, not an edited payroll run.
