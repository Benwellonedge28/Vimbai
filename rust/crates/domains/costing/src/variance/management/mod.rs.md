<!-- Src Variance Management interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `corrective_action_reference.rs`, `variance_investigation.rs`, `variance_materiality.rs`, `variance_owner.rs`, `variance_reconciliation.rs`. The pinned owner design declares `src/variance/management/mod.rs` at line 1919.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Pin the effective approved standard and comparable quantity or activity basis. Report sign convention and residual. A missing actual is not zero, and a control signal is not a verified failure or change request. Declare only these mapped child interfaces: `corrective_action_reference.rs`, `variance_investigation.rs`, `variance_materiality.rs`, `variance_owner.rs`, `variance_reconciliation.rs`. Registration does not execute work. Verify the declared composition of these previously qualified child contracts: `corrective_action_reference.rs`, `variance_investigation.rs`, `variance_materiality.rs`, `variance_owner.rs`, `variance_reconciliation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved standards and evidenced actuals
   ↓
Src Variance Management interface composition
   ↓
variance analysis and issue owners
~~~

# Scalability

No semantic limit is imposed on legitimate variance / management module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`StandardMissing`, `ActualUnverified`, `UnreconciledVariance`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `StandardEdition`, `ActualSource`, `MeasureBasis`, `Cutoff`, `Currency`, `VarianceAmount`, `SignConvention`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. For seven units priced USD 12 actual vs USD 10 standard, the price component is USD 14 adverse under the fixture convention; changing the next period standard does not change the earlier result. For this module, compare closure over `corrective_action_reference.rs`, `variance_investigation.rs`, `variance_materiality.rs`, `variance_owner.rs`, `variance_reconciliation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
