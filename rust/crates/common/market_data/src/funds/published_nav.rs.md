<!-- Published nav scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the published nav contract for Market Data `funds`. The pinned owner design declares `src/funds/published_nav.rs` at line 550.

# Does not own

This file does not own legal interpretation, live provider effects, investment or settlement decisions, or downstream authoritative posting.

# Invariants

Distinguish adjusted versus unadjusted, expected versus observed, explicitly inverted pairs and one-off actions. Rates cannot be invented for unsupported symbols. For published nav, enforce data-use scope and current authorization at the destination. An eligible source or locally cached record does not imply redistribution rights.

# Integration

~~~text
versioned specialist source snapshots
   ↓
Published nav scoped evidence
   ↓
authorized market references
~~~

# Scalability

No semantic limit is imposed on eligible published nav work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedPair`, `UnknownActionBasis`, `StaleObservation`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `series_id`, `event_kind`, `value_unit`, `basis_ref`, `observation_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A published NAV 9.125 and a candidate estimate 9.125 share digits but not basis. Preserve source and per-unit quantity; no estimate qualifies as a published NAV.
