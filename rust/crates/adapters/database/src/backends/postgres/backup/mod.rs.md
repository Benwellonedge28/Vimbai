# Ownership

This file owns the planned `src/backends/postgres/backup/mod.rs` responsibility in the [Database design](../../../../DATABASE-DESIGN.md). Separate logical, physical and recovery workflows; a server package name is not backup capability evidence.

No Rust source exists at this planned path in the verified revision.

Exact planned placement: [pinned master](../../../../DATABASE-DESIGN.md) at source line 756; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own application access policy, cryptographic primitives, authority issuance, source-domain accounting meaning or the business decision to post or move money.

# Invariants

Separate logical, physical and recovery workflows; a server package name is not backup capability evidence. Qualify the applicable `GenerationId, TimelineRef, Watermark, ArtifactRef, CapabilityEvidence` at current scope, role and provider epoch. Return typed observed state and evidence; no alternate provider or weaker behavior is selected after a refusal.

Reconciliation rule: A backup catalogue entry distinguishes archive generation, completion and independently verified restore. Direct child contracts: `logical_backup.rs`, `physical_backup_binding.rs`, `point_in_time_recovery.rs`, `restoration_verification.rs`, `wal_archive_binding.rs`.

# Integration

```text
Authorized backup/replica lineage and target evidence
   ↓
Database adapter backends/postgres/backup/mod
   ↓
Isolated recovery or verified authorized read cut
```

Maintain existing route and data schema compatibility until independent provider parity evidence exists. A new named module alone does not qualify support.

# Scalability

No semantic limit is imposed on the number of records, Books or historical operations. Constrain execution using configured per-work budgets and stable, cut-bound continuation. An incomplete stream or partial set is not a qualified result.

# Determinism

Use fixed operation identity, authorized scope, expected revision and pinned cut for logical results. Provider scheduling and physical row order never decide posting eligibility, stable projection ordering or migration equivalence.

# Resource safety

Use safe Rust and established provider libraries. Track reservation and cancellation separately from operation outcome; do not leak pooled sessions, raw secrets or unrestricted queries. Stage before irreversible publication and verify isolated evidence.

# Errors

Distinguish `IncompleteLineage, UnsafeTarget or CutUnavailable` and invalid input. Known precommit rejection is not identical to unknown post-submit outcome; retain original key and reconcile through verified provider lookup.

# Serialization

Version the relevant `GenerationId, TimelineRef, Watermark, ArtifactRef, CapabilityEvidence`; encode exact IDs, units and Money without rounding, and preserve absent, explicit null and zero. Public provider results expose safe evidence references instead of credentials, connection strings or raw records.

# Testing

File-specific proposed acceptance (NotRun): Backup B2 is recorded but restore not checked; expect created status, not recoverability qualified.

Run [DB109-08](../../../../DATABASE-PROVIDER-ACCEPTANCE-109.md#db109-08) and module-specific checks for this rule: Separate logical, physical and recovery workflows; a server package name is not backup capability evidence. Use real supported provider fixtures for storage qualification; simulated success is insufficient. New behavior is NotRun.
