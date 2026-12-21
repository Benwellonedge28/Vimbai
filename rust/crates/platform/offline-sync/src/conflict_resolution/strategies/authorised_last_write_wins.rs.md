# Ownership

This file owns the authorised last write wins boundary in Offline Sync conflict resolution. Planned in the [owning master](../../../OFFLINE-SYNC-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact owning design pin: [rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md:1298](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L1298).

# Does not own

This file does not own Book membership, authority grants, domain effects, ledger posting, storage engines or general Runtime orchestration.

# Invariants

Restrict to explicitly eligible fields; choose stable tie-break from canonical origin, not current clock.

**File-specific invariant:** When a data-family descriptor does not explicitly permit the named merge strategy or its qualification is unresolved, return Unsupported without choosing a winner or changing owner records.

# Integration

```text
Classified conflict and fresh authority
   ↓
Offline Sync conflict_resolution/authorised_last_write_wins
   ↓
Resource owner and evidence journal
```

# Scalability

No semantic limit is imposed on eligible conflict resolution records. Reserve bounded memory, work and storage by scope and continue from a verified checkpoint when constrained.

# Determinism

Pin policy, selection, generation and established source order. Wall time, response order and ephemeral attempt ID cannot replace owner evidence.

# Resource safety

Use Safe Rust with scoped native tasks. Reserve bytes before decode, release permits once, and perform external waits outside mutation locks. Logs must not preserve private payloads.

# Errors

Distinguish scope refusal, stale generation, identity conflict, missing coverage, and unresolved outcome. Do not replace unknown outcomes with success or fresh effects.

# Serialization

Use versioned records for conflict reference, strategy and policy revision, contender digests, actor authority and resulting receipt. Absent evidence and known negative evidence are separate states. Preserve exact identities across migration.

# Testing

SY90-07 (NotRun) in the [owning master](../../../OFFLINE-SYNC-DESIGN.md). Assert the named transition and that refusal leaves the prior cut and owner effect unchanged.

**File-specific proposed acceptance (NotRun):** Two toy contenders share a current field label, but the field-family record has no approved strategy reference. Keep both unresolved and do not overwrite either.

Original acceptance trace: `SY90-07`. This is design qualification only; execution and owner acceptance remain NotRun.
