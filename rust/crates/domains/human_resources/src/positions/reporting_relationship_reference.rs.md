<!-- Qualify reporting relationship reference in human resources positions; planned design only, no implementation claimed. -->

# Ownership

This file owns reporting relationship reference administrative evidence, qualification and original identity links in human resources positions.

# Does not own

This file does not own issuance of grants or identity credentials, HR decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative read/evidence qualification only. Separate person, employment relationship, assignment, position and department IDs. Renaming or replacing an assignment preserves historical records. A workforce record does not create a login, permission, standing contract or payroll result. Reporting relationship reference retains original owner, source revision and outcome state; evidence from another worker, employer, assignment or benefit interval cannot substitute. Keep reporting relationship reference status separate from owner-confirmed effects.

# Integration

~~~text
Qualified scoped positions source references
   ↓
Qualify reporting relationship reference in human resources positions
   ↓
Authorized human resources positions reviewer
~~~

# Scalability

Use scope-bound indexed pages against one recorded cut and clearly label incomplete reporting relationship reference evidence.

# Determinism

Freeze authoritative scope, effective and recorded dates, evidence version and original operation identity.

# Resource safety

Use safe Rust contracts with explicit budgets; check viewer purpose and redact protected details or foreign records.

# Errors

EvidenceMissing, ScopeConflict or outcome unknown leaves earlier reporting relationship reference evidence untouched; never promote to a pass.

# Serialization

Version `TenantId`, `WorkerId`, `EmploymentId`, `AssignmentId`, `EffectivePeriod`, `PositionRef`, `DecisionRef`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** At Rev176 A, prove exactly the reporting relationship reference input and qualification status. Two workers with the same display name in different Books remain distinct. A reassignment uses a new effective interval without modifying prior department or job history.
