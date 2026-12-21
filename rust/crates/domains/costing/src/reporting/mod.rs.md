<!-- Src Reporting module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named reporting module interfaces, including `allocation_report.rs`, `comparative_cost_report.rs`, `cost_centre_report.rs`, `cost_reconciliation_report.rs`, `costing_report_dataset.rs`, `costing_report_request.rs`, `historical_cost_report.rs`, `job_cost_report.rs`, `lifecycle_cost_report.rs`, `overhead_report.rs`, `process_cost_report.rs`, `product_cost_report.rs`, `profitability_report.rs`, `reporting_snapshot.rs`, `variance_report.rs`. The pinned owner design declares `src/reporting/mod.rs` at line 2325.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Report and control observations are derived snapshots. Separate provisional, missing, verified zero and final results. Report generation, delivery, reconciliation and accounting effect are independent states. Declare only these mapped child interfaces: `allocation_report.rs`, `comparative_cost_report.rs`, `cost_centre_report.rs`, `cost_reconciliation_report.rs`, `costing_report_dataset.rs`, `costing_report_request.rs`, `historical_cost_report.rs`, `job_cost_report.rs`, `lifecycle_cost_report.rs`, `overhead_report.rs`, `process_cost_report.rs`, `product_cost_report.rs`, `profitability_report.rs`, `reporting_snapshot.rs`, `variance_report.rs`. Registration does not execute work. Expose each previously verified child interface only in its declared role: `allocation_report.rs`, `comparative_cost_report.rs`, `cost_centre_report.rs`, `cost_reconciliation_report.rs`, `costing_report_dataset.rs`, `costing_report_request.rs`, `historical_cost_report.rs`, `job_cost_report.rs`, `lifecycle_cost_report.rs`, `overhead_report.rs`, `process_cost_report.rs`, `product_cost_report.rs`, `profitability_report.rs`, `reporting_snapshot.rs`, `variance_report.rs`. Importing the group dispatches no work.

# Integration

~~~text
pinned qualified cost and evidence snapshots
   ↓
Src Reporting module boundary
   ↓
report readers and control owners
~~~

# Scalability

No semantic limit is imposed on legitimate reporting module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`IncompleteSnapshot`, `ScopeMismatch`, `UnverifiedResult`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `SnapshotId`, `Watermark`, `Currency`, `Basis`, `KnownAmount`, `MissingCount`, `Completeness`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. Read a stable two-page snapshot while new costs arrive. Existing totals stay unchanged for that snapshot, later rows appear in a newer view; incomplete reads cannot claim completeness. In a synthetic composition fixture, import each previously qualified child (`allocation_report.rs`, `comparative_cost_report.rs`, `cost_centre_report.rs`, `cost_reconciliation_report.rs`, `costing_report_dataset.rs`, `costing_report_request.rs`, `historical_cost_report.rs`, `job_cost_report.rs`, `lifecycle_cost_report.rs`, `overhead_report.rs`, `process_cost_report.rs`, `product_cost_report.rs`, `profitability_report.rs`, `reporting_snapshot.rs`, `variance_report.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
