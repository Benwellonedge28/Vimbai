# Ownership

This file owns the transaction context boundary in Database adapter transactions. Planned in the [owning master](../../DATABASE-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact planned location: [pinned master](../../DATABASE-DESIGN.md) line 1308; design only, not implementation or execution evidence.

# Does not own

This file does not own Book authority, financial recognition, Ledger Core posting rules, provider policy, or Runtime scheduling.

# Invariants

Freeze requested isolation, Book and owner epoch at admission; no live change mid-transaction.

Reconciliation rule: Transaction context preserves original operation ID, declared capability and observed starting revision.

# Integration

```text
Scoped write and consistency requirements
   ↓
Database adapter transactions/transaction_context
   ↓
Qualified backend and owner reconciliation
```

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

Historical named case `DB91-01` (NotRun), verified [catalogue](../../DATABASE-DESIGN.md) line 4651.

File-specific proposed acceptance (NotRun): Contexts X1 and X2 share display label but reference T1/R3 and T2/R4; retain exact separate identities and cuts.

DB91-01 (NotRun) in the [owning master](../../DATABASE-DESIGN.md). Assert the named transition and that refusal leaves the prior cut and owner effect unchanged.
