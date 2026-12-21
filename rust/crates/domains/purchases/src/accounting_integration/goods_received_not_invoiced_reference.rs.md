<!-- Purchases goods received not invoiced reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns goods received not invoiced reference for Purchases `accounting_integration`. Planned Rust target: `src/accounting_integration/goods_received_not_invoiced_reference.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Provide accepted receipt and independently missing bill/recognition evidence; don't calculate liability in Purchases

# Integration

~~~text
qualified commercial evidence and Accounting/Ledger owners
   ↓
Purchases goods received not invoiced reference contract
   ↓
Purchases financial-status reader
~~~

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by operation and independent authority edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for original scope, exact currency/amount, qualification and authoritative receipt. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Received bill versus liability and posting. Record vendor bill USD 100 and a qualified accepted receipt covering USD 75. Independent Accounting qualifies USD 75 as liability; no posting receipt exists and no funds settled. Show 100 billed, 75 qualified liability, 25 unresolved matching, posting unknown. A qualified posting receipt later matches exact original operation and scope, not simply amount. Exercise the archived goods received not invoiced reference invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
