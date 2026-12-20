<!-- Payables unapplied payment report contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the unapplied payment report contract for Payables `reporting/settlements`. The planned target `src/reporting/settlements/unapplied_payment_report.rs` appears in the pinned master at source line 2341.

# Does not own

This file does not own supplier funds, payment execution, custody, Banking observations, Accounting recognition, authoritative ledger posting, budget reservations or access grants; no communication, payment execution, credit decision, or financial effect.

# Invariants

Ageing pins due basis and as-of, with restricted/disputed rows and provisional facts distinct. Partial output does not establish complete totals. Signal is recommendation only and cannot decide payments or legal roles. For unapplied payment report, distinguish proposed, instructed, observed, cleared and independently settled. Records and reads must never submit external payment or execute a trade.

# Integration

~~~text
qualified open-items and owner receipts
   ↓
Payables unapplied payment report contract
   ↓
scoped reporting and supervised review
~~~

# Scalability

No semantic limit is imposed on eligible unapplied payment report work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CoverageIncomplete`, `CursorMismatch`, `StaleSnapshot`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SnapshotId`, `Cutoff`, `Scope`, `MeasureBasis`, `Currency`, `Cursor`, `Coverage`, `MetricStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Read 501 eligible items at fixed cutoff; paginated totals reconcile to original snapshot. If the final page is unavailable, call the output incomplete rather than reporting fully verified totals. Verify the unapplied payment report result tracks its own scoped evidence; an unavailable owner result stays unresolved.
