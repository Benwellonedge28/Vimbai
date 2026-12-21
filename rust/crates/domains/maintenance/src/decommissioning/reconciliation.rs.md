# Ownership

This file owns the planned Maintenance record and eligibility contract for `decommissioning::reconciliation`, implemented at `src/decommissioning/reconciliation.rs` only after applicable gates are qualified.


Exact planned placement: [pinned master](../../MAINTENANCE-DESIGN.md) at source line 2008; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own physical operating instructions, equipment control, safety authority, inventory custody, settlement or ledger posting. External effects require independently verified owner outcomes.

# Invariants

Compare equipment, recovered components and owner dispositions by identity. Technical completion, accepted handover, asset accounting and authority to operate are separate.

Reconciliation rule: Reconcile archived office-furniture records, ordinary component IDs and separate owner's disposition receipts by precise identity, not counts.

# Integration

```text
competent project and equipment evidence owners
   ↓
decommissioning::reconciliation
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

File-specific acceptance (NotRun): Two archived desk records have two disposal references but are swapped by IDs. Return both mismatches, no qualified disposal or posting effect.

See [E06](../../MAINTENANCE-EXECUTION-AND-RELEASE-ACCEPTANCE-121.md#e06). **NotRun.** Assert the invariant above against the qualified fixture and its nearby missing or wrong-edition variant; replay with original IDs and check no unowned effect occurred.
