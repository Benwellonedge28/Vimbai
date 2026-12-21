<!-- Purchases compliance evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns Owns the scoped compliance evidence administrative evidence boundary in inspections; reconcile its original source and edition.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live communications, procurement execution or stock/financial effects.

# Invariants

Carry competent-owner inspection outcome and scope only; no legal/operational certification by Purchases

# Integration

~~~text
authorized receiving inspection and owner releases
   ↓
Purchases compliance evidence contract
   ↓
purchase and matching readers
~~~

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage. Use the scoped compliance evidence key as the resume lower bound and mark incomplete output

# Determinism

Pin input revisions and effective instants; order by lot and qualified inspection sequence. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for line scope, approved criteria, exact units and hold/release outcome. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** At the compliance evidence boundary, exercise Rev176 P130-C with both its qualified proof and one wrong-scope or missing proof of the same type. Capture original result and explicit no-effect evidence; NotRun
