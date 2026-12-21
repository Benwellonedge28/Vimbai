<!-- Qualify department assignment reference in human resources onboarding; planned design only, no implementation claimed. -->

# Ownership

This file owns department assignment reference administrative evidence, qualification and original identity links in human resources onboarding.

# Does not own

This file does not own issuance of grants or identity credentials, HR decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative read/evidence qualification only. Require qualified owner department relationship; no implied application permissions. Keep department assignment reference status separate from owner-confirmed effects.

# Integration

~~~text
Qualified scoped onboarding source references
   ↓
Qualify department assignment reference in human resources onboarding
   ↓
Authorized human resources onboarding reviewer
~~~

# Scalability

Use scope-bound indexed pages against one recorded cut and clearly label incomplete department assignment reference evidence.

# Determinism

Freeze authoritative scope, effective and recorded dates, evidence version and original operation identity.

# Resource safety

Use safe Rust contracts with explicit budgets; check viewer purpose and redact protected details or foreign records.

# Errors

EvidenceMissing, ScopeConflict or outcome unknown leaves earlier department assignment reference evidence untouched; never promote to a pass.

# Serialization

Use versioned exact native values and canonical scope, evidence and revision links. Minimize disclosed information.

# Testing

**Proposed; NotRun.** Original per-file HD84-05: Mark onboarding complete with access request and payroll registration still pending. Expected: Report distinct outstanding states; no access or payment inferred. HD84-12 (NotRun): Restore equal headcounts or amounts after swapping worker or department IDs. Expected: Reject activation and preserve original authorized historical reads. At Rev176 A, prove exactly the department assignment reference input and qualification status. Two workers with the same display name in different Books remain distinct. A reassignment uses a new effective interval without modifying prior department or job history.
