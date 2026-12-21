# Ownership

This file owns the domain application binding boundary in Offline Sync operations. Planned in the [owning master](../../../OFFLINE-SYNC-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact owning design pin: [rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md:834](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L834).

# Does not own

This file does not own Book membership, authority grants, domain effects, ledger posting, storage engines or general Runtime orchestration.

# Invariants

Leave authoritative writes to the owner. Missing reply after dispatch causes resolution, not blind resubmit.

**File-specific invariant:** Domain application report retains original scoped operation ID and independent owner-result reference. Receipt of a sync request cannot establish a domain effect or ledger posting.

# Integration

```text
Captured Book intent
   ↓
Offline Sync operations/domain_application_binding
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

**File-specific proposed acceptance (NotRun):** Toy operation O has sync storage acceptance observation and no owner result; report Applied Unknown, no domain action or posting performed.

Original acceptance trace: `SY90-01`. This is design qualification only; execution and owner acceptance remain NotRun.
