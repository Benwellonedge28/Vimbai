<!-- Qualify employment suspension in human resources employment; planned design only, no implementation claimed. -->

# Ownership

This file owns employment suspension administrative evidence, qualification and original identity links in human resources employment.

# Does not own

This file does not own issuance of grants or identity credentials, HR decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative read/evidence qualification only. Use authorized effect and exact timing; suspension doesn't prove unreported access revocation. Keep employment suspension status separate from owner-confirmed effects.

# Integration

~~~text
Qualified scoped employment source references
   ↓
Qualify employment suspension in human resources employment
   ↓
Authorized human resources employment reviewer
~~~

# Scalability

Use scope-bound indexed pages against one recorded cut and clearly label incomplete employment suspension evidence.

# Determinism

Freeze authoritative scope, effective and recorded dates, evidence version and original operation identity.

# Resource safety

Use safe Rust contracts with explicit budgets; check viewer purpose and redact protected details or foreign records.

# Errors

EvidenceMissing, ScopeConflict or outcome unknown leaves earlier employment suspension evidence untouched; never promote to a pass.

# Serialization

Use versioned exact native values and canonical scope, evidence and revision links. Minimize disclosed information.

# Testing

**Proposed; NotRun.** Original per-file HD84-13: Record exit effective date while revocation and final payroll are still awaiting owner receipts. Expected: Keep separation, access removal and settlement distinct and block unauthorized future admission. At Rev176 A, prove exactly the employment suspension input and qualification status. Two workers with the same display name in different Books remain distinct. A reassignment uses a new effective interval without modifying prior department or job history.
