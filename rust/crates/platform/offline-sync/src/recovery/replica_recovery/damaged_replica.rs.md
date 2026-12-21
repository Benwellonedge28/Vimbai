# Ownership

This file owns the damaged replica boundary in Offline Sync recovery. Planned in the [owning master](../../../OFFLINE-SYNC-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact owning design pin: [rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md:2297](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L2297).

# Does not own

This file does not own Book membership, authority grants, domain effects, ledger posting, storage engines or general Runtime orchestration.

# Invariants

Quarantine suspect area, preserve safe unsynced evidence and compare authoritative inventory before repair.

**File-specific invariant:** A damaged replica observation remains quarantined for recovery review; independently valid unsent original-operation descriptors are retained, while missing coverage cannot authorize replacement.

# Integration

```text
Persisted cut and original operation state
   ↓
Offline Sync recovery/damaged_replica
   ↓
Fenced recovery planner and owner lookup
```

# Scalability

No semantic limit is imposed on eligible recovery records. Reserve bounded memory, work and storage by scope and continue from a verified checkpoint when constrained.

# Determinism

Pin policy, selection, generation and established source order. Wall time, response order and ephemeral attempt ID cannot replace owner evidence.

# Resource safety

Use Safe Rust with scoped native tasks. Reserve bytes before decode, release permits once, and perform external waits outside mutation locks. Logs must not preserve private payloads.

# Errors

Distinguish scope refusal, stale generation, identity conflict, missing coverage, and unresolved outcome. Do not replace unknown outcomes with success or fresh effects.

# Serialization

Use versioned records for recovery run, original operations, candidate and active generations, staged cut and proof. Absent evidence and known negative evidence are separate states. Preserve exact identities across migration.

# Testing

SY90-11 (NotRun) in the [owning master](../../../OFFLINE-SYNC-DESIGN.md). Assert the named transition and that refusal leaves the prior cut and owner effect unchanged.

**File-specific proposed acceptance (NotRun):** Toy replica R has damaged-status evidence and one unsent draft O. Recovery report retains O, marks R incomplete and performs no restore or network action.

Original acceptance trace: `SY90-11`. This is design qualification only; execution and owner acceptance remain NotRun.
