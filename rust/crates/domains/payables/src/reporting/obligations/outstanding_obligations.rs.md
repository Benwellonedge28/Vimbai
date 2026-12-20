<!-- Payables outstanding obligations contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the outstanding obligations contract for Payables `reporting/obligations`. The planned target `src/reporting/obligations/outstanding_obligations.rs` appears in the pinned master at source line 2321.

# Does not own

This file does not own supplier funds, payment execution, custody, Banking observations, Accounting recognition, authoritative ledger posting, budget reservations or access grants; no communication, payment execution, credit decision, or financial effect.

# Invariants

Ageing pins due basis and as-of, with restricted/disputed rows and provisional facts distinct. Partial output does not establish complete totals. Signal is recommendation only and cannot decide payments or legal roles. Outstanding obligations binds exact amounts, sign, currency, original account and both source IDs. Resolve through qualified evidence or expose residual and unresolved candidates.

# Integration

~~~text
qualified open-items and owner receipts
   ↓
Payables outstanding obligations contract
   ↓
scoped reporting and supervised review
~~~

# Scalability

No semantic limit is imposed on eligible outstanding obligations work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CoverageIncomplete`, `CursorMismatch`, `StaleSnapshot`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SnapshotId`, `Cutoff`, `Scope`, `MeasureBasis`, `Currency`, `Cursor`, `Coverage`, `MetricStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Read 501 eligible items at fixed cutoff; paginated totals reconcile to original snapshot. If the final page is unavailable, call the output incomplete rather than reporting fully verified totals. Verify the outstanding obligations result tracks its own scoped evidence; an unavailable owner result stays unresolved.
