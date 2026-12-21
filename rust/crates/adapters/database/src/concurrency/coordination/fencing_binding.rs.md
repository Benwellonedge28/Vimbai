# Ownership

This file owns the fencing binding boundary in Database adapter concurrency. Planned in the [owning master](../../../DATABASE-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact planned placement: [pinned master](../../../DATABASE-DESIGN.md) at source line 1408; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Book authority, financial recognition, Ledger Core posting rules, provider policy, or Runtime scheduling.

# Invariants

Reject stale writer epoch in the same transaction as the intended write.

Reconciliation rule: An opaque supplied coordination evidence reference carries original source revision and observation grade, not a newly granted authority.

# Integration

```text
Authorized conditional mutation
   ↓
Database adapter concurrency/fencing_binding
   ↓
Fenced transaction and conflict resolver
```

# Scalability

No semantic limit is imposed on eligible concurrency records. Reserve bounded memory, work and storage by scope and continue from a verified checkpoint when constrained.

# Determinism

Pin policy, selection, generation and established source order. Wall time, response order and ephemeral attempt ID cannot replace owner evidence.

# Resource safety

Use Safe Rust with scoped native tasks. Reserve bytes before decode, release permits once, and perform external waits outside mutation locks. Logs must not preserve private payloads.

# Errors

Distinguish scope refusal, stale generation, identity conflict, missing coverage, and unresolved outcome. Do not replace unknown outcomes with success or fresh effects.

# Serialization

Use versioned records for Book, protected resource, expected revision, lease generation and outcome. Absent evidence and known negative evidence are separate states. Preserve exact identities across migration.

# Testing

Historical named case `DB91-02` (NotRun), exact verified owner master line 4652; [owner master](../../../DATABASE-DESIGN.md).

File-specific proposed acceptance (NotRun): Fake observation records reference F1 at revision R1 and another at R2 with missing result; distinguish them without producing any write outcome.

DB91-02 (NotRun) in the [owning master](../../../DATABASE-DESIGN.md). Assert the named transition and that refusal leaves the prior cut and owner effect unchanged.
