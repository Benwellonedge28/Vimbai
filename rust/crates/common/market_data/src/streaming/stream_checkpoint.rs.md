<!-- Stream checkpoint scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the stream checkpoint contract for Market Data `streaming`. The pinned owner design declares `src/streaming/stream_checkpoint.rs` at line 817.

# Does not own

This file does not own trade decisions, application mutations, treatment or causal claims, or downstream authoritative posting.

# Invariants

A late correction creates a new as-of view without altering old report inputs; chunk resumption is bounded and respects source rights. Last-known values remain explicitly stale. For stream checkpoint, preserve original record and event IDs, cutoff and last durable state. Resume within scope; late facts create newer revisions rather than rewriting frozen historical views.

# Integration

~~~text
frozen source cursor, policy edition and accepted observation log
   ↓
Stream checkpoint scoped evidence
   ↓
replayable snapshots and stale-aware consumers
~~~

# Scalability

No semantic limit is imposed on eligible stream checkpoint work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleCursor`, `CutoffMismatch`, `MissingRevision`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `event_time`, `ingested_at`, `as_of`, `revision`, `opaque_cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Hold a stream readback snapshot through sequence 3 for one source edition. Restart from marker and list only later matching scope; an edition mismatch triggers unusable checkpoint rather than merge.
