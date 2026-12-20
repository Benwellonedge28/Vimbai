<!-- Adjusted close scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the adjusted close contract for Market Data `equities`. The pinned owner design declares `src/equities/adjusted_close.rs` at line 530.

# Does not own

This file does not own legal interpretation, live provider effects, investment or settlement decisions, or downstream authoritative posting.

# Invariants

Distinguish adjusted versus unadjusted, expected versus observed, explicitly inverted pairs and one-off actions. Rates cannot be invented for unsupported symbols. For adjusted close, bind the equities record to its subject scope, typed units, source edition and business cutoff. Missing or conflicting input remains unqualified.

# Integration

~~~text
versioned specialist source snapshots
   ↓
Adjusted close scoped evidence
   ↓
authorized market references
~~~

# Scalability

No semantic limit is imposed on eligible adjusted close work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedPair`, `UnknownActionBasis`, `StaleObservation`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `series_id`, `event_kind`, `value_unit`, `basis_ref`, `observation_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Prior close 100 and adjustment factor 0.5 yield derived adjusted close 50 under edition E1. Correcting the factor to 0.4 produces revision E2, not an edit to the unadjusted close or prior result.
