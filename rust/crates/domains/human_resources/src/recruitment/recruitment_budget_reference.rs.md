<!-- Qualify recruitment budget reference in human resources recruitment; planned design only, no implementation claimed. -->

# Ownership

This file owns recruitment budget reference administrative evidence, qualification and original identity links in human resources recruitment.

# Does not own

This file does not own issuance of grants or identity credentials, HR decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative read/evidence qualification only. Use Budgeting owner reference and distinguish planned amounts from actual authorized capacity. Keep recruitment budget reference status separate from owner-confirmed effects.

# Integration

~~~text
Qualified scoped recruitment source references
   ↓
Qualify recruitment budget reference in human resources recruitment
   ↓
Authorized human resources recruitment reviewer
~~~

# Scalability

Use scope-bound indexed pages against one recorded cut and clearly label incomplete recruitment budget reference evidence.

# Determinism

Freeze authoritative scope, effective and recorded dates, evidence version and original operation identity.

# Resource safety

Use safe Rust contracts with explicit budgets; check viewer purpose and redact protected details or foreign records.

# Errors

EvidenceMissing, ScopeConflict or outcome unknown leaves earlier recruitment budget reference evidence untouched; never promote to a pass.

# Serialization

Use versioned exact native values and canonical scope, evidence and revision links. Minimize disclosed information.

# Testing

**Proposed; NotRun.** Original per-file HD84-01: Approve a vacancy and receive a candidate application; no offer is accepted. Expected: Do not create an employee, grant access or register a payroll recipient. HD84-16 (NotRun): Merge two departments with overlapping membership, live budget commitments and unchanged historical reports. Expected: Preserve predecessor IDs, recheck overlapping scope and budget ownership, and activate only witnessed successor mappings. At Rev176 B, prove exactly the recruitment budget reference input and qualification status. An offer is accepted before its start date; the application can advance but no active job, pay line or Book access is created. An unauthorized reviewer cannot see private references.
