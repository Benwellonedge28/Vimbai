# Ownership

This file owns the book coordination boundary in Database adapter concurrency. Planned in the [owning master](../../../DATABASE-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact planned placement: [pinned master](../../../DATABASE-DESIGN.md) at source line 1404; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Book authority, financial recognition, Ledger Core posting rules, provider policy, or Runtime scheduling.

# Invariants

Serialize conflicting writers for one Book while unrelated Books continue natively concurrently.

Reconciliation rule: Book coordination observations retain distinct Book identity and source revision; coincidentally equal labels or timestamps do not imply shared state.

# Integration

```text
Authorized conditional mutation
   ↓
Database adapter concurrency/book_coordination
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

File-specific proposed acceptance (NotRun): Two synthetic Books with same label and different stable IDs have observations at revisions R1 and R2; preserve identities and grades.

DB91-02 (NotRun) in the [owning master](../../../DATABASE-DESIGN.md). Assert the named transition and that refusal leaves the prior cut and owner effect unchanged.
