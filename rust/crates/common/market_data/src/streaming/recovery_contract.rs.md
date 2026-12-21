<!-- Recovery contract scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the recovery contract contract for Market Data `streaming`. The pinned owner design declares `src/streaming/recovery_contract.rs` at line 823.

# Does not own

This file does not own trade decisions, application mutations, treatment or causal claims, or downstream authoritative posting.

# Invariants

A late correction creates a new as-of view without altering old report inputs; chunk resumption is bounded and respects source rights. Last-known values remain explicitly stale. For recovery contract, preserve original record and event IDs, cutoff and last durable state. Resume within scope; late facts create newer revisions rather than rewriting frozen historical views.

# Integration

~~~text
frozen source cursor, policy edition and accepted observation log
   ↓
Recovery contract scoped evidence
   ↓
replayable snapshots and stale-aware consumers
~~~

# Scalability

No semantic limit is imposed on eligible recovery contract work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleCursor`, `CutoffMismatch`, `MissingRevision`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `event_time`, `ingested_at`, `as_of`, `revision`, `opaque_cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Qualified snapshot E1 through source sequence 8 and subsequent resumed candidate 10 leave sequence 9 unresolved. Continue from the original verified cut or mark incomplete; don't reset to a different provider.
