<!-- Maintenance maintenance team reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned Maintenance record and eligibility contract for `workforce::maintenance_team_reference`, implemented at `src/workforce/maintenance_team_reference.rs` only after applicable gates are qualified.

# Does not own

This file does not own physical operating instructions, equipment control, safety authority, inventory custody, settlement or ledger posting. External effects require independently verified owner outcomes; no live communications, equipment, process or vehicle control, technical procedures, physical handling, custody, stock or financial effects.

# Invariants

Preserve effective-dated membership and assignment permissions separately. Durable work and external workflow completion remain separate

# Integration

~~~text
qualified work scope and originating operation
   ↓
Maintenance maintenance team reference contract
   ↓
Maintenance execution and lifecycle readers
~~~

# Scalability

No semantic limit is imposed on eligible scoped records. Process bounded work with continuation and record exact verified coverage; no partial batch is silently qualified

# Determinism

Use qualified effective clock, immutable scope and original operation identity. Sequence observations and decisions using authoritative order, not arrival. Identical replay cannot create a new qualifying effect

# Resource safety

Use safe Rust, redact before logging or disclosure, and release resource leases on cancellation. Do not hold a storage transaction over independent owner calls. This boundary cannot call machine controls

# Errors

Distinguish ScopeConflict / OutcomeUnknown. Preserve unknown effects by original ID and reject stale or unqualified authority before changes

# Serialization

Use versioned typed representations for `work_id, object_id, edition, original_operation, evidence_ref`. Preserve missing, withheld, zero and invalid independently, plus exact units when applicable

# Testing

**Proposed; NotRun.** Scenario anchor—not runtime evidence: Mark Workflow complete without running a named service. Maintenance remains unresolved. Simulate loss of reply after a permitted local work record commits; query the original scoped operation and verify one actual record. Check the maintenance team reference boundary against the named owner proof.
