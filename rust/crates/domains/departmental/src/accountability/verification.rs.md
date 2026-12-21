<!-- Qualify verification in departmental accountability; planned design only, no implementation claimed. -->

# Ownership

This file owns verification administrative evidence, qualification and original identity links in departmental accountability.

# Does not own

This file does not own issuance of grants or identity credentials, HR decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative read/evidence qualification only. Check overlays, overlap policies and historical authority result with no duplicate accountability. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Authority assigned for one purpose, action and effective version cannot confer unrelated rights. Every match and write stays within authorized tenant, Book and organizational scope. Keep verification status separate from owner-confirmed effects.

# Integration

~~~text
Qualified scoped accountability source references
   ↓
Qualify verification in departmental accountability
   ↓
Authorized departmental accountability reviewer
~~~

# Scalability

Use scope-bound indexed pages against one recorded cut and clearly label incomplete verification evidence.

# Determinism

Freeze authoritative scope, effective and recorded dates, evidence version and original operation identity.

# Resource safety

Use safe Rust contracts with explicit budgets; check viewer purpose and redact protected details or foreign records.

# Errors

EvidenceMissing, ScopeConflict or outcome unknown leaves earlier verification evidence untouched; never promote to a pass.

# Serialization

Use versioned serialization for role, policy, scope, dates and review state. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** At Rev176 D134-D, prove exactly the verification input and qualification status. **Delegation tied to action and revision.** Grant temporary approval for a defined amount/scope under approved policy, not reserved authority. Revoke or expire before write and replay prior approval; fail closed. Functional reporting and management appointment confer no implicit Security or payroll grant.
