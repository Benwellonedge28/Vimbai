<!-- Qualify offer decline in human resources appointments; planned design only, no implementation claimed. -->

# Ownership

This file owns offer decline administrative evidence, qualification and original identity links in human resources appointments.

# Does not own

This file does not own issuance of grants or identity credentials, HR decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative read/evidence qualification only. Keep human decision trace and protected rationale separate without unrelated future processing. Keep offer decline status separate from owner-confirmed effects.

# Integration

~~~text
Qualified scoped appointments source references
   ↓
Qualify offer decline in human resources appointments
   ↓
Authorized human resources appointments reviewer
~~~

# Scalability

Use scope-bound indexed pages against one recorded cut and clearly label incomplete offer decline evidence.

# Determinism

Freeze authoritative scope, effective and recorded dates, evidence version and original operation identity.

# Resource safety

Use safe Rust contracts with explicit budgets; check viewer purpose and redact protected details or foreign records.

# Errors

EvidenceMissing, ScopeConflict or outcome unknown leaves earlier offer decline evidence untouched; never promote to a pass.

# Serialization

Use versioned exact native values and canonical scope, evidence and revision links. Minimize disclosed information.

# Testing

**Proposed; NotRun.** Original per-file HD84-01: Approve a vacancy and receive a candidate application; no offer is accepted. Expected: Do not create an employee, grant access or register a payroll recipient. HD84-02 (NotRun): Candidate withdraws consent before a pending document disclosure. Expected: Block new disclosure and processing outside separately evidenced retention obligations; preserve minimal audit facts. At Rev176 A, prove exactly the offer decline input and qualification status. Two workers with the same display name in different Books remain distinct. A reassignment uses a new effective interval without modifying prior department or job history.
