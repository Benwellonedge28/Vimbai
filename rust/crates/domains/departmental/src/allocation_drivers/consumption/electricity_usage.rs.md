<!-- Qualify electricity usage in departmental allocation drivers / consumption; planned design only, no implementation claimed. -->

# Ownership

This file owns electricity usage administrative evidence, qualification and original identity links in departmental allocation drivers / consumption.

# Does not own

This file does not own issuance of grants or identity credentials, HR decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative read/evidence qualification only. Keep metered units and observation coverage, distinguishing numeric zero and absent source. Keep electricity usage status separate from owner-confirmed effects.

# Integration

~~~text
Qualified scoped allocation drivers / consumption source references
   ↓
Qualify electricity usage in departmental allocation drivers / consumption
   ↓
Authorized departmental allocation drivers / consumption reviewer
~~~

# Scalability

Use scope-bound indexed pages against one recorded cut and clearly label incomplete electricity usage evidence.

# Determinism

Freeze authoritative scope, effective and recorded dates, evidence version and original operation identity.

# Resource safety

Use safe Rust contracts with explicit budgets; check viewer purpose and redact protected details or foreign records.

# Errors

EvidenceMissing, ScopeConflict or outcome unknown leaves earlier electricity usage evidence untouched; never promote to a pass.

# Serialization

Use versioned exact native values and canonical scope, evidence and revision links. Minimize disclosed information.

# Testing

**Proposed; NotRun.** Original per-file HD84-09: Allocate USD 120 by headcount 3:1 over a verified workforce cut. Expected: Result 90/30, not equal 60/60; original source and basis reproducible. HD84-10 (NotRun): Compare complete verified zero driver input with missing driver source. Expected: First report undefined denominator or explicit authorized fallback; second reports incomplete, not an invented equal split. At Rev176 D136-F, prove exactly the electricity usage input and qualification status. **Profile independence (NotRun).** Change a department from a small-organization profile to enterprise-style administration; verify same IDs, Book history, HR assignments and permission outcomes. Test an unauthorized attempt under each applicable profile; no added grant or change to financial state. Cross-organization profile similarity does not identify legal entity.
