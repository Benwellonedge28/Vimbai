<!-- Renewable certificate quote scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the renewable certificate quote contract for Market Data `environmental`. The pinned owner design declares `src/environmental/renewable_certificate_quote.rs` at line 584.

# Does not own

This file does not own trade decisions, application mutations, treatment or causal claims, or downstream authoritative posting.

# Invariants

Distinguish adjusted versus unadjusted, expected versus observed, explicitly inverted pairs and one-off actions. Rates cannot be invented for unsupported symbols. For renewable certificate quote, bind canonical instrument, quote convention, observed time and original provider edition. Missing sides or source sequence gaps may not masquerade as complete data.

# Integration

~~~text
versioned specialist source snapshots
   ↓
Renewable certificate quote scoped evidence
   ↓
authorized market references
~~~

# Scalability

No semantic limit is imposed on eligible renewable certificate quote work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedPair`, `UnknownActionBasis`, `StaleObservation`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `series_id`, `event_kind`, `value_unit`, `basis_ref`, `observation_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A certificate quote identifies vintage and denominator; missing the vintage blocks scoped comparison even when price equals a fully observed series. Quoted price does not qualify issuance or retirement.
