<!-- Src Streaming interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `late_observation.rs`, `replay_contract.rs`, `stream_event.rs`, `stream_status.rs`. The pinned owner design declares `src/streaming/mod.rs` at line 810.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

A late correction creates a new as-of view without altering old report inputs; chunk resumption is bounded and respects source rights. Last-known values remain explicitly stale. Expose only the mapped local interfaces: `backpressure_contract.rs`, `gap_detection.rs`, `late_observation.rs`, `recovery_contract.rs`, `replay_contract.rs`, `stream_checkpoint.rs`, `stream_contract.rs`, `stream_cursor.rs`, `stream_event.rs`, `stream_sequence.rs`, `stream_status.rs`, `subscription.rs`, `subscription_filter.rs`. Importing the module makes no provider call and records no financial effect. Verify the declared composition of these previously qualified child contracts: `late_observation.rs`, `replay_contract.rs`, `stream_event.rs`, `stream_status.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
frozen source cursor, policy edition and accepted observation log
   ↓
Src Streaming interface composition
   ↓
replayable snapshots and stale-aware consumers
~~~

# Scalability

No semantic limit is imposed on eligible streaming module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleCursor`, `CutoffMismatch`, `MissingRevision`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `event_time`, `ingested_at`, `as_of`, `revision`, `opaque_cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A correction ingested February 1 for January 29 does not change a historical view frozen January 31; a later as-of view shows the new revision. For this module, compare closure over `late_observation.rs`, `replay_contract.rs`, `stream_event.rs`, `stream_status.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
