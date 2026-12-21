# Ownership

This file owns the planned Maintenance record and eligibility contract for `replacements::removed_component_disposition`, implemented at `src/replacements/removed_component_disposition.rs` only after applicable gates are qualified.

Exact planned location: [pinned master](../../MAINTENANCE-DESIGN.md) line 1745; design only, not implementation or execution evidence.

# Does not own

This file does not own physical operating instructions, equipment control, safety authority, inventory custody, settlement or ledger posting. External effects require independently verified owner outcomes.

# Invariants

Distinguish proposed discard, returned custody and authority-confirmed disposal. Technical completion, accepted handover, asset accounting and authority to operate are separate.

Reconciliation rule: A disposition record preserves stated disposition and independent receipt as separate metadata, with no disposal execution.

# Integration

```text
competent project and equipment evidence owners
   ↓
replacements::removed_component_disposition
   ↓
Maintenance scoped readiness and handover view
```

Bind scope and governing edition first; preserve source authority and prior durable facts.

# Scalability

No semantic limit is imposed on eligible scoped records. Process bounded work with continuation and record exact verified coverage; no partial batch is silently qualified.

# Determinism

Use qualified effective clock, immutable scope and original operation identity. Sequence observations and decisions using authoritative order, not arrival. Identical replay cannot create a new qualifying effect.

# Resource safety

Use safe Rust, redact before logging or disclosure, and release resource leases on cancellation. Do not hold a storage transaction over independent owner calls. This boundary cannot call machine controls.

# Errors

Distinguish ConfigurationConflict / ReleasePending. Preserve unknown effects by original ID and reject stale or unqualified authority before changes.

# Serialization

Use versioned typed representations for `equipment_id, configuration_edition, work_scope, owner_evidence`. Preserve missing, withheld, zero and invalid independently, plus exact units when applicable.

# Testing

File-specific proposed acceptance (NotRun): Recorded disposition proposal D1 has no receipt; preserve removed component record and pending disposition.

See [E06](../../MAINTENANCE-EXECUTION-AND-RELEASE-ACCEPTANCE-121.md#e06). **NotRun.** Assert the invariant above against the qualified fixture and its nearby missing or wrong-edition variant; replay with original IDs and check no unowned effect occurred.
