# Ownership

This file owns the authority conflict boundary in Offline Sync conflict detection. Planned in the [owning master](../../../OFFLINE-SYNC-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact owning design pin: [rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md:1264](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L1264).

# Does not own

This file does not own Book membership, authority grants, domain effects, ledger posting, storage engines or general Runtime orchestration.

# Invariants

Hold denied changes as non-applied drafts only where independently permitted.

**File-specific invariant:** Conflicting independent owner-supplied authority references are recorded as unresolved rather than selected by clock order. No conflict report grants authority.

# Integration

```text
Authorized contenders and current owner revision
   ↓
Offline Sync conflict_detection/authority_conflict
   ↓
Resolution and operator views
```

# Scalability

No semantic limit is imposed on eligible conflict detection records. Reserve bounded memory, work and storage by scope and continue from a verified checkpoint when constrained.

# Determinism

Pin policy, selection, generation and established source order. Wall time, response order and ephemeral attempt ID cannot replace owner evidence.

# Resource safety

Use Safe Rust with scoped native tasks. Reserve bytes before decode, release permits once, and perform external waits outside mutation locks. Logs must not preserve private payloads.

# Errors

Distinguish scope refusal, stale generation, identity conflict, missing coverage, and unresolved outcome. Do not replace unknown outcomes with success or fresh effects.

# Serialization

Use versioned records for scope, resource, base/current revisions, contenders, reason and evidence references. Absent evidence and known negative evidence are separate states. Preserve exact identities across migration.

# Testing

SY90-07 (NotRun) in the [owning master](../../../OFFLINE-SYNC-DESIGN.md). Assert the named transition and that refusal leaves the prior cut and owner effect unchanged.

**File-specific proposed acceptance (NotRun):** Mock contender observations refer to authority editions A and B with no matching current owner decision; conflict is unresolved and neither candidate applied.

Original acceptance trace: `SY90-07`. This is design qualification only; execution and owner acceptance remain NotRun.
