<!-- Online backup; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/backends/sqlite/backup/online_backup.rs` responsibility in the [Database design](../../../../DATABASE-DESIGN.md). Use official SQLite backup support where available and verify independent target read at the captured cut, not raw copying of an active database. No Rust source exists at this planned path in the verified revision. The pinned owner design declares `src/backends/sqlite/backup/online_backup.rs` at line 588.

# Does not own

This file does not own application access policy, cryptographic primitives, authority issuance, source-domain accounting meaning or the business decision to post or move money.

# Invariants

Online capture identifies one coherent snapshot, preserving pending writes as outside that declared immutable cut. Use official SQLite backup support where available and verify independent target read at the captured cut, not raw copying of an active database. Qualify the applicable `DatabaseGeneration, BookScope, BackupRef, RecoveryCut` at current scope, role and provider epoch. Return typed observed state and evidence; no alternate provider or weaker behavior is selected after a refusal.

# Integration

~~~text
Authorized original SQLite generation and backup
   ↓
Online backup
   ↓
Qualified staged SQLite restore
~~~

# Scalability

No semantic limit is imposed on the number of records, Books or historical operations. Constrain execution using configured per-work budgets and stable, cut-bound continuation. An incomplete stream or partial set is not a qualified result.

# Determinism

Use fixed operation identity, authorized scope, expected revision and pinned cut for logical results. Provider scheduling and physical row order never decide posting eligibility, stable projection ordering or migration equivalence.

# Resource safety

Use safe Rust and established provider libraries. Track reservation and cancellation separately from operation outcome; do not leak pooled sessions, raw secrets or unrestricted queries. Stage before irreversible publication and verify isolated evidence.

# Errors

Distinguish `MissingWalContext, CheckpointBusy or VerificationIncomplete` and invalid input. Known precommit rejection is not identical to unknown post-submit outcome; retain original key and reconcile through verified provider lookup.

# Serialization

Version the relevant `DatabaseGeneration, BookScope, BackupRef, RecoveryCut`; encode exact IDs, units and Money without rounding, and preserve absent, explicit null and zero. Public provider results expose safe evidence references instead of credentials, connection strings or raw records.

# Testing

**Proposed; NotRun.** Archived integration scenario: **Sqlite Recovery  /  NotRun.** Restore while committed data still needs WAL context. Refuse standalone publication until independent reopen sees the committed rows and verified profile no longer requires the missing sidecar. Isolated module check: Read backup C12 while a synthetic transaction commits C13; C12 excludes the C13 row and remains unchanged after replay.
