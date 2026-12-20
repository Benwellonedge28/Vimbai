<!-- Immediate Control Reference evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned Maintenance record and eligibility contract for `emergency::immediate_control_reference`, implemented at `src/emergency/immediate_control_reference.rs` only after applicable gates are qualified. The pinned owner design declares `src/emergency/immediate_control_reference.rs` at line 1213.

# Does not own

This file does not own physical operating instructions, equipment control, safety authority, inventory custody, settlement or ledger posting. External effects require independently verified owner outcomes.

# Invariants

Reference only qualified owner evidence and boundaries; provide no operational procedures. Durable work and external workflow completion remain separate.

# Integration

~~~text
qualified work scope and originating operation
   ↓
Immediate Control Reference evidence boundary
   ↓
Maintenance execution and lifecycle readers
~~~

# Scalability

No semantic limit is imposed on eligible scoped records. Process bounded work with continuation and record exact verified coverage; no partial batch is silently qualified.

# Determinism

Use qualified effective clock, immutable scope and original operation identity. Sequence observations and decisions using authoritative order, not arrival. Identical replay cannot create a new qualifying effect.

# Resource safety

Use safe Rust, redact before logging or disclosure, and release resource leases on cancellation. Do not hold a storage transaction over independent owner calls. This boundary cannot call machine controls.

# Errors

Distinguish ScopeConflict / OutcomeUnknown. Preserve unknown effects by original ID and reject stale or unqualified authority before changes.

# Serialization

Use versioned typed representations for `work_id, object_id, edition, original_operation, evidence_ref`. Preserve missing, withheld, zero and invalid independently, plus exact units when applicable.

# Testing

**Proposed; NotRun.** **NotRun.** Mark Workflow complete without running a named service. Maintenance remains unresolved. Simulate loss of reply after a permitted local work record commits; query the original scoped operation and verify one actual record. At the immediate control reference boundary, make the original observation incomplete while retaining the prior qualified record. Verify: Reference only qualified owner evidence and boundaries; provide no operational procedures. Compare source result, not an inferred write.
