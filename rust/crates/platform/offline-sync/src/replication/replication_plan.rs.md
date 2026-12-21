# Ownership

This file owns the replication plan boundary in Offline Sync replication. Planned in the [owning master](../../OFFLINE-SYNC-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact owning design pin: [rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md:969](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L969).

# Does not own

This file does not own Book membership, authority grants, domain effects, ledger posting, storage engines or general Runtime orchestration.

# Invariants

Freeze source cut and authorized selection before fetching gaps; mark excluded ranges separately from loss.

**File-specific invariant:** Replication plan descriptor records source cut, selected ranges and explicit exclusions separately from unobserved ranges and actual outcomes.

# Integration

```text
Authorized scoped inventories
   ↓
Offline Sync replication/replication_plan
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

SY90-02 (NotRun) in the [owning master](../../OFFLINE-SYNC-DESIGN.md). Assert the named transition and that refusal leaves the prior cut and owner effect unchanged.

**File-specific proposed acceptance (NotRun):** Fixture plan selects A and B, excludes C, and has evidence for A only; report lists B unobserved and C excluded as distinct categories.

Original acceptance trace: `SY90-02`. This is design qualification only; execution and owner acceptance remain NotRun.
