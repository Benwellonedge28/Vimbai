<!-- Qualify recruitment approval in human resources recruitment; planned design only, no implementation claimed. -->

# Ownership

This file owns recruitment approval administrative evidence, qualification and original identity links in human resources recruitment.

# Does not own

This file does not own issuance of grants or identity credentials, HR decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative read/evidence qualification only. Enforce exact opening digest and authorized role; this approves recruitment, not appointment. Keep recruitment approval status separate from owner-confirmed effects.

# Integration

~~~text
Qualified scoped recruitment source references
   ↓
Qualify recruitment approval in human resources recruitment
   ↓
Authorized human resources recruitment reviewer
~~~

# Scalability

Use scope-bound indexed pages against one recorded cut and clearly label incomplete recruitment approval evidence.

# Determinism

Freeze authoritative scope, effective and recorded dates, evidence version and original operation identity.

# Resource safety

Use safe Rust contracts with explicit budgets; check viewer purpose and redact protected details or foreign records.

# Errors

EvidenceMissing, ScopeConflict or outcome unknown leaves earlier recruitment approval evidence untouched; never promote to a pass.

# Serialization

Use versioned exact native values and canonical scope, evidence and revision links. Minimize disclosed information.

# Testing

**Proposed; NotRun.** Original per-file HD84-01: Approve a vacancy and receive a candidate application; no offer is accepted. Expected: Do not create an employee, grant access or register a payroll recipient. HD84-03 (NotRun): Accept employment offer A, then revise pay in offer B and reuse A's acceptance. Expected: Reject reuse; retain A's acceptance record and require separately qualified acceptance of B. At Rev176 B, prove exactly the recruitment approval input and qualification status. An offer is accepted before its start date; the application can advance but no active job, pay line or Book access is created. An unauthorized reviewer cannot see private references.
