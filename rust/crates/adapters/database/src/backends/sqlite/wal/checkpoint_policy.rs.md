<!-- Checkpoint policy; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/backends/sqlite/wal/checkpoint_policy.rs` responsibility in the Database design. Schedule qualified checkpoints under declared workload and durability, separating automatic work from approved manual disruption. The pinned owner design declares `src/backends/sqlite/wal/checkpoint_policy.rs` at line 566.

# Does not own

This file does not own application access policy, cryptographic primitives, authority issuance, source-domain accounting meaning or the business decision to post or move money.

# Invariants

Schedule qualified checkpoints under declared workload and durability, separating automatic work from approved manual disruption. Qualify the applicable `DatabaseGeneration, BookScope, BackupRef, RecoveryCut` at current scope, role and provider epoch. Return typed observed state and evidence; no alternate provider or weaker behavior is selected after a refusal.

# Integration

~~~text
Authorized original SQLite generation and backup
   ↓
Checkpoint policy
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

**Proposed; NotRun.** Fixture expected outcome: Restore while committed data still needs WAL context. Refuse standalone publication until independent reopen sees the committed rows and verified profile no longer requires the missing sidecar. Module assertion: Do not publish a checkpoint-ready observation when qualified read pins still require absent WAL context. Keep attempted manual checkpoint distinct from durable generation coverage.
