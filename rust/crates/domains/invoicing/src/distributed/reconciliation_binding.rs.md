# Ownership

This file owns the reconciliation binding contract for Invoicing `distributed`. The planned target `src/distributed/reconciliation_binding.rs` appears in the [pinned master](../../INVOICING-DESIGN.md) at pinned source line 1628.

# Does not own

This file does not own receipt execution, custody, issuing regulatory determinations, Taxation methodology, Accounting recognition, Ledger posting or access grants.

# Invariants

Qualify atomic receipt and effects under owning persistence. Offline candidates stay provisional; current approval and exact edition must validate before issuing or applying. Unknown outcomes resolve using original identity, with no duplicate charge/application. Reconciliation binding binds exact amounts, sign, currency, original account and both source IDs. Resolve through qualified evidence or expose residual and unresolved candidates.

Associate observed and owner-confirmed outcomes by original operation and Book revision; transport-only duplicate responses do not prove convergence.

# Integration

```text
original scoped operation and approved invoice edition
   ↓
reconciliation binding
   ↓
durable recovery and fenced collaboration
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible reconciliation binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `RevisionConflict`, `ScopeRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `InvoiceId`, `ExpectedRevision`, `Fence`, `StoreReceipt`, `Outcome`, `Cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two nodes each report received for original operation O while application evidence is available from just one. Return partial evidence; replay same O after timeout rather than issuing a new invoice.

Shared acceptance context: Apply [S](../../INVOICING-ACCEPTANCE-159.md#s) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
