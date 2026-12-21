<!-- Market_Data benchmark methodology reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the benchmark methodology reference contract for Market Data `benchmarks`. The planned target `src/benchmarks/benchmark_methodology_reference.rs` appears in the pinned master at source line 659.

# Does not own

This file does not own valuation, accounting, identity, trading execution, custody or transport implementation. It does not manufacture missing quotes; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Preserve raw units, provenance and quality; high/low ordering, quote-side meaning and valid currency must be checked before promoting. No quote implies execution or settlement. For benchmark methodology reference, retain accepted basis, ordered evidence and quality outcome. Empty input, verified zero, stale data and never-run processing cannot share a result status.

# Integration

~~~text
raw finite market observations and approved feed schema
   ↓
Market_Data benchmark methodology reference contract
   ↓
qualified observation store and valuation inputs
~~~

# Scalability

No semantic limit is imposed on eligible benchmark methodology reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InvalidObservation`, `DuplicateConflict`, `UnknownUnits`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `observation_id`, `observed_at`, `quote_currency`, `lot_unit`, `quality_state`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Two payloads share provider sequence but differ in price. Retain conflict and provenance, do not emit either as a newly qualified revision. Verify the benchmark methodology reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.
