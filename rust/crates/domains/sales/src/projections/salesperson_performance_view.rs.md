<!-- Sales salesperson performance view contract; planned design only, no implementation claimed. -->

# Ownership

This file owns Owns the scoped salesperson performance view administrative evidence boundary in projections; reconcile its original source and edition.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live communications, procurement execution or stock/financial effects.

# Invariants

Attribute qualified commercial facts per actor scope; forecast never payroll or commissions

# Integration

~~~text
qualified facts and owner receipts
   ↓
Sales salesperson performance view contract
   ↓
Sales and authorized reporting reads
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage. Use the scoped salesperson performance view key as the resume lower bound and mark incomplete output

# Determinism

Pin input revisions and effective instants; order by stable source sequence and readable key. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for snapshot/watermark, scope, coverage and independent evidence states. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** At the salesperson performance view boundary, exercise Rev176 S129-I with both its qualified proof and one wrong-scope or missing proof of the same type. Capture original result and explicit no-effect evidence; NotRun
