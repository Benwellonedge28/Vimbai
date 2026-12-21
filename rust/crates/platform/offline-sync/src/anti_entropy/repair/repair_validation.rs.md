# Ownership

This file owns the repair validation boundary in Offline Sync anti entropy. Planned in the [owning master](../../../OFFLINE-SYNC-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact owning design pin: [rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md:1453](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L1453).

# Does not own

This file does not own Book membership, authority grants, domain effects, ledger posting, storage engines or general Runtime orchestration.

# Invariants

Verify Book, selection, current authority and completeness before accepting replacement material.

**File-specific invariant:** A repair candidate with incomplete matching owner-provided scope and coverage evidence remains staged. It may not replace current qualified replica observation or owner records.

# Integration

```text
Pinned inventories for the same scope
   ↓
Offline Sync anti_entropy/repair_validation
   ↓
Repair work and evidence reconciliation
```

# Scalability

No semantic limit is imposed on eligible anti entropy records. Reserve bounded memory, work and storage by scope and continue from a verified checkpoint when constrained.

# Determinism

Pin policy, selection, generation and established source order. Wall time, response order and ephemeral attempt ID cannot replace owner evidence.

# Resource safety

Use Safe Rust with scoped native tasks. Reserve bytes before decode, release permits once, and perform external waits outside mutation locks. Logs must not preserve private payloads.

# Errors

Distinguish scope refusal, stale generation, identity conflict, missing coverage, and unresolved outcome. Do not replace unknown outcomes with success or fresh effects.

# Serialization

Use versioned records for authorized inventory, pinned range, cut, digest version, mismatch and repair proof. Absent evidence and known negative evidence are separate states. Preserve exact identities across migration.

# Testing

SY90-08 (NotRun) in the [owning master](../../../OFFLINE-SYNC-DESIGN.md). Assert the named transition and that refusal leaves the prior cut and owner effect unchanged.

**File-specific proposed acceptance (NotRun):** Toy candidate range A–C has verified observations for A and C but B absent; report Incomplete, prior replica descriptor unchanged.

Original acceptance trace: `SY90-08`. This is design qualification only; execution and owner acceptance remain NotRun.
