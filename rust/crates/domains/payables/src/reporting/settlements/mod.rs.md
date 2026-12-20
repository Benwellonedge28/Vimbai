<!-- Src Reporting Settlements module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named settlements module interfaces, including `allocation_report.rs`, `discount_report.rs`, `payment_history.rs`, `payment_schedule.rs`, `refund_report.rs`, `unapplied_payment_report.rs`. The pinned owner design declares `src/reporting/settlements/mod.rs` at line 2337.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Ageing pins due basis and as-of, with restricted/disputed rows and provisional facts distinct. Partial output does not establish complete totals. Signal is recommendation only and cannot decide payments or legal roles. Expose declared child interfaces: `allocation_report.rs`, `discount_report.rs`, `payment_history.rs`, `payment_schedule.rs`, `refund_report.rs`, `unapplied_payment_report.rs`. Import is inert and cannot approve or move money. Expose each previously verified child interface only in its declared role: `allocation_report.rs`, `discount_report.rs`, `payment_history.rs`, `payment_schedule.rs`, `refund_report.rs`, `unapplied_payment_report.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified open-items and owner receipts
   ↓
Src Reporting Settlements module boundary
   ↓
scoped reporting and supervised review
~~~

# Scalability

No semantic limit is imposed on eligible reporting / settlements module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CoverageIncomplete`, `CursorMismatch`, `StaleSnapshot`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SnapshotId`, `Cutoff`, `Scope`, `MeasureBasis`, `Currency`, `Cursor`, `Coverage`, `MetricStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Read 501 eligible items at fixed cutoff; paginated totals reconcile to original snapshot. If the final page is unavailable, call the output incomplete rather than reporting fully verified totals. In a synthetic composition fixture, import each previously qualified child (`allocation_report.rs`, `discount_report.rs`, `payment_history.rs`, `payment_schedule.rs`, `refund_report.rs`, `unapplied_payment_report.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
