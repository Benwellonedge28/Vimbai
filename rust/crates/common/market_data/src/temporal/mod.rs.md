<!-- Src Temporal composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src temporal module surface and declared child composition, including `effective_time.rs`, `knowledge_time.rs`, `observation_time.rs`, `publication_time.rs`, `receipt_time.rs`, `sequence.rs`, `temporal_resolution.rs`, `valid_interval.rs`, `watermark.rs`. The pinned owner design declares `src/temporal/mod.rs` at line 771.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

A late correction creates a new as-of view without altering old report inputs; chunk resumption is bounded and respects source rights. Last-known values remain explicitly stale. Expose only the mapped local interfaces: `effective_time.rs`, `knowledge_time.rs`, `observation_time.rs`, `publication_time.rs`, `receipt_time.rs`, `sequence.rs`, `temporal_resolution.rs`, `valid_interval.rs`, `watermark.rs`. Importing the module makes no provider call and records no financial effect. Keep the previously verified interfaces `effective_time.rs`, `knowledge_time.rs`, `observation_time.rs`, `publication_time.rs`, `receipt_time.rs`, `sequence.rs`, `temporal_resolution.rs`, `valid_interval.rs`, `watermark.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
frozen source cursor, policy edition and accepted observation log
   ↓
Src Temporal composition boundary
   ↓
replayable snapshots and stale-aware consumers
~~~

# Scalability

No semantic limit is imposed on eligible temporal module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleCursor`, `CutoffMismatch`, `MissingRevision`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `event_time`, `ingested_at`, `as_of`, `revision`, `opaque_cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A correction ingested February 1 for January 29 does not change a historical view frozen January 31; a later as-of view shows the new revision. Exercise the composition with the verified neighboring interfaces `effective_time.rs`, `knowledge_time.rs`, `observation_time.rs`, `publication_time.rs`, `receipt_time.rs`, `sequence.rs`, `temporal_resolution.rs`, `valid_interval.rs`, `watermark.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
