# Ownership

This file owns the classification validation boundary in Offline Sync operations. Planned in the [owning master](../../../OFFLINE-SYNC-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact owning design pin: [rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md:820](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L820).

# Does not own

This file does not own Book membership, authority grants, domain effects, ledger posting, storage engines or general Runtime orchestration.

# Invariants

Confirm claimed offline eligibility from current contract. Payload cannot mark a protected command as mergeable.

**File-specific invariant:** A declared classification must match current owner contract edition and explicitly qualified family. Unsupported or missing classification is refused rather than treated as ordinary update.

# Integration

```text
Captured Book intent
   ↓
Offline Sync operations/classification_validation
   ↓
Domain application port
```

# Scalability

No semantic limit is imposed on eligible operations records. Reserve bounded memory, work and storage by scope and continue from a verified checkpoint when constrained.

# Determinism

Pin policy, selection, generation and established source order. Wall time, response order and ephemeral attempt ID cannot replace owner evidence.

# Resource safety

Use Safe Rust with scoped native tasks. Reserve bytes before decode, release permits once, and perform external waits outside mutation locks. Logs must not preserve private payloads.

# Errors

Distinguish scope refusal, stale generation, identity conflict, missing coverage, and unresolved outcome. Do not replace unknown outcomes with success or fresh effects.

# Serialization

Use versioned records for Book, device generation, original operation, predecessor, digest, status and owner receipt. Absent evidence and known negative evidence are separate states. Preserve exact identities across migration.

# Testing

SY90-01 (NotRun) in the [owning master](../../../OFFLINE-SYNC-DESIGN.md). Assert the named transition and that refusal leaves the prior cut and owner effect unchanged.

**File-specific proposed acceptance (NotRun):** Fixture classification names family F2 while owner contract report identifies F1 only. Return unsupported, retain original pending operation and no application.

Original acceptance trace: `SY90-01`. This is design qualification only; execution and owner acceptance remain NotRun.
