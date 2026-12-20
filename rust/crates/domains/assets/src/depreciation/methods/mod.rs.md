<!-- Src Depreciation Methods interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `custom_method.rs`, `double_declining.rs`, `reducing_balance.rs`, `straight_line.rs`, `sum_of_years_digits.rs`, `units_of_production.rs`, `usage_based.rs`. The pinned owner design declares `src/depreciation/methods/mod.rs` at line 355.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Keep computed schedule distinct from authoritative accounting or book closure. Preserve exact amount and basis lineage, residual rules and superseding revisions. Expose the mapped local interfaces: `custom_method.rs`, `double_declining.rs`, `reducing_balance.rs`, `straight_line.rs`, `sum_of_years_digits.rs`, `units_of_production.rs`, `usage_based.rs`. Importing the module commits nothing and changes no authority. Verify the declared composition of these previously qualified child contracts: `custom_method.rs`, `double_declining.rs`, `reducing_balance.rs`, `straight_line.rs`, `sum_of_years_digits.rs`, `units_of_production.rs`, `usage_based.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified cost and versioned measurement inputs
   ↓
Src Depreciation Methods interface composition
   ↓
asset measurement and Accounting review
~~~

# Scalability

No semantic limit is imposed on eligible depreciation / methods module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BasisUnqualified`, `PeriodMismatch`, `ValuationMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `measurement_edition`, `period_id`, `carrying_basis`, `exact_money`, `method_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. USD1,000 cost and USD100 residual reach the scheduled USD100 value without retiring the asset or posting anything until separately authorized. For this module, compare closure over `custom_method.rs`, `double_declining.rs`, `reducing_balance.rs`, `straight_line.rs`, `sum_of_years_digits.rs`, `units_of_production.rs`, `usage_based.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
