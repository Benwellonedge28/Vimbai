# Ownership

This file owns the portfolio segmentation contract for Receivables `analytics`. The planned target `src/analytics/portfolio_segmentation.rs` appears in the [pinned master](../../RECEIVABLES-DESIGN.md) at pinned source line 2252.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money.

# Invariants

Report exact stable scope and evidence; analytical projections and risk signals do not alter amounts due or establish settlement. Incomplete dataset, verified zero and no matching items are distinct. Carry portfolio segmentation with the exact named analytics record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

Segment totals reconcile disjoint covered items under one scope and cut.

# Integration

```text
qualified balances and snapshot policies
   ↓
portfolio segmentation
   ↓
scoped accounting/operational views
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible portfolio segmentation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `IncompleteSnapshot`, `CursorMismatch`, `MetricUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SnapshotId`, `Scope`, `Period`, `Currency`, `MetricEdition`, `Coverage`, `Cursor`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Split 501 into two categories and one unclassified, then fail last page. Report incomplete per relevant group and do not coerce omitted item into zero or another group.

Shared acceptance context: Apply [G](../../RECEIVABLES-ACCEPTANCE-158.md#g) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
