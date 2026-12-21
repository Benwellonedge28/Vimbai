<!-- Market session awareness scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the market session awareness contract for Market Data `freshness`. The pinned owner design declares `src/freshness/market_session_awareness.rs` at line 848.

# Does not own

This file does not own legal interpretation, live provider effects, investment or settlement decisions, or downstream authoritative posting.

# Invariants

A late correction creates a new as-of view without altering old report inputs; chunk resumption is bounded and respects source rights. Last-known values remain explicitly stale. For market session awareness, bind canonical instrument, quote convention, observed time and original provider edition. Missing sides or source sequence gaps may not masquerade as complete data.

# Integration

~~~text
frozen source cursor, policy edition and accepted observation log
   ↓
Market session awareness scoped evidence
   ↓
replayable snapshots and stale-aware consumers
~~~

# Scalability

No semantic limit is imposed on eligible market session awareness work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleCursor`, `CutoffMismatch`, `MissingRevision`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `event_time`, `ingested_at`, `as_of`, `revision`, `opaque_cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Identify a supplied calendar edition where 12:00 falls in a closed interval. Report closed under that edition; with calendar unknown report indeterminate, not regular session.
