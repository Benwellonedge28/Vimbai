<!-- Src Measurement interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `carrying_amount.rs`, `current_cost.rs`, `current_operational_value.rs`, `deemed_cost.rs`, `fair_value.rs`, `historical_cost.rs`, `measurement_history.rs`, `recoverable_amount.rs`, `replacement_cost.rs`, `residual_value.rs`, `service_potential.rs`, `validation.rs`. The pinned owner design declares `src/measurement/mod.rs` at line 303.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Keep computed schedule distinct from authoritative accounting or book closure. Preserve exact amount and basis lineage, residual rules and superseding revisions. Expose the mapped local interfaces: `carrying_amount.rs`, `current_cost.rs`, `current_operational_value.rs`, `deemed_cost.rs`, `fair_value.rs`, `historical_cost.rs`, `measurement_history.rs`, `recoverable_amount.rs`, `replacement_cost.rs`, `residual_value.rs`, `service_potential.rs`, `validation.rs`. Importing the module commits nothing and changes no authority. Verify the declared composition of these previously qualified child contracts: `carrying_amount.rs`, `current_cost.rs`, `current_operational_value.rs`, `deemed_cost.rs`, `fair_value.rs`, `historical_cost.rs`, `measurement_history.rs`, `recoverable_amount.rs`, `replacement_cost.rs`, `residual_value.rs`, `service_potential.rs`, `validation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified cost and versioned measurement inputs
   ↓
Src Measurement interface composition
   ↓
asset measurement and Accounting review
~~~

# Scalability

No semantic limit is imposed on eligible measurement module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BasisUnqualified`, `PeriodMismatch`, `ValuationMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `measurement_edition`, `period_id`, `carrying_basis`, `exact_money`, `method_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. USD1,000 cost and USD100 residual reach the scheduled USD100 value without retiring the asset or posting anything until separately authorized. For this module, compare closure over `carrying_amount.rs`, `current_cost.rs`, `current_operational_value.rs`, `deemed_cost.rs`, `fair_value.rs`, `historical_cost.rs`, `measurement_history.rs`, `recoverable_amount.rs`, `replacement_cost.rs`, `residual_value.rs`, `service_potential.rs`, `validation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
