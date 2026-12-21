<!-- Invoicing settlement allocation guard contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the settlement allocation guard contract for Invoicing `concurrency`. The planned target `src/concurrency/settlement_allocation_guard.rs` appears in the pinned master at source line 1648.

# Does not own

This file does not own receipt execution, custody, issuing regulatory determinations, Taxation methodology, Accounting recognition, Ledger posting or access grants; no external publication or dispatch, physical control, credit decision, or financial effect.

# Invariants

Qualify atomic receipt and effects under owning persistence. Offline candidates stay provisional; current approval and exact edition must validate before issuing or applying. Unknown outcomes resolve using original identity, with no duplicate charge/application. For settlement allocation guard, distinguish proposed, instructed, observed, cleared and independently settled. Records and reads must never submit external payment or execute a trade.

# Integration

~~~text
original scoped operation and approved invoice edition
   ↓
Invoicing settlement allocation guard contract
   ↓
durable recovery and fenced collaboration
~~~

# Scalability

No semantic limit is imposed on eligible settlement allocation guard work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `RevisionConflict`, `ScopeRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `InvoiceId`, `ExpectedRevision`, `Fence`, `StoreReceipt`, `Outcome`, `Cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Write payment record, interrupt before invoice update, and reconcile by original ID and actual durable records. Apply authorized effect once without duplicating evidence or pretending ledger was posted. Verify the settlement allocation guard result tracks its own scoped evidence; an unavailable owner result stays unresolved.
