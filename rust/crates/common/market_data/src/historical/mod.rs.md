<!-- Src Historical module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named historical module interfaces, including `data_vintage.rs`, `historical_market.rs`, `historical_observation.rs`, `historical_reconstruction.rs`, `historical_revision.rs`, `historical_series.rs`, `historical_source.rs`, `historical_symbol.rs`, `point_in_time.rs`. The pinned owner design declares `src/historical/mod.rs` at line 869.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

A late correction creates a new as-of view without altering old report inputs; chunk resumption is bounded and respects source rights. Last-known values remain explicitly stale. Expose only the mapped local interfaces: `data_vintage.rs`, `historical_market.rs`, `historical_observation.rs`, `historical_reconstruction.rs`, `historical_revision.rs`, `historical_series.rs`, `historical_source.rs`, `historical_symbol.rs`, `point_in_time.rs`. Importing the module makes no provider call and records no financial effect. Expose each previously verified child interface only in its declared role: `data_vintage.rs`, `historical_market.rs`, `historical_observation.rs`, `historical_reconstruction.rs`, `historical_revision.rs`, `historical_series.rs`, `historical_source.rs`, `historical_symbol.rs`, `point_in_time.rs`. Importing the group dispatches no work.

# Integration

~~~text
frozen source cursor, policy edition and accepted observation log
   ↓
Src Historical module boundary
   ↓
replayable snapshots and stale-aware consumers
~~~

# Scalability

No semantic limit is imposed on eligible historical module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleCursor`, `CutoffMismatch`, `MissingRevision`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `event_time`, `ingested_at`, `as_of`, `revision`, `opaque_cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A correction ingested February 1 for January 29 does not change a historical view frozen January 31; a later as-of view shows the new revision. In a synthetic composition fixture, import each previously qualified child (`data_vintage.rs`, `historical_market.rs`, `historical_observation.rs`, `historical_reconstruction.rs`, `historical_revision.rs`, `historical_series.rs`, `historical_source.rs`, `historical_symbol.rs`, `point_in_time.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
