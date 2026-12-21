# Ownership

This file owns the planned Maintenance record and eligibility contract for `isolation::mod`, implemented at `src/isolation/mod.rs` only after applicable gates are qualified.

Exact owning design pin: [rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md:1906](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md#L1906).

# Does not own

This file does not own physical operating instructions, equipment control, safety authority, inventory custody, settlement or ledger posting. External effects require independently verified owner outcomes.

# Invariants

Expose status references without controlling, advising on or changing physical isolation. Current action-specific independent qualification cannot be replaced by a previous decision, label, or plan.

**File-specific invariant:** Compose independent ordinary facilities work-document review, confirmation and reported release-reference metadata without physical isolation advice or operation. Direct owner-local child contracts: `energy_source_reference.rs.md`, `independent_verification.rs.md`, `isolation_authority.rs.md`, `isolation_confirmation.rs.md`, `isolation_plan_reference.rs.md`, `isolation_release_reference.rs.md`, `isolation_requirement.rs.md`, `isolation_status.rs.md`, `verification.rs.md`.

# Integration

```text
competent governing control owner
   ↓
isolation::mod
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

**File-specific proposed acceptance (NotRun):** Facade returns externally cited requirement pointer and unresolved confirmation, no physical state claim or work action.

Original acceptance trace: `rust/crates/domains/maintenance/MAINTENANCE-EXECUTION-AND-RELEASE-ACCEPTANCE-121.md#e02`. This is design qualification only; execution and owner acceptance remain NotRun.
