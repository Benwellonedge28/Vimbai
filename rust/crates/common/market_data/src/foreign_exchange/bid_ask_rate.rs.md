<!-- Market_Data bid ask rate contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the bid ask rate contract for Market Data `foreign_exchange`. The planned target `src/foreign_exchange/bid_ask_rate.rs` appears in the pinned master at source line 487.

# Does not own

This file does not own valuation, accounting, identity, trading execution, custody or transport implementation. It does not manufacture missing quotes; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Distinguish adjusted versus unadjusted, expected versus observed, explicitly inverted pairs and one-off actions. Rates cannot be invented for unsupported symbols. For bid ask rate, bind canonical instrument, quote convention, observed time and original provider edition. Missing sides or source sequence gaps may not masquerade as complete data.

# Integration

~~~text
versioned specialist source snapshots
   ↓
Market_Data bid ask rate contract
   ↓
authorized market references
~~~

# Scalability

No semantic limit is imposed on eligible bid ask rate work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedPair`, `UnknownActionBasis`, `StaleObservation`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `series_id`, `event_kind`, `value_unit`, `basis_ref`, `observation_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** USD:ZWL is present but no approved time-matched conversion for a third currency; return unavailable rather than identity conversion. Verify the bid ask rate result tracks its own scoped evidence; an unavailable owner result stays unresolved.
