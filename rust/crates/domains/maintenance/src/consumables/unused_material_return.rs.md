<!-- Maintenance unused material return contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned Maintenance record and eligibility contract for `consumables::unused_material_return`, implemented at `src/consumables/unused_material_return.rs` only after applicable gates are qualified.

# Does not own

This file does not own physical operating instructions, equipment control, safety authority, inventory custody, settlement or ledger posting. External effects require independently verified owner outcomes; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Keep returned item, lot, disposition and authoritative receipt separate from write-off. Do not infer actual use or return from allocation or plan.

# Integration

~~~text
qualified work and provider movement evidence
   ↓
Maintenance unused material return contract
   ↓
Maintenance materials and tool reconciliation
~~~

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

**Proposed; NotRun.** Issue 7, verify consumption of 5 and independently confirm return of 1 in the same unit. Leave 1 unresolved; do not infer write-off, settlement or asset posting. Replayed movement receipt cannot increase consumption. Verify the unused material return result tracks its own scoped evidence; an unavailable owner result stays unresolved.
