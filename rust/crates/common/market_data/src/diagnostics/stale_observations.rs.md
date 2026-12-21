<!-- Stale observations scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the stale observations contract for Market Data `diagnostics`. The pinned owner design declares `src/diagnostics/stale_observations.rs` at line 1053.

# Does not own

This file does not own legal interpretation, live provider effects, investment or settlement decisions, or downstream authoritative posting.

# Invariants

A late correction creates a new as-of view without altering old report inputs; chunk resumption is bounded and respects source rights. Last-known values remain explicitly stale. For stale observations, bind the diagnostics record to its subject scope, typed units, source edition and business cutoff. Missing or conflicting input remains unqualified.

# Integration

~~~text
frozen source cursor, policy edition and accepted observation log
   ↓
Stale observations scoped evidence
   ↓
replayable snapshots and stale-aware consumers
~~~

# Scalability

No semantic limit is imposed on eligible stale observations work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleCursor`, `CutoffMismatch`, `MissingRevision`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `event_time`, `ingested_at`, `as_of`, `revision`, `opaque_cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At cutoff 10:15 an observation at 09:00 fails the supplied 30-minute freshness budget. Report stale without changing its observed timestamp or inferring the market is closed.
