<!-- Posting identity guard; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/backends/sqlite/journal_persistence/posting_identity_guard.rs` responsibility in the [Database design](../../../../DATABASE-DESIGN.md). Require unique Book-scoped operation key and exact canonical payload on authorized replay. No Rust source exists at this planned path in the verified revision. The pinned owner design declares `src/backends/sqlite/journal_persistence/posting_identity_guard.rs` at line 574.

# Does not own

This file does not own application access policy, cryptographic primitives, authority issuance, source-domain accounting meaning or the business decision to post or move money.

# Invariants

An original identity remains stable across reopen and distinguishes a replay from separate scoped work. Require unique Book-scoped operation key and exact canonical payload on authorized replay. Qualify the applicable `BookScope, EffectId, ExpectedRevision, JournalReceiptRef` at current scope, role and provider epoch. Return typed observed state and evidence; no alternate provider or weaker behavior is selected after a refusal.

# Integration

~~~text
Qualified local transaction or ledger append
   ↓
Posting identity guard
   ↓
SQLite committed receipt or unresolved result
~~~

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

**Proposed; NotRun.** Archived integration scenario: Sqlite Transaction  /  NotRun. Exercise separate on-disk writer connections against one expected head, verify a single committed winner and recover it after reply loss by the original effect ID. A busy wait is not a committed effect. Isolated module check: Persist one toy result, close the test store, replay the original identity, and verify exactly one same-scope owner result across reopen.
