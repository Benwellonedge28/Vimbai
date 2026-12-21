<!-- Sales credit terms reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns credit terms reference for Sales `commercial_terms`. Planned Rust target: `src/commercial_terms/credit_terms_reference.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live external communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Bind Receivables or credit authority edition and allowed exposure without assessing credit locally

# Integration

~~~text
accepted commercial policy and independent legal/tax owners
   ↓
Sales credit terms reference contract
   ↓
sales conversion and fulfilment readers
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by terms edition and effective time. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for term edition, qualifier, pricing/quantity basis and applicable interval. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Immutable accepted commercial terms. Issue quote V1 at USD 40 and V2 at USD 45. Accept still-valid V1 under exact policy then convert once to one order. Issuing V2 alone must not reprice or convert V1. Expired or wrong-Book versions are rejected. Check the archived credit terms reference invariant at this exact owner boundary. Assert that missing or incompatible proof does not qualify a new dependent effect
