<!-- Sales sale confirmation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns sale confirmation for Sales `execution`. Planned Rust target: `src/execution/sale_confirmation.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Require accepted commercial scope and evidence status; do not expose delivered/posted without qualified receipts

# Integration

~~~text
authorized order and qualified downstream effects
   ↓
Sales sale confirmation contract
   ↓
Sales outcome readers and Accounting inputs
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by scoped original operation ID and accepted version. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for operation/line ID and separate owner receipts, exact units and money. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Paid label versus posting. Local invoice records USD 25 covering the outstanding amount and returns paid, with journal_posted false. Sales shows owner-reported invoice status without claiming independent settlement or posted journal. Drop a qualified owner reply after commit and resolve original operation without duplication. Exercise the archived sale confirmation invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
