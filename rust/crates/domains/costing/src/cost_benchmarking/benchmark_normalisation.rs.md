<!-- Costing benchmark normalisation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the benchmark normalisation contract for Costing `cost_benchmarking`. Planned target `src/cost_benchmarking/benchmark_normalisation.rs` appears in the pinned master at source line 2227.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants; no external dispatch, physical control, or financial effect.

# Invariants

Pin the effective approved standard and comparable quantity or activity basis. Report sign convention and residual. A missing actual is not zero, and a control signal is not a verified failure or change request. Carry benchmark normalisation as a typed input or output of the declared cost control contract; do not infer it from a shared label, zero or unrelated owner status.

# Integration

~~~text
approved standards and evidenced actuals
   ↓
Costing benchmark normalisation contract
   ↓
variance analysis and issue owners
~~~

# Scalability

No semantic limit is imposed on legitimate benchmark normalisation inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`StandardMissing`, `ActualUnverified`, `UnreconciledVariance`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `StandardEdition`, `ActualSource`, `MeasureBasis`, `Cutoff`, `Currency`, `VarianceAmount`, `SignConvention`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** For seven units priced USD 12 actual vs USD 10 standard, the price component is USD 14 adverse under the fixture convention; changing the next period standard does not change the earlier result. Separate synthetic fixture: Keep the numeric values equal but substitute the scoped benchmark normalisation evidence from another Book or owner revision. The result remains unqualified; neither source record is rewritten.
