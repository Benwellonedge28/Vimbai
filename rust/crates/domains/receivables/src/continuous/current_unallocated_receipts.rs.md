<!-- Current Unallocated Receipts evidence shape; planned design only, no implementation claimed. -->

# Ownership

This file owns the current unallocated receipts contract for Receivables `continuous`. The pinned owner design declares `src/continuous/current_unallocated_receipts.rs` at line 2083.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money.

# Invariants

Report exact stable scope and evidence; analytical projections and risk signals do not alter amounts due or establish settlement. Incomplete dataset, verified zero and no matching items are distinct. Current unallocated receipts carries original owner, scoped subject and source revision; independently distinguish incomplete coverage and qualified evidence.

# Integration

~~~text
qualified balances and snapshot policies
   ↓
Current Unallocated Receipts evidence shape
   ↓
scoped accounting/operational views
~~~

# Scalability

No semantic limit is imposed on eligible current unallocated receipts work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `IncompleteSnapshot`, `CursorMismatch`, `MetricUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SnapshotId`, `Scope`, `Period`, `Currency`, `MetricEdition`, `Coverage`, `Cursor`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Read 501 eligible items over scoped pages. A partial response cannot claim completeness or show zero outstanding; late movements enter a new snapshot. Independently at this leaf, exercise the declared output fields: At Scope A, page over three synthetic records in stable order with a two-row budget and a Cursor. Reuse the marker for scope B and require an incompatible marker response without emitting a row. Observe no owner write.
