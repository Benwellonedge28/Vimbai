# Ownership

This file owns the causal compaction boundary in Offline Sync causality. Planned in the [owning master](../../../OFFLINE-SYNC-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact owning design pin: [rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md:1175](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L1175).

# Does not own

This file does not own Book membership, authority grants, domain effects, ledger posting, storage engines or general Runtime orchestration.

# Invariants

Compact only through an authorized stable frontier with proof; do not lose required offline references.

**File-specific invariant:** Compaction observation retains its proposed frontier reference and outstanding dependency evidence independently of a completed compaction report; viewing metadata removes no records.

# Integration

```text
Trusted origin and predecessor references
   ↓
Offline Sync causality/causal_compaction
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

**File-specific proposed acceptance (NotRun):** Synthetic compaction proposal names frontier F7, while a dependency record references earlier F3 and no completion report exists. Display F7 proposed, F3 dependency retained and completion Unknown.

Original acceptance trace: `SY90-06`. This is design qualification only; execution and owner acceptance remain NotRun.
