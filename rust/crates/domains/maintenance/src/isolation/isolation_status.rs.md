# Ownership

This file owns the planned Maintenance record and eligibility contract for `isolation::isolation_status`, implemented at `src/isolation/isolation_status.rs` only after applicable gates are qualified.

Exact owning design pin: [rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md:1913](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md#L1913).

# Does not own

This file does not own physical operating instructions, equipment control, safety authority, inventory custody, settlement or ledger posting. External effects require independently verified owner outcomes.

# Invariants

Distinguish planned, independently confirmed, released and unknown facts. Current action-specific independent qualification cannot be replaced by a previous decision, label, or plan.

**File-specific invariant:** Read externally supplied administrative status metadata only and keep reported, confirmed, and missing evidence distinct; no actual isolation conclusion or control.

# Integration

```text
competent governing control owner
   ↓
isolation::isolation_status
   ↓
Maintenance protected transition qualification
```

Bind scope and governing edition first; preserve source authority and prior durable facts.

# Scalability

No semantic limit is imposed on eligible scoped records. Process bounded work with continuation and record exact verified coverage; no partial batch is silently qualified.

# Determinism

Use qualified effective clock, immutable scope and original operation identity. Sequence observations and decisions using authoritative order, not arrival. Identical replay cannot create a new qualifying effect.

# Resource safety

Use safe Rust, redact before logging or disclosure, and release resource leases on cancellation. Do not hold a storage transaction over independent owner calls. This boundary cannot call machine controls.

# Errors

Distinguish AuthorityUnavailable / PrerequisiteBlocked. Preserve unknown effects by original ID and reject stale or unqualified authority before changes.

# Serialization

Use versioned typed representations for `decision_id, work_scope, reviewed_edition, effective_interval`. Preserve missing, withheld, zero and invalid independently, plus exact units when applicable.

# Testing

See [E02](../../MAINTENANCE-EXECUTION-AND-RELEASE-ACCEPTANCE-121.md#e02). **NotRun.** Assert the invariant above against the qualified fixture and its nearby missing or wrong-edition variant; replay with original IDs and check no unowned effect occurred.

**File-specific proposed acceptance (NotRun):** Synthetic office facilities work W has reported confirmation note pending review; later closure-note reference exists. Reader retains independent status records, no physical action.

Original acceptance trace: `rust/crates/domains/maintenance/MAINTENANCE-EXECUTION-AND-RELEASE-ACCEPTANCE-121.md#e02`. This is design qualification only; execution and owner acceptance remain NotRun.
