<!-- Sales catalogue lookup contract contract; planned design only, no implementation claimed. -->

# Ownership

This file owns Owns the scoped catalogue lookup contract administrative evidence boundary in performance; reconcile its original source and edition.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live communications, procurement execution or stock/financial effects.

# Invariants

Batch scoped reference revisions with bounded load and explicit missing/unsupported mapping

# Integration

~~~text
authorized large workloads and stable owner references
   ↓
Sales catalogue lookup contract contract
   ↓
Sales batch, streaming and projection readers
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage. Use the scoped catalogue lookup contract key as the resume lower bound and mark incomplete output

# Determinism

Pin input revisions and effective instants; order by snapshot, stable key and callback receipts. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for authorized operation, watermark, resource budget and partial outcome. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** At the catalogue lookup contract boundary, exercise Rev176 S129-G with both its qualified proof and one wrong-scope or missing proof of the same type. Capture original result and explicit no-effect evidence; NotRun
