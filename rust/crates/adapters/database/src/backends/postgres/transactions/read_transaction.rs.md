<!-- Read transaction; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/backends/postgres/transactions/read_transaction.rs` responsibility in the Database design. Use a pinned cut and authorized role; close or cancel read transaction when cursor is ended under explicit retention rules. The planned target `src/backends/postgres/transactions/read_transaction.rs` is declared in its pinned owner design, line 692.

# Does not own

This file does not own application access policy, cryptographic primitives, authority issuance, source-domain accounting meaning or the business decision to post or move money.

# Invariants

Use a pinned cut and authorized role; close or cancel read transaction when cursor is ended under explicit retention rules. Qualify the applicable `BookScope, ExpectedRevision, EffectId, LedgerReceiptRef` at current scope, role and provider epoch. Return typed observed state and evidence; no alternate provider or weaker behavior is selected after a refusal.

# Integration

~~~text
Ledger Services intent or scoped write
   ↓
Read transaction
   ↓
Verified provider mutation outcome
~~~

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

**Proposed; NotRun.** Fixture expected outcome: Two concurrent writers present the same predecessor; one succeeds and the other preserves original conflict evidence. Discard reply to the winning effect and recover exactly one matching receipt. Module assertion: While the concurrent-writer fixture advances its head, an already admitted read retains its original cut; release its lease when the cursor closes.
