<!-- Custom indicator scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the custom indicator contract for Market Data `custom`. The pinned owner design declares `src/custom/custom_indicator.rs` at line 946.

# Does not own

This file does not own legal interpretation, live provider effects, investment or settlement decisions, or downstream authoritative posting.

# Invariants

Distinguish adjusted versus unadjusted, expected versus observed, explicitly inverted pairs and one-off actions. Rates cannot be invented for unsupported symbols. For custom indicator, bind the custom record to its subject scope, typed units, source edition and business cutoff. Missing or conflicting input remains unqualified.

# Integration

~~~text
versioned specialist source snapshots
   ↓
Custom indicator scoped evidence
   ↓
authorized market references
~~~

# Scalability

No semantic limit is imposed on eligible custom indicator work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedPair`, `UnknownActionBasis`, `StaleObservation`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `series_id`, `event_kind`, `value_unit`, `basis_ref`, `observation_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A locally supplied momentum-like series names an owner, model edition and three observed periods. Keep its derived status even when numbers match a sourced quote; a missing derivation edition yields unresolved.
