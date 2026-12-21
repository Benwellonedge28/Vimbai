<!-- Src Variance Planning module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named planning module interfaces, including `exchange_rate_variance.rs`, `inflation_variance.rs`, `operational_variance.rs`, `planning_variance.rs`. The pinned owner design declares `src/variance/planning/mod.rs` at line 1912.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Pin the effective approved standard and comparable quantity or activity basis. Report sign convention and residual. A missing actual is not zero, and a control signal is not a verified failure or change request. Declare only these mapped child interfaces: `exchange_rate_variance.rs`, `inflation_variance.rs`, `operational_variance.rs`, `planning_variance.rs`. Registration does not execute work. Expose each previously verified child interface only in its declared role: `exchange_rate_variance.rs`, `inflation_variance.rs`, `operational_variance.rs`, `planning_variance.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved standards and evidenced actuals
   ↓
Src Variance Planning module boundary
   ↓
variance analysis and issue owners
~~~

# Scalability

No semantic limit is imposed on legitimate variance / planning module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`StandardMissing`, `ActualUnverified`, `UnreconciledVariance`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `StandardEdition`, `ActualSource`, `MeasureBasis`, `Cutoff`, `Currency`, `VarianceAmount`, `SignConvention`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. For seven units priced USD 12 actual vs USD 10 standard, the price component is USD 14 adverse under the fixture convention; changing the next period standard does not change the earlier result. In a synthetic composition fixture, import each previously qualified child (`exchange_rate_variance.rs`, `inflation_variance.rs`, `operational_variance.rs`, `planning_variance.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
