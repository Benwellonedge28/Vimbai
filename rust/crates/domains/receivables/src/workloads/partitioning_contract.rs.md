<!-- Partitioning Contract typed evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the partitioning contract contract for Receivables `workloads`. The pinned owner design declares `src/workloads/partitioning_contract.rs` at line 3073.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money.

# Invariants

Report exact stable scope and evidence; analytical projections and risk signals do not alter amounts due or establish settlement. Incomplete dataset, verified zero and no matching items are distinct. Carry partitioning contract with the exact named workloads record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

# Integration

~~~text
qualified balances and snapshot policies
   ↓
Partitioning Contract typed evidence
   ↓
scoped accounting/operational views
~~~

# Scalability

No semantic limit is imposed on eligible partitioning contract work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `IncompleteSnapshot`, `CursorMismatch`, `MetricUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SnapshotId`, `Scope`, `Period`, `Currency`, `MetricEdition`, `Coverage`, `Cursor`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Read 501 eligible items over scoped pages. A partial response cannot claim completeness or show zero outstanding; late movements enter a new snapshot. For this typed boundary: Use three eligible synthetic rows in two pages for `Scope` A. Query the second page using the original `Cursor`; with explicitly different scope B, return a typed mismatch with no rows. Use a local synthetic fixture; observe no source writes.
