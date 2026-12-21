# Ownership

This file owns the local invoice creation contract for Invoicing `offline`. The planned target `src/offline/local_invoice_creation.rs` appears in the [pinned master](../../INVOICING-DESIGN.md) at pinned source line 1581.

# Does not own

This file does not own receipt execution, custody, issuing regulatory determinations, Taxation methodology, Accounting recognition, Ledger posting or access grants.

# Invariants

Qualify atomic receipt and effects under owning persistence. Offline candidates stay provisional; current approval and exact edition must validate before issuing or applying. Unknown outcomes resolve using original identity, with no duplicate charge/application. Carry local invoice creation with the exact named offline record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

Keep an offline-created draft provisional with stable original operation identity and immutable intent; reconnect requires separately qualified owner outcome.

# Integration

```text
original scoped operation and approved invoice edition
   ↓
local invoice creation
   ↓
durable recovery and fenced collaboration
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible local invoice creation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `RevisionConflict`, `ScopeRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `InvoiceId`, `ExpectedRevision`, `Fence`, `StoreReceipt`, `Outcome`, `Cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Draft USD30 saved offline is neither numbered nor posted. Retry original operation after lost reconnect reply without a second draft or assumed issue.

Shared acceptance context: Apply [S](../../INVOICING-ACCEPTANCE-159.md#s) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
