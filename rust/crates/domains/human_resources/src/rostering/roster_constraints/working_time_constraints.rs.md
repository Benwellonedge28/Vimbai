<!-- Qualify working time constraints in human resources rostering / roster constraints; planned design only, no implementation claimed. -->

# Ownership

This file owns working time constraints administrative evidence, qualification and original identity links in human resources rostering / roster constraints.

# Does not own

This file does not own issuance of grants or identity credentials, HR decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative read/evidence qualification only. Schedule, actual capture, review and approved time are separate. Use exact duration and explicit local zone/offset for shift boundaries; preserve raw observations. Revisions after cutoff produce separately reviewed corrections, never rewrite completed payroll. Carry working time constraints as an explicit scoped element of the rostering / roster constraints contract. Retain declared source and distinction between requested, approved, accepted and incomplete. Keep working time constraints status separate from owner-confirmed effects.

# Integration

~~~text
Qualified scoped rostering / roster constraints source references
   ↓
Qualify working time constraints in human resources rostering / roster constraints
   ↓
Authorized human resources rostering / roster constraints reviewer
~~~

# Scalability

Use scope-bound indexed pages against one recorded cut and clearly label incomplete working time constraints evidence.

# Determinism

Freeze authoritative scope, effective and recorded dates, evidence version and original operation identity.

# Resource safety

Use safe Rust contracts with explicit budgets; check viewer purpose and redact protected details or foreign records.

# Errors

EvidenceMissing, ScopeConflict or outcome unknown leaves earlier working time constraints evidence untouched; never promote to a pass.

# Serialization

Version `WorkerId`, `AssignmentId`, `ObservationId`, `TimeBasis`, `ZoneRef`, `ApprovedDuration`, `RuleEdition`, `Revision`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** At Rev176 D, prove exactly the working time constraints input and qualification status. A worker scheduled for 8 hours records 7 approved hours. Payroll gets 7. If a later independently approved correction adds 1 hour after cutoff, it creates a separate adjustment request, not an edited payroll run.
