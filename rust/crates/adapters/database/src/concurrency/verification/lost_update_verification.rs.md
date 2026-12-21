# Ownership

This file owns the lost update verification boundary in Database adapter concurrency. Planned in the [owning master](../../../DATABASE-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact planned placement: [pinned master](../../../DATABASE-DESIGN.md) at source line 1420; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Book authority, financial recognition, Ledger Core posting rules, provider policy, or Runtime scheduling.

# Invariants

Run equal-base concurrent replacements; accept one and preserve losing intent explicitly.

Reconciliation rule: Lost update fixture compares original expected revision and observed successor references; absent response is not proof of applied count.

# Integration

```text
Authorized conditional mutation
   ↓
Database adapter concurrency/lost_update_verification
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

File-specific proposed acceptance (NotRun): Fake records show source revision 4, observed revision 5, second attempt response absent; return observed one and unresolved second.

DB91-02 (NotRun) in the [owning master](../../../DATABASE-DESIGN.md). Assert the named transition and that refusal leaves the prior cut and owner effect unchanged.
