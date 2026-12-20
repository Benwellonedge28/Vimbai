<!-- Qualify concurrent employment in human resources employment; planned design only, no implementation claimed. -->

# Ownership

This file owns concurrent employment administrative evidence, qualification and original identity links in human resources employment.

# Does not own

This file does not own issuance of grants or identity credentials, HR decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative read/evidence qualification only. Preserve independent relationships and prevent reuse of one relationship's authority under another. Keep concurrent employment status separate from owner-confirmed effects.

# Integration

~~~text
Qualified scoped employment source references
   ↓
Qualify concurrent employment in human resources employment
   ↓
Authorized human resources employment reviewer
~~~

# Scalability

Use scope-bound indexed pages against one recorded cut and clearly label incomplete concurrent employment evidence.

# Determinism

Freeze authoritative scope, effective and recorded dates, evidence version and original operation identity.

# Resource safety

Use safe Rust contracts with explicit budgets; check viewer purpose and redact protected details or foreign records.

# Errors

EvidenceMissing, ScopeConflict or outcome unknown leaves earlier concurrent employment evidence untouched; never promote to a pass.

# Serialization

Use versioned exact native values and canonical scope, evidence and revision links. Minimize disclosed information.

# Testing

**Proposed; NotRun.** Original per-file HD84-06: Worker splits one approved workload 60/40 across two departments. Expected: Exact authorized assignment shares conserve one workload and do not duplicate hours. HD84-12 (NotRun): Restore equal headcounts or amounts after swapping worker or department IDs. Expected: Reject activation and preserve original authorized historical reads. At Rev176 A, prove exactly the concurrent employment input and qualification status. Two workers with the same display name in different Books remain distinct. A reassignment uses a new effective interval without modifying prior department or job history.
