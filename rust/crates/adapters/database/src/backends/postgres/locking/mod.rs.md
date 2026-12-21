# Ownership

This file owns the planned `src/backends/postgres/locking/mod.rs` responsibility in the [Database design](../../../../DATABASE-DESIGN.md). Expose declared lock protocols and status separately from authoritative constraints and revision validation.

No Rust source exists at this planned path in the verified revision.

Exact planned placement: [pinned master](../../../../DATABASE-DESIGN.md) at source line 703; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own application access policy, cryptographic primitives, authority issuance, source-domain accounting meaning or the business decision to post or move money.

# Invariants

Expose declared lock protocols and status separately from authoritative constraints and revision validation. Qualify the applicable `BookScope, ExpectedRevision, EffectId, LedgerReceiptRef` at current scope, role and provider epoch. Return typed observed state and evidence; no alternate provider or weaker behavior is selected after a refusal.

Reconciliation rule: The lock facade exposes acquisition outcome separately from requested locks and transaction completion. Direct child contracts: `advisory_lock_binding.rs`, `book_lock.rs`, `deadlock_detection.rs`, `lock_ordering.rs`, `lock_timeout.rs`, `lock_verification.rs`, `row_lock.rs`.

# Integration

```text
Ledger Services intent or scoped write
   ↓
Database adapter backends/postgres/locking/mod
   ↓
Verified provider mutation outcome
```

Maintain existing route and data schema compatibility until independent provider parity evidence exists. A new named module alone does not qualify support.

# Scalability

No semantic limit is imposed on the number of records, Books or historical operations. Constrain execution using configured per-work budgets and stable, cut-bound continuation. An incomplete stream or partial set is not a qualified result.

# Determinism

Use fixed operation identity, authorized scope, expected revision and pinned cut for logical results. Provider scheduling and physical row order never decide posting eligibility, stable projection ordering or migration equivalence.

# Resource safety

Use safe Rust and established provider libraries. Track reservation and cancellation separately from operation outcome; do not leak pooled sessions, raw secrets or unrestricted queries. Stage before irreversible publication and verify isolated evidence.

# Errors

Distinguish `KnownAbort, RevisionConflict or OutcomeUnknown` and invalid input. Known precommit rejection is not identical to unknown post-submit outcome; retain original key and reconcile through verified provider lookup.

# Serialization

Version the relevant `BookScope, ExpectedRevision, EffectId, LedgerReceiptRef`; encode exact IDs, units and Money without rounding, and preserve absent, explicit null and zero. Public provider results expose safe evidence references instead of credentials, connection strings or raw records.

# Testing

File-specific proposed acceptance (NotRun): Two synthetic requests target record A at version 2; refused second request must not claim lock or commit.

Run [DB109-06](../../../../DATABASE-PROVIDER-ACCEPTANCE-109.md#db109-06) and module-specific checks for this rule: Expose declared lock protocols and status separately from authoritative constraints and revision validation. Use real supported provider fixtures for storage qualification; simulated success is insufficient. New behavior is NotRun.
