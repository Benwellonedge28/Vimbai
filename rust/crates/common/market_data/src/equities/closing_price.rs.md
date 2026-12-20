<!-- Closing price scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the closing price contract for Market Data `equities`. The pinned owner design declares `src/equities/closing_price.rs` at line 529.

# Does not own

This file does not own legal interpretation, live provider effects, investment or settlement decisions, or downstream authoritative posting.

# Invariants

Distinguish adjusted versus unadjusted, expected versus observed, explicitly inverted pairs and one-off actions. Rates cannot be invented for unsupported symbols. For closing price, bind canonical instrument, quote convention, observed time and original provider edition. Missing sides or source sequence gaps may not masquerade as complete data.

# Integration

~~~text
versioned specialist source snapshots
   ↓
Closing price scoped evidence
   ↓
authorized market references
~~~

# Scalability

No semantic limit is imposed on eligible closing price work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedPair`, `UnknownActionBasis`, `StaleObservation`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `series_id`, `event_kind`, `value_unit`, `basis_ref`, `observation_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Closing observation of 110 for venue A must not be combined with later reading 114 for venue B. A cut that omits venue preserves ambiguity rather than picking the latest.
