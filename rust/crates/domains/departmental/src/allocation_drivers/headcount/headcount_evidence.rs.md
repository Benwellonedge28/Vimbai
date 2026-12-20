<!-- Qualify headcount evidence in departmental allocation drivers / headcount; planned design only, no implementation claimed. -->

# Ownership

This file owns headcount evidence administrative evidence, qualification and original identity links in departmental allocation drivers / headcount.

# Does not own

This file does not own issuance of grants or identity credentials, HR decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative read/evidence qualification only. Count unique eligible employees by qualified scope once; use approved method for joint assignments. Keep headcount evidence status separate from owner-confirmed effects.

# Integration

~~~text
Qualified scoped allocation drivers / headcount source references
   ↓
Qualify headcount evidence in departmental allocation drivers / headcount
   ↓
Authorized departmental allocation drivers / headcount reviewer
~~~

# Scalability

Use scope-bound indexed pages against one recorded cut and clearly label incomplete headcount evidence evidence.

# Determinism

Freeze authoritative scope, effective and recorded dates, evidence version and original operation identity.

# Resource safety

Use safe Rust contracts with explicit budgets; check viewer purpose and redact protected details or foreign records.

# Errors

EvidenceMissing, ScopeConflict or outcome unknown leaves earlier headcount evidence evidence untouched; never promote to a pass.

# Serialization

Use versioned exact native values and canonical scope, evidence and revision links. Minimize disclosed information.

# Testing

**Proposed; NotRun.** Original per-file HD84-06: Worker splits one approved workload 60/40 across two departments. Expected: Exact authorized assignment shares conserve one workload and do not duplicate hours. HD84-09 (NotRun): Allocate USD 120 by headcount 3:1 over a verified workforce cut. Expected: Result 90/30, not equal 60/60; original source and basis reproducible. At Rev176 D136-F, prove exactly the headcount evidence input and qualification status. **Profile independence (NotRun).** Change a department from a small-organization profile to enterprise-style administration; verify same IDs, Book history, HR assignments and permission outcomes. Test an unauthorized attempt under each applicable profile; no added grant or change to financial state. Cross-organization profile similarity does not identify legal entity.
