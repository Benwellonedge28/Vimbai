# Ownership

This file owns the planned Maintenance record and eligibility contract for `consumables::chemical_reference`, implemented at `src/consumables/chemical_reference.rs` only after applicable gates are qualified.

Exact owning design pin: [rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md:1561](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md#L1561).

# Does not own

This file does not own physical operating instructions, equipment control, safety authority, inventory custody, settlement or ledger posting. External effects require independently verified owner outcomes.

# Invariants

Link approved inventory and qualified material evidence only; provide no chemical handling details. Do not infer actual use or return from allocation or plan.

**File-specific invariant:** Consumable reference contains only owner-provided administrative catalogue ID and evidence edition, never hazardous formulations, handling parameters or procedures.

# Integration

```text
qualified work and provider movement evidence
   ↓
consumables::chemical_reference
   ↓
Maintenance materials and tool reconciliation
```

Bind scope and governing edition first; preserve source authority and prior durable facts.

# Scalability

No semantic limit is imposed on eligible scoped records. Process bounded work with continuation and record exact verified coverage; no partial batch is silently qualified.

# Determinism

Use qualified effective clock, immutable scope and original operation identity. Sequence observations and decisions using authoritative order, not arrival. Identical replay cannot create a new qualifying effect.

# Resource safety

Use safe Rust, redact before logging or disclosure, and release resource leases on cancellation. Do not hold a storage transaction over independent owner calls. This boundary cannot call machine controls.

# Errors

Distinguish UnmatchedMovement / IncomparableUnit. Preserve unknown effects by original ID and reject stale or unqualified authority before changes.

# Serialization

Use versioned typed representations for `item_or_tool_id, movement_ref, lot, exact_unit, typed_quantity`. Preserve missing, withheld, zero and invalid independently, plus exact units when applicable.

# Testing

See [E05](../../MAINTENANCE-EXECUTION-AND-RELEASE-ACCEPTANCE-121.md#e05). **NotRun.** Assert the invariant above against the qualified fixture and its nearby missing or wrong-edition variant; replay with original IDs and check no unowned effect occurred.

**File-specific proposed acceptance (NotRun):** Toy consumable catalogue entry points to missing source document; report reference unresolved and no stock, purchase or physical use effect, NotRun.

Original acceptance trace: `rust/crates/domains/maintenance/MAINTENANCE-EXECUTION-AND-RELEASE-ACCEPTANCE-121.md#e05`. This is design qualification only; execution and owner acceptance remain NotRun.
