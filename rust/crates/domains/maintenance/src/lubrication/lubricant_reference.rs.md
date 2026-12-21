# Ownership

This file owns the planned Maintenance record and eligibility contract for `lubrication::lubricant_reference`, implemented at `src/lubrication/lubricant_reference.rs` only after applicable gates are qualified.

Exact owning design pin: [rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md:1797](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md#L1797).

# Does not own

This file does not own physical operating instructions, equipment control, safety authority, inventory custody, settlement or ledger posting. External effects require independently verified owner outcomes.

# Invariants

Link approved Catalogue/authority identity only, no formulations. Only a competent source supplies instructions; these records describe qualification, not physical operations.

**File-specific invariant:** Retain only the independently approved ordinary facilities Catalogue document identifier and review status, not material selection, composition or handling advice.

# Integration

```text
competent approved procedure and verification owners
   ↓
lubrication::lubricant_reference
   ↓
Maintenance administrative completion view
```

Bind scope and governing edition first; preserve source authority and prior durable facts.

# Scalability

No semantic limit is imposed on eligible scoped records. Process bounded work with continuation and record exact verified coverage; no partial batch is silently qualified.

# Determinism

Use qualified effective clock, immutable scope and original operation identity. Sequence observations and decisions using authoritative order, not arrival. Identical replay cannot create a new qualifying effect.

# Resource safety

Use safe Rust, redact before logging or disclosure, and release resource leases on cancellation. Do not hold a storage transaction over independent owner calls. This boundary cannot call machine controls.

# Errors

Distinguish ProcedureUnqualified / ObservationUnavailable. Preserve unknown effects by original ID and reject stale or unqualified authority before changes.

# Serialization

Use versioned typed representations for `scoped_object, qualification_ref, criterion_edition, observation_ref`. Preserve missing, withheld, zero and invalid independently, plus exact units when applicable.

# Testing

See [E07](../../MAINTENANCE-EXECUTION-AND-RELEASE-ACCEPTANCE-121.md#e07). **NotRun.** Assert the invariant above against the qualified fixture and its nearby missing or wrong-edition variant; replay with original IDs and check no unowned effect occurred.

**File-specific proposed acceptance (NotRun):** A furniture work record references approved catalogue ID X@1; changed X@2 lacks review. Reader displays prior version and current unresolved without product details or instructions.

Original acceptance trace: `rust/crates/domains/maintenance/MAINTENANCE-EXECUTION-AND-RELEASE-ACCEPTANCE-121.md#e07`. This is design qualification only; execution and owner acceptance remain NotRun.
