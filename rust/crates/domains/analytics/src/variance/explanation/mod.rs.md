<!-- Src Variance Explanation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named explanation module interfaces, including `contributing_factors.rs`, `reconciliation.rs`, `unexplained_variance.rs`, `variance_decomposition.rs`. The pinned owner design declares `src/variance/explanation/mod.rs` at line 1677.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

A comparison requires comparable scale, period, currency and grain. Distinguish descriptive association, alternative hypotheses and verified causal explanation. Reconciliation must account for interactions and unexplained residual, not hide them. Expose these mapped children: `contributing_factors.rs`, `reconciliation.rs`, `unexplained_variance.rs`, `variance_decomposition.rs`. Module import does not execute work. Expose each previously verified child interface only in its declared role: `contributing_factors.rs`, `reconciliation.rs`, `unexplained_variance.rs`, `variance_decomposition.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified actuals and comparable baselines
   ↓
Src Variance Explanation module boundary
   ↓
analyst review and source owners
~~~

# Scalability

No semantic limit is imposed on eligible variance / explanation module surface inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `BaselineIncompatible`, `InsufficientEvidence`, `ResidualUnresolved`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `MetricId`, `BaselineSnapshot`, `ActualSnapshot`, `Currency`, `MethodEdition`, `Delta`, `Residual`, `HypothesisStatus`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** NotRun. A USD 30 change has USD 20 explained and USD 10 unresolved. Both are shown, and a correlation signal without supporting evidence does not become a cause. In a synthetic composition fixture, import each previously qualified child (`contributing_factors.rs`, `reconciliation.rs`, `unexplained_variance.rs`, `variance_decomposition.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
