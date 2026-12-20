<!-- Src Variance Overhead composition contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the declared module boundary and its named canonical children: `fixed_overhead_capacity.rs`, `fixed_overhead_efficiency.rs`, `fixed_overhead_expenditure.rs`, `fixed_overhead_volume.rs`, `variable_overhead_efficiency.rs`, `variable_overhead_expenditure.rs`. The pinned owner design declares `src/variance/overhead/mod.rs` at line 1896.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

Pin the effective approved standard and comparable quantity or activity basis. Report sign convention and residual. A missing actual is not zero, and a control signal is not a verified failure or change request. Declare only these mapped child interfaces: `fixed_overhead_capacity.rs`, `fixed_overhead_efficiency.rs`, `fixed_overhead_expenditure.rs`, `fixed_overhead_volume.rs`, `variable_overhead_efficiency.rs`, `variable_overhead_expenditure.rs`. Registration does not execute work. Preserve child authority for `fixed_overhead_capacity.rs`, `fixed_overhead_efficiency.rs`, `fixed_overhead_expenditure.rs`, `fixed_overhead_volume.rs`, `variable_overhead_efficiency.rs`, `variable_overhead_expenditure.rs`; declaring these interfaces does not accept a record or create an owner effect.

# Integration

~~~text
approved standards and evidenced actuals
   ↓
Src Variance Overhead composition contract
   ↓
variance analysis and issue owners
~~~

# Scalability

No semantic limit is imposed on legitimate variance / overhead module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`StandardMissing`, `ActualUnverified`, `UnreconciledVariance`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `StandardEdition`, `ActualSource`, `MeasureBasis`, `Cutoff`, `Currency`, `VarianceAmount`, `SignConvention`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** **NotRun.** For seven units priced USD 12 actual vs USD 10 standard, the price component is USD 14 adverse under the fixture convention; changing the next period standard does not change the earlier result. Independently exercise the boundary with `fixed_overhead_capacity.rs`, `fixed_overhead_efficiency.rs`, `fixed_overhead_expenditure.rs`, `fixed_overhead_volume.rs`, `variable_overhead_efficiency.rs`, `variable_overhead_expenditure.rs`. Remove a prerequisite from the synthetic manifest: report incomplete data without substituting a different child result or creating a source effect.
