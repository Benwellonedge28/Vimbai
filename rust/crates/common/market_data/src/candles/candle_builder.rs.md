<!-- Candle builder scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the candle builder contract for Market Data `candles`. The pinned owner design declares `src/candles/candle_builder.rs` at line 738.

# Does not own

This file does not own legal interpretation, live provider effects, investment or settlement decisions, or downstream authoritative posting.

# Invariants

Preserve raw units, provenance and quality; high/low ordering, quote-side meaning and valid currency must be checked before promoting. No quote implies execution or settlement. For candle builder, bind the candles record to its subject scope, typed units, source edition and business cutoff. Missing or conflicting input remains unqualified.

# Integration

~~~text
raw finite market observations and approved feed schema
   ↓
Candle builder scoped evidence
   ↓
qualified observation store and valuation inputs
~~~

# Scalability

No semantic limit is imposed on eligible candle builder work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InvalidObservation`, `DuplicateConflict`, `UnknownUnits`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `observation_id`, `observed_at`, `quote_currency`, `lot_unit`, `quality_state`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Observe prices 5, 7, 4 at t1, t2, t3 within the pinned window. Expect open 5, high 7, low 4 and close 4; duplication of observation t2 must not count as a new trade or change the candle basis.
