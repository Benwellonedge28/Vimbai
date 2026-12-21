# Ownership

This file owns the planned Maintenance record and eligibility contract for `overhauls::verification`, implemented at `src/overhauls/verification.rs` only after applicable gates are qualified.

Exact owning design pin: [rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md:1716](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md#L1716).

# Does not own

This file does not own physical operating instructions, equipment control, safety authority, inventory custody, settlement or ledger posting. External effects require independently verified owner outcomes.

# Invariants

Reconcile scoped parts, evidence and independent release prerequisite before qualification. Technical completion, accepted handover, asset accounting and authority to operate are separate.

**File-specific invariant:** An ordinary office furniture service review record retains opaque independently supplied document reference and exact work-report edition, without conducting tests or approving service.

# Integration

```text
competent project and equipment evidence owners
   ↓
overhauls::verification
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

See [E06](../../MAINTENANCE-EXECUTION-AND-RELEASE-ACCEPTANCE-121.md#e06). **NotRun.** Assert the invariant above against the qualified fixture and its nearby missing or wrong-edition variant; replay with original IDs and check no unowned effect occurred.

**File-specific proposed acceptance (NotRun):** Work report W@1 has external reviewed verification V; W@2 revised and no matching V. Reader shows W@2 unresolved and no actual service.

Original acceptance trace: `rust/crates/domains/maintenance/MAINTENANCE-EXECUTION-AND-RELEASE-ACCEPTANCE-121.md#e06`. This is design qualification only; execution and owner acceptance remain NotRun.
