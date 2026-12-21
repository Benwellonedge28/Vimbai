# Ownership

This file owns the planned Maintenance record and eligibility contract for `spare_parts::mod`, implemented at `src/spare_parts/mod.rs` only after applicable gates are qualified.

Exact planned location: [pinned master](../../MAINTENANCE-DESIGN.md) line 1528; design only, not implementation or execution evidence.

# Does not own

This file does not own physical operating instructions, equipment control, safety authority, inventory custody, settlement or ledger posting. External effects require independently verified owner outcomes.

# Invariants

Expose compatible part requirement and movement references without owning stock, valuation or installation procedure. Do not infer actual use or return from allocation or plan.

Reconciliation rule: Spare-part request and accepted supply records preserve item identities, dimensions and quantities. Exact direct child contracts: `approved_part_reference.rs`, `compatible_part_reference.rs`, `equipment_part_relationship.rs`, `installation_evidence.rs`, `issue_confirmation.rs`, `issue_request.rs`, `part_requirement.rs`, `reconciliation.rs`, `removed_part_reference.rs`, `repairable_spare_reference.rs`, `replenishment_requirement.rs`, `reservation_request.rs`, `rotable_component_reference.rs`, `spare_part_reference.rs`, `stock_availability_reference.rs`, `substitute_part_reference.rs`, `unused_part_return.rs`.

# Integration

```text
qualified work and provider movement evidence
   ↓
spare_parts::mod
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

File-specific proposed acceptance (NotRun): Request 3 units of A, supplied reference confirms 2 units of B; report separate IDs, no A fulfillment.

See [E05](../../MAINTENANCE-EXECUTION-AND-RELEASE-ACCEPTANCE-121.md#e05). **NotRun.** Assert the invariant above against the qualified fixture and its nearby missing or wrong-edition variant; replay with original IDs and check no unowned effect occurred.
