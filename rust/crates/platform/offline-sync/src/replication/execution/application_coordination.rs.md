# Ownership

This file owns the application coordination boundary in Offline Sync replication. Planned in the [owning master](../../../OFFLINE-SYNC-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact owning design pin: [rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md:985](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L985).

# Does not own

This file does not own Book membership, authority grants, domain effects, ledger posting, storage engines or general Runtime orchestration.

# Invariants

Hold a single current apply claim per entity precondition and defer conflicts to owner arbitration.

**File-specific invariant:** Apply coordination retains original operation identity and separately confirmed owner idempotent outcome; delivery/verification alone does not imply application.

# Integration

```text
Authorized scoped inventories
   ↓
Offline Sync replication/application_coordination
   ↓
Apply worker and replica progress
```

# Scalability

No semantic limit is imposed on eligible replication records. Reserve bounded memory, work and storage by scope and continue from a verified checkpoint when constrained.

# Determinism

Pin policy, selection, generation and established source order. Wall time, response order and ephemeral attempt ID cannot replace owner evidence.

# Resource safety

Use Safe Rust with scoped native tasks. Reserve bytes before decode, release permits once, and perform external waits outside mutation locks. Logs must not preserve private payloads.

# Errors

Distinguish scope refusal, stale generation, identity conflict, missing coverage, and unresolved outcome. Do not replace unknown outcomes with success or fresh effects.

# Serialization

Use versioned records for scope, peer generation, inventory cut, operation ranges, claims and qualified checkpoints. Absent evidence and known negative evidence are separate states. Preserve exact identities across migration.

# Testing

SY90-02 (NotRun) in the [owning master](../../../OFFLINE-SYNC-DESIGN.md). Assert the named transition and that refusal leaves the prior cut and owner effect unchanged.

**File-specific proposed acceptance (NotRun):** Toy received ranges 7–8 are observed while required 4–6 absent. Keep applied prefix 3 until independent owner receipts resolve missing range; no promotion from received labels or real application.

Original acceptance trace: `SY90-02`. This is design qualification only; execution and owner acceptance remain NotRun.
