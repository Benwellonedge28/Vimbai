# Ownership

This file owns the planned Maintenance record and eligibility contract for `tools::mod`, implemented at `src/tools/mod.rs` only after applicable gates are qualified.

Exact repository placement verified against [pinned master](../../MAINTENANCE-DESIGN.md) line 1513 for `rust/crates/domains/maintenance/src/tools/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own physical operating instructions, equipment control, safety authority, inventory custody, settlement or ledger posting. External effects require independently verified owner outcomes.

# Invariants

Expose tool assignment and quality references without operating tools. Do not infer actual use or return from allocation or plan.

Reconciliation rule: Compose office maintenance tool inventory references, assignment metadata and reviewed return status with no tooling design or usage guidance.

Exact direct planned child contracts: `calibration_requirement.rs.md`, `reconciliation.rs.md`, `tool_assignment.rs.md`, `tool_availability_reference.rs.md`, `tool_condition_reference.rs.md`, `tool_reference.rs.md`, `tool_requirement.rs.md`, `tool_return_reference.rs.md`.

# Integration

```text
qualified work and provider movement evidence
   ↓
tools::mod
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

File-specific proposed acceptance (NotRun): An office facilities tool reference T remains assigned while a returned-status report awaits review; composed query preserves both states without inferring accepted return.

Case trace: [e05](../../MAINTENANCE-EXECUTION-AND-RELEASE-ACCEPTANCE-121.md#e05).

See [E05](../../MAINTENANCE-EXECUTION-AND-RELEASE-ACCEPTANCE-121.md#e05). **NotRun.** Assert the invariant above against the qualified fixture and its nearby missing or wrong-edition variant; replay with original IDs and check no unowned effect occurred.
