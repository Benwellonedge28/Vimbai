<!-- Src Standard Costing Components composition contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the declared module boundary and its named canonical children: `standard_labour_hours.rs`, `standard_labour_rate.rs`, `standard_material_price.rs`, `standard_material_quantity.rs`, `standard_overhead_rate.rs`, `standard_yield.rs`. The pinned owner design declares `src/standard_costing/components/mod.rs` at line 1276.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

Pin the effective approved standard and comparable quantity or activity basis. Report sign convention and residual. A missing actual is not zero, and a control signal is not a verified failure or change request. Declare only these mapped child interfaces: `standard_labour_hours.rs`, `standard_labour_rate.rs`, `standard_material_price.rs`, `standard_material_quantity.rs`, `standard_overhead_rate.rs`, `standard_yield.rs`. Registration does not execute work. Preserve child authority for `standard_labour_hours.rs`, `standard_labour_rate.rs`, `standard_material_price.rs`, `standard_material_quantity.rs`, `standard_overhead_rate.rs`, `standard_yield.rs`; declaring these interfaces does not accept a record or create an owner effect.

# Integration

~~~text
approved standards and evidenced actuals
   ↓
Src Standard Costing Components composition contract
   ↓
variance analysis and issue owners
~~~

# Scalability

No semantic limit is imposed on legitimate standard costing / components module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`StandardMissing`, `ActualUnverified`, `UnreconciledVariance`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `StandardEdition`, `ActualSource`, `MeasureBasis`, `Cutoff`, `Currency`, `VarianceAmount`, `SignConvention`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** **NotRun.** For seven units priced USD 12 actual vs USD 10 standard, the price component is USD 14 adverse under the fixture convention; changing the next period standard does not change the earlier result. Independently exercise the boundary with `standard_labour_hours.rs`, `standard_labour_rate.rs`, `standard_material_price.rs`, `standard_material_quantity.rs`, `standard_overhead_rate.rs`, `standard_yield.rs`. Remove a prerequisite from the synthetic manifest: report incomplete data without substituting a different child result or creating a source effect.
