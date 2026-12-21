<!-- Purchases supplier acknowledgement contract; planned design only, no implementation claimed. -->

# Ownership

This file owns supplier acknowledgement for Purchases `debit_notes`. Planned Rust target: `src/debit_notes/supplier_acknowledgement.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Carry approved receipt/response by supplier; acknowledgment of request not acceptance of debt change

# Integration

~~~text
authorized correction, original invoice and owner approval
   ↓
Purchases supplier acknowledgement contract
   ↓
Payables and adjustment reconciliation
~~~

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by original document and adjustment operation ID. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for note, original line, exact amount/currency and financial outcome kind. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Return and credit are independent. Authorize return of two of nine accepted units, supplier receives one, independently issues credit for one, and no refund receipt exists. Keep each scope distinct; if the same return is replayed do not consume eligibility twice. Cancellation can cover only explicitly eligible outstanding units. Exercise the archived supplier acknowledgement invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
