# Ownership

This file owns the replica retirement boundary in Offline Sync causality. Planned in the [owning master](../../../OFFLINE-SYNC-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact owning design pin: [rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md:1176](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L1176).

# Does not own

This file does not own Book membership, authority grants, domain effects, ledger posting, storage engines or general Runtime orchestration.

# Invariants

Freeze retired replica's frontier and disposition; returning device needs new admission.

**File-specific invariant:** Replica retirement report retains original replica generation, historical observed frontier and separately supplied disposition reference, without changing replica state or authority.

# Integration

```text
Trusted origin and predecessor references
   ↓
Offline Sync causality/replica_retirement
   ↓
Conflict planner and replication scheduler
```

# Scalability

No semantic limit is imposed on eligible causality records. Reserve bounded memory, work and storage by scope and continue from a verified checkpoint when constrained.

# Determinism

Pin policy, selection, generation and established source order. Wall time, response order and ephemeral attempt ID cannot replace owner evidence.

# Resource safety

Use Safe Rust with scoped native tasks. Reserve bytes before decode, release permits once, and perform external waits outside mutation locks. Logs must not preserve private payloads.

# Errors

Distinguish scope refusal, stale generation, identity conflict, missing coverage, and unresolved outcome. Do not replace unknown outcomes with success or fresh effects.

# Serialization

Use versioned records for replica ID and epoch, dependency IDs, clock components, frontier and compacted provenance. Absent evidence and known negative evidence are separate states. Preserve exact identities across migration.

# Testing

SY90-06 (NotRun) in the [owning master](../../../OFFLINE-SYNC-DESIGN.md). Assert the named transition and that refusal leaves the prior cut and owner effect unchanged.

**File-specific proposed acceptance (NotRun):** Two mock generations G1 and G2 share a device label; only G1 has a retirement observation. Report retains G1 disposition and G2 unknown, no authority or admission outcome.

Original acceptance trace: `SY90-06`. This is design qualification only; execution and owner acceptance remain NotRun.
