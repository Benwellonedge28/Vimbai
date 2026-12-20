<!-- Qualify employment in human resources employment; planned design only, no implementation claimed. -->

# Ownership

This file owns employment administrative evidence, qualification and original identity links in human resources employment.

# Does not own

This file does not own issuance of grants or identity credentials, HR decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative read/evidence qualification only. Bind independent employment identity and economic relationship to employer, worker and effective terms; no account grant. Keep employment status separate from owner-confirmed effects.

# Integration

~~~text
Qualified scoped employment source references
   ↓
Qualify employment in human resources employment
   ↓
Authorized human resources employment reviewer
~~~

# Scalability

Use scope-bound indexed pages against one recorded cut and clearly label incomplete employment evidence.

# Determinism

Freeze authoritative scope, effective and recorded dates, evidence version and original operation identity.

# Resource safety

Use safe Rust contracts with explicit budgets; check viewer purpose and redact protected details or foreign records.

# Errors

EvidenceMissing, ScopeConflict or outcome unknown leaves earlier employment evidence untouched; never promote to a pass.

# Serialization

Use versioned exact native values and canonical scope, evidence and revision links. Minimize disclosed information.

# Testing

**Proposed; NotRun.** Original per-file HD84-01: Approve a vacancy and receive a candidate application; no offer is accepted. Expected: Do not create an employee, grant access or register a payroll recipient. HD84-04 (NotRun): Accept qualified offer; lose response after the durable employment creation. Expected: Original operation returns the same scoped employment; no duplicate employee or account. At Rev176 A, prove exactly the employment input and qualification status. Two workers with the same display name in different Books remain distinct. A reassignment uses a new effective interval without modifying prior department or job history.
