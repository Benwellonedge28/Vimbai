<!-- Sales spreadsheet import contract contract; planned design only, no implementation claimed. -->

# Ownership

This file owns Owns the scoped spreadsheet import contract administrative evidence boundary in migration; reconcile its original source and edition.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live communications, procurement execution or stock/financial effects.

# Invariants

Pin mapping, exact value parsing and deterministic row IDs, reject ambiguous dates or lossy conversion

# Integration

~~~text
authorized source snapshot and mapping approvals
   ↓
Sales spreadsheet import contract contract
   ↓
staged validation, cutover and reconciliation
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage. Use the scoped spreadsheet import contract key as the resume lower bound and mark incomplete output

# Determinism

Pin input revisions and effective instants; order by source stable ID and checkpoint provenance. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for source record, target mapping, checkpoint, original edition and qualification. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** At the spreadsheet import contract boundary, exercise Rev176 S129-E with both its qualified proof and one wrong-scope or missing proof of the same type. Capture original result and explicit no-effect evidence; NotRun
