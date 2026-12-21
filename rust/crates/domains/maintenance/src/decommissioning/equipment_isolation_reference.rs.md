# Ownership

This file owns the planned Maintenance record and eligibility contract for `decommissioning::equipment_isolation_reference`, implemented at `src/decommissioning/equipment_isolation_reference.rs` only after applicable gates are qualified.

Exact owning design pin: [rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md:2003](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md#L2003).

# Does not own

This file does not own physical operating instructions, equipment control, safety authority, inventory custody, settlement or ledger posting. External effects require independently verified owner outcomes.

# Invariants

Use qualified source evidence pointer, no mechanism descriptions. Technical completion, accepted handover, asset accounting and authority to operate are separate.

**File-specific invariant:** An ordinary office furniture retirement administrative record references an external facility decommissioning document and its review status only; no physical isolation instructions or release authorization.

# Integration

```text
competent project and equipment evidence owners
   ↓
decommissioning::equipment_isolation_reference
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

**File-specific proposed acceptance (NotRun):** Fictional desk retirement record D references review document I@1, revised I@2 pending. Reader retains I@1 historical, I@2 unresolved, no asset disposal or equipment action.

Original acceptance trace: `rust/crates/domains/maintenance/MAINTENANCE-EXECUTION-AND-RELEASE-ACCEPTANCE-121.md#e06`. This is design qualification only; execution and owner acceptance remain NotRun.
