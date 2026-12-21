<!-- Purchases acquisition against order contract; planned design only, no implementation claimed. -->

# Ownership

This file owns acquisition against order for Purchases `order_based_purchases`. Planned Rust target: `src/order_based_purchases/acquisition_against_order.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live external communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Bind exact approved PO line and received/accepted portion; supplier dispatch alone doesn't consume recognized commitment

# Integration

~~~text
approved Procurement and acceptance evidence
   ↓
Purchases acquisition against order contract
   ↓
purchase writers and commitments review
~~~

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by qualified line and accepted ownership version. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for PO/line, terms revision, allocated quantities and outcome. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Agreement headroom and lost reply. Procurement approved release for four units and only two remain after previous qualified acquisition. Two simultaneous attempts contend for final two. Only one consumes the qualified remainder; resolve lost reply by original operation, never reuse headroom until outcome known. Check the archived acquisition against order invariant at this exact owner boundary. Assert that missing or incompatible proof does not qualify a new dependent effect
