# Ownership

This file owns the planned Maintenance record and eligibility contract for `tools::tool_requirement`, implemented at `src/tools/tool_requirement.rs` only after applicable gates are qualified.

Exact planned location: [pinned master](../../MAINTENANCE-DESIGN.md) line 1515; design only, not implementation or execution evidence.

# Does not own

This file does not own physical operating instructions, equipment control, safety authority, inventory custody, settlement or ledger posting. External effects require independently verified owner outcomes.

# Invariants

Express qualified capabilities and scope without selecting unapproved substitution. Do not infer actual use or return from allocation or plan.

Reconciliation rule: Tool requirement descriptor preserves source edition and observed availability separately.

# Integration

```text
qualified work and provider movement evidence
   ↓
tools::tool_requirement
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

File-specific proposed acceptance (NotRun): Requirement T1 known but availability unobserved; retain unknown availability.

See [E05](../../MAINTENANCE-EXECUTION-AND-RELEASE-ACCEPTANCE-121.md#e05). **NotRun.** Assert the invariant above against the qualified fixture and its nearby missing or wrong-edition variant; replay with original IDs and check no unowned effect occurred.
