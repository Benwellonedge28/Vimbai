# Ownership

This file owns the reconciliation contract for Invoicing `offline`. The planned target `src/offline/reconciliation.rs` appears in the [pinned master](../../INVOICING-DESIGN.md) at pinned source line 1590.

# Does not own

This file does not own receipt execution, custody, issuing regulatory determinations, Taxation methodology, Accounting recognition, Ledger posting or access grants.

# Invariants

Qualify atomic receipt and effects under owning persistence. Offline candidates stay provisional; current approval and exact edition must validate before issuing or applying. Unknown outcomes resolve using original identity, with no duplicate charge/application. Reconciliation binds exact amounts, sign, currency, original account and both source IDs. Resolve through qualified evidence or expose residual and unresolved candidates.

Compare staged records and authoritative items by original identity and revision; collision cannot be resolved simply by amount.

# Integration

```text
original scoped operation and approved invoice edition
   ↓
reconciliation
   ↓
durable recovery and fenced collaboration
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible reconciliation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `RevisionConflict`, `ScopeRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `InvoiceId`, `ExpectedRevision`, `Fence`, `StoreReceipt`, `Outcome`, `Cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two local USD25 drafts have original IDs O1 and O2; owner confirms O1 only. Keep O2 pending, and a matching total alone cannot discharge it.

Shared acceptance context: Apply [S](../../INVOICING-ACCEPTANCE-159.md#s) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
