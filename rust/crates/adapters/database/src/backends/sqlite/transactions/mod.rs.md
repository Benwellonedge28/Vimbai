# Ownership

This file owns the planned `src/backends/sqlite/transactions/mod.rs` responsibility in the [Database design](../../../../DATABASE-DESIGN.md). State supported concurrency and durability modes before read or mutation begins; assert results by authoritative evidence.

No Rust source exists at this planned path in the verified revision.

Exact planned placement: [pinned master](../../../../DATABASE-DESIGN.md) at source line 527; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own application access policy, cryptographic primitives, authority issuance, source-domain accounting meaning or the business decision to post or move money.

# Invariants

State supported concurrency and durability modes before read or mutation begins; assert results by authoritative evidence. Qualify the applicable `BookScope, EffectId, ExpectedRevision, JournalReceiptRef` at current scope, role and provider epoch. Return typed observed state and evidence; no alternate provider or weaker behavior is selected after a refusal.

Reconciliation rule: The local facade records committed, rolled back and unknown outcomes as distinct. Direct child contracts: `busy_handling.rs`, `commit.rs`, `immediate_transaction.rs`, `read_transaction.rs`, `rollback.rs`, `savepoint.rs`, `transaction_verification.rs`, `write_transaction.rs`.

# Integration

```text
Qualified local transaction or ledger append
   ↓
Database adapter backends/sqlite/transactions/mod
   ↓
SQLite committed receipt or unresolved result
```

Maintain existing route and data schema compatibility until independent provider parity evidence exists. A new named module alone does not qualify support.

# Scalability

No semantic limit is imposed on the number of records, Books or historical operations. Constrain execution using configured per-work budgets and stable, cut-bound continuation. An incomplete stream or partial set is not a qualified result.

# Determinism

Use fixed operation identity, authorized scope, expected revision and pinned cut for logical results. Provider scheduling and physical row order never decide posting eligibility, stable projection ordering or migration equivalence.

# Resource safety

Use safe Rust and established provider libraries. Track reservation and cancellation separately from operation outcome; do not leak pooled sessions, raw secrets or unrestricted queries. Stage before irreversible publication and verify isolated evidence.

# Errors

Distinguish `Busy, HeadConflict or OutcomeUnknown` and invalid input. Known precommit rejection is not identical to unknown post-submit outcome; retain original key and reconcile through verified provider lookup.

# Serialization

Version the relevant `BookScope, EffectId, ExpectedRevision, JournalReceiptRef`; encode exact IDs, units and Money without rounding, and preserve absent, explicit null and zero. Public provider results expose safe evidence references instead of credentials, connection strings or raw records.

# Testing

File-specific proposed acceptance (NotRun): Three synthetic receipts show commit, rollback and missing outcome; expect three distinct statuses.

Run [DB109-11](../../../../DATABASE-PROVIDER-ACCEPTANCE-109.md#db109-11) and module-specific checks for this rule: State supported concurrency and durability modes before read or mutation begins; assert results by authoritative evidence. Use real supported provider fixtures for storage qualification; simulated success is insufficient. New behavior is NotRun.
