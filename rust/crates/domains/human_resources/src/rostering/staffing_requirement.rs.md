<!-- Qualify staffing requirement in human resources rostering; planned design only, no implementation claimed. -->

# Ownership

This file owns staffing requirement administrative evidence, qualification and original identity links in human resources rostering.

# Does not own

This file does not own issuance of grants or identity credentials, HR decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative read/evidence qualification only. Schedule, actual capture, review and approved time are separate. Use exact duration and explicit local zone/offset for shift boundaries; preserve raw observations. Revisions after cutoff produce separately reviewed corrections, never rewrite completed payroll. Carry staffing requirement as an explicit scoped element of the rostering contract. Retain declared source and distinction between requested, approved, accepted and incomplete. Keep staffing requirement status separate from owner-confirmed effects.

# Integration

~~~text
Qualified scoped rostering source references
   ↓
Qualify staffing requirement in human resources rostering
   ↓
Authorized human resources rostering reviewer
~~~

# Scalability

Use scope-bound indexed pages against one recorded cut and clearly label incomplete staffing requirement evidence.

# Determinism

Freeze authoritative scope, effective and recorded dates, evidence version and original operation identity.

# Resource safety

Use safe Rust contracts with explicit budgets; check viewer purpose and redact protected details or foreign records.

# Errors

EvidenceMissing, ScopeConflict or outcome unknown leaves earlier staffing requirement evidence untouched; never promote to a pass.

# Serialization

Version `WorkerId`, `AssignmentId`, `ObservationId`, `TimeBasis`, `ZoneRef`, `ApprovedDuration`, `RuleEdition`, `Revision`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** At Rev176 D, prove exactly the staffing requirement input and qualification status. A worker scheduled for 8 hours records 7 approved hours. Payroll gets 7. If a later independently approved correction adds 1 hour after cutoff, it creates a separate adjustment request, not an edited payroll run.
