<!-- Synchronisation Binding evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the synchronisation binding contract for Invoicing `offline`. The pinned owner design declares `src/offline/synchronisation_binding.rs` at line 1589.

# Does not own

This file does not own receipt execution, custody, issuing regulatory determinations, Taxation methodology, Accounting recognition, Ledger posting or access grants.

# Invariants

Qualify atomic receipt and effects under owning persistence. Offline candidates stay provisional; current approval and exact edition must validate before issuing or applying. Unknown outcomes resolve using original identity, with no duplicate charge/application. For synchronisation binding, compare original scoped operation and immutable payload, then reconcile actual persisted effects before retry. Timeout and request acceptance cannot certify completion.

# Integration

~~~text
original scoped operation and approved invoice edition
   ↓
Synchronisation Binding evidence boundary
   ↓
durable recovery and fenced collaboration
~~~

# Scalability

No semantic limit is imposed on eligible synchronisation binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `RevisionConflict`, `ScopeRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `InvoiceId`, `ExpectedRevision`, `Fence`, `StoreReceipt`, `Outcome`, `Cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** Write payment record, interrupt before invoice update, and reconcile by original ID and actual durable records. Apply authorized effect once without duplicating evidence or pretending ledger was posted. At the synchronisation binding boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: For synchronisation binding, compare original scoped operation and immutable payload, then reconcile actual persisted effects before retry. Compare the independent source result, not an inferred write.
