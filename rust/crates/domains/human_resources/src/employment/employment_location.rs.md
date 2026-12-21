<!-- Qualify employment location in human resources employment; planned design only, no implementation claimed. -->

# Ownership

This file owns employment location administrative evidence, qualification and original identity links in human resources employment.

# Does not own

This file does not own issuance of grants or identity credentials, HR decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative read/evidence qualification only. Store independently qualified workplace scope and restrict disclosure of private location references. Keep employment location status separate from owner-confirmed effects.

# Integration

~~~text
Qualified scoped employment source references
   ↓
Qualify employment location in human resources employment
   ↓
Authorized human resources employment reviewer
~~~

# Scalability

Use scope-bound indexed pages against one recorded cut and clearly label incomplete employment location evidence.

# Determinism

Freeze authoritative scope, effective and recorded dates, evidence version and original operation identity.

# Resource safety

Use safe Rust contracts with explicit budgets; check viewer purpose and redact protected details or foreign records.

# Errors

EvidenceMissing, ScopeConflict or outcome unknown leaves earlier employment location evidence untouched; never promote to a pass.

# Serialization

Use versioned exact native values and canonical scope, evidence and revision links. Minimize disclosed information.

# Testing

**Proposed; NotRun.** Original per-file HD84-13: Record exit effective date while revocation and final payroll are still awaiting owner receipts. Expected: Keep separation, access removal and settlement distinct and block unauthorized future admission. HD84-14 (NotRun): Export workforce cost report with no raw candidate or payroll authorization. Expected: Return permitted aggregates only, no applicant dossier or protected pay fields. At Rev176 A, prove exactly the employment location input and qualification status. Two workers with the same display name in different Books remain distinct. A reassignment uses a new effective interval without modifying prior department or job history.
