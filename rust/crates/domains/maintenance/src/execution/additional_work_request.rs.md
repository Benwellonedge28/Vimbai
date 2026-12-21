# Ownership

This file owns the planned Maintenance record and eligibility contract for `execution::additional_work_request`, implemented at `src/execution/additional_work_request.rs` only after applicable gates are qualified.

Exact planned placement: [pinned master](../../MAINTENANCE-DESIGN.md) at source line 1636; no source implementation or execution is asserted.

# Does not own

This file does not own physical operating instructions, equipment control, safety authority, inventory custody, settlement or ledger posting. External effects require independently verified owner outcomes.

# Invariants

Record new proposed scope without modifying an active permit or order. Durable work and external workflow completion remain separate.

A request to add a clerical service task has its own ID and cannot change an already accepted order revision.

# Integration

```text
qualified work scope and originating operation
   ↓
execution::additional_work_request
   ↓
Maintenance execution and lifecycle readers
```

Bind scope and governing edition first; preserve source authority and prior durable facts.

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

File-specific proposed acceptance (NotRun): Order W rev 2 lists desk A; submit additional request R for desk B, and verify rev 2 still contains only A and R awaits approval.

See [E01](../../MAINTENANCE-EXECUTION-AND-RELEASE-ACCEPTANCE-121.md#e01). **NotRun.** Assert the invariant above against the qualified fixture and its nearby missing or wrong-edition variant; replay with original IDs and check no unowned effect occurred.
