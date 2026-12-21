<!-- Qualify definition in departmental profiles; planned design only, no implementation claimed. -->

# Ownership

This file owns definition administrative evidence, qualification and original identity links in departmental profiles.

# Does not own

This file does not own issuance of grants or identity credentials, HR decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative read/evidence qualification only. Describe an optional defaults overlay, not an alternate Departmental engine or source of authority. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Keep definition status separate from owner-confirmed effects.

# Integration

~~~text
Qualified scoped profiles source references
   ↓
Qualify definition in departmental profiles
   ↓
Authorized departmental profiles reviewer
~~~

# Scalability

Use scope-bound indexed pages against one recorded cut and clearly label incomplete definition evidence.

# Determinism

Freeze authoritative scope, effective and recorded dates, evidence version and original operation identity.

# Resource safety

Use safe Rust contracts with explicit budgets; check viewer purpose and redact protected details or foreign records.

# Errors

EvidenceMissing, ScopeConflict or outcome unknown leaves earlier definition evidence untouched; never promote to a pass.

# Serialization

Version the boundary fields `profile_ref`, `edition`, `applicability`, `capability_ref`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** At Rev176 D136-F, prove exactly the definition input and qualification status. **Profile independence (NotRun).** Change a department from a small-organization profile to enterprise-style administration; verify same IDs, Book history, HR assignments and permission outcomes. Test an unauthorized attempt under each applicable profile; no added grant or change to financial state. Cross-organization profile similarity does not identify legal entity.
