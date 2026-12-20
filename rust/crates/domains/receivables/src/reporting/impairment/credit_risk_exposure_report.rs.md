<!-- Reporting / credit risk exposure report; planned design only, no implementation claimed. -->

# Ownership

This file owns the credit risk exposure report contract for Receivables `reporting/impairment`. The planned target `src/reporting/impairment/credit_risk_exposure_report.rs` appears in the [pinned master](../../../RECEIVABLES-DESIGN.md) at source line 2221.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money. No protected action is initiated by this companion.

# Invariants

Report exact stable scope and evidence; analytical projections and risk signals do not alter amounts due or establish settlement. Incomplete dataset, verified zero and no matching items are distinct. Keep credit risk exposure report documented as verified observation or advisory exposure with method, uncertainty and cutoff. It does not place trades or move funds. An observation remains unapplied until qualified by its owner; a promise, dispute or equal total cannot reduce the verified open amount. No funds movement here.

# Integration

~~~text
qualified balances and snapshot policies
   ↓
Reporting / credit risk exposure report
   ↓
scoped accounting/operational views
~~~

# Scalability

No semantic limit is imposed on eligible credit risk exposure report work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `IncompleteSnapshot`, `CursorMismatch`, `MetricUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SnapshotId`, `Scope`, `Period`, `Currency`, `MetricEdition`, `Coverage`, `Cursor`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise a qualifying fixture and one counterexample at this boundary: Keep credit risk exposure report documented as verified observation or advisory exposure with method, uncertainty and cutoff. The latter must retain prior qualified state and cannot grant authority. Omit the final source page or change the cutoff mid-read; assert incomplete or stale instead of a verified zero or complete total.
