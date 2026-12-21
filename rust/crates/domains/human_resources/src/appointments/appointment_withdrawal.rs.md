<!-- Qualify appointment withdrawal in human resources appointments; planned design only, no implementation claimed. -->

# Ownership

This file owns appointment withdrawal administrative evidence, qualification and original identity links in human resources appointments.

# Does not own

This file does not own issuance of grants or identity credentials, HR decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative read/evidence qualification only. Withdraw pending offer prospectively and preserve independent evidence of prior acceptance. Keep appointment withdrawal status separate from owner-confirmed effects.

# Integration

~~~text
Qualified scoped appointments source references
   ↓
Qualify appointment withdrawal in human resources appointments
   ↓
Authorized human resources appointments reviewer
~~~

# Scalability

Use scope-bound indexed pages against one recorded cut and clearly label incomplete appointment withdrawal evidence.

# Determinism

Freeze authoritative scope, effective and recorded dates, evidence version and original operation identity.

# Resource safety

Use safe Rust contracts with explicit budgets; check viewer purpose and redact protected details or foreign records.

# Errors

EvidenceMissing, ScopeConflict or outcome unknown leaves earlier appointment withdrawal evidence untouched; never promote to a pass.

# Serialization

Use versioned exact native values and canonical scope, evidence and revision links. Minimize disclosed information.

# Testing

**Proposed; NotRun.** Original per-file HD84-02: Candidate withdraws consent before a pending document disclosure. Expected: Block new disclosure and processing outside separately evidenced retention obligations; preserve minimal audit facts. HD84-03 (NotRun): Accept employment offer A, then revise pay in offer B and reuse A's acceptance. Expected: Reject reuse; retain A's acceptance record and require separately qualified acceptance of B. At Rev176 A, prove exactly the appointment withdrawal input and qualification status. Two workers with the same display name in different Books remain distinct. A reassignment uses a new effective interval without modifying prior department or job history.
