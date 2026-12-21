<!-- Execute; planned design only, no implementation claimed. -->

# Ownership

This file owns the execute boundary in Database adapter transactions. Planned in the [owning master](../../../DATABASE-DESIGN.md) at 2187ba166dcc, not implemented at that pin. The pinned owner design declares `src/transactions/lifecycle/execute.rs` at line 1318.

# Does not own

This file does not own Book authority, financial recognition, Ledger Core posting rules, provider policy, or Runtime scheduling.

# Invariants

Evaluate checked scoped writes in declared order; never make network calls inside the store transaction.

# Integration

~~~text
Scoped write and consistency requirements
   ↓
Execute
   ↓
Qualified backend and owner reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible transactions records. Reserve bounded memory, work and storage by scope and continue from a verified checkpoint when constrained.

# Determinism

Pin policy, selection, generation and established source order. Wall time, response order and ephemeral attempt ID cannot replace owner evidence.

# Resource safety

Use Safe Rust with scoped native tasks. Reserve bytes before decode, release permits once, and perform external waits outside mutation locks. Logs must not preserve private payloads.

# Errors

Distinguish scope refusal, stale generation, identity conflict, missing coverage, and unresolved outcome. Do not replace unknown outcomes with success or fresh effects.

# Serialization

Use versioned records for Scope, transaction ID, original operation, isolation, participating stores and commitment receipt. Absent evidence and known negative evidence are separate states. Preserve exact identities across migration.

# Testing

**Proposed; NotRun.** Given Backend commits the intended write but connection closes before reply. Expected: Original-key lookup returns a matching receipt; the write is not performed twice. Test the original outcome at this module boundary; retain prior source state when local qualification refuses.
