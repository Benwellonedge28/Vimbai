# Ownership

This file owns the checkpoint offer boundary in Offline Sync checkpoints. Planned in the [owning master](../../../OFFLINE-SYNC-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact repository placement verified against [pinned master](../../../OFFLINE-SYNC-DESIGN.md) line 1091 for `rust/crates/platform/offline-sync/src/checkpoints/exchange/checkpoint_offer.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Book membership, authority grants, domain effects, ledger posting, storage engines or general Runtime orchestration.

# Invariants

Propose compatible cut with scope and grade; receiving an offer does not change local counters.

Reconciliation rule: An externally supplied offer record is a proposal and cannot be rendered as confirmed locally applied progress.

# Integration

```text
Qualified contiguous positions
   ↓
Offline Sync checkpoints/checkpoint_offer
   ↓
Resume planner and replica store
```

# Scalability

No semantic limit is imposed on eligible checkpoints records. Reserve bounded memory, work and storage by scope and continue from a verified checkpoint when constrained.

# Determinism

Pin policy, selection, generation and established source order. Wall time, response order and ephemeral attempt ID cannot replace owner evidence.

# Resource safety

Use Safe Rust with scoped native tasks. Reserve bytes before decode, release permits once, and perform external waits outside mutation locks. Logs must not preserve private payloads.

# Errors

Distinguish scope refusal, stale generation, identity conflict, missing coverage, and unresolved outcome. Do not replace unknown outcomes with success or fresh effects.

# Serialization

Use versioned records for scope, generation, projection, position, grade, expected revision and coverage proof. Absent evidence and known negative evidence are separate states. Preserve exact identities across migration.

# Testing

File-specific proposed acceptance (NotRun): The local observation records applied 2; an offer descriptor reports applied 4 and received 5; offer view preserves all three values distinctly, with local applied still 2.

Case trace: [OFFLINE-SYNC-DESIGN.md](../../../OFFLINE-SYNC-DESIGN.md) / SY90-05.

SY90-05 (NotRun) in the [owning master](../../../OFFLINE-SYNC-DESIGN.md). Assert the named transition and that refusal leaves the prior cut and owner effect unchanged.
