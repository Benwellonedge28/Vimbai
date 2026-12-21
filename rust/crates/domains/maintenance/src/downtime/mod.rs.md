# Ownership

This file owns the planned Maintenance record and eligibility contract for `downtime::mod`, implemented at `src/downtime/mod.rs` only after applicable gates are qualified.

Exact planned location: [pinned master](../../MAINTENANCE-DESIGN.md) line 1648; design only, not implementation or execution evidence.

# Does not own

This file does not own physical operating instructions, equipment control, safety authority, inventory custody, settlement or ledger posting. External effects require independently verified owner outcomes.

# Invariants

Keep observed outage intervals apart from planned windows and recover lifecycle at exact authorized cut. Durable work and external workflow completion remain separate.

Reconciliation rule: Downtime report durations and unobserved intervals must not be combined as actual data. Exact direct child contracts: `downtime_attribution.rs`, `downtime_end.rs`, `downtime_event.rs`, `downtime_start.rs`, `overlapping_downtime.rs`, `partial_unavailability.rs`, `planned_downtime.rs`, `repair_downtime.rs`, `testing_downtime.rs`, `unplanned_downtime.rs`, `verification.rs`, `waiting_for_authority.rs`, `waiting_for_parts.rs`, `waiting_for_personnel.rs`.

# Integration

```text
qualified work scope and originating operation
   ↓
downtime::mod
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

File-specific proposed acceptance (NotRun): Observed downtime 4 units and forecast 3 units remain separate quantities in the view.

See [E01](../../MAINTENANCE-EXECUTION-AND-RELEASE-ACCEPTANCE-121.md#e01). **NotRun.** Assert the invariant above against the qualified fixture and its nearby missing or wrong-edition variant; replay with original IDs and check no unowned effect occurred.
