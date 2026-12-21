<!-- Reporting / expense category report; planned design only, no implementation claimed. -->

# Ownership

This file owns the expense category report contract for Payables `reporting/expenses`. The planned target `src/reporting/expenses/expense_category_report.rs` appears in the [pinned master](../../../PAYABLES-DESIGN.md) at source line 2331.

# Does not own

This file does not own supplier funds, payment execution, custody, Banking observations, Accounting recognition, authoritative ledger posting, budget reservations or access grants. No protected action is initiated by this companion.

# Invariants

Ageing pins due basis and as-of, with restricted/disputed rows and provisional facts distinct. Partial output does not establish complete totals. Signal is recommendation only and cannot decide payments or legal roles. Carry expense category report with the exact named reporting / expenses record, original scope and owner status. Do not infer commitment, authority or verified cash from a label. Keep submitted, matched, approved and applied evidence distinct; a matching or approval status alone neither moves funds nor posts a ledger effect.

# Integration

~~~text
qualified open-items and owner receipts
   ↓
Reporting / expense category report
   ↓
scoped reporting and supervised review
~~~

# Scalability

No semantic limit is imposed on eligible expense category report work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CoverageIncomplete`, `CursorMismatch`, `StaleSnapshot`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SnapshotId`, `Cutoff`, `Scope`, `MeasureBasis`, `Currency`, `Cursor`, `Coverage`, `MetricStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise a qualifying fixture and one counterexample at this boundary: Carry expense category report with the exact named reporting / expenses record, original scope and owner status. The latter must retain prior qualified state and cannot grant authority. Omit the final source page or change the cutoff mid-read; assert incomplete or stale instead of a verified zero or complete total.
