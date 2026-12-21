# Ownership

This file owns the planned Maintenance record and eligibility contract for `execution::work_progress`, implemented at `src/execution/work_progress.rs` only after applicable gates are qualified.

Exact planned placement: [pinned master](../../MAINTENANCE-DESIGN.md) at source line 1629; no source implementation or execution is asserted.

# Does not own

This file does not own physical operating instructions, equipment control, safety authority, inventory custody, settlement or ledger posting. External effects require independently verified owner outcomes.

# Invariants

Count unique accepted task facts and distinguish reported progress. Durable work and external workflow completion remain separate.

Reported count and accepted count are separate per order revision; completion of a workflow may not fill the latter.

# Integration

```text
qualified work scope and originating operation
   ↓
execution::work_progress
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

File-specific proposed acceptance (NotRun): Administrative furniture inventory review reports 8 items of 10, with 5 independently accepted; output reported 8, accepted 5, and 5 remain pending.

See [E01](../../MAINTENANCE-EXECUTION-AND-RELEASE-ACCEPTANCE-121.md#e01). **NotRun.** Assert the invariant above against the qualified fixture and its nearby missing or wrong-edition variant; replay with original IDs and check no unowned effect occurred.
