# Ownership

This file owns the planned Maintenance record and eligibility contract for `failures::catastrophic_failure`, implemented at `src/failures/catastrophic_failure.rs` only after applicable gates are qualified.

Exact owning design pin: [rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md:925](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md#L925).

# Does not own

This file does not own physical operating instructions, equipment control, safety authority, inventory custody, settlement or ledger posting. External effects require independently verified owner outcomes.

# Invariants

Record competent severity determination and impact classification, not operational instructions. Observation, competence, qualified determination and operative decision are independent.

**File-specific invariant:** A separately issued administrative incident category-document reference for an ordinary office facility record does not classify severity independently or evaluate equipment.

# Integration

```text
verified records, observations and competent reviewers
   ↓
failures::catastrophic_failure
   ↓
Maintenance condition and independent evidence review
```

Bind scope and governing edition first; preserve source authority and prior durable facts.

# Scalability

No semantic limit is imposed on eligible scoped records. Process bounded work with continuation and record exact verified coverage; no partial batch is silently qualified.

# Determinism

Use qualified effective clock, immutable scope and original operation identity. Sequence observations and decisions using authoritative order, not arrival. Identical replay cannot create a new qualifying effect.

# Resource safety

Use safe Rust, redact before logging or disclosure, and release resource leases on cancellation. Do not hold a storage transaction over independent owner calls. This boundary cannot call machine controls.

# Errors

Distinguish EvidenceMismatch / SourceUnavailable. Preserve unknown effects by original ID and reject stale or unqualified authority before changes.

# Serialization

Use versioned typed representations for `object_id, source_id, edition, status, observed_at`. Preserve missing, withheld, zero and invalid independently, plus exact units when applicable.

# Testing

See [E08](../../MAINTENANCE-EXECUTION-AND-RELEASE-ACCEPTANCE-121.md#e08). **NotRun.** Assert the invariant above against the qualified fixture and its nearby missing or wrong-edition variant; replay with original IDs and check no unowned effect occurred.

**File-specific proposed acceptance (NotRun):** Fixture office-facilities report F refers to an external category document C@1; amended F@2 lacks matching review. Reader preserves C@1 history, F@2 unresolved, no operational effect.

Original acceptance trace: `rust/crates/domains/maintenance/MAINTENANCE-EXECUTION-AND-RELEASE-ACCEPTANCE-121.md#e08`. This is design qualification only; execution and owner acceptance remain NotRun.
