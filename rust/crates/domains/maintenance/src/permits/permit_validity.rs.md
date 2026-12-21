# Ownership

This file owns the planned Maintenance record and eligibility contract for `permits::permit_validity`, implemented at `src/permits/permit_validity.rs` only after applicable gates are qualified.

Exact owning design pin: [rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md:1891](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md#L1891).

# Does not own

This file does not own physical operating instructions, equipment control, safety authority, inventory custody, settlement or ledger posting. External effects require independently verified owner outcomes.

# Invariants

Reject stale, suspended or mismatched records rather than returning allowed. Current action-specific independent qualification cannot be replaced by a previous decision, label, or plan.

**File-specific invariant:** Capture independently supplied administrative validity label and exact permit document edition without interpreting expiry regulations, determining legal validity or authorizing work.

# Integration

```text
competent governing control owner
   ↓
permits::permit_validity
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

**File-specific proposed acceptance (NotRun):** Synthetic record P@1 reported expired, P@2 review missing. Reader retains P@1 reported status and P@2 unresolved, no permit change.

Original acceptance trace: `rust/crates/domains/maintenance/MAINTENANCE-EXECUTION-AND-RELEASE-ACCEPTANCE-121.md#e02`. This is design qualification only; execution and owner acceptance remain NotRun.
