<!-- Recovery Rate Binding evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the recovery rate binding contract for Receivables `analytics`. The pinned owner design declares `src/analytics/recovery_rate_binding.rs` at line 2247.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money.

# Invariants

Report exact stable scope and evidence; analytical projections and risk signals do not alter amounts due or establish settlement. Incomplete dataset, verified zero and no matching items are distinct. For recovery rate binding, compare original scoped operation and immutable payload, then reconcile actual persisted effects before retry. Timeout and request acceptance cannot certify completion.

# Integration

~~~text
qualified balances and snapshot policies
   ↓
Recovery Rate Binding evidence boundary
   ↓
scoped accounting/operational views
~~~

# Scalability

No semantic limit is imposed on eligible recovery rate binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `IncompleteSnapshot`, `CursorMismatch`, `MetricUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SnapshotId`, `Scope`, `Period`, `Currency`, `MetricEdition`, `Coverage`, `Cursor`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** Read 501 eligible items over scoped pages. A partial response cannot claim completeness or show zero outstanding; late movements enter a new snapshot. At the recovery rate binding boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: For recovery rate binding, compare original scoped operation and immutable payload, then reconcile actual persisted effects before retry. Compare the independent source result, not an inferred write.
