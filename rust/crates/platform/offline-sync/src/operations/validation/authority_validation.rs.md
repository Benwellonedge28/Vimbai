# Ownership

This file owns the authority validation boundary in Offline Sync operations. Planned in the [owning master](../../../OFFLINE-SYNC-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact owning design pin: [rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md:827](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L827).

# Does not own

This file does not own Book membership, authority grants, domain effects, ledger posting, storage engines or general Runtime orchestration.

# Invariants

Check current actor, Book and device generation at protected apply, not merely when a replica initially saved a draft.

**File-specific invariant:** Operation validation consumes independently supplied current owner scope decision, not data transport or historical membership observation. Missing or mismatched current result blocks application.

# Integration

```text
Captured Book intent
   ↓
Offline Sync operations/authority_validation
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

**File-specific proposed acceptance (NotRun):** Toy operation names Book A and edition 2 but owner qualification names edition 1. Return stale refusal and retain original draft; no effect.

Original acceptance trace: `SY90-01`. This is design qualification only; execution and owner acceptance remain NotRun.
