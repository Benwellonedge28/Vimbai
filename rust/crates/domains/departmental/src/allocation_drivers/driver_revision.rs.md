<!-- Qualify driver revision in departmental allocation drivers; planned design only, no implementation claimed. -->

# Ownership

This file owns driver revision administrative evidence, qualification and original identity links in departmental allocation drivers.

# Does not own

This file does not own issuance of grants or identity credentials, HR decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative read/evidence qualification only. Keep effective and historical observation compatibility independent of new department labels. Keep driver revision status separate from owner-confirmed effects.

# Integration

~~~text
Qualified scoped allocation drivers source references
   ↓
Qualify driver revision in departmental allocation drivers
   ↓
Authorized departmental allocation drivers reviewer
~~~

# Scalability

Use scope-bound indexed pages against one recorded cut and clearly label incomplete driver revision evidence.

# Determinism

Freeze authoritative scope, effective and recorded dates, evidence version and original operation identity.

# Resource safety

Use safe Rust contracts with explicit budgets; check viewer purpose and redact protected details or foreign records.

# Errors

EvidenceMissing, ScopeConflict or outcome unknown leaves earlier driver revision evidence untouched; never promote to a pass.

# Serialization

Use versioned exact native values and canonical scope, evidence and revision links. Minimize disclosed information.

# Testing

**Proposed; NotRun.** Original per-file HD84-08: Rename a department while allocating prior-period costs. Expected: Keep canonical ID and prior history; current name must not alter prior financial evidence. HD84-09 (NotRun): Allocate USD 120 by headcount 3:1 over a verified workforce cut. Expected: Result 90/30, not equal 60/60; original source and basis reproducible. At Rev176 D136-F, prove exactly the driver revision input and qualification status. **Profile independence (NotRun).** Change a department from a small-organization profile to enterprise-style administration; verify same IDs, Book history, HR assignments and permission outcomes. Test an unauthorized attempt under each applicable profile; no added grant or change to financial state. Cross-organization profile similarity does not identify legal entity.
