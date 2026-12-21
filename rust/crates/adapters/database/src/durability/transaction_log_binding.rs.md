# Ownership

This file owns the transaction log binding boundary in Database adapter durability. Planned in the [owning master](../../DATABASE-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact planned location: [pinned master](../../DATABASE-DESIGN.md) line 2225; design only, not implementation or execution evidence.

# Does not own

This file does not own Book authority, financial recognition, Ledger Core posting rules, provider policy, or Runtime scheduling.

# Invariants

Carry qualified log position and generation, no cross-store atomic implication.

Reconciliation rule: Log observation identifies original transaction reference and cut; no causal equivalence is inferred from adjacent log entries alone.

# Integration

```text
Storage commit and persistence evidence
   ↓
Database adapter durability/transaction_log_binding
   ↓
Domain outcome qualification
```

# Scalability

No semantic limit is imposed on eligible durability records. Reserve bounded memory, work and storage by scope and continue from a verified checkpoint when constrained.

# Determinism

Pin policy, selection, generation and established source order. Wall time, response order and ephemeral attempt ID cannot replace owner evidence.

# Resource safety

Use Safe Rust with scoped native tasks. Reserve bytes before decode, release permits once, and perform external waits outside mutation locks. Logs must not preserve private payloads.

# Errors

Distinguish scope refusal, stale generation, identity conflict, missing coverage, and unresolved outcome. Do not replace unknown outcomes with success or fresh effects.

# Serialization

Use versioned records for durability profile, backing store, barrier proof, transaction and source position. Absent evidence and known negative evidence are separate states. Preserve exact identities across migration.

# Testing

Historical named case `DB91-06` (NotRun), verified [catalogue](../../DATABASE-DESIGN.md) line 4656.

File-specific proposed acceptance (NotRun): Record T7 has confirmed cut C2 while next entry T8 is incomplete; retain T7 confirmation but T8 unknown.

DB91-06 (NotRun) in the [owning master](../../DATABASE-DESIGN.md). Assert the named transition and that refusal leaves the prior cut and owner effect unchanged.
