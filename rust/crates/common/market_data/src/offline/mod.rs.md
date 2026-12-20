<!-- Src Offline interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `availability_status.rs`, `manual_observation.rs`, `offline_snapshot.rs`, `reconciliation_contract.rs`. The pinned owner design declares `src/offline/mod.rs` at line 932.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

A late correction creates a new as-of view without altering old report inputs; chunk resumption is bounded and respects source rights. Last-known values remain explicitly stale. Expose only the mapped local interfaces: `availability_status.rs`, `local_import.rs`, `manual_observation.rs`, `manual_source.rs`, `offline_dataset.rs`, `offline_snapshot.rs`, `reconciliation_contract.rs`, `synchronisation_manifest.rs`. Importing the module makes no provider call and records no financial effect. Verify the declared composition of these previously qualified child contracts: `availability_status.rs`, `manual_observation.rs`, `offline_snapshot.rs`, `reconciliation_contract.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
frozen source cursor, policy edition and accepted observation log
   ↓
Src Offline interface composition
   ↓
replayable snapshots and stale-aware consumers
~~~

# Scalability

No semantic limit is imposed on eligible offline module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleCursor`, `CutoffMismatch`, `MissingRevision`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `event_time`, `ingested_at`, `as_of`, `revision`, `opaque_cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A correction ingested February 1 for January 29 does not change a historical view frozen January 31; a later as-of view shows the new revision. For this module, compare closure over `availability_status.rs`, `manual_observation.rs`, `offline_snapshot.rs`, `reconciliation_contract.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
