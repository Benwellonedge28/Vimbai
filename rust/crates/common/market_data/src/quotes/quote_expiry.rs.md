<!-- Quote expiry scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the quote expiry contract for Market Data `quotes`. The pinned owner design declares `src/quotes/quote_expiry.rs` at line 708.

# Does not own

This file does not own trade decisions, application mutations, treatment or causal claims, or downstream authoritative posting.

# Invariants

Preserve raw units, provenance and quality; high/low ordering, quote-side meaning and valid currency must be checked before promoting. No quote implies execution or settlement. For quote expiry, bind canonical instrument, quote convention, observed time and original provider edition. Missing sides or source sequence gaps may not masquerade as complete data.

# Integration

~~~text
raw finite market observations and approved feed schema
   ↓
Quote expiry scoped evidence
   ↓
qualified observation store and valuation inputs
~~~

# Scalability

No semantic limit is imposed on eligible quote expiry work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InvalidObservation`, `DuplicateConflict`, `UnknownUnits`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `observation_id`, `observed_at`, `quote_currency`, `lot_unit`, `quality_state`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A quote with expiry 10:00 and evaluation at 10:01 is stale under strict time comparison. A quote without declared expiry is separately unknown and not automatically current.
