<!-- Qualify department identity in departmental departments; planned design only, no implementation claimed. -->

# Ownership

This file owns department identity administrative evidence, qualification and original identity links in departmental departments.

# Does not own

This file does not own issuance of grants or identity credentials, HR decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative read/evidence qualification only. Use globally unambiguous in-scope identity and immutable aliases; same name does not merge records. Keep department identity status separate from owner-confirmed effects.

# Integration

~~~text
Qualified scoped departments source references
   ↓
Qualify department identity in departmental departments
   ↓
Authorized departmental departments reviewer
~~~

# Scalability

Use scope-bound indexed pages against one recorded cut and clearly label incomplete department identity evidence.

# Determinism

Freeze authoritative scope, effective and recorded dates, evidence version and original operation identity.

# Resource safety

Use safe Rust contracts with explicit budgets; check viewer purpose and redact protected details or foreign records.

# Errors

EvidenceMissing, ScopeConflict or outcome unknown leaves earlier department identity evidence untouched; never promote to a pass.

# Serialization

Use versioned exact native values and canonical scope, evidence and revision links. Minimize disclosed information.

# Testing

**Proposed; NotRun.** Original per-file HD84-08: Rename a department while allocating prior-period costs. Expected: Keep canonical ID and prior history; current name must not alter prior financial evidence. HD84-12 (NotRun): Restore equal headcounts or amounts after swapping worker or department IDs. Expected: Reject activation and preserve original authorized historical reads. At Rev176 D136-F, prove exactly the department identity input and qualification status. **Profile independence (NotRun).** Change a department from a small-organization profile to enterprise-style administration; verify same IDs, Book history, HR assignments and permission outcomes. Test an unauthorized attempt under each applicable profile; no added grant or change to financial state. Cross-organization profile similarity does not identify legal entity.
