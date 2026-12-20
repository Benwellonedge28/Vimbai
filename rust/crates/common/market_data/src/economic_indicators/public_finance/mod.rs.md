<!-- Src Economic Indicators Public Finance interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `fiscal_balance.rs`, `government_expenditure.rs`, `government_revenue.rs`, `public_debt.rs`. The pinned owner design declares `src/economic_indicators/public_finance/mod.rs` at line 648.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Distinguish adjusted versus unadjusted, expected versus observed, explicitly inverted pairs and one-off actions. Rates cannot be invented for unsupported symbols. Expose only the mapped local interfaces: `fiscal_balance.rs`, `government_expenditure.rs`, `government_revenue.rs`, `public_debt.rs`. Importing the module makes no provider call and records no financial effect. Verify the declared composition of these previously qualified child contracts: `fiscal_balance.rs`, `government_expenditure.rs`, `government_revenue.rs`, `public_debt.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
versioned specialist source snapshots
   ↓
Src Economic Indicators Public Finance interface composition
   ↓
authorized market references
~~~

# Scalability

No semantic limit is imposed on eligible economic indicators / public finance module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedPair`, `UnknownActionBasis`, `StaleObservation`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `series_id`, `event_kind`, `value_unit`, `basis_ref`, `observation_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. USD:ZWL is present but no approved time-matched conversion for a third currency; return unavailable rather than identity conversion. For this module, compare closure over `fiscal_balance.rs`, `government_expenditure.rs`, `government_revenue.rs`, `public_debt.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
