# Ownership

This file owns the provisional invoice contract for Invoicing `offline`. The planned target `src/offline/provisional_invoice.rs` appears in the [pinned master](../../INVOICING-DESIGN.md) at pinned source line 1585.

# Does not own

This file does not own receipt execution, custody, issuing regulatory determinations, Taxation methodology, Accounting recognition, Ledger posting or access grants.

# Invariants

Qualify atomic receipt and effects under owning persistence. Offline candidates stay provisional; current approval and exact edition must validate before issuing or applying. Unknown outcomes resolve using original identity, with no duplicate charge/application. Carry provisional invoice with the exact named offline record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

Expose draft condition and outstanding owner stages across reconnection; a local receipt proves only local save, not issue or delivery.

# Integration

```text
original scoped operation and approved invoice edition
   ↓
provisional invoice
   ↓
durable recovery and fenced collaboration
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible provisional invoice work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `RevisionConflict`, `ScopeRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `InvoiceId`, `ExpectedRevision`, `Fence`, `StoreReceipt`, `Outcome`, `Cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Persist a USD20 offline draft with an explicit local receipt, return pending clearance and delivery, and require separate exact evidence for each transition.

Shared acceptance context: Apply [S](../../INVOICING-ACCEPTANCE-159.md#s) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
