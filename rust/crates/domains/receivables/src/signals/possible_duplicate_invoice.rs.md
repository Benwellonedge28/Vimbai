# Ownership

This file owns the possible duplicate invoice contract for Receivables `signals`. The planned target `src/signals/possible_duplicate_invoice.rs` appears in the [pinned master](../../RECEIVABLES-DESIGN.md) at source line 2310.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money.

# Invariants

Report exact stable scope and evidence; analytical projections and risk signals do not alter amounts due or establish settlement. Incomplete dataset, verified zero and no matching items are distinct. Carry possible duplicate invoice with the exact named signals record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

A shared amount or invoice display number generates only a review signal and never merges distinct original invoice identities.

# Integration

```text
qualified balances and snapshot policies
   ↓
possible duplicate invoice
   ↓
scoped accounting/operational views
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible possible duplicate invoice work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `IncompleteSnapshot`, `CursorMismatch`, `MetricUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SnapshotId`, `Scope`, `Period`, `Currency`, `MetricEdition`, `Coverage`, `Cursor`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two mock invoices with display number 17 and amount USD100 in different Books remain separate, with no duplicate charge or merged debtor.

Apply [G](../../RECEIVABLES-ACCEPTANCE-158.md#g) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
