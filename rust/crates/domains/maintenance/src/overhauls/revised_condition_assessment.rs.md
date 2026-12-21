# Ownership

This file owns the planned Maintenance record and eligibility contract for `overhauls::revised_condition_assessment`, implemented at `src/overhauls/revised_condition_assessment.rs` only after applicable gates are qualified.

Exact planned location: [pinned master](../../MAINTENANCE-DESIGN.md) line 1715; design only, not implementation or execution evidence.

# Does not own

This file does not own physical operating instructions, equipment control, safety authority, inventory custody, settlement or ledger posting. External effects require independently verified owner outcomes.

# Invariants

Pin before/after evidence and changed condition explicitly. Technical completion, accepted handover, asset accounting and authority to operate are separate.

Reconciliation rule: Revised condition report preserves prior edition and source assessment rather than overwriting historical records.

# Integration

```text
competent project and equipment evidence owners
   ↓
overhauls::revised_condition_assessment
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

File-specific proposed acceptance (NotRun): Condition C1 reported then C2 proposed; retain both with C2 unqualified.

See [E06](../../MAINTENANCE-EXECUTION-AND-RELEASE-ACCEPTANCE-121.md#e06). **NotRun.** Assert the invariant above against the qualified fixture and its nearby missing or wrong-edition variant; replay with original IDs and check no unowned effect occurred.
