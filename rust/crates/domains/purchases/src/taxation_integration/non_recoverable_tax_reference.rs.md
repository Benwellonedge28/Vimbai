<!-- Purchases non recoverable tax reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns non recoverable tax reference for Purchases `taxation_integration`. Planned Rust target: `src/taxation_integration/non_recoverable_tax_reference.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Read owner-classified nonrecoverable amount, do not capitalize or recognize automatically

# Integration

~~~text
authorized tax facts and Taxation owner receipts
   ↓
Purchases non recoverable tax reference contract
   ↓
purchase, Costing and Accounting evidence
~~~

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by Taxation scope and approved edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for jurisdiction, currency, exact tax result, issue/effective date and authority. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Independent tax and evidence scope. Receive qualifying source invoice but missing tax decision and unqualified recycled-content statement. Keep tax and environmental dispositions unknown. Verify a document digest but wrong supplier scope; deny binding despite byte integrity and do not expose unrelated documents. Exercise the archived non recoverable tax reference invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
