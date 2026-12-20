<!-- Purchases retention terms reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns Owns the scoped retention terms reference administrative evidence boundary in purchase terms; reconcile its original source and edition.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live communications, procurement execution or stock/financial effects.

# Invariants

Capture accepted held amount and release prerequisites, separate from cash/posted effects

# Integration

~~~text
accepted commercial and owner facts
   ↓
Purchases retention terms reference contract
   ↓
purchase decision validators
~~~

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage. Use the scoped retention terms reference key as the resume lower bound and mark incomplete output

# Determinism

Pin input revisions and effective instants; order by accepted terms edition and effective start. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for term edition, dates, quantities/currency and qualified references. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** At the retention terms reference boundary, exercise Rev176 P130-F with both its qualified proof and one wrong-scope or missing proof of the same type. Capture original result and explicit no-effect evidence; NotRun
