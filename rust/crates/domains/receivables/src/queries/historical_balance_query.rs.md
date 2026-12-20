<!-- Receivables historical balance query contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the historical balance query contract for Receivables `queries`. The planned target `src/queries/historical_balance_query.rs` appears in the pinned master at source line 2799.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money; no communication, payment execution, credit decision, or financial effect.

# Invariants

Report exact stable scope and evidence; analytical projections and risk signals do not alter amounts due or establish settlement. Incomplete dataset, verified zero and no matching items are distinct. Publish historical balance query with currency, basis and availability evidence. An unapplied receipt, expected payment or internally booked value is not an applied reduction.

# Integration

~~~text
qualified balances and snapshot policies
   ↓
Receivables historical balance query contract
   ↓
scoped accounting/operational views
~~~

# Scalability

No semantic limit is imposed on eligible historical balance query work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `IncompleteSnapshot`, `CursorMismatch`, `MetricUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SnapshotId`, `Scope`, `Period`, `Currency`, `MetricEdition`, `Coverage`, `Cursor`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Read 501 eligible items over scoped pages. A partial response cannot claim completeness or show zero outstanding; late movements enter a new snapshot. Verify the historical balance query result tracks its own scoped evidence; an unavailable owner result stays unresolved.
