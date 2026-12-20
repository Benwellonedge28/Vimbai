<!-- Transaction Options; planned design only, no implementation claimed. -->

# Ownership

This file owns the transaction options boundary in Database adapter transactions. Planned in the [owning master](../../DATABASE-DESIGN.md) at 2187ba166dcc, not implemented at that pin. The pinned owner design declares `src/transactions/transaction_options.rs` at line 1309.

# Does not own

This file does not own Book authority, financial recognition, Ledger Core posting rules, provider policy, or Runtime scheduling.

# Invariants

Negotiate durability and isolation before opening; unsupported combinations fail without writes.

# Integration

~~~text
Scoped write and consistency requirements
   ↓
Transaction Options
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
